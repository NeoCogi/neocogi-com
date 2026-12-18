//! Maps formatted syntax, rather than token-printing guesses, back to IDL origins.

use std::collections::BTreeMap;
use proc_macro2::Span;
use quote::ToTokens;
use syn::{
    spanned::Spanned,
    visit::{self, Visit},
    Attribute,
};
use crate::{Declaration, DeclarationKind, ResolvedModule, SourceSpan, VariantFields};
use crate::source_map::*;
use super::GenerateError;

/// Human-readable documentation also identifies an origin during syntax traversal.
/// Authored docs precede this generated annotation, so a copied annotation cannot
/// override the actual origin attached to a definition.
pub(super) fn origin_label(span: &SourceSpan) -> String {
    format!(
        "IDL source: `{}:{}:{}` (module `{}`).",
        span.path(),
        span.start().line,
        span.start().column,
        span.module()
    )
}

/// Copies stable parser coordinates without retaining process-local parser spans.
fn original(span: &SourceSpan, map: &mut RustSourceMap) -> SourceMapOrigin {
    let source = match map.sources.iter().position(|file| file.module == span.module() && file.path == span.path()) {
        Some(index) => index,
        None => {
            map.sources.push(SourceMapFile {
                module: span.module().to_owned(),
                path: span.path().to_owned(),
                location: None,
            });
            map.sources.len() - 1
        }
    };
    SourceMapOrigin {
        source,
        range: SourceMapRange {
            start: SourceMapPosition {
                line: span.start().line,
                column: span.start().column,
            },
            end: SourceMapPosition {
                line: span.end().line,
                column: span.end().column,
            },
        },
    }
}

/// Starts a portable map; Cargo later resolves each file using its owning module.
pub(super) fn new_map(module: &ResolvedModule) -> RustSourceMap {
    RustSourceMap {
        schema: 2,
        module: module.name().to_string(),
        generated_file: format!("{}.rs", module.name().segments().join("_")),
        sources: Vec::new(),
        mappings: Vec::new(),
    }
}

/// Records source-backed imports while leaving synthetic module metadata unmapped.
pub(super) fn map_header(source: &str, module: &ResolvedModule, map: &mut RustSourceMap) -> Result<(), GenerateError> {
    let origins = module
        .imports()
        .iter()
        .map(|import| (origin_label(&import.span), original(&import.span, map)))
        .collect();
    map_syntax(source, 0, origins, None, None, &mut map.mappings)
}

/// Maps a complete declaration fragment and refines it with nested syntax ranges.
/// The caller supplies the defining identifier separately from a specialization's
/// diagnostic use site. Authored members still refine that declaration fallback.
pub(super) fn map_declaration(
    source: &str,
    offset: usize,
    declaration: &Declaration,
    declaration_origin: &SourceSpan,
    map: &mut RustSourceMap,
) -> Result<(), GenerateError> {
    let origin = original(declaration_origin, map);
    map.mappings.push(SourceMapping {
        kind: SourceMapKind::Declaration,
        name: declaration.name.clone(),
        generated: SourceMapRange {
            start: SourceMapPosition { line: offset + 1, column: 1 },
            end: SourceMapPosition {
                line: offset + source.lines().count() + 1,
                column: 1,
            },
        },
        original: origin.clone(),
    });
    let mut origins = BTreeMap::new();
    let mut add = |span: &SourceSpan| {
        origins.insert(origin_label(span), original(span, map));
    };
    add(declaration_origin);
    match &declaration.kind {
        DeclarationKind::Struct(record) => {
            for field in &record.fields {
                add(&field.span);
            }
        }
        DeclarationKind::Enum(enumeration) => {
            for variant in &enumeration.variants {
                add(&variant.span);
                if let VariantFields::Named(fields) = &variant.fields {
                    for field in fields {
                        add(&field.span);
                    }
                }
            }
        }
        DeclarationKind::BitEnum(enumeration) => {
            for flag in &enumeration.flags {
                add(&flag.span);
            }
        }
        DeclarationKind::Interface(interface) => {
            for method in &interface.methods {
                add(&method.span);
            }
        }
    }
    map_syntax(source, offset, origins, Some(origin), None, &mut map.mappings)
}

