//! Method documentation derived from the same typed ownership plan as dispatch.
use quote::{quote, ToTokens};
use syn::spanned::Spanned;
use syn::Ident;
use crate::codegen::model::{AbiMethod, AbiArg, AbiArgKind, AbiReceiver, AbiReturn, AbiReturnKind, InterfaceBorrow, OwnerReturnKind};

/// Backend-created prose is evaluated here; consumers receive only literal text.
/// Authored documentation/provenance attributes are retained separately by callers.
pub(crate) fn literal_doc(text: String, span: proc_macro2::Span) -> proc_macro2::TokenStream {
    let text = syn::LitStr::new(&text, span);
    quote! { #[doc = #text] }
}

/// Generates rustdoc describing one unsafe raw vtable slot and its contracts.
pub(crate) fn raw_vtable_method_docs(trait_ident: &Ident, method: &AbiMethod) -> Vec<proc_macro2::TokenStream> {
    let method_ident = &method.ident;
    let arg_docs = method.args.iter().flat_map(raw_vtable_arg_docs);
    let status_doc = match &method.ok.kind {
        AbiReturnKind::ScopedBorrow { .. } => quote! {
            #[doc = "On success the native callback receives the declared result exactly once. A negative status requires zero calls."]
        },
        AbiReturnKind::Void => quote! {
            #[doc = "Returns void with no result slot. Normal return completes the call."]
        },
        AbiReturnKind::Plain | AbiReturnKind::Tagged { .. } | AbiReturnKind::Owned(_) | AbiReturnKind::BorrowedResult { .. } => quote! {
            #[doc = "Returns void. Every normal return initializes the active representation in the caller’s `out` slot."]
        },
    };
    let receiver_access = match method.receiver {
        AbiReceiver::Shared => "The caller must have shared target access for the call.",
        AbiReceiver::Mutable => "The caller must have exclusive target access across all projections for the call.",
    };
    let result_safety = match &method.ok.kind {
        AbiReturnKind::ScopedBorrow { .. } => quote! {
            #[doc = "The callback must be non-null and accept the caller's context. Delivery is synchronous on the calling thread. The callback must finish all uses of the borrowed interface before returning and must never unwind."]
        },
        AbiReturnKind::Void => quote! {},
        AbiReturnKind::Plain | AbiReturnKind::Tagged { .. } | AbiReturnKind::Owned(_) | AbiReturnKind::BorrowedResult { .. } => quote! {
            #[doc = "`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized."]
        },
    };
    let tag_doc = method.fallible.then(|| quote! {
        #[doc = "Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload."]
    });
    let return_docs = raw_vtable_return_docs(&method.ok);

    let leading_doc = literal_doc(format!("Raw COM ABI vtable slot for [`{trait_ident}::{method_ident}`]."), method_ident.span());

    vec![quote! {
        #leading_doc
        #[doc = ""]
        #status_doc
        #tag_doc
        #[doc = ""]
        #[doc = "# Safety"]
        #[doc = ""]
        #[doc = "`this` must be the live allocation address paired with this table."]
        #[doc = #receiver_access]
        #[doc = "The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets."]
        #result_safety
        #(#arg_docs)*
        #[doc = ""]
        #(#return_docs)*
    }]
}

/// Generates pointer, bounds, and ownership documentation for one raw argument.
fn raw_vtable_arg_docs(arg: &AbiArg) -> Vec<proc_macro2::TokenStream> {
    let ident = &arg.ident;
    // Physical storage comes from the dispatch plan, never reconstructed from
    // the application element/interface type. Native enums need checked wires.
    let physical = arg.abi_ty.to_token_stream();
    let native = arg.rust_ty.to_token_stream();
    let contract = match &arg.kind {
        AbiArgKind::OwnerBorrow { source, .. } => match source {
            crate::OwnerBorrowKind::Shared => {
                "Supply a complete exact shared owner pair. Keep the original strong reference live during the call and its selected table, metadata and code live for all owners retained from this borrow."
            }
            crate::OwnerBorrowKind::Weak => {
                "Supply a non-null weak control pointer and retain its weak reference for the call, including if the value has expired."
            }
            crate::OwnerBorrowKind::Boxed => "Supply a complete exact read-only pair backed by a live boxed owner retained for the call.",
        },
        AbiArgKind::ComBox => {
            "The by-value pair transfers the sole boxed owner on entry even on rejection. End all dependent borrows before dispatch. Its exact method table and code must remain live while the recipient can use the box."
        }
        AbiArgKind::BorrowedValue { .. } => {
            "Supply a non-null, aligned pointer to an initialized wire record. Keep the record and its active pointees live through the call."
        }
        AbiArgKind::Plain => "Passed by value.",
        AbiArgKind::TaggedBorrow { .. } => {
            "Supply the signed variant tag and its initialized fields. Keep the exact interface in a borrowed case alive with the required access through the call."
        }
        AbiArgKind::ComRef { access, .. } => match access {
            InterfaceBorrow::Shared => "Supply two non-null pointers to the exact interface with live shared access through the call.",
            InterfaceBorrow::Mutable => "Supply two non-null pointers to the exact interface with exclusive target access through the call.",
        },
        AbiArgKind::CopyFromBufferOffset { .. } => {
            "Supply the offset, length and pointer to aligned storage holding valid wire elements that remain live and immutable for the call. An empty buffer may use a null pointer."
        }
        AbiArgKind::OutputBuffer { .. } => {
            "Supply the offset, capacity and aligned, exclusively writable wire storage. Empty capacity may use a null element pointer. Supply a distinct, aligned writable `written: *mut u64` even for empty storage. Zero the count before any fallible preparation and keep it zero on error. On success delivering outputs the producer must report at most capacity elements and initialize every active field of that prefix with a valid value, including booleans and enum tags. Matched callers can use these elements without rechecking their contents."
        }
    };
    vec![literal_doc(
        format!("- `{ident}` uses ABI storage `{physical}` for `{native}`. {contract}"),
        ident.span(),
    )]
}

/// Describes the existing result token category without reconstructing its wire.
/// Both raw and safe methods promise the same ownership with different type spelling.
fn returned_ownership(owner: OwnerReturnKind) -> &'static str {
    match owner {
        OwnerReturnKind::Arc => "The caller receives one shared owner and releases it when finished.",
        OwnerReturnKind::Box => "The caller receives the sole exclusive owner; interface queries cannot duplicate it.",
        OwnerReturnKind::Weak => "The caller receives one shared weak control token; promotion is required before accessing the value.",
    }
}

