//! Lifetime-bearing local interface facts emitted from the bound declaration graph.

use super::*;
use crate::{DeclarationIdentity, codegen::model::ParentProjection};
use std::collections::HashMap;

/// One bound callable target and its canonical display name.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) struct InterfaceName<'a> {
    /// Nominal interface identity.
    pub(super) iid: neocogi_com::NcGuid,
    /// Complete signature of the bound interface.
    pub(super) signature: &'a [u8; 32],
    /// Canonical name, independent of a reference's spelling.
    pub(super) qualified_name: &'a str,
}

impl<'a> From<&'a DeclarationIdentity> for InterfaceName<'a> {
    fn from(value: &'a DeclarationIdentity) -> Self {
        Self { iid: value.id, signature: &value.abi_signature, qualified_name: &value.qualified_name }
    }
}

impl InterfaceName<'_> {
    /// Emits the exact identity using static Rust borrows.
    pub(super) fn identity_tokens(self, nc: &syn::Path) -> TokenStream {
        let iid = guid_literal(nc, self.iid);
        let signature = signature_literal(*self.signature);
        quote! { #nc::idl_metadata::InterfaceIdentity { iid: #iid, abi_signature: #signature } }
    }
}

/// Resolves one intrinsic through its core-owned name and signature.
pub(super) fn intrinsic(name: &NamedType) -> Option<InterfaceName<'static>> {
    let (qualified_name, identity) = crate::resolve::builtin_object_metadata(name)?;
    // SAFETY: The three intrinsic signatures are complete static core constants.
    let signature = unsafe { identity.abi_signature.as_digest() }.expect("complete intrinsic interface signature");
    Some(InterfaceName { iid: identity.iid, signature, qualified_name })
}

/// Selects the callable identity of an already bound interface payload.
pub(super) fn target<'a>(graph: &Generation<'a>, module: &ResolvedModule, ty: &IdlType) -> Result<InterfaceName<'a>, GenerateError> {
    let IdlType::Named(name) = ty else {
        return Err(GenerateError::new("interface metadata payload must name an interface"));
    };
    if let Some(target) = intrinsic(name) {
        return Ok(target);
    }
    let resolved = resolve(graph, module, name)?;
    if !matches!(resolved.declaration.kind, DeclarationKind::Interface(_)) {
        return Err(GenerateError::new("interface metadata payload resolves to a value"));
    }
    Ok(InterfaceName::from(resolved.identity))
}

/// Emits an exact declared identity, without reading a physical descriptor.
pub(super) fn identity(nc: &syn::Path, value: &DeclarationIdentity) -> TokenStream {
    InterfaceName::from(value).identity_tokens(nc)
}

/// One row in the resolved derived-first projection order.
pub(super) struct Projection<'a> {
    /// Exact identity used by local inspection metadata.
    pub(super) identity: &'a DeclarationIdentity,
    /// Supplying direct parent and position. The first row belongs to the interface itself.
    pub(super) parent: Option<ParentProjection>,
    /// This interface's own slots include a whole-value writer.
    pub(super) requires_exclusive: bool,
}

/// Collects the same distinct order for physical tables and local inspection.
/// Each parent's own order determines its indices, even for rows a prior parent
/// already supplied. Heap frames preserve the bound ancestry without recursive
/// Rust syntax or a retained transitive graph.
pub(super) fn ancestry<'a>(graph: &Generation<'a>, module: &'a ResolvedModule, declaration: &'a Declaration) -> Result<Vec<Projection<'a>>, GenerateError> {
    let DeclarationKind::Interface(interface) = &declaration.kind else {
        return Err(GenerateError::new("interface ancestry target is not an interface"));
    };
    let identity = module
        .declaration(&declaration.name)
        .ok_or_else(|| GenerateError::new("bound interface lost its identity"))?;
    let mut seen = HashMap::from([(identity.id, identity)]);
    let mut projections = vec![Projection {
        identity,
        parent: None,
        requires_exclusive: interface.declares_mutable_receiver(),
    }];
    let mut parent_seen = HashMap::new();
    let mut bases = Vec::new();
    for (direct, base) in interface.bases.iter().enumerate() {
        parent_seen.clear();
        let mut current = Some(resolve(graph, module, base)?);
        while let Some(value) = current {
            let DeclarationKind::Interface(interface) = &value.declaration.kind else {
                return Err(GenerateError::new("interface ancestry target is not an interface"));
            };
            let entry = parent_seen.len();
            if record_identity(&mut parent_seen, value.identity)? {
                if record_identity(&mut seen, value.identity)? {
                    projections.push(Projection {
                        identity: value.identity,
                        parent: Some(ParentProjection { direct, entry }),
                        requires_exclusive: interface.declares_mutable_receiver(),
                    });
                }
                bases.push((value.module, interface.bases.iter()));
            }
            // Repeating an exact ancestor does not need another descent frame.
            current = loop {
                let Some((module, remaining)) = bases.last_mut() else {
                    break None;
                };
                if let Some(base) = remaining.next() {
                    break Some(resolve(graph, module, base)?);
                }
                bases.pop();
            };
        }
    }
    Ok(projections)
}

/// Reports a new IID or verifies its full digest before skipping a repeated row.
fn record_identity<'a>(seen: &mut HashMap<neocogi_com::NcGuid, &'a DeclarationIdentity>, identity: &'a DeclarationIdentity) -> Result<bool, GenerateError> {
    use std::collections::hash_map::Entry;
    match seen.entry(identity.id) {
        Entry::Vacant(entry) => {
            entry.insert(identity);
            Ok(true)
        }
        Entry::Occupied(entry) if entry.get().abi_signature == identity.abi_signature => Ok(false),
        Entry::Occupied(_) => Err(GenerateError::new(format!(
            "conflicting inherited interface contracts for {}",
            identity.qualified_name
        ))),
    }
}

/// Lists scoped getter declarers reachable only through physical first-base edges.
/// Queryable secondary branches are excluded at every level of the walk.
pub(super) fn scoped_prefixes(graph: &Generation<'_>, module: &ResolvedModule, declaration: &Declaration) -> Result<Vec<neocogi_com::NcGuid>, GenerateError> {
    let DeclarationKind::Interface(interface) = &declaration.kind else {
        return Err(GenerateError::new("scoped prefix target is not an interface"));
    };
    let mut prefixes = Vec::new();
    let mut next = interface.bases.first().map(|base| resolve(graph, module, base)).transpose()?;
    while let Some(parent) = next {
        let DeclarationKind::Interface(interface) = &parent.declaration.kind else {
            return Err(GenerateError::new("scoped prefix target is not an interface"));
        };
        if interface
            .methods
            .iter()
            .any(|method| matches!(method.return_passing(), Some(crate::model::ReturnPassing::TaggedBorrow { scoped: true, .. })))
        {
            prefixes.push(parent.identity.id);
        }
        next = interface.bases.first().map(|base| resolve(graph, parent.module, base)).transpose()?;
    }
    Ok(prefixes)
}
