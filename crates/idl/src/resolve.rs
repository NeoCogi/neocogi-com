//! Cross-module name resolution, ABI validation, and canonical identities.

mod bind;
#[cfg(test)]
mod call_slots_tests;
use crate::ParseError;
use crate::binding::{Binding, DeclarationKey, Intrinsic};
use crate::model::{ParameterPassing, ReturnPassing};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fmt,
};

use neocogi_com::{NC_COM_ABI_VERSION, NcComDenseEnumMember, NcGuid, guid_from_name, guid_from_qualified_name};

use crate::{
    LabelStyle, IdlType, BitEnum, Declaration, DeclarationKind, Diagnostic, Enum, EnumRepr, Method, Module, NamedType, SourceFile, SourceSpan, Threading,
    VariantFields, sha256::digest,
};

/// UUID namespace reserved for canonical NeoCogi IDL identities.
const NC_IDL_IDENTITY_NAMESPACE: NcGuid = guid_from_qualified_name("neocogi.idl.identity:v1");

/// Stable resolved identity for one declaration.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeclarationIdentity {
    /// Exact dotted qualified name used in descriptions and diagnostics.
    pub qualified_name: String,
    /// Derived or explicitly supplied 128-bit ABI identity.
    pub id: NcGuid,
    /// Tool-computed identity of this declaration in the exact module revision.
    ///
    /// The module fingerprint makes every transitive contract change visible,
    /// while the declaration ID keeps distinct value types distinguishable in
    /// local method and field metadata.
    pub abi_signature: [u8; 32],
    /// Build-only proof of the generated Rust binding.
    pub(crate) rust_binding: [u8; 32],
}

/// Corresponding native and Rust-only proofs, computed in one dependency walk.
#[derive(Clone, Copy, Default)]
pub(crate) struct ContractDigests {
    /// Exact native ABI digest, excluding all Rust-only projections.
    pub(crate) native: [u8; 32],
    /// Exact generated Rust projection, including transitive Rust bindings.
    pub(crate) rust: [u8; 32],
}

/// One exact module dependency after its ABI fingerprint has been resolved.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedDependency {
    /// Logical dotted dependency name.
    pub module_name: String,
    /// Stable identity derived from the dependency module name.
    pub module_id: NcGuid,
    /// Complete dependency ABI fingerprint.
    pub abi_fingerprint: [u8; 32],
}

/// One semantically valid IDL module with canonical ABI identities.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedModule {
    /// Logical name shared by all source parts and bound declarations.
    name: crate::ModuleName,
    /// Original source parts with their logical module and exact paths.
    sources: Vec<SourceFile>,
    /// Nonfatal diagnostics retained for build integrations.
    warnings: Vec<Diagnostic>,
    /// External module declarations retained from the compiler's source inventory.
    externals: Vec<crate::ExternalModule>,
    /// Imports that still name declarations after specialization.
    imports: Vec<crate::Import>,
    /// Bound declarations in the same order as the identity rows.
    definitions: Vec<Declaration>,
    /// Bound open templates, ordered by name.
    templates: Vec<Declaration>,
    /// Stable identity derived from the normalized module name.
    pub module_id: NcGuid,
    /// SHA-256 of the canonical ABI model and exact dependencies.
    pub abi_fingerprint: [u8; 32],
    /// Build-only companion to the public native fingerprint.
    pub(crate) rust_fingerprint: [u8; 32],
    /// Direct dependencies in canonical module-name order.
    pub dependencies: Vec<ResolvedDependency>,
    /// Declaration identities in canonical top-level name order.
    declarations: Vec<DeclarationIdentity>,
}

impl ResolvedModule {
    /// Returns the logical name assigned during parsing.
    pub fn name(&self) -> &crate::ModuleName {
        &self.name
    }

    /// Borrows the original source parts in normalized path order.
    pub fn sources(&self) -> &[SourceFile] {
        &self.sources
    }

    /// Borrows the nonfatal source diagnostics preserved by the compiler.
    pub fn warnings(&self) -> &[Diagnostic] {
        &self.warnings
    }

    /// Borrows external module declarations in canonical module-name order.
    pub fn externals(&self) -> &[crate::ExternalModule] {
        &self.externals
    }

    /// Borrows imports that still name declarations after specialization.
    pub fn imports(&self) -> &[crate::Import] {
        &self.imports
    }

    /// Borrows the bound closed declarations in canonical order.
    pub fn declarations(&self) -> &[Declaration] {
        &self.definitions
    }

    /// Borrows the retained open declarations in canonical order.
    pub fn templates(&self) -> &[Declaration] {
        &self.templates
    }

    /// Borrows the identity rows in the same order as the closed declarations.
    pub fn declaration_identities(&self) -> &[DeclarationIdentity] {
        &self.declarations
    }

    /// Borrows a bound declaration by its exact name.
    pub fn declaration_model(&self, name: &str) -> Option<&Declaration> {
        Some(&self.definitions[crate::declaration_index(&self.definitions, name)?])
    }

    /// Borrows a retained open template by its exact name.
    pub(crate) fn template(&self, name: &str) -> Option<&Declaration> {
        Some(&self.templates[crate::declaration_index(&self.templates, name)?])
    }

    /// Renders the complete ABI fingerprint as lowercase hexadecimal text.
    pub fn fingerprint_hex(&self) -> String {
        // A fixed-size digest always produces exactly sixty-four hexadecimal
        // digits, so reserve its complete output once.
        let mut output = String::with_capacity(self.abi_fingerprint.len() * 2);
        for byte in self.abi_fingerprint {
            use fmt::Write as _;
            write!(output, "{byte:02x}").expect("writing to String cannot fail");
        }
        output
    }

    /// Returns one resolved declaration by its exact source identifier.
    pub fn declaration(&self, name: &str) -> Option<&DeclarationIdentity> {
        Some(self.project(name)?.identity)
    }

    /// Borrows paired rows in the declaration-name order established by expansion.
    fn project(&self, name: &str) -> Option<ResolvedDeclaration<'_>> {
        let index = crate::declaration_index(&self.definitions, name)?;
        Some(ResolvedDeclaration {
            module: self,
            declaration: &self.definitions[index],
            identity: &self.declarations[index],
        })
    }

    /// Prefers a local Rust projection only when its complete canonical name matches.
    /// The final name segment is also the concrete declaration name, including for
    /// specializations whose canonical name uses the template owner's module.
    pub(crate) fn local_projection(&self, canonical: &str) -> Option<ResolvedDeclaration<'_>> {
        let (_, name) = canonical.rsplit_once('.')?;
        let projection = self.project(name)?;
        (projection.identity.qualified_name == canonical).then_some(projection)
    }
}

/// A complete resolved module graph.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedModules {
    /// Modules retained in canonical logical-name and source-content order.
    modules: Vec<ResolvedModule>,
    /// Canonical recursive data graph shared with generated conversion and inspection.
    pub(crate) values: crate::ValueGraph,
}

/// Borrowed declaration selected through one already-validated type path.
#[derive(Clone, Copy, Debug)]
pub struct ResolvedDeclaration<'a> {
    /// Module that owns the selected declaration.
    pub module: &'a ResolvedModule,
    /// Bound declaration retained for kind-specific code generation.
    pub declaration: &'a Declaration,
    /// Stable identity paired with the bound declaration.
    pub identity: &'a DeclarationIdentity,
}

impl ResolvedModules {
    /// Borrows the canonical value graph without a mutable reinstallation route.
    pub fn values(&self) -> &crate::ValueGraph {
        &self.values
    }

    /// Borrows every resolved module in canonical order.
    pub fn modules(&self) -> &[ResolvedModule] {
        &self.modules
    }

    /// Returns one module by its exact dotted logical name.
    pub fn module(&self, name: &str) -> Option<&ResolvedModule> {
        // Graph admission sorts unique logical names by their segments.
        let index = self
            .modules
            .binary_search_by(|module| module.name.segments().iter().map(String::as_str).cmp(name.split('.')))
            .ok()?;
        self.modules.get(index)
    }

    /// Selects this graph's exact bound Rust projection. Source spelling and
    /// imports are never reconstructed here; the name must belong to this graph.
    pub(crate) fn resolve_declaration<'a>(&'a self, name: &NamedType) -> Option<ResolvedDeclaration<'a>> {
        self.project(name.binding.projection()?)
    }

    /// Borrows the exact owner of one surviving authored import. Unlike ordinary
    /// named types, imports already carry an admitted module/declaration pair;
    /// they need no lexical lookup, global fallback or new retained projection.
    pub(crate) fn resolve_import(&self, import: &crate::Import) -> Option<ResolvedDeclaration<'_>> {
        self.module(&import.module)?.project(&import.name)
    }

    /// Borrows one concrete declaration and its already-computed canonical identity.
    fn project(&self, key: &DeclarationKey) -> Option<ResolvedDeclaration<'_>> {
        self.modules.get(key.module)?.project(&key.name)
    }
}

/// Semantic failure found while resolving a complete IDL module graph.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolutionError {
    /// Independent diagnostics sorted by source location and error code when rendered.
    pub diagnostics: Vec<Diagnostic>,
}

impl fmt::Display for ResolutionError {
    /// Renders the structured semantic diagnostic.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut diagnostics = self.diagnostics.iter().collect::<Vec<_>>();
        diagnostics.sort_by(|left, right| left.stable_cmp(right));
        for (index, diagnostic) in diagnostics.into_iter().enumerate() {
            if index != 0 {
                writeln!(formatter)?;
            }
            write!(formatter, "{diagnostic}")?;
        }
        Ok(())
    }
}

impl std::error::Error for ResolutionError {}

/// Failure to admit bundled source or resolve the authored module graph.
///
/// Semantic collectors retain [`ResolutionError`]; an environmental parser
/// failure must never be represented by an empty set of authored diagnostics.
#[derive(Debug)]
pub enum ModuleGraphError {
    /// The compiler-owned dependency could not be parsed.
    BundledSource {
        /// Logical name of the compiler-owned source.
        module: &'static str,
        /// Parser diagnostic or worker failure.
        source: ParseError,
    },
    /// Source-level semantic errors or a build configuration ownership violation.
    Resolution(ResolutionError),
}

impl fmt::Display for ModuleGraphError {
    /// Adds bundled-source context while preserving existing semantic rendering.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BundledSource { module, source } => write!(formatter, "cannot admit bundled {module} source: {source}"),
            Self::Resolution(source) => source.fmt(formatter),
        }
    }
}

impl std::error::Error for ModuleGraphError {
    /// Retains the parser/OS cause or complete semantic diagnostic collection.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::BundledSource { source, .. } => Some(source),
            Self::Resolution(source) => Some(source),
        }
    }
}

impl From<ResolutionError> for ModuleGraphError {
    /// Keeps semantic-only helpers independent of dependency admission errors.
    fn from(source: ResolutionError) -> Self {
        Self::Resolution(source)
    }
}

/// Admits the bundled dependency, then resolves and fingerprints a module DAG.
/// Worker startup failure is returned before generation or artifact publication;
/// genuine internal worker panics retain the syntax owner's panic behavior.
pub fn resolve_modules(modules: Vec<Module>) -> Result<ResolvedModules, ModuleGraphError> {
    if modules.is_empty() {
        return Err(error(None, "at least one IDL module is required").into());
    }

    let modules = crate::standard::attach(modules)?;
    resolve_semantics(modules).map_err(ModuleGraphError::Resolution)
}

/// Resolves already admitted owned models; only semantic diagnostics enter collectors.
fn resolve_semantics(modules: Vec<Module>) -> Result<ResolvedModules, ResolutionError> {
    resolve_semantics_with_limits(modules, crate::specialize::budget::Limits::default())
}

/// Private limits plumbing uses the same source admission/binding/consumer path.
#[cfg(test)]
pub(crate) fn resolve_with_limits(modules: Vec<Module>, limits: crate::specialize::budget::Limits) -> Result<ResolvedModules, ModuleGraphError> {
    let modules = crate::standard::attach(modules)?;
    resolve_semantics_with_limits(modules, limits).map_err(ModuleGraphError::Resolution)
}

/// The only expansion allowance covers all canonically ordered modules.
fn resolve_semantics_with_limits(mut modules: Vec<Module>, limits: crate::specialize::budget::Limits) -> Result<ResolvedModules, ResolutionError> {
    modules.sort_by(|left, right| {
        left.name
            .cmp(&right.name)
            .then_with(|| left.sources.iter().map(SourceFile::path).cmp(right.sources.iter().map(SourceFile::path)))
            .then_with(|| left.sources.iter().map(SourceFile::text).cmp(right.sources.iter().map(SourceFile::text)))
    });
    // Keep only shallow handles across the consuming semantic phases. The
    // borrowed lookup is needed only if one of those phases returns diagnostics.
    let sources = modules.iter().flat_map(|module| module.sources.iter().cloned()).collect::<Vec<_>>();
    resolve_ordered_modules(modules, limits).map_err(|mut error| {
        let mut index = BTreeMap::new();
        for source in &sources {
            // When an earlier error wins over duplicate-module admission,
            // unresolved labels use the first canonical input at this key.
            index.entry((source.module(), source.path())).or_insert(source);
        }
        for diagnostic in &mut error.diagnostics {
            diagnostic.attach_label_sources(|label| index.get(&(label.span.module(), label.span.path())).copied());
        }
        error
    })
}

