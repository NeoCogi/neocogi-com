//! Generation of interface markers, vtables, thunks, wrappers and ancestry.
//!
//! A validated trait is lowered into an interface marker and `repr(C)` method table,
//! per-implementor thunk table, one borrowed Rust method wrapper and an exact
//! identity chain. The wrapper is the sole safe Rust-to-ABI lowering
//! surface, so pointer ownership, buffer bounds, and documentation stay aligned.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use neocogi_com::NcComInterfaceCompanion as Companion;
use syn::Result;

use crate::codegen::method_docs::{literal_doc, raw_vtable_method_docs, safe_method_docs};
use crate::Threading;
use crate::codegen::threading_mode;
mod scoped_result;

use crate::codegen::model::{AbiArgKind, AbiMethod, AbiReceiver, AbiReturnKind, InterfaceBorrow, InterfacePlan, OwnerReturnKind};
use crate::codegen::util::{checked_u32_len, guid_tokens, private_ident, PrivateNames, interface_companion_ident};

/// Physical public prefix selected by the interface's ordered base list.
/// Emission and source admission share this policy; only local method slots
/// occupy the selected prefix's field namespace.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InterfaceVTablePrefix {
    /// Root interfaces begin with the common identity table.
    Unknown,
    /// Derived interfaces begin with their first base's complete table.
    Base,
}

impl InterfaceVTablePrefix {
    /// Selects the physical prefix without inspecting or allocating Rust syntax.
    pub const fn select(has_base: bool) -> Self {
        if has_base { Self::Base } else { Self::Unknown }
    }

    /// Public field spelling used by table definitions and their initializers.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Base => "base",
        }
    }
}

/// Separately emitted contract and implementation support for built-in interfaces.
///
/// Core owns the ABI and safe wrappers. The facade owns generated object thunks,
/// whose concrete storage and implementation-local borrows stay inside the allocator.
pub struct InterfaceExpansion {
    /// Traits, markers, wrappers and identities, using only allocation-free core types.
    pub abi: proc_macro2::TokenStream,
    /// Concrete-implementation projections and thunks, using facade object support.
    pub implementation: proc_macro2::TokenStream,
}

/// Selects the owning implementation dispatch and the caller's typed support path.
pub(crate) fn expand_interface_parts_with_path(plan: InterfacePlan, nc: &syn::Path) -> Result<InterfaceExpansion> {
    expand_parts(plan, ReceiverStorage::Owned, nc)
}

/// Built-in format adapters borrow their caller's state without granting ownership.
pub(crate) fn expand_scoped_interface_parts(plan: InterfacePlan, nc: &syn::Path) -> Result<InterfaceExpansion> {
    if !matches!(plan.threading, Threading::Local)
        || plan.bases.len() > 1
        || plan
            .methods
            .iter()
            .any(|method| !matches!(method.receiver, AbiReceiver::Mutable) || matches!(method.ok.kind, AbiReturnKind::BorrowedResult { .. }))
    {
        return Err(syn::Error::new_spanned(
            &plan.name,
            "scoped adapters require thread-local interfaces with one physical base at most and mutable methods",
        ));
    }
    expand_parts(plan, ReceiverStorage::Scoped, nc)
}

#[test]
fn stack_adapter_rejects_signed_worker_permissions() {
    use std::path::Path;
    let module = crate::parse_module(
        Path::new("proof/scope.ncidl"),
        "interface ISerializer: builtins::Send + builtins::Sync { fn write(&mut self); }",
    )
    .unwrap();
    let graph = crate::resolve_modules(vec![module]).unwrap();
    let failure = crate::generate::generate_scoped_serialization_adapters(&graph, "proof.scope").unwrap_err();
    assert!(
        failure
            .to_string()
            .contains("scoped adapters require thread-local interfaces with one physical base at most and mutable methods")
    );
}

/// How the method thunk borrows the implementation's receiver.
#[derive(Clone, Copy)]
enum ReceiverStorage {
    /// Ordinary owner-backed implementations recover the caller's declared borrow.
    Owned,
    /// A nonretainable format session borrows stack-owned state for one operation.
    Scoped,
}

