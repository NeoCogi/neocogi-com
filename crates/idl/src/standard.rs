//! Bundled IDL library resolution, separate from syntax and intrinsic lowering.
//!
//! Prelude names are ordinary declarations after lexical lookup. The bundled
//! source participates in specialization and ABI fingerprints like a dependency.
//! The bundled provider also supplies the Rust types and saved-field shapes.
use crate::{IdlType, ExternalModule, Import, Module, ModuleGraphError, NamedType, ResolutionError, SourceSpan, specialize::TypeRoot};

#[cfg(test)]
mod tests;

/// Core-owned module containing portable generic value declarations.
const LANGUAGE_MODULE: &str = "neocogi.lang";
/// Compiler-owned NCIDL module for interface bounds. It has no source dependency.
pub(crate) const BUILTINS_MODULE: &str = "builtins";
/// Built-in callable contracts and the SDK paths that publish them.
const RUNTIME_MODULES: [(&str, &str, &str, &str); 2] = [
    (
        "neocogi.com.persistence",
        "persistence",
        "neocogi/com/persistence/objects.ncidl",
        neocogi_com::__NC_PERSISTENCE_IDL_SOURCE,
    ),
    (
        "neocogi.com.serialization",
        "serialization",
        "neocogi/com/serialization/formats.ncidl",
        neocogi_com::__NC_SERIALIZATION_IDL_SOURCE,
    ),
];

/// Whether a module is supplied by this compiler rather than a Cargo contract package.
/// Build integrations must not request a DEP_* graph for these source dependencies.
pub fn is_bundled_module(name: &str) -> bool {
    name == LANGUAGE_MODULE || runtime_module(name).is_some()
}

/// Rust module exported by the SDK for a compiler-supplied callable contract.
pub(crate) fn runtime_module(name: &str) -> Option<&'static str> {
    RUNTIME_MODULES
        .iter()
        .find(|(module, _, _, _)| *module == name)
        .map(|(_, sdk_module, _, _)| *sdk_module)
}

/// Rust binding information supplied with the exact open NCIDL declaration.
#[derive(Clone, Copy)]
pub(crate) struct SuppliedTemplate {
    /// Provider's Rust constructor name, also the open declaration name.
    pub name: &'static str,
    /// Exact source fragment attested by the Rust constructor.
    pub witness: &'static [u8],
    /// Structural saved-field projection of the closed arguments.
    pub schema: neocogi_com::NcInlineEnumSchema,
}

/// Selects the core provider only for a declaration bound to its source module.
pub(crate) fn supplied_template(module: &crate::ModuleName, name: &str) -> Option<SuppliedTemplate> {
    if !module.segments().iter().map(String::as_str).eq(LANGUAGE_MODULE.split('.')) {
        return None;
    }
    neocogi_com::__NC_LANG_BINDINGS
        .iter()
        .find_map(|&(supplied, witness, schema)| (supplied == name).then_some(SuppliedTemplate { name: supplied, witness, schema }))
}

/// Whether a compiler-owned module can appear as an authored source or Rust binding.
pub(crate) fn is_reserved_module(name: &str) -> bool {
    name == BUILTINS_MODULE || is_bundled_module(name)
}

/// Reports an authored claim on a compiler-owned module.
pub(crate) fn reserved_owner_diagnostic(module: &str) -> crate::Diagnostic {
    let owner = if module == BUILTINS_MODULE {
        "compiler's interface bounds"
    } else {
        "bundled IDL library"
    };
    crate::Diagnostic::new("EIDL067", format!("{module} is reserved for the {owner}"))
}

