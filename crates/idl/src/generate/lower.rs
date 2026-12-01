//! Typed method plans selected from resolved IDL ownership, never reparsed Rust types.
use super::*;
use crate::{
    Parameter,
    model::{ParameterPassing, ReturnPassing},
};
use crate::codegen::model::{AbiArg, AbiArgKind, AbiMethod, AbiReceiver, AbiReturn, AbiReturnKind, InterfaceBorrow, InterfaceOwnership};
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
                projection: method.return_projection,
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

/// Ownership alternatives are exhaustive over the validated IDL input grammar.
fn argument(graph: &mut Generation<'_>, module: &ResolvedModule, parameter: &Parameter) -> Result<AbiArg, GenerateError> {
    let ty = parameter.payload();
    let passing = parameter
        .passing()
        .ok_or_else(|| GenerateError::new("input slot lacks its resolved passing rule"))?;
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
        ParameterPassing::SharedLoan { .. } | ParameterPassing::MutableLoan { .. } => {
            let interface = object(graph, module, ty)?;
            let nc = &graph.support;

            let (access, rust_ty) = match passing {
                ParameterPassing::SharedLoan { optional: false } => (InterfaceBorrow::Shared, quote! { #nc::ComRef<'_, #interface> }),
                ParameterPassing::SharedLoan { optional: true } => {
                    (InterfaceBorrow::OptionalShared, quote! { ::core::option::Option<#nc::ComRef<'_, #interface>> })
                }
                ParameterPassing::MutableLoan { optional: false } => (InterfaceBorrow::Mutable, quote! { #nc::ComMut<'_, #interface> }),
                ParameterPassing::MutableLoan { optional: true } => {
                    (InterfaceBorrow::OptionalMutable, quote! { ::core::option::Option<#nc::ComMut<'_, #interface>> })
                }
                _ => unreachable!("filtered interface loans"),
            };
            let abi_ty = match access {
                InterfaceBorrow::OptionalShared | InterfaceBorrow::OptionalMutable => syn::parse_quote!(#nc::ValueOption<#nc::ComRaw<#interface>>),
                InterfaceBorrow::Shared | InterfaceBorrow::Mutable => syn::parse_quote!(#nc::ComRaw<#interface>),
            };
            (
                rust_type(rust_ty)?,
                abi_ty,
                AbiArgKind::ComRef {
                    interface_ty: Box::new(interface),
                    access,
                },
            )
        }
        ParameterPassing::ConsumingBox => {
            let interface = object(graph, module, ty)?;
            let nc = &graph.support;
            (
                rust_type(quote! { #nc::ComBox<#interface> })?,
                syn::parse_quote!(#nc::ComRaw<#interface>),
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
    })
}

/// Uses the bound return slot to emit exactly one transfer or loan contract.
fn result(graph: &mut Generation<'_>, module: &ResolvedModule, method: &Method) -> Result<AbiReturn, GenerateError> {
    let ty = method.return_payload();
    let passing = method
        .return_passing()
        .ok_or_else(|| GenerateError::new("result slot lacks its resolved passing rule"))?;
    let (ownership, wrapper, optional) = match passing {
        ReturnPassing::Unit => {
            return Ok(AbiReturn {
                rust_ty: syn::parse_quote!(()),
                abi_ty: syn::parse_quote!(()),
                kind: AbiReturnKind::Void,
            });
        }
        ReturnPassing::Copied => {
            let ty = rust_type(value_type(graph, module, ty)?)?;
            let nc = &graph.support;
            return Ok(AbiReturn {
                rust_ty: ty.clone(),
                abi_ty: syn::parse_quote!(<#ty as #nc::ComValue>::AbiRepr),
                kind: AbiReturnKind::Plain,
            });
        }
        ReturnPassing::SharedOwner { optional } => (InterfaceOwnership::Shared, quote! { ComArc }, optional),
        ReturnPassing::BoxOwner => (InterfaceOwnership::Exclusive, quote! { ComBox }, false),
        ReturnPassing::SharedObserver => (InterfaceOwnership::WeakShared, quote! { ComWeak }, false),
        ReturnPassing::BorrowedLoan { mutable, .. } | ReturnPassing::ScopedLoan { mutable } => {
            let interface_ty = object(graph, module, ty)?;
            let nc = &graph.support;

            let wrapper = if mutable {
                quote! { ComMut }
            } else {
                quote! { ComRef }
            };
            let loan = quote! { #nc::#wrapper<'_, #interface_ty> };
            let optional = !matches!(passing, ReturnPassing::BorrowedLoan { optional: false, .. });
            let rust_ty = if optional {
                quote! { ::core::option::Option<#loan> }
            } else {
                loan
            };
            let abi_ty = if optional {
                syn::parse_quote!(#nc::ValueOption<#nc::ComRaw<#interface_ty>>)
            } else {
                syn::parse_quote!(#nc::ComRaw<#interface_ty>)
            };
            let interface_ty = Box::new(interface_ty);
            let kind = if matches!(passing, ReturnPassing::ScopedLoan { .. }) {
                AbiReturnKind::ScopedLoan { interface_ty, mutable }
            } else {
                AbiReturnKind::BorrowedLoan { interface_ty, mutable, optional }
            };
            return Ok(AbiReturn {
                rust_ty: rust_type(rust_ty)?,
                abi_ty,
                kind,
            });
        }
    };
    let interface = object(graph, module, ty)?;
    let nc = &graph.support;
    let owner = quote! { #nc::#wrapper<#interface> };
    let rust_ty = if optional {
        quote! { ::core::option::Option<#owner> }
    } else {
        owner.clone()
    };
    // A present owning slot transfers the typed owner directly.
    let abi_ty = if optional {
        syn::parse_quote!(#nc::ValueOption<#owner>)
    } else {
        rust_type(owner)?
    };
    Ok(AbiReturn {
        rust_ty: rust_type(rust_ty)?,
        abi_ty,
        kind: AbiReturnKind::ComArc {
            optional,
            ownership,
            interface_ty: Box::new(interface),
        },
    })
}
