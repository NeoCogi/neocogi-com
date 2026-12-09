//! Validated Rust import locations, kept outside semantic contract identities.

use std::collections::{BTreeMap, btree_map::Entry};

use super::GenerateError;
use crate::ResolvedModules;
use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};

/// Explicit Rust modules that expose generated declarations for logical IDL modules.
///
/// An owner may publish contracts inside an existing facade. Changing that Rust
/// location must not change the logical module name or its transitive signature.
/// Setup uses exclusive access; generation only borrows the completed mapping.
#[derive(Clone, Debug, Default)]
pub struct RustModulePaths {
    /// Exact logical names mapped to validated absolute, nongeneric Rust paths.
    pub(super) modules: BTreeMap<String, RustPath>,
    /// Consumer-accessible dependency paths selected by Cargo. These also drive
    /// the supplying module's hidden re-exports; canonical owner paths above still own
    /// public inspection metadata. Pure generation leaves this map empty.
    pub(super) dependencies: BTreeMap<String, RustPath>,
    /// Configured SDK crate root, including a Cargo dependency alias when supplied.
    sdk: Option<RustPath>,
}

/// Validated path spelling without thread-local token spans. Backend syntax is
/// constructed on the generation worker rather than retained by its caller.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct RustPath {
    /// Canonical identifiers, including any authored raw-identifier prefixes.
    segments: Vec<String>,
}

impl RustPath {
    /// Admits the logical name and Rust location under the shared generator rules.
    pub(crate) fn validate_location(module: &str, rust_path: &str) -> Result<Self, GenerateError> {
        neocogi_com::validate_qualified_name(module).map_err(|error| GenerateError::new(format!("invalid IDL module {module:?}: {error}")))?;
        crate::ModuleName::validate_dotted(module).map_err(|error| GenerateError::new(format!("invalid IDL module {module:?}: {error}")))?;
        parse_rust_path(rust_path)
    }

    /// Retains identifiers from a validated owner path or compiler-owned route.
    fn from_syntax(path: &syn::Path) -> Self {
        Self {
            segments: path.segments.iter().map(|segment| segment.ident.to_string()).collect(),
        }
    }

    /// Builds fresh absolute syntax in the thread that will emit its tokens.
    fn syntax(&self) -> Result<syn::Path, GenerateError> {
        syn::parse_str(&format!("::{}", self.segments.join("::")))
            .map_err(|error| GenerateError::new(format!("cannot construct validated Rust contract path: {error}")))
    }
}

impl RustModulePaths {
    /// Associates a logical module with a crate-rooted Rust location.
    ///
    /// Accepts paths such as `example_api::contracts` and rejects relative keywords,
    /// generic arguments, and conflicting registrations. An identical repeated
    /// registration is harmless when dependency graphs share one contract owner.
    /// COM's `validate_rust_path` defines the shared grammar and byte limit; valid
    /// raw identifiers and an optional leading `::` use that same policy.
    /// The logical key separately uses ModuleName's nonraw segment rule and the
    /// existing qualified-name metadata bound; Rust placement never rewrites it.
    pub fn insert(&mut self, module: &str, rust_path: &str) -> Result<(), GenerateError> {
        if crate::standard::runtime_module(module).is_some() {
            return Err(GenerateError::new(format!("bundled IDL module {module:?} uses the SDK support path")));
        }
        let path = RustPath::validate_location(module, rust_path)?;
        match self.modules.entry(module.to_owned()) {
            Entry::Vacant(entry) => {
                entry.insert(path);
            }
            Entry::Occupied(entry) if entry.get() == &path => {}
            Entry::Occupied(_) => return Err(GenerateError::new(format!("conflicting Rust locations for IDL module {module:?}"))),
        }
        Ok(())
    }

    /// Uses the Cargo name of the SDK dependency for support and bundled APIs.
    pub fn set_sdk_path(&mut self, path: &str) -> Result<(), GenerateError> {
        self.sdk = Some(parse_rust_path(path)?);
        Ok(())
    }

    /// Returns the support route on the compiler worker.
    pub(super) fn sdk_path(&self) -> Result<syn::Path, GenerateError> {
        match &self.sdk {
            Some(path) => path.syntax(),
            None => Ok(crate::codegen::sdk_crate_path(None)),
        }
    }

