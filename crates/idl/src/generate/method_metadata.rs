//! Ordinary callable introspection derived from bound interfaces, independent of UI policy.

use super::*;
use quote::format_ident;
use std::collections::HashSet;
use crate::model::{ParameterPassing, ReturnPassing};

/// Collects declaring projections in base-first DFS completion order with IID
/// deduplication on entry. Visiting each interface after its bases preserves
/// diamond and sibling order, and the selected declaration supplies its rows.
pub(super) fn declaring_interfaces<'a>(graph: &Generation<'a>, root: ResolvedDeclaration<'a>) -> Result<Vec<ResolvedDeclaration<'a>>, GenerateError> {
    let mut visited = HashSet::new();
    visited.insert(root.identity.id);
    let mut frames = vec![(root, 0usize)];
    let mut declarations = Vec::new();
    while let Some((value, next_base)) = frames.last_mut() {
        let value = *value;
        let DeclarationKind::Interface(interface) = &value.declaration.kind else {
            return Err(GenerateError::new("method metadata target is not an interface"));
        };
        if let Some(base) = interface.bases.get(*next_base) {
            *next_base += 1;
            let base = resolve(graph, value.module, base)?;
            if visited.insert(base.identity.id) {
                frames.push((base, 0));
            }
            continue;
        }
        frames.pop();
        if !interface.methods.is_empty() {
            declarations.push(value);
        }
    }
    Ok(declarations)
}