/// Adds the standard source only when used and supplies unshadowed prelude imports.
/// Authored declarations/imports and template parameters take lexical precedence.
/// The compiler owns the reserved module path so another package cannot silently
/// replace the meaning or fingerprint of the shipped standard library.
pub(crate) fn attach(mut modules: Vec<Module>) -> Result<Vec<Module>, ModuleGraphError> {
    // Tested syntax is not proof that the OS can start another syntax worker.
    let standard = crate::parse_module(std::path::Path::new("neocogi/lang.ncidl"), neocogi_com::__NC_LANG_IDL_SOURCE)
        .map_err(|source| ModuleGraphError::BundledSource { module: LANGUAGE_MODULE, source })?;
    if let Some(module) = modules.iter().find(|module| is_reserved_module(&module.name.to_string())) {
        return Err(ResolutionError {
            diagnostics: vec![reserved_owner_diagnostic(&module.name.to_string())],
        }
        .into());
    }
    // The persistence source can request the format source. Consider it first,
    // so a transitive format dependency uses the same built-in definition.
    for (name, _, file, source) in RUNTIME_MODULES {
        if modules
            .iter()
            .any(|module| module.externals.iter().any(|external| external.module == name) || module.imports.iter().any(|import| import.module == name))
        {
            let file = std::path::Path::new(file);
            modules.push(
                crate::parse_module_parts(
                    file.parent().expect("bundled source part has a logical module directory"),
                    &[crate::ModuleSource { path: file, text: source }],
                )
                .map_err(|source| ModuleGraphError::BundledSource { module: name, source })?,
            );
        }
    }
    let mut needed = false;
    for module in &mut modules {
        let mut dependency = module
            .externals
            .iter()
            .find(|external| external.module == LANGUAGE_MODULE)
            .map(|external| external.span.clone())
            .or_else(|| {
                module
                    .imports
                    .iter()
                    .find(|import| import.module == LANGUAGE_MODULE)
                    .map(|import| import.span.clone())
            });
        for library in &standard.declarations {
            let shadowed = module.declaration(&library.name).is_some() || module.imports.iter().any(|import| import.name == library.name);
            let mut prelude = None;
            for declaration in &module.declarations {
                let shadowed = shadowed || declaration.parameters.contains(&library.name);
                crate::specialize::inspect_types(declaration, &mut |root| match root {
                    TypeRoot::Type(ty) => references(ty, &library.name, shadowed, &mut prelude, &mut dependency),
                    TypeRoot::Base(base) => named_references(base, &library.name, shadowed, &mut prelude, &mut dependency),
                });
            }
            if let Some(span) = prelude {
                dependency.get_or_insert_with(|| span.clone());
                module.imports.push(Import {
                    span,
                    module: LANGUAGE_MODULE.into(),
                    name: library.name.clone(),
                });
            }
        }
        if let Some(span) = dependency {
            needed = true;
            if !module.externals.iter().any(|external| external.module == LANGUAGE_MODULE) {
                module.externals.push(ExternalModule { span, module: LANGUAGE_MODULE.into() });
            }
        }
    }
    if needed {
        modules.push(standard);
    }
    Ok(modules)
}

/// Searches recursive type arguments without treating a local name as a keyword.
fn references(ty: &IdlType, name: &str, shadowed: bool, prelude: &mut Option<SourceSpan>, dependency: &mut Option<SourceSpan>) {
    match ty {
        IdlType::Named(value) => named_references(value, name, shadowed, prelude, dependency),
        IdlType::ComArc(value)
        | IdlType::ComWeak(value)
        | IdlType::ComBox(value)
        | IdlType::Borrowed(value)
        | IdlType::BorrowedMut(value)
        | IdlType::Vector(value)
        | IdlType::UnsizedSlice(value)
        | IdlType::Slice(value)
        | IdlType::OutputSlice(value)
        | IdlType::Array { element: value, .. } => references(value, name, shadowed, prelude, dependency),
        IdlType::Unit | IdlType::Scalar(_) | IdlType::String => {}
    }
}

/// Visits a named root and its arguments using the same lexical rules in all slots.
fn named_references(value: &NamedType, name: &str, shadowed: bool, prelude: &mut Option<SourceSpan>, dependency: &mut Option<SourceSpan>) {
    if value.segments.as_slice() == [name] && !shadowed {
        prelude.get_or_insert_with(|| value.span.clone());
    } else if value.segments.len() == 3 && value.segments[..2] == ["neocogi", "lang"] {
        dependency.get_or_insert_with(|| value.span.clone());
    }
    for argument in &value.arguments {
        references(argument, name, shadowed, prelude, dependency);
    }
}
