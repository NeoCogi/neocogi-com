//! Scoped result emission from an already validated callable method.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Ident, Lifetime, Path, Type, ext::IdentExt};

use super::{AbiMethod, AbiReceiver, AbiReturnKind, PrivateNames, safe_arg_preparation, safe_vtable_call_args};
use crate::ReturnProjection;

/// Appends the same two native arguments to the vtable slot and its thunk.
pub(super) fn raw_parameters(nc: &Path, interface: &Type, context: &Ident, abi_callback: &Ident) -> TokenStream {
    quote! {
        #context: *mut ::core::ffi::c_void,
        #abi_callback: ::core::option::Option<#nc::NcScopedResultCallback<#interface>>,
    }
}

/// Rejects a missing ABI callback before argument decoding and provider admission.
pub(super) fn abi_callback_check(nc: &Path, abi_callback: &Ident) -> TokenStream {
    quote! {
        let ::core::option::Option::Some(#abi_callback) = #abi_callback else {
            return #nc::NC_E_POINTER;
        };
    }
}

/// Delivers a two-word optional interface borrow while the receiver guard lives.
pub(super) fn success_arm(nc: &Path, value: &Ident, context: &Ident, abi_callback: &Ident, raw: &Ident) -> TokenStream {
    quote! {
        ::core::result::Result::Ok(#value) => {
            let #raw = #value.as_ref().map(|#value| #value.as_raw()).unwrap_or_default();
            // SAFETY: The caller supplies the ABI callback and opaque context. The
            // provider's lender and the receiver guard cover its complete use.
            unsafe { #abi_callback(#context, #raw) };
            #nc::NC_OK
        },
    }
}

/// Emits a scoped getter accepting its proven physical prefix and source access.
/// `ending_exclusive` and `finishing_with_live_read_child` in
/// `proof/ComProof/Borrow.lean` describe the callback's dependent borrows.
pub(super) fn marker_method(nc: &Path, method: &AbiMethod, declaring_id: neocogi_com::NcGuid, names: &mut PrivateNames) -> Option<TokenStream> {
    let AbiReturnKind::ScopedBorrow { interface_ty, mutable } = &method.ok.kind else {
        return None;
    };
    let (output_handle, runtime_helper) = if *mutable {
        (quote! { ComMut }, quote! { __nc_with_scoped_mut_result })
    } else {
        (quote! { ComRef }, quote! { __nc_with_scoped_result })
    };
    let source_handle = match method.receiver {
        AbiReceiver::Shared => quote! { ComRef },
        AbiReceiver::Mutable => quote! { ComMut },
    };
    let method_ident = &method.ident;
    let helper = format_ident!("with_{}", method_ident.unraw(), span = method_ident.span());
    let result = names.fresh("__NcScopedResult");
    let borrow = names.fresh("__nc_scoped_borrow");
    let borrow = Lifetime::new(&format!("'{borrow}"), borrow.span());
    let source = names.binding("__nc_scoped_source");
    let callback = names.binding("__nc_scoped_callback");
    let context = names.binding("__nc_scoped_context");
    let abi_callback = names.binding("__nc_scoped_abi_callback");
    let pair = names.binding("__nc_scoped_pair");
    let table = names.binding("__nc_scoped_table");
    let iid = proc_macro2::Literal::u128_unsuffixed(u128::from_be_bytes(declaring_id.to_uuid_bytes()));
    let arguments = method.args.iter().map(|argument| {
        let binding = &argument.binding;
        let ty = &argument.rust_ty;
        quote! { #binding: #ty }
    });
    let preparation = method.args.iter().filter_map(|argument| safe_arg_preparation(nc, argument)).collect::<Vec<_>>();
    let wire_arguments = method.args.iter().flat_map(safe_vtable_call_args);
    let docs = &method.doc_attrs;
    let moves = method
        .args
        .iter()
        .filter(|arg| matches!(arg.kind, super::AbiArgKind::ComBox { .. }))
        .flat_map(|arg| crate::codegen::method_docs::safe_arg_docs(arg, nc));
    let checked = quote! {
        #(#preparation)*
        let #pair = #source.as_raw();
        let #table = #pair.vtable.cast::<<Self as #nc::ComInterface>::VTable>();
        // SAFETY: The live receiver, proven first-base prefix and prepared inputs
        // last through this synchronous call. The raw slot admits the receiver and lends its result
        // through the installed ABI callback on the calling thread.
        unsafe {
            #nc::#runtime_helper::<#interface_ty, #result>(
                #callback,
                |#context, #abi_callback| {
                    ((*#table).#method_ident)(
                        #pair.object,
                        #(#wire_arguments,)*
                        #context,
                        ::core::option::Option::Some(#abi_callback),
                    )
                },
            )
        }
    };
    let (return_ty, body, status_doc) = match method.projection {
        ReturnProjection::Direct => {
            // A fallible preparation needs a local Result scope so its error
            // is projected along with any error from native dispatch.
            let checked = if preparation.is_empty() {
                quote! { { #checked } }
            } else {
                quote! { (|| { #checked })() }
            };
            (
                quote! { ::core::option::Option<#result> },
                quote! { #checked.ok().flatten() },
                "Returns None for successful absence or an error in preparation, dispatch or callback completion.",
            )
        }
        ReturnProjection::Fallible => (
            quote! { ::core::result::Result<::core::option::Option<#result>, #nc::NcStatus> },
            checked,
            "Returns Ok(None) for successful absence and Err for a failure in preparation, dispatch or callback completion.",
        ),
    };
    Some(quote! {
        #(#docs)*
        /// Invokes the Rust callback once when the provider supplies a borrowed interface.
        /// The provider keeps the actual lender alive through the entire callback.
        /// The callback's return value is independent of that borrow.
        #[doc = #status_doc]
        ///
        #(#moves)*
        ///
        /// # Panics
        ///
        /// An uncaught panic in the Rust callback terminates the process at the
        /// non-unwinding C callback boundary.
        #[allow(non_camel_case_types, reason = "Generated type parameters can need a numeric hygiene suffix.")]
        pub fn #helper<#result>(
            #source: #nc::#source_handle<'_, impl #nc::__NcScopedPrefix<#iid, Base = Self>>,
            #(#arguments,)*
            #callback: impl for<#borrow> ::core::ops::FnOnce(#nc::#output_handle<#borrow, #interface_ty>) -> #result,
        ) -> #return_ty {
            #body
        }
    })
}