/// Runs every semantic stage in canonical order before attaching diagnostic files.
fn resolve_ordered_modules(modules: Vec<Module>, limits: crate::specialize::budget::Limits) -> Result<ResolvedModules, ResolutionError> {
    // Validate authored names and dependencies before templates are removed;
    // unused templates must not hide duplicate identities or ambiguous imports.
    let mut authored = build_entries(modules)?;
    connect_externals_and_imports(&mut authored)?;
    // Enum shape/tag and public method-name rules are independent of type arguments.
    // Validate before specialization so unused templates cannot conceal a bad contract.
    for entry in &authored {
        for declaration in &entry.module.declarations {
            match &declaration.kind {
                DeclarationKind::Enum(enumeration) => validate_enum(declaration, enumeration)?,
                DeclarationKind::BitEnum(bit_enum) => validate_metadata_names(bit_enum)?,
                DeclarationKind::Interface(interface) => validate_method_names(interface)?,
                _ => {}
            }
        }
    }
    let mut diagnostics = bind::bind(&mut authored)?;
    // Check intrinsic bases in templates that may never be closed. Stored field
    // form is also independent of substitution or lookup of another field's type.
    for entry in &authored {
        for declaration in &entry.module.declarations {
            if let DeclarationKind::Interface(interface) = &declaration.kind {
                if !declaration.parameters.is_empty() {
                    for base in &interface.bases {
                        collect_diagnostics(&mut diagnostics, validate_intrinsic_base(base));
                    }
                }
            }
            for field in stored_fields(declaration) {
                if !field.interface_borrow {
                    let leaf = field_leaf(field.ty);
                    // Check unused templates here. Concrete named storage is
                    // diagnosed together with methods after graph construction.
                    if !declaration.parameters.is_empty() || !matches!(leaf, IdlType::Named(_)) {
                        collect_diagnostics(&mut diagnostics, validate_field_form(leaf, ValueUse::Stored, &field.context, field.span));
                    }
                } else if !declaration.parameters.is_empty() {
                    let (IdlType::Borrowed(target) | IdlType::BorrowedMut(target)) = field.ty else {
                        unreachable!()
                    };
                    let possible = matches!(&**target, IdlType::Named(name)
                        if matches!(name.binding, Binding::Parameter { .. }) || builtin_object(name).is_some()
                            || name.binding.declaration().is_some_and(|key| authored[key.module].local_symbols.get(&key.name).is_some_and(|symbol| symbol.is_interface())));
                    if !possible {
                        diagnostics.push(
                            Diagnostic::new("EIDL060", format!("{} requires an interface borrow", field.context))
                                .primary(field.span, "invalid interface target"),
                        );
                    }
                }
            }
        }
    }
    if !diagnostics.is_empty() {
        return Err(ResolutionError { diagnostics });
    }
    let modules = crate::specialize::expand(authored.into_iter().map(|entry| (entry.module, entry.local_symbols)).collect(), limits)?;
    let mut entries = build_entries(modules)?;
    connect_externals_and_imports(&mut entries)?;
    let admitted = admit_canonical_origins(&entries)?;
    let values = resolve_value_graph(&entries, &admitted)?;
    let values_with_empty_arrays = values.values_with_empty_arrays();
    let borrow_values = values.values_reaching(|value| matches!(value, crate::ValueType::BorrowedObject));
    let mut diagnostics = Vec::new();
    classify_callable_enums(&mut entries, &values, &values_with_empty_arrays, &mut diagnostics);
    for index in 0..entries.len() {
        if let Err(error) = validate_module(index, &entries, &values, &values_with_empty_arrays, &borrow_values) {
            diagnostics.extend(error.diagnostics);
        }
    }
    if !diagnostics.is_empty() {
        return Err(ResolutionError { diagnostics });
    }

    let fingerprints = fingerprint_modules(&entries)?;

    // Capture peer data before consuming graph entries. This avoids
    // self-referential output while retaining caller module order.
    let snapshots = entries
        .iter()
        .enumerate()
        .map(|(index, entry)| (entry.name.clone(), entry.module_id, fingerprints[index]))
        .collect::<Vec<_>>();
    let modules = entries
        .into_iter()
        .enumerate()
        .map(|(index, entry)| {
            let module_fingerprint = fingerprints[index];
            let dependencies = entry
                .dependencies
                .iter()
                .map(|dependency| {
                    let (name, module_id, fingerprint) = &snapshots[*dependency];
                    ResolvedDependency {
                        module_name: name.clone(),
                        module_id: *module_id,
                        abi_fingerprint: fingerprint.native,
                    }
                })
                .collect();
            let declarations = entry
                .declaration_identities
                .into_iter()
                .map(|mut declaration| {
                    declaration.abi_signature = derive_declaration_signature(module_fingerprint.native, declaration.id);
                    declaration.rust_binding = derive_declaration_signature(module_fingerprint.rust, declaration.id);
                    declaration
                })
                .collect();
            ResolvedModule {
                name: entry.module.name,
                sources: entry.module.sources,
                warnings: entry.module.warnings,
                externals: entry.module.externals,
                imports: entry.module.imports,
                definitions: entry.module.declarations,
                templates: entry.module.templates,
                module_id: entry.module_id,
                abi_fingerprint: module_fingerprint.native,
                rust_fingerprint: module_fingerprint.rust,
                dependencies,
                declarations,
            }
        })
        .collect();
    let mut graph = ResolvedModules { modules, values };
    let mut signatures = Vec::new();
    for (module_index, module) in graph.modules.iter().enumerate() {
        for (declaration_index, declaration) in module.definitions.iter().enumerate() {
            if let Some(specialization) = &declaration.specialization {
                signatures.push((module_index, declaration_index, crate::specialize::signature(&graph, specialization)?));
            }
        }
    }
    for (module, declaration, signature) in signatures {
        let identity = &mut graph.modules[module].declarations[declaration];
        identity.abi_signature = signature.native;
        identity.rust_binding = signature.rust;
    }
    // Library adapters add constraints to their ordinary closed interfaces.
    // Report unsupported instantiations at the IDL type argument, not generation.
    for module in &graph.modules {
        for declaration in &module.definitions {
            if let Some(specialization) = &declaration.specialization {
                for argument in &specialization.arguments {
                    validate_closed_argument(&graph, argument, &declaration.span)?;
                }
            }
        }
    }
    // Validate authored and generated interface companion names together.
    let mut diagnostics = Vec::new();
    for module in &graph.modules {
        collect_diagnostics(&mut diagnostics, validate_generated_names(&graph, module));
    }
    if !diagnostics.is_empty() {
        return Err(ResolutionError { diagnostics });
    }
    Ok(graph)
}

/// Checks constructor well-formedness even for an unused template parameter.
/// Field and method constraints are checked on substituted declarations, while
/// an object-reference wrapper must always target a closed contract.
fn validate_closed_argument(graph: &ResolvedModules, ty: &IdlType, span: &SourceSpan) -> Result<(), ResolutionError> {
    match ty {
        IdlType::ComArc(value) | IdlType::ComWeak(value) | IdlType::ComBox(value) => {
            let valid = match value.as_ref() {
                IdlType::Named(name) => {
                    builtin_object(name).is_some()
                        || graph
                            .resolve_declaration(name)
                            .is_some_and(|target| matches!(target.declaration.kind, DeclarationKind::Interface(_)))
                }
                _ => false,
            };
            if !valid {
                return Err(source_error(
                    "EIDL060",
                    span,
                    "COM reference argument must name a closed object contract",
                    "invalid owned-reference target",
                ));
            }
            validate_closed_argument(graph, value, span)
        }
        IdlType::Named(name) => {
            for argument in &name.arguments {
                validate_closed_argument(graph, argument, span)?;
            }
            Ok(())
        }
        IdlType::Borrowed(value)
        | IdlType::BorrowedMut(value)
        | IdlType::Vector(value)
        | IdlType::UnsizedSlice(value)
        | IdlType::Slice(value)
        | IdlType::OutputSlice(value)
        | IdlType::Array { element: value, .. } => validate_closed_argument(graph, value, span),
        IdlType::Unit | IdlType::Scalar(_) | IdlType::String => Ok(()),
    }
}

/// Internal graph node with precomputed declaration identities.
struct ModuleEntry {
    /// Parsed source owned by this graph node.
    module: Module,
    /// Cached dotted name used for lookup and diagnostics.
    name: String,
    /// Stable module identity.
    module_id: NcGuid,
    /// Local declaration names mapped to resolved symbols.
    local_symbols: HashMap<String, Symbol>,
    /// Unqualified imported names mapped to owning symbols.
    imported_symbols: HashMap<String, Symbol>,
    /// Direct dependency indexes in canonical module-name order.
    dependencies: Vec<usize>,
    /// Declaration identities in canonical top-level name order.
    declaration_identities: Vec<DeclarationIdentity>,
}

/// Resolved declaration reference used during validation and encoding.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Symbol {
    /// Index of the module that owns this declaration.
    module: usize,
    /// Index of the declaration inside its owning module.
    declaration: usize,
    /// Stable derived or explicit declaration ID.
    id: NcGuid,
    /// Declaration category relevant to ABI position rules.
    kind: SymbolKind,
    /// Authored arity used by binding and open template lookup.
    parameters: usize,
}

impl Symbol {
    /// Nominal identity before specialization moves the authored declaration.
    pub(crate) fn nominal_id(self) -> NcGuid {
        self.id
    }

    /// Whether this bound declaration supplies an interface contract.
    pub(crate) fn is_interface(self) -> bool {
        self.kind == SymbolKind::Interface
    }

    /// Whether this authored name identifies an open template.
    pub(crate) fn is_template(self) -> bool {
        self.parameters != 0
    }
}

/// Coarse declaration categories used by the type validator.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SymbolKind {
    /// A copied struct or enum value.
    Value,
    /// A reusable COM interface.
    Interface,
}

impl SymbolKind {
    /// Returns the IDL declaration category used in type-mismatch messages.
    fn description(self) -> &'static str {
        match self {
            Self::Value => "copied value",
            Self::Interface => "interface",
        }
    }
}

/// Admission state shared by explicit layout and dependency graph walks.
#[derive(Clone, Copy, Eq, PartialEq)]
enum VisitState {
    /// No traversal path has reached this node yet.
    Unvisited,
    /// The node has an active heap-backed traversal frame.
    Visiting,
    /// All outgoing edges finished; module nodes also have a final fingerprint.
    Complete,
}

/// Creates graph nodes and rejects duplicate module or declaration IDs.
fn build_entries(modules: Vec<Module>) -> Result<Vec<ModuleEntry>, ResolutionError> {
    let owners = modules.iter().map(|module| module.name.to_string()).collect::<Vec<_>>();
    let mut module_names = HashMap::<String, usize>::new();
    let mut global_declaration_ids = HashMap::<NcGuid, (String, SourceSpan)>::new();
    let mut entries: Vec<ModuleEntry> = Vec::with_capacity(modules.len());
    for module in modules {
        let name = module.name.to_string();
        if let Some(previous) = module_names.insert(name.clone(), entries.len()) {
            let previous = &entries[previous].module;
            let mut diagnostic = Diagnostic::new("EIDL011", format!("duplicate logical IDL module {name:?}"))
                .primary(first_module_span(&module), "second module supplied here")
                .secondary(first_module_span(previous), "first module supplied here");
            // Both inputs may have the same logical key. Their exact file handles
            // are still available here, before any shared lookup is built.
            diagnostic.attach_label_sources(|label| {
                let owner = match label.style {
                    LabelStyle::Primary => &module,
                    LabelStyle::Secondary => previous,
                };
                owner.sources.iter().find(|source| source.path() == label.span.path())
            });
            return Err(ResolutionError { diagnostics: vec![diagnostic] });
        }
        let module_id = derive_module_id(&name);
        let mut local_symbols = HashMap::new();
        let mut declaration_ids = HashMap::<NcGuid, SourceSpan>::new();
        let mut declaration_identities = Vec::with_capacity(module.declarations.len());
        for (declaration_index, declaration) in module.declarations.iter().enumerate() {
            if is_reserved_name(&declaration.name) {
                return Err(source_error(
                    "EIDL020",
                    &declaration.span,
                    format!("declaration name {:?} is reserved by the IDL type system", declaration.name),
                    "reserved type-system name",
                ));
            }
            let qualified_name = match &declaration.specialization {
                Some(specialization) => {
                    let owner = specialization.template.binding.declaration().expect("bound specialization template").module;
                    format!("{}.{}", owners[owner], declaration.name)
                }
                None => module.name.qualify(&declaration.name),
            };
            let id = declaration.explicit_id.unwrap_or_else(|| derive_declaration_id(&qualified_name));
            if matches!(declaration.kind, DeclarationKind::Interface(_)) {
                if id.is_nil() {
                    return Err(source_error(
                        "EIDL074",
                        &declaration.span,
                        "a callable interface ID must not be nil",
                        "choose a nonnil explicit ID or an identity derived from the qualified name",
                    ));
                }
                // Intrinsic interfaces are resolved outside the declaration map.
                let intrinsics = [
                    (neocogi_com::IID_IUNKNOWN, "IUnknown"),
                    (neocogi_com::IID_INC_BYTES, "INcBytes"),
                    (neocogi_com::IID_INC_STRING, "INcString"),
                ];
                if let Some((_, name)) = intrinsics.into_iter().find(|(intrinsic, _)| *intrinsic == id) {
                    return Err(source_error(
                        "EIDL075",
                        &declaration.span,
                        format!("the callable interface ID is reserved for {name}"),
                        "choose a different explicit ID or omit the ID to derive it from the qualified name",
                    ));
                }
            }
            if let Some(previous) = declaration_ids.insert(id, declaration.span.clone()) {
                return Err(ResolutionError {
                    diagnostics: vec![
                        Diagnostic::new("EIDL012", format!("declaration {:?} reuses another declaration ID", declaration.name))
                            .primary(&declaration.span, "duplicate declaration ID")
                            .secondary(&previous, "ID first assigned here"),
                    ],
                });
            }
            if let Some((previous_name, previous_span)) = global_declaration_ids.insert(id, (qualified_name.clone(), declaration.span.clone())) {
                if declaration.specialization.is_none() || previous_name != qualified_name {
                    return Err(ResolutionError {
                        diagnostics: vec![
                            Diagnostic::new("EIDL012", format!("declaration {qualified_name:?} reuses the ID assigned to {previous_name:?}"))
                                .primary(&declaration.span, "duplicate declaration ID")
                                .secondary(&previous_span, format!("ID belongs to {previous_name}")),
                        ],
                    });
                }
            }
            let symbol = Symbol {
                module: entries.len(),
                declaration: declaration_index,
                id,
                kind: symbol_kind(&declaration.kind),
                parameters: declaration.parameters.len(),
            };
            local_symbols.insert(declaration.name.clone(), symbol);
            declaration_identities.push(DeclarationIdentity {
                qualified_name,
                id,
                // The final value depends on the transitive module fingerprint,
                // which is available only after the complete graph is resolved.
                abi_signature: [0; 32],
                rust_binding: [0; 32],
            });
        }
        entries.push(ModuleEntry {
            module,
            name,
            module_id,
            local_symbols,
            imported_symbols: HashMap::new(),
            dependencies: Vec::new(),
            declaration_identities,
        });
    }
    Ok(entries)
}

/// Locates one authored item for duplicate-module diagnostics.
fn first_module_span(module: &Module) -> &SourceSpan {
    &module
        .declarations
        .first()
        .or_else(|| module.templates.first())
        .expect("parsed module contains declarations or templates")
        .span
}

/// Resolves explicit dependency edges and makes imported names unambiguous.
fn connect_externals_and_imports(entries: &mut [ModuleEntry]) -> Result<(), ResolutionError> {
    let indexes = entries
        .iter()
        .enumerate()
        .map(|(index, entry)| (entry.name.clone(), index))
        .collect::<HashMap<_, _>>();

    for index in 0..entries.len() {
        let externals = entries[index].module.externals.clone();
        let imports = entries[index].module.imports.clone();
        let mut dependencies = BTreeSet::new();
        let mut imported_symbols = HashMap::new();
        let mut imported_origins = HashMap::<String, SourceSpan>::new();
        // Resolve the graph first. This makes an unused but intentional
        // external declaration a real fingerprinted native dependency.
        for external in externals {
            let Some(&dependency) = indexes.get(&external.module) else {
                return Err(source_error(
                    "EIDL030",
                    &external.span,
                    format!("external dependency module {:?} is unavailable", external.module),
                    "dependency module is not present",
                ));
            };
            if dependency == index {
                return Err(source_error("EIDL031", &external.span, "a module cannot depend on itself", "self-dependency"));
            }
            dependencies.insert((entries[dependency].name.clone(), dependency));
        }

        // Imports affect only unqualified name lookup. They may select symbols
        // from an established edge but cannot create a hidden dependency.
        for import in imports {
            let Some(&dependency) = indexes.get(&import.module) else {
                return Err(source_error(
                    "EIDL035",
                    &import.span,
                    format!("import from {:?} requires `extern {};`", import.module, import.module),
                    "external dependency is not declared",
                ));
            };
            if !dependencies.contains(&(entries[dependency].name.clone(), dependency)) {
                return Err(source_error(
                    "EIDL035",
                    &import.span,
                    format!("import from {:?} requires `extern {};`", import.module, import.module),
                    "external dependency is not declared",
                ));
            }
            let name = import.name;
            if let Some(local) = entries[index].local_symbols.get(&name) {
                let local_span = &entries[index].module.declarations[local.declaration].span;
                return Err(ResolutionError {
                    diagnostics: vec![
                        Diagnostic::new("EIDL032", format!("import {name:?} conflicts with a local declaration"))
                            .primary(&import.span, "conflicting import")
                            .secondary(local_span, "local declaration is here"),
                    ],
                });
            }
            let Some(&symbol) = entries[dependency].local_symbols.get(&name) else {
                return Err(source_error(
                    "EIDL033",
                    &import.span,
                    format!("module {:?} does not declare imported name {name:?}", entries[dependency].name),
                    "name is not exported by this module",
                ));
            };
            if imported_symbols.insert(name.clone(), symbol).is_some() {
                let previous = imported_origins.get(&name).expect("an imported symbol always records its origin");
                return Err(ResolutionError {
                    diagnostics: vec![
                        Diagnostic::new("EIDL034", format!("imported name {name:?} is ambiguous"))
                            .primary(&import.span, "second unqualified import")
                            .secondary(previous, "first unqualified import")
                            .note("remove one import or use a module-qualified type path"),
                    ],
                });
            }
            imported_origins.insert(name, import.span.clone());
        }
        entries[index].dependencies = dependencies.into_iter().map(|(_, dependency)| dependency).collect();
        entries[index].imported_symbols = imported_symbols;
    }
    Ok(())
}

/// Selects the authored declaration for a concrete application by its bound
/// key. The local projection can live in a different module.
fn source_template<'a>(instance: &crate::Specialization, entries: &'a [ModuleEntry]) -> &'a Declaration {
    let key = instance.template.binding.declaration().expect("bound specialization");
    let templates = &entries[key.module].module.templates;
    &templates[crate::declaration_index(templates, &key.name).expect("bound template")]
}

