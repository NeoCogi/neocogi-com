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

/// Emits a scoped getter accepting its proven physical prefix and source access.
/// `ending_exclusive` and `finishing_with_live_read_child` in
/// `proof/ComProof/Borrow.lean` describe the callback's dependent borrows.
pub(super) fn marker_method(nc: &Path, method: &AbiMethod, declaring_id: neocogi_com::NcGuid, names: &mut PrivateNames) -> Option<TokenStream> {
    if !matches!(&method.ok.kind, AbiReturnKind::ScopedBorrow { .. }) {
        return None;
    }
    let wire = method.wire_type(nc);
    let closure = names.fresh("__NcScopedCallback");
    let run = names.binding("__nc_run");
    let invoke = names.binding("__nc_invoke");
    let receive = names.binding("__nc_receive");
    let incoming = names.binding("__nc_incoming");
    let state = names.binding("__nc_state");
    let decode = match method.ok.kind {
        AbiReturnKind::ScopedBorrow { direct: true, mutable, .. } => {
            let handle = if mutable {
                quote! { ComMut }
            } else {
                quote! { ComRef }
            };
            quote! { #nc::#handle::try_from_raw(#incoming) }
        }
        _ => quote! { #incoming.__nc_decode() },
    };
    let delivery = if method.fallible {
        // A delivered Err bypasses conversion. Only a rejected success
        // proposal is an adapter failure requiring normalization.
        quote! { #incoming.take().and_then(|#incoming| (#decode).map_err(#nc::NcStatus::normalize_error)) }
    } else {
        decode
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
    let preparation = method
        .args
        .iter()
        .filter_map(|argument| safe_arg_preparation(nc, method, names, argument))
        .collect::<Vec<_>>();
    let wire_arguments = method.args.iter().flat_map(safe_vtable_call_args);
    let docs = &method.doc_attrs;
    let moves = method
        .args
        .iter()
        .filter(|arg| matches!(arg.kind, super::AbiArgKind::ComBox))
        .flat_map(|arg| crate::codegen::method_docs::safe_arg_docs(arg, nc, method.fallible));
    let checked = quote! {
        #(#preparation)*
        let #pair = #source.as_raw();
        let #table = #pair.vtable.cast::<<Self as #nc::ComInterface>::VTable>();
        unsafe fn #run<#closure, #result>(
            #callback: #closure,
            #invoke: impl ::core::ops::FnOnce(*mut ::core::ffi::c_void, #nc::NcScopedCallback<#wire>) -> #nc::NcStatus,
        ) -> ::core::result::Result<#result, #nc::NcStatus>
        where
            #closure: for<#borrow> ::core::ops::FnOnce(#output) -> #result,
        {
            unsafe extern "C" fn #receive<#closure, #result>(#context: *mut ::core::ffi::c_void, #incoming: #wire)
            where
                #closure: for<#borrow> ::core::ops::FnOnce(#output) -> #result,
            {
                // SAFETY: this call supplies a live borrow until delivery returns.
                // An error records the status without running the user's closure.
                let #state = unsafe { &mut *#context.cast::<#nc::__NcScopedCallbackState<#closure, #result>>() };
                unsafe { #state.deliver(#delivery) };
            }
            // SAFETY: the callback and its state use the same concrete closure.
            unsafe { #nc::__nc_run_scoped_callback(#nc::__NcScopedCallbackState::new(#callback), #receive::<#closure, #result>, #invoke) }
        }
        // SAFETY: receiver, proven prefix and inputs stay live for one
        // synchronous callback. The closure cannot return a dependent borrow.
        unsafe {
            #run(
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
    let return_ty = method.rust_result(nc, &result);
    let checked = if method.fallible {
        quote! { #nc::ComResult::from({ #checked }) }
    } else {
        super::checked(nc, method, names, quote! {{ #checked }})
    };
    let status_doc = if method.fallible {
        "Returns ComResult::Ok with the callback result. A delivered error or native failure returns ComResult::Err without running the user callback."
    } else {
        "Returns the callback result directly. Failure to deliver the promised value panics."
    };
    Some(quote! {
        #(#docs)*
        /// Invokes the Rust callback once for a successfully delivered value.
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