/// Maps an unlinked definition to its supplier and each reflected field.
pub(super) fn map_reflected_definition(
    source: &str,
    offset: usize,
    declaration: &Declaration,
    declaration_origin: &SourceSpan,
    map: &mut RustSourceMap,
) -> Result<(), GenerateError> {
    let parent = original(declaration_origin, map);
    let mut fields = Vec::new();
    match &declaration.kind {
        DeclarationKind::Struct(record) => {
            fields.extend(record.fields.iter().map(|field| (field.name.clone(), original(&field.span, map))));
        }
        DeclarationKind::Enum(enumeration) => {
            for variant in &enumeration.variants {
                match &variant.fields {
                    VariantFields::Named(named) => fields.extend(
                        named
                            .iter()
                            .map(|field| (format!("{}::{}", variant.name, field.name), original(&field.span, map))),
                    ),
                    VariantFields::Tuple(tuple) => fields.extend(
                        tuple
                            .iter()
                            .enumerate()
                            .map(|(index, _)| (format!("{}::{index}", variant.name), original(&variant.span, map))),
                    ),
                    VariantFields::Unit => {}
                }
            }
        }
        DeclarationKind::BitEnum(_) => {}
        DeclarationKind::Interface(_) => unreachable!("unlinked definitions describe values"),
    }
    let rows = ReflectedRows {
        initializer: "FieldMetadata",
        kind: SourceMapKind::Field,
        origins: fields.into_iter(),
    };
    map_syntax(source, offset, BTreeMap::new(), Some(parent), Some(rows), &mut map.mappings)
}

/// Maps shared method descriptions to the interface and each method that supplied them.
pub(super) fn map_reflected_methods(
    source: &str,
    offset: usize,
    interface: &crate::Interface,
    declaration_origin: &SourceSpan,
    map: &mut RustSourceMap,
) -> Result<(), GenerateError> {
    let parent = original(declaration_origin, map);
    let methods = interface
        .methods
        .iter()
        .map(|method| (method.name.clone(), original(&method.span, map)))
        .collect::<Vec<_>>();
    let rows = ReflectedRows {
        initializer: "MethodMetadata",
        kind: SourceMapKind::Method,
        origins: methods.into_iter(),
    };
    map_syntax(source, offset, BTreeMap::new(), Some(parent), Some(rows), &mut map.mappings)
}

/// Parses the exact final layout so doc comments, attributes and wrapping are accounted for.
fn map_syntax(
    source: &str,
    offset: usize,
    origins: BTreeMap<String, SourceMapOrigin>,
    parent: Option<SourceMapOrigin>,
    reflected: Option<ReflectedRows>,
    mappings: &mut Vec<SourceMapping>,
) -> Result<(), GenerateError> {
    let syntax = syn::parse_file(source).map_err(|error| GenerateError::new(format!("cannot map generated Rust: {error}")))?;
    let mut mapper = Mapper {
        offset,
        origins,
        parent,
        scope: String::new(),
        reflected,
        mappings,
    };
    mapper.visit_file(&syntax);
    if mapper.reflected.is_some_and(|rows| rows.origins.len() != 0) {
        return Err(GenerateError::new("generated reflection omits an expected initializer mapping"));
    }
    Ok(())
}

/// Supplies authored origins in the exact initializer order of one pooled record.
struct ReflectedRows {
    /// Rust structure named by each initializer that consumes one origin.
    initializer: &'static str,
    /// Source-map category corresponding to the authored member.
    kind: SourceMapKind,
    /// Authored names and locations in emitted order.
    origins: std::vec::IntoIter<(String, SourceMapOrigin)>,
}