/// Finds inspection projections of status wrappers removed from complete
/// result parameters. The bound template position identifies the argument,
/// including when an imported or inherited base supplied the method. Only a
/// closed method that selected a borrowed enum as its success qualifies.
fn borrowed_result_projections<'a>(entry: &'a ModuleEntry, entries: &[ModuleEntry]) -> BTreeSet<(usize, &'a str)> {
    let mut projections = BTreeSet::new();
    for declaration in &entry.module.declarations {
        let (DeclarationKind::Interface(closed), Some(instance)) = (&declaration.kind, &declaration.specialization) else {
            continue;
        };
        let template = source_template(instance, entries);
        let DeclarationKind::Interface(open) = &template.kind else { unreachable!() };
        for (source, method) in open.methods.iter().zip(&closed.methods) {
            if !method.is_fallible() || !matches!(method.return_passing(), Some(ReturnPassing::TaggedBorrow { .. })) {
                continue;
            }
            let IdlType::Named(parameter) = &source.output else { continue };
            let Binding::Parameter { position } = parameter.binding else { continue };
            let IdlType::Named(result) = &instance.arguments[position as usize] else {
                unreachable!()
            };
            let projection = result.binding.projection().expect("projected status result");
            projections.insert((projection.module, projection.name.as_str()));
        }
    }
    projections
}

/// Returns the first named leaf beneath unary constructors. Another named
/// application checks its own arguments in its own template's binding scope.
fn argument_name(mut ty: &IdlType) -> Option<&NamedType> {
    loop {
        match ty {
            IdlType::Named(name) => return Some(name),
            IdlType::ComArc(value)
            | IdlType::ComWeak(value)
            | IdlType::ComBox(value)
            | IdlType::Borrowed(value)
            | IdlType::BorrowedMut(value)
            | IdlType::Vector(value)
            | IdlType::UnsizedSlice(value)
            | IdlType::Slice(value)
            | IdlType::OutputSlice(value)
            | IdlType::Array { element: value, .. } => ty = value,
            IdlType::Unit | IdlType::Scalar(_) | IdlType::String => return None,
        }
    }
}

/// An interface can pass a complete result through another closed contract.
/// Track the bound ordinals it actually uses, so another interface's valid
/// projection cannot silently admit an unused parameter of the same type.
fn interface_argument_uses(template: &Declaration) -> BTreeSet<usize> {
    use crate::specialize::TypeRoot;
    fn visit(name: &NamedType, positions: &mut BTreeSet<usize>) {
        if let Binding::Parameter { position } = name.binding {
            positions.insert(position as usize);
        }
        for child in name.arguments.iter().filter_map(argument_name) {
            visit(child, positions);
        }
    }
    let mut positions = BTreeSet::new();
    crate::specialize::inspect_types(template, &mut |root| {
        let name = match root {
            TypeRoot::Type(ty) => argument_name(ty),
            TypeRoot::Base(name) => Some(name),
        };
        if let Some(name) = name {
            visit(name, &mut positions);
        }
    });
    positions
}

/// Only a whole interface parameter used by the contract may carry a
/// result-only projection. Fields, nested applications and method slots
/// independently validate their own concrete uses after substitution.
fn invalid_result_argument(instance: &crate::Specialization, entries: &[ModuleEntry], results: &BTreeSet<(usize, &str)>) -> bool {
    if results.is_empty() {
        return false;
    }
    let mut uses = None;
    for (index, argument) in instance.arguments.iter().enumerate() {
        let Some(key) = argument_name(argument).and_then(|name| name.binding.projection()) else {
            continue;
        };
        if results.contains(&(key.module, key.name.as_str())) {
            let used = uses.get_or_insert_with(|| interface_argument_uses(source_template(instance, entries)));
            if !matches!(argument, IdlType::Named(_)) || !used.contains(&index) {
                return true;
            }
        }
    }
    false
}

/// Validates declaration-specific ABI positions and referenced kinds.
fn validate_module(
    index: usize,
    entries: &[ModuleEntry],
    values: &crate::ValueGraph,
    values_with_empty_arrays: &BTreeSet<&str>,
    borrow_values: &BTreeSet<&str>,
) -> Result<(), ResolutionError> {
    let entry = &entries[index];
    let result_projections = borrowed_result_projections(entry, entries);
    let mut diagnostics = Vec::new();
    for declaration in &entry.module.declarations {
        // The wrapper itself has no stored fields. Each use of this same
        // projection in a real field, phantom argument or other method slot
        // still passes through the ordinary checks at its own source span.
        if result_projections.contains(&(index, declaration.name.as_str())) {
            continue;
        }
        if let Some(specialization) = &declaration.specialization {
            let invalid = if matches!(declaration.kind, DeclarationKind::Interface(_)) {
                invalid_result_argument(specialization, entries, &result_projections)
            } else {
                specialization.arguments.iter().enumerate().any(|(index, argument)| {
                    reaches_interface_borrow(argument, entries, borrow_values) && !is_direct_borrow_argument(specialization, index, argument, entries)
                })
            };
            if invalid {
                let name = crate::type_display::application(specialization, None, true);
                diagnostics.push(
                    Diagnostic::new("EIDL060", format!("{name} requires an owned field type argument"))
                        .primary(&declaration.span, "an interface borrow is only valid at a method root"),
                );
            }
        }
        for field in stored_fields(declaration) {
            let span = declaration.specialization.as_ref().map_or(field.span, |_| &declaration.span);
            let validation = if field.interface_borrow {
                let (IdlType::Borrowed(target) | IdlType::BorrowedMut(target)) = field.ty else {
                    unreachable!()
                };
                validate_object_target(target, entries, &field.context, span)
            } else if reaches_interface_borrow(field.ty, entries, borrow_values) {
                Err(source_error(
                    "EIDL060",
                    span,
                    format!("{} requires an owned field", field.context),
                    "an interface borrow is only valid at a method root",
                ))
            } else {
                let usage = if declaration.specialization.is_some() {
                    ValueUse::Substituted
                } else {
                    ValueUse::Stored
                };
                validate_field_type(field.ty, usage, entries, &field.context, span)
            };
            collect_field_diagnostics(&mut diagnostics, validation, declaration, field.span);
        }
        match &declaration.kind {
            DeclarationKind::Struct(record) => {
                if record.persistence.required() {
                    let symbol = entry.local_symbols[&declaration.name];
                    let value = &values.definitions[&entry.declaration_identities[symbol.declaration].qualified_name];
                    for (field, ty) in record.fields.iter().zip(&value.fields) {
                        if let Some(reason) = values.persistence_failure(ty) {
                            let authored = match &declaration.specialization {
                                Some(instance) => crate::type_display::application(instance, None, true),
                                None => declaration.name.clone(),
                            };
                            let mut diagnostic = Diagnostic::new(
                                "EIDL064",
                                format!("struct {authored} field {} cannot implement requested deserialization", field.name),
                            )
                            .primary(&field.span, "field has no supported decoder")
                            .note(reason);
                            if declaration.specialization.is_some() {
                                diagnostic = diagnostic.secondary(&declaration.span, "decoder required for this closed specialization");
                            }
                            diagnostics.push(diagnostic);
                        }
                    }
                }
            }
            DeclarationKind::Enum(_) => {}
            DeclarationKind::BitEnum(bit_enum) => collect_diagnostics(&mut diagnostics, validate_bit_enum(declaration, bit_enum)),
            DeclarationKind::Interface(interface) => {
                collect_diagnostics(&mut diagnostics, validate_interface_bases(interface, entries, &declaration.name));
                collect_diagnostics(
                    &mut diagnostics,
                    validate_methods(interface, entries, values, values_with_empty_arrays, borrow_values, declaration),
                );
            }
        }
    }
    collect_diagnostics(&mut diagnostics, validate_layouts(index, entries, values));
    if diagnostics.is_empty() {
        Ok(())
    } else {
        Err(ResolutionError { diagnostics })
    }
}

/// Reports the specialized type at its request while retaining the original
/// field location. Generated Rust declaration names stay out of diagnostics.
fn collect_field_diagnostics(diagnostics: &mut Vec<Diagnostic>, validation: Result<(), ResolutionError>, declaration: &Declaration, field: &SourceSpan) {
    if let Err(error) = validation {
        diagnostics.extend(error.diagnostics.into_iter().map(|mut diagnostic| {
            if let Some(instance) = &declaration.specialization {
                let name = crate::type_display::application(instance, None, true);
                diagnostic.message = diagnostic.message.replacen(&declaration.name, &name, 1);
                diagnostic = diagnostic.secondary(field, "field declared here");
            }
            diagnostic
        }));
    }
}

/// Reserves visible Rust companion types before generation, including imported names.
///
/// Authored declarations and explicit imports already have unambiguous IDL lookup,
/// but local and imported interfaces expose a complete Rust family in this module.
/// Reject collisions at the declaration/import origin before generation or output
/// publication. The final graph already excludes open-template Rust surfaces.
fn validate_generated_names(graph: &ResolvedModules, module: &ResolvedModule) -> Result<(), ResolutionError> {
    let mut occupied = HashMap::<String, (SourceSpan, String)>::new();
    for declaration in module.declarations() {
        occupied
            .entry(declaration.name.clone())
            .or_insert_with(|| (declaration.span.clone(), format!("declaration {}", declaration.name)));
    }
    for import in module.imports() {
        occupied
            .entry(import.name.clone())
            .or_insert_with(|| (import.span.clone(), format!("imported name {}", import.name)));
    }

    let mut diagnostics = Vec::new();
    if let Some((name, (origin, _))) = occupied
        .iter()
        .filter(|(name, _)| name.starts_with(crate::metadata_names::DEFINITION_PREFIX) || name.starts_with("__nc_persist_"))
        .min_by_key(|(name, _)| *name)
    {
        return Err(ResolutionError {
            diagnostics: vec![
                Diagnostic::new("EIDL021", format!("{name} is reserved for generated value support")).primary(origin, "reserved generated binding name"),
            ],
        });
    }
    if let Some((origin, _)) = occupied.get(crate::metadata_names::MODULE_NAMES_MEMBER) {
        diagnostics.push(
            Diagnostic::new("EIDL021", "IDL_NAMES is reserved for generated module metadata")
                .primary(origin, "this declaration or import exposes the conflicting name"),
        );
    }
    let local = module.declarations().iter().map(|declaration| Ok((declaration, &declaration.span)));
    let imported = module.imports().iter().map(|import| {
        graph
            .resolve_import(import)
            .map(|resolved| (resolved.declaration, &import.span))
            .ok_or_else(|| source_error("EIDL033", &import.span, "resolved import lost its declaration", "missing imported declaration"))
    });
    for family in local.chain(imported) {
        let (declaration, origin) = family?;
        // All authored names were reserved above, so only the companions can
        // add namespace members here. The same projection drives both emitters.
        for name in crate::rust_names::declaration_names(declaration).skip(1) {
            if let Some((previous_span, previous_name)) = occupied.get(name.as_str()) {
                let diagnostic = Diagnostic::new(
                    "EIDL021",
                    format!("generated Rust name {name:?} from {} conflicts with {previous_name}", declaration.name),
                )
                .primary(origin, "this declaration or import exposes the conflicting name")
                .secondary(previous_span, "name is already present here");
                diagnostics.push(diagnostic);
            } else {
                occupied.insert(name.to_owned(), (origin.clone(), format!("generated companion of {}", declaration.name)));
            }
        }
    }
    if diagnostics.is_empty() {
        Ok(())
    } else {
        Err(ResolutionError { diagnostics })
    }
}

/// Pending local layout traversal. The iterator owns only this declaration's
/// direct edges; source spans borrow immutable admitted entries. Frames also
/// retain diagnostic ancestry, so named graph depth never uses native recursion.
struct LayoutFrame<'a> {
    /// Declaration whose visiting state lasts until all direct edges finish.
    declaration: usize,
    /// Next edge in the original deterministic source/value-graph order.
    references: std::vec::IntoIter<(Symbol, &'a SourceSpan)>,
}

/// Rejects inline-value and required-interface cycles before generated Rust
/// reaches layout checking. A frame stays visiting while its children run and
/// becomes complete only when its iterator is exhausted.
fn validate_layouts(index: usize, entries: &[ModuleEntry], values: &crate::ValueGraph) -> Result<(), ResolutionError> {
    let mut states = vec![VisitState::Unvisited; entries[index].module.declarations.len()];
    let mut stack: Vec<LayoutFrame<'_>> = Vec::new();
    for declaration in 0..states.len() {
        match states[declaration] {
            VisitState::Complete => continue,
            VisitState::Unvisited => {}
            VisitState::Visiting => unreachable!("completed layout root retains no active frames"),
        }
        states[declaration] = VisitState::Visiting;
        stack.push(layout_frame(index, declaration, entries, values));
        while let Some(frame) = stack.last_mut() {
            let Some((symbol, span)) = frame.references.next() else {
                states[frame.declaration] = VisitState::Complete;
                stack.pop();
                continue;
            };
            match states[symbol.declaration] {
                VisitState::Complete => {}
                VisitState::Unvisited => {
                    states[symbol.declaration] = VisitState::Visiting;
                    stack.push(layout_frame(index, symbol.declaration, entries, values));
                }
                VisitState::Visiting => return Err(layout_cycle(index, symbol, span, entries, &stack)),
            }
        }
    }
    Ok(())
}

/// Shows source template arguments instead of leaking a generated Rust hash name.
fn authored_declaration_name(declaration: &Declaration) -> String {
    match &declaration.specialization {
        Some(instance) => crate::type_display::application(instance, None, true),
        None => declaration.name.clone(),
    }
}

/// Resolves one frame's finite direct edges, retaining the original source span
/// for each canonical value edge. Imported layouts belong to their own module;
/// unlike-kind references cannot close this local layout/projection walk.
fn layout_frame<'a>(module: usize, declaration: usize, entries: &'a [ModuleEntry], values: &crate::ValueGraph) -> LayoutFrame<'a> {
    let owner = &entries[module].module.declarations[declaration];
    let mut source_references = Vec::new();
    collect_layout_references(owner, &mut source_references);
    let mut references = match values.definitions.get(&entries[module].declaration_identities[declaration].qualified_name) {
        Some(definition) => definition
            .inline_references()
            .into_iter()
            .filter_map(|name| {
                // Layout edges use canonical identities. Recover the actual
                // local/imported projection and diagnostic span from its source
                // reference, including values instantiated in this consumer.
                source_references.iter().find_map(|reference| {
                    let target = resolve_named(reference, entries).ok()?;
                    let identity = &entries[target.module].declaration_identities[target.declaration];
                    (identity.qualified_name == name).then_some((target, &reference.span))
                })
            })
            .collect::<Vec<_>>(),
        None => source_references
            .iter()
            .filter_map(|reference| resolve_named(reference, entries).ok().map(|symbol| (symbol, &reference.span)))
            .collect(),
    };
    references.retain(|(symbol, _)| symbol.module == module && symbol.kind == symbol_kind(&owner.kind));
    LayoutFrame {
        declaration,
        references: references.into_iter(),
    }
}

/// Renders the edge closing a cycle using frame ancestry, preserving source
/// locations, diagnostic names and the distinction between inline values and
/// required interface projections. Only the error path allocates diagnostic text.
fn layout_cycle(module: usize, symbol: Symbol, span: &SourceSpan, entries: &[ModuleEntry], stack: &[LayoutFrame<'_>]) -> ResolutionError {
    let (layout, label, note) = match symbol.kind {
        SymbolKind::Value => (
            "copied-value layout",
            "field",
            "values require finite inline size; use an explicit sequence or object reference, since optional and array fields remain inline",
        ),
        SymbolKind::Interface => (
            "interface projections",
            "required interface",
            "required interfaces must form an acyclic graph; use a method result for recursive object relationships",
        ),
    };
    let cycle_start = stack
        .iter()
        .position(|frame| frame.declaration == symbol.declaration)
        .expect("visiting declaration has a frame");
    let mut names = stack[cycle_start..]
        .iter()
        .map(|frame| authored_declaration_name(&entries[module].module.declarations[frame.declaration]))
        .collect::<Vec<_>>();
    names.push(authored_declaration_name(&entries[module].module.declarations[symbol.declaration]));
    let definition = &entries[module].module.declarations[symbol.declaration];
    ResolutionError {
        diagnostics: vec![
            Diagnostic::new("EIDL063", format!("recursive {layout}: {}", names.join(" -> ")))
                .primary(span, format!("this {label} closes the recursive layout"))
                .secondary(&definition.span, "recursive declaration is defined here")
                .note(note),
        ],
    }
}

/// Collects inline value dependencies and required interface relationships for
/// cycle validation. Method arguments and owned COM handles do not inline their
/// referents; interface requirements determine a canonical set of interface contracts.
fn collect_layout_references<'a>(declaration: &'a Declaration, output: &mut Vec<&'a NamedType>) {
    match &declaration.kind {
        DeclarationKind::Struct(record) => {
            for field in &record.fields {
                collect_type_references(&field.ty, output);
            }
        }
        DeclarationKind::Enum(enumeration) => {
            for variant in &enumeration.variants {
                match &variant.fields {
                    VariantFields::Unit => {}
                    VariantFields::Tuple(fields) => {
                        for field in fields {
                            collect_type_references(field, output);
                        }
                    }
                    VariantFields::Named(fields) => {
                        for field in fields {
                            collect_type_references(&field.ty, output);
                        }
                    }
                }
            }
        }
        DeclarationKind::Interface(interface) => output.extend(&interface.bases),
        DeclarationKind::BitEnum(_) => {}
    }
}

