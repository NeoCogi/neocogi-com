//! Typed method plans selected from resolved IDL ownership, never reparsed Rust types.
use super::*;
use quote::format_ident;
use crate::{
    Parameter,
    model::{OwnerBorrowKind, ParameterPassing, ReturnPassing},
};
use crate::codegen::model::{AbiArg, AbiArgKind, AbiMethod, AbiReceiver, AbiReturn, AbiReturnKind, InterfaceBorrow, OwnerReturnKind};
use syn::parse::Parser;

/// Lowers source methods once; traits, wrappers, thunks and metadata share this plan.
pub(super) fn methods(graph: &mut Generation<'_>, module: &ResolvedModule, methods: &[Method]) -> Result<Vec<AbiMethod>, GenerateError> {
    methods
        .iter()
        .map(|method| {
            let docs = syn::Attribute::parse_outer
                .parse2(origin_docs(&method.docs, &method.span))
                .map_err(syntax_error)?;
            Ok(AbiMethod {
                ident: rust_ident(&method.name)?,
                doc_attrs: docs,
                receiver: match method.receiver {
                    Receiver::Shared => AbiReceiver::Shared,
                    Receiver::Mutable => AbiReceiver::Mutable,
                },
                args: method
                    .parameters
                    .iter()
                    .map(|parameter| argument(graph, module, parameter))
                    .collect::<Result<_, _>>()?,
                ok: result(graph, module, method)?,
            })
        })
        .collect()
}

/// Parses emitted Rust syntax only; all semantic selection has already used IDL nodes.
fn rust_type(tokens: TokenStream) -> Result<syn::Type, GenerateError> {
    syn::parse2(tokens).map_err(syntax_error)
}

/// Reports an emitter bug without reclassifying it as an authored language error.
fn syntax_error(error: syn::Error) -> GenerateError {
    GenerateError::new(format!("invalid emitted Rust type: {error}"))
}

/// Selects the exact interface marker for a resolved interface slot.
pub(super) fn object(graph: &mut Generation<'_>, module: &ResolvedModule, target: &IdlType) -> Result<syn::Type, GenerateError> {
    let IdlType::Named(name) = target else {
        return Err(GenerateError::new("resolved object target is not named"));
    };
    let nc = &graph.support;
    if let Some(abi) = builtin_object_type(nc, name) {
        return rust_type(abi);
    }
    let resolved = resolve(graph, module, name)?;
    if !matches!(&resolved.declaration.kind, DeclarationKind::Interface(_)) {
        return Err(GenerateError::new("resolved object target is a value"));
    }
    rust_type(named_rust_type(graph, module, resolved, true)?)
}