/// Traverses owned syntax with ordinary exclusive access; no shared mutation is needed.
struct Mapper<'a> {
    /// Number of complete generated lines preceding the current formatted fragment.
    offset: usize,
    /// Known annotations for this fragment; arbitrary authored doc text is ignored.
    origins: BTreeMap<String, SourceMapOrigin>,
    /// Closest authored ancestor, inherited by generated helpers and their bodies.
    parent: Option<SourceMapOrigin>,
    /// Enclosing Rust definition used to distinguish repeated member names.
    scope: String,
    /// Authored origins of pooled initializers, absent for ordinary syntax.
    reflected: Option<ReflectedRows>,
    /// Result buffer owned by the module generation call.
    mappings: &'a mut Vec<SourceMapping>,
}
impl Mapper<'_> {
    /// Emits one syntax range under a temporary origin/name scope, then restores its parent.
    fn enter(&mut self, attrs: &[Attribute], span: Span, kind: SourceMapKind, name: String, children: impl FnOnce(&mut Self)) {
        let origin = attrs
            .iter()
            .rev()
            .find_map(|attribute| {
                if !attribute.path().is_ident("doc") {
                    return None;
                }
                let syn::Meta::NameValue(value) = &attribute.meta else {
                    return None;
                };
                let syn::Expr::Lit(value) = &value.value else {
                    return None;
                };
                let syn::Lit::Str(value) = &value.lit else {
                    return None;
                };
                self.origins.get(value.value().trim_start()).cloned()
            })
            .or_else(|| self.parent.clone());
        let name = match self.scope.is_empty() {
            true => name,
            false => format!("{}::{name}", self.scope),
        };
        if let Some(original) = origin.clone() {
            self.record(span, kind, name.clone(), original);
        }
        let previous_origin = std::mem::replace(&mut self.parent, origin);
        let previous_scope = std::mem::replace(&mut self.scope, name);
        children(self);
        self.scope = previous_scope;
        self.parent = previous_origin;
    }

    /// Records coordinates for one generated item or reflected member initializer.
    fn record(&mut self, span: Span, kind: SourceMapKind, name: String, original: SourceMapOrigin) {
        let start = span.start();
        let end = span.end();
        self.mappings.push(SourceMapping {
            kind,
            name,
            generated: SourceMapRange {
                start: SourceMapPosition {
                    line: self.offset + start.line,
                    column: start.column + 1,
                },
                end: SourceMapPosition {
                    line: self.offset + end.line,
                    column: end.column + 1,
                },
            },
            original,
        });
    }
}
impl<'ast> Visit<'ast> for Mapper<'_> {
    /// Covers every ordinary item form emitted by the typed backend.
    fn visit_item(&mut self, item: &'ast syn::Item) {
        if let syn::Item::Macro(value) = item {
            if value.mac.path.segments.last().is_some_and(|segment| segment.ident == "__nc_with_alloc") {
                // The gate body is emitted Rust in both feature configurations.
                // Parsing its original tokens preserves each companion member's span.
                let syntax = syn::parse2::<syn::File>(value.mac.tokens.clone()).expect("stream field gate contains generated Rust items");
                Visit::visit_file(self, &syntax);
                return;
            }
        }
        let (attrs, kind, name) = match item {
            syn::Item::Struct(value) => (&value.attrs, SourceMapKind::Struct, value.ident.to_string()),
            syn::Item::Enum(value) => (&value.attrs, SourceMapKind::Enum, value.ident.to_string()),
            syn::Item::Union(value) => (&value.attrs, SourceMapKind::Union, value.ident.to_string()),
            syn::Item::Trait(value) => (&value.attrs, SourceMapKind::Trait, value.ident.to_string()),
            syn::Item::Impl(value) => (&value.attrs, SourceMapKind::Implementation, format!("impl {}", value.self_ty.to_token_stream())),
            syn::Item::Fn(value) => (&value.attrs, SourceMapKind::Function, value.sig.ident.to_string()),
            syn::Item::Const(value) => (&value.attrs, SourceMapKind::Constant, value.ident.to_string()),
            syn::Item::Static(value) => (&value.attrs, SourceMapKind::Constant, value.ident.to_string()),
            syn::Item::Type(value) => (&value.attrs, SourceMapKind::Type, value.ident.to_string()),
            syn::Item::Use(value) => (&value.attrs, SourceMapKind::Import, value.tree.to_token_stream().to_string()),
            _ => {
                visit::visit_item(self, item);
                return;
            }
        };
        self.enter(attrs, item.span(), kind, name, |mapper| visit::visit_item(mapper, item));
    }

    /// Refines methods independently of nearby generated functions with the same name.
    fn visit_trait_item_fn(&mut self, method: &'ast syn::TraitItemFn) {
        self.enter(&method.attrs, method.span(), SourceMapKind::Method, method.sig.ident.to_string(), |mapper| {
            visit::visit_trait_item_fn(mapper, method)
        });
    }

    /// Includes each generated body so a diagnostic inside it resolves to its IDL cause.
    fn visit_impl_item_fn(&mut self, method: &'ast syn::ImplItemFn) {
        self.enter(&method.attrs, method.span(), SourceMapKind::Method, method.sig.ident.to_string(), |mapper| {
            visit::visit_impl_item_fn(mapper, method)
        });
    }

    /// Named fields carry exact authored origins; synthetic/tuple fields inherit their owner.
    fn visit_field(&mut self, field: &'ast syn::Field) {
        let name = field.ident.as_ref().map_or_else(|| "<positional field>".to_owned(), ToString::to_string);
        self.enter(&field.attrs, field.span(), SourceMapKind::Field, name, |mapper| {
            visit::visit_field(mapper, field)
        });
    }

    /// A pooled field or method initializer carries its supplying IDL member's range.
    fn visit_expr_struct(&mut self, value: &'ast syn::ExprStruct) {
        let row = self
            .reflected
            .as_mut()
            .filter(|rows| value.path.segments.last().is_some_and(|segment| segment.ident == rows.initializer));
        if let Some((kind, (name, origin))) = row.and_then(|rows| rows.origins.next().map(|origin| (rows.kind, origin))) {
            self.record(value.span(), kind, format!("{}::{name}", self.scope), origin);
        }
        visit::visit_expr_struct(self, value);
    }

    /// Variant scopes ensure identically named payload fields remain distinguishable.
    fn visit_variant(&mut self, variant: &'ast syn::Variant) {
        self.enter(&variant.attrs, variant.span(), SourceMapKind::Variant, variant.ident.to_string(), |mapper| {
            visit::visit_variant(mapper, variant)
        });
    }

    /// Scalar enum/flag members are ordinary associated constants with their own IDL origins.
    fn visit_impl_item_const(&mut self, item: &'ast syn::ImplItemConst) {
        self.enter(&item.attrs, item.span(), SourceMapKind::Constant, item.ident.to_string(), |mapper| {
            visit::visit_impl_item_const(mapper, item)
        });
    }
}
