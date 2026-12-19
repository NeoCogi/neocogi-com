//! One typed application/value plan for copied and owning IDL aggregates.
use super::*;
use crate::codegen::{ScalarDomain, ScalarMember, ScalarPlan, ValueCase};
use syn::parse::Parser;

/// Lowers checked integer values directly into the shared backend's scalar plan.
/// Dense names are compiler policy; the backend receives their resolved text/order.
pub(super) fn generate_scalar(graph: &Generation<'_>, declaration: &Declaration, identity: &crate::DeclarationIdentity) -> Result<String, GenerateError> {
    let (repr, domain, members) = match &declaration.kind {
        DeclarationKind::Enum(enumeration) => {
            let mut previous = -1i64;
            let members = enumeration
                .variants
                .iter()
                .map(|variant| {
                    let value = variant.discriminant.unwrap_or(previous + 1);
                    previous = value;
                    Ok(ScalarMember {
                        name: rust_ident(&variant.name)?,
                        value,
                        docs: origin_docs(&variant.docs, &variant.span),
                    })
                })
                .collect::<Result<Vec<_>, GenerateError>>()?;
            let domain = if enumeration.dense {
                let names = enumeration.names.map(|policy| match policy {
                    EnumNames::SnakeCase => enumeration
                        .variants
                        .iter()
                        .map(|variant| syn::LitStr::new(&snake_case(&variant.name), proc_macro2::Span::call_site()))
                        .collect(),
                });
                ScalarDomain::DenseEnumeration { names }
            } else {
                ScalarDomain::Enumeration
            };
            (enumeration.repr, domain, members)
        }
        DeclarationKind::BitEnum(flags) => {
            let members = flags
                .flags
                .iter()
                .map(|flag| {
                    Ok(ScalarMember {
                        name: rust_ident(&flag.name)?,
                        value: i64::try_from(flag.value).map_err(|_| GenerateError::new("resolved flag exceeds supported integer widths"))?,
                        docs: origin_docs(&flag.docs, &flag.span),
                    })
                })
                .collect::<Result<Vec<_>, GenerateError>>()?;
            (flags.repr, ScalarDomain::Flags, members)
        }
        _ => return Err(GenerateError::new("scalar emission requires a fieldless enum or flag set")),
    };
    let repr = enum_repr(repr);
    let signature = signature_literal(identity.abi_signature);
    let nc = &graph.support;
    let plan = ScalarPlan {
        name: rust_ident(&declaration.name)?,
        visibility: syn::parse_quote!(pub),
        docs: declaration_docs(graph, declaration),
        repr: syn::parse_quote!(#repr),
        members,
        domain,
        signature: quote! { #nc::NcAbiDigest::from_static(#signature) },
        persistence: graph.graph.values.definitions[&identity.qualified_name].persistence == crate::Persistence::Supported,
    };
    format_rust(crate::codegen::emit_scalar(&plan, nc))
}

/// Emits the provider's Rust alias and the resolved declaration's reflection.
/// Each closed IDL contract has its own metadata even when Rust types coincide.
pub(super) fn generate_supplied_value(
    graph: &mut Generation<'_>,
    module: &ResolvedModule,
    declaration: &Declaration,
    supplied: crate::standard::SuppliedTemplate,
) -> Result<String, GenerateError> {
    let alias = supplied_enum_alias(graph, module, declaration, supplied)?;
    let definition = metadata_definition_ident(&declaration.name)?;
    let rust_type = public_rust_path(graph, module, &declaration.name)?;
    let descriptor = value_metadata(graph, module, declaration, &rust_type, true)?;
    let nc = &graph.support;
    format_rust(quote! {
        #alias
        /// Resolved declaration of this closed IDL enum.
        #[doc(hidden)]
        #[allow(non_upper_case_globals)]
        pub static #definition: #nc::idl_metadata::TypeMetadata = #descriptor;
    })
}

/// A supplied alias binds the call lifetime for direct interface cases and
/// for a complete method result whose success is itself a borrowing enum.
/// Resolution admits this nested shape only as an inspection projection.
pub(super) fn supplied_enum_borrows(graph: &Generation<'_>, declaration: &Declaration) -> bool {
    let instance = declaration.specialization.as_ref().expect("supplied enum is specialized");
    borrowed_enum(declaration)
        || instance
            .arguments
            .iter()
            .any(|ty| matches!(ty, IdlType::Named(name) if graph.graph.resolve_declaration(name).is_some_and(|value| borrowed_enum(value.declaration))))
}

/// Names a closed core value in metadata and callable enum syntax.
/// Core owns the enum and its codecs. The alias adds no Rust type or impl.
pub(super) fn supplied_enum_alias(
    graph: &mut Generation<'_>,
    module: &ResolvedModule,
    declaration: &Declaration,
    supplied: crate::standard::SuppliedTemplate,
) -> Result<TokenStream, GenerateError> {
    let name = rust_ident(&declaration.name)?;
    let docs = declaration_docs(graph, declaration);
    let lifetime = syn::Lifetime::new("'__nc_borrow", proc_macro2::Span::call_site());
    let borrowed = supplied_enum_borrows(graph, declaration);
    let parameters = borrowed.then(|| quote! { <#lifetime> });
    let proof_parameters = borrowed.then(|| quote! { <'static> });
    // Bind the arbitrary lifetime in the proof signature. Unit cases have
    // no constructor argument from which to infer a borrow lifetime.
    let proof_input = borrowed.then(|| quote! { _: &#name #parameters });
    let alias = supplied_enum_type(graph, module, declaration, supplied, &lifetime)?;
    let witness = syn::LitByteStr::new(supplied.witness, proc_macro2::Span::call_site());
    let mismatch = format!("IDL binding mismatch for supplied template {}", supplied.name);
    let DeclarationKind::Enum(enumeration) = &declaration.kind else {
        return Err(GenerateError::new("a supplied value must be an enum"));
    };
    let mut constructors = Vec::with_capacity(enumeration.variants.len());
    for variant in &enumeration.variants {
        let case = rust_ident(&variant.name)?;
        match &variant.fields {
            VariantFields::Unit => constructors.push(quote! { let _: #name #parameters = #name::#case; }),
            VariantFields::Tuple(fields) => {
                let types = fields
                    .iter()
                    .map(|field| enum_field_type(graph, module, field, &lifetime))
                    .collect::<Result<Vec<_>, _>>()?;
                constructors.push(quote! { let _: fn(#(#types),*) -> #name #parameters = #name::#case; });
            }
            VariantFields::Named(_) => return Err(GenerateError::new("a supplied enum case must use unit or tuple payloads")),
        }
    }
    Ok(quote! {
        #docs
        pub type #name #parameters = #alias;
        const _: () = {
            ::core::assert!(::core::matches!(<#name #proof_parameters>::__NC_IDL_TEMPLATE, #witness), #mismatch);
            #[allow(dead_code)]
            fn assert_variants #parameters (#proof_input) {
                #(#constructors)*
            }
        };
    })
}

/// Applies the checked payload types to the constructor exported by the provider.
pub(super) fn supplied_enum_type(
    graph: &mut Generation<'_>,
    module: &ResolvedModule,
    declaration: &Declaration,
    supplied: crate::standard::SuppliedTemplate,
    lifetime: &syn::Lifetime,
) -> Result<TokenStream, GenerateError> {
    let instance = declaration.specialization.as_ref().expect("supplied enum is specialized");
    let arguments = instance
        .arguments
        .iter()
        .map(|argument| enum_field_type(graph, module, argument, lifetime))
        .collect::<Result<Vec<_>, _>>()?;
    supplied_enum_application(&graph.support, supplied, &arguments)
}

/// Uses the provider route for ordinary and weak-field payloads alike.
pub(super) fn supplied_enum_application(
    support: &syn::Path,
    supplied: crate::standard::SuppliedTemplate,
    arguments: &[TokenStream],
) -> Result<TokenStream, GenerateError> {
    let constructor = rust_ident(supplied.name)?;
    Ok(quote! { #support::#constructor<#(#arguments),*> })
}

/// A callable enum uses lifetime-bound interface handles for borrowed fields.
/// A projected result alias must pass that same lifetime to its success enum,
/// including in the supplied constructor and imported type equality proofs.
fn enum_field_type(graph: &mut Generation<'_>, module: &ResolvedModule, ty: &IdlType, lifetime: &syn::Lifetime) -> Result<TokenStream, GenerateError> {
    let handle = match ty {
        IdlType::Borrowed(_) => quote! { ComRef },
        IdlType::BorrowedMut(_) => quote! { ComMut },
        IdlType::Named(name) => {
            let definition = resolve(graph, module, name)?;
            let path = named_rust_type(graph, module, definition, false)?;
            let argument = borrowed_enum(definition.declaration).then(|| quote! { <#lifetime> });
            return Ok(quote! { #path #argument });
        }
        _ => return owned_type(graph, module, ty),
    };
    let (IdlType::Borrowed(target) | IdlType::BorrowedMut(target)) = ty else {
        unreachable!()
    };
    let interface = lower::object(graph, module, target)?;
    let nc = &graph.support;
    Ok(quote! { #nc::#handle<#lifetime, #interface> })
}

/// Emits the lifetime-bound Rust type and declaration for a callable borrow enum.
pub(super) fn generate_borrowed_enum(
    graph: &mut Generation<'_>,
    module: &ResolvedModule,
    declaration: &Declaration,
    identity: &crate::DeclarationIdentity,
) -> Result<String, GenerateError> {
    let DeclarationKind::Enum(enumeration) = &declaration.kind else {
        unreachable!()
    };
    let nc = graph.support.clone();
    let lifetime = syn::Lifetime::new("'__nc_borrow", proc_macro2::Span::call_site());
    let name = rust_ident(&declaration.name)?;
    let docs = declaration_docs(graph, declaration);
    let mut variants = Vec::new();
    for variant in &enumeration.variants {
        let ident = rust_ident(&variant.name)?;
        let docs = origin_docs(&variant.docs, &variant.span);
        let fields = match &variant.fields {
            VariantFields::Unit => TokenStream::new(),
            VariantFields::Tuple(types) => {
                let fields = types
                    .iter()
                    .map(|ty| enum_field_type(graph, module, ty, &lifetime))
                    .collect::<Result<Vec<_>, _>>()?;
                quote! { (#(#fields),*) }
            }
            VariantFields::Named(fields) => {
                let fields = named_fields(graph, module, fields, false)?;
                quote! { #fields }
            }
        };
        variants.push(quote! { #docs #ident #fields });
    }
    let definition = metadata_definition_ident(&declaration.name)?;
    let rust_path = public_rust_path(graph, module, &declaration.name)?;
    let metadata = value_metadata(graph, module, declaration, &rust_path, true)?;
    let signature = signature_literal(identity.abi_signature);
    let binding = identity.rust_binding;
    format_rust(quote! {
        #docs
        pub enum #name<#lifetime> { #(#variants,)* }

        #[allow(non_upper_case_globals)]
        static #definition: #nc::idl_metadata::TypeMetadata = #metadata;

        impl<#lifetime> #name<#lifetime> {
            #[doc(hidden)]
            pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [#(#binding),*];

            /// Source-level declaration, including the interface borrowed by each case.
            pub const IDL_TYPE: #nc::idl_metadata::TypeMetadata = #definition;
        }

        impl<#lifetime> #nc::ComValueType for #name<#lifetime> {
            const VALUE_SIGNATURE: #nc::NcAbiDigest = #nc::NcAbiDigest::from_static(#signature);
        }
        unsafe impl<#lifetime> #nc::idl_metadata::__NcIdlDefinition for #name<#lifetime> {
            const DEFINITION: &'static #nc::idl_metadata::TypeMetadata = &#definition;
        }
    })
}

/// Lowers a bound aggregate once into application fields and checked wire cases.
/// Copied values share C field order with their checked raw views.
pub(super) fn generate_aggregate(
    graph: &mut Generation<'_>,
    module: &ResolvedModule,
    declaration: &Declaration,
    identity: &crate::DeclarationIdentity,
) -> Result<String, GenerateError> {
    let name = rust_ident(&declaration.name)?;
    let docs = declaration_docs(graph, declaration);
    let signature = signature_literal(identity.abi_signature);
    let capabilities = &graph.graph.values.definitions[&identity.qualified_name];
    let copied = capabilities.copied;
    let repeatable = capabilities.repeatable;
    let copied_tag = match &declaration.kind {
        DeclarationKind::Enum(enumeration) if copied => Some(enum_repr_ident(enumeration.repr)),
        _ => None,
    };
    let repr = copied.then(|| match &copied_tag {
        Some(tag) => quote! { #[repr(C, #tag)] },
        None => quote! { #[repr(C)] },
    });
    let mut cases = Vec::new();
    let (data, native) = match &declaration.kind {
        DeclarationKind::Struct(record) => {
            let fields = named_fields(graph, module, &record.fields, true)?;
            let native = quote! { pub struct #name #fields };
            cases.push(ValueCase {
                variant: None,
                tag: quote! { 0 },
                fields: syn::Fields::Named(fields.clone()),
            });
            (
                syn::Data::Struct(syn::DataStruct {
                    struct_token: Default::default(),
                    fields: syn::Fields::Named(fields),
                    semi_token: None,
                }),
                native,
            )
        }
        DeclarationKind::Enum(enumeration) => {
            let mut variants = syn::punctuated::Punctuated::new();
            for (ordinal, variant) in enumeration.variants.iter().enumerate() {
                let ident = rust_ident(&variant.name)?;
                let attributes = attributes(origin_docs(&variant.docs, &variant.span))?;
                let fields = match &variant.fields {
                    VariantFields::Unit => syn::Fields::Unit,
                    VariantFields::Named(fields) => syn::Fields::Named(named_fields(graph, module, fields, false)?),
                    VariantFields::Tuple(fields) => syn::Fields::Unnamed(syn::FieldsUnnamed {
                        paren_token: Default::default(),
                        unnamed: fields
                            .iter()
                            .map(|ty| field(graph, module, None, ty, Vec::new(), false))
                            .collect::<Result<_, _>>()?,
                    }),
                };
                let tag = Literal::u32_unsuffixed(u32::try_from(ordinal).map_err(|_| GenerateError::new("enum ordinal exceeds u32"))?);
                cases.push(ValueCase {
                    variant: Some(ident.clone()),
                    tag: quote! { #tag },
                    fields: fields.clone(),
                });
                variants.push(syn::Variant {
                    attrs: attributes,
                    ident,
                    fields,
                    discriminant: None,
                });
            }
            let native = quote! { pub enum #name { #variants } };
            (
                syn::Data::Enum(syn::DataEnum {
                    enum_token: Default::default(),
                    brace_token: Default::default(),
                    variants,
                }),
                native,
            )
        }
        _ => return Err(GenerateError::new("aggregate emission requires a record or payload enum")),
    };
    let nc = &graph.support;
    let codec = if repeatable {
        crate::codegen::emit_value(
            &name,
            &syn::parse_quote!(pub),
            &cases,
            quote! { #nc::NcAbiDigest::from_static(#signature) },
            copied,
            copied_tag.as_ref(),
            nc,
        )
    } else {
        quote! {
            impl #nc::ComValueType for #name {
                const VALUE_SIGNATURE: #nc::NcAbiDigest = #nc::NcAbiDigest::from_static(#signature);
            }
        }
    };
    let derives = if copied {
        quote! { #[derive(::core::clone::Clone, ::core::marker::Copy, ::core::fmt::Debug, ::core::cmp::PartialEq)] }
    } else if repeatable {
        quote! { #[derive(::core::clone::Clone, ::core::fmt::Debug)] }
    } else {
        quote! { #[derive(::core::fmt::Debug)] }
    };
    let nominal = copied.then(|| {
        quote! {
            // SAFETY: the bound IDL declaration supplies nominal identity; the
            // checked self-contained codec supplies the physical wire contract.
            unsafe impl #nc::AbiType for #name {
                const ABI_TYPE: #nc::NcAbiType = #nc::NcAbiType::Aggregate(<Self as #nc::ComValueType>::VALUE_SIGNATURE);
            }
            // SAFETY: every copied field is self-contained and has no release protocol.
            unsafe impl #nc::AbiPlainValue for #name {}
        }
    });
    let persistence = if graph.graph.values.definitions[&identity.qualified_name].persistence == crate::Persistence::Supported {
        let decoder = match &data {
            syn::Data::Struct(record) => crate::codegen::emit_record_decoder(
                &name,
                &record.fields,
                nc,
                matches!(&declaration.kind, DeclarationKind::Struct(record) if record.persistence == crate::PersistencePolicy::Default),
            ),
            syn::Data::Enum(enumeration) => crate::codegen::emit_enum_decoder(&name, enumeration, nc),
            syn::Data::Union(_) => unreachable!("IDL has no native unions"),
        }
        .map_err(|error| GenerateError::new(error.to_string()))?;
        let serializer = crate::codegen::emit_persistent_serializer(
            syn::DeriveInput {
                attrs: Vec::new(),
                vis: syn::parse_quote!(pub),
                ident: name.clone(),
                generics: Default::default(),
                data,
            },
            nc,
        )
        .map_err(|error| GenerateError::new(error.to_string()))?;
        quote! { #decoder #serializer }
    } else {
        quote! {}
    };
    format_rust(quote! { #derives #docs #repr #native #codec #nominal #persistence })
}

/// Builds application fields directly from their bound IDL field uses.
fn named_fields(graph: &mut Generation<'_>, module: &ResolvedModule, fields: &[crate::Field], public: bool) -> Result<syn::FieldsNamed, GenerateError> {
    Ok(syn::FieldsNamed {
        brace_token: Default::default(),
        named: fields
            .iter()
            .map(|source| {
                field(
                    graph,
                    module,
                    Some(rust_ident(&source.name)?),
                    &source.ty,
                    attributes(origin_docs(&source.docs, &source.span))?,
                    public,
                )
            })
            .collect::<Result<_, _>>()?,
    })
}

/// Only Rust syntax is represented here; no field spelling is resolved again.
fn field(
    graph: &mut Generation<'_>,
    module: &ResolvedModule,
    ident: Option<Ident>,
    ty: &IdlType,
    attrs: Vec<syn::Attribute>,
    public: bool,
) -> Result<syn::Field, GenerateError> {
    Ok(syn::Field {
        attrs,
        vis: if public { syn::parse_quote!(pub) } else { syn::Visibility::Inherited },
        mutability: syn::FieldMutability::None,
        colon_token: ident.as_ref().map(|_| Default::default()),
        ident,
        ty: syn::parse2(owned_type(graph, module, ty)?).map_err(|error| GenerateError::new(error.to_string()))?,
    })
}

/// Keeps source annotations as syntax shared by native fields and source mapping.
fn attributes(tokens: TokenStream) -> Result<Vec<syn::Attribute>, GenerateError> {
    syn::Attribute::parse_outer
        .parse2(tokens)
        .map_err(|error| GenerateError::new(error.to_string()))
}

/// Maps a recursive field to application ownership; no native wire copying occurs here.
pub(super) fn owned_type(graph: &mut Generation<'_>, module: &ResolvedModule, ty: &IdlType) -> Result<TokenStream, GenerateError> {
    Ok(match ty {
        IdlType::Unit => quote! { () },
        IdlType::Scalar(value) => scalar(&graph.support, *value)?,
        IdlType::String => quote! { self::alloc::string::String },
        IdlType::ComArc(_) | IdlType::ComWeak(_) | IdlType::ComBox(_) => owned_object_type(graph, module, ty)?,
        IdlType::Named(name) => named_rust_type(graph, module, resolve(graph, module, name)?, false)?,
        IdlType::Vector(value) => {
            let value = owned_type(graph, module, value)?;
            quote! { self::alloc::vec::Vec<#value> }
        }
        IdlType::Array { element, len } => {
            let value = owned_type(graph, module, element)?;
            let len = *len as usize;
            quote! { [#value; #len] }
        }
        _ => return Err(GenerateError::new("resolved field has no owned value lowering")),
    })
}