/// Builds a bounded readable/writable element plan without inspecting Rust wrappers.
fn buffer(element_ty: syn::Type, output: bool, nc: &syn::Path) -> (syn::Type, syn::Type, AbiArgKind) {
    if output {
        (
            syn::parse_quote!(#nc::NcOutputWriter<'_, #element_ty>),
            syn::parse_quote!(*mut <#element_ty as #nc::ComValue>::AbiRepr),
            AbiArgKind::OutputBuffer { element_ty: Box::new(element_ty) },
        )
    } else {
        (
            syn::parse_quote!(#nc::NcCopyFromBufferOffset<'_, #element_ty>),
            syn::parse_quote!(*const <#element_ty as #nc::ComValue>::AbiRepr),
            AbiArgKind::CopyFromBufferOffset { element_ty: Box::new(element_ty) },
        )
    }
}

/// Derives the native descriptor from the bound declaration. An alias may
/// have multiple nominal declarations even when its Rust type is identical.
fn value_abi(
    graph: &Generation<'_>,
    module: &ResolvedModule,
    ty: &IdlType,
    borrowed: bool,
) -> Result<TokenStream, GenerateError> {
    let nc = &graph.support;
    Ok(match ty {
        IdlType::Unit => quote! { #nc::__nc_abi_type::<()>() },
        IdlType::Scalar(value) => {
            let ty = scalar(nc, *value)?;
            quote! { #nc::__nc_abi_type::<#ty>() }
        }
        IdlType::Named(name) => {
            let value = resolve(graph, module, name)?;
            let repr = match &value.declaration.kind {
                DeclarationKind::Enum(enumeration) if !enumeration.has_payload() && !borrowed => Some(enumeration.repr),
                DeclarationKind::BitEnum(flags) if !borrowed => Some(flags.repr),
                _ => None,
            };
            if let Some(repr) = repr {
                let ty = enum_repr(repr);
                quote! { #nc::__nc_abi_type::<#ty>() }
            } else {
                let signature = signature_literal(value.identity.abi_signature);
                quote! { #nc::NcAbiType::Aggregate(#nc::NcAbiDigest::from_static(#signature)) }
            }
        }
        IdlType::Array { element, len } if !borrowed => {
            let element = value_abi(graph, module, element, false)?;
            let len = *len as usize;
            quote! { #nc::NcAbiType::Aggregate(#nc::NcAbiDigest::from_static(&const {
                #nc::__nc_abi_array_signature(#element, #len)
            })) }
        }
        _ => return Err(GenerateError::new("resolved method type has no checked value descriptor")),
    })
}

/// Ownership alternatives are exhaustive over the validated IDL input grammar.
fn argument(graph: &mut Generation<'_>, module: &ResolvedModule, parameter: &Parameter) -> Result<AbiArg, GenerateError> {
    let ty = parameter.payload();
    let passing = parameter
        .passing()
        .ok_or_else(|| GenerateError::new("input slot lacks its resolved passing rule"))?;
    let nc = &graph.support;
    let value_abi = match passing {
        ParameterPassing::Copied | ParameterPassing::TaggedBorrow | ParameterPassing::InputBuffer | ParameterPassing::OutputBuffer => Some(value_abi(graph, module, ty, false)?),
        ParameterPassing::BorrowedText => Some(quote! { #nc::NcAbiType::U8 }),
        ParameterPassing::BorrowedValue => Some(value_abi(graph, module, ty, true)?),
        _ => None,
    };
    let (rust_ty, abi_ty, kind) = match passing {
        ParameterPassing::Copied => {
            let ty = rust_type(value_type(graph, module, ty)?)?;
            let nc = &graph.support;
            (ty.clone(), syn::parse_quote!(<#ty as #nc::ComValue>::AbiRepr), AbiArgKind::Plain)
        }
        ParameterPassing::TaggedBorrow => {
            let (rust_ty, abi_ty, wire) = tagged_enum(graph, module, ty)?;
            (rust_ty, abi_ty, AbiArgKind::TaggedBorrow { wire })
        }
        ParameterPassing::InputBuffer => buffer(rust_type(value_type(graph, module, ty)?)?, false, &graph.support),
        ParameterPassing::OutputBuffer => buffer(rust_type(value_type(graph, module, ty)?)?, true, &graph.support),
        ParameterPassing::BorrowedText => buffer(syn::parse_quote!(::core::primitive::u8), false, &graph.support),
        ParameterPassing::BorrowedValue => {
            let value_ty = rust_type(value_type(graph, module, ty)?)?;
            let nc = &graph.support;
            (
                syn::parse_quote!(#nc::NcValueRef<'_, #value_ty>),
                syn::parse_quote!(*const <#value_ty as #nc::ComValue>::AbiRepr),
                AbiArgKind::BorrowedValue { value_ty: Box::new(value_ty) },
            )
        }
        ParameterPassing::SharedBorrow | ParameterPassing::MutableBorrow => {
            let interface = object(graph, module, ty)?;
            let nc = &graph.support;

            let (access, rust_ty) = match passing {
                ParameterPassing::SharedBorrow => (InterfaceBorrow::Shared, quote! { #nc::ComRef<'_, #interface> }),
                ParameterPassing::MutableBorrow => (InterfaceBorrow::Mutable, quote! { #nc::ComMut<'_, #interface> }),
                _ => unreachable!("filtered interface borrows"),
            };
            let abi_ty = syn::parse_quote!(#nc::ComRaw<#interface>);
            (
                rust_type(rust_ty)?,
                abi_ty,
                AbiArgKind::ComRef {
                    interface_ty: Box::new(interface),
                    access,
                },
            )
        }
        ParameterPassing::OwnerBorrow(source) => {
            let interface = object(graph, module, ty)?;
            let nc = &graph.support;
            let wrapper = format_ident!("{}", source.wrapper());
            let abi = match source {
                OwnerBorrowKind::Shared => syn::parse_quote!(#nc::NcRawSharedBorrow<#interface>),
                OwnerBorrowKind::Weak => syn::parse_quote!(#nc::NcSharedWeakRaw),
                OwnerBorrowKind::Boxed => syn::parse_quote!(#nc::NcRawBoxedBorrow<#interface>),
            };
            (
                syn::parse_quote!(#nc::#wrapper<'_, #interface>),
                abi,
                AbiArgKind::OwnerBorrow {
                    source,
                    interface_ty: Box::new(interface),
                },
            )
        }
        ParameterPassing::ConsumingBox => {
            let interface = object(graph, module, ty)?;
            let nc = &graph.support;
            (
                rust_type(quote! { #nc::ComBox<#interface> })?,
                syn::parse_quote!(#nc::ComBox<#interface>),
                AbiArgKind::ComBox { interface_ty: Box::new(interface) },
            )
        }
    };
    let ident = rust_ident(&parameter.name)?;
    // The backend assigns collision-free positional bindings before emission.
    Ok(AbiArg {
        binding: ident.clone(),
        ident,
        rust_ty,
        abi_ty,
        kind,
        value_abi,
    })
}

/// Uses the bound return slot to emit exactly one transfer or borrow contract.
fn result(graph: &mut Generation<'_>, module: &ResolvedModule, method: &Method) -> Result<AbiReturn, GenerateError> {
    let ty = method.return_payload();
    let passing = method
        .return_passing()
        .ok_or_else(|| GenerateError::new("result slot lacks its resolved passing rule"))?;
    let owner = match passing {
        ReturnPassing::Unit => {
            return Ok(AbiReturn {
                rust_ty: syn::parse_quote!(()),
                abi_ty: syn::parse_quote!(()),
                kind: AbiReturnKind::Void,
                value_abi: None,
            });
        }
        ReturnPassing::Copied => {
            let value_abi = value_abi(graph, module, ty, false)?;
            let ty = rust_type(value_type(graph, module, ty)?)?;
            let nc = &graph.support;
            return Ok(AbiReturn {
                rust_ty: ty.clone(),
                abi_ty: syn::parse_quote!(<#ty as #nc::ComValue>::AbiRepr),
                kind: AbiReturnKind::Plain,
                value_abi: Some(value_abi),
            });
        }
        ReturnPassing::TaggedSharedOwner | ReturnPassing::TaggedBorrow { .. } => {
            let (rust_ty, abi_ty, wire) = tagged_enum(graph, module, ty)?;
            let kind = match passing {
                ReturnPassing::TaggedBorrow { mutable, scoped: true } => AbiReturnKind::ScopedBorrow { wire, mutable },
                ReturnPassing::TaggedBorrow { mutable, scoped: false } => AbiReturnKind::TaggedBorrow { wire, mutable },
                _ => AbiReturnKind::TaggedSharedOwner { wire },
            };
            let value_abi = Some(value_abi(graph, module, ty, false)?);
            return Ok(AbiReturn { rust_ty, abi_ty, kind, value_abi });
        }
        ReturnPassing::SharedOwner => OwnerReturnKind::Arc,
        ReturnPassing::BoxOwner => OwnerReturnKind::Box,
        ReturnPassing::SharedObserver => OwnerReturnKind::Weak,
        ReturnPassing::BorrowedResult { mutable } => {
            let interface_ty = object(graph, module, ty)?;
            let nc = &graph.support;

            let wrapper = if mutable {
                quote! { ComMut }
            } else {
                quote! { ComRef }
            };
            let rust_ty = quote! { #nc::#wrapper<'_, #interface_ty> };
            let abi_ty = syn::parse_quote!(#nc::ComRaw<#interface_ty>);
            let kind = AbiReturnKind::BorrowedResult { interface_ty: Box::new(interface_ty), mutable };
            return Ok(AbiReturn {
                rust_ty: rust_type(rust_ty)?,
                abi_ty,
                kind,
                value_abi: None,
            });
        }
    };
    let interface = object(graph, module, ty)?;
    let nc = &graph.support;
    let wrapper = match owner {
        OwnerReturnKind::Arc => quote! { ComArc },
        OwnerReturnKind::Box => quote! { ComBox },
        OwnerReturnKind::Weak => quote! { ComWeak },
    };
    let rust_ty = rust_type(quote! { #nc::#wrapper<#interface> })?;
    let abi_ty = rust_ty.clone();
    Ok(AbiReturn {
        rust_ty,
        abi_ty,
        value_abi: None,
        kind: AbiReturnKind::Owned {
            owner,
            interface_ty: Box::new(interface),
        },
    })
}

/// Emits a tagged C record from the same cases as the Rust enum.
fn tagged_enum(
    graph: &mut Generation<'_>,
    module: &ResolvedModule,
    ty: &IdlType,
) -> Result<(syn::Type, syn::Type, TokenStream), GenerateError> {
    let IdlType::Named(name) = ty else { unreachable!("tagged callable type has an enum declaration") };
    let definition = resolve(graph, module, name)?;
    let DeclarationKind::Enum(enumeration) = &definition.declaration.kind else { unreachable!("tagged callable type is an enum") };
    let enum_path = value_type(graph, module, ty)?;
    let borrowed = borrowed_enum(definition.declaration);
    let generic = borrowed.then(|| quote! { <'__nc_borrow> });
    let argument = borrowed.then(|| quote! { <'_> });
    let id = definition.identity.id;
    let wire_name = format_ident!("{}0_{}_wire", crate::metadata_names::DEFINITION_PREFIX, id.to_string().replace('-', ""));
    let abi_ty = syn::parse_quote!(self::#wire_name);
    let rust_slot = rust_type(quote! { #enum_path #argument })?;
    if !graph.enum_call_wires.insert(id.to_uuid_bytes()) {
        return Ok((rust_slot, abi_ty, TokenStream::new()));
    }
    let union_name = format_ident!("{wire_name}_union");
    let nc = graph.support.clone();
    let mut cases = Vec::new();
    let mut members = Vec::new();
    let mut encode = Vec::new();
    let mut decode = Vec::new();
    let mut has_copied_fields = false;
    for (index, variant) in enumeration.variants.iter().enumerate() {
        let tag = Literal::i64_unsuffixed(index as i64);
        let case_name = format_ident!("{wire_name}_case_{index}");
        let member = format_ident!("case_{index}");
        let variant_name = rust_ident(&variant.name)?;
        let constructor = quote! { #enum_path::#variant_name };
        let mut raw_fields = Vec::new();
        let mut raw_values = Vec::new();
        let mut bindings = Vec::new();
        let mut field_names = Vec::new();
        let mut decoded = Vec::new();
        let fields: Vec<_> = match &variant.fields {
            VariantFields::Unit => Vec::new(),
            VariantFields::Tuple(types) => types.iter().enumerate().map(|(i, ty)| (format_ident!("field_{i}"), ty)).collect(),
            VariantFields::Named(fields) => fields.iter().map(|field| Ok((rust_ident(&field.name)?, &field.ty))).collect::<Result<_, GenerateError>>()?,
        };
        for (position, (field, ty)) in fields.iter().enumerate() {
            let binding = format_ident!("__nc_value_{position}");
            let (physical, encode, decode) = if let IdlType::ComArc(target) = ty {
                let interface = object(graph, module, target)?;
                (
                    quote! { #nc::NcRawSharedOwner<#interface> },
                    quote! { #binding.into_raw() },
                    quote! {
                        // SAFETY: this tag supplies one live shared transfer.
                        unsafe { #nc::ComArc::<#interface>::try_from_raw(__nc_payload.#field) }?
                    },
                )
            } else if let IdlType::Borrowed(target) | IdlType::BorrowedMut(target) = ty {
                let interface = object(graph, module, target)?;
                let handle = if matches!(ty, IdlType::BorrowedMut(_)) { quote! { ComMut } } else { quote! { ComRef } };
                (
                    quote! { #nc::ComRaw<#interface> },
                    quote! { #binding.as_raw() },
                    quote! {
                        // SAFETY: the active case supplies a live borrow for the declared lifetime.
                        unsafe { #nc::#handle::<#interface>::try_from_raw(__nc_payload.#field) }?
                    },
                )
            } else {
                has_copied_fields = true;
                let ty = value_type(graph, module, ty)?;
                (
                    quote! { <#ty as #nc::ComValue>::AbiRepr },
                    quote! { Self::__nc_encode_copied(&#binding, __nc_budget)? },
                    quote! {
                        // SAFETY: the validated tag selects this initialized copied field.
                        unsafe { <#ty as #nc::ComValue>::decode_value(&__nc_payload.#field, __nc_budget) }?
                    },
                )
            };
            raw_fields.push(quote! { pub #field: #physical });
            raw_values.push(quote! { #field: #encode });
            bindings.push(binding);
            field_names.push(field);
            decoded.push(decode);
        }
        if fields.is_empty() {
            raw_fields.push(quote! { pub empty: ::core::primitive::u8 });
            raw_values.push(quote! { empty: 0 });
        }
        let (pattern, value) = match &variant.fields {
            VariantFields::Unit => (constructor.clone(), constructor),
            VariantFields::Tuple(_) => (quote! { #constructor(#(#bindings),*) }, quote! { #constructor(#(#decoded),*) }),
            VariantFields::Named(_) => (
                quote! { #constructor { #(#field_names: #bindings),* } },
                quote! { #constructor { #(#field_names: #decoded),* } },
            ),
        };
        cases.push(quote! {
            #[doc(hidden)] #[allow(non_camel_case_types)]
            #[repr(C)]
            /// Raw fields in this alternative of a COM enum.
            pub struct #case_name { #(#raw_fields,)* }
        });
        members.push(quote! { pub #member: ::core::mem::ManuallyDrop<#case_name> });
        encode.push(quote! {
            #pattern => ::core::result::Result::Ok(Self {
                tag: #tag,
                payload: #union_name { #member: ::core::mem::ManuallyDrop::new(#case_name { #(#raw_values,)* }) },
            })
        });
        let read = (!fields.is_empty()).then(|| quote! {
            // SAFETY: tag validation permits moving the selected union member.
            let __nc_payload = unsafe { ::core::mem::ManuallyDrop::into_inner(self.payload.#member) };
        });
        decode.push(quote! { #tag => { #read ::core::result::Result::Ok(#value) } });
    }

    let encode_copied = has_copied_fields.then(|| quote! {
        /// The inline bound ensures the wire stays valid when its storage drops.
        fn __nc_encode_copied<T: #nc::ComInlineValue>(value: &T, budget: &mut #nc::ValueBudget)
            -> ::core::result::Result<T::AbiRepr, #nc::NcStatus>
        {
            value.encode_value(budget).map(|(wire, _storage)| wire)
        }
    });
    let callback = borrowed.then(|| quote! {
        /// Supplies the enum to the Rust closure for one fresh lifetime.
        ///
        /// # Safety
        /// The call and its callback obey the signed synchronous delivery contract.
        #[doc(hidden)]
        pub unsafe fn __nc_with_callback<F, R>(
            callback: F,
            invoke: impl ::core::ops::FnOnce(*mut ::core::ffi::c_void, #nc::NcScopedCallback<Self>) -> #nc::NcStatus,
        ) -> ::core::result::Result<R, #nc::NcStatus>
        where
            F: for<'__nc_borrow> ::core::ops::FnOnce(#enum_path<'__nc_borrow>) -> R,
        {
            unsafe extern "C" fn receive<F, R>(context: *mut ::core::ffi::c_void, value: #wire_name)
            where
                F: for<'__nc_borrow> ::core::ops::FnOnce(#enum_path<'__nc_borrow>) -> R,
            {
                // SAFETY: only the synchronous call can deliver once with this context.
                let state = unsafe { &mut *context.cast::<#nc::__NcScopedCallbackState<F, R>>() };
                // SAFETY: this call supplies a live borrow until the callback returns.
                unsafe { state.deliver(value.__nc_decode()) };
            }
            let state = #nc::__NcScopedCallbackState::new(callback);
            // SAFETY: the caller supplies the synchronous delivery contract.
            unsafe { #nc::__nc_run_scoped_callback(state, receive::<F, R>, invoke) }
        }
    });
    let wire = quote! {
        #(#cases)*
        #[doc(hidden)] #[allow(non_camel_case_types)] #[repr(C)]
        /// Active fields selected by the signed enum tag.
        pub union #union_name { #(#members,)* }

        #[doc(hidden)] #[allow(non_camel_case_types)] #[repr(C)]
        /// C representation of a callable enum with interface references.
        pub struct #wire_name {
            pub tag: ::core::primitive::i64,
            pub payload: #union_name,
        }

        impl #wire_name {
            #encode_copied
            #callback
            /// Writes the active tag and its fields.
            #[doc(hidden)]
            pub fn __nc_encode #generic (__nc_value: #enum_path #generic) -> ::core::result::Result<Self, #nc::NcStatus> {
                #nc::ValueBudget::default().value(|__nc_budget| { match __nc_value { #(#encode,)* } })
            }

            /// Converts the active fields. An unknown tag reads no payload.
            ///
            /// # Safety
            /// The producer initialized the selected arm according to the method
            /// contract. It provides any selected borrow for the requested lifetime
            /// or transfers the single shared credit selected by the tag.
            #[doc(hidden)]
            pub unsafe fn __nc_decode #generic (self) -> ::core::result::Result<#enum_path #generic, #nc::NcStatus> {
                #nc::ValueBudget::default().value(|__nc_budget| {
                    match self.tag {
                        #(#decode,)*
                        _ => ::core::result::Result::Err(#nc::NC_E_INVALID_TAG),
                    }
                })
            }
        }
    };
    Ok((rust_slot, abi_ty, wire))
}