    /// Projects admitted module locations without reparsing their Rust paths.
    /// SharedSources has already validated each key, path and ownership policy.
    pub(crate) fn from_validated_modules(modules: BTreeMap<String, RustPath>) -> Self {
        Self { modules, ..Self::default() }
    }

    /// Selects access through one real direct Cargo dependency.
    ///
    /// An indirect owner is re-exported by the selected module under its
    /// logical module UUID. Flattening that namespace at every module keeps
    /// paths bounded to one hop even when source graphs travel through many
    /// crates. No type is copied and these paths never enter ABI identity.
    pub(crate) fn route_dependency(&mut self, graph: &ResolvedModules, module: &str, supplying_module: &str) -> Result<(), GenerateError> {
        let owner = self.path(supplying_module)?;
        let path = if module == supplying_module {
            owner
        } else {
            let alias = dependency_alias(graph, module)?;
            syn::parse_quote!(#owner::__nc_dependencies::#alias)
        };
        self.dependencies.insert(module.to_owned(), RustPath::from_syntax(&path));
        Ok(())
    }

    /// Resolves a callable/imported Rust type from this consumer's dependencies.
    /// Ordinary pure generators continue using their explicitly supplied owners.
    pub(super) fn dependency_path(&self, module: &str) -> Result<syn::Path, GenerateError> {
        match self.dependencies.get(module) {
            Some(path) => path.syntax(),
            None => self.path(module),
        }
    }

    /// Names this module's dependency namespace when it exports any routes.
    /// The Cargo include entry explicitly re-exports it so facade glob imports
    /// cannot replace it with another module's namespace.
    pub(crate) fn dependency_namespace(&self) -> Option<Ident> {
        (!self.dependencies.is_empty()).then(|| format_ident!("__nc_dependencies"))
    }

    /// Derives the module namespace from the same paths used to emit its types.
    /// All transitive owners are exported, including templates not closed here,
    /// so a later consumer can instantiate them without naming indirect crates.
    pub(super) fn dependency_exports(&self, graph: &ResolvedModules) -> Result<TokenStream, GenerateError> {
        let Some(namespace) = self.dependency_namespace() else {
            return Ok(TokenStream::new());
        };
        let exports = self.dependencies.iter().map(|(module, path)| {
            let path = path.syntax()?;
            let alias = dependency_alias(graph, module)?;
            let documentation = format!(
                "IDL module `{module}`. The alias is `module_` plus its logical module UUID as hex, not an ABI signature or reversible module-name encoding."
            );
            Ok(quote! { #[doc = #documentation] pub use #path as #alias; })
        }).collect::<Result<Vec<_>, GenerateError>>()?;
        Ok(quote! {
            /// Compiler-owned typed routes for transitive contract dependencies.
            /// Re-exports preserve the original types; no runtime storage exists.
            #[doc(hidden)]
            pub mod #namespace { #(#exports)* }
        })
    }

    /// Resolves an explicit location or the established conventional crate name.
    pub(super) fn path(&self, module: &str) -> Result<syn::Path, GenerateError> {
        match self.modules.get(module) {
            Some(path) => path.syntax(),
            None => parse_rust_path(&format!("::{}_contracts", module.replace('.', "_")))?.syntax(),
        }
    }
}

/// Names an existing logical module identity inside the generated dependency
/// namespace. UUID aliases avoid separator/case collisions and long nested paths;
/// generated documentation retains the dotted source name for interpretation.
fn dependency_alias(graph: &ResolvedModules, module: &str) -> Result<Ident, GenerateError> {
    let owner = graph
        .module(module)
        .ok_or_else(|| GenerateError::new(format!("dependency route names unknown IDL module {module:?}")))?;
    Ok(format_ident!("module_{}", owner.module_id.to_string().replace('-', "")))
}

/// Applies COM's binding-path contract before constructing the backend's syntax tree.
/// `syn` is a token-construction dependency here, not a separate metadata policy.
fn parse_rust_path(value: &str) -> Result<RustPath, GenerateError> {
    neocogi_com::validate_rust_path(value).map_err(|error| GenerateError::new(format!("invalid Rust contract path {value:?}: {error}")))?;
    let path: syn::Path = syn::parse_str(value).map_err(|error| GenerateError::new(format!("cannot parse validated Rust contract path {value:?}: {error}")))?;
    // Equivalent optional-root spellings must not conflict during registration.
    Ok(RustPath::from_syntax(&path))
}
