//! Structural spelling for authored types and retained closed applications.

use std::fmt::{self, Write};
use crate::{IdlType, NamedType, ResolvedModules, Specialization};

/// Diagnostic names have a finite payload; generated documentation retains the
/// complete already-admitted spelling. Truncation never splits a UTF-8 scalar.
struct Text {
    /// Output owned by this rendering call only.
    value: String,
    /// Optional byte ceiling including the explicit truncation marker.
    limit: Option<usize>,
}
impl Write for Text {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        if let Some(limit) = self.limit {
            let remaining = limit.saturating_sub(self.value.len());
            if text.len() > remaining {
                let mut end = remaining;
                while !text.is_char_boundary(end) {
                    end -= 1;
                }
                self.value.push_str(&text[..end]);
                return Err(fmt::Error);
            }
        }
        self.value.push_str(text);
        Ok(())
    }
}

/// Writes the complete authored type without diagnostic truncation.
pub(crate) fn authored_type(value: &IdlType) -> String {
    let mut text = String::new();
    ty(&mut text, value, None).expect("writing to String cannot fail");
    text
}

/// Writes an authored path with its complete type arguments.
pub(crate) fn authored_name(value: &NamedType) -> String {
    let mut text = String::new();
    named(&mut text, value, &value.arguments, None).expect("writing to String cannot fail");
    text
}

/// Renders a borrowed template plus its retained ordered arguments. Qualified
/// documentation uses bound owners; diagnostics preserve authored source paths.
pub(crate) fn application(value: &Specialization, qualified: Option<&ResolvedModules>, diagnostic: bool) -> String {
    let mut text = Text {
        value: String::new(),
        limit: diagnostic.then_some(4093),
    };
    if named(&mut text, &value.template, &value.arguments, qualified).is_err() {
        text.value.push_str("...");
    }
    text.value
}

/// Writes segments without allocating a temporary joined path.
fn segments(text: &mut impl Write, values: &[String]) -> fmt::Result {
    for (index, value) in values.iter().enumerate() {
        if index != 0 {
            text.write_str("::")?;
        }
        text.write_str(value)?;
    }
    Ok(())
}

/// Only display qualification is derived here; canonical and supplying binding
/// keys remain unchanged and nominal declarations are never unfolded.
fn named(text: &mut impl Write, name: &NamedType, arguments: &[IdlType], graph: Option<&ResolvedModules>) -> fmt::Result {
    if let Some((graph, key)) = graph.zip(name.binding.declaration()) {
        segments(text, graph.modules()[key.module].name().segments())?;
        text.write_str("::")?;
        text.write_str(&key.name)?;
    } else {
        segments(text, &name.segments)?;
    }
    if !arguments.is_empty() {
        text.write_str("<")?;
        for (index, argument) in arguments.iter().enumerate() {
            if index != 0 {
                text.write_str(", ")?;
            }
            ty(text, argument, graph)?;
        }
        text.write_str(">")?;
    }
    Ok(())
}

