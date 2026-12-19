//! Deterministic Rust binding generation from a resolved IDL graph.

use std::{collections::BTreeSet, fmt, io};

use crate::{
    IdlType, Declaration, DeclarationKind, EnumNames, EnumRepr, Method, NamedType, Receiver, ResolvedDeclaration, ResolvedModule, ResolvedModules,
    VariantFields,
};
use proc_macro2::{Ident, Literal, TokenStream};
use quote::quote;
use neocogi_com::NcComInterfaceCompanion;

mod interface_metadata;
mod lower;
mod mapping;
mod method_metadata;
mod paths;
mod persisted;
mod reachable_metadata;
use crate::resolve::borrowed_enum;
mod selection;
mod unlinked_metadata;
mod value;
pub use paths::RustModulePaths;
pub(crate) use paths::RustPath;
use selection::named_rust_type;

/// Failure to start generation or emit Rust bindings for a resolved module.
#[derive(Debug)]
pub struct GenerateError {
    /// Diagnostic or original worker-start error.
    kind: GenerateErrorKind,
}

/// Separates a compiler diagnostic from failure to start the syntax worker.
#[derive(Debug)]
enum GenerateErrorKind {
    /// Concrete unsupported or internally inconsistent generation condition.
    Message(String),
    /// Operating-system refusal to start this generation phase's worker.
    Worker {
        /// Generation phase that requested the worker.
        phase: GeneratePhase,
        /// Original startup error returned by the thread builder.
        source: io::Error,
    },
}

/// Independent entry points that lower and format generated Rust on a worker.
#[derive(Debug)]
enum GeneratePhase {
    /// Ordinary bindings, with or without a returned source map.
    Bindings,
    /// Built-in interface and implementation halves.
    Bootstrap,
    /// Serialization adapters with caller-owned session storage.
    ScopedSerialization,
}

impl GenerateError {
    /// Creates one generator diagnostic without exposing mutable error state.
    fn new(message: impl Into<String>) -> Self {
        Self {
            kind: GenerateErrorKind::Message(message.into()),
        }
    }
}

impl fmt::Display for GenerateError {
    /// Writes the generator's actionable diagnostic.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            GenerateErrorKind::Message(message) => formatter.write_str(message),
            GenerateErrorKind::Worker { phase, source } => {
                let worker = match phase {
                    GeneratePhase::Bindings => "generated-Rust syntax",
                    GeneratePhase::Bootstrap => "bootstrap syntax",
                    GeneratePhase::ScopedSerialization => "scoped serialization",
                };
                write!(formatter, "cannot start {worker} worker: {source}")
            }
        }
    }
}

impl std::error::Error for GenerateError {
    /// Exposes the original operating-system error for a failed startup.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.kind {
            GenerateErrorKind::Message(_) => None,
            GenerateErrorKind::Worker { source, .. } => Some(source),
        }
    }
}

/// Adapts startup errors before returning the worker's own compiler result.
fn with_generation_worker<T: Send>(phase: GeneratePhase, generate: impl FnOnce() -> Result<T, GenerateError> + Send) -> Result<T, GenerateError> {
    crate::syntax::with_syntax_stack(generate).map_err(|source| GenerateError {
        kind: GenerateErrorKind::Worker { phase, source },
    })?
}

/// Generates complete Rust bindings for one module in a resolved graph.
///
/// The output contains ABI layouts, typed calls, description marker constants,
/// and already-computed declaration signatures as fixed byte literals. Runtime
/// module descriptions are unnecessary: exact signatures travel with interface
/// identities, and implementations remain private to their owning component.
pub fn generate_rust(graph: &ResolvedModules, module_name: &str) -> Result<String, GenerateError> {
    generate_rust_with_paths(graph, module_name, &RustModulePaths::default())
}

/// Generates bindings using explicit Rust locations independently of ABI identity.
///
/// Paths select emitted Rust types and their compile-time identity obligations.
/// The already-resolved graph and declaration signatures remain unchanged.
/// Unmapped modules retain the conventional `<dotted_module_with_underscores>_contracts` crate location.
pub fn generate_rust_with_paths(graph: &ResolvedModules, module_name: &str, paths: &RustModulePaths) -> Result<String, GenerateError> {
    GenerationBatch::new(graph, paths)?.emit(module_name, |generation, module| generate_module(generation, module, None))
}

/// Generates Rust and exact formatted-source ranges with conventional module paths.
pub fn generate_rust_with_source_map(graph: &ResolvedModules, module_name: &str) -> Result<crate::GeneratedRust, GenerateError> {
    generate_rust_with_paths_and_source_map(graph, module_name, &RustModulePaths::default())
}

/// Generates mapped Rust with explicit backend paths; provenance never changes ABI identity.
/// Lowering, formatting, mapping and syntax destruction share one compiler-owned
/// stack. Only the borrowed semantic graph, owned path identifiers and completed
/// source/map data cross that worker boundary.
pub fn generate_rust_with_paths_and_source_map(
    graph: &ResolvedModules,
    module_name: &str,
    paths: &RustModulePaths,
) -> Result<crate::GeneratedRust, GenerateError> {
    GenerationBatch::new(graph, paths)?.mapped(module_name)
}

#[cfg(test)]
std::thread_local! {
    /// Count whole-graph analyses on the requesting thread. Isolate parallel
    /// tests without adding a counter or cache to production graphs.
    pub(crate) static STREAM_ANALYSES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Immutable inputs shared by the Rust outputs of one resolved build.
/// Syntax and per-module identity obligations never enter this owner.
pub(crate) struct GenerationBatch<'a> {
    /// Sole source of declaration identities and the value graph.
    graph: &'a ResolvedModules,
    /// Locations admitted together before lowering the first module.
    paths: &'a RustModulePaths,
    /// Values needing alternate restore storage, including transitive weak fields.
    weak_stream_values: BTreeSet<&'a str>,
    /// Values reaching an interface unavailable from Local IUnknown.
    nonlocal_stream_values: BTreeSet<&'a str>,
}