/// Collects named paths nested through inline array and optional wrappers.
fn collect_type_references<'a>(ty: &'a IdlType, output: &mut Vec<&'a NamedType>) {
    match ty {
        IdlType::Named(name) => output.push(name),
        IdlType::Array { element, .. } => collect_type_references(element, output),
        IdlType::ComArc(_)
        | IdlType::ComWeak(_)
        | IdlType::ComBox(_)
        | IdlType::Borrowed(_)
        | IdlType::BorrowedMut(_)
        | IdlType::Vector(_)
        | IdlType::UnsizedSlice(_)
        | IdlType::Slice(_)
        | IdlType::OutputSlice(_)
        | IdlType::Unit
        | IdlType::Scalar(_)
        | IdlType::String => {}
    }
}

/// Flags share their value's inherent namespace with per-value IDL metadata.
/// Run at authored and closed stages so unused templates cannot hide conflicts.
fn validate_metadata_names(bit_enum: &BitEnum) -> Result<(), ResolutionError> {
    for flag in &bit_enum.flags {
        if flag.name == crate::metadata_names::VALUE_METADATA_MEMBER {
            return Err(source_error(
                "EIDL021",
                &flag.span,
                format!("flag {} conflicts with generated per-value metadata", flag.name),
                "choose a distinct flag name",
            ));
        }
    }
    Ok(())
}

/// Checks every bit pattern against the selected unsigned storage width.
fn validate_bit_enum(declaration: &Declaration, bit_enum: &BitEnum) -> Result<(), ResolutionError> {
    validate_metadata_names(bit_enum)?;
    let (_, maximum) = repr_range(bit_enum.repr);
    let mut values = HashMap::<u64, SourceSpan>::new();
    for flag in &bit_enum.flags {
        let value = i128::from(flag.value);
        if value > maximum {
            return Err(source_error(
                "EIDL040",
                &flag.span,
                format!("bit enum {} flag {} value {value} does not fit its representation", declaration.name, flag.name),
                "value is outside the selected representation",
            ));
        }
        if let Some(previous) = values.insert(flag.value, flag.span.clone()) {
            return Err(ResolutionError {
                diagnostics: vec![
                    Diagnostic::new("EIDL041", format!("bit enum {} flag {} repeats value {value}", declaration.name, flag.name))
                        .primary(&flag.span, "duplicate bit pattern")
                        .secondary(&previous, "value first assigned here"),
                ],
            });
        }
    }
    Ok(())
}

/// Checks enum discriminants against representation range and uniqueness.
fn validate_enum(declaration: &Declaration, enumeration: &Enum) -> Result<(), ResolutionError> {
    for variant in &enumeration.variants {
        if variant.name == crate::metadata_names::VALUE_METADATA_MEMBER {
            return Err(source_error(
                "EIDL021",
                &variant.span,
                format!("enum {} variant {} conflicts with generated type metadata", declaration.name, variant.name),
                "reserved generated metadata member",
            ));
        }
    }
    if enumeration.has_payload() {
        if let Some(variant) = enumeration.variants.iter().find(|variant| variant.discriminant.is_some()) {
            return Err(source_error(
                "EIDL073",
                &variant.span,
                format!("payload enum {} cannot assign an explicit value to {}", declaration.name, variant.name),
                "remove every explicit assignment; payload enum tags follow declaration order",
            ));
        }
    }
    if enumeration.names.is_some() && !enumeration.dense {
        return Err(source_error(
            "EIDL042",
            &declaration.span,
            format!("enum {} uses canonical names without `#[dense]`", declaration.name),
            "canonical names require a dense enum",
        ));
    }
    if enumeration.dense
        && (!matches!(enumeration.repr, EnumRepr::U8 | EnumRepr::U16 | EnumRepr::U32)
            || enumeration.variants.iter().any(|variant| !matches!(variant.fields, VariantFields::Unit)))
    {
        return Err(source_error(
            "EIDL043",
            &declaration.span,
            format!("dense enum {} must use an unsigned representation and unit variants", declaration.name),
            "invalid dense-enum shape",
        ));
    }
    if enumeration.dense {
        for variant in &enumeration.variants {
            if let Some(member) = NcComDenseEnumMember::ALL
                .into_iter()
                .find(|member| member.is_emitted(enumeration.names.is_some()) && member.name() == variant.name)
            {
                return Err(source_error(
                    "EIDL021",
                    &variant.span,
                    format!(
                        "enum {} variant {} conflicts with generated dense-enum member {}",
                        declaration.name,
                        variant.name,
                        member.name()
                    ),
                    "this spelling is part of the generated public dense-enum API",
                ));
            }
        }
    }
    let (minimum, maximum) = repr_range(enumeration.repr);
    let mut previous = -1i128;
    let mut values = HashMap::<i128, SourceSpan>::new();
    for (ordinal, variant) in enumeration.variants.iter().enumerate() {
        let value = variant.discriminant.map_or_else(
            || {
                previous.checked_add(1).ok_or_else(|| {
                    source_error(
                        "EIDL044",
                        &variant.span,
                        format!("enum {} discriminant overflow", declaration.name),
                        "implicit discriminant overflows",
                    )
                })
            },
            |value| Ok(i128::from(value)),
        )?;
        if value < minimum || value > maximum {
            return Err(source_error(
                "EIDL045",
                &variant.span,
                format!(
                    "enum {} variant {} discriminant {value} does not fit its representation",
                    declaration.name, variant.name
                ),
                "value is outside the selected representation",
            ));
        }
        if let Some(previous) = values.insert(value, variant.span.clone()) {
            return Err(ResolutionError {
                diagnostics: vec![
                    Diagnostic::new(
                        "EIDL046",
                        format!("enum {} variant {} repeats discriminant {value}", declaration.name, variant.name),
                    )
                    .primary(&variant.span, "duplicate discriminant")
                    .secondary(&previous, "discriminant first assigned here"),
                ],
            });
        }
        if enumeration.dense && value != ordinal as i128 {
            return Err(source_error(
                "EIDL047",
                &variant.span,
                format!(
                    "dense enum {} variant {} must use discriminant {ordinal}; found {value}",
                    declaration.name, variant.name
                ),
                "non-contiguous dense discriminant",
            ));
        }
        previous = value;
    }
    Ok(())
}

/// Returns the inclusive integer range for one enum representation.
fn repr_range(repr: EnumRepr) -> (i128, i128) {
    match repr {
        EnumRepr::U8 => (0, i128::from(u8::MAX)),
        EnumRepr::U16 => (0, i128::from(u16::MAX)),
        EnumRepr::U32 => (0, i128::from(u32::MAX)),
        EnumRepr::I8 => (i128::from(i8::MIN), i128::from(i8::MAX)),
        EnumRepr::I16 => (i128::from(i16::MIN), i128::from(i16::MAX)),
        EnumRepr::I32 => (i128::from(i32::MIN), i128::from(i32::MAX)),
    }
}

/// Explicit inheritance requires an ordinary generated interface declaration.
/// Check direct uses after binding and substituted uses after specialization.
fn validate_intrinsic_base(base: &NamedType) -> Result<(), ResolutionError> {
    if matches!(base.binding, Binding::Intrinsic(_)) {
        return Err(source_error(
            "EIDL050",
            &base.span,
            format!("intrinsic type {} cannot be an explicit interface base", base.rust_path()),
            "choose a generated interface or a closed specialization as the base",
        ));
    }
    Ok(())
}

/// Requires each base or required projection to name a generated interface.
fn validate_interface_bases(interface: &crate::Interface, entries: &[ModuleEntry], owner: &str) -> Result<(), ResolutionError> {
    let mut identities = HashMap::<(usize, NcGuid), SourceSpan>::new();
    for base in &interface.bases {
        validate_intrinsic_base(base)?;
        let symbol = resolve_named(base, entries)?;
        if symbol.kind != SymbolKind::Interface {
            return Err(kind_mismatch_error(
                symbol,
                entries,
                &base.span,
                format!("{owner} base {} is not an interface", base.rust_path()),
                "expected an interface base",
                "interface",
            ));
        }
        if let DeclarationKind::Interface(required) = &entries[symbol.module].module.declarations[symbol.declaration].kind {
            if !interface.threading.supports(required.threading) {
                return Err(source_error(
                    "EIDL052",
                    &base.span,
                    format!("{owner} cannot weaken the threading promise of {}", base.rust_path()),
                    "declare an interface mode that includes every guarantee of this base",
                ));
            }
        }
        if let Some(previous) = identities.insert((symbol.module, symbol.id), base.span.clone()) {
            return Err(ResolutionError {
                diagnostics: vec![
                    Diagnostic::new("EIDL051", format!("{owner} repeats interface {}", base.rust_path()))
                        .primary(&base.span, "repeated base interface")
                        .secondary(&previous, "base first listed here"),
                ],
            });
        }
    }
    Ok(())
}

/// Rejects handle lookup conflicts at authored spans, even for unused templates.
/// Generated/specialized methods reuse the same policy during final validation.
fn validate_method_names(interface: &crate::Interface) -> Result<(), ResolutionError> {
    let prefix = crate::codegen::InterfaceVTablePrefix::select(!interface.bases.is_empty());
    let diagnostics = interface
        .methods
        .iter()
        .filter(|method| neocogi_com::is_reserved_com_method(&method.name) || method.name == prefix.name())
        .map(|method| {
            Diagnostic::new(
                "EIDL100",
                if method.name == prefix.name() {
                    format!("COM method `{}` conflicts with the generated `{}` vtable prefix", method.name, prefix.name())
                } else {
                    format!("COM method `{}` conflicts with a COM handle operation", method.name)
                },
            )
            .primary(&method.span, "choose a distinct interface method name")
        })
        .collect::<Vec<_>>();
    if diagnostics.is_empty() {
        Ok(())
    } else {
        Err(ResolutionError { diagnostics })
    }
}

/// Validates ordinary signatures and generated output getters in vtable order.
fn validate_methods(
    interface: &crate::Interface,
    entries: &[ModuleEntry],
    values: &crate::ValueGraph,
    values_with_empty_arrays: &BTreeSet<&str>,
    borrow_values: &BTreeSet<&str>,
    declaration: &Declaration,
) -> Result<(), ResolutionError> {
    let mut diagnostics = Vec::new();
    let owner = authored_declaration_name(declaration);
    collect_diagnostics(&mut diagnostics, validate_method_names(interface));
    for method in &interface.methods {
        for parameter in &method.parameters {
            collect_diagnostics(
                &mut diagnostics,
                validate_parameter(
                    parameter,
                    method.is_fallible(),
                    entries,
                    values,
                    values_with_empty_arrays,
                    borrow_values,
                    &format!("{owner}::{} parameter {}", method.name, parameter.name),
                ),
            );
        }
        let context = format!("{owner}::{} result", method.name);
        collect_diagnostics(&mut diagnostics, validate_result(method, entries, values, values_with_empty_arrays, &context));
        let writes_output = method
            .parameters
            .iter()
            .any(|parameter| parameter.passing() == Some(ParameterPassing::OutputBuffer));
        if !writes_output {
            continue;
        }
        let (message, label) = match method.return_passing() {
            Some(ReturnPassing::BorrowedResult { .. } | ReturnPassing::TaggedBorrow { .. }) => {
                ("a borrowed result cannot accompany writable buffers", "unsupported borrowed result")
            }
            _ => continue,
        };
        let mut diagnostic = Diagnostic::new("EIDL062", format!("{context}: {message}")).primary(&method.span, label);
        if let Some(specialization) = &declaration.specialization {
            diagnostic = diagnostic.secondary(&specialization.template.span, "specialization requested here");
        }
        diagnostics.push(diagnostic);
    }
    if diagnostics.is_empty() {
        Ok(())
    } else {
        Err(ResolutionError { diagnostics })
    }
}

