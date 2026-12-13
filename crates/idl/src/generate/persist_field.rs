//! Emits strict object-stream field codecs from bound value declarations.

use super::*;
use crate::codegen::PrivateNames;
use quote::format_ident;

/// Local generated names, isolated from constants declared beside the bindings.
struct Bindings {
    /// Lookup scope for parameters and destructuring bindings.
    scope: PrivateNames,
    /// Parameter passed to the write helper.
    writer: Ident,
    /// Parameter passed to the read helper.
    reader: Ident,
}

impl Bindings {
    /// Reserves parameters before constructing the field and variant bodies.
    fn new(name: &Ident, sdk: &syn::Path) -> Self {
        let mut scope = PrivateNames::new(quote! { #name #sdk });
        let writer = scope.binding("__nc_persist_writer");
        let reader = scope.binding("__nc_persist_reader");
        Self { scope, writer, reader }
    }

    /// Assigns a private pattern binding to each selected field.
    fn members(&mut self, count: usize) -> Vec<Ident> {
        (0..count).map(|index| self.scope.binding(&format!("__nc_persist_value_{index}"))).collect()
    }
}

/// Emits a typed field implementation and, when weak fields need deferred
/// assignment, one companion value with the same nominal NCIDL schema.
pub(super) fn generate_field_support(
    graph: &mut Generation<'_>,
    module: &ResolvedModule,
    declaration: &Declaration,
    identity: &crate::DeclarationIdentity,
) -> Result<String, GenerateError> {
    if graph.nonlocal_stream_values.contains(identity.qualified_name.as_str()) {
        return Ok(String::new());
    }
    let raw = rust_ident(&declaration.name)?;
    let projected = graph.weak_stream_values.contains(identity.qualified_name.as_str());
    let nc = graph.support.clone();
    if projected && is_standard_option(graph, declaration) {
        let option = declaration.specialization.as_ref().expect("bound Option");
        let payload = field_type(graph, module, &option.arguments[0], true)?;
        return format_rust(quote! {
            #nc::__nc_with_alloc! {
                impl #nc::persistence::__NcWeakField for #raw {
                    type Field = ::core::option::Option<#payload>;
                }
            }
        });
    }
    let name = if projected {
        format_ident!("__nc_persist_value_{}", declaration.name)
    } else {
        raw.clone()
    };
    let schema = quote! { #nc::idl_metadata::ValueType::Named(#nc::idl_metadata::NamedValue::of::<#raw>()) };
    let mut bindings = Bindings::new(&name, &nc);
    let writer = bindings.writer.clone();
    let reader = bindings.reader.clone();
    let (shape, write, read) = match &declaration.kind {
        DeclarationKind::Struct(record) => {
            let fields = named_fields(graph, module, &record.fields, projected)?;
            let (write, read) = record_body(&fields, quote! { Self }, &nc, &mut bindings);
            let members = record.fields.iter().zip(&fields).map(|(source, (name, ty))| {
                let docs = origin_docs(&source.docs, &source.span);
                quote! { #docs pub #name: #ty }
            });
            (quote! { pub struct #name { #(#members,)* } }, write, read)
        }
        DeclarationKind::Enum(enumeration) if enumeration.has_payload() => enum_body(graph, module, &name, enumeration, projected, &nc, &mut bindings)?,
        DeclarationKind::Enum(_) | DeclarationKind::BitEnum(_) => (
            TokenStream::new(),
            quote! { #writer.write_value(&self.raw()) },
            quote! { #reader.read_value().map(Self::from_raw) },
        ),
        DeclarationKind::Interface(_) => unreachable!("interface declarations do not emit field implementations"),
    };
    let projection = projected.then(|| {
        quote! {
            /// Stream field value with deferred assignment in every weak leaf.
            #[doc(hidden)]
            #[allow(non_camel_case_types)]
            #shape
            impl #nc::persistence::__NcWeakField for #raw {
                type Field = #name;
            }
        }
    });
    let implementation = quote! {
            impl #nc::persistence::PersistField for #name {
                const TYPE: #nc::idl_metadata::ValueType = #schema;

                fn write_field(&self, #writer: &mut #nc::persistence::ObjectWriter<'_>) -> ::core::result::Result<(), #nc::NcStatus> {
                    #write
                }

                fn read_field(#reader: &mut #nc::persistence::ObjectReader<'_>) -> ::core::result::Result<Self, #nc::NcStatus> {
                    #read
                }
            }
    };
    let imports = bindings.scope.binding_imports_for(&implementation);
    format_rust(quote! {
        #nc::__nc_with_alloc! {
            #projection
            const _: () = {
                #imports
                #implementation
            };
        }
    })
}

/// Selects the bound application field. Alternate values change only weak
/// leaves and values containing them, keeping ordinary IDL bindings intact.
fn field_type(graph: &mut Generation<'_>, module: &ResolvedModule, ty: &IdlType, projected: bool) -> Result<TokenStream, GenerateError> {
    if !projected {
        return value::owned_type(graph, module, ty);
    }
    let nc = graph.support.clone();
    match ty {
        IdlType::ComWeak(target) => {
            let marker = lower::object(graph, module, target)?;
            Ok(quote! { #nc::persistence::WeakSlot<#marker> })
        }
        IdlType::Vector(element) => {
            let element = field_type(graph, module, element, true)?;
            Ok(quote! { self::alloc::vec::Vec<#element> })
        }
        IdlType::Array { element, len } => {
            let element = field_type(graph, module, element, true)?;
            let len = *len as usize;
            Ok(quote! { [#element; #len] })
        }
        IdlType::Named(name) => {
            let bound = resolve(graph, module, name)?;
            let projected = graph.weak_stream_values.contains(bound.identity.qualified_name.as_str());
            if projected && is_standard_option(graph, bound.declaration) {
                let option = bound.declaration.specialization.as_ref().expect("bound Option");
                let payload = field_type(graph, module, &option.arguments[0], true)?;
                return Ok(quote! { ::core::option::Option<#payload> });
            }
            let ordinary = named_rust_type(graph, module, bound, false)?;
            if projected {
                Ok(quote! { <#ordinary as #nc::persistence::__NcWeakField>::Field })
            } else {
                Ok(ordinary)
            }
        }
        _ => value::owned_type(graph, module, ty),
    }
}

/// Keeps names and typed syntax in source order for both read and write.
fn named_fields(
    graph: &mut Generation<'_>,
    module: &ResolvedModule,
    fields: &[crate::Field],
    projected: bool,
) -> Result<Vec<(Ident, TokenStream)>, GenerateError> {
    fields
        .iter()
        .map(|field| Ok((rust_ident(&field.name)?, field_type(graph, module, &field.ty, projected)?)))
        .collect()
}

/// Builds a complete record privately, dropping already constructed fields if
/// reading a later field fails. The record size is checked before any field read.
fn record_body(fields: &[(Ident, TokenStream)], constructor: TokenStream, nc: &syn::Path, scope: &mut Bindings) -> (TokenStream, TokenStream) {
    let names = fields.iter().map(|(name, _)| name).collect::<Vec<_>>();
    let bindings = scope.members(fields.len());
    let (write, read) = record_members(fields, &bindings, constructor.clone(), nc, scope);
    (quote! { let #constructor { #(#names: #bindings,)* } = self; #write }, read)
}

/// Shares exact record operations between struct bodies and record variants.
fn record_members(
    fields: &[(Ident, TokenStream)],
    bindings: &[Ident],
    constructor: TokenStream,
    nc: &syn::Path,
    scope: &Bindings,
) -> (TokenStream, TokenStream) {
    let writer = &scope.writer;
    let reader = &scope.reader;
    let count = fields.len();
    let writes = fields.iter().zip(bindings).map(|((name, ty), binding)| {
        let field = name.to_string().trim_start_matches("r#").to_owned();
        quote! { #writer.field(#field, |#writer| <#ty as #nc::persistence::PersistField>::write_field(#binding, #writer))?; }
    });
    let reads = fields.iter().map(|(name, ty)| {
        let field = name.to_string().trim_start_matches("r#").to_owned();
        quote! { #name: #reader.required(#field, <#ty as #nc::persistence::PersistField>::read_field)? }
    });
    (
        quote! { #writer.record(#count, |#writer| { #(#writes)* ::core::result::Result::Ok(()) }) },
        quote! { #reader.record(#count, |#reader| ::core::result::Result::Ok(#constructor { #(#reads,)* })) },
    )
}

/// Lowers tagged enums to the format's authenticated ordinal and name. Unit
/// variants emit no payload, newtypes emit one value and other variants emit
/// one sequence or record containing the declared fields.
fn enum_body(
    graph: &mut Generation<'_>,
    module: &ResolvedModule,
    name: &Ident,
    enumeration: &crate::Enum,
    projected: bool,
    nc: &syn::Path,
    scope: &mut Bindings,
) -> Result<(TokenStream, TokenStream, TokenStream), GenerateError> {
    let writer = scope.writer.clone();
    let reader = scope.reader.clone();
    let mut cases = Vec::new();
    let mut names = Vec::new();
    let mut writes = Vec::new();
    let mut reads = Vec::new();
    for (index, variant) in enumeration.variants.iter().enumerate() {
        let index = u32::try_from(index).map_err(|_| GenerateError::new("enum ordinal exceeds u32"))?;
        let case = rust_ident(&variant.name)?;
        let case_name = Literal::string(&variant.name);
        let has_payload = !matches!(variant.fields, VariantFields::Unit);
        names.push(quote! { (#case_name, #has_payload) });
        let (shape, pattern, write, read) = match &variant.fields {
            VariantFields::Unit => (
                quote! { #case },
                quote! { Self::#case },
                quote! { ::core::result::Result::Ok(()) },
                quote! { ::core::result::Result::Ok(Self::#case) },
            ),
            VariantFields::Named(source_fields) => {
                let fields = named_fields(graph, module, source_fields, projected)?;
                let names = fields.iter().map(|(name, _)| name).collect::<Vec<_>>();
                let members = source_fields.iter().zip(&fields).map(|(source, (name, ty))| {
                    let docs = origin_docs(&source.docs, &source.span);
                    quote! { #docs #name: #ty }
                });
                let bindings = scope.members(fields.len());
                let (write, read) = record_members(&fields, &bindings, quote! { Self::#case }, nc, scope);
                (
                    quote! { #case { #(#members,)* } },
                    quote! { Self::#case { #(#names: #bindings,)* } },
                    write,
                    quote! { #reader.with_value(|#reader| #read) },
                )
            }
            VariantFields::Tuple(fields) => {
                let fields = fields
                    .iter()
                    .map(|field| field_type(graph, module, field, projected))
                    .collect::<Result<Vec<_>, _>>()?;
                let count = fields.len();
                let bindings = scope.members(count);
                let direct_writes = fields.iter().zip(&bindings).map(|(ty, binding)| {
                    quote! { #writer.element(|#writer| <#ty as #nc::persistence::PersistField>::write_field(#binding, #writer))?; }
                });
                let reads = fields
                    .iter()
                    .map(|ty| quote! { #reader.with_value(<#ty as #nc::persistence::PersistField>::read_field)? });
                let (write, read) = if count == 1 {
                    (
                        quote! { #(#direct_writes)* ::core::result::Result::Ok(()) },
                        quote! { ::core::result::Result::Ok(Self::#case(#(#reads,)*)) },
                    )
                } else {
                    (
                        quote! { #writer.sequence(#count, |#writer| { #(#direct_writes)* ::core::result::Result::Ok(()) }) },
                        quote! { #reader.with_value(|#reader| {
                            #reader.fixed_sequence(#count, |#reader| ::core::result::Result::Ok(Self::#case(#(#reads,)*)))
                        }) },
                    )
                };
                (quote! { #case(#(#fields,)*) }, quote! { Self::#case(#(#bindings,)*) }, write, read)
            }
        };
        let docs = origin_docs(&variant.docs, &variant.span);
        cases.push(quote! { #docs #shape });
        writes.push(quote! { #pattern => #writer.variant(#index, #case_name, #has_payload, |#writer| { #write }) });
        reads.push(quote! { #index => #read });
    }
    Ok((
        quote! { pub enum #name { #(#cases,)* } },
        quote! { match self { #(#writes,)* } },
        quote! { match #reader.variant(&[#(#names),*])? {
            #(#reads,)*
            _ => ::core::result::Result::Err(#nc::NC_E_INVALID_ARG),
        } },
    ))
}