impl<'a> GenerationBatch<'a> {
    /// Validate paths and compute both independent closures once. These
    /// iterative graph walks borrow names and construct no Rust syntax.
    pub(crate) fn new(graph: &'a ResolvedModules, paths: &'a RustModulePaths) -> Result<Self, GenerateError> {
        for name in paths.modules.keys().chain(paths.dependencies.keys()) {
            if graph.module(name).is_none() {
                return Err(GenerateError::new(format!("Rust location names unknown IDL module {name:?}")));
            }
        }
        #[cfg(test)]
        STREAM_ANALYSES.set(STREAM_ANALYSES.get() + 1);
        let nonlocal = graph
            .modules()
            .iter()
            .flat_map(|module| module.declarations().iter().zip(module.declaration_identities()))
            .filter_map(|(declaration, identity)| match &declaration.kind {
                DeclarationKind::Interface(interface) if interface.threading != crate::Threading::Local => Some(identity.qualified_name.as_str()),
                _ => None,
            })
            .collect::<BTreeSet<_>>();
        let values = graph.values();
        let weak_stream_values = values.values_reaching(|ty| matches!(ty, crate::values::ValueType::WeakObject(_)));
        let nonlocal_stream_values = values.values_reaching(|ty| match ty {
            crate::values::ValueType::Object(name) | crate::values::ValueType::WeakObject(name) | crate::values::ValueType::BoxedObject(name) => {
                nonlocal.contains(name.as_str())
            }
            _ => false,
        });
        Ok(Self {
            graph,
            paths,
            weak_stream_values,
            nonlocal_stream_values,
        })
    }

    /// Built-in interfaces and bootstrap scalar records need neither closure.
    fn bootstrap(graph: &'a ResolvedModules, paths: &'a RustModulePaths) -> Self {
        Self {
            graph,
            paths,
            weak_stream_values: BTreeSet::new(),
            nonlocal_stream_values: BTreeSet::new(),
        }
    }

    /// Cargo resolves imports against the graph used to lower this batch.
    pub(crate) fn graph(&self) -> &ResolvedModules {
        self.graph
    }

    /// The generated include must export the same namespace as its bindings.
    pub(crate) fn paths(&self) -> &RustModulePaths {
        self.paths
    }

    /// Build one complete source/map pair with fresh mapping state.
    pub(crate) fn mapped(&self, module_name: &str) -> Result<crate::GeneratedRust, GenerateError> {
        self.emit(module_name, |generation, module| {
            let mut source_map = mapping::new_map(module);
            let source = generate_module(generation, module, Some(&mut source_map))?;
            Ok(crate::GeneratedRust { source, source_map })
        })
    }

    /// Construct, use and drop syntax on a single worker per output.
    fn emit<'b, T: Send>(
        &'b self,
        module_name: &str,
        emit: impl FnOnce(&mut Generation<'b>, &'b ResolvedModule) -> Result<T, GenerateError> + Send,
    ) -> Result<T, GenerateError> {
        with_generation_worker(GeneratePhase::Bindings, || {
            let module = self
                .graph
                .module(module_name)
                .ok_or_else(|| GenerateError::new(format!("resolved graph has no module {module_name:?}")))?;
            emit(&mut Generation::new(self, self.paths.sdk_path()?), module)
        })
    }
}

/// One module emission over an immutable semantic graph and Rust locations.
/// Selected external types accumulate identity obligations through the same
/// exclusive path that supplies their emitted Rust syntax.
struct Generation<'a> {
    /// Canonical semantic ownership, identity, and type resolution.
    graph: &'a ResolvedModules,
    /// Backend-only Rust locations; never part of an ABI fingerprint.
    paths: &'a RustModulePaths,
    /// Owner of generated support types, independent of authored Rust module routes.
    support: syn::Path,
    /// Actual selected external declarations, deduplicated for this emission.
    bindings: selection::ExternalBindings<'a>,
    /// Completed shared-owner result wires in the current using module.
    enum_call_wires: BTreeSet<[u8; 16]>,
    /// Values that require an alternate Rust representation during restore.
    weak_stream_values: &'a BTreeSet<&'a str>,
    /// Values whose signed interface fields cannot be acquired from Local IUnknown.
    nonlocal_stream_values: &'a BTreeSet<&'a str>,
}

impl<'a> Generation<'a> {
    /// Starts one independent emission without reusing another module's checks.
    fn new(batch: &'a GenerationBatch<'a>, support: syn::Path) -> Self {
        Self {
            graph: batch.graph,
            paths: batch.paths,
            support,
            bindings: Default::default(),
            enum_call_wires: BTreeSet::new(),
            weak_stream_values: &batch.weak_stream_values,
            nonlocal_stream_values: &batch.nonlocal_stream_values,
        }
    }