/// Ordinary enum results share one contract across the native slot and Rust
/// wrapper. The enum lifetime applies across cases, ownership only to the active one.
fn tagged_result_docs(cases: crate::resolve::EnumCases) -> String {
    let mut docs = String::from("The signed ordinal tag selects the active enum case.");
    if let Some(mutable) = cases.borrow {
        docs.push_str(" The receiver borrow bounds the lifetime of the entire enum.");
        if mutable {
            docs.push_str(" A borrowed case grants its declared access without transferring ownership. A mutable case requires exclusive target access.");
        } else {
            docs.push_str(" A borrowed case grants shared target access without transferring ownership.");
        }
    }
    if cases.shared_owner {
        docs.push_str(" An owning case transfers one strong reference to the caller.");
        if cases.borrow.is_some() {
            docs.push_str(" A `ComArc` moved out of that case can outlive the receiver.");
        }
    }
    docs
}

/// Generates output-slot documentation for one lowered return value.
fn raw_vtable_return_docs(ok: &AbiReturn) -> Vec<proc_macro2::TokenStream> {
    match &ok.kind {
        AbiReturnKind::ScopedBorrow { direct: true, mutable, .. } => vec![literal_doc(
            format!(
                "The success case grants {} to the declared interface until the callback returns.",
                borrow_access(*mutable)
            ),
            ok.rust_ty.span(),
        )],
        AbiReturnKind::ScopedBorrow { mutable, .. } => {
            let access = borrow_access(*mutable);
            vec![literal_doc(
                format!(
                    "The ordinal tag selects the active enum case. A borrowed case supplies the exact interface with its declared access until the callback returns. The cases can require {access}."
                ),
                ok.rust_ty.span(),
            )]
        }
        AbiReturnKind::Void => {
            vec![quote! {
                #[doc = "On success, no output value is written."]
            }]
        }
        AbiReturnKind::Plain => {
            let abi_ty = &ok.abi_ty;
            vec![literal_doc(
                format!("The success payload is `{abi_ty}`.", abi_ty = abi_ty.to_token_stream()),
                ok.rust_ty.span(),
            )]
        }
        AbiReturnKind::BorrowedResult { mutable, .. } => {
            let access = borrow_access(*mutable);
            vec![literal_doc(
                format!(
                    "A present pair supplies the exact interface and provides {access} without transferring ownership. Keep the receiver borrow active until the last use of the returned reference. A successful required result has two non-null pointers."
                ),
                ok.rust_ty.span(),
            )]
        }
        AbiReturnKind::Tagged { cases, .. } => vec![literal_doc(
            format!("The success payload is `{}`. {}", ok.abi_ty.to_token_stream(), tagged_result_docs(*cases)),
            ok.rust_ty.span(),
        )],
        AbiReturnKind::Owned(owner) => {
            let physical = ok.abi_ty.to_token_stream();
            let native = ok.rust_ty.to_token_stream();
            let contract = returned_ownership(*owner);
            vec![literal_doc(
                format!("The success payload is `{physical}` for `{native}`. {contract}"),
                ok.rust_ty.span(),
            )]
        }
    }
}

