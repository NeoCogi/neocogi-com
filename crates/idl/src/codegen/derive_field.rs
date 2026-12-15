//! Ordinary Rust persistence values. Keep the field syntax for trait lookup
//! and let rustc resolve aliases, recursive types and application imports.

use super::object_persistence::take_skip;
use super::persist_field::{Case, Field, Stream};
use super::util::{PrivateNames, sdk_crate_path, validate_no_generics};
use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::{Data, DeriveInput, Error, Fields, LitStr, Member, Path, Result, ext::IdentExt, spanned::Spanned};

/// Expands one concrete Rust struct or enum into its local schema and paired
/// graph operations. The defining module has access to private members.
pub fn expand_derive(mut input: DeriveInput) -> Result<TokenStream> {
    validate_no_generics(&input.generics, "PersistField derives")?;
    let mut explicit = None;
    let mut sdk = None;
    for attr in &input.attrs {
        if attr.path().is_ident("com_persist") {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("name") && explicit.is_none() {
                    let name: LitStr = meta.value()?.parse()?;
                    let text = name.value();
                    neocogi_com::validate_qualified_name(&text).map_err(|e| Error::new(name.span(), e))?;
                    if !text.contains('.') || text.contains([':', '-']) {
                        return Err(Error::new(name.span(), "expected a dot-separated namespace and value name"));
                    }
                    explicit = Some(name);
                } else if meta.path.is_ident("neocogi_com") && sdk.is_none() {
                    sdk = Some(meta.value()?.parse::<Path>()?);
                } else {
                    return Err(meta.error("expected a single name = \"...\" or neocogi_com = path"));
                }
                Ok(())
            })?;
        } else if attr.path().is_ident("repr") {
            let repr = attr.parse_args_with(syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated)?;
            if repr.iter().any(|item| item.path().is_ident("packed")) {
                return Err(Error::new_spanned(attr, "PersistField requires aligned fields"));
            }
        }
    }
    let nc = &sdk_crate_path(sdk.as_ref());
    let mut names = PrivateNames::new(quote! { #input #nc });
    let name = &input.ident;
    let writer = names.binding("__nc_persist_writer");
    let reader = names.binding("__nc_persist_reader");
    let stream = Stream { nc, writer: &writer, reader: &reader };
    let (shape, write, read) = match &mut input.data {
        Data::Struct(record) => {
            let fields = members(&mut record.fields, &mut names)?;
            let descriptions = metadata(&fields, nc);
            let pattern = record_pattern(&fields);
            let (write, read) = stream.record(&fields, quote!(Self));
            (
                quote!(#nc::idl_metadata::TypeShape::Struct(#descriptions)),
                quote! { let Self #pattern = self; #write },
                read,
            )
        }
        Data::Enum(data) => {
            if data.variants.is_empty() {
                return Err(Error::new_spanned(name, "PersistField requires at least one variant"));
            }
            let mut cases = Vec::new();
            let mut descriptions = Vec::new();
            for (ordinal, variant) in data.variants.iter_mut().enumerate() {
                if let Some(attr) = variant.attrs.iter().find(|attr| attr.path().is_ident("com_persist")) {
                    return Err(Error::new_spanned(attr, "only individual fields may be skipped"));
                }
                let case = &variant.ident;
                let index = u32::try_from(ordinal).map_err(|_| Error::new_spanned(case, "enum ordinal exceeds u32"))?;
                let label = case.unraw().to_string();
                let fields = members(&mut variant.fields, &mut names)?;
                let types = metadata(&fields, nc);
                let (payload, pattern, write, read) = match &variant.fields {
                    Fields::Unit => (
                        quote!(Unit),
                        quote!(Self::#case),
                        quote!(::core::result::Result::Ok(())),
                        quote!(::core::result::Result::Ok(Self::#case)),
                    ),
                    Fields::Named(_) => {
                        let pattern = record_pattern(&fields);
                        let (write, read) = stream.record(&fields, quote!(Self::#case));
                        (quote!(Named), quote!(Self::#case #pattern), write, quote!(#reader.with_value(|#reader| #read)))
                    }
                    Fields::Unnamed(_) => {
                        let bindings = fields.iter().map(Field::pattern);
                        let (write, read) = stream.tuple(&fields, case);
                        (quote!(Tuple), quote!(Self::#case(#(#bindings,)*)), write, read)
                    }
                };
                let has_payload = !matches!(variant.fields, Fields::Unit);
                let tag = i64::from(index);
                descriptions.push(quote!(#nc::idl_metadata::VariantMetadata {
                    name: #label, tag: #tag, payload: #nc::idl_metadata::VariantPayload::#payload, fields: #types,
                }));
                cases.push(Case {
                    index,
                    name: label,
                    has_payload,
                    pattern,
                    write,
                    read,
                });
            }
            let (write, read) = stream.variants(&cases);
            (quote!(#nc::idl_metadata::TypeShape::Enum(&[#(#descriptions,)*])), write, read)
        }
        Data::Union(_) => return Err(Error::new_spanned(name, "PersistField cannot derive active fields of a union")),
    };

    let id = if let Some(explicit) = explicit {
        quote!(#nc::persistence::schema::rust_value_id(#explicit, true))
    } else {
        let label = name.unraw().to_string();
        quote!(#nc::persistence::schema::rust_value_id(::core::concat!(::core::module_path!(), "::", #label), false))
    };
    let definition = names.fresh("__NC_PERSIST_DEFINITION");
    let local = names.fresh("__NcPersistDefinition");
    let description = names.fresh("__NC_VALUE_SHAPE");
    let imports = names.binding_imports();
    Ok(quote! {
        const _: () = {
            #imports
            // Preserve Self in authored field types, including Vec<Self>.
            trait #local {
                const #description: #nc::idl_metadata::TypeShape;
            }
            impl #local for #name {
                const #description: #nc::idl_metadata::TypeShape = #shape;
            }
            // The static provides a finite target for recursive nominal links.
            #[allow(non_upper_case_globals)]
            static #definition: #nc::idl_metadata::RustDefinition = #nc::idl_metadata::RustDefinition {
                shape: <#name as #local>::#description,
            };
            impl #nc::persistence::PersistField for #name {
                // SAFETY: the link points to the immutable generated static.
                // Taking its address here does not evaluate nested definitions.
                const TYPE: #nc::idl_metadata::ValueType = #nc::idl_metadata::ValueType::RustNamed(
                    unsafe { #nc::idl_metadata::RustNamed::from_static(#id, &raw const #definition) }
                );

                fn write_field(&self, #writer: &mut #nc::persistence::ObjectWriter<'_>) -> ::core::result::Result<(), #nc::NcStatus> {
                    #write
                }

                fn read_field(#reader: &mut #nc::persistence::ObjectReader<'_>) -> ::core::result::Result<Self, #nc::NcStatus> {
                    #read
                }
            }
        };
    })
}

/// Filter skipped members before emitting any PersistField requirement.
fn members(fields: &mut Fields, names: &mut PrivateNames) -> Result<Vec<Field>> {
    fields
        .iter_mut()
        .enumerate()
        .map(|(index, field)| {
            let skip = take_skip(field)?;
            let member = field.ident.clone().map_or_else(|| Member::Unnamed(index.into()), Member::Named);
            let ty = &field.ty;
            Ok(Field {
                member,
                ty: quote!(#ty),
                binding: (!skip).then(|| names.binding("__nc_field")),
            })
        })
        .collect()
}

/// Use struct patterns also for tuple structs so skipped positions remain fixed.
fn record_pattern(fields: &[Field]) -> TokenStream {
    let bindings = fields.iter().map(|field| {
        let name = &field.member;
        let pattern = field.pattern();
        quote! { #name: #pattern }
    });
    quote!({ #(#bindings,)* })
}

/// Refer directly to the member's associated constant. No generated where
/// clauses force trait resolution to expand a recursive member indefinitely.
fn metadata(fields: &[Field], nc: &Path) -> TokenStream {
    let descriptions = fields.iter().filter(|field| field.binding.is_some()).map(|field| {
        let label = field.label();
        let ty = &field.ty;
        quote_spanned! {ty.span()=> #nc::idl_metadata::FieldMetadata {
            name: #label, ty: <#ty as #nc::persistence::PersistField>::TYPE,
        }}
    });
    quote!(&[#(#descriptions,)*])
}