/// Exhaustive structural spelling over finite admitted expressions only.
fn ty(text: &mut impl Write, value: &IdlType, graph: Option<&ResolvedModules>) -> fmt::Result {
    let (prefix, child, suffix) = match value {
        IdlType::Unit => return text.write_str("()"),
        IdlType::Scalar(scalar) => return text.write_str(scalar.as_str()),
        IdlType::String => return text.write_str("String"),
        IdlType::Named(name) => return named(text, name, &name.arguments, graph),
        IdlType::ComArc(child) => ("ComArc<", child, ">"),
        IdlType::ComWeak(child) => ("ComWeak<", child, ">"),
        IdlType::ComBox(child) => ("ComBox<", child, ">"),
        IdlType::Borrowed(child) => ("&", child, ""),
        IdlType::BorrowedMut(child) => ("&mut ", child, ""),
        IdlType::Vector(child) => ("Vec<", child, ">"),
        IdlType::UnsizedSlice(child) => ("[", child, "]"),
        IdlType::Slice(child) => ("&[", child, "]"),
        IdlType::OutputSlice(child) => ("&mut [", child, "]"),
        IdlType::Array { element, len } => {
            text.write_str("[")?;
            ty(text, element, graph)?;
            return write!(text, "; {len}]");
        }
    };
    text.write_str(prefix)?;
    ty(text, child, graph)?;
    text.write_str(suffix)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A truncated UTF-8 label stays bounded and explicitly marked; no type AST
    /// allocation or complete intermediate string is needed before truncation.
    #[test]
    fn diagnostic_application_truncates_on_utf8_boundary() {
        let name = "界".repeat(2000);
        let mut text = Text { value: String::new(), limit: Some(4093) };
        assert!(text.write_str(&name).is_err());
        text.value.push_str("...");
        assert!(text.value.len() <= 4096);
        assert!(text.value.ends_with("..."));
        let authored = IdlType::Named(NamedType {
            span: crate::SourceSpan::placeholder(),
            segments: vec![name.clone()],
            arguments: Vec::new(),
            binding: crate::binding::Binding::Unbound,
        });
        assert_eq!(authored.source_name(), name);
    }

    /// Type spellings stay stable across standalone and applied syntax.
    #[test]
    fn authored_type_spellings_match_syntax() {
        for (argument, expected) in [
            ("()", "()"),
            ("u8", "u8"),
            ("String", "String"),
            ("IUnknown", "IUnknown"),
            ("ComArc<IUnknown>", "ComArc<IUnknown>"),
            ("ComWeak<IUnknown>", "ComWeak<IUnknown>"),
            ("ComBox<IUnknown>", "ComBox<IUnknown>"),
            ("&u8", "&u8"),
            ("&mut u8", "&mut u8"),
            ("Vec<u8>", "Vec<u8>"),
            ("[u8]", "[u8]"),
            ("&[u8]", "&[u8]"),
            ("&mut [u8]", "&mut [u8]"),
            ("[u8;4]", "[u8; 4]"),
            ("neocogi::lang::ComOption<[[u8; 2]; 3]>", "neocogi::lang::ComOption<[[u8; 2]; 3]>"),
        ] {
            let source = format!("struct Marker<T> {{ value: u8 }} struct Root {{ value: Marker<{argument}> }}");
            let module = crate::parse_module(std::path::Path::new("proof/spelling.ncidl"), &source).unwrap();
            let crate::DeclarationKind::Struct(record) = &module.declaration("Root").unwrap().kind else {
                panic!("record")
            };
            let IdlType::Named(mut name) = record.fields[0].ty.clone() else {
                panic!("application")
            };
            assert_eq!(name.arguments[0].source_name(), expected);
            let expected = format!("Marker<{expected}>");
            assert_eq!(name.rust_path(), expected);
            let arguments = std::mem::take(&mut name.arguments);
            assert_eq!(application(&Specialization { template: name, arguments }, None, false), expected, "{argument}");
        }
    }

    #[test]
    fn resolved_application_spelling_preserves_generated_identity() {
        use std::path::Path;

        let base = crate::parse_module(Path::new("proof/base.ncidl"), "struct Atom { value: u32 }").unwrap();
        let source = r#"
            extern proof.base;
            use proof.base::Atom;
            struct Wrapper<T> { value: T }
            struct Root { value: Wrapper<ComOption<[[Atom; 2]; 3]>> }
        "#;
        let user = crate::parse_module(Path::new("proof/spelling.ncidl"), source).unwrap();
        let graph = crate::resolve_modules(vec![base.clone(), user]).unwrap();
        let module = graph.module("proof.spelling").unwrap();
        let name = "WrapperInstance1eb8e06eef2e51c08c40fc045f6199b6";
        let instance = module.declaration_model(name).unwrap().specialization.as_ref().unwrap();
        assert_eq!(application(instance, None, true), "Wrapper<ComOption<[[Atom; 2]; 3]>>");
        assert_eq!(
            application(instance, Some(&graph), false),
            "proof::spelling::Wrapper<neocogi::lang::ComOption<[[proof::base::Atom; 2]; 3]>>"
        );
        assert_eq!(module.declaration(name).unwrap().id.to_string(), "1eb8e06e-ef2e-51c0-8c40-fc045f6199b6");

        let qualified = source.replace("ComOption<", "neocogi::lang::ComOption<");
        let user = crate::parse_module(Path::new("proof/spelling.ncidl"), &qualified).unwrap();
        let qualified_graph = crate::resolve_modules(vec![base, user]).unwrap();
        let qualified_module = qualified_graph.module("proof.spelling").unwrap();
        assert_eq!(qualified_module.fingerprint_hex(), module.fingerprint_hex());
        assert_eq!(qualified_module.declaration(name), module.declaration(name));
    }
}
