//! Generates direct typed construction through COM deserializer sessions.
//!
//! Record fields are selected by their authored names. A positional implementation
//! supplies them in order; a named implementation can look them up independently.
//! Enums probe names and ordinals before acquiring their concrete payload.

use proc_macro2::TokenStream;
use quote::quote;
use syn::ext::IdentExt;
use syn::{Attribute, Data, DeriveInput, Fields, Ident, Path, Result};

use crate::codegen::util::{PrivateNames, push_error, validate_no_generics};

/// Expands a local value's format-neutral constructor; live ABI layout is handled separately.
pub fn expand_derive(input: DeriveInput) -> Result<TokenStream> {
    validate_no_generics(&input.generics, "ComDeserialize derives")?;
    let default = parse_record_default(&input)?;
    let nc = super::sdk_crate_path(None);
    match &input.data {
        Data::Struct(record) => expand_struct(&input.ident, &record.fields, &nc, default),
        Data::Enum(enumeration) => expand_enum(&input.ident, enumeration, &nc),
        Data::Union(data) => Err(syn::Error::new_spanned(
            data.union_token,
            "ComDeserialize cannot derive safe construction for a union",
        )),
    }
}

/// Keeps decoder bindings private while actual destinations determine field types.
/// Native type syntax is never copied into this generated implementation scope.
fn implementation(ident: &Ident, nc: &Path, reader: &Ident, names: &PrivateNames, body: TokenStream) -> TokenStream {
    let binding_imports = names.binding_imports();
    quote! {
        const _: () = {
        #binding_imports
        impl #nc::ComDeserialize for #ident {
            /// Acquires this value's declared fields through the selected COM format.
            fn com_deserialize(#reader: &mut #nc::serialization::Deserializer<'_>) -> ::core::result::Result<Self, #nc::NcStatus> {
                #body
            }
        }
        };
    }
}

