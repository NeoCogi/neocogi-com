//! Bundled IDL library resolution, separate from syntax and intrinsic lowering.
//!
//! Prelude names are ordinary declarations after lexical lookup. The bundled
//! source participates in specialization and fingerprints just like a dependency;
//! no Option-specific rule exists in value conversion or metadata generation.
use crate::{IdlType, ExternalModule, Import, Module, ModuleGraphError, NamedType, ResolutionError, SourceSpan, specialize::TypeRoot};

#[cfg(test)]
mod tests;

/// Compiler-owned module containing portable generic value declarations.
const LANGUAGE_MODULE: &str = "neocogi.lang";
/// The shipped source is the authoritative definition, including decoder policy.
const LANGUAGE_SOURCE: &str = include_str!("../stdlib/neocogi/lang.ncidl");

/// Whether a module is supplied by this compiler rather than a Cargo contract package.
/// Build integrations must not request a DEP_* graph for these source dependencies.
pub fn is_bundled_module(name: &str) -> bool {
    name == LANGUAGE_MODULE
}

/// Recognizes the declaration already selected by lexical binding.
pub(crate) fn is_optional_declaration(module: &crate::ModuleName, name: &str) -> bool {
    name == "Option" && module.segments().iter().map(String::as_str).eq(LANGUAGE_MODULE.split('.'))
}

/// Creates the one diagnostic for an authored claim on the bundled module.
pub(crate) fn reserved_owner_diagnostic() -> crate::Diagnostic {
    crate::Diagnostic::new("EIDL067", "neocogi.lang is reserved for the bundled IDL library")
}

/// Adds the standard source only when used and supplies unshadowed prelude imports.
/// Authored declarations/imports and template parameters take lexical precedence.
/// The compiler owns the reserved module path so another package cannot silently
/// replace the meaning or fingerprint of the shipped standard library.
pub(crate) fn attach(mut modules: Vec<Module>) -> Result<Vec<Module>, ModuleGraphError> {
    // Tested syntax is not proof that the OS can start another syntax worker.
    let standard = crate::parse_module(std::path::Path::new("neocogi/lang.ncidl"), LANGUAGE_SOURCE).map_err(ModuleGraphError::BundledSource)?;
    if modules.iter().any(|module| is_bundled_module(&module.name.to_string())) {
        return Err(ResolutionError {
            diagnostics: vec![reserved_owner_diagnostic()],
        }
        .into());
    }
    let mut needed = false;
    for module in &mut modules {
        let mut dependency = module
            .externals
            .iter()
            .find(|external| is_bundled_module(&external.module))
            .map(|external| external.span.clone())
            .or_else(|| {
                module
                    .imports
                    .iter()
                    .find(|import| is_bundled_module(&import.module))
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
            if !module.externals.iter().any(|external| is_bundled_module(&external.module)) {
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
        IdlType::ComPtr(value)
        | IdlType::WeakComPtr(value)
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