    /// The selected SDK exposes its bundled contract types directly.
    fn runtime_path(&self, module: &str) -> Option<syn::Path> {
        let name = crate::standard::runtime_module(module)?;
        let module = syn::Ident::new(name, proc_macro2::Span::call_site());
        let sdk = &self.support;
        Some(syn::parse_quote!(#sdk::#module))
    }

    /// Chooses the actual Rust dependency used in this generated module.
    fn dependency_path(&self, module: &str) -> Result<syn::Path, GenerateError> {
        match self.runtime_path(module) {
            Some(path) => Ok(path),
            None => self.paths.dependency_path(module),
        }
    }
}

/// Generated allocation-free interface contracts and their facade-owned implementations.
/// This explicit bootstrap keeps core independent of its own compiler/backend.
pub struct BootstrapBindings {
    /// Module constants, implementation traits, raw ABI, wrappers and interface identities.
    /// Support paths resolve to the crate that includes this half.
    pub abi: String,
    /// Concrete-object thunks and implementation projections with SDK-local support paths.
    pub implementation: String,
}

/// Emits built-in interfaces and automatic scalar records from the typed backend.
/// Source-level IDL metadata and open templates are outside the allocation-free
/// core bootstrap contract.
/// Each built-in half resolves generated support through its including crate.
pub fn generate_bootstrap(graph: &ResolvedModules, module_name: &str) -> Result<BootstrapBindings, GenerateError> {
    with_generation_worker(GeneratePhase::Bootstrap, || generate_bootstrap_inner(graph, module_name))
}

/// Keeps bootstrap lowering, formatting and syntax destruction on one worker.
fn generate_bootstrap_inner(graph: &ResolvedModules, module_name: &str) -> Result<BootstrapBindings, GenerateError> {
    let paths = RustModulePaths::default();
    let batch = GenerationBatch::bootstrap(graph, &paths);
    let mut generation = Generation::new(&batch, syn::parse_quote!(crate));
    let module = graph.module(module_name).ok_or_else(|| GenerateError::new("bootstrap module is absent"))?;
    if !module.templates().is_empty() {
        return Err(GenerateError::new("bootstrap cannot contain open templates"));
    }
    let mut abi = module_header(&mut generation, module, false)?;
    let mut implementation = String::new();
    for declaration in module.declarations() {
        if let Some(binding) = supplied_template(&generation, declaration) {
            abi.push_str(&format_rust(value::supplied_enum_alias(&mut generation, module, declaration, binding)?)?);
            continue;
        }
        match &declaration.kind {
            DeclarationKind::Interface(_) => {
                let ancestry = interface_metadata::ancestry(&generation, module, declaration)?;
                let parts = interface_parts(&mut generation, module, declaration, &ancestry)?;
                abi.push_str(&format_rust(parts.abi)?);
                implementation.push_str(&format_rust(parts.implementation)?);
            }
            DeclarationKind::Struct(record)
                if record.persistence == crate::PersistencePolicy::Automatic && record.fields.iter().all(|field| matches!(field.ty, IdlType::Scalar(_))) =>
            {
                let identity = module.declaration(&declaration.name).expect("resolved bootstrap declaration");
                abi.push_str(&value::generate_aggregate(&mut generation, module, declaration, identity)?);
                abi.push_str(&format_rust(binding_proof(&rust_ident(&declaration.name)?, identity.rust_binding))?);
                if crate::standard::runtime_module(module_name).is_some() {
                    implementation.push_str(&format_rust(generate_value_metadata(&generation, module, declaration, false)?)?);
                    implementation.push_str(&persisted::generate_field_support(&mut generation, module, declaration, identity)?);
                }
            }
            _ => {
                return Err(GenerateError::new(
                    "bootstrap values must be automatic-persistence structs with only built-in scalar fields",
                ));
            }
        }
    }
    abi.push_str(&format_rust(generation.bindings.assertions(&generation.support))?);
    Ok(BootstrapBindings { abi, implementation })
}

/// Emits nonretainable adapters for the mutable built-in serialization sessions.
/// They share the owned implementation's exact ABI and wire validation, while borrowing
/// stack-owned NCB buffers without allocating or allowing retained capabilities.
pub fn generate_scoped_serialization_adapters(graph: &ResolvedModules, module_name: &str) -> Result<String, GenerateError> {
    with_generation_worker(GeneratePhase::ScopedSerialization, || {
        let paths = RustModulePaths::default();
        let batch = GenerationBatch::bootstrap(graph, &paths);
        let mut generation = Generation::new(&batch, syn::parse_quote!(crate));
        let module = graph.module(module_name).ok_or_else(|| GenerateError::new("serialization module is absent"))?;
        let mut output = String::new();
        for declaration in module.declarations() {
            if !matches!(declaration.name.as_str(), "ISerializer" | "IDeserializer" | "IObjectWriter" | "IObjectReader") {
                continue;
            }
            let ancestry = interface_metadata::ancestry(&generation, module, declaration)?;
            // A scoped prefix must be supplied by a known scoped implementation,
            // so inherited slots never recover an owned or wrong-policy receiver.
            for projection in ancestry.iter().skip(1) {
                if !matches!(
                    projection.identity.qualified_name.as_str(),
                    "neocogi.com.serialization.ISerializer" | "neocogi.com.serialization.IDeserializer"
                ) {
                    return Err(GenerateError::new("scoped object adapters require a built-in scoped format base"));
                }
            }
            let plan = interface_plan(&mut generation, module, declaration, &ancestry)?;
            let parts = crate::codegen::expand_scoped_interface_parts(plan, &generation.support).map_err(|error| GenerateError::new(error.to_string()))?;
            output.push_str(&format_rust(parts.implementation)?);
        }
        Ok(output)
    })
}

/// Emits one module after validating backend mappings against its semantic graph.
/// Generated support paths are absolute: local IDL declarations such as Option,
/// Some and None must remain application names, never capture Rust scaffolding.
fn generate_module<'a>(
    graph: &mut Generation<'a>,
    module: &'a ResolvedModule,
    mut source_map: Option<&mut crate::RustSourceMap>,
) -> Result<String, GenerateError> {
    let mut source = module_header(graph, module, true)?;
    source.push_str(&format_rust(reachable_metadata::module_names(graph, module)?)?);
    let mut line_offset = 0;
    if let Some(map) = source_map.as_deref_mut() {
        mapping::map_header(&source, module, map)?;
        line_offset = source.lines().count();
    }
    let mut unlinked = unlinked_metadata::Definitions::default();
    for (index, origin) in module.declarations().iter().enumerate() {
        // Both pieces are already formatted Rust. Map the completed declaration
        // once, so its associated metadata and deep initializers share its cause.
        let declaration = generate_declaration(graph, module, origin, index, &mut unlinked)?;
        // Keep declarations visibly separated so generated files remain useful
        // during diagnostics, reviews, and editor navigation.
        source.push('\n');
        if let Some(map) = source_map.as_deref_mut() {
            line_offset += 1;
            mapping::map_declaration(&declaration, line_offset, origin, declaration_origin(graph, origin), map)?;
            line_offset += declaration.lines().count();
        }
        source.push_str(&declaration);
    }
    unlinked.emit(graph, &mut source, source_map, line_offset)?;
    // Checks follow the mapped declarations so their addition cannot move the
    // authored-source ranges. The diagnostic itself names both selected owners.
    source.push_str(&format_rust(graph.bindings.assertions(&graph.support))?);
    Ok(source)
}

/// Formats the contract header once for ordinary emission and core bootstrap.
fn module_header(graph: &mut Generation<'_>, module: &ResolvedModule, import_provider_tables: bool) -> Result<String, GenerateError> {
    let imports = generate_imports(graph, module, import_provider_tables)?;
    let dependency_exports = graph.paths.dependency_exports(graph.graph)?;
    let value_alloc = module
        .declarations()
        .iter()
        .filter_map(|declaration| {
            graph
                .graph
                .values
                .definitions
                .get(&module.declaration(&declaration.name).expect("resolved declaration").qualified_name)
        })
        .flat_map(|definition| &definition.fields)
        .any(needs_value_allocation)
        .then(|| quote! { extern crate alloc; });
    let nc = &graph.support;
    // A method-only carrier need not instantiate an ordinary stored enum.
    // Check the bundled case order even in a module with no such value alias.
    let result_proof = module
        .declarations()
        .iter()
        .any(|declaration| matches!(&declaration.kind, DeclarationKind::Interface(interface) if interface.methods.iter().any(crate::Method::is_fallible)))
        .then(|| {
            let witness = Literal::byte_string(neocogi_com::ComResult::<(), neocogi_com::NcStatus>::__NC_IDL_TEMPLATE);
            quote! {
                const _: () = ::core::assert!(
                    ::core::matches!(#nc::ComResult::<(), #nc::NcStatus>::__NC_IDL_TEMPLATE, #witness),
                    "IDL binding mismatch for supplied template ComResult",
                );
            }
        });
    let module_id = guid_literal(nc, module.module_id);
    let fingerprint = module.abi_fingerprint.iter().copied();
    let module_name = Literal::string(&module.name().to_string());
    let tokens = quote! {
        // This file is generated by neocogi-idl. Edit the .ncidl source.
        #value_alloc
        #result_proof
        #imports
        #dependency_exports

        /// Stable logical identity of this generated contract module.
        pub const MODULE_ID: #nc::NcGuid = #module_id;

        /// Transitive canonical ABI fingerprint of this generated module.
        pub const ABI_FINGERPRINT: [::core::primitive::u8; 32] = [#(#fingerprint),*];

        /// Exact dotted module name derived from the normalized IDL path.
        pub const MODULE_NAME: &::core::primitive::str = #module_name;


    };
    let mut source = String::from("// This file is generated by neocogi-idl. Edit the .ncidl source.\n\n");
    source.push_str(&format_rust(tokens)?);
    Ok(source)
}

/// Completes one ordinary interface with authoring metadata derived from its bound graph.
fn generate_interface_metadata<'a>(
    graph: &Generation<'a>,
    module: &'a ResolvedModule,
    declaration: &'a Declaration,
    ancestry: &[interface_metadata::Projection<'_>],
    unlinked: &mut unlinked_metadata::Definitions<'a>,
) -> Result<String, GenerateError> {
    let nc = &graph.support;
    let interface_member = rust_ident(crate::metadata_names::INTERFACE_METADATA_MEMBER)?;
    let names_member = rust_ident(crate::metadata_names::MODULE_NAMES_MEMBER)?;
    let abi_name = format!("{}{}", declaration.name, NcComInterfaceCompanion::Abi.suffix());
    let abi = rust_ident(&abi_name)?;
    let declaration_identity = module.declaration(&declaration.name).expect("resolved interface identity");
    let qualified_name = Literal::string(&declaration_identity.qualified_name);
    let identity = interface_metadata::identity(nc, declaration_identity);
    let chain = ancestry.iter().map(|row| interface_metadata::identity(nc, row.identity));
    let rust_abi = Literal::string(&public_rust_path(graph, module, &abi_name)?);
    let root = ResolvedDeclaration {
        module,
        declaration,
        identity: declaration_identity,
    };
    let mut methods = Vec::new();
    for owner in method_metadata::declaring_interfaces(graph, root)? {
        let DeclarationKind::Interface(interface) = &owner.declaration.kind else {
            unreachable!("method metadata walk retains only interfaces");
        };
        methods.extend(unlinked.methods(owner, interface.methods.len())?);
    }
    let values = reachable_metadata::definitions(graph, root)?
        .into_iter()
        .map(|value| unlinked.value(graph, value))
        .collect::<Result<Vec<_>, _>>()?;
    format_rust(quote! {
        impl #abi {
            /// Callable interface identity, inherited methods and reachable value definitions.
            pub const #interface_member: #nc::idl_metadata::InterfaceMetadata = #nc::idl_metadata::InterfaceMetadata {
                qualified_name: #qualified_name,
                identity: #identity,
                chain: &[#(#chain),*],
                rust_abi: #rust_abi,
                methods: &[#(#methods),*],
                values: &[#(&self::#values),*],
                names: &self::#names_member,
            };
        }
    })
}

/// The SDK implements the definition trait on the core-owned runtime value.
/// Ordinary generated values also expose their inherent metadata constant.
fn generate_value_metadata(graph: &Generation<'_>, module: &ResolvedModule, declaration: &Declaration, inherent: bool) -> Result<TokenStream, GenerateError> {
    let nc = &graph.support;
    let value_member = rust_ident(crate::metadata_names::VALUE_METADATA_MEMBER)?;
    let name = rust_ident(&declaration.name)?;
    let rust_type = public_rust_path(graph, module, &declaration.name)?;
    let descriptor = value_metadata(graph, module, declaration, &rust_type, true)?;
    let definition = metadata_definition_ident(&declaration.name)?;
    let inherent = inherent.then(|| {
        quote! {
            impl #name {
                /// Source-level declaration shape and public Rust payload name, generated by IDL.
                pub const #value_member: #nc::idl_metadata::TypeMetadata = #definition;
            }
        }
    });
    Ok(quote! {
        #[allow(non_upper_case_globals)]
        static #definition: #nc::idl_metadata::TypeMetadata = #descriptor;
        #inherent
        #[doc = "The definition is emitted from this exact bound declaration and signed dependency graph."]
        unsafe impl #nc::idl_metadata::__NcIdlDefinition for #name {
            const DEFINITION: &'static #nc::idl_metadata::TypeMetadata = &#definition;
        }
    })
}

/// Materializes a resolved definition as data, without requiring a Rust dependency
/// on the package of a transitively referenced value.
fn value_metadata(
    graph: &Generation<'_>,
    module: &ResolvedModule,
    declaration: &Declaration,
    rust_type: &str,
    linked: bool,
) -> Result<TokenStream, GenerateError> {
    let nc = &graph.support;
    let identity = module.declaration(&declaration.name).expect("resolved declaration");
    let id = guid_literal(nc, identity.id);
    let abi_signature = signature_literal(identity.abi_signature);
    let inline_schema = supplied_enum_schema(graph, module, declaration, linked)?;
    let qualified_name = Literal::string(&identity.qualified_name);
    let rust_type = Literal::string(rust_type);
    let shape = match &declaration.kind {
        DeclarationKind::Struct(record) => {
            let fields = field_metadata(graph, module, &record.fields, linked)?;
            quote! { #nc::idl_metadata::TypeShape::Struct(&[#(#fields),*]) }
        }
        DeclarationKind::Enum(enumeration) => {
            let mut variants = Vec::new();
            let mut previous = -1;
            for variant in &enumeration.variants {
                let tag = variant.discriminant.unwrap_or(previous + 1);
                previous = tag;
                let variant_name = Literal::string(&variant.name);
                let fields = match &variant.fields {
                    VariantFields::Unit => Vec::new(),
                    VariantFields::Named(fields) => field_metadata(graph, module, fields, linked)?,
                    VariantFields::Tuple(types) => types
                        .iter()
                        .enumerate()
                        .map(|(index, ty)| {
                            let field = Literal::string(&index.to_string());
                            let ty = value_type_metadata_with_links(graph, module, ty, linked)?;
                            Ok(quote! { #nc::idl_metadata::FieldMetadata { name: #field, ty: #ty } })
                        })
                        .collect::<Result<Vec<_>, GenerateError>>()?,
                };
                let payload = match &variant.fields {
                    VariantFields::Unit => quote! { Unit },
                    VariantFields::Tuple(_) => quote! { Tuple },
                    VariantFields::Named(_) => quote! { Named },
                };
                variants.push(quote! {
                    #nc::idl_metadata::VariantMetadata {
                        name: #variant_name, tag: #tag, payload: #nc::idl_metadata::VariantPayload::#payload, fields: &[#(#fields),*],
                    }
                });
            }
            if enumeration.has_payload() {
                quote! { #nc::idl_metadata::TypeShape::Enum(&[#(#variants),*]) }
            } else {
                let repr = metadata_enum_scalar(nc, enumeration.repr);
                quote! { #nc::idl_metadata::TypeShape::NumericEnum { repr: #repr, variants: &[#(#variants),*] } }
            }
        }
        DeclarationKind::BitEnum(bit_enum) => {
            let flags = bit_enum
                .flags
                .iter()
                .map(|flag| {
                    let name = Literal::string(&flag.name);
                    let value = flag.value;
                    quote! { #nc::idl_metadata::FlagMetadata { name: #name, value: #value } }
                })
                .collect::<Vec<_>>();
            let repr = metadata_enum_scalar(nc, bit_enum.repr);
            quote! { #nc::idl_metadata::TypeShape::BitEnum { repr: #repr, flags: &[#(#flags),*] } }
        }
        DeclarationKind::Interface(_) => unreachable!("interfaces are handled separately"),
    };
    Ok(
        quote! { #nc::idl_metadata::TypeMetadata { id: #id, abi_signature: #abi_signature, qualified_name: #qualified_name, rust_type: #rust_type, shape: #shape, inline_schema: #inline_schema } },
    )
}

/// Applies the provider's structural saved-field rule to the resolved arguments.
fn supplied_enum_schema(graph: &Generation<'_>, module: &ResolvedModule, declaration: &Declaration, linked: bool) -> Result<TokenStream, GenerateError> {
    use neocogi_com::NcInlineEnumSchema;
    let nc = &graph.support;
    let Some(supplied) = supplied_template(graph, declaration) else {
        return Ok(quote! { ::core::option::Option::None });
    };
    if value::supplied_enum_borrows(graph, declaration) {
        return Ok(quote! { ::core::option::Option::None });
    }
    let instance = declaration.specialization.as_ref().expect("supplied enum is specialized");
    let argument = |index: usize| value_type_metadata_with_links(graph, module, &instance.arguments[index], linked);
    let schema = match supplied.schema {
        NcInlineEnumSchema::Option => {
            let value = argument(0)?;
            quote! { #nc::idl_metadata::ValueType::Option(&#value) }
        }
        NcInlineEnumSchema::Result => {
            let value = argument(0)?;
            let error = argument(1)?;
            quote! { #nc::idl_metadata::ValueType::Result(&#value, &#error) }
        }
    };
    Ok(quote! { ::core::option::Option::Some(#schema) })
}

/// Names one static directly, so local recursive definitions never form a const cycle.
fn metadata_definition_ident(name: &str) -> Result<Ident, GenerateError> {
    rust_ident(&format!("{}{name}", crate::metadata_names::DEFINITION_PREFIX))
}

/// Selects a Rust provider for the actual bound template of a closed declaration.
fn supplied_template(graph: &Generation<'_>, declaration: &Declaration) -> Option<crate::standard::SuppliedTemplate> {
    let key = declaration.specialization.as_ref()?.template.binding.declaration()?;
    crate::standard::supplied_template(graph.graph.modules()[key.module].name(), &key.name)
}

fn metadata_enum_scalar(nc: &syn::Path, repr: EnumRepr) -> TokenStream {
    let variant = match repr {
        EnumRepr::U8 => quote! { U8 },
        EnumRepr::U16 => quote! { U16 },
        EnumRepr::U32 => quote! { U32 },
        EnumRepr::I8 => quote! { I8 },
        EnumRepr::I16 => quote! { I16 },
        EnumRepr::I32 => quote! { I32 },
    };
    quote! { #nc::idl_metadata::ScalarType::#variant }
}

/// Keeps authoring metadata on the same public Rust import path as generated contracts.
fn public_rust_path(graph: &Generation<'_>, module: &ResolvedModule, name: &str) -> Result<String, GenerateError> {
    let module_name = module.name().to_string();
    let path = match crate::standard::runtime_module(&module_name) {
        Some(module) => {
            let sdk = graph.paths.sdk_path()?;
            let module = rust_ident(module)?;
            syn::parse_quote!(#sdk::#module)
        }
        None => graph.paths.path(&module_name)?,
    };
    let mut parts = path.segments.iter().map(|segment| segment.ident.to_string()).collect::<Vec<_>>();
    parts.push(name.to_owned());
    let result = parts.join("::");
    // The declaration suffix is part of the transported path and its byte limit.
    neocogi_com::validate_rust_path(&result).map_err(|error| GenerateError::new(format!("invalid public Rust path {result:?}: {error}")))?;
    Ok(result)
}

/// Emits structural value metadata from an already bound field type.
fn value_type_metadata(graph: &Generation<'_>, module: &ResolvedModule, ty: &IdlType) -> Result<TokenStream, GenerateError> {
    value_type_metadata_with_links(graph, module, ty, false)
}

fn value_type_metadata_with_links(graph: &Generation<'_>, module: &ResolvedModule, ty: &IdlType, linked: bool) -> Result<TokenStream, GenerateError> {
    let nc = &graph.support;
    match ty {
        IdlType::Unit => Ok(quote! { #nc::idl_metadata::ValueType::Unit }),
        IdlType::String => Ok(quote! { #nc::idl_metadata::ValueType::Text }),
        IdlType::Scalar(scalar) => {
            use crate::ScalarType;
            let variant = match scalar {
                ScalarType::Bool => quote! { Bool },
                ScalarType::I8 => quote! { I8 },
                ScalarType::I16 => quote! { I16 },
                ScalarType::I32 => quote! { I32 },
                ScalarType::I64 => quote! { I64 },
                ScalarType::U8 => quote! { U8 },
                ScalarType::U16 => quote! { U16 },
                ScalarType::U32 => quote! { U32 },
                ScalarType::U64 => quote! { U64 },
                ScalarType::F32 => quote! { F32 },
                ScalarType::F64 => quote! { F64 },
                ScalarType::Guid => quote! { Guid },
                ScalarType::Status => quote! { Status },
            };
            Ok(quote! { #nc::idl_metadata::ValueType::Scalar(#nc::idl_metadata::ScalarType::#variant) })
        }
        IdlType::Named(name) if name.is_str() => Ok(quote! { #nc::idl_metadata::ValueType::Text }),
        IdlType::Named(name) => {
            if let Some(target) = interface_metadata::intrinsic(name) {
                let signature = target.identity_tokens(nc);
                return Ok(quote! { #nc::idl_metadata::ValueType::Object(#signature) });
            }
            let resolved = resolve(graph, module, name)?;
            if matches!(resolved.declaration.kind, DeclarationKind::Interface(_)) {
                let signature = interface_metadata::identity(nc, resolved.identity);
                return Ok(quote! { #nc::idl_metadata::ValueType::Object(#signature) });
            }
            let id = guid_literal(nc, resolved.identity.id);
            let abi_signature = signature_literal(resolved.identity.abi_signature);
            if !linked {
                return Ok(quote! { #nc::idl_metadata::ValueType::Named(#nc::idl_metadata::NamedValue::for_inspection(#id, #abi_signature)) });
            }
            let definition = if resolved.module.name() == module.name() {
                let target = metadata_definition_ident(&resolved.declaration.name)?;
                quote! { &self::#target }
            } else if supplied_template(graph, resolved.declaration).is_some() {
                // A core Rust type can denote more than one closed IDL value.
                // Verify the metadata at its supplying declaration, not on that Rust type.
                let owner = graph.dependency_path(&resolved.module.name().to_string())?;
                let target = metadata_definition_ident(&resolved.declaration.name)?;
                let uuid = resolved.identity.id.to_uuid_bytes();
                let signature = resolved.identity.abi_signature;
                let mismatch = format!("IDL binding mismatch for supplied value metadata {}", resolved.identity.qualified_name);
                quote! { const {
                    ::core::assert!(::core::matches!(#owner::#target.id.to_uuid_bytes(), [#(#uuid),*]), #mismatch);
                    ::core::assert!(::core::matches!(*#owner::#target.abi_signature, [#(#signature),*]), #mismatch);
                    &#owner::#target
                } }
            } else {
                let owner = graph.dependency_path(&resolved.module.name().to_string())?;
                let target = rust_ident(&resolved.declaration.name)?;
                quote! { <#owner::#target as #nc::idl_metadata::__NcIdlDefinition>::DEFINITION }
            };
            // The link uses the already bound supplier's signed definition,
            // including the closed dependency graph used to produce the digest.
            Ok(quote! { #nc::idl_metadata::ValueType::Named(unsafe { #nc::idl_metadata::NamedValue::__generated(#id, #abi_signature, #definition) }) })
        }
        IdlType::ComArc(value) | IdlType::ComWeak(value) | IdlType::ComBox(value) => {
            let signature = interface_metadata::target(graph, module, value)?.identity_tokens(nc);
            let variant = match ty {
                IdlType::ComArc(_) => quote! { Object },
                IdlType::ComWeak(_) => quote! { WeakObject },
                _ => quote! { BoxedObject },
            };
            Ok(quote! { #nc::idl_metadata::ValueType::#variant(#signature) })
        }
        IdlType::Vector(value) => {
            let value = value_type_metadata_with_links(graph, module, value, linked)?;
            Ok(quote! { #nc::idl_metadata::ValueType::Sequence(&#value) })
        }
        IdlType::Array { element, len } => {
            let element = value_type_metadata_with_links(graph, module, element, linked)?;
            let len = Literal::u32_unsuffixed(*len);
            Ok(quote! { #nc::idl_metadata::ValueType::Array(&#element, #len) })
        }
        IdlType::Borrowed(value) | IdlType::BorrowedMut(value) => {
            let mutable = matches!(ty, IdlType::BorrowedMut(_));
            let interface = interface_metadata::target(graph, module, value)?.identity_tokens(nc);
            Ok(quote! { #nc::idl_metadata::ValueType::BorrowedObject { interface: #interface, mutable: #mutable } })
        }
        IdlType::UnsizedSlice(_) | IdlType::Slice(_) | IdlType::OutputSlice(_) => {
            Err(GenerateError::new("call-only type requires explicit method ownership metadata"))
        }
    }
}

/// Pairs authored field names with their canonical resolved structural types.
fn field_metadata(graph: &Generation<'_>, module: &ResolvedModule, fields: &[crate::Field], linked: bool) -> Result<Vec<TokenStream>, GenerateError> {
    let nc = &graph.support;
    fields
        .iter()
        .map(|field| {
            let name = Literal::string(&field.name);
            let ty = value_type_metadata_with_links(graph, module, &field.ty, linked)?;
            Ok(quote! { #nc::idl_metadata::FieldMetadata { name: #name, ty: #ty } })
        })
        .collect()
}

/// Detects explicit String/Vec spellings in this module's normalized field graph.
/// COM object methods and named imported fields do not themselves require alloc.
fn needs_value_allocation(value: &crate::ValueType) -> bool {
    // Named fields use the referenced declaration's public Rust type. Only
    // storage spelled inside this module requires its own alloc import.
    match value {
        crate::ValueType::Text | crate::ValueType::Sequence(_) => true,
        crate::ValueType::Array(value, _) => needs_value_allocation(value),
        _ => false,
    }
}

/// Generates authored imports through accessible typed dependency paths.
fn generate_imports(graph: &mut Generation<'_>, module: &ResolvedModule, import_provider_tables: bool) -> Result<TokenStream, GenerateError> {
    let imports = module.imports().iter().map(|import| {
        // Imports already name an exact admitted module/declaration. Open
        // template imports were consumed by specialization and are not Rust types.
        let resolved = graph
            .graph
            .resolve_import(import)
            .ok_or_else(|| GenerateError::new("resolved import lost its declaration"))?;
        let mut selected = selection::named_rust_path(graph, module, resolved, false)?;
        let provider_table = format!("{}{}", resolved.declaration.name, NcComInterfaceCompanion::VTableFor.suffix());
        let names = crate::rust_names::declaration_names(resolved.declaration)
            .filter(|name| import_provider_tables || !matches!(resolved.declaration.kind, DeclarationKind::Interface(_)) || *name != provider_table)
            .map(|name| rust_ident(&name))
            .collect::<Result<Vec<_>, _>>()?;
        let origin = origin_docs(&[], &import.span);
        if names.len() == 1 {
            return Ok(quote! { #origin pub use #selected; });
        }
        // Keep the checked supplying route, including transitive/raw facade
        // components. Each generated group belongs to one authored identifier.
        selected.segments.pop();
        selected.segments.pop_punct();
        Ok(quote! { #origin pub use #selected::{#(#names),*}; })
    });
    let imports = imports.collect::<Result<Vec<_>, GenerateError>>()?;
    Ok(quote! { #(#imports)* })
}

/// Generates one public declaration from its resolved source-order identity.
fn generate_declaration<'a>(
    graph: &mut Generation<'a>,
    module: &'a ResolvedModule,
    declaration: &'a Declaration,
    source_index: usize,
    unlinked: &mut unlinked_metadata::Definitions<'a>,
) -> Result<String, GenerateError> {
    let identity = module
        .declaration_identities()
        .get(source_index)
        .ok_or_else(|| GenerateError::new("resolved declaration order does not match its source module"))?;
    if let Some(supplied) = supplied_template(graph, declaration) {
        return value::generate_supplied_value(graph, module, declaration, supplied);
    }
    if borrowed_enum(declaration) {
        return value::generate_borrowed_enum(graph, module, declaration, identity);
    }
    let mut output = match &declaration.kind {
        DeclarationKind::Struct(_) => value::generate_aggregate(graph, module, declaration, identity),
        DeclarationKind::Enum(enumeration) if enumeration.has_payload() => value::generate_aggregate(graph, module, declaration, identity),
        DeclarationKind::Enum(_) | DeclarationKind::BitEnum(_) => value::generate_scalar(graph, declaration, identity),
        DeclarationKind::Interface(_) => {
            let ancestry = interface_metadata::ancestry(graph, module, declaration)?;
            let parts = interface_parts(graph, module, declaration, &ancestry)?;
            let abi = parts.abi;
            let implementation = parts.implementation;
            let mut output = format_rust(quote! { #abi #implementation })?;
            output.push_str(&generate_interface_metadata(graph, module, declaration, &ancestry, unlinked)?);
            return Ok(output);
        }
    }?;
    output.push_str(&format_rust(binding_proof(&rust_ident(&declaration.name)?, identity.rust_binding))?);
    output.push_str(&format_rust(generate_value_metadata(graph, module, declaration, true)?)?);
    output.push_str(&persisted::generate_field_support(graph, module, declaration, identity)?);
    Ok(output)
}

/// Emits the build-only proof on the actual generated value or interface marker.
fn binding_proof(name: &syn::Ident, binding: [u8; 32]) -> TokenStream {
    quote! {
        impl #name {
            #[doc(hidden)]
            pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [#(#binding),*];
        }
    }
}

/// Formats ordinary generated Rust syntax with stable, human-readable layout.
fn format_rust(tokens: TokenStream) -> Result<String, GenerateError> {
    // The public generation boundary already owns this worker's stack. Keep
    // tokens and syntax local through printing and destruction, without nested
    // workers or a redundant token-to-text transport between compiler stages.
    let syntax = syn::parse2(tokens).map_err(|error| GenerateError::new(format!("generated invalid Rust syntax: {error}")))?;
    Ok(prettyplease::unparse(&syntax))
}

/// Emits both interface halves from one resolved ownership plan. The backend
/// does not parse implementation Rust wrappers to recover the contract it just received.
fn interface_parts(
    graph: &mut Generation<'_>,
    module: &ResolvedModule,
    declaration: &Declaration,
    ancestry: &[interface_metadata::Projection<'_>],
) -> Result<crate::codegen::InterfaceExpansion, GenerateError> {
    let plan = interface_plan(graph, module, declaration, ancestry)?;
    let marker = rust_ident(&format!("{}{}", declaration.name, NcComInterfaceCompanion::Abi.suffix()))?;
    let identity = module.declaration(&declaration.name).expect("interface plan checked declaration identity");
    let mut parts = crate::codegen::expand_interface_parts_with_path(plan, &graph.support).map_err(|error| GenerateError::new(error.to_string()))?;
    parts.abi.extend(binding_proof(&marker, identity.rust_binding));
    Ok(parts)
}

/// Builds the authoritative callable plan before selecting implementation storage.
fn interface_plan(
    graph: &mut Generation<'_>,
    module: &ResolvedModule,
    declaration: &Declaration,
    ancestry: &[interface_metadata::Projection<'_>],
) -> Result<crate::codegen::model::InterfacePlan, GenerateError> {
    use crate::codegen::model::InterfacePlan;
    let DeclarationKind::Interface(interface) = &declaration.kind else {
        return Err(GenerateError::new("interface emission requires a callable declaration"));
    };
    let identity = module
        .declaration(&declaration.name)
        .ok_or_else(|| GenerateError::new("bound interface lost its identity"))?;
    let methods = lower::methods(graph, module, &interface.methods)?;
    let name = rust_ident(&declaration.name)?;
    use syn::parse::Parser;
    let docs = syn::Attribute::parse_outer
        .parse2(declaration_docs(graph, declaration))
        .map_err(|error| GenerateError::new(error.to_string()))?;
    let bases = interface
        .bases
        .iter()
        .map(|base| {
            let bound = resolve(graph, module, base)?;
            let tokens = named_rust_type(graph, module, bound, false)?;
            syn::parse2(tokens).map_err(|error| GenerateError::new(error.to_string()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let plan = InterfacePlan {
        name,
        visibility: syn::parse_quote!(pub),
        docs,
        id: identity.id,
        signature: identity.abi_signature,
        threading: interface.threading,
        requires_exclusive: ancestry.iter().any(|projection| projection.requires_exclusive),
        bases,
        inherited_projections: ancestry.iter().filter_map(|row| row.parent).collect(),
        scoped_prefixes: interface_metadata::scoped_prefixes(graph, module, declaration)?,
        methods,
    };
    Ok(plan)
}

/// Converts one Rust-like variant identifier into a stable snake-case name.
fn snake_case(value: &str) -> String {
    let characters = value.chars().collect::<Vec<_>>();
    let mut result = String::new();
    for (index, character) in characters.iter().copied().enumerate() {
        if character.is_uppercase() {
            let previous = index.checked_sub(1).and_then(|previous| characters.get(previous)).copied();
            let next = characters.get(index + 1).copied();
            if !result.is_empty()
                && !result.ends_with('_')
                && (previous.is_some_and(|value| value.is_lowercase() || value.is_numeric()) || next.is_some_and(char::is_lowercase))
            {
                result.push('_');
            }
            result.extend(character.to_lowercase());
        } else {
            result.push(character);
        }
    }
    result
}

/// Lowers one copied aggregate field or payload type.
fn value_type(graph: &mut Generation<'_>, module: &ResolvedModule, ty: &IdlType) -> Result<TokenStream, GenerateError> {
    match ty {
        IdlType::Unit => Ok(quote! { () }),
        IdlType::Scalar(value) => scalar(&graph.support, *value),
        IdlType::Named(name) => {
            let resolved = resolve(graph, module, name)?;
            match resolved.declaration.kind {
                DeclarationKind::Struct(_) | DeclarationKind::BitEnum(_) | DeclarationKind::Enum(_) => named_rust_type(graph, module, resolved, false),
                _ => Err(GenerateError::new(format!("{} is not a copied value declaration", name.rust_path()))),
            }
        }
        IdlType::Array { element, len } => {
            let element = value_type(graph, module, element)?;
            let len = Literal::u32_unsuffixed(*len);
            Ok(quote! { [#element; #len] })
        }
        _ => Err(GenerateError::new("borrowed and string types cannot occupy copied aggregate storage")),
    }
}

/// Resolves a type through the semantic graph with an internal-invariant error.
fn resolve<'a>(graph: &Generation<'a>, module: &ResolvedModule, name: &NamedType) -> Result<ResolvedDeclaration<'a>, GenerateError> {
    graph
        .graph
        .resolve_declaration(name)
        .ok_or_else(|| GenerateError::new(format!("resolved module {} lost type mapping for {}", module.name(), name.rust_path())))
}

/// Generates doc attributes while preserving authored text exactly.
fn docs(lines: &[String]) -> TokenStream {
    // Rust's canonical doc-comment spelling contains one space after `///`.
    // The leading space in the attribute value lets the syntax-aware printer
    // recover that spelling instead of producing a visually cramped comment.
    let lines = lines.iter().map(|line| Literal::string(&format!(" {line}")));
    quote! { #(#[doc = #lines])* }
}

/// Converts one validated IDL identifier into a Rust token identifier.
fn rust_ident(value: &str) -> Result<Ident, GenerateError> {
    syn::parse_str::<Ident>(value).map_err(|_| GenerateError::new(format!("IDL identifier {value:?} is not a Rust identifier")))
}

/// Emits a field-wise GUID expression independent of host byte order.
fn guid_literal(nc: &syn::Path, value: neocogi_com::NcGuid) -> TokenStream {
    let (data1, data2, data3, data4) = value.fields();
    quote! { #nc::NcGuid::from_fields(#data1, #data2, #data3, [#(#data4),*]) }
}

/// Emits one complete SHA-256 digest as a fixed Rust byte array.
fn signature_literal(value: [u8; 32]) -> Literal {
    Literal::byte_string(&value)
}

/// The repr attribute requires a bare integer identifier. Use the very
/// same spelling for the qualified primitive in raw fields and wrappers.
fn enum_repr_ident(value: EnumRepr) -> Ident {
    let primitive = match value {
        EnumRepr::U8 => "u8",
        EnumRepr::U16 => "u16",
        EnumRepr::U32 => "u32",
        EnumRepr::I8 => "i8",
        EnumRepr::I16 => "i16",
        EnumRepr::I32 => "i32",
    };
    Ident::new(primitive, proc_macro2::Span::call_site())
}

/// Selects the core primitive independently of aliases in the consumer's scope.
fn enum_repr(value: EnumRepr) -> TokenStream {
    let primitive = enum_repr_ident(value);
    quote! { ::core::primitive::#primitive }
}

/// Binds an IDL built-in to its actual owner, never an ambient Rust alias.
/// Caller-authored native Rust field types do not pass through this selection.
fn scalar(nc: &syn::Path, value: crate::ScalarType) -> Result<TokenStream, GenerateError> {
    use crate::ScalarType;
    match value {
        ScalarType::Guid => Ok(quote! { #nc::NcGuid }),
        ScalarType::Status => Ok(quote! { #nc::NcStatus }),
        ScalarType::Bool
        | ScalarType::I8
        | ScalarType::I16
        | ScalarType::I32
        | ScalarType::I64
        | ScalarType::U8
        | ScalarType::U16
        | ScalarType::U32
        | ScalarType::U64
        | ScalarType::F32
        | ScalarType::F64 => {
            let ident = rust_ident(value.as_str())?;
            Ok(quote! { ::core::primitive::#ident })
        }
    }
}

/// Maps the two explicit core-capability spellings to existing COM interface markers.
fn builtin_object_type(nc: &syn::Path, name: &NamedType) -> Option<TokenStream> {
    use crate::binding::{Binding, Intrinsic};
    match name.binding {
        Binding::Intrinsic(Intrinsic::Unknown) => Some(quote! { #nc::IUnknown }),
        Binding::Intrinsic(Intrinsic::Bytes) => Some(quote! { #nc::INcBytesAbi }),
        Binding::Intrinsic(Intrinsic::String) => Some(quote! { #nc::INcStringAbi }),
        _ => None,
    }
}

/// Returns the authored identifier responsible for generated definitions.
///
/// A validated specialization retains its bound template key and the graph
/// retains that template in its owning module. Follow that authoritative key,
/// including across imports, rather than resolving names again or guessing from
/// members (phantom templates can have none). The concrete declaration's span
/// remains the complete application use site for semantic diagnostics.
fn declaration_origin<'a>(graph: &'a Generation<'_>, declaration: &'a Declaration) -> &'a crate::SourceSpan {
    let Some(instance) = &declaration.specialization else {
        return &declaration.span;
    };
    let key = instance.template.binding.declaration().expect("validated specialization has a bound template");
    &graph.graph.modules()[key.module]
        .template(&key.name)
        .expect("validated graph retains the bound template")
        .span
}

/// Documents a concrete declaration and explains generated generic name mangling.
/// Cargo module-name encoding is reversible; specialization UUIDs are identities,
/// not an encoding of source text. Keep the closed spelling beside the Rust name.
fn declaration_docs(graph: &Generation<'_>, declaration: &Declaration) -> TokenStream {
    let origin = origin_docs(&declaration.docs, declaration_origin(graph, declaration));
    let Some(instance) = &declaration.specialization else { return origin };
    let explanation = Literal::string(&format!(
        " Closed IDL type: `{}`. Rust name `{}` appends `Instance` and the closed type's nominal UUID as hexadecimal digits. \
         The UUID derives from the template and argument identities; it is not reversibly mangled source text. \
         Use this closed spelling to interpret the generated name; decoding the UUID cannot recover the type arguments.",
        crate::type_display::application(instance, Some(graph.graph), false),
        declaration.name,
    ));
    quote! { #origin #[doc = #explanation] }
}

/// Adds readable provenance after authored docs, so it survives Rust macro forwarding.
fn origin_docs(lines: &[String], span: &crate::SourceSpan) -> TokenStream {
    let documentation = docs(lines);
    let origin = Literal::string(&format!(" {}", mapping::origin_label(span)));
    quote! { #documentation #[doc = #origin] }
}

/// Emits explicit object ownership using the bound target's exact threading proof.
fn owned_object_type(graph: &mut Generation<'_>, module: &ResolvedModule, ty: &IdlType) -> Result<TokenStream, GenerateError> {
    let (target, wrapper) = match ty {
        IdlType::ComArc(target) => (target, "ComArc"),
        IdlType::ComWeak(target) => (target, "ComWeak"),
        IdlType::ComBox(target) => (target, "ComBox"),
        _ => return Err(GenerateError::new("resolved type is not an object ownership wrapper")),
    };
    let interface = lower::object(graph, module, target)?;
    let nc = &graph.support;
    let wrapper = rust_ident(wrapper)?;
    Ok(quote! { #nc::#wrapper<#interface> })
}

#[cfg(all(test, not(miri)))]
mod traversal_tests;