/// Visits message storage without synthesizing callback methods or delivery parameters.
pub(crate) fn value_fields(declaration: &Declaration) -> Vec<&IdlType> {
    match &declaration.kind {
        DeclarationKind::Struct(record) => record.fields.iter().map(|field| &field.ty).collect(),
        DeclarationKind::Enum(enumeration) => enumeration
            .variants
            .iter()
            .flat_map(|variant| match &variant.fields {
                VariantFields::Unit => Vec::new(),
                VariantFields::Tuple(fields) => fields.iter().collect(),
                VariantFields::Named(fields) => fields.iter().map(|field| &field.ty).collect(),
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// One stored field use retains source context independently of its type binding.
struct StoredField<'a> {
    /// A sole tuple field can borrow an interface at a method root.
    interface_borrow: bool,
    /// A direct shared owner can move when this case is returned.
    shared_owner: bool,
    /// Authored or substituted value type under this field's storage rules.
    ty: &'a IdlType,
    /// Original field/tuple location, including template provenance.
    span: &'a SourceSpan,
    /// Concrete declaration/variant/field name used in an author diagnostic.
    context: String,
}

/// Enumerates stored fields once for both authored and substituted admission.
fn stored_fields(declaration: &Declaration) -> Vec<StoredField<'_>> {
    match &declaration.kind {
        DeclarationKind::Struct(record) => record
            .fields
            .iter()
            .map(|field| StoredField {
                interface_borrow: false,
                shared_owner: false,
                ty: &field.ty,
                span: &field.span,
                context: format!("struct {} field {}", declaration.name, field.name),
            })
            .collect(),
        DeclarationKind::Enum(enumeration) => enumeration
            .variants
            .iter()
            .flat_map(|variant| {
                let prefix = format!("enum {} variant {} field", declaration.name, variant.name);
                match &variant.fields {
                    VariantFields::Unit => Vec::new(),
                    VariantFields::Tuple(fields) => fields
                        .iter()
                        .enumerate()
                        .map(|(index, ty)| StoredField {
                            interface_borrow: matches!(fields.as_slice(), [IdlType::Borrowed(_) | IdlType::BorrowedMut(_)]),
                            shared_owner: matches!(fields.as_slice(), [IdlType::ComArc(_)]),
                            ty,
                            span: &variant.span,
                            context: format!("{prefix} {index}"),
                        })
                        .collect(),
                    VariantFields::Named(fields) => fields
                        .iter()
                        .map(|field| StoredField {
                            interface_borrow: false,
                            shared_owner: false,
                            ty: &field.ty,
                            span: &field.span,
                            context: format!("{prefix} {}", field.name),
                        })
                        .collect(),
                }
            })
            .collect(),
        DeclarationKind::BitEnum(_) | DeclarationKind::Interface(_) => Vec::new(),
    }
}

/// Tests the resolved enum's own cases without allocating field diagnostics.
pub(crate) fn borrowed_enum(declaration: &Declaration) -> bool {
    matches!(&declaration.kind, DeclarationKind::Enum(enumeration) if EnumCases::of(enumeration).borrow.is_some())
}

/// A value template can substitute a direct borrow for a parameter used as
/// the sole tuple field of a variant. A nested borrow is never a value argument.
fn is_direct_borrow_argument(specialization: &crate::Specialization, index: usize, argument: &IdlType, entries: &[ModuleEntry]) -> bool {
    if !matches!(argument, IdlType::Borrowed(_) | IdlType::BorrowedMut(_)) {
        return false;
    }
    let template = source_template(specialization, entries);
    matches!(&template.kind, DeclarationKind::Enum(enumeration) if enumeration.variants.iter().any(|variant|
        matches!(&variant.fields, VariantFields::Tuple(fields)
            if matches!(fields.as_slice(), [IdlType::Named(name)]
                if matches!(name.binding, Binding::Parameter { position } if position as usize == index)))))
}

/// Storage carries the declaration's generic arguments even when a field does
/// not use its parameter. Interface handles keep their separate call contracts.
fn reaches_interface_borrow(ty: &IdlType, entries: &[ModuleEntry], borrowed_values: &BTreeSet<&str>) -> bool {
    match ty {
        IdlType::Borrowed(_) | IdlType::BorrowedMut(_) => return true,
        IdlType::Named(_) | IdlType::Array { .. } | IdlType::Vector(_) => {}
        _ => return false,
    }
    let mut work = vec![ty];
    let mut seen = BTreeSet::new();
    while let Some(ty) = work.pop() {
        match ty {
            IdlType::Named(name) => {
                if let Ok(symbol) = resolve_named(name, entries) {
                    let entry = &entries[symbol.module];
                    let declaration = &entry.module.declarations[symbol.declaration];
                    if matches!(declaration.kind, DeclarationKind::Interface(_)) || !seen.insert((symbol.module, symbol.declaration)) {
                        continue;
                    }
                    if borrowed_values.contains(entry.declaration_identities[symbol.declaration].qualified_name.as_str()) {
                        return true;
                    }
                    if let Some(specialization) = &declaration.specialization {
                        work.extend(&specialization.arguments);
                    }
                }
            }
            IdlType::Array { element, .. } | IdlType::Vector(element) => work.push(element),
            IdlType::Borrowed(_) | IdlType::BorrowedMut(_) => return true,
            _ => {}
        }
    }
    false
}

/// Strip nested containers once. Ownership wrappers still need their own
/// target checks, so the traversal stops at those wrappers.
fn field_leaf(mut ty: &IdlType) -> &IdlType {
    while let IdlType::Array { element, .. } | IdlType::Vector(element) = ty {
        ty = element;
    }
    ty
}

/// Text requires different guidance in storage and in copied wires.
enum ValueUse {
    /// Owned record fields and enum payloads can store String.
    Stored,
    /// A substituted field points at the application, with a secondary
    /// label at the template field added by collect_field_diagnostics.
    Substituted,
    /// A copied slot, array or buffer requires self-contained elements.
    Copied,
}

/// Check the leaf before declaration lookup. Binding distinguishes
/// the text intrinsic from a type parameter or declaration.
fn validate_field_form(ty: &IdlType, usage: ValueUse, context: &str, span: &SourceSpan) -> Result<(), ResolutionError> {
    match ty {
        IdlType::Named(name) if name.is_str() => {
            let (origin, advice) = match usage {
                ValueUse::Stored => (&name.span, "use String to store owned text"),
                ValueUse::Substituted => (span, "use String to store owned text"),
                ValueUse::Copied => (&name.span, "use a fixed-size copied element, such as u8 for UTF-8 bytes"),
            };
            Err(source_error("EIDL060", origin, format!("{context} cannot contain unsized str"), advice))
        }
        IdlType::Borrowed(_) | IdlType::BorrowedMut(_) | IdlType::Slice(_) | IdlType::UnsizedSlice(_) | IdlType::OutputSlice(_) => Err(source_error(
            "EIDL060",
            span,
            format!("{context} requires an owned field"),
            "use Vec<T> for indirect ownership; borrowed fields cannot escape a call",
        )),
        _ => Ok(()),
    }
}

/// Check the bound leaf after substitution, preserving the request's span.
fn validate_field_type(ty: &IdlType, usage: ValueUse, entries: &[ModuleEntry], context: &str, span: &SourceSpan) -> Result<(), ResolutionError> {
    let leaf = field_leaf(ty);
    validate_field_form(leaf, usage, context, span)?;
    match leaf {
        IdlType::Unit | IdlType::Scalar(_) | IdlType::String => Ok(()),
        IdlType::ComArc(value) | IdlType::ComWeak(value) | IdlType::ComBox(value) => validate_object_target(value, entries, context, span),
        IdlType::Named(name) => {
            if builtin_object(name).is_some() {
                return Err(source_error(
                    "EIDL060",
                    span,
                    format!("{context} must spell owned references as ComArc<{}>", name.rust_path()),
                    "an object contract is not inline value storage",
                ));
            }
            let symbol = resolve_named(name, entries)?;
            match symbol.kind {
                SymbolKind::Value => Ok(()),
                SymbolKind::Interface => Err(source_error(
                    "EIDL060",
                    span,
                    format!("{context} must spell owned references as ComArc<{}>", name.rust_path()),
                    "an object contract is not inline value storage",
                )),
            }
        }
        IdlType::Array { .. } | IdlType::Vector(_) => unreachable!("containers already stripped"),
        IdlType::Borrowed(_) | IdlType::BorrowedMut(_) | IdlType::Slice(_) | IdlType::UnsizedSlice(_) | IdlType::OutputSlice(_) => {
            unreachable!("field form already rejected")
        }
    }
}

/// Checks an explicit owner or borrowed interface without treating it as stored data.
fn validate_object_target(ty: &IdlType, entries: &[ModuleEntry], context: &str, span: &SourceSpan) -> Result<(), ResolutionError> {
    if let IdlType::Named(name) = ty {
        if builtin_object(name).is_some() {
            return Ok(());
        }
        if !name.is_str() && resolve_named(name, entries)?.kind == SymbolKind::Interface {
            return Ok(());
        }
    }
    Err(source_error(
        "EIDL060",
        span,
        format!("{context}: COM references require a closed interface contract"),
        "invalid interface target",
    ))
}

/// Reads copied use-site eligibility from the resolved structural graph.
/// Layout validation separately reports inline cycles with source spans.
fn copied_type(ty: &IdlType, entries: &[ModuleEntry], values: &crate::ValueGraph) -> bool {
    match ty {
        IdlType::Unit | IdlType::Scalar(_) => true,
        IdlType::Array { element, .. } => copied_type(element, entries, values),
        IdlType::Named(name) => resolve_named(name, entries).is_ok_and(|symbol| {
            let qualified = &entries[symbol.module].declaration_identities[symbol.declaration].qualified_name;
            values.definitions.get(qualified).is_some_and(|value| value.copied)
        }),
        _ => false,
    }
}

/// Detects ownership that cannot be projected as a repeatable borrowed value.
fn contains_boxed_owner(mut ty: &IdlType, entries: &[ModuleEntry], values: &crate::ValueGraph) -> bool {
    loop {
        match ty {
            IdlType::ComBox(_) => return true,
            IdlType::Array { element, .. } | IdlType::Vector(element) => ty = element,
            IdlType::Named(name) => {
                return resolve_named(name, entries).is_ok_and(|symbol| {
                    let qualified = &entries[symbol.module].declaration_identities[symbol.declaration].qualified_name;
                    values.definitions.get(qualified).is_some_and(|definition| !definition.repeatable)
                });
            }
            _ => return false,
        }
    }
}

/// Reports the supported call alternatives for a move-only aggregate.
fn boxed_field_in_wire(context: &str, span: &SourceSpan) -> ResolutionError {
    source_error(
        "EIDL060",
        span,
        format!("{context} would transport a value containing an exclusive owner"),
        "use a direct boxed transfer or a borrowed boxed interface",
    )
}

/// One admitted definition for a canonical name. The bound origin proves the
/// entire deterministic substitution before capabilities or fingerprints exist.
struct CanonicalOrigin {
    /// Semantic definition, independent of a consumer's projection or UUID hash.
    origin: crate::binding::SemanticOrigin,
    /// Existing nominal ID; origin validation does not change ABI encoding.
    id: NcGuid,
    /// First physical declaration, used for diagnostics and the graph backstop.
    location: (usize, usize),
    /// Only repeated closed projections may share a canonical name.
    closed: bool,
}

/// Authorizes reuse once, before any string-keyed consumer can lose a definition.
fn admit_canonical_origins(entries: &[ModuleEntry]) -> Result<HashMap<String, CanonicalOrigin>, ResolutionError> {
    use crate::binding::{DeclarationKey, SemanticOrigin, semantic_origin_named};
    let mut admitted = HashMap::<String, CanonicalOrigin>::new();
    for (module_index, entry) in entries.iter().enumerate() {
        for (declaration_index, declaration) in entry.module.declarations.iter().enumerate() {
            let identity = &entry.declaration_identities[declaration_index];
            let origin = if let Some(specialization) = &declaration.specialization {
                let name = &specialization.template;
                // The retained bound template fixes every contract attribute;
                // finite arguments fix substitution, including phantom fields.
                let key = name.binding.declaration().expect("bound template");
                assert!(entries[key.module].module.templates.iter().any(|template| template.name == key.name));
                semantic_origin_named(name, &specialization.arguments)?
            } else {
                SemanticOrigin::Nominal(DeclarationKey {
                    module: module_index,
                    name: declaration.name.clone(),
                })
            };
            let candidate = CanonicalOrigin {
                origin,
                id: identity.id,
                location: (module_index, declaration_index),
                closed: declaration.specialization.is_some(),
            };
            match admitted.entry(identity.qualified_name.clone()) {
                std::collections::hash_map::Entry::Vacant(slot) => {
                    slot.insert(candidate);
                }
                std::collections::hash_map::Entry::Occupied(slot) => {
                    let previous = slot.get();
                    if !(previous.closed && candidate.closed && previous.id == candidate.id && previous.origin == candidate.origin) {
                        let (owner, index) = previous.location;
                        let first = &entries[owner].module.declarations[index];
                        return Err(ResolutionError {
                            diagnostics: vec![
                                Diagnostic::new(
                                    "EIDL060",
                                    format!("canonical declaration {:?} has conflicting semantic origins", identity.qualified_name),
                                )
                                .primary(&declaration.span, "conflicting definition")
                                .secondary(&first.span, "first definition"),
                            ],
                        });
                    }
                }
            }
        }
    }
    Ok(admitted)
}

/// Resolves field paths once into finite named graph edges, including indirect recursion.
/// Repeated projections reuse their admitted node; no shape is silently overwritten.
fn resolve_value_graph(entries: &[ModuleEntry], admitted: &HashMap<String, CanonicalOrigin>) -> Result<crate::ValueGraph, ResolutionError> {
    fn field(ty: &IdlType, entries: &[ModuleEntry]) -> Result<crate::ValueType, ResolutionError> {
        use crate::ValueType as V;
        Ok(match ty {
            IdlType::ComWeak(value) => match field(value, entries)? {
                V::Object(name) => V::WeakObject(name),
                other => other,
            },
            IdlType::ComBox(value) => match field(value, entries)? {
                V::Object(name) => V::BoxedObject(name),
                other => other,
            },
            IdlType::ComArc(value) => match field(value, entries)? {
                V::Object(name) => V::Object(name),
                other => other,
            },
            IdlType::Unit => V::Unit,
            IdlType::Scalar(scalar) => V::Scalar(*scalar),
            IdlType::String => V::Text,
            // Substitution can introduce unsized text. Like invalid slices,
            // keep a placeholder until storage validation reports every bad
            // field. A missing nominal edge would imply a bogus boxed owner.
            // A graph containing this placeholder cannot pass validation.
            IdlType::Named(name) if name.is_str() => V::Unit,
            IdlType::Named(name) if builtin_object(name).is_some() => V::Object(name.segments.join(".")),
            IdlType::Named(name) => {
                let Ok(symbol) = resolve_named(name, entries) else {
                    // Keep diagnostic collection in validate_module; unresolved
                    // edges are never eligible for copied lowering.
                    return Ok(V::Named(name.segments.join(".")));
                };
                let name = entries[symbol.module].declaration_identities[symbol.declaration].qualified_name.clone();
                match symbol.kind {
                    SymbolKind::Value => V::Named(name),
                    _ => V::Object(name),
                }
            }
            IdlType::Vector(value) => V::Sequence(Box::new(field(value, entries)?)),
            IdlType::Array { element, len } => V::Array(Box::new(field(element, entries)?), *len),
            IdlType::Borrowed(_) | IdlType::BorrowedMut(_) => V::BorrowedObject,
            IdlType::Slice(_) | IdlType::OutputSlice(_) | IdlType::UnsizedSlice(_) => V::Unit,
        })
    }
    let mut graph = crate::ValueGraph::default();
    for entry in entries {
        for (declaration_index, declaration) in entry.module.declarations.iter().enumerate() {
            if matches!(declaration.kind, DeclarationKind::Interface(_)) {
                continue;
            }
            let name = entry.declaration_identities[declaration_index].qualified_name.clone();
            let fields = value_fields(declaration)
                .into_iter()
                .map(|ty| field(ty, entries))
                .collect::<Result<Vec<_>, _>>()?;
            let proof = admitted.get(&name).expect("canonical admission precedes value analysis");
            let definition = crate::ValueDefinition {
                name: name.clone(),
                fields,
                copied: true,
                repeatable: true,
                persistence: crate::Persistence::Supported,
            };
            match graph.definitions.entry(name) {
                std::collections::btree_map::Entry::Vacant(slot) => {
                    slot.insert(definition);
                }
                std::collections::btree_map::Entry::Occupied(slot) => {
                    // Admission already proves full template/argument meaning,
                    // not merely these flattened fields. This is a backstop
                    // against a later lowering bug under that established rule.
                    if slot.get() != &definition {
                        let (owner, first) = proof.location;
                        return Err(ResolutionError {
                            diagnostics: vec![
                                Diagnostic::new("EIDL060", "admitted projections have inconsistent value shapes")
                                    .primary(&declaration.span, "inconsistent projection")
                                    .secondary(&entries[owner].module.declarations[first].span, "first admitted projection"),
                            ],
                        });
                    }
                }
            }
        }
    }
    graph.resolve_capabilities();
    Ok(graph)
}

/// Requires an implemented self-contained copied lowering at this method position.
fn validate_value_type(
    ty: &IdlType,
    entries: &[ModuleEntry],
    values: &crate::ValueGraph,
    values_with_empty_arrays: &BTreeSet<&str>,
    context: &str,
    span: &SourceSpan,
) -> Result<(), ResolutionError> {
    validate_field_type(ty, ValueUse::Copied, entries, context, span)?;
    if copied_type(ty, entries, values) {
        validate_live_array_lengths(ty, entries, values_with_empty_arrays, context, span)
    } else if contains_boxed_owner(ty, entries, values) {
        Err(boxed_field_in_wire(context, span))
    } else {
        Err(source_error(
            "EIDL060",
            span,
            format!("{context} has no copied ABI lowering"),
            "borrow a named value with &; strings, sequences and object fields use the checked borrowed value representation",
        ))
    }
}

/// A plain call cannot recover if the provider must allocate to decode a
/// readable slice. Unit has a distinct wire byte. Integer-domain wrappers
/// accept raw values outside the live domain and require checked conversion.
/// Traverse each bound declaration once. Generated assertions cover remaining
/// target-specific layout facts and imported Rust bindings.
fn needs_input_conversion<'a>(ty: &'a IdlType, entries: &'a [ModuleEntry]) -> bool {
    let mut work = vec![ty];
    let mut visited = BTreeSet::new();
    while let Some(ty) = work.pop() {
        match ty {
            IdlType::Unit => return true,
            IdlType::Array { element, .. } => work.push(element),
            IdlType::Named(name) => {
                let Ok(symbol) = resolve_named(name, entries) else { continue };
                if !visited.insert((symbol.module, symbol.declaration)) {
                    continue;
                }
                let declaration = &entries[symbol.module].module.declarations[symbol.declaration];
                match &declaration.kind {
                    DeclarationKind::BitEnum(_) => return true,
                    DeclarationKind::Enum(enumeration) if !enumeration.has_payload() => return true,
                    _ => work.extend(value_fields(declaration)),
                }
            }
            _ => {}
        }
    }
    false
}

/// Checks array lengths in a closed callable value position. The cached named
/// proof already covers all fields and does not need to unfold a declaration.
fn validate_live_array_lengths(
    mut ty: &IdlType,
    entries: &[ModuleEntry],
    values_with_empty_arrays: &BTreeSet<&str>,
    context: &str,
    span: &SourceSpan,
) -> Result<(), ResolutionError> {
    let reaches_empty = loop {
        match ty {
            IdlType::Array { len: 0, .. } => break true,
            IdlType::Array { element, .. } => ty = element,
            IdlType::Named(name) => {
                break resolve_named(name, entries).is_ok_and(|symbol| {
                    let identity = &entries[symbol.module].declaration_identities[symbol.declaration];
                    values_with_empty_arrays.contains(identity.qualified_name.as_str())
                });
            }
            _ => break false,
        }
    };
    if reaches_empty {
        return Err(source_error(
            "EIDL101",
            span,
            format!("{context} reaches a zero-length fixed array in its live wire"),
            "live value wires require positive fixed-array lengths",
        ));
    }
    Ok(())
}

/// Validates the payload using its already selected directional passing contract.
fn validate_parameter(
    parameter: &crate::Parameter,
    fallible: bool,
    entries: &[ModuleEntry],
    values: &crate::ValueGraph,
    values_with_empty_arrays: &BTreeSet<&str>,
    borrow_values: &BTreeSet<&str>,
    context: &str,
) -> Result<(), ResolutionError> {
    let ty = &parameter.ty;
    let payload = parameter.payload();
    let span = type_span(ty).unwrap_or(&parameter.span);
    match parameter.passing() {
        Some(ParameterPassing::TaggedBorrow) => Ok(()),
        Some(ParameterPassing::MutableBorrow | ParameterPassing::OwnerBorrow(_) | ParameterPassing::ConsumingBox) => {
            validate_object_target(payload, entries, context, span)
        }
        Some(ParameterPassing::SharedBorrow | ParameterPassing::BorrowedText) => Ok(()),
        Some(ParameterPassing::BorrowedValue) => {
            if reaches_interface_borrow(payload, entries, borrow_values) {
                return Err(source_error(
                    "EIDL061",
                    span,
                    format!("{context} must pass an enum with an interface borrow by value"),
                    "extra reference to a borrowed enum",
                ));
            }
            if contains_boxed_owner(payload, entries, values) {
                return Err(boxed_field_in_wire(context, span));
            }
            validate_live_array_lengths(payload, entries, values_with_empty_arrays, context, span)
        }
        Some(ParameterPassing::InputBuffer | ParameterPassing::OutputBuffer) => {
            validate_value_type(payload, entries, values, values_with_empty_arrays, context, span)?;
            if !fallible && parameter.passing() == Some(ParameterPassing::InputBuffer) && needs_input_conversion(payload, entries) {
                return Err(source_error(
                    "EIDL102",
                    span,
                    format!("{context} needs a converted input slice"),
                    "the provider may need to allocate storage. Declare ComResult<…, Status> or use a directly borrowable element",
                ));
            }
            Ok(())
        }
        Some(ParameterPassing::Copied) => match ty {
            IdlType::Named(name) if name.is_str() => Err(source_error(
                "EIDL061",
                span,
                format!("{context} must borrow str as &str"),
                "unsized string parameter",
            )),
            IdlType::Named(name) if builtin_object(name).is_some() => Err(source_error(
                "EIDL060",
                span,
                format!("{context} must borrow interface values with &"),
                "borrow the built-in interface with `&`",
            )),
            IdlType::Named(name) => {
                let symbol = resolve_named(name, entries)?;
                match symbol.kind {
                    SymbolKind::Value => validate_value_type(ty, entries, values, values_with_empty_arrays, context, span),
                    SymbolKind::Interface => Err(kind_mismatch_error(
                        symbol,
                        entries,
                        span,
                        format!("{context} must borrow interface values with &"),
                        format!("{} values require an explicit borrow", symbol.kind.description()),
                        "borrow the object type with `&`",
                    )),
                }
            }
            _ => validate_value_type(ty, entries, values, values_with_empty_arrays, context, span),
        },
        None => {
            let (message, label) = match ty {
                IdlType::Borrowed(_) => (format!("{context} has an unsupported borrowed type"), "unsupported borrow"),
                _ => (format!("{context} has no valid input ownership"), "invalid parameter type"),
            };
            Err(source_error("EIDL061", span, message, label))
        }
    }
}

/// Diagnoses an incompatible result shape for a scoped callback.
pub(crate) fn scoped_result_shape_error(method: &Method, context: &str) -> ResolutionError {
    source_error(
        "EIDL062",
        &method.span,
        format!("{context}: #[scoped] requires an enum with a borrowed interface case"),
        "a case needs one interface borrow as its sole tuple field",
    )
}

/// Capabilities selected by the enum's own cases, before method direction.
#[derive(Clone, Copy, Default)]
pub(crate) struct EnumCases {
    /// Present for a borrowing enum and true if any case needs exclusive access.
    pub(crate) borrow: Option<bool>,
    /// A case can transfer one independent strong owner.
    pub(crate) shared_owner: bool,
}

impl EnumCases {
    /// Collects both capabilities from the resolved variants. A borrow sets the
    /// enum lifetime even when a different case can transfer an owner.
    pub(crate) fn of(enumeration: &Enum) -> Self {
        let mut cases = Self::default();
        for variant in &enumeration.variants {
            let VariantFields::Tuple(fields) = &variant.fields else { continue };
            match fields.as_slice() {
                [IdlType::BorrowedMut(_)] => cases.borrow = Some(true),
                [IdlType::Borrowed(_)] => {
                    cases.borrow.get_or_insert(false);
                }
                [IdlType::ComArc(_)] => cases.shared_owner = true,
                _ => {}
            }
        }
        cases
    }
}

/// Classifies a bound enum once. Each variant can contain one direct
/// interface capability or the copied fields of an ordinary enum case.
fn classify_callable_enums(
    entries: &mut [ModuleEntry],
    values: &crate::ValueGraph,
    values_with_empty_arrays: &BTreeSet<&str>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut checked = HashMap::new();
    for module in 0..entries.len() {
        for declaration in 0..entries[module].module.declarations.len() {
            let DeclarationKind::Interface(interface) = &entries[module].module.declarations[declaration].kind else {
                continue;
            };
            for method in 0..interface.methods.len() {
                let DeclarationKind::Interface(interface) = &entries[module].module.declarations[declaration].kind else {
                    unreachable!()
                };
                let signature = &interface.methods[method];
                let mut inputs = Vec::new();
                for (index, parameter) in signature.parameters.iter().enumerate() {
                    if parameter.passing() != Some(ParameterPassing::Copied) {
                        continue;
                    }
                    let cases = callable_enum_cases(&parameter.ty, entries, values, values_with_empty_arrays, &mut checked, diagnostics);
                    if !cases.shared_owner && cases.borrow.is_some() {
                        inputs.push(index);
                    }
                }
                let mut result = None;
                if signature.return_passing() == Some(ReturnPassing::Copied) {
                    let cases = callable_enum_cases(&signature.output, entries, values, values_with_empty_arrays, &mut checked, diagnostics);
                    if let Some(mutable) = cases.borrow {
                        if !signature.is_scoped() || !cases.shared_owner {
                            result = Some(ReturnPassing::TaggedBorrow { mutable, scoped: signature.is_scoped() });
                        }
                    } else if cases.shared_owner {
                        result = Some(ReturnPassing::TaggedSharedOwner);
                    }
                }
                let DeclarationKind::Interface(interface) = &mut entries[module].module.declarations[declaration].kind else {
                    unreachable!()
                };
                let signature = &mut interface.methods[method];
                for index in inputs {
                    signature.parameters[index].passing = Some(ParameterPassing::TaggedBorrow);
                }
                if let Some(passing) = result {
                    signature.return_passing = Some(passing);
                }
            }
        }
    }
}

/// Checks the fields of a bound callable enum without using the template name.
fn callable_enum_cases(
    ty: &IdlType,
    entries: &[ModuleEntry],
    values: &crate::ValueGraph,
    values_with_empty_arrays: &BTreeSet<&str>,
    checked: &mut HashMap<(usize, usize), EnumCases>,
    diagnostics: &mut Vec<Diagnostic>,
) -> EnumCases {
    let IdlType::Named(name) = ty else { return EnumCases::default() };
    if name.binding.projection().is_none() {
        return EnumCases::default();
    }
    let Ok(symbol) = resolve_named(name, entries) else {
        return EnumCases::default();
    };
    *checked.entry((symbol.module, symbol.declaration)).or_insert_with(|| {
        let definition = &entries[symbol.module].module.declarations[symbol.declaration];
        let DeclarationKind::Enum(enumeration) = &definition.kind else {
            return EnumCases::default();
        };
        let cases = EnumCases::of(enumeration);
        if cases.borrow.is_some() || cases.shared_owner {
            for field in stored_fields(definition) {
                // Storage validation already reports unsized text with the
                // template and request spans. Avoid a second copied-slot error.
                if !field.interface_borrow && !field.shared_owner && !matches!(field_leaf(field.ty), IdlType::Named(name) if name.is_str()) {
                    let span = definition.specialization.as_ref().map_or(field.span, |_| &definition.span);
                    let validation = validate_value_type(field.ty, entries, values, values_with_empty_arrays, &field.context, span);
                    collect_field_diagnostics(diagnostics, validation, definition, field.span);
                }
            }
        }
        cases
    })
}

/// Validates result payload and distinguishes receiver-bound borrows from scoped callbacks.
fn validate_result(
    method: &Method,
    entries: &[ModuleEntry],
    values: &crate::ValueGraph,
    values_with_empty_arrays: &BTreeSet<&str>,
    context: &str,
) -> Result<(), ResolutionError> {
    let ty = &method.output;
    let passing = method.return_passing();
    let span = type_span(ty).unwrap_or(&method.span);
    let direct_scoped = method.is_scoped() && method.is_fallible() && matches!(passing, Some(ReturnPassing::BorrowedResult { .. }));
    if method.is_scoped() && !direct_scoped && !matches!(passing, Some(ReturnPassing::TaggedBorrow { scoped: true, .. })) {
        return Err(scoped_result_shape_error(method, context));
    }
    if !direct_scoped
        && matches!(
            passing,
            Some(ReturnPassing::BorrowedResult { mutable: true, .. } | ReturnPassing::TaggedBorrow { mutable: true, scoped: false })
        )
        && method.receiver != crate::Receiver::Mutable
    {
        return Err(source_error(
            "EIDL062",
            span,
            format!("{context}: a receiver-bound mutable result requires &mut self"),
            "borrow the receiver exclusively for the returned reference",
        ));
    }
    match passing {
        Some(ReturnPassing::Unit) => Ok(()),
        Some(ReturnPassing::Copied) if matches!(ty, IdlType::Named(name) if name.is_str()) => Err(source_error(
            "EIDL062",
            span,
            format!("{context}: return ComArc<INcString> for an owned COM string"),
            "unsized str cannot be returned by value",
        )),
        Some(ReturnPassing::Copied) => validate_value_type(ty, entries, values, values_with_empty_arrays, context, span),
        Some(ReturnPassing::TaggedSharedOwner | ReturnPassing::TaggedBorrow { .. }) => Ok(()),
        Some(ReturnPassing::SharedOwner | ReturnPassing::BoxOwner | ReturnPassing::SharedObserver | ReturnPassing::BorrowedResult { .. }) => {
            validate_object_target(method.return_payload(), entries, context, span)
        }
        None => {
            let (message, label) = match ty {
                IdlType::String => (
                    format!("{context}: return ComArc<INcString> for an owned COM string"),
                    "owned String values cannot escape a call-scoped wire guard",
                ),
                IdlType::Vector(_) => (
                    format!("{context} cannot transfer an owned collection through a call-scoped wire guard"),
                    "use an explicit COM collection contract or a caller-owned output buffer",
                ),
                _ => (format!("{context} cannot return a borrowed value"), "borrowed return type"),
            };
            Err(source_error("EIDL062", span, message, label))
        }
    }
}

/// Reads a concrete bound projection from the completed symbol table.
/// Lexical lookup happens only in bind::bind, before specialization.
fn resolve_named(name: &NamedType, entries: &[ModuleEntry]) -> Result<Symbol, ResolutionError> {
    let key = name
        .binding
        .projection()
        .ok_or_else(|| source_error("EIDL099", &name.span, "type has no bound concrete projection", "compiler binding invariant"))?;
    entries[key.module]
        .local_symbols
        .get(&key.name)
        .copied()
        .ok_or_else(|| source_error("EIDL099", &name.span, "bound declaration is absent", "compiler projection invariant"))
}

/// One active module whose dependencies are completed before its own digest.
/// The frame order is also the ancestry used for deterministic cycle errors.
struct FingerprintFrame {
    /// Canonical module index; a completed frame publishes exactly one digest.
    module: usize,
    /// First dependency not yet admitted in the module's canonical name order.
    next_dependency: usize,
}

/// Completes a module DAG with an explicit postorder walk. Only Complete slots
/// may supply a digest, and each slot is written before its state becomes
/// Complete. Canonical dependency order and encoding remain unchanged.
fn fingerprint_modules(entries: &[ModuleEntry]) -> Result<Vec<ContractDigests>, ResolutionError> {
    let mut states = vec![VisitState::Unvisited; entries.len()];
    let mut fingerprints = vec![ContractDigests::default(); entries.len()];
    let mut stack: Vec<FingerprintFrame> = Vec::new();
    for index in 0..entries.len() {
        match states[index] {
            VisitState::Complete => continue,
            VisitState::Unvisited => {}
            VisitState::Visiting => unreachable!("completed fingerprint root retains no active frames"),
        }
        states[index] = VisitState::Visiting;
        stack.push(FingerprintFrame { module: index, next_dependency: 0 });
        while let Some(frame) = stack.last_mut() {
            let module = frame.module;
            if let Some(&dependency) = entries[module].dependencies.get(frame.next_dependency) {
                frame.next_dependency += 1;
                match states[dependency] {
                    VisitState::Complete => {}
                    VisitState::Unvisited => {
                        states[dependency] = VisitState::Visiting;
                        stack.push(FingerprintFrame { module: dependency, next_dependency: 0 });
                    }
                    VisitState::Visiting => {
                        let cycle_start = stack.iter().position(|frame| frame.module == dependency).expect("visiting module has a frame");
                        let mut cycle = stack[cycle_start..].iter().map(|frame| entries[frame.module].name.as_str()).collect::<Vec<_>>();
                        cycle.push(entries[dependency].name.as_str());
                        return Err(error(
                            Some(&entries[dependency].name),
                            format!("contract dependency cycle: {}", cycle.join(" -> ")),
                        ));
                    }
                }
            } else {
                // Reconstruct only the direct canonical dependency list after
                // children finish; pending frames need no digest copies.
                let dependencies = entries[module]
                    .dependencies
                    .iter()
                    .map(|&dependency| {
                        debug_assert!(states[dependency] == VisitState::Complete);
                        (dependency, fingerprints[dependency])
                    })
                    .collect::<Vec<_>>();
                fingerprints[module] = encode_module(module, entries, &dependencies)?;
                states[module] = VisitState::Complete;
                stack.pop();
            }
        }
    }
    Ok(fingerprints)
}

/// Encodes the native contract and its Rust-only projection in canonical order.
fn encode_module(index: usize, entries: &[ModuleEntry], dependencies: &[(usize, ContractDigests)]) -> Result<ContractDigests, ResolutionError> {
    let entry = &entries[index];
    let mut encoder = CanonicalEncoder::new();
    // Templates and concrete declarations share this encoding, including
    // ordinary type dependencies and authored policies. Build/debug locations are absent.
    encoder.bytes(b"neocogi-idl:module-abi\0");
    encoder.u32(NC_COM_ABI_VERSION);
    encoder.guid(entry.module_id);
    // Templates and concrete declarations use exactly the same grammar. Bound
    // parameters require a scope, not a second serializer or diagnostic strings.
    encoder.u32(u32_len(entry.module.templates.len(), &entry.name, "template count")?);
    for template in &entry.module.templates {
        let id = template
            .explicit_id
            .unwrap_or_else(|| derive_declaration_id(&entry.module.name.qualify(&template.name)));
        encode_declaration(index, template, id, entries, &mut encoder)?;
    }

    encoder.u32(u32_len(dependencies.len(), &entry.name, "dependency count")?);
    for (dependency, fingerprint) in dependencies {
        encoder.guid(entries[*dependency].module_id);
        encoder.bytes(&fingerprint.native);
    }

    // Top-level declaration order is presentation-only. Sorting by exact name
    // makes harmless source reordering preserve the module ABI fingerprint.
    let mut declarations = entry.module.declarations.iter().enumerate().collect::<Vec<_>>();
    declarations.sort_by_key(|(_, declaration)| declaration.name.as_str());
    encoder.u32(u32_len(declarations.len(), &entry.name, "declaration count")?);
    for (source_index, declaration) in declarations {
        encode_declaration(index, declaration, entry.declaration_identities[source_index].id, entries, &mut encoder)?;
    }
    let native = digest(&encoder.bytes);
    let mut binding = CanonicalEncoder::new();
    binding.bytes(b"neocogi-idl:module-rust-binding\0");
    binding.bytes(&native);
    binding.u32(u32_len(dependencies.len(), &entry.name, "dependency count")?);
    for (_, dependency) in dependencies {
        binding.bytes(&dependency.rust);
    }
    // A supplied template attests its Rust binding along with the ordinary
    // NCIDL contract. Closed specializations inherit that proof from its owner.
    for template in &entry.module.templates {
        if let Some(supplied) = crate::standard::supplied_template(&entry.module.name, &template.name) {
            binding.bytes(supplied.witness);
            binding.bytes(b"\0");
        }
    }
    Ok(ContractDigests { native, rust: digest(&binding.bytes) })
}

/// Lexical context shared by concrete declarations and open template encoding.
#[derive(Clone, Copy)]
struct EncodingScope<'a> {
    /// Index of the declaration's defining module for free-name resolution.
    module: usize,
    /// Authored binders; only their count and reference positions enter the bytes.
    parameters: &'a [String],
}

