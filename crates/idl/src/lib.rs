//! NeoCogi IDL parsing, canonical resolution, Rust generation, and Cargo integration.
//!
//! The shared [`codegen`] backend also expands concrete Rust implementation and
//! persistence macros. Procedural entrypoints live in `neocogi-com-macros`; this
//! ordinary library serves both them and consumer build scripts without a cycle.
//!
//! A module name comes from its normalized source file or directory path below
//! an explicitly selected IDL root. The parser accepts the deliberately small
//! Rust-like language documented in `docs/contracts/IDL_MODULES.md`; it does not accept
//! arbitrary Rust syntax and never treats Rust's native representation as an
//! ABI.

#![deny(missing_docs)]

pub use neocogi_com::ScalarType;

mod binding;
#[cfg(all(test, not(miri)))]
mod bounded_child;
mod diagnostic;
mod metadata_names;
mod model;
mod nesting;
mod parser;
mod path;
mod resolve;
mod rust_names;
mod sha256;
mod specialize;
mod standard;
mod syntax;
mod type_display;
pub use standard::is_bundled_module;

pub use model::{
    PersistencePolicy, IdlType, BitEnum, BitFlag, Declaration, DeclarationKind, Enum, EnumNames, EnumRepr, EnumVariant, ExternalModule, Field, Import,
    Interface, Method, NamedType, OwnerBorrowKind, Parameter, ParameterPassing, Receiver, ReturnPassing, ReturnProjection, Struct, Threading, VariantFields,
    Specialization,
};
pub use diagnostic::{Diagnostic, DiagnosticLabel, DiagnosticSeverity, LabelStyle, SourceFile, SourcePosition, SourceSpan};
pub use parser::{ModuleSource, ParseError, parse_module, parse_module_parts};
pub use path::{ModuleName, ModulePathError};
pub use resolve::{
    MODULE_ABI_ENCODING_DOMAIN, DeclarationIdentity, ModuleGraphError, ResolutionError, ResolvedDeclaration, ResolvedDependency, ResolvedModule,
    ResolvedModules, resolve_modules,
};

/// One parsed and structurally validated IDL module.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Module {
    /// Logical dotted module name derived from the source path.
    pub name: ModuleName,
    /// Every source part in normalized path order.
    pub sources: Vec<SourceFile>,
    /// Nonfatal source diagnostics in canonical path/position order. They do not
    /// enter ABI fingerprints; Cargo helpers report them as build warnings.
    pub warnings: Vec<Diagnostic>,
    /// Direct external dependencies in canonical module-name order.
    pub externals: Vec<ExternalModule>,
    /// Explicit imports in canonical module and declaration-name order.
    pub imports: Vec<Import>,
    /// ABI declarations in canonical top-level name order.
    pub(crate) declarations: Vec<Declaration>,
    /// Generic value and interface definitions retained for canonical ABI fingerprints.
    pub(crate) templates: Vec<Declaration>,
}

impl Module {
    /// Inspects admitted declarations without permitting recursive type installation.
    pub fn declarations(&self) -> &[Declaration] {
        &self.declarations
    }

    /// Inspects retained templates under the same source-admission invariant.
    pub fn templates(&self) -> &[Declaration] {
        &self.templates
    }

    /// Returns one declaration by its exact source identifier.
    pub fn declaration(&self, name: &str) -> Option<&Declaration> {
        Some(&self.declarations[self.declaration_index(name)?])
    }

    /// Finds the row shared by a declaration and its resolved identity.
    pub(crate) fn declaration_index(&self, name: &str) -> Option<usize> {
        declaration_index(&self.declarations, name)
    }

    /// Borrows one retained open template in declaration-name order.
    pub(crate) fn template(&self, name: &str) -> Option<&Declaration> {
        Some(&self.templates[declaration_index(&self.templates, name)?])
    }
}

/// Parser assembly and completed specialization both sort declaration names.
fn declaration_index(declarations: &[Declaration], name: &str) -> Option<usize> {
    declarations.binary_search_by(|declaration| declaration.name.as_str().cmp(name)).ok()
}

/// Build-script integration and transitive contract source exchange.
pub mod cargo;
/// Shared Rust emission and implementation-macro expansion.
pub mod codegen;
/// Pure Rust binding generation; deployment and runtime policy remain elsewhere.
pub mod generate;
pub use cargo::{BuildError, BuildOutput, ModuleSources};
pub use generate::{GenerateError, generate_rust, generate_rust_with_source_map};

/// Generated Rust provenance independent of ABI identity and runtime metadata.
pub mod source_map;
pub use source_map::{GeneratedRust, RustSourceMap, SourceMapFile, SourceMapKind, SourceMapOrigin, SourceMapPosition, SourceMapRange, SourceMapping};

mod values;
pub use values::{Persistence, ValueDefinition, ValueGraph, ValueType};

#[cfg(test)]
mod backend_tests;
