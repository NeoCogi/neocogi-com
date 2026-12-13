//! Bundled IDL library resolution, separate from syntax and intrinsic lowering.
//!
//! Prelude names are ordinary declarations after lexical lookup. The bundled
//! source participates in specialization and ABI fingerprints like a dependency.
//! Saved-field schemas use Rust codecs for the selected standard-library enums.
use crate::{IdlType, ExternalModule, Import, Module, ModuleGraphError, NamedType, ResolutionError, SourceSpan, specialize::TypeRoot};

#[cfg(test)]
mod tests;

/// Compiler-owned module containing portable generic value declarations.
const LANGUAGE_MODULE: &str = "neocogi.lang";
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
/// The shipped source is the authoritative definition, including decoder policy.
const LANGUAGE_SOURCE: &str = include_str!("../stdlib/neocogi/lang.ncidl");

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

/// Native Rust backing for the compiler's ordinary generic enum templates.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum RustEnum {
    /// `core::option::Option`.
    Option,
    /// `core::result::Result`.
    Result,
}

impl RustEnum {
    /// Exact application type included in the Rust binding proof.
    pub(crate) fn path(self) -> &'static str {
        match self {
            Self::Option => "core::option::Option",
            Self::Result => "core::result::Result",
        }
    }
    /// Checks the declarations against the order and field types used by the
    /// SDK's native Rust enum codecs. This also guards their serialized tags.
    pub(crate) fn matches_template(self, template: &crate::Declaration) -> bool {
        use crate::{DeclarationKind, VariantFields, binding::Binding};
        let DeclarationKind::Enum(enumeration) = &template.kind else {
            return false;
        };
        let [first, second] = enumeration.variants.as_slice() else {
            return false;
        };
        let field_uses = |fields: &VariantFields, parameter| {
            matches!(fields, VariantFields::Tuple(types)
                if matches!(types.as_slice(), [IdlType::Named(name)]
                    if matches!(name.binding, Binding::Parameter { position } if position == parameter)))
        };
        if first.discriminant.is_some() || second.discriminant.is_some() {
            return false;
        }
        match self {
            Self::Option => {
                template.parameters.len() == 1
                    && first.name == "None"
                    && matches!(first.fields, VariantFields::Unit)
                    && second.name == "Some"
                    && field_uses(&second.fields, 0)
            }
            Self::Result => {
                template.parameters.len() == 2
                    && first.name == "Ok"
                    && second.name == "Err"
                    && field_uses(&first.fields, 0)
                    && field_uses(&second.fields, 1)
            }
        }
    }
}

/// Selects a Rust backing by the bound library declaration's provenance.
pub(crate) fn rust_enum(module: &crate::ModuleName, name: &str) -> Option<RustEnum> {
    if !module.segments().iter().map(String::as_str).eq(LANGUAGE_MODULE.split('.')) {
        return None;
    }
    match name {
        "Option" => Some(RustEnum::Option),
        "Result" => Some(RustEnum::Result),
        _ => None,
    }
}

pub(crate) fn is_optional_declaration(module: &crate::ModuleName, name: &str) -> bool {
    rust_enum(module, name) == Some(RustEnum::Option)
}

/// Creates the one diagnostic for an authored claim on the bundled module.
pub(crate) fn reserved_owner_diagnostic(module: &str) -> crate::Diagnostic {
    crate::Diagnostic::new("EIDL067", format!("{module} is reserved for the bundled IDL library"))
}

/// Adds the standard source only when used and supplies unshadowed prelude imports.
/// Authored declarations/imports and template parameters take lexical precedence.
/// The compiler owns the reserved module path so another package cannot silently
/// replace the meaning or fingerprint of the shipped standard library.
pub(crate) fn attach(mut modules: Vec<Module>) -> Result<Vec<Module>, ModuleGraphError> {
    // Tested syntax is not proof that the OS can start another syntax worker.
    let standard = crate::parse_module(std::path::Path::new("neocogi/lang.ncidl"), LANGUAGE_SOURCE)
        .map_err(|source| ModuleGraphError::BundledSource { module: LANGUAGE_MODULE, source })?;
    if let Some(module) = modules.iter().find(|module| is_bundled_module(&module.name.to_string())) {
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