/// Lexical meaning of one name before choosing a type or reference encoding.
///
/// Qualified paths are always free. Only a bare identifier can bind to a template
/// parameter, and a bound parameter cannot itself accept generic arguments.
enum NameBinding<'a> {
    /// Zero-based binder position, independent of its authored spelling.
    Parameter {
        /// Checked zero-based position in the enclosing declaration's binder list.
        position: u32,
    },
    /// A declaration reference proven not to denote a lexical parameter.
    Free(FreeName<'a>),
}

/// Borrowed declaration name admitted only by lexical bound/free classification.
///
/// The free encoder takes this proof instead of silently assuming every named
/// reference is qualified. The original AST and source spans remain untouched.
struct FreeName<'a>(
    /// Authored reference that passed the common lexical classifier.
    &'a NamedType,
);

/// Classifies a name identically in ordinary type, base positions.
fn classify_name(name: &NamedType) -> Result<NameBinding<'_>, ResolutionError> {
    if let Binding::Parameter { position } = name.binding {
        // The binding phase already rejects arguments on parameters. Keep this
        // invariant check for direct internal encoder callers as well.
        if !name.arguments.is_empty() {
            return Err(source_error(
                "EIDL060",
                &name.span,
                "a type parameter cannot accept arguments",
                "remove these type arguments",
            ));
        }
        return Ok(NameBinding::Parameter { position });
    }
    Ok(NameBinding::Free(FreeName(name)))
}