/// Uses one lowering path for wire checks and either storage lifetime.
fn expand_parts(plan: InterfacePlan, dispatch: ReceiverStorage, nc: &syn::Path) -> Result<InterfaceExpansion> {
    let InterfacePlan {
        name,
        visibility: vis,
        docs,
        id,
        signature,
        threading: requirement,
        bases: interface_paths,
        inherited_projections,
        scoped_prefixes,
        requires_exclusive,
        mut methods,
    } = plan;
    let declarations = methods.iter().map(|method| super::method_declaration_with_path(method, nc));
    // These thread bounds govern implementation types, marker auto traits, handle
    // construction and interface selection.
    let worker_traits = super::util::threading_traits(requirement)
        .into_iter()
        .filter(|(_, required)| *required)
        .map(|(auto_trait, _)| quote! { ::core::marker::#auto_trait })
        .collect::<Vec<_>>();
    let marker = if worker_traits.is_empty() {
        quote! { *mut () }
    } else {
        quote! { dyn #(#worker_traits)+* }
    };
    let mut implementation_bounds = interface_paths.iter().map(|path| quote! { #path }).collect::<Vec<_>>();
    implementation_bounds.extend(worker_traits.iter().cloned());
    let supertraits = if implementation_bounds.is_empty() {
        quote! {}
    } else {
        quote! { : #(#implementation_bounds)+* }
    };
    let input = quote! { #(#docs)* #vis trait #name #supertraits { #(#declarations)* } };
    // All authored syntax is known before introducing implementation/wrapper binders or
    // executable locals. The same spelling policy survives printing/reparsing.
    let mut names = PrivateNames::new(quote! { #input #nc });
    let implementation = names.fresh("__NcImplementation");
    let source_type = names.fresh("__NcSource");
    let value_ident = names.binding("__nc_dispatch_value");
    for method in &mut methods {
        for (position, argument) in method.args.iter_mut().enumerate() {
            argument.binding = names.binding_family(&format!("__nc_arg_{position}"), &["", "_offset", "_len", "_ptr", "_values", "_written"]);
        }
    }
    // Private locals cannot capture authored const expressions in value types.
    let this_local = names.binding("__nc_this");
    let status_local = names.binding("__nc_status");
    let value_local = names.binding("__nc_value");
    let raw_local = names.binding("__nc_raw");
    let result_local = names.binding("__nc_result");
    let values_local = names.binding("__nc_values");
    let writer_local = names.binding("__nc_writer");
    let output_local = names.binding("__nc_out");
    let scoped_context = names.binding("__nc_scoped_context");
    let scoped_abi_callback = names.binding("__nc_scoped_abi_callback");
    let scoped_call = names.binding("__nc_scoped_call");
    let identity_local = names.binding("__nc_identity");
    let trait_ident = &name;
    // Implicit format captures do not pass Ident fragments to quote's span
    // inference. Keep each derived public name anchored to the source trait,
    // including when the trait comes from an OUT_DIR include.
    let abi_ident = interface_companion_ident(trait_ident, Companion::Abi);
    let vtable_ident = interface_companion_ident(trait_ident, Companion::VTable);
    let vtable_for_ident = interface_companion_ident(trait_ident, Companion::VTableFor);
    let wrapper_ident = interface_companion_ident(trait_ident, Companion::Wrapper);
    let threading = threading_mode(requirement, nc);
    let guid = guid_tokens(id, nc)?;
    let assigned_signature = syn::LitByteStr::new(&signature, trait_ident.span());
    // Bases already name bound supplying projections. Their first entry is the
    // physical prefix; the remainder require sibling views of the same object.
    let base = interface_paths.first();
    let prefix = syn::Ident::new(InterfaceVTablePrefix::select(base.is_some()).name(), trait_ident.span());
    // The first supertrait supplies the physical prefix. Every later one is
    // a required sibling projection; all refer to the same owned Rust value.
    let required_implementations = interface_paths
        .iter()
        .map(|path| generated_path(path, Companion::VTableFor))
        .collect::<Vec<_>>();
    let required_abis = interface_paths.iter().map(|path| generated_path(path, Companion::Abi)).collect::<Vec<_>>();
    let projection_count = inherited_projections.len() + 1;
    checked_u32_len(projection_count, trait_ident.span(), "interface projection count")?;
    let mut inherited_identities = Vec::new();
    let mut inherited_entries = Vec::new();
    for projection in inherited_projections {
        let entry = projection.entry;
        let parent_abi = required_abis
            .get(projection.direct)
            .ok_or_else(|| syn::Error::new_spanned(trait_ident, "projection has no supplying base"))?;
        let parent_implementation = &required_implementations[projection.direct];
        let identity = quote! { #parent_abi::INTERFACE_CHAIN[#entry] };
        inherited_entries.push(quote! { #parent_implementation::<#implementation>::INTERFACE_TABLE[#entry].checked_contract(#identity) });
        inherited_identities.push(identity);
    }
    let mut prefix_field = quote! {
        /// Common exact interface identity.
        pub #prefix: #nc::IUnknownVTable,
    };
    let mut prefix_value = quote! {
        #prefix: #nc::IUnknownVTable { interface_id: #identity_local },
    };
    let mut wrapper_base = quote! {};
    if let Some(base) = base {
        let base_abi = generated_path(base, Companion::Abi);
        let base_vtable_for = generated_path(base, Companion::VTableFor);
        prefix_field = quote! {
            /// Complete inherited table selected by the checked base marker.
            /// The implementation constructor must produce this exact associated type.
            pub #prefix: <#base_abi as #nc::ComInterface>::VTable,
        };
        prefix_value = quote! { #prefix: #base_vtable_for::<#implementation>::with_identity(#identity_local), };
        wrapper_base = quote! {
            impl ::core::ops::Deref for #wrapper_ident {
                type Target = <#base_abi as #nc::ComRustInterface>::Wrapper;
                fn deref(&self) -> &Self::Target {
                    // SAFETY: the checked first base supplies the physical table
                    // prefix. Its marker selects the wrapper, independent of an
                    // unrelated reexported BaseWrapper. The result borrows the same pair.
                    <#base_abi as #nc::ComRustInterface>::__nc_wrapper_ref(
                        unsafe { self.__nc_pointer.prefix::<#base_abi>() }
                    )
                }
            }

            impl ::core::ops::DerefMut for #wrapper_ident {
                fn deref_mut(&mut self) -> &mut Self::Target {
                    // SAFETY: the same checked prefix proof, retaining this
                    // exclusive reborrow and selecting the base's signed permissions.
                    <#base_abi as #nc::ComRustInterface>::__nc_wrapper_mut(
                        unsafe { self.__nc_pointer.prefix_mut::<#base_abi>() }
                    )
                }
            }
        };
    }

    // Both the raw slot and its thunk use the same output argument plan.
    let method_fields = methods.iter().map(|method| {
        let method_ident = &method.ident;
        let source_docs = &method.doc_attrs;
        let docs = raw_vtable_method_docs(trait_ident, method);
        let abi_args = method.args.iter().flat_map(raw_vtable_arg_params);
        let native_return = native_return(nc, method);
        let out_param = output_parameters(nc, method, &output_local, &scoped_context, &scoped_abi_callback);
        quote! {
            #(#source_docs)*
            #(#docs)*
            // The flattened slot is the contract's actual C calling convention.
            // An extra alias would add a generated name solely to disguise it.
            #[allow(clippy::type_complexity, reason = "Raw vtable slots retain the exact flattened IDL ABI.")]
            pub #method_ident: unsafe extern "C" fn(
                #this_local: *mut ::core::ffi::c_void,
                #(#abi_args,)*
                #out_param
            ) #native_return,
        }
    });

    // A thunk adapts one C ABI vtable call back into the Rust trait method.
    // It accesses the owning generated storage directly through the handle's
    // opaque `object` pointer, then asks `ComObject` for the concrete Rust
    // value under the caller's established liveness and access. Panics are
    // intentionally not caught here; the non-unwind C ABI boundary follows
    // Rust's normal panic and ABI unwind rules.
    let thunks = methods.iter().map(|method| {
        let method_ident = &method.ident;
        let source_docs = &method.doc_attrs;
        let thunk_ident = format_ident!("{method_ident}_thunk", span = method_ident.span());
        // Argument bindings are positional and distinct from dispatch helpers.
        // Mixed-site spans additionally isolate ordinary macro expansion.
        let params = method.args.iter().flat_map(raw_vtable_arg_params);
        // Callback delivery retains its status protocol. On an ordinary
        // call every returning path must initialize the declared result.
        let scoped = matches!(method.ok.kind, AbiReturnKind::ScopedBorrow { .. });
        let reject = if scoped {
            quote! { return #status_local.normalize_error() }
        } else if method.fallible {
            quote! {{
                // SAFETY: the caller grants fresh, exclusive result storage.
                unsafe { #nc::ValueResult::write_err(#output_local, #status_local.normalize_error()); }
                return;
            }}
        } else {
            // The non-unwinding C entry point cannot return an invented result.
            quote! { ::core::panic!("plain COM provider broke its delivery contract: {:?}", #status_local) }
        };
        // Even a rejected earlier argument must leave every prefix unpublished.
        let clear_counts = method.args.iter().filter_map(|arg| {
            let AbiArgKind::OutputBuffer { .. } = &arg.kind else {
                return None;
            };
            let written = buffer_written_ident(&arg.binding);
            Some(quote! { unsafe { *#written = 0; } })
        });
        // Each by-value ComBox parameter already owns its input when the thunk
        // starts. Rust drops these locals on any subsequent conversion error.
        let arg_conversions = method.args.iter().map(|arg| match &arg.kind {
            AbiArgKind::ComBox => quote! {},
            AbiArgKind::OwnerBorrow { source, interface_ty } => {
                let ident = &arg.binding;
                let wrapper = format_ident!("{}", source.wrapper());
                quote! {
                    // SAFETY: the declared slot keeps its owning source live
                    // and the checked import confirms the exact view.
                    let #ident = match unsafe { #nc::#wrapper::<#interface_ty>::try_from_raw(#ident) } {
                        ::core::result::Result::Ok(#value_local) => #value_local,
                        ::core::result::Result::Err(#status_local) => #reject,
                    };
                }
            }
            AbiArgKind::BorrowedValue { value_ty, .. } => {
                let ident = &arg.binding;
                quote! {
                    // SAFETY: the caller keeps the concrete wire record and
                    // the shared handles it borrows live through this call.
                    let #ident = unsafe { #nc::NcValueRef::<#value_ty>::from_wire(&*#ident) };
                }
            }
            AbiArgKind::Plain => {
                let ident = &arg.binding;
                let ty = &arg.rust_ty;
                quote! {
                    // SAFETY: copied wire storage is initialized; restricted fields are validated here.
                    let #ident = match unsafe { #nc::decode_inline::<#ty>(&#ident) } {
                        ::core::result::Result::Ok(#value_local) => #value_local, ::core::result::Result::Err(#status_local) => #reject,
                    };
                }
            }
            AbiArgKind::TaggedBorrow { .. } => {
                let ident = &arg.binding;
                quote! {
                    // SAFETY: The caller keeps the active interface borrow live through dispatch.
                    let #ident = match unsafe { #ident.__nc_decode() } {
                        ::core::result::Result::Ok(#value_local) => #value_local,
                        ::core::result::Result::Err(#status_local) => #reject,
                    };
                }
            }
            AbiArgKind::CopyFromBufferOffset { element_ty } => {
                let ident = &arg.binding;
                let offset = buffer_offset_ident(ident);
                let len = buffer_len_ident(ident);
                let ptr = buffer_ptr_ident(ident);
                let values = buffer_values_ident(ident);
                quote! {
                    // SAFETY: the producer supplies live, aligned storage and valid wire values.
                    // A direct borrow also requires the matching layout proof.
                    let #values = match unsafe { #nc::DecodedInput::<#element_ty>::from_call(#ptr, #len) } {
                        ::core::result::Result::Ok(#values_local) => #values_local,
                        ::core::result::Result::Err(#status_local) => #reject,
                    };
                    let #ident = #nc::NcCopyFromBufferOffset::new(#offset, #values.as_slice());
                }
            }
            AbiArgKind::OutputBuffer { element_ty } => {
                let ident = &arg.binding;
                let offset = buffer_offset_ident(ident);
                let len = buffer_len_ident(ident);
                let ptr = buffer_ptr_ident(ident);
                let values = buffer_values_ident(ident);
                quote! {
                    let mut #values = 0_u64;
                    // SAFETY: raw caller grants exclusive uninitialized wire
                    // capacity. No old destination field is read or decoded.
                    let #ident = match unsafe { #nc::NcOutputWriter::<#element_ty>::from_call(#offset, #ptr, #len, &mut #values) } {
                        ::core::result::Result::Ok(#writer_local) => #writer_local,
                        ::core::result::Result::Err(#status_local) => #reject,
                    };
                }
            }
            AbiArgKind::ComRef { interface_ty, access } => {
                let ident = &arg.binding;
                let interface_ty = interface_ty.as_ref();
                let handle = match access {
                    InterfaceBorrow::Shared => quote! { ComRef },
                    InterfaceBorrow::Mutable => quote! { ComMut },
                };
                quote! {
                    // SAFETY: A present pair stays live with the exact declared
                    // access for the entire duration of this call.
                    let #ident = unsafe { #nc::#handle::<#interface_ty>::from_raw(#ident) };
                }
            }
        });
        // Implementation writes are already encoded directly into caller capacity.
        // Publish every prefix only after the return value also encoded successfully.
        let buffer_publication = method
            .args
            .iter()
            .filter_map(|arg| {
                let AbiArgKind::OutputBuffer { .. } = &arg.kind else {
                    return None;
                };
                let values = buffer_values_ident(&arg.binding);
                let written = buffer_written_ident(&arg.binding);
                Some(quote! { unsafe { *#written = #values; } })
            })
            .collect::<Vec<_>>();
        let arg_names = method.args.iter().map(|arg| &arg.binding);
        let native_return = native_return(nc, method);
        let out_param = output_parameters(nc, method, &output_local, &scoped_context, &scoped_abi_callback);
        // Only the success case transfers a value and publishes prefixes.
        let encode = match &method.ok.kind {
            AbiReturnKind::Void | AbiReturnKind::Plain => quote! {},
            AbiReturnKind::ScopedBorrow { direct: true, .. } => quote! { #value_local.as_raw() },
            AbiReturnKind::Tagged { .. } | AbiReturnKind::ScopedBorrow { .. } => {
                let wire = &method.ok.abi_ty;
                quote! { #wire::__nc_encode(#value_local) }
            }
            AbiReturnKind::BorrowedResult { .. } => quote! { #value_local.as_raw() },
            AbiReturnKind::Owned(OwnerReturnKind::Arc) if method.fallible => quote! { #value_local.into_raw() },
            AbiReturnKind::Owned(_) => quote! { #value_local },
        };
        let encode = match &method.ok.kind {
            AbiReturnKind::Tagged { .. } | AbiReturnKind::ScopedBorrow { direct: false, .. } => {
                let error = if scoped {
                    quote! { return #scoped_call.finish(#status_local.normalize_error()) }
                } else {
                    reject.clone()
                };
                quote! {
                    match #encode {
                        ::core::result::Result::Ok(#raw_local) => #raw_local,
                        ::core::result::Result::Err(#status_local) => #error,
                    }
                }
            }
            _ => encode,
        };
        let deliver = |wire: TokenStream| {
            if scoped {
                // SAFETY: the provider's continuation keeps the selected borrow live
                // through the synchronous native callback, including nested calls.
                quote! { unsafe { #scoped_abi_callback(#scoped_context, #wire); } }
            } else {
                // SAFETY: the caller supplies aligned writable result storage.
                quote! { unsafe { #output_local.write(#wire); } }
            }
        };
        let publish = if matches!(method.ok.kind, AbiReturnKind::Void) {
            quote! { #(#buffer_publication)* }
        } else if matches!(method.ok.kind, AbiReturnKind::Plain) {
            // Encode in the final destination so a large success is never
            // copied through a temporary result union on either error path.
            if method.fallible {
                quote! {
                    match #result_local {
                        #nc::ComResult::Ok(ref #value_local) => {
                            // SAFETY: the slot is exclusive and disjoint from this value.
                            match unsafe { #nc::ValueResult::write_ok(#output_local, #value_local) } {
                                ::core::result::Result::Ok(()) => { #(#buffer_publication)* }
                                ::core::result::Result::Err(#status_local) => {
                                    // SAFETY: encoding failed before the success tag was published.
                                    unsafe { #nc::ValueResult::write_err(#output_local, #status_local.normalize_error()); }
                                }
                            }
                        }
                        #nc::ComResult::Err(#status_local) => {
                            // SAFETY: only the declared error arm is initialized.
                            unsafe { #nc::ValueResult::write_err(#output_local, #status_local); }
                        }
                    }
                }
            } else {
                quote! {
                    // SAFETY: the caller grants a fresh result slot.
                    if let ::core::result::Result::Err(#status_local) =
                        unsafe { #nc::write_inline(#output_local, &#result_local) }
                    { #reject }
                    #(#buffer_publication)*
                }
            }
        } else if method.fallible {
            let success = deliver(quote! { #nc::ValueResult::ok(#raw_local) });
            let failure = deliver(quote! { #nc::ValueResult::err(#status_local) });
            quote! {
                match #result_local {
                    #nc::ComResult::Ok(#value_local) => {
                        let #raw_local = #encode;
                        #success
                        #(#buffer_publication)*
                    }
                    #nc::ComResult::Err(#status_local) => { #failure }
                }
            }
        } else {
            let success = deliver(quote! { #raw_local });
            quote! {
                let #value_local = #result_local;
                let #raw_local = #encode;
                #success
                #(#buffer_publication)*
            }
        };
        let borrow = match dispatch {
            ReceiverStorage::Scoped => quote! { #nc::serialization::scope::ScopedComObject::<#implementation>::borrow_mut(#this_local) },
            ReceiverStorage::Owned => match method.receiver {
                AbiReceiver::Shared => quote! {
                        <#implementation as #nc::ComObject>::borrow_abi_ref(#this_local)
                },
                AbiReceiver::Mutable => quote! {
                        <#implementation as #nc::ComExclusiveObject>::borrow_abi_mut(#this_local)
                },
            },
        };
        let receiver = match dispatch {
            ReceiverStorage::Owned => quote! { #value_ident },
            ReceiverStorage::Scoped => quote! { &mut *#value_ident },
        };
        let receiver_mut = matches!(dispatch, ReceiverStorage::Scoped).then(|| quote! { mut });
        let completion = if matches!(method.ok.kind, AbiReturnKind::ScopedBorrow { .. }) {
            // The implementation calls the callback before its field guard ends.
            quote! {
                #nc::__nc_scoped_implementation(|#scoped_call| {
                    <#implementation as #trait_ident>::#method_ident(#receiver, #(#arg_names,)* |#result_local| {
                        #publish
                        #scoped_call.finish(#nc::NC_OK)
                    })
                })
            }
        } else {
            let invoke = quote! { <#implementation as #trait_ident>::#method_ident(#receiver, #(#arg_names),*) };
            // Stack implementations retain their separate call gate. Owner-backed
            // dispatch has only a short reborrow of the caller's reference.
            let release = matches!(dispatch, ReceiverStorage::Scoped).then(|| quote! { ::core::mem::drop(#value_ident); });
            let binding = (!matches!(method.ok.kind, AbiReturnKind::Void)).then(|| quote! { let #result_local = });
            quote! {
                #binding #invoke;
                #release
                #publish
            }
        };
        quote! {
            #(#source_docs)*
            /// Validates arguments and dispatches through the caller's live target borrow.
            /// Ordinary borrowed results retain the caller's receiver lifetime.
            /// The implementation keeps the borrow valid through scoped delivery.
            ///
            /// # Safety
            /// The interface belongs to the exact live implementation storage. The
            /// receiver and every input must jointly satisfy their declared
            /// lifetime and aliasing contracts through the call and any returned reference.
            /// Non-null pointers are aligned and valid for their declared storage.
            /// Required pointers are present, with absent owner-borrow inputs rejected
            /// by the slot's checked import before it accesses backing.
            /// Each by-value boxed argument transfers a unique owner with its exact live method table.
            unsafe extern "C" fn #thunk_ident(
                #this_local: *mut ::core::ffi::c_void,
                #(#params,)*
                #out_param
            ) #native_return {
                // SAFETY: the receiver is mandatory and live in every typed call.
                let #this_local = unsafe { ::core::ptr::NonNull::new_unchecked(#this_local) };
                // SAFETY: every count has a distinct writable slot on entry.
                #(#clear_counts)*
                #(#arg_conversions)*
                // SAFETY: The paired table identifies the storage. The caller
                // supplies the lifetime and access declared by this receiver.
                let #receiver_mut #value_ident = match unsafe { #borrow } {
                    ::core::result::Result::Ok(#value_local) => #value_local,
                    ::core::result::Result::Err(#status_local) => #reject,
                };
                #completion
            }
        }
    });

    // The vtable is a `const` associated with `IFooVtblFor<T>`, where `T` is the
    // implementing object. Each object/interface pair therefore gets thunks that
    // call the correct concrete Rust type without dynamic Rust dispatch.
    let vtable_entries = methods.iter().map(|method| {
        let method_ident = &method.ident;
        let thunk_ident = format_ident!("{method_ident}_thunk", span = method_ident.span());
        quote! { #method_ident: Self::#thunk_ident }
    });

    // Generate one safe lowering for each source method. Both owning `ComArc`
    // and borrowed `ComRef` handles provide this wrapper by reference, and a derived view
    // dereferences through its generated base views for inherited calls.
    let mut wrapper_methods = Vec::new();
    for method in methods.iter().filter(|method| !matches!(method.ok.kind, AbiReturnKind::ScopedBorrow { .. })) {
        let user_docs = &method.doc_attrs;
        let generated_docs = safe_method_docs(trait_ident, method, nc);
        let body = safe_wrapper_method_body(nc, method, &mut names);
        wrapper_methods.push(quote! { #(#user_docs)* #(#generated_docs)* pub #body });
    }

    let scoped_methods = methods
        .iter()
        .filter_map(|method| scoped_result::marker_method(nc, method, id, &mut names))
        .collect::<Vec<_>>();
    let mut scoped_witnesses = Vec::new();
    if !scoped_methods.is_empty() {
        let iid = proc_macro2::Literal::u128_unsuffixed(u128::from_be_bytes(id.to_uuid_bytes()));
        scoped_witnesses.push(quote! {
            // SAFETY: The declaring marker uses its own complete table.
            unsafe impl #nc::__NcScopedPrefix<#iid> for #abi_ident { type Base = Self; }
        });
    }
    if let Some(base) = base {
        let base_abi = generated_path(base, Companion::Abi);
        for prefix in scoped_prefixes {
            let iid = proc_macro2::Literal::u128_unsuffixed(u128::from_be_bytes(prefix.to_uuid_bytes()));
            scoped_witnesses.push(quote! {
                // SAFETY: Every hop follows the checked first-base physical table.
                // The immediate parent supplies the exact declaring Rust marker.
                unsafe impl #nc::__NcScopedPrefix<#iid> for #abi_ident {
                    type Base = <#base_abi as #nc::__NcScopedPrefix<#iid>>::Base;
                }
            });
        }
    }
    let marker_methods = if scoped_methods.is_empty() {
        quote! {}
    } else {
        quote! {
            impl #abi_ident {
                #(#scoped_methods)*
            }
        }
    };
    let wrapper_items = quote! {
        impl #wrapper_ident {
            #(#wrapper_methods)*
        }

        #wrapper_base
        #marker_methods
        #(#scoped_witnesses)*
    };
    let wrapper_imports = names.binding_imports_for(&wrapper_items);
    let marker_doc = literal_doc(
        format!("Interface marker for [`{trait_ident}`]; handles carry its object/table pair."),
        trait_ident.span(),
    );
    let table_doc = literal_doc(format!("C-compatible vtable for [`{trait_ident}`]."), trait_ident.span());
    let wrapper_doc = literal_doc(format!("Borrowed Rust method wrapper for [`{trait_ident}`]."), trait_ident.span());
    let tagged_wires = methods.iter().flat_map(|method| {
        let arguments = method.args.iter().filter_map(|arg| match &arg.kind {
            AbiArgKind::TaggedBorrow { wire } => Some(wire),
            _ => None,
        });
        let result = match &method.ok.kind {
            AbiReturnKind::Tagged { wire, .. } | AbiReturnKind::ScopedBorrow { wire, .. } => Some(wire),
            _ => None,
        };
        arguments.chain(result)
    });
    let checks = methods.iter().map(|method| check_method_codecs(nc, method));
    let abi = quote! {
        #(#tagged_wires)*
        #(#checks)*
        #input

        // The marker gives ComRaw/ComArc their static interface contract.
        // No IFooAbi instance is stored in the object allocation.
        #marker_doc
        #vis struct #abi_ident {
            _never: ::core::convert::Infallible,
            _worker_traits: ::core::marker::PhantomData<#marker>,
        }

        // SAFETY: each Send or Sync requirement of the target is an actual
        // Rust trait bound on the source.
        unsafe impl<#source_type: ?Sized #( + #worker_traits)*> #nc::__NcSupportedBy<#source_type> for #abi_ident {}

        // Vtables start with the `IUnknown` function table, then append the
        // interface-specific methods in source order.
        #[repr(C)]
        #table_doc
        #vis struct #vtable_ident {
            #prefix_field
            #(#method_fields)*
        }

        // SAFETY: The generated table has the common IUnknownVTable prefix,
        // exact identity, and thunks accepting the matching object allocation.
        // The marker carries the IDL-assigned contract and threading mode.
        unsafe impl #nc::ComInterface for #abi_ident {
            const INTERFACE_ID: #nc::NcInterfaceId =
                #nc::NcInterfaceId::new(#guid, #nc::NcAbiDigest::from_static(#assigned_signature));
            type VTable = #vtable_ident;
            const THREADING: #nc::NcAbiThreadingMode = #threading;
        }

        // Opaque core storage is itself unsized. Even code in this generated
        // module cannot swap its inner field and replace the borrowed pair.
        #[repr(transparent)]
        #wrapper_doc
        #vis struct #wrapper_ident {
            /// Object and method-table pointers borrowed from the caller's live handle.
            __nc_pointer: #nc::ComInterfacePointer<#abi_ident>,
        }

        // SAFETY: the wrapper is transparent over the opaque zero-tail storage;
        // both hooks preserve its exact borrow and metadata.
        // The ancestry and the advertised implementation tables use the same chain.
        unsafe impl #nc::ComRustInterface for #abi_ident {
            type Wrapper = #wrapper_ident;
            const __NC_INTERFACE_CHAIN: &'static [#nc::NcInterfaceId] = &Self::INTERFACE_CHAIN;

            fn __nc_wrapper_ref(
                pointer: &#nc::ComInterfacePointer<Self>,
            ) -> &Self::Wrapper {
                // SAFETY: concrete transparent DST wrappers share zero-tail metadata.
                unsafe { &*(::core::ptr::from_ref(pointer) as *const #wrapper_ident) }
            }

            fn __nc_wrapper_mut(
                pointer: &mut #nc::ComInterfacePointer<Self>,
            ) -> &mut Self::Wrapper {
                // SAFETY: same layout/metadata proof within the exclusive source borrow.
                unsafe { &mut *(::core::ptr::from_mut(pointer) as *mut #wrapper_ident) }
            }
        }

        const _: () = {
            #wrapper_imports
            #wrapper_items
        };

        impl #abi_ident {
            /// Distinct projections in derived-first, declared-parent order.
            /// Shared ancestors occur once; repeated identities must have the same ABI.
            pub const INTERFACE_CHAIN: [#nc::NcInterfaceId; #projection_count] =
                [<Self as #nc::ComInterface>::INTERFACE_ID, #(#inherited_identities,)*];
        }

    };
    let object_bound = match dispatch {
        ReceiverStorage::Owned if requires_exclusive => quote! { + #nc::ComExclusiveObject },
        ReceiverStorage::Owned => quote! { + #nc::ComObject },
        ReceiverStorage::Scoped => quote! {},
    };
    let interface_table = match dispatch {
        ReceiverStorage::Owned => quote! {
            /// Distinct interface entries in the identity chain order.
            /// T fixes each vtable's implementation; entries own no object state.
            pub const INTERFACE_TABLE: [#nc::ComInterfaceTableEntry<#implementation>; #projection_count] = {
                // Each supplying implementation must build the table type selected
                // by its marker, including when a facade reexports companions.
                #(
                    let _: fn(&'static #nc::NcInterfaceId) -> <#required_abis as #nc::ComInterface>::VTable =
                        #required_implementations::<#implementation>::with_identity;
                )*
                [
                    // SAFETY: the generated complete prefix-compatible table
                    // implements this exact identity for T's allocation.
                    unsafe { #nc::ComInterfaceTableEntry::new(<#abi_ident as #nc::ComInterface>::INTERFACE_ID,
                        &Self::VTABLE as *const #vtable_ident as *const #nc::IUnknownVTable) },
                    #(#inherited_entries,)*
                ]
            };

        },
        ReceiverStorage::Scoped => quote! {},
    };
    let (raw_table_visibility, borrow_mut) = match dispatch {
        ReceiverStorage::Owned => (quote! { pub }, quote! {}),
        ReceiverStorage::Scoped => (
            quote! { pub(crate) },
            quote! {
                /// Borrows the scope's local interface mutably for the lifetime of `scope`.
                pub fn borrow_mut(
                    scope: &mut #nc::serialization::scope::ScopedComObject<#implementation>,
                ) -> #nc::ComMut<'_, #abi_ident> {
                    // SAFETY: this generated table dispatches through the scope's
                    // exact implementation type and guards its local mutable storage.
                    unsafe { scope.interface(&Self::VTABLE) }
                }
            },
        ),
    };
    let implementation_items = quote! {
        impl<#implementation> #vtable_for_ident<#implementation>
        where
            #implementation: #trait_ident #object_bound,
        {
            #interface_table
            #borrow_mut

            /// Table for a standalone projection of this interface.
            #raw_table_visibility const VTABLE: #vtable_ident = Self::with_identity(&<#abi_ident as #nc::ComInterface>::INTERFACE_ID);

            /// Builds an inherited prefix advertising the actual outer projection.
            #raw_table_visibility const fn with_identity(#identity_local: &'static #nc::NcInterfaceId) -> #vtable_ident {
                #vtable_ident {
                    #prefix_value
                    #(#vtable_entries,)*
                }
            }

            #(#thunks)*
        }
    };
    let implementation_imports = names.binding_imports_for(&implementation_items);
    let implementation = quote! {
        #[doc(hidden)]
        /// Statically typed vtable and lifecycle adapters for one implementation type.
        #vis struct #vtable_for_ident<#implementation>(
            /// Associates dispatch with T without allocating or owning a value.
            ::core::marker::PhantomData<#implementation>
        );

        const _: () = {
            #implementation_imports
            #implementation_items
        };
    };
    Ok(InterfaceExpansion { abi, implementation })
}

/// Enforce conversion guarantees even for independently supplied bindings.
/// Both peers compile the callable contract. Plain readable slices must
/// borrow directly because allocating in the provider can fail after entry.
fn check_method_codecs(nc: &syn::Path, method: &AbiMethod) -> TokenStream {
    let copied = |ty: &syn::Type| {
        if method.fallible {
            quote! { ::core::assert!(<#ty as #nc::ComValue>::INLINE, "matched ABI requires an inline codec"); }
        } else {
            quote! { ::core::assert!(<#ty as #nc::ComValue>::INFALLIBLE_INLINE, "plain method requires an infallible inline codec"); }
        }
    };
    let tagged = |ty: &syn::Type| {
        if method.fallible {
            quote! { ::core::assert!(#ty::__NC_INLINE, "matched enum requires inline fields"); }
        } else {
            quote! { ::core::assert!(#ty::__NC_INFALLIBLE, "plain method requires infallible enum fields"); }
        }
    };
    let mut checks = TokenStream::new();
    for arg in &method.args {
        match &arg.kind {
            AbiArgKind::Plain => checks.extend(copied(&arg.rust_ty)),
            AbiArgKind::TaggedBorrow { .. } => checks.extend(tagged(&arg.abi_ty)),
            AbiArgKind::CopyFromBufferOffset { element_ty } => {
                checks.extend(copied(element_ty));
                if !method.fallible {
                    checks.extend(quote! {
                        ::core::assert!(<#element_ty as #nc::ComValue>::BORROW_MATCHED_ABI_REPR,
                            "converted input slices require ComResult<..., Status>");
                    });
                }
            }
            AbiArgKind::OutputBuffer { element_ty } => checks.extend(copied(element_ty)),
            AbiArgKind::BorrowedValue { value_ty, inline: true } => checks.extend(copied(value_ty)),
            AbiArgKind::ComBox | AbiArgKind::OwnerBorrow { .. } | AbiArgKind::ComRef { .. } | AbiArgKind::BorrowedValue { inline: false, .. } => {}
        }
    }
    match &method.ok.kind {
        AbiReturnKind::Plain => checks.extend(copied(&method.ok.rust_ty)),
        AbiReturnKind::Tagged { .. } | AbiReturnKind::ScopedBorrow { direct: false, .. } => checks.extend(tagged(&method.ok.abi_ty)),
        AbiReturnKind::ScopedBorrow { direct: true, .. } | AbiReturnKind::Void | AbiReturnKind::Owned(_) | AbiReturnKind::BorrowedResult { .. } => {}
    }
    if checks.is_empty() {
        checks
    } else {
        quote! { const _: () = { #checks }; }
    }
}

/// Only a scoped callback can be refused without delivering a value.
/// Ordinary methods return void and write the declared wire on every return.
fn native_return(nc: &syn::Path, method: &AbiMethod) -> TokenStream {
    match method.ok.kind {
        AbiReturnKind::ScopedBorrow { .. } => quote! { -> #nc::NcStatus },
        _ => TokenStream::new(),
    }
}

/// Emits one physical result contract for both sides of dispatch.
fn output_parameters(nc: &syn::Path, method: &AbiMethod, output: &syn::Ident, context: &syn::Ident, callback: &syn::Ident) -> TokenStream {
    let wire = method.wire_type(nc);
    match method.ok.kind {
        AbiReturnKind::Void => quote! {},
        AbiReturnKind::ScopedBorrow { .. } => scoped_result::raw_parameters(nc, &wire, context, callback),
        _ => quote! { #output: *mut #wire, },
    }
}

/// Determines how a checked operation reaches the declared error arm.
enum ErrorOrigin {
    /// The outer tag selects an application error, including zero or positive data.
    Delivery,
    /// An adapter could not prepare an argument or acquire a proposed result.
    Adapter,
}

/// Normalize only in the error arm. Mapping the complete Result first can
/// materialize an additional full-size array on unoptimized caller stacks.
fn fallible_value(nc: &syn::Path, names: &mut PrivateNames, expression: TokenStream, origin: ErrorOrigin) -> TokenStream {
    let ok = names.binding("__nc_ok");
    let error = names.binding("__nc_error");
    let status = match origin {
        ErrorOrigin::Delivery => quote! { #error },
        ErrorOrigin::Adapter => quote! { #error.normalize_error() },
    };
    quote! {
        match #expression {
            ::core::result::Result::Ok(#ok) => #ok,
            ::core::result::Result::Err(#error) => return #nc::ComResult::Err(#status),
        }
    }
}

/// Local preparation and acquisition use adapter errors. Normalize them
/// before they can enter the public result, on both sides of dispatch.
fn checked(nc: &syn::Path, method: &AbiMethod, names: &mut PrivateNames, expression: TokenStream) -> TokenStream {
    if method.fallible {
        fallible_value(nc, names, expression, ErrorOrigin::Adapter)
    } else {
        quote! { (#expression).expect("infallible COM method failed") }
    }
}

/// Emits the sole safe Rust-to-ABI body for one generated interface method.
///
/// `ComArc` and `ComRef` both dereference to the wrapper containing this
/// body. Derived wrappers also dereference to their base wrapper, so one
/// emitted implementation serves owned, borrowed, and inherited calls.
/// Ownership moves when the native call begins.
fn safe_wrapper_method_body(nc: &syn::Path, method: &AbiMethod, names: &mut PrivateNames) -> proc_macro2::TokenStream {
    // Private locals cannot capture authored const expressions in value types.
    let this_local = names.binding("__nc_this");
    let result_local = names.binding("__nc_result");
    let output_local = names.binding("__nc_out");
    let method_ident = &method.ident;
    let args = method.args.iter().map(|arg| {
        let ident = &arg.binding;
        match &arg.kind {
            AbiArgKind::OutputBuffer { element_ty } if !method.fallible => quote! { #ident: #nc::PreparedOutput<'_, #element_ty> },
            AbiArgKind::OutputBuffer { element_ty } => quote! { #ident: #nc::NcOutput<'_, #element_ty> },
            _ => {
                let ty = &arg.rust_ty;
                quote! { #ident: #ty }
            }
        }
    });
    let arg_preparations = method
        .args
        .iter()
        .filter_map(|arg| safe_arg_preparation(nc, method, names, arg))
        .collect::<Vec<_>>();
    let arg_names = method.args.iter().flat_map(safe_vtable_call_args).collect::<Vec<_>>();
    let buffer_acquisition = method
        .args
        .iter()
        .filter_map(|arg| {
            let AbiArgKind::OutputBuffer { .. } = &arg.kind else {
                return None;
            };
            let ident = &arg.binding;
            let acquired = checked(nc, method, names, quote! { unsafe { #ident.acquire_from_call() } });
            Some(quote! {
                // SAFETY: the matched producer guarantees valid active fields
                // in each fitting prefix on success. Acquisition bounds the count.
                let #ident = #acquired;
            })
        })
        .collect::<Vec<_>>();
    let buffer_publication = method.args.iter().filter_map(|arg| {
        let AbiArgKind::OutputBuffer { .. } = &arg.kind else {
            return None;
        };
        let ident = &arg.binding;
        Some(quote! { #ident.publish(); })
    });
    let rust_ret = &method.ok.rust_ty;
    let receiver = safe_receiver(method.receiver);
    // Only output storage and decoding depend on the return shape. All callers
    // prepare inputs before transferring any ownership.
    let (output_storage, output_argument, success) = match &method.ok.kind {
        AbiReturnKind::Void => (quote! {}, quote! {}, quote! {}),
        kind => {
            let abi_ret = method.wire_type(nc);
            // SAFETY: normal return initializes the slot. Inspect the tag before
            // touching either the success wire or any companion output count.
            let raw = if matches!(kind, AbiReturnKind::Plain) {
                if method.fallible {
                    fallible_value(nc, names, quote! { unsafe { #output_local.assume_init_ref().ok_ref() } }, ErrorOrigin::Delivery)
                } else {
                    quote! { unsafe { #output_local.assume_init_ref() } }
                }
            } else if method.fallible {
                fallible_value(nc, names, quote! { unsafe { #output_local.assume_init().take() } }, ErrorOrigin::Delivery)
            } else {
                quote! { unsafe { #output_local.assume_init() } }
            };
            let decode = |expression: TokenStream| quote! {{ let #result_local = #raw; #expression }};
            let success = match kind {
                AbiReturnKind::Plain => decode(checked(nc, method, names, quote! { unsafe { #nc::decode_inline::<#rust_ret>(#result_local) } })),
                AbiReturnKind::Tagged { .. } => decode(checked(nc, method, names, quote! { unsafe { #result_local.__nc_decode() } })),
                AbiReturnKind::Owned(OwnerReturnKind::Arc) if method.fallible => {
                    decode(checked(nc, method, names, quote! { unsafe { #nc::ComArc::try_from_raw(#result_local) } }))
                }
                AbiReturnKind::Owned(_) => raw,
                AbiReturnKind::BorrowedResult { interface_ty, mutable } => {
                    let handle = if *mutable {
                        quote! { ComMut }
                    } else {
                        quote! { ComRef }
                    };
                    if method.fallible {
                        decode(checked(
                            nc,
                            method,
                            names,
                            quote! { unsafe { #nc::#handle::<#interface_ty>::try_from_raw(#result_local) } },
                        ))
                    } else {
                        decode(quote! { unsafe { #nc::#handle::<#interface_ty>::from_raw(#result_local) } })
                    }
                }
                AbiReturnKind::Void | AbiReturnKind::ScopedBorrow { .. } => unreachable!(),
            };
            (
                quote! { let mut #output_local = ::core::mem::MaybeUninit::<#abi_ret>::uninit(); },
                quote! { #output_local.as_mut_ptr(), },
                success,
            )
        }
    };
    let success = if !method.fallible {
        success
    } else if matches!(rust_ret, syn::Type::Tuple(tuple) if tuple.elems.is_empty()) {
        // Validate the active unit byte even though the Rust value carries no data.
        quote! {{ let () = #success; #nc::ComResult::Ok(()) }}
    } else {
        quote! { #nc::ComResult::Ok(#success) }
    };
    // Only companion outputs need to keep a completed result in a local.
    // A transferred owner drops here if any subsequent conversion fails.
    let (acquire, result) = if buffer_acquisition.is_empty() || matches!(method.ok.kind, AbiReturnKind::Void) {
        (quote! {}, success)
    } else {
        (quote! { let #result_local = #success; }, quote! { #result_local })
    };
    // Select the active result before any companion count. Acquiring a
    // transfer first lets Rust settle it if a later output fails.
    let body = quote! {
        #(#arg_preparations)*
        #output_storage
        let #this_local = self.__nc_pointer.as_raw();
        // SAFETY: the receiver and borrowed inputs remain live through dispatch.
        // Preparation succeeded, so each boxed input now transfers to the thunk.
        unsafe {
            ((*#this_local.vtable).#method_ident)(#this_local.object, #(#arg_names,)* #output_argument)
        };
        // Success initializes the declared result slot. Take any transferred
        // owner before checking buffers so a later error drops that owner.
        #acquire
        #(#buffer_acquisition)*
        // Publish only after acquiring the result and every buffer.
        #(#buffer_publication)*
        #result
    };
    let checked_return = method.return_clause(nc, rust_ret);
    quote! {
        fn #method_ident (#receiver, #(#args),*) #checked_return {
            #body
        }
    }
}

/// Emits the safe Rust receiver corresponding to one validated COM method.
fn safe_receiver(receiver: AbiReceiver) -> proc_macro2::TokenStream {
    match receiver {
        AbiReceiver::Shared => quote! { &self },
        AbiReceiver::Mutable => quote! { &mut self },
    }
}

/// Expands one logical argument into its raw vtable parameter list.
/// Buffer counts always use core's u64, independent of application type aliases.
fn raw_vtable_arg_params(arg: &crate::codegen::model::AbiArg) -> Vec<proc_macro2::TokenStream> {
    let ident = &arg.binding;
    match &arg.kind {
        AbiArgKind::Plain
        | AbiArgKind::TaggedBorrow { .. }
        | AbiArgKind::BorrowedValue { .. }
        | AbiArgKind::ComRef { .. }
        | AbiArgKind::ComBox
        | AbiArgKind::OwnerBorrow { .. } => {
            let ty = &arg.abi_ty;
            vec![quote! { #ident: #ty }]
        }
        AbiArgKind::CopyFromBufferOffset { .. } => {
            let offset_ident = buffer_offset_ident(ident);
            let len_ident = buffer_len_ident(ident);
            let ptr_ident = buffer_ptr_ident(ident);
            vec![
                quote! { #offset_ident: ::core::primitive::u64 },
                quote! { #len_ident: ::core::primitive::u64 },
                {
                    let ty = &arg.abi_ty;
                    quote! { #ptr_ident: #ty }
                },
            ]
        }
        AbiArgKind::OutputBuffer { .. } => {
            let offset_ident = buffer_offset_ident(ident);
            let len_ident = buffer_len_ident(ident);
            let ptr_ident = buffer_ptr_ident(ident);
            let written_ident = buffer_written_ident(ident);
            vec![
                quote! { #offset_ident: ::core::primitive::u64 },
                quote! { #len_ident: ::core::primitive::u64 },
                {
                    let ty = &arg.abi_ty;
                    quote! { #ptr_ident: #ty }
                },
                quote! { #written_ident: *mut ::core::primitive::u64 },
            ]
        }
    }
}

/// Emits pre-call pointer/bounds extraction required by a safe wrapper argument.
fn safe_arg_preparation(nc: &syn::Path, method: &AbiMethod, names: &mut PrivateNames, arg: &crate::codegen::model::AbiArg) -> Option<TokenStream> {
    let ident = &arg.binding;
    let prepare = match &arg.kind {
        AbiArgKind::Plain => quote! { #nc::encode_inline(&#ident) },
        AbiArgKind::TaggedBorrow { .. } => {
            let ty = &arg.abi_ty;
            quote! { #ty::__nc_encode(#ident) }
        }
        AbiArgKind::OutputBuffer { .. } if !method.fallible => return Some(quote! { let mut #ident = #ident; }),
        AbiArgKind::OutputBuffer { .. } => quote! { #ident.prepare() },
        AbiArgKind::CopyFromBufferOffset { .. } => quote! { #nc::EncodedInput::new(#ident) },
        AbiArgKind::ComBox | AbiArgKind::BorrowedValue { .. } | AbiArgKind::ComRef { .. } | AbiArgKind::OwnerBorrow { .. } => return None,
    };
    let mutable = matches!(arg.kind, AbiArgKind::OutputBuffer { .. }).then(|| quote! { mut });
    let prepared = checked(nc, method, names, prepare);
    Some(quote! { let #mutable #ident = #prepared; })
}

/// Emits the raw values passed for one source-level safe argument.
fn safe_vtable_call_args(arg: &crate::codegen::model::AbiArg) -> Vec<proc_macro2::TokenStream> {
    let ident = &arg.binding;
    match &arg.kind {
        AbiArgKind::ComBox => vec![quote! { #ident }],
        AbiArgKind::BorrowedValue { .. } => vec![quote! { #ident.as_ptr() }],
        AbiArgKind::Plain | AbiArgKind::TaggedBorrow { .. } => vec![quote! { #ident }],
        AbiArgKind::ComRef { .. } | AbiArgKind::OwnerBorrow { .. } => vec![quote! { #ident.as_raw() }],
        AbiArgKind::CopyFromBufferOffset { .. } => vec![quote! { #ident.offset() }, quote! { #ident.len() }, quote! { #ident.as_ptr() }],
        AbiArgKind::OutputBuffer { .. } => vec![
            quote! { #ident.offset() },
            quote! { #ident.capacity() },
            quote! { #ident.as_mut_ptr() },
            quote! { #ident.written_ptr() },
        ],
    }
}

/// Builds the generated offset parameter name for a bounded buffer.
fn buffer_offset_ident(ident: &syn::Ident) -> syn::Ident {
    private_ident(&format!("{ident}_offset"))
}

/// Builds the generated length parameter name for a bounded buffer.
fn buffer_len_ident(ident: &syn::Ident) -> syn::Ident {
    private_ident(&format!("{ident}_len"))
}

/// Builds the generated data-pointer parameter name for a bounded buffer.
fn buffer_ptr_ident(ident: &syn::Ident) -> syn::Ident {
    private_ident(&format!("{ident}_ptr"))
}

/// Names the decoded backing retained until implementation buffer writeback completes.
fn buffer_values_ident(ident: &syn::Ident) -> syn::Ident {
    private_ident(&format!("{ident}_values"))
}

/// Preserves a base's module path while selecting one generated companion type.
fn generated_path(path: &syn::Path, companion: Companion) -> syn::Path {
    let mut generated = path.clone();
    let last = generated.segments.last_mut().expect("trait paths have a final segment");
    last.ident = interface_companion_ident(&last.ident, companion);
    generated
}

/// Names the distinct initialized-prefix output slot without capturing authored names.
fn buffer_written_ident(ident: &syn::Ident) -> syn::Ident {
    private_ident(&format!("{ident}_written"))
}
