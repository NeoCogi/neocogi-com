//! Typed Rust emission shared by the IDL compiler and implementation macros.
//!
//! IDL owns semantic binding and canonical identities. This backend owns one
//! method/value emission model, including wire conversion, ownership, call gates
//! and generated-name scopes. It is also the ordinary-library expansion API
//! called by the thin `neocogi-com-macros` procedural entrypoints. Core never
//! depends on this build-time compiler. No runtime state is created by emission.

mod args;
mod derive_persisted;
mod deserialize;
mod host_main;
mod interface;
mod method_docs;
/// Typed ownership and wire plans supplied by the resolved IDL compiler.
pub(crate) mod model;
mod object;
mod object_persistence;
pub(crate) mod persisted;
mod plugin;
mod scalar;
mod serialize;
mod util;
mod value;

pub use args::ObjectArgs;
pub use derive_persisted::expand_derive as expand_persisted_derive;
pub use plugin::{PluginArgs, expand_plugin};
pub use host_main::{MainArgs, expand_com_main};
pub use object::expand_com_object;
pub(crate) use interface::{InterfaceExpansion, InterfaceVTablePrefix, expand_interface_parts_with_path, expand_scoped_interface_parts};
pub(crate) use util::{PrivateNames, assert_threading_traits, sdk_crate_path, threading_mode};
pub use deserialize::expand_derive as expand_com_deserialize_derive;
pub(crate) use deserialize::{expand_struct as emit_record_decoder, expand_enum as emit_enum_decoder};
pub use serialize::expand_derive as expand_com_serialize_derive;
pub(crate) use serialize::expand_with_path as emit_persistent_serializer;
pub(crate) use value::ValueCase;
pub(crate) use scalar::{ScalarDomain, ScalarMember, ScalarPlan, emit_scalar};

/// Emits the same implementation declaration against the support selected by its assembly.
fn method_declaration_with_path(method: &model::AbiMethod, nc: &syn::Path) -> proc_macro2::TokenStream {
    use quote::quote;
    let name = &method.ident;
    let docs = &method.doc_attrs;
    let receiver = match method.receiver {
        model::AbiReceiver::Shared => quote! { &self },
        model::AbiReceiver::Mutable => quote! { &mut self },
    };
    let parameters = method.args.iter().map(|arg| {
        let name = &arg.ident;
        let ty = &arg.rust_ty;
        quote! { #name: #ty }
    });
    if matches!(&method.ok.kind, model::AbiReturnKind::ScopedBorrow { .. }) {
        let parameters = parameters.collect::<Vec<_>>();
        let output = &method.ok.rust_ty;
        let mut private = util::PrivateNames::new(quote! { #name #(#parameters)* #output #nc });
        let result = private.fresh("__NcCallbackResult");
        let callback = private.binding("__nc_callback");
        let lifetime = private.fresh("__nc_borrow");
        let lifetime = syn::Lifetime::new(&format!("'{lifetime}"), lifetime.span());
        let borrow = scoped_type(output, &lifetime);
        let delivery = method.rust_result(nc, quote! { #borrow });
        return quote! {
            #(#docs)*
            fn #name<#result>(
                #receiver, #(#parameters,)*
                #callback: impl for<#lifetime> ::core::ops::FnOnce(#delivery) -> #result,
            ) -> #result;
        };
    }
    let output = &method.ok.rust_ty;
    let returns = method.return_clause(nc, output);
    quote! { #(#docs)* fn #name (#receiver, #(#parameters),*) #returns; }
}

/// Substitutes the callback's bound lifetime into the closed enum type.
fn scoped_type(ty: &syn::Type, lifetime: &syn::Lifetime) -> syn::Type {
    let mut ty = ty.clone();
    let syn::Type::Path(path) = &mut ty else {
        unreachable!("scoped result is a named enum")
    };
    let syn::PathArguments::AngleBracketed(args) = &mut path.path.segments.last_mut().expect("named borrow path").arguments else {
        unreachable!("borrowed types carry a lifetime")
    };
    // A direct ComRef or ComMut retains its interface type after this lifetime.
    args.args[0] = syn::GenericArgument::Lifetime(lifetime.clone());
    ty
}

/// Emits a checked codec from compiler-bound IDL value alternatives.
/// This internal entrypoint accepts no arbitrary native Rust field syntax.
/// Copied fields require self-contained checked wires.
pub(crate) fn emit_value(
    name: &syn::Ident,
    vis: &syn::Visibility,
    cases: &[ValueCase],
    signature: proc_macro2::TokenStream,
    copied: bool,
    copied_tag: Option<&syn::Ident>,
    nc: &syn::Path,
) -> proc_macro2::TokenStream {
    value::expand(name, vis, cases, signature, copied, copied_tag, nc)
}

#[cfg(test)]
mod navigation_tests;