/// Encodes authored persistence policy uniformly; diagnostic formatting is never ABI grammar.
/// Surviving policy tags retain their meaning. The retired sequence tag is no
/// longer emitted; removing that authored policy requires a declaration revision.
fn encode_persistence(policy: crate::PersistencePolicy, encoder: &mut CanonicalEncoder) {
    encoder.tag(match policy {
        crate::PersistencePolicy::Automatic => 0,
        crate::PersistencePolicy::Default => 1,
    });
}

/// Encodes one declaration without documentation or source formatting.
fn encode_declaration(
    index: usize,
    declaration: &Declaration,
    id: NcGuid,
    entries: &[ModuleEntry],
    encoder: &mut CanonicalEncoder,
) -> Result<(), ResolutionError> {
    let scope = EncodingScope {
        module: index,
        parameters: &declaration.parameters,
    };
    encoder.u32(u32_len(scope.parameters.len(), &entries[index].name, "type parameter count")?);
    encoder.text(&declaration.name, &entries[index].name)?;
    encoder.guid(id);
    match &declaration.kind {
        DeclarationKind::Struct(record) => {
            encoder.tag(1);
            encode_persistence(record.persistence, encoder);
            encoder.u32(u32_len(record.fields.len(), &entries[index].name, "field count")?);
            for field in &record.fields {
                encoder.text(&field.name, &entries[index].name)?;
                encode_type(scope, &field.ty, entries, encoder)?;
            }
        }
        DeclarationKind::Enum(enumeration) => {
            encoder.tag(2);
            encoder.tag(enum_repr_tag(enumeration.repr));
            // The source suffix alone cannot distinguish the original i64 wire
            // from declared-width copied cases. Sign the rule on open templates
            // too, since another module can supply the copied specialization.
            let layout = if !enumeration.has_payload() {
                0
            } else {
                let origin = declaration.specialization.as_ref().and_then(|instance| instance.template.binding.declaration());
                let (owner, name) = match origin {
                    Some(key) => (&entries[key.module].module.name, &key.name),
                    None => (&entries[index].module.name, &declaration.name),
                };
                match crate::standard::supplied_template(owner, name) {
                    Some(_) => 1, // Bundled ComOption and ComResult retain their i64 tags.
                    None => 2,    // Authored sums use the declared width when copied.
                }
            };
            encoder.tag(layout);
            encoder.tag(u8::from(enumeration.dense));
            encoder.tag(match enumeration.names {
                None => 0,
                Some(crate::EnumNames::SnakeCase) => 1,
            });
            encoder.u32(u32_len(enumeration.variants.len(), &entries[index].name, "variant count")?);
            let mut previous = -1i64;
            for variant in &enumeration.variants {
                encoder.text(&variant.name, &entries[index].name)?;
                // Presence is authored contract data even when the effective
                // integer matches an implicit assignment. Sum tags are always implicit.
                encoder.tag(u8::from(variant.discriminant.is_some()));
                let discriminant = variant.discriminant.unwrap_or(previous + 1);
                encoder.i64(discriminant);
                previous = discriminant;
                match &variant.fields {
                    VariantFields::Unit => encoder.tag(0),
                    VariantFields::Tuple(fields) => {
                        encoder.tag(1);
                        encoder.u32(u32_len(fields.len(), &entries[index].name, "tuple field count")?);
                        for field in fields {
                            encode_type(scope, field, entries, encoder)?;
                        }
                    }
                    VariantFields::Named(fields) => {
                        encoder.tag(2);
                        encoder.u32(u32_len(fields.len(), &entries[index].name, "named field count")?);
                        for field in fields {
                            encoder.text(&field.name, &entries[index].name)?;
                            encode_type(scope, &field.ty, entries, encoder)?;
                        }
                    }
                }
            }
        }
        DeclarationKind::BitEnum(bit_enum) => {
            // A distinct kind tag prevents an ordinary integer enum from being
            // ABI-equivalent to a combinable set with the same constants.
            encoder.tag(6);
            encoder.tag(enum_repr_tag(bit_enum.repr));
            encoder.u32(u32_len(bit_enum.flags.len(), &entries[index].name, "bit flag count")?);
            for flag in &bit_enum.flags {
                encoder.text(&flag.name, &entries[index].name)?;
                encoder.u64(flag.value);
            }
        }
        DeclarationKind::Interface(interface) => {
            encoder.tag(3);
            encode_methods(scope, &interface.bases, &interface.methods, interface.threading, entries, encoder)?;
        }
    }
    Ok(())
}

/// Encodes bases, threading, and ordered methods for callable types.
fn encode_methods(
    scope: EncodingScope<'_>,
    bases: &[NamedType],
    methods: &[Method],
    threading: Threading,
    entries: &[ModuleEntry],
    encoder: &mut CanonicalEncoder,
) -> Result<(), ResolutionError> {
    encoder.tag(match threading {
        Threading::Local => 0,
        Threading::Shared => 1,
        Threading::Send => 2,
        Threading::Sync => 3,
    });
    encoder.u32(u32_len(bases.len(), &entries[scope.module].name, "base count")?);
    for base in bases {
        encode_named(scope, base, entries, encoder)?;
    }
    encoder.u32(u32_len(methods.len(), &entries[scope.module].name, "method count")?);
    for method in methods {
        // Uninstantiated templates have no directional passing yet. The
        // authored annotation still distinguishes their callback contract.
        // Retire modes 0 through 5. Sign the ordinary void convention and
        // budget-independent matched conversion, including the delivery
        // form and failure contract even when the native slot types coincide.
        encoder.tag(match (method.is_scoped(), method.is_fallible()) {
            (false, false) => 6,
            (true, false) => 7,
            (false, true) => 8,
            (true, true) => 9,
        });
        encoder.text(&method.name, &entries[scope.module].name)?;
        encoder.tag(match method.receiver {
            crate::Receiver::Shared => 0,
            crate::Receiver::Mutable => 1,
        });
        encoder.u32(u32_len(method.parameters.len(), &entries[scope.module].name, "parameter count")?);
        for parameter in &method.parameters {
            encoder.text(&parameter.name, &entries[scope.module].name)?;
            let passing = match parameter.passing() {
                Some(ParameterPassing::SharedBorrow) => Some(TypeTag::SharedBorrow),
                Some(ParameterPassing::TaggedBorrow) => Some(TypeTag::TaggedBorrowIn),
                Some(ParameterPassing::MutableBorrow) => Some(TypeTag::MutableBorrow),
                Some(ParameterPassing::OwnerBorrow(crate::model::OwnerBorrowKind::Shared)) => Some(TypeTag::SharedOwnerBorrow),
                Some(ParameterPassing::OwnerBorrow(crate::model::OwnerBorrowKind::Weak)) => Some(TypeTag::WeakOwnerBorrow),
                Some(ParameterPassing::OwnerBorrow(crate::model::OwnerBorrowKind::Boxed)) => Some(TypeTag::BoxedOwnerBorrow),
                _ => None,
            };
            if let Some(passing) = passing {
                encoder.type_tag(passing);
                encode_type(scope, parameter.payload(), entries, encoder)?;
            } else {
                encode_type(scope, &parameter.ty, entries, encoder)?;
            }
        }
        let passing = match method.return_passing() {
            Some(ReturnPassing::TaggedSharedOwner) => Some(TypeTag::TaggedSharedOwner),
            Some(ReturnPassing::BorrowedResult { mutable: false }) => Some(TypeTag::SharedBorrowOut),
            Some(ReturnPassing::BorrowedResult { mutable: true }) => Some(TypeTag::MutableBorrowOut),
            Some(ReturnPassing::TaggedBorrow { scoped: false, .. }) => Some(TypeTag::TaggedBorrowOut),
            Some(ReturnPassing::TaggedBorrow { scoped: true, .. }) => Some(TypeTag::ScopedTaggedBorrow),
            _ => None,
        };
        if let Some(passing) = passing {
            encoder.type_tag(passing);
            encode_type(scope, method.return_payload(), entries, encoder)?;
        } else {
            encode_type(scope, &method.output, entries, encoder)?;
        }
    }
    Ok(())
}

/// Disjoint alternatives of the recursive type-expression grammar.
/// These bytes identify the contract represented by each variant. Allocate a
/// new tag when replacing a contract and regenerate the affected bindings.
/// Values 5, 7, 8, 11, 13, 14 and 21 are reserved for retired forms.
#[repr(u8)]
#[derive(Clone, Copy)]
enum TypeTag {
    /// Successful unit value.
    Unit = 0,
    /// Length-framed built-in scalar name.
    Scalar = 1,
    /// Owned UTF-8 value.
    String = 2,
    /// Named declaration or fixed language capability, with its own discriminator.
    Named = 3,
    /// Call-scoped value borrow.
    Borrowed = 4,
    /// Fixed-length recursively encoded array.
    Array = 6,
    /// Shared strong object capability.
    ComArc = 9,
    /// Owned dynamic sequence.
    Vector = 10,
    /// Exclusive object transfer.
    ComBox = 12,
    /// Shared weak control token.
    ComWeak = 15,
    /// Bound template parameter followed by its u32 ordinal.
    Parameter = 16,
    /// An unresolved mutable borrow in an open type expression.
    BorrowedMut = 17,
    /// A required, shared-only interface input.
    SharedBorrow = 18,
    /// A required, mutable interface input.
    MutableBorrow = 20,
    /// A required shared result borrowed from the receiver.
    SharedBorrowOut = 23,
    /// A required whole-value exclusive result borrowed from the receiver.
    MutableBorrowOut = 25,
    /// A required borrow retaining an existing Arc credit.
    SharedOwnerBorrow = 29,
    /// A required borrow retaining an existing weak credit.
    WeakOwnerBorrow = 30,
    /// A required shared borrow backed by an exclusive owner.
    BoxedOwnerBorrow = 31,
    /// A tagged result with shared ownership transferred by its active case.
    TaggedSharedOwner = 32,
    /// A tagged enum whose active case can carry an interface borrow for the call.
    TaggedBorrowIn = 33,
    /// A tagged enum whose borrow carries the receiver's lifetime.
    TaggedBorrowOut = 34,
    /// A tagged enum delivered with a callback-bounded lifetime.
    ScopedTaggedBorrow = 35,
    /// A read-only buffer with producer-valid, call-scoped elements.
    ProducerValidInput = 36,
    /// A fresh output whose producer supplies a valid reported prefix.
    ProducerValidOutput = 37,
    /// An open slice can become either buffer direction after substitution.
    ProducerValidSlice = 38,
}

/// Encodes one recursively structured ABI type.
fn encode_type(scope: EncodingScope<'_>, ty: &IdlType, entries: &[ModuleEntry], encoder: &mut CanonicalEncoder) -> Result<(), ResolutionError> {
    match ty {
        IdlType::Unit => encoder.type_tag(TypeTag::Unit),
        IdlType::Scalar(scalar) => {
            encoder.type_tag(TypeTag::Scalar);
            encoder.text(scalar.as_str(), &entries[scope.module].name)?;
        }
        IdlType::String => encoder.type_tag(TypeTag::String),
        IdlType::Named(name) => match classify_name(name)? {
            NameBinding::Parameter { position } => {
                encoder.type_tag(TypeTag::Parameter);
                encoder.u32(position);
            }
            NameBinding::Free(free) => {
                encoder.type_tag(TypeTag::Named);
                if name.is_str() {
                    encoder.tag(0);
                } else if let Some(identity) = builtin_object(name) {
                    // Fixed core capabilities contribute their exact ABI identity.
                    encoder.tag(2);
                    encoder.guid(identity.iid);
                    // SAFETY: built-in signatures point to immutable core constants.
                    encoder.bytes(unsafe { identity.abi_signature.as_digest().expect("static core signature") });
                } else {
                    encoder.tag(1);
                    encode_free_declaration(scope, free, entries, encoder)?;
                }
            }
        },
        IdlType::Borrowed(referent) => {
            encoder.type_tag(TypeTag::Borrowed);
            encode_type(scope, referent, entries, encoder)?;
        }
        IdlType::BorrowedMut(referent) => {
            encoder.type_tag(TypeTag::BorrowedMut);
            encode_type(scope, referent, entries, encoder)?;
        }
        IdlType::Slice(element) => {
            encoder.type_tag(TypeTag::ProducerValidInput);
            encode_type(scope, element, entries, encoder)?;
        }
        IdlType::Array { element, len } => {
            encoder.type_tag(TypeTag::Array);
            encoder.u32(*len);
            encode_type(scope, element, entries, encoder)?;
        }
        IdlType::ComBox(target) => {
            encoder.type_tag(TypeTag::ComBox);
            encode_type(scope, target, entries, encoder)?;
        }
        IdlType::ComArc(target) => {
            encoder.type_tag(TypeTag::ComArc);
            encode_type(scope, target, entries, encoder)?;
        }
        IdlType::ComWeak(target) => {
            // Shared weak transport has its own encoding and control record.
            encoder.type_tag(TypeTag::ComWeak);
            encode_type(scope, target, entries, encoder)?;
        }
        IdlType::Vector(element) => {
            encoder.type_tag(TypeTag::Vector);
            encode_type(scope, element, entries, encoder)?;
        }
        IdlType::UnsizedSlice(element) => {
            // A generic base may introduce the slice before any concrete use.
            encoder.type_tag(TypeTag::ProducerValidSlice);
            encode_type(scope, element, entries, encoder)?;
        }
        IdlType::OutputSlice(element) => {
            encoder.type_tag(TypeTag::ProducerValidOutput);
            encode_type(scope, element, entries, encoder)?;
        }
    }
    Ok(())
}

/// Encodes a base reference with disjoint bound/free alternatives.
///
/// Unlike an ordinary type expression, this position has no enclosing type tag.
/// Both alternatives therefore have an explicit discriminator; a free UUID must
/// never be mistaken for a parameter ordinal.
fn encode_named(scope: EncodingScope<'_>, name: &NamedType, entries: &[ModuleEntry], encoder: &mut CanonicalEncoder) -> Result<(), ResolutionError> {
    match classify_name(name)? {
        NameBinding::Parameter { position } => {
            encoder.tag(0);
            encoder.u32(position);
        }
        NameBinding::Free(free) => {
            encoder.tag(1);
            encode_free_declaration(scope, free, entries, encoder)?;
        }
    }
    Ok(())
}