/// Describes the target access carried by a borrowed result pair.
fn borrow_access(mutable: bool) -> &'static str {
    if mutable { "exclusive target access" } else { "shared target access" }
}

/// Generates rustdoc for a safe trait method or smart-pointer forwarding method.
pub(crate) fn safe_method_docs(trait_ident: &Ident, method: &AbiMethod, nc: &syn::Path) -> Vec<proc_macro2::TokenStream> {
    let method_ident = &method.ident;
    let arg_docs = method.args.iter().flat_map(|arg| safe_arg_docs(arg, nc, method.fallible));
    let wrapper_doc = match &method.ok.kind {
        AbiReturnKind::ScopedBorrow { .. } => unreachable!("scoped marker helpers have their own docs"),
        AbiReturnKind::Void => quote! {
            #[doc = "This wrapper calls the native void method with no result slot."]
        },
        AbiReturnKind::Plain | AbiReturnKind::Tagged { .. } | AbiReturnKind::Owned(_) | AbiReturnKind::BorrowedResult { .. } => quote! {
            #[doc = "This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return."]
        },
    };
    let return_docs = safe_return_docs(&method.ok);
    let status_doc = if method.fallible {
        quote! { #[doc = "A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers."] }
    } else {
        quote! { #[doc = "Panics on a checked preparation or completion error. The provider must deliver a valid value. A detected breach inside its native thunk terminates without unwinding."] }
    };

    let leading_doc = literal_doc(
        format!("Calls [`{trait_ident}::{method_ident}`] through the generated COM ABI vtable."),
        method_ident.span(),
    );

    vec![quote! {
        #[doc = ""]
        #leading_doc
        #[doc = ""]
        #wrapper_doc
        #status_doc
        #(#arg_docs)*
        #[doc = ""]
        #(#return_docs)*
    }]
}

/// Describes safe-wrapper ownership and bounds for one source-level argument.
pub(super) fn safe_arg_docs(arg: &AbiArg, nc: &syn::Path, fallible: bool) -> Vec<proc_macro2::TokenStream> {
    let ident = &arg.ident;
    match &arg.kind {
        AbiArgKind::OwnerBorrow { source, .. } => vec![literal_doc(
            format!(
                "- `{ident}` supplies a call-scoped `{}` while the original credit remains with its owner.",
                source.wrapper()
            ),
            ident.span(),
        )],
        AbiArgKind::ComBox => vec![literal_doc(
            format!("- `{ident}` moves one exclusive owner. It is consumed even if preparation or dispatch fails."),
            ident.span(),
        )],
        AbiArgKind::BorrowedValue { .. } => vec![literal_doc(
            format!("- `{ident}` borrows its exact generated message representation; the receiver acquires owned fields before retaining data."),
            ident.span(),
        )],
        AbiArgKind::Plain | AbiArgKind::TaggedBorrow { .. } => {
            let rust_ty = &arg.rust_ty;
            vec![literal_doc(
                format!("- `{ident}` is passed by value as `{rust_ty}`.", rust_ty = rust_ty.to_token_stream()),
                ident.span(),
            )]
        }
        AbiArgKind::ComRef { interface_ty, access, .. } => {
            let interface_ty = interface_ty.as_ref();
            let borrow = match access {
                InterfaceBorrow::Shared => "a required shared borrow",
                InterfaceBorrow::Mutable => "a required mutable borrow",
            };
            vec![literal_doc(
                format!(
                    "- `{ident}` is {borrow} of the `{interface_ty}` interface for the call.",
                    interface_ty = interface_ty.to_token_stream()
                ),
                ident.span(),
            )]
        }
        AbiArgKind::CopyFromBufferOffset { element_ty } => {
            let element_ty = element_ty.as_ref();
            vec![literal_doc(
                format!(
                    "- `{ident}` is passed as a safe readable `{element_ty}` buffer plus offset.",
                    element_ty = element_ty.to_token_stream()
                ),
                ident.span(),
            )]
        }
        AbiArgKind::OutputBuffer { element_ty } => {
            let element_ty = element_ty.as_ref();
            let output = if fallible {
                quote! { #nc::NcOutput }
            } else {
                quote! { #nc::PreparedOutput }
            }
            .to_string()
            .replace(' ', "");
            vec![literal_doc(
                format!(
                    "- `{ident}` supplies output storage for `{element_ty}` through [`{output}`]. See its lifecycle contract for acquisition, preparation and publication.",
                    element_ty = element_ty.to_token_stream()
                ),
                ident.span(),
            )]
        }
    }
}

/// Describes unit, copied, or transferred successful return values.
fn safe_return_docs(ok: &AbiReturn) -> Vec<proc_macro2::TokenStream> {
    match &ok.kind {
        AbiReturnKind::ScopedBorrow { .. } => unreachable!("scoped marker helpers have their own docs"),
        AbiReturnKind::Void => {
            vec![quote! {
                #[doc = "On success, returns `()`."]
            }]
        }
        AbiReturnKind::Plain => {
            let rust_ty = &ok.rust_ty;
            vec![literal_doc(
                format!("On success, returns `{rust_ty}` from the ABI out slot.", rust_ty = rust_ty.to_token_stream()),
                ok.rust_ty.span(),
            )]
        }
        AbiReturnKind::BorrowedResult { mutable, .. } => {
            let access = borrow_access(*mutable);
            vec![literal_doc(
                format!("The returned view provides {access} for the lifetime of the receiver borrow."),
                ok.rust_ty.span(),
            )]
        }
        AbiReturnKind::Tagged { cases, .. } => vec![literal_doc(tagged_result_docs(*cases), ok.rust_ty.span())],
        AbiReturnKind::Owned(owner) => {
            let rust_ty = &ok.rust_ty;
            let contract = returned_ownership(*owner);
            vec![literal_doc(
                format!("On success, returns `{rust_ty}`. {contract}", rust_ty = rust_ty.to_token_stream()),
                ok.rust_ty.span(),
            )]
        }
    }
}
