//! Scoped result emission from an already validated callable method.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Ident, Lifetime, Path, Type, ext::IdentExt};

use super::{AbiMethod, AbiReceiver, AbiReturnKind, PrivateNames, safe_arg_preparation, safe_vtable_call_args};

/// Appends the same two native arguments to the vtable slot and its thunk.
pub(super) fn raw_parameters(nc: &Path, wire: &Type, context: &Ident, abi_callback: &Ident) -> TokenStream {
    quote! {
        #context: *mut ::core::ffi::c_void,
        #abi_callback: #nc::NcScopedCallback<#wire>,
    }
}

/// Delivers the tagged borrowed result while the source guard stays live.
pub(super) fn success_arm(nc: &Path, wire: &Type, status: &Ident, value: &Ident, context: &Ident, abi_callback: &Ident, raw: &Ident) -> TokenStream {
    quote! {
        ::core::result::Result::Ok(#value) => {
            match #wire::__nc_encode(#value) {
                ::core::result::Result::Ok(#raw) => {
                    // SAFETY: The native caller supplies the callback and its context.
                    // The receiver and implementation's guard cover its complete use.
                    unsafe { #abi_callback(#context, #raw) };
                    #nc::NC_OK
                }
                ::core::result::Result::Err(#status) => #status.normalize_error(),
            }
        },
    }
}

/// Emits a scoped getter accepting its proven physical prefix and source access.
/// `ending_exclusive` and `finishing_with_live_read_child` in
/// `proof/ComProof/Borrow.lean` describe the callback's dependent borrows.
pub(super) fn marker_method(nc: &Path, method: &AbiMethod, declaring_id: neocogi_com::NcGuid, names: &mut PrivateNames) -> Option<TokenStream> {
    if !matches!(&method.ok.kind, AbiReturnKind::ScopedBorrow { .. }) {
        return None;
    }
    let wire = &method.ok.abi_ty;
    let source_handle = match method.receiver {
        AbiReceiver::Shared => quote! { ComRef },
        AbiReceiver::Mutable => quote! { ComMut },
    };
    let method_ident = &method.ident;
    let helper = format_ident!("with_{}", method_ident.unraw(), span = method_ident.span());
    let result = names.fresh("__NcScopedResult");
    let borrow = names.fresh("__nc_scoped_borrow");
    let borrow = Lifetime::new(&format!("'{borrow}"), borrow.span());
    let output = super::super::scoped_type(&method.ok.rust_ty, &borrow);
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
    let wire_arguments = method.args.iter().flat_map(|argument| safe_vtable_call_args(argument));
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
        // last through this synchronous call. The implementation borrows the receiver and
        // passes its borrowed result to the ABI callback on the calling thread.
        unsafe {
            #wire::__nc_with_callback(
                #callback,
                |#context, #abi_callback| {
                    ((*#table).#method_ident)(
                        #pair.object,
                        #(#wire_arguments,)*
                        #context,
                        #abi_callback,
                    )
                },
            )
        }
    };
    let return_ty = quote! { ::core::result::Result<#result, #nc::NcStatus> };
    let status_doc = "Returns the callback result on success and an error on failed preparation, dispatch or delivery.";
    Some(quote! {
        #(#docs)*
        /// Invokes the Rust callback once with the delivered enum.
        /// The implementation keeps the result's owner or guard alive through the entire callback.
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
            #callback: impl for<#borrow> ::core::ops::FnOnce(#output) -> #result,
        ) -> #return_ty {
            #checked
        }
    })
}
