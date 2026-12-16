//! Saves and reads the declared fields of a concrete generated class.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Field, Index, ItemStruct, Member, Meta, Path, Result, Token, ext::IdentExt, punctuated::Punctuated, spanned::Spanned};

use super::args::ObjectPersistence;
use super::persisted::{Field as MemberField, Stream, metadata};
use super::util::PrivateNames;

/// Supplies the class descriptor, paired Rust implementation and native writer.
pub(super) struct PersistedClass {
    /// The full slot-zero table for this class and schema.
    pub(super) table: TokenStream,
    /// Static metadata and methods visible inside the generated declaration block.
    pub(super) definitions: TokenStream,
}

/// Emits persistence from a concrete Rust struct. Skipped state remains
/// available to the ordinary constructor but never affects the saved schema.
pub(super) fn lower(input: &mut ItemStruct, args: &super::ObjectArgs, nc: &Path, names: &mut PrivateNames) -> Result<PersistedClass> {
    let mut members = Vec::new();
    let mut initializers = Vec::new();
    let mut conditional_tuple_field = None;
    for (index, field) in input.fields.iter_mut().enumerate() {
        let skip = take_skip(field)?;
        for attribute in &field.attrs {
            if expands_to(&attribute.meta, "com_persist")? {
                return Err(syn::Error::new_spanned(attribute, "use an unconditional #[com_persist(skip)] annotation"));
            }
            if expands_to(&attribute.meta, "cfg")? {
                if !skip {
                    return Err(syn::Error::new_spanned(
                        attribute,
                        "conditional fields must use #[com_persist(skip)] to preserve the saved class schema",
                    ));
                }
                if field.ident.is_none() {
                    conditional_tuple_field.get_or_insert(attribute.span());
                }
            }
        }
        let ty = &field.ty;
        let init = if skip {
            quote::quote_spanned!(ty.span()=> <#ty as ::core::default::Default>::default())
        } else {
            // Removing a tuple field would shift all subsequent Rust positions.
            if let Some(span) = conditional_tuple_field {
                return Err(syn::Error::new(
                    span,
                    "conditional tuple fields must follow all saved fields. Use named fields to interleave them.",
                ));
            }
            let member = field.ident.clone().map_or_else(|| Member::Unnamed(Index::from(index)), Member::Named);
            let binding = names.binding("__nc_saved_field");
            members.push(MemberField {
                member,
                ty: quote!(#ty),
                binding: Some(binding.clone()),
            });
            quote!(#binding)
        };
        let conditions = field.attrs.iter().map(|a| cfg_condition(&a.meta)).collect::<Result<Vec<_>>>()?;
        let conditions = conditions.into_iter().flatten();
        let key = field.ident.as_ref().map(|name| quote!(#name:));
        initializers.push(quote! { #(#[cfg(#conditions)])* #key #init });
    }

    let scope = &input.ident;
    let writer = names.binding("__nc_persist_writer");
    let reader = names.binding("__nc_persist_reader");
    let definition = names.fresh("__NcPersistedClassDefinition");
    let root_member = names.fresh("__NC_PERSISTED_ROOT");
    let root = quote! { <#scope as #definition>::#root_member };
    let size = names.fresh("__nc_persist_schema_size");
    let schema = names.fresh("__nc_persist_schema_bytes");
    let id = names.fresh("__nc_persist_type_id");
    let records = metadata(&members, nc);
    let inline = names.fresh("__NC_INLINE_DEFINITION");
    let (name, explicit, record) = match &args.persist {
        ObjectPersistence::Named(name) => (quote!(#name), true, quote!(record)),
        ObjectPersistence::Implicit => {
            let name = scope.unraw().to_string();
            (quote!(::core::concat!(::core::module_path!(), "::", #name)), false, quote!(rust_record))
        }
        ObjectPersistence::Disabled => unreachable!("ordinary classes bypass persistence generation"),
    };
    let construct = match &input.fields {
        syn::Fields::Unit => quote!(Self),
        syn::Fields::Named(_) => quote!(Self { #(#initializers,)* }),
        syn::Fields::Unnamed(_) => quote!(Self(#(#initializers,)*)),
    };
    let (write, read_fields) = Stream { nc, writer: &writer, reader: &reader }.record_fields(&members, false);
    let read = if let Some(hook) = &args.after_deserialize {
        let value = names.binding("__nc_restored_value");
        let callback = names.binding("__nc_rebuild");
        quote! {
            let mut #value = #construct;
            let #callback: fn(&mut Self) -> ::core::result::Result<(), #nc::NcStatus> = #hook;
            #callback(&mut #value)?;
            ::core::result::Result::Ok(#value)
        }
    } else {
        quote! { ::core::result::Result::Ok(#construct) }
    };
    Ok(PersistedClass {
        table: quote! {
            &#nc::NcObjectUnknownVTable {
                unknown: #nc::IUnknownVTable { interface_id: &<#nc::IUnknown as #nc::ComInterface>::INTERFACE_ID },
                type_id: #id.guid,
                schema: #schema.as_ptr(),
                schema_len: #size,
            }
        },
        definitions: quote! {
            // A private trait gives field types their ordinary Self scope
            // without occupying an application-owned inherent member name.
            trait #definition {
                const #root_member: #nc::persistence::schema::ClassSchema;
            }
            impl #definition for #scope {
                const #root_member: #nc::persistence::schema::ClassSchema = #nc::persistence::schema::ClassSchema::#record(#name, #records);
            }

            // The bounded schema may require more steps than rustc's default
            // long const evaluation threshold, particularly on Rust 1.85.
            #[allow(long_running_const_eval, non_upper_case_globals)]
            const #size: ::core::primitive::usize = #nc::persistence::schema::schema_len(#root);
            #[allow(long_running_const_eval, non_upper_case_globals)]
            static #schema: [::core::primitive::u8; #size] = #nc::persistence::schema::encode_schema(#root);
            #[allow(long_running_const_eval, non_upper_case_globals)]
            const #id: #nc::TypeId = #nc::persistence::schema::saved_type_id(#root.nominal, &#schema);

            // A bare Rust field has no COM owner. Its inline definition shares
            // the root's fields and can be referenced through Vec<Self>.
            #[allow(non_upper_case_globals)]
            static #inline: #nc::idl_metadata::RustDefinition = #nc::idl_metadata::RustDefinition {
                shape: #nc::idl_metadata::TypeShape::Struct(#root.fields),
            };

            impl #nc::persistence::Persisted for #scope {
                // SAFETY: this permanent immutable definition and its nested
                // links live in the binary that generated them.
                const TYPE: #nc::idl_metadata::ValueType = #nc::idl_metadata::ValueType::RustNamed(unsafe {
                    #nc::idl_metadata::RustNamed::from_static(#nc::persistence::schema::rust_value_id(#name, #explicit), &raw const #inline)
                });

                fn write(&self, #writer: &mut #nc::persistence::ObjectWriter<'_>) -> ::core::result::Result<(), #nc::NcStatus> {
                    #write
                }

                fn read(#reader: &mut #nc::persistence::ObjectReader<'_>) -> ::core::result::Result<Self, #nc::NcStatus> {
                    #read_fields
                    #read
                }
            }

            impl #nc::persistence::IPersistable for #scope {
                fn write(&self, #writer: #nc::ComMut<'_, #nc::persistence::IObjectWriterAbi>) -> #nc::ComResult<(), #nc::NcStatus> {
                    #nc::ComResult::from_fn(|| {
                        if const { #nc::persistence::schema::has_rust_values(#root.fields) } {
                            #nc::persistence::schema::check_suppliers(#root.fields)?;
                        }
                        <Self as #nc::persistence::Persisted>::write(self, &mut #nc::persistence::ObjectWriter::new(#writer))
                    })
                }
            }
        },
    })
}

/// Copy only the effective field-presence predicate into a generated
/// initializer. Other attributes in a nested cfg_attr belong to the field.
fn cfg_condition(meta: &Meta) -> Result<Option<TokenStream>> {
    if let Meta::List(list) = meta {
        if list.path.is_ident("cfg") {
            return Ok(Some(list.tokens.clone()));
        }
        if list.path.is_ident("cfg_attr") {
            let args = list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?;
            if let Some(test) = args.first() {
                let nested = args.iter().skip(1).map(cfg_condition).collect::<Result<Vec<_>>>()?;
                let nested = nested.into_iter().flatten().collect::<Vec<_>>();
                if !nested.is_empty() {
                    return Ok(Some(quote!(any(not(#test), all(#(#nested),*)))));
                }
            }
        }
    }
    Ok(None)
}

/// Finds an annotation that directly or conditionally changes the saved fields.
fn expands_to(attribute: &Meta, target: &str) -> Result<bool> {
    if attribute.path().is_ident(target) {
        return Ok(true);
    }
    if let Meta::List(conditional) = attribute {
        if conditional.path.is_ident("cfg_attr") {
            let alternatives = conditional.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?;
            for alternative in alternatives.iter().skip(1) {
                if expands_to(alternative, target)? {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}

/// Removes the macro-only annotation so Rust sees an ordinary field declaration.
pub(super) fn take_skip(field: &mut Field) -> Result<bool> {
    let mut skip = false;
    let mut attrs = Vec::with_capacity(field.attrs.len());
    for attr in field.attrs.drain(..) {
        if !attr.path().is_ident("com_persist") {
            attrs.push(attr);
            continue;
        }
        let option = attr.parse_args::<syn::Ident>()?;
        if option != "skip" || skip {
            return Err(syn::Error::new_spanned(option, "expected one #[com_persist(skip)] annotation"));
        }
        skip = true;
    }
    field.attrs = attrs;
    Ok(skip)
}