/// Generates ordered construction for native derives and compiler-selected IDL fields.
/// Both callers admit the default policy only for records with named fields.
pub fn expand_struct(ident: &Ident, fields: &Fields, nc: &Path, default: bool) -> Result<TokenStream> {
    let mut names = PrivateNames::new(quote! { #ident #fields #nc });
    let reader = names.binding("__nc_reader");
    let field_reader = names.binding("__nc_fields");
    let value = names.binding("__nc_value");
    let field_value = names.binding("__nc_field");
    let count = fields.len();
    let body = match fields {
        Fields::Named(_) if default => {
            let assignments = fields.iter().map(|field| {
                let member = field.ident.as_ref().expect("named field");
                let field_name = member.unraw().to_string();
                quote! {
                    if let ::core::option::Option::Some(#field_value) = #field_reader.read_field(#field_name)? {
                        #value.#member = #field_value;
                    }
                }
            });
            quote! {
                #reader.record(#count, |#field_reader| {
                    // The persistence policy requires the trait's defaults,
                    // independently of any same-named inherent application method.
                    let mut #value = <Self as ::core::default::Default>::default();
                    #(#assignments)*
                    ::core::result::Result::Ok(#value)
                })
            }
        }
        Fields::Named(_) => {
            let construct = construction(fields, quote!(Self), &field_reader);
            quote! { #reader.record(#count, |#field_reader| ::core::result::Result::Ok(#construct)) }
        }
        Fields::Unnamed(_) => {
            let construct = construction(fields, quote!(Self), &field_reader);
            quote! { #reader.sequence(|#field_reader| ::core::result::Result::Ok(#construct)) }
        }
        Fields::Unit => return Err(syn::Error::new_spanned(ident, "ComDeserialize requires a named or tuple struct")),
    };
    Ok(implementation(ident, nc, &reader, &names, body))
}

/// Builds fields directly in their destination; previously acquired fields drop on failure.
/// Authored member names occur only as member labels, never generated local bindings.
fn construction(fields: &Fields, destination: TokenStream, field_reader: &Ident) -> TokenStream {
    let missing = match fields {
        Fields::Named(_) => "missing field",
        _ => "invalid sequence length",
    };
    let values = fields.iter().map(|field| {
        let read = match &field.ident {
            Some(member) => {
                let field_name = member.unraw().to_string();
                quote! { #field_reader.read_field(#field_name)?.ok_or_else(|| #field_reader.error(#missing))? }
            }
            None => quote! { #field_reader.read_next()?.ok_or_else(|| #field_reader.error(#missing))? },
        };
        match &field.ident {
            Some(member) => quote! { #member: #read },
            None => read,
        }
    });
    match fields {
        Fields::Named(_) => quote! { #destination { #(#values),* } },
        Fields::Unnamed(_) => quote! { #destination(#(#values),*) },
        Fields::Unit => destination,
    }
}

/// Generates one ordinal switch for unit, newtype, tuple and record cases.
/// Aggregate payloads enter one additional value scope, preserving NCB budgets;
/// newtypes read one child, and unit variants have no payload value at all.
pub fn expand_enum(ident: &Ident, data: &syn::DataEnum, nc: &Path) -> Result<TokenStream> {
    let variants = &data.variants;
    let mut names = PrivateNames::new(quote! { #ident #variants #nc });
    let reader = names.binding("__nc_reader");
    let field_reader = names.binding("__nc_fields");
    let variant_cases = data.variants.iter().map(|variant| {
        let name = variant.ident.unraw().to_string();
        let has_payload = !matches!(variant.fields, Fields::Unit);
        quote! { (#name, #has_payload) }
    });
    let arms = data
        .variants
        .iter()
        .enumerate()
        .map(|(index, variant)| {
            let index = index as u32;
            let name = &variant.ident;
            let fields = &variant.fields;
            let count = fields.len();
            let construct = construction(fields, quote!(Self::#name), &field_reader);
            let body = match fields {
                Fields::Unit => quote! { ::core::result::Result::Ok(Self::#name) },
                Fields::Unnamed(fields) if fields.unnamed.len() == 1 => {
                    quote! { ::core::result::Result::Ok(Self::#name(#reader.read()?)) }
                }
                Fields::Unnamed(_) => quote! {
                    #reader.value(|#reader| #reader.sequence(|#field_reader| ::core::result::Result::Ok(#construct)))
                },
                Fields::Named(_) => quote! {
                    #reader.value(|#reader| #reader.record(#count, |#field_reader| ::core::result::Result::Ok(#construct)))
                },
            };
            quote! { #index => { #body } }
        })
        .collect::<Vec<_>>();
    Ok(implementation(
        ident,
        nc,
        &reader,
        &names,
        quote! {
            match #reader.variant(&[#(#variant_cases),*])? {
                #(#arms,)*
                _ => ::core::result::Result::Err(#reader.error("unknown enum variant")),
            }
        },
    ))
}

/// Select the same helper as rustc, including its raw identifier spelling.
fn deserialize_attributes(attrs: &[Attribute]) -> impl Iterator<Item = &Attribute> {
    attrs
        .iter()
        .filter(|attr| attr.path().get_ident().is_some_and(|name| name.unraw() == "com_deserialize"))
}

/// Both derives register the same helper, so each must validate the whole declaration.
/// Only the decoder uses the resulting missing-field policy.
pub(super) fn parse_record_default(input: &DeriveInput) -> Result<bool> {
    let mut default = false;
    let mut errors = None;
    for attr in deserialize_attributes(&input.attrs) {
        // An empty list succeeds in syn without ever calling the option parser.
        if matches!(&attr.meta, syn::Meta::List(list) if list.tokens.is_empty()) {
            push_error(
                &mut errors,
                syn::Error::new_spanned(attr, "expected `#[com_deserialize(default)]` on a struct with named fields"),
            );
            continue;
        }
        if let Err(error) = attr.parse_nested_meta(|meta| {
            if !meta.path.is_ident("default") {
                return Err(meta.error("expected default; field names and variant cases follow their declarations"));
            }
            if !matches!(&input.data, Data::Struct(record) if matches!(record.fields, Fields::Named(_))) {
                return Err(meta.error("default requires a struct with named fields"));
            }
            if default {
                return Err(meta.error("duplicate default"));
            }
            default = true;
            Ok(())
        }) {
            push_error(&mut errors, error);
        }
    }

    // Inspect only members of this declaration. A field's type can contain
    // independent declarations with their own derive attributes.
    let mut reject_nested = |attrs: &[Attribute]| {
        for attr in deserialize_attributes(attrs) {
            push_error(
                &mut errors,
                syn::Error::new_spanned(attr, "only `#[com_deserialize(default)]` on a struct with named fields is supported"),
            );
        }
    };
    match &input.data {
        Data::Struct(record) => {
            for field in &record.fields {
                reject_nested(&field.attrs);
            }
        }
        Data::Enum(data) => {
            for variant in &data.variants {
                reject_nested(&variant.attrs);
                for field in &variant.fields {
                    reject_nested(&field.attrs);
                }
            }
        }
        Data::Union(data) => {
            for field in &data.fields.named {
                reject_nested(&field.attrs);
            }
        }
    }
    match errors {
        Some(errors) => Err(errors),
        None => Ok(default),
    }
}
