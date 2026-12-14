//! Saves and reads the declared fields of a concrete generated class.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Field, Index, ItemStruct, LitStr, Member, Meta, Path, Result, Token, ext::IdentExt, punctuated::Punctuated, spanned::Spanned};

use super::util::PrivateNames;

/// Supplies the class's saved descriptor and the ordinary Rust field helpers.
pub(super) struct PersistedClass {
    /// The full slot-zero table for this class and schema.
    pub(super) table: TokenStream,
    /// Static metadata and methods visible inside the generated declaration block.
    pub(super) definitions: TokenStream,
}

/// Emits persistence from a concrete Rust struct. Skipped state remains
/// available to the ordinary constructor but never affects the saved schema.
pub(super) fn lower(input: &mut ItemStruct, stable_name: Option<&LitStr>, nc: &Path, names: &mut PrivateNames) -> Result<PersistedClass> {
    let mut members = Vec::new();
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
        if skip {
            continue;
        }
        // Removing a tuple field would move every subsequent Rust position.
        // A saved position must identify the same field in each build.
        if let Some(span) = conditional_tuple_field {
            return Err(syn::Error::new(
                span,
                "conditional tuple fields must follow all saved fields. Use named fields to interleave them.",
            ));
        }
        let (member, name) = match &field.ident {
            Some(ident) => (Member::Named(ident.clone()), ident.unraw().to_string()),
            None => (Member::Unnamed(Index::from(index)), index.to_string()),
        };
        members.push((member, name, &field.ty));
    }

    let scope = &input.ident;
    let count = members.len();
    let writer = names.binding("__nc_persist_writer");
    let reader = names.binding("__nc_persist_reader");
    let definition = names.fresh("__NcPersistedClassDefinition");
    let root_member = names.fresh("__NC_PERSISTED_ROOT");
    let root = quote! { <#scope as #definition>::#root_member };
    let size = names.fresh("__nc_persist_schema_size");
    let schema = names.fresh("__nc_persist_schema_bytes");
    let id = names.fresh("__nc_persist_type_id");
    let types = members.iter().map(|(_, _, ty)| ty);
    let metadata = members.iter().map(|(_, name, ty)| {
        quote! { #nc::idl_metadata::FieldMetadata { name: #name, ty: <#ty as #nc::persistence::PersistField>::TYPE } }
    });
    let records = quote! { &[#(#metadata,)*] };
    let class = if let Some(name) = stable_name {
        quote! { #nc::persistence::schema::ClassSchema::record(#name, #records) }
    } else {
        let name = scope.unraw().to_string();
        quote! {
            #nc::persistence::schema::ClassSchema::rust_record(
                ::core::concat!(::core::module_path!(), "::", #name),
                #records,
            )
        }
    };
    let reads = members.iter().map(|(_, name, ty)| {
        quote! { #reader.required(#name, <#ty as #nc::persistence::PersistField>::read_field)? }
    });
    let writes = members.iter().map(|(member, name, ty)| {
        quote! { #writer.field(#name, |#writer| <#ty as #nc::persistence::PersistField>::write_field(&self.#member, #writer))?; }
    });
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
                const #root_member: #nc::persistence::schema::ClassSchema = #class;
            }

            // The bounded schema may require more steps than rustc's default
            // long const evaluation threshold, particularly on Rust 1.85.
            #[allow(long_running_const_eval, non_upper_case_globals)]
            const #size: ::core::primitive::usize = #nc::persistence::schema::schema_len(#root);
            #[allow(long_running_const_eval, non_upper_case_globals)]
            static #schema: [::core::primitive::u8; #size] = #nc::persistence::schema::encode_schema(#root);
            #[allow(long_running_const_eval, non_upper_case_globals)]
            const #id: #nc::TypeId = #nc::persistence::schema::saved_type_id(#root.nominal, &#schema);

            impl #nc::persistence::IPersistable for #scope {
                fn write(&self, #writer: #nc::ComMut<'_, #nc::persistence::IObjectWriterAbi>) -> ::core::result::Result<(), #nc::NcStatus> {
                    let mut #writer = #nc::persistence::ObjectWriter::new(#writer);
                    #writer.object(#count, |#writer| {
                        #(#writes)*
                        ::core::result::Result::Ok(())
                    })
                }
            }

            impl #scope {
                /// Reads every saved field before the caller constructs this class.
                fn read_fields(#reader: &mut #nc::persistence::ObjectReader<'_>) -> ::core::result::Result<(#(#types,)*), #nc::NcStatus> {
                    #reader.record(#count, |#reader| ::core::result::Result::Ok((#(#reads,)*)))
                }
            }
        },
    })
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
fn take_skip(field: &mut Field) -> Result<bool> {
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