/// Emits the supplied interface's own method records in declaration order.
pub(super) fn descriptions(graph: &Generation<'_>, value: ResolvedDeclaration<'_>, interface: &crate::Interface) -> Result<Vec<TokenStream>, GenerateError> {
    let nc = &graph.support;
    let declaring_iid = guid_literal(nc, value.identity.id);
    interface
        .methods
        .iter()
        .enumerate()
        .map(|(ordinal, method)| {
            let declaration_ordinal = u32::try_from(ordinal).map_err(|_| GenerateError::new("declared method ordinal exceeds u32"))?;
            let name = Literal::string(&method.name);
            let receiver = match method.receiver {
                Receiver::Shared => quote! { #nc::NcAbiReceiver::Shared },
                Receiver::Mutable => quote! { #nc::NcAbiReceiver::Mutable },
            };
            let parameters = method
                .parameters
                .iter()
                .map(|parameter| {
                    let name = Literal::string(&parameter.name);
                    let ty = parameter_type(graph, value.module, parameter)?;
                    Ok(quote! { #nc::idl_metadata::ParameterMetadata { name: #name, ty: #ty } })
                })
                .collect::<Result<Vec<_>, GenerateError>>()?;
            let returns = return_type(graph, value.module, method)?;
            let projection = match method.return_projection {
                crate::ReturnProjection::Fallible => quote! { #nc::idl_metadata::ReturnProjection::Fallible },
                crate::ReturnProjection::Direct => quote! { #nc::idl_metadata::ReturnProjection::Direct },
            };
            Ok(quote! {
                #nc::idl_metadata::MethodMetadata {
                    name: #name, declaring_iid: #declaring_iid, declaration_ordinal: #declaration_ordinal,
                    receiver: #receiver, parameters: &[#(#parameters),*],
                    returns: #returns, return_projection: #projection,
                }
            })
        })
        .collect()
}

/// Describes each input using its resolved direction and payload.
fn parameter_type(graph: &Generation<'_>, module: &ResolvedModule, parameter: &crate::Parameter) -> Result<TokenStream, GenerateError> {
    let nc = &graph.support;
    let ty = parameter.payload();
    let passing = parameter
        .passing()
        .ok_or_else(|| GenerateError::new("input slot lacks its resolved passing rule"))?;
    let kind = match passing {
        ParameterPassing::Copied => return value_slot(graph, module, quote! { Value }, ty),
        ParameterPassing::InputBuffer => return value_slot(graph, module, quote! { InputBuffer }, ty),
        ParameterPassing::OutputBuffer => return value_slot(graph, module, quote! { OutputBuffer }, ty),
        ParameterPassing::BorrowedText => return Ok(quote! { #nc::idl_metadata::MethodType::BorrowedText }),
        ParameterPassing::BorrowedValue => {
            let IdlType::Named(name) = ty else {
                return Err(GenerateError::new("borrowed method value is not a named type"));
            };
            let value = resolve(graph, module, name)?;
            if matches!(value.declaration.kind, DeclarationKind::Interface(_)) {
                return Err(GenerateError::new("borrowed method value resolves to an interface"));
            }
            let id = guid_literal(nc, value.identity.id);
            return Ok(quote! { #nc::idl_metadata::MethodType::BorrowedValue(#id) });
        }
        ParameterPassing::SharedBorrow { optional: false } => quote! { BorrowedInterface },
        ParameterPassing::SharedBorrow { optional: true } => quote! { OptionalBorrowedInterface },
        ParameterPassing::MutableBorrow { optional: false } => quote! { MutableBorrowedInterface },
        ParameterPassing::MutableBorrow { optional: true } => quote! { OptionalMutableBorrowedInterface },
        ParameterPassing::ConsumingBox => quote! { ExclusiveObject },
        ParameterPassing::OwnerBorrow(source) => {
            let kind = format_ident!("{}", source.descriptor());
            quote! { #kind }
        }
    };
    interface_slot(graph, module, kind, ty)
}

/// Describes output ownership from the same slot that selects the wire.
fn return_type(graph: &Generation<'_>, module: &ResolvedModule, method: &Method) -> Result<TokenStream, GenerateError> {
    let passing = method
        .return_passing()
        .ok_or_else(|| GenerateError::new("result slot lacks its resolved passing rule"))?;
    let ty = method.return_payload();
    let kind = match passing {
        ReturnPassing::Unit | ReturnPassing::Copied => return value_slot(graph, module, quote! { Value }, ty),
        ReturnPassing::SharedOwner { optional: false } | ReturnPassing::SharedObserver => {
            return value_slot(graph, module, quote! { Value }, &method.output);
        }
        ReturnPassing::SharedOwner { optional: true } => quote! { OptionalOwnedInterface },
        ReturnPassing::BorrowedResult { mutable: false, optional: false } => quote! { BorrowedInterfaceResult },
        ReturnPassing::BorrowedResult { mutable: false, optional: true } => quote! { OptionalBorrowedInterfaceResult },
        ReturnPassing::BorrowedResult { mutable: true, optional: false } => quote! { MutableBorrowedInterfaceResult },
        ReturnPassing::BorrowedResult { mutable: true, optional: true } => quote! { OptionalMutableBorrowedInterfaceResult },
        ReturnPassing::ScopedBorrow { mutable: false } => quote! { ScopedBorrowedInterface },
        ReturnPassing::ScopedBorrow { mutable: true } => quote! { ScopedMutableBorrowedInterface },
        ReturnPassing::BoxOwner => quote! { ExclusiveObject },
    };
    interface_slot(graph, module, kind, ty)
}

/// Emits a value or buffer element using the same structural metadata as fields.
fn value_slot(graph: &Generation<'_>, module: &ResolvedModule, kind: TokenStream, ty: &IdlType) -> Result<TokenStream, GenerateError> {
    let nc = &graph.support;
    let value = value_type_metadata(graph, module, ty)?;
    Ok(quote! { #nc::idl_metadata::MethodType::#kind(#value) })
}

/// Emits the IID required by a callable-interface slot.
fn interface_slot(graph: &Generation<'_>, module: &ResolvedModule, kind: TokenStream, ty: &IdlType) -> Result<TokenStream, GenerateError> {
    let nc = &graph.support;
    let iid = guid_literal(nc, interface_metadata::target(graph, module, ty)?.iid);
    Ok(quote! { #nc::idl_metadata::MethodType::#kind(#iid) })
}
