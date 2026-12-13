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
        ParameterPassing::Copied | ParameterPassing::InputBuffer | ParameterPassing::OutputBuffer => Some(value_abi(graph, module, ty, false)?),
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
        ParameterPassing::SharedBorrow { .. } | ParameterPassing::MutableBorrow { .. } => {
            let interface = object(graph, module, ty)?;
            let nc = &graph.support;

            let (access, rust_ty) = match passing {
                ParameterPassing::SharedBorrow { optional: false } => (InterfaceBorrow::Shared, quote! { #nc::ComRef<'_, #interface> }),
                ParameterPassing::SharedBorrow { optional: true } => {
                    (InterfaceBorrow::OptionalShared, quote! { ::core::option::Option<#nc::ComRef<'_, #interface>> })
                }
                ParameterPassing::MutableBorrow { optional: false } => (InterfaceBorrow::Mutable, quote! { #nc::ComMut<'_, #interface> }),
                ParameterPassing::MutableBorrow { optional: true } => {
                    (InterfaceBorrow::OptionalMutable, quote! { ::core::option::Option<#nc::ComMut<'_, #interface>> })
                }
                _ => unreachable!("filtered interface borrows"),
            };
            (
                rust_type(rust_ty)?,
                syn::parse_quote!(#nc::ComRaw<#interface>),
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
        ReturnPassing::SharedOwner { optional: false } => OwnerReturnKind::Arc,
        ReturnPassing::SharedOwner { optional: true } => OwnerReturnKind::OptionalArc,
        ReturnPassing::BoxOwner => OwnerReturnKind::Box,
        ReturnPassing::SharedObserver => OwnerReturnKind::Weak,
        ReturnPassing::BorrowedResult { mutable, .. } | ReturnPassing::ScopedBorrow { mutable } => {
            let interface_ty = object(graph, module, ty)?;
            let nc = &graph.support;

            let wrapper = if mutable {
                quote! { ComMut }
            } else {
                quote! { ComRef }
            };
            let borrow = quote! { #nc::#wrapper<'_, #interface_ty> };
            let optional = !matches!(passing, ReturnPassing::BorrowedResult { optional: false, .. });
            let rust_ty = if optional {
                quote! { ::core::option::Option<#borrow> }
            } else {
                borrow
            };
            let abi_ty = syn::parse_quote!(#nc::ComRaw<#interface_ty>);
            let interface_ty = Box::new(interface_ty);
            let kind = if matches!(passing, ReturnPassing::ScopedBorrow { .. }) {
                AbiReturnKind::ScopedBorrow { interface_ty, mutable }
            } else {
                AbiReturnKind::BorrowedResult { interface_ty, mutable, optional }
            };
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
        OwnerReturnKind::Arc | OwnerReturnKind::OptionalArc => quote! { ComArc },
        OwnerReturnKind::Box => quote! { ComBox },
        OwnerReturnKind::Weak => quote! { ComWeak },
    };
    // Required slots transfer the typed owner. Optional shared ownership
    // reserves the two-null raw owner record for absence.
    let owned_ty = quote! { #nc::#wrapper<#interface> };
    let (rust_ty, abi_ty) = if matches!(owner, OwnerReturnKind::OptionalArc) {
        (rust_type(quote! { ::core::option::Option<#owned_ty> })?, syn::parse_quote!(#nc::NcRawSharedOwner<#interface>))
    } else {
        let owned_ty = rust_type(owned_ty)?;
        (owned_ty.clone(), owned_ty)
    };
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