/// Encodes a free declaration's owning module, identity and recursive arguments.
/// The caller provides lexical classification; this function never interprets binders.
fn encode_free_declaration(
    scope: EncodingScope<'_>,
    free: FreeName<'_>,
    entries: &[ModuleEntry],
    encoder: &mut CanonicalEncoder,
) -> Result<(), ResolutionError> {
    let name = free.0;
    let key = name
        .binding
        .declaration()
        .ok_or_else(|| error(Some(&entries[scope.module].name), "free reference is not bound"))?;
    let module = key.module;
    let source = &entries[module].module;
    let declaration = source
        .declaration(&key.name)
        .or_else(|| source.template(&key.name))
        .ok_or_else(|| error(Some(&entries[module].name), "bound free declaration is absent"))?;
    let id = declaration
        .explicit_id
        .unwrap_or_else(|| derive_declaration_id(&entries[module].module.name.qualify(&key.name)));
    encoder.guid(entries[module].module_id);
    encoder.guid(id);
    encoder.u32(u32_len(name.arguments.len(), &entries[scope.module].name, "type argument count")?);
    for argument in &name.arguments {
        encode_type(scope, argument, entries, encoder)?;
    }
    Ok(())
}

/// Returns a compact stable tag for an enum representation.
fn enum_repr_tag(repr: EnumRepr) -> u8 {
    match repr {
        EnumRepr::U8 => 1,
        EnumRepr::U16 => 2,
        EnumRepr::U32 => 3,
        EnumRepr::I8 => 4,
        EnumRepr::I16 => 5,
        EnumRepr::I32 => 6,
    }
}

/// Owned canonical byte encoder with explicit length framing.
struct CanonicalEncoder {
    /// Accumulated canonical bytes in write order.
    bytes: Vec<u8>,
}

impl CanonicalEncoder {
    /// Starts an empty canonical byte sequence.
    fn new() -> Self {
        Self { bytes: Vec::new() }
    }

    /// Appends a type-expression alternative; other grammar tags cannot enter here.
    fn type_tag(&mut self, value: TypeTag) {
        self.tag(value as u8);
    }

    /// Appends one single-byte grammar tag.
    fn tag(&mut self, value: u8) {
        self.bytes.push(value);
    }

    /// Appends one big-endian unsigned integer.
    fn u32(&mut self, value: u32) {
        self.bytes.extend_from_slice(&value.to_be_bytes());
    }

    /// Appends one big-endian unsigned wide integer.
    fn u64(&mut self, value: u64) {
        self.bytes.extend_from_slice(&value.to_be_bytes());
    }

    /// Appends one big-endian signed integer.
    fn i64(&mut self, value: i64) {
        self.bytes.extend_from_slice(&value.to_be_bytes());
    }

    /// Appends canonical UUID bytes.
    fn guid(&mut self, value: NcGuid) {
        self.bytes.extend_from_slice(&value.to_uuid_bytes());
    }

    /// Appends raw bytes framed by the surrounding grammar.
    fn bytes(&mut self, value: &[u8]) {
        self.bytes.extend_from_slice(value);
    }

    /// Appends one u32-length-prefixed UTF-8 field.
    fn text(&mut self, value: &str, module: &str) -> Result<(), ResolutionError> {
        self.u32(u32_len(value.len(), module, "UTF-8 field length")?);
        self.bytes(value.as_bytes());
        Ok(())
    }
}

/// Derives one module ID from its canonical dotted name.
fn derive_module_id(module_name: &str) -> NcGuid {
    let mut preimage = Vec::with_capacity(module_name.len() + 32);
    preimage.extend_from_slice(b"neocogi-idl:module:v1\0");
    preimage.extend_from_slice(&(module_name.len() as u64).to_be_bytes());
    preimage.extend_from_slice(module_name.as_bytes());
    guid_from_name(NC_IDL_IDENTITY_NAMESPACE, &preimage)
}

/// Derives nominal identity from the exact qualified name alone.
/// Structural changes are distinguished by the separate ABI signature; semantic
/// contracts that need different nominal identities use different names.
pub(crate) fn derive_declaration_id(qualified_name: &str) -> NcGuid {
    let mut preimage = Vec::with_capacity(qualified_name.len() + 40);
    preimage.extend_from_slice(b"neocogi-idl:declaration:v2\0");
    preimage.extend_from_slice(&(qualified_name.len() as u64).to_be_bytes());
    preimage.extend_from_slice(qualified_name.as_bytes());
    guid_from_name(NC_IDL_IDENTITY_NAMESPACE, &preimage)
}

/// Derives one declaration-scoped signature from an exact module revision.
///
/// A module fingerprint is deliberately part of the preimage: loading is
/// exact at module granularity, so every declaration signature must reject a
/// peer compiled against any other transitive revision. The declaration ID
/// prevents two aggregates in that same revision from collapsing to one type
/// identity in generated bindings.
fn derive_declaration_signature(module_fingerprint: [u8; 32], declaration_id: NcGuid) -> [u8; 32] {
    let mut preimage = Vec::with_capacity(80);
    preimage.extend_from_slice(b"neocogi-idl:declaration-abi\0");
    preimage.extend_from_slice(&module_fingerprint);
    preimage.extend_from_slice(&declaration_id.to_uuid_bytes());
    digest(&preimage)
}

/// Maps a declaration payload to its coarse reference category.
fn symbol_kind(kind: &DeclarationKind) -> SymbolKind {
    match kind {
        DeclarationKind::Struct(_) | DeclarationKind::Enum(_) | DeclarationKind::BitEnum(_) => SymbolKind::Value,
        DeclarationKind::Interface(_) => SymbolKind::Interface,
    }
}

/// Returns whether an identifier collides with an IDL built-in.
pub(crate) fn is_reserved_name(name: &str) -> bool {
    crate::ScalarType::from_name(name).is_some()
        || bind::unary_constructor(name).is_some()
        || matches!(name, "IUnknown" | "INcBytes" | "INcString" | "str" | "String")
}

/// Converts a host length to the fixed ABI count type.
fn u32_len(value: usize, module: &str, field: &str) -> Result<u32, ResolutionError> {
    u32::try_from(value).map_err(|_| error(Some(module), format!("{field} exceeds u32")))
}

/// Returns the most precise named-type range nested inside an ABI type.
fn type_span(ty: &IdlType) -> Option<&SourceSpan> {
    argument_name(ty).map(|name| &name.span)
}

/// Constructs one source-local semantic error.
fn source_error(code: &str, span: &SourceSpan, message: impl Into<String>, label: impl Into<String>) -> ResolutionError {
    ResolutionError {
        diagnostics: vec![Diagnostic::new(code, message).primary(span, label)],
    }
}

/// Constructs a type-kind error that points to both use and definition.
fn kind_mismatch_error(
    symbol: Symbol,
    entries: &[ModuleEntry],
    span: &SourceSpan,
    message: impl Into<String>,
    label: impl Into<String>,
    help: impl Into<String>,
) -> ResolutionError {
    let definition = &entries[symbol.module].module.declarations[symbol.declaration];

    ResolutionError {
        diagnostics: vec![
            Diagnostic::new("EIDL060", message)
                .primary(span, label)
                .secondary(
                    &definition.span,
                    format!("{} {:?} is declared here", symbol.kind.description(), definition.name),
                )
                .note(help),
        ],
    }
}

/// Appends every diagnostic from a failed independent validation check.
fn collect_diagnostics(target: &mut Vec<Diagnostic>, result: Result<(), ResolutionError>) {
    if let Err(error) = result {
        target.extend(error.diagnostics);
    }
}

/// Constructs one consistently contextualized internal semantic error.
fn error(module: Option<&str>, message: impl Into<String>) -> ResolutionError {
    let message = message.into();
    ResolutionError {
        diagnostics: vec![Diagnostic::new(
            "EIDL099",
            match module {
                Some(module) => format!("IDL module {module}: {message}"),
                None => message,
            },
        )],
    }
}

/// Recognizes core object capabilities without manufacturing IDL declarations.
pub(crate) fn builtin_object(name: &NamedType) -> Option<neocogi_com::NcInterfaceId> {
    builtin_object_metadata(name).map(|(_, identity)| identity)
}

/// Canonical display name and exact identity for one intrinsic interface.
pub(crate) fn builtin_object_metadata(name: &NamedType) -> Option<(&'static str, neocogi_com::NcInterfaceId)> {
    use neocogi_com::{ComInterface, INcBytesAbi, INcStringAbi, IUnknown};
    match name.binding {
        Binding::Intrinsic(Intrinsic::Unknown) => Some((neocogi_com::IUNKNOWN_QUALIFIED_NAME, IUnknown::INTERFACE_ID)),
        Binding::Intrinsic(Intrinsic::Bytes) => Some((neocogi_com::QUALIFIED_NAME_INC_BYTES, INcBytesAbi::INTERFACE_ID)),
        Binding::Intrinsic(Intrinsic::String) => Some((neocogi_com::QUALIFIED_NAME_INC_STRING, INcStringAbi::INTERFACE_ID)),
        _ => None,
    }
}

#[cfg(all(test, not(miri)))]
mod graph_tests;

#[cfg(test)]
mod reference_encoding_tests {
    use super::*;

    /// Pins the named-only grammar independently of its outer module digest.
    /// Free UUID bytes cannot impersonate a bound ordinal: both cases have tags.
    #[test]
    fn named_references_discriminate_free_identity_and_parameter_positions() {
        let source = crate::parse_module(std::path::Path::new("proof/codec.ncidl"), "interface B {}").unwrap();
        let entries = build_entries(vec![source]).unwrap();
        let parameters = vec!["A".to_owned(), "B".to_owned()];
        let scope = EncodingScope { module: 0, parameters: &parameters };
        let name = |segments: &[&str]| NamedType {
            span: entries[0].module.declarations[0].span.clone(),
            segments: segments.iter().map(|value| (*value).to_owned()).collect(),
            arguments: Vec::new(),
            binding: if segments.len() == 1 {
                Binding::Parameter {
                    position: parameters.iter().position(|parameter| parameter == segments[0]).unwrap() as u32,
                }
            } else {
                Binding::Declaration(DeclarationKey { module: 0, name: "B".to_owned() })
            },
        };
        for (position, parameter) in ["A", "B"].into_iter().enumerate() {
            let mut reference = CanonicalEncoder::new();
            encode_named(scope, &name(&[parameter]), &entries, &mut reference).unwrap();
            assert_eq!(reference.bytes, [vec![0], (position as u32).to_be_bytes().to_vec()].concat());
            let mut ordinary = CanonicalEncoder::new();
            encode_type(scope, &IdlType::Named(name(&[parameter])), &entries, &mut ordinary).unwrap();
            assert_eq!(ordinary.bytes, [vec![16], (position as u32).to_be_bytes().to_vec()].concat());
        }
        let mut free = CanonicalEncoder::new();
        encode_named(scope, &name(&["proof", "codec", "B"]), &entries, &mut free).unwrap();
        let mut expected = vec![1];
        expected.extend_from_slice(&entries[0].module_id.to_uuid_bytes());
        expected.extend_from_slice(&entries[0].declaration_identities[0].id.to_uuid_bytes());
        expected.extend_from_slice(&0u32.to_be_bytes());
        assert_eq!(free.bytes, expected);
        let mut invalid = name(&["B"]);
        invalid.arguments.push(IdlType::Scalar(crate::ScalarType::U32));
        let error = encode_named(scope, &invalid, &entries, &mut CanonicalEncoder::new()).unwrap_err();
        assert_eq!(error.diagnostics[0].code, "EIDL060");
        assert!(error.to_string().contains("proof/codec.ncidl"));
    }

    /// Every recursive type alternative starts with a distinct byte, regardless
    /// of its payload length or a following sibling's bytes.
    #[test]
    fn type_expression_prefixes_are_disjoint() {
        let source = crate::parse_module(std::path::Path::new("proof/tags.ncidl"), "interface Item {}").unwrap();
        let entries = build_entries(vec![source]).unwrap();
        let parameters = vec!["T".to_owned()];
        let scope = EncodingScope { module: 0, parameters: &parameters };
        let unit = || Box::new(IdlType::Unit);
        let named = |binding| {
            IdlType::Named(NamedType {
                span: entries[0].module.declarations[0].span.clone(),
                segments: vec!["diagnostic_only".into()],
                arguments: Vec::new(),
                binding,
            })
        };
        let alternatives = [
            (IdlType::Unit, 0),
            (IdlType::Scalar(crate::ScalarType::U8), 1),
            (IdlType::String, 2),
            (named(Binding::Declaration(DeclarationKey { module: 0, name: "Item".into() })), 3),
            (IdlType::Borrowed(unit()), 4),
            (IdlType::Slice(unit()), 36),
            (IdlType::Array { element: unit(), len: 0 }, 6),
            (IdlType::ComArc(unit()), 9),
            (IdlType::Vector(unit()), 10),
            (IdlType::UnsizedSlice(unit()), 38),
            (IdlType::ComBox(unit()), 12),
            (IdlType::OutputSlice(unit()), 37),
            (IdlType::ComWeak(unit()), 15),
            (named(Binding::Parameter { position: 0 }), 16),
            (IdlType::BorrowedMut(unit()), 17),
        ];
        let mut prefixes = std::collections::BTreeSet::new();
        for (ty, expected) in alternatives {
            let mut encoder = CanonicalEncoder::new();
            encode_type(scope, &ty, &entries, &mut encoder).unwrap();
            assert_eq!(encoder.bytes[0], expected);
            assert!(prefixes.insert(encoder.bytes[0]));
        }
    }
}

#[cfg(test)]
mod persistence_tests;

/// Exercise both authored and supplied templates through dependent modules.
#[cfg(test)]
#[test]
fn copied_layout_fingerprints() {
    use std::path::Path;
    let graph = resolve_modules(vec![
        crate::parse_module(Path::new("case/data.ncidl"), "enum Action: u8 { Idle, Toggle(bool) }").unwrap(),
        crate::parse_module(Path::new("case/generic.ncidl"), "enum Choice<T>: i16 { Empty, Item(T) }").unwrap(),
        crate::parse_module(
            Path::new("case/user.ncidl"),
            "extern case.data; extern case.generic; struct Set { one: case::data::Action, two: case::generic::Choice<u32>, three: ComOption<u32> }",
        )
        .unwrap(),
    ])
    .unwrap();
    // The dependency and the imported specialization each bind their source
    // module's new layout. The supplied language module stays unchanged.
    for (module, digest) in [
        ("case.data", "0dcc0b791b8144784b27d722e70b5315fa8adbbe96faca89ba45c33e1e1559d2"),
        ("case.generic", "0f47cbea5471f3e0fde2e7a5bfdd0c2fb733c683a5363860ec57a06891161acb"),
        ("case.user", "992688fe635f2bd563bf2303079d64d263470b2bbad57679ad1e81cac87681f8"),
        ("neocogi.lang", "aaad86a7c89e7f0677f6ce9ca7ab59537c0af3902f643168b48e7e140b6090e7"),
    ] {
        assert_eq!(graph.module(module).unwrap().fingerprint_hex(), digest);
    }
    // Rust witnesses follow the changed native identities even for a
    // specialization emitted in a different module.
    for (owner, name, native, rust) in [
        (
            "case.data",
            "Action",
            "16fb25f30f5a8377179f4c0bfd11a9d26f2d86771fb763ef059736259acdd9a0",
            "8871c2b2611e6bab64f99da63cee53213322fc592cc575a33384c9c3db8761f8",
        ),
        (
            "case.user",
            "ChoiceInstance4a47511b94f5544a994eab6ffa5e4fc2",
            "12b68647045089bb055cb4c54f63b7b37daf34f69de63370d1e29b33e3c33302",
            "3e9fd3340c3f37a0e528f6011b06ca4c212426b0560760ad55b2656f8f095534",
        ),
        (
            "case.user",
            "ComOptionInstance0756757f78a35aa085b3bd7a32bb702f",
            "3b322a0cbd21927e462e1e9daab2e7ada6949563c6df8c01ffa67ff06044e79e",
            "2b915e74668213666fc4e7b919c21b36a1ec7cf36ca3222991860ac9c6c844c7",
        ),
        (
            "case.user",
            "Set",
            "2eef5e7cda2bf4801a4d22a64e031b7a8a19904864a32c830cd40dcbd0c7bdc9",
            "2a346c6e949dab80dd1d180deb3085c6cc2c04360e1db92f052fac6a7b3f604a",
        ),
    ] {
        let declaration = graph.module(owner).unwrap().declaration(name).unwrap();
        let hex = |digest: [u8; 32]| digest.map(|byte| format!("{byte:02x}")).join("");
        assert_eq!(hex(declaration.abi_signature), native);
        assert_eq!(hex(declaration.rust_binding), rust);
    }
}
