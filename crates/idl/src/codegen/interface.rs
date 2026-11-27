//! Generation of interface markers, vtables, thunks, wrappers, and ABI metadata.
//!
//! A validated trait is lowered into an interface marker and `repr(C)` method table,
//! per-implementor thunk table, one borrowed Rust method wrapper, and immutable
//! method descriptors. The wrapper is the sole safe Rust-to-ABI lowering
//! surface, so pointer ownership, buffer bounds, and documentation stay aligned.

use quote::{format_ident, quote};
use neocogi_com::NcComInterfaceCompanion as Companion;
use syn::{ext::IdentExt, Lifetime, Result};

use crate::codegen::method_docs::{literal_doc, raw_vtable_method_docs, safe_method_docs};
use crate::Threading;
use crate::codegen::threading_marker;
mod scoped_result;

use crate::codegen::model::{AbiArg, AbiArgKind, AbiMethod, AbiReceiver, AbiReturnKind, InterfaceBorrow, InterfacePlan};
use crate::codegen::util::{checked_u32_len, guid_tokens, private_ident, PrivateNames, interface_companion_ident};

/// Physical public prefix selected by the interface's ordered base list.
/// Emission and source admission share this policy; only local method slots
/// occupy the selected prefix's field namespace.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InterfaceVTablePrefix {
    /// Root interfaces begin with the common identity/lifetime table.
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

/// Separately emitted contract and provider support for built-in interfaces.
///
/// Core owns the ABI and safe wrappers. The facade owns generated object thunks,
/// whose concrete storage and provider-local borrows stay inside the allocator.
pub struct InterfaceExpansion {
    /// Traits, markers, wrappers and metadata, using only allocation-free core types.
    pub abi: proc_macro2::TokenStream,
    /// Concrete-provider projections and thunks, using facade object support.
    pub provider: proc_macro2::TokenStream,
}

/// Lowers both halves once so checked-in built-ins and ordinary IDL stay identical.
pub fn expand_interface_parts(plan: InterfacePlan) -> Result<InterfaceExpansion> {
    expand_interface_parts_with_path(plan, &super::sdk_crate_path(None))
}

/// Selects the owning provider dispatch and the caller's typed support path.
pub(crate) fn expand_interface_parts_with_path(plan: InterfacePlan, nc: &syn::Path) -> Result<InterfaceExpansion> {
    expand_parts(plan, ProviderDispatch::Owned, nc)
}

/// Built-in format adapters borrow their caller's state without granting ownership.
pub(crate) fn expand_scoped_interface_parts(plan: InterfacePlan, nc: &syn::Path) -> Result<InterfaceExpansion> {
    if !matches!(plan.threading, Threading::Local)
        || !plan.bases.is_empty()
        || plan
            .methods
            .iter()
            .any(|method| !matches!(method.receiver, AbiReceiver::Mutable) || matches!(method.ok.kind, AbiReturnKind::BorrowedLoan { .. }))
    {
        return Err(syn::Error::new_spanned(
            &plan.name,
            "scoped adapters require thread-local root interfaces with mutable methods",
        ));
    }
    expand_parts(plan, ProviderDispatch::Scoped, nc)
}

/// Storage admission selected independently of the canonical callable contract.
#[derive(Clone, Copy)]
enum ProviderDispatch {
    /// Ordinary owner-backed implementations recover the caller's declared borrow.
    Owned,
    /// A nonretainable format session lends stack-owned state for one operation.
    Scoped,
}

/// Uses one lowering path for wire checks, metadata and either storage lifetime.
fn expand_parts(plan: InterfacePlan, dispatch: ProviderDispatch, nc: &syn::Path) -> Result<InterfaceExpansion> {
    let InterfacePlan {
        name,
        visibility: vis,
        docs,
        id,
        signature,
        qualified_name,
        threading: requirement,
        bases: interface_paths,
        inherited_projections,
        scoped_prefixes,
        requires_exclusive,
        mut methods,
    } = plan;
    let declarations = methods.iter().map(|method| super::method_declaration_with_path(method, nc));
    // The interface minimum belongs to every Rust provider implementation,
    // independently of a constructor's conservative handle mode. Only the
    // original interface_paths below select COM bases, identities and tables.
    let mut provider_bounds = interface_paths.iter().map(|path| quote! { #path }).collect::<Vec<_>>();
    match requirement {
        Threading::Local => {}
        Threading::Shared => provider_bounds.extend([quote! { ::core::marker::Send }, quote! { ::core::marker::Sync }]),
        Threading::Send => provider_bounds.push(quote! { ::core::marker::Send }),
        Threading::Sync => provider_bounds.push(quote! { ::core::marker::Sync }),
    }
    let supertraits = if provider_bounds.is_empty() {
        quote! {}
    } else {
        quote! { : #(#provider_bounds)+* }
    };
    let input = quote! { #(#docs)* #vis trait #name #supertraits { #(#declarations)* } };
    // All authored syntax is known before introducing provider/wrapper binders or
    // executable locals. The same spelling policy survives printing/reparsing.
    let mut names = PrivateNames::new(quote! { #input #nc });
    let provider = names.fresh("__NcProvider");
    let mode = names.fresh("__NcThreading");
    let value_ident = names.binding("__nc_dispatch_value");
    for method in &mut methods {
        for (position, argument) in method.args.iter_mut().enumerate() {
            argument.binding = names.binding_family(
                &format!("__nc_arg_{position}"),
                &["", "_owner_slot", "_owner_original", "_offset", "_len", "_ptr", "_values", "_written"],
            );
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
    let scoped_callback = names.binding("__nc_scoped_callback");
    let consumes = methods.iter().any(|method| method.args.iter().any(AbiArg::is_owner));
    let phase_local = consumes.then(|| names.binding("__nc_owner_phase"));
    let pending_local = consumes.then(|| names.binding("__nc_owners"));
    let identity_local = names.binding("__nc_identity");
    let trait_ident = &name;
    // Implicit format captures do not pass Ident fragments to quote's span
    // inference. Keep each derived public name anchored to the source trait,
    // including when the trait comes from an OUT_DIR include.
    let abi_ident = interface_companion_ident(trait_ident, Companion::Abi);
    let vtable_ident = interface_companion_ident(trait_ident, Companion::VTable);
    let vtable_for_ident = interface_companion_ident(trait_ident, Companion::Provider);
    let wrapper_ident = interface_companion_ident(trait_ident, Companion::Wrapper);
    let threading = threading_marker(requirement, nc);
    let qualified_name = syn::LitStr::new(&qualified_name, trait_ident.span());
    let guid = guid_tokens(id, nc)?;
    let assigned_signature = syn::LitByteStr::new(&signature, trait_ident.span());
    // Bases already name bound supplying projections. Their first entry is the
    // physical prefix; the remainder require sibling views of the same object.
    let base = interface_paths.first();
    let prefix = syn::Ident::new(InterfaceVTablePrefix::select(base.is_some()).name(), trait_ident.span());
    // The first supertrait supplies the physical prefix. Every later one is
    // a required sibling projection; all refer to the same owned Rust value.
    let required_providers = interface_paths.iter().map(|path| generated_path(path, Companion::Provider)).collect::<Vec<_>>();
    let required_abis = interface_paths.iter().map(|path| generated_path(path, Companion::Abi)).collect::<Vec<_>>();
    let projection_count = inherited_projections.len() + 1;
    checked_u32_len(projection_count, trait_ident.span(), "interface projection count")?;
    let mut inherited_descriptors = Vec::new();
    let mut inherited_entries = Vec::new();
    for projection in inherited_projections {
        let entry = projection.entry;
        let parent_abi = required_abis
            .get(projection.direct)
            .ok_or_else(|| syn::Error::new_spanned(trait_ident, "projection has no supplying base"))?;
        let parent_provider = &required_providers[projection.direct];
        let descriptor = quote! { #parent_abi::INTERFACE_CHAIN[#entry] };
        inherited_entries.push(quote! { #parent_provider::<#provider>::INTERFACE_TABLE[#entry].checked_contract(#descriptor) });
        inherited_descriptors.push(descriptor);
    }
    let mut base_identity = quote! { #nc::NcInterfaceId::NONE };
    let mut prefix_field = quote! {
        /// Common identity, query and reference-count slots.
        pub #prefix: #nc::IUnknownVTable,
    };
    let mut prefix_value = quote! {
        #prefix: #nc::IUnknownVTable {
            interface_id: #identity_local,
            ..*<#provider as #nc::ComObject>::UNKNOWN_VTABLE
        },
    };
    if matches!(dispatch, ProviderDispatch::Scoped) {
        prefix_value = quote! {
            #prefix: #nc::IUnknownVTable {
                interface_id: #identity_local,
                query_interface: #nc::serialization::scope::query,
                add_ref: #nc::serialization::scope::retain,
                release: #nc::serialization::scope::release,
                downgrade: ::core::option::Option::None,
            },
        };
    }
    let mut wrapper_base = quote! {};
    if let Some(base) = base {
        let base_abi = generated_path(base, Companion::Abi);
        let base_vtable_for = generated_path(base, Companion::Provider);
        base_identity = quote! { <#base_abi as #nc::ComInterface>::INTERFACE_ID };
        prefix_field = quote! {
            /// Complete inherited table selected by the checked base marker.
            /// The provider constructor must produce this exact associated type.
            pub #prefix: <#base_abi as #nc::ComInterface>::VTable,
        };
        prefix_value = quote! { #prefix: #base_vtable_for::<#provider>::with_identity(#identity_local), };
        wrapper_base = quote! {
            impl<#mode: #nc::ThreadingModel> ::core::ops::Deref for #wrapper_ident<#mode> {
                type Target = <#base_abi as #nc::ComRustInterface>::Wrapper<#mode>;
                fn deref(&self) -> &Self::Target {
                    // SAFETY: the checked first base supplies the physical table
                    // prefix. Its marker selects the wrapper, independent of an
                    // unrelated reexported BaseWrapper. No ownership is adopted.
                    <#base_abi as #nc::ComRustInterface>::__nc_wrapper_ref(
                        unsafe { self.__nc_pointer.prefix::<#base_abi>() }
                    )
                }
            }

            impl<#mode: #nc::ThreadingModel> ::core::ops::DerefMut for #wrapper_ident<#mode> {
                fn deref_mut(&mut self) -> &mut Self::Target {
                    // SAFETY: the same checked prefix proof, retaining this
                    // exclusive reborrow and its original threading capability.
                    <#base_abi as #nc::ComRustInterface>::__nc_wrapper_mut(
                        unsafe { self.__nc_pointer.prefix_mut::<#base_abi>() }
                    )
                }
            }
        };
    }

    let method_count = checked_u32_len(methods.len(), trait_ident.span(), "interface method count")?;
    let method_param_counts = methods
        .iter()
        .map(|method| checked_u32_len(method.args.len(), method.ident.span(), "interface method parameter count"))
        .collect::<Result<Vec<_>>>()?;
    for method in &methods {
        checked_u32_len(method.ident.to_string().len(), method.ident.span(), "interface method name length")?;
        for argument in &method.args {
            checked_u32_len(argument.ident.to_string().len(), argument.ident.span(), "interface parameter name length")?;
        }
    }

    let method_descriptors = methods.iter().zip(&method_param_counts).map(|(method, param_count)| {
        let method_name = method.ident.to_string();
        let receiver = match method.receiver {
            AbiReceiver::Shared => quote! { #nc::NC_ABI_RECEIVER_SHARED },
            AbiReceiver::Mutable => quote! { #nc::NC_ABI_RECEIVER_MUTABLE },
        };
        let parameters = method.args.iter().map(|argument| method_param_descriptor(nc, argument));
        let returns = method_return_descriptor(nc, method);
        quote! {
            #nc::NcMethodDescriptor {
                name: #nc::NcStaticUtf8::from_static(#method_name),
                receiver: #receiver,
                param_count: #param_count,
                params: (&[#(#parameters),*] as &'static [#nc::NcMethodParamDescriptor]).as_ptr(),
                returns: #returns,
            }
        }
    });
    let method_count_usize = methods.len();

    // Each Rust method contributes one vtable slot. Non-void `Result<T,
    // NcStatus>` returns lower to `out: *mut T` plus a `NcStatus` function
    // return. `Result<(), NcStatus>` lowers to a status-only ABI function.
    let method_fields = methods.iter().map(|method| {
        let method_ident = &method.ident;
        let source_docs = &method.doc_attrs;
        let docs = raw_vtable_method_docs(trait_ident, method);
        let abi_args = method.args.iter().flat_map(raw_vtable_arg_params);
        let out_param = match &method.ok.kind {
            AbiReturnKind::Void => quote! {},
            AbiReturnKind::Plain | AbiReturnKind::ComPtr { .. } | AbiReturnKind::BorrowedLoan { .. } => {
                let ret = &method.ok.abi_ty;
                quote! { #output_local: *mut #ret, }
            }
            AbiReturnKind::ScopedLoan { interface_ty, .. } => scoped_result::raw_parameters(nc, interface_ty, &scoped_context, &scoped_callback),
        };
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
            ) -> #nc::NcStatus,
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
        let arg_conversions = method.args.iter().map(|arg| match &arg.kind {
            AbiArgKind::ComBox { interface_ty, mode_ty } => {
                let ident = &arg.binding;
                let slot = owner_slot_ident(ident);
                let mode = mode_ty.as_ref().map(|ty| quote! { #ty }).unwrap_or_else(|| quote! { #nc::ThreadLocal });
                quote! {
                    // Resolve canonical dispatch without adopting or rewriting
                    // the caller's pair. Later rejection must leave it unchanged.
                    let #slot = match unsafe { #nc::OwnerSlot::<#interface_ty, #mode>::__nc_admit(#ident) } {
                        ::core::result::Result::Ok(#value_local) => #value_local,
                        ::core::result::Result::Err(#status_local) => return #status_local,
                    };
                }
            },
            AbiArgKind::BorrowedValue { value_ty } => {
                let ident = &arg.binding;
                quote! {
                    // SAFETY: the caller supplies this concrete value's raw C record
                    // and keeps its selected borrowed fields live for the call.
                    let #ident = match unsafe { #nc::NcValueRef::<#value_ty>::from_raw(#ident) } {
                        ::core::result::Result::Ok(#value_local) => #value_local,
                        ::core::result::Result::Err(#status_local) => return #status_local,
                    };
                }
            }
            AbiArgKind::Plain => {
                let ident = &arg.binding;
                let ty = &arg.rust_ty;
                quote! {
                    // SAFETY: copied wire storage is initialized; restricted fields are validated here.
                    let #ident = match unsafe { #nc::decode_inline::<#ty>(&#ident) } {
                        ::core::result::Result::Ok(#value_local) => #value_local, ::core::result::Result::Err(#status_local) => return #status_local,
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
                    // SAFETY: initialized input is checked before native access;
                    // identity borrowing additionally requires the codec proof.
                    let #values = match unsafe { #nc::DecodedInput::<#element_ty>::from_raw(#ptr, #len) } {
                        ::core::result::Result::Ok(#values_local) => #values_local,
                        ::core::result::Result::Err(#status_local) => return #status_local,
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
                let written = buffer_written_ident(ident);
                quote! {
                    if #written.is_null() || #written.align_offset(::core::mem::align_of::<::core::primitive::u64>()) != 0 {
                        return #nc::NC_E_POINTER;
                    }
                    // SAFETY: raw caller grants a separate writable count slot;
                    // rejection never publishes a partially produced prefix.
                    unsafe { *#written = 0; }
                    let mut #values = 0_u64;
                    // SAFETY: raw caller grants exclusive uninitialized wire
                    // capacity. No old destination field is read or decoded.
                    let #ident = match unsafe { #nc::NcOutputWriter::<#element_ty>::from_raw(#offset, #ptr, #len, &mut #values) } {
                        ::core::result::Result::Ok(#writer_local) => #writer_local,
                        ::core::result::Result::Err(#status_local) => return #status_local,
                    };
                }
            }
            AbiArgKind::ComRef { interface_ty, mode_ty, access } => {
                let ident = &arg.binding;
                let interface_ty = interface_ty.as_ref();
                let mode_ty = mode_ty
                    .as_ref()
                    .map(|ty| {
                        let ty = ty.as_ref();
                        quote! { #ty }
                    })
                    .unwrap_or_else(|| quote! { #nc::ThreadLocal });
                let (loan, decode) = match access {
                    InterfaceBorrow::Shared => (quote! { ComRef }, quote! { __nc_from_raw_borrowed_checked }),
                    InterfaceBorrow::OptionalShared => (quote! { ComRef }, quote! { __nc_from_raw_optional_borrowed_checked }),
                    InterfaceBorrow::Mutable => (quote! { ComMut }, quote! { __nc_from_raw_borrowed_checked }),
                    InterfaceBorrow::OptionalMutable => (quote! { ComMut }, quote! { __nc_from_raw_optional_borrowed_checked }),
                };
                let checked = quote! {
                    match unsafe {
                        // SAFETY: The raw thunk checks the call-scoped pointer
                        // against the callee's expected full interface identity.
                        // The caller lends live storage with this slot's access
                        // contract for the entire synchronous operation.
                        #nc::#loan::<#interface_ty, #mode_ty>::#decode(#ident)
                    } {
                        ::core::result::Result::Ok(#value_local) => #value_local,
                        ::core::result::Result::Err(#status_local) => return #status_local,
                    }
                };
                quote! { let #ident = #checked; }
            }
        });
        let owner_slots = method.args.iter().filter(|arg| arg.is_owner()).map(|arg| owner_slot_ident(&arg.binding)).collect::<Vec<_>>();
        let has_owners = !owner_slots.is_empty();
        let output_checks = consuming_return_checks(nc, method);
        let output_preflight = output_checks.iter().map(|check| quote! {
            if let ::core::result::Result::Err(#status_local) = #check { return #status_local; }
        });
        let pending_group = has_owners.then(|| quote! {
            let mut #phase_local = #nc::OwnerPhase::Pending;
            // SAFETY: every slot and the receiver have been admitted. The
            // callback takes the entire group and never runs on rejection.
            let #pending_local = unsafe {
                #nc::PendingOwners::__nc_new(
                    (#(#owner_slots,)*),
                    |(#(#owner_slots,)*)| (#(#owner_slots.__nc_take(),)*),
                    &mut #phase_local,
                )
            };
        });
        let pending_argument = has_owners.then(|| quote! { #pending_local, });
        let check_completion = has_owners.then(|| quote! {
            ::core::assert!(
                ::core::matches!((#phase_local, #result_local.is_ok()),
                    (#nc::OwnerPhase::Committed, true) | (#nc::OwnerPhase::Pending, false)),
                "invalid consuming COM provider completion",
            );
        });
        let error_arm = quote! { ::core::result::Result::Err(#status_local) => #status_local.normalize_error(), };
        // A successful owning method has committed. It cannot subsequently
        // report rejection without returning those owners. Malformed successful
        // output is a provider contract violation, never a recoverable rejection.
        let output_error = match has_owners {
            true => quote! { ::core::panic!("invalid output after COM ownership commit: {:?}", #status_local) },
            false => quote! { return #status_local },
        };
        // Provider writes are already encoded directly into caller capacity.
        // Publish every prefix only after the return value also encoded successfully.
        let buffer_publication = method.args.iter().filter_map(|arg| {
            let AbiArgKind::OutputBuffer { .. } = &arg.kind else { return None; };
            let values = buffer_values_ident(&arg.binding);
            let written = buffer_written_ident(&arg.binding);
            Some(quote! { unsafe { *#written = #values; } })
        }).collect::<Vec<_>>();
        let arg_names = method.args.iter().filter(|arg| !arg.is_owner()).map(|arg| &arg.binding);
        let out_param = match &method.ok.kind {
            AbiReturnKind::Void => quote! {},
            AbiReturnKind::Plain | AbiReturnKind::ComPtr { .. } | AbiReturnKind::BorrowedLoan { .. } => {
                let ret = &method.ok.abi_ty;
                quote! { #output_local: *mut #ret, }
            }
            AbiReturnKind::ScopedLoan { interface_ty, .. } => {
                scoped_result::raw_parameters(nc, interface_ty, &scoped_context, &scoped_callback)
            }
        };
        let pointer_check = match &method.ok.kind {
            AbiReturnKind::ScopedLoan { .. } => scoped_result::pointer_check(nc, &this_local, &scoped_callback),
            AbiReturnKind::Void => quote! {
                if #this_local.is_null() {
                    return #nc::NC_E_POINTER;
                }
            },
            AbiReturnKind::Plain | AbiReturnKind::ComPtr { .. } | AbiReturnKind::BorrowedLoan { .. } => quote! {
                if #this_local.is_null() || #output_local.is_null() {
                    return #nc::NC_E_POINTER;
                }
            },
        };
        let success_arm = match &method.ok.kind {
            AbiReturnKind::ScopedLoan { .. } => {
                scoped_result::success_arm(nc, &value_local, &scoped_context, &scoped_callback, &raw_local)
            }
            AbiReturnKind::Void => quote! {
                ::core::result::Result::Ok(()) => {
                    #(#buffer_publication)*
                    #nc::NC_OK
                },
            },
            AbiReturnKind::Plain => quote! {
                ::core::result::Result::Ok(#value_local) => {
                    // SAFETY: Non-void thunks checked `__nc_out` for null before the
                    // Rust method was called.
                    let #raw_local = match #nc::encode_inline(&#value_local) { ::core::result::Result::Ok(#raw_local) => #raw_local, ::core::result::Result::Err(#status_local) => { #output_error } };
                    #(#buffer_publication)*
                    unsafe { *#output_local = #raw_local; }
                    #nc::NC_OK
                }
            },
            AbiReturnKind::BorrowedLoan { optional, .. } => {
                let pair = if *optional {
                    quote! { #value_local.as_ref().map(|#value_local| #value_local.as_raw()).unwrap_or_default() }
                } else {
                    quote! { #value_local.as_raw() }
                };
                quote! {
                    ::core::result::Result::Ok(#value_local) => {
                        // The receiver's lender anchors the borrowed result after return.
                        unsafe { #output_local.write(#pair); }
                        #nc::NC_OK
                    }
                }
            },
            AbiReturnKind::ComPtr { optional, .. } => {
                let transfer = if *optional {
                    quote! { #value_local.map(|#value_local| #value_local.into_raw()).unwrap_or_default() }
                } else {
                    quote! { #value_local.into_raw() }
                };
                quote! {
                    ::core::result::Result::Ok(#value_local) => {
                        // A present result transfers one owned reference. The
                        // optional result uses the canonical null pair for absence.
                        #(#buffer_publication)*
                        unsafe { *#output_local = #transfer; }
                        #nc::NC_OK
                    }
                }
            },
        };
        let borrow = match dispatch {
            ProviderDispatch::Scoped => quote! { #nc::serialization::scope::ScopedComProvider::<#provider>::borrow_mut(#this_local) },
            ProviderDispatch::Owned => match method.receiver {
            AbiReceiver::Shared => quote! {
                    <#provider as #nc::ComObject>::borrow_abi_ref(#this_local)
            },
            AbiReceiver::Mutable => quote! {
                    <#provider as #nc::ComExclusiveObject>::borrow_abi_mut(#this_local)
            },
        },
        };
        let receiver = match dispatch {
            ProviderDispatch::Owned => quote! { #value_ident },
            ProviderDispatch::Scoped => quote! { &mut *#value_ident },
        };
        let receiver_mut = matches!(dispatch, ProviderDispatch::Scoped).then(|| quote! { mut });
        let completion = if matches!(method.ok.kind, AbiReturnKind::ScopedLoan { .. }) {
            let delivery = match method.projection {
                crate::ReturnProjection::Direct => quote! { ::core::result::Result::Ok::<_, #nc::NcStatus>(#result_local) },
                crate::ReturnProjection::Fallible => quote! { #result_local },
            };
            // The provider calls the continuation before its field guard ends.
            quote! {
                <#provider as #trait_ident>::#method_ident(#receiver, #(#arg_names,)* |#result_local| {
                    match #delivery {
                        #success_arm
                        #error_arm
                    }
                })
            }
        } else {
            let invoke = quote! { <#provider as #trait_ident>::#method_ident(#receiver, #pending_argument #(#arg_names),*) };
            let invoke = match (method.projection, &method.ok.kind) {
                (crate::ReturnProjection::Fallible, _) => invoke,
                (crate::ReturnProjection::Direct, AbiReturnKind::Void) => quote! {{
                    #invoke;
                    ::core::result::Result::Ok::<(), #nc::NcStatus>(())
                }},
                (crate::ReturnProjection::Direct, _) => quote! { ::core::result::Result::Ok::<_, #nc::NcStatus>(#invoke) },
            };
            // Stack providers retain their separate call gate. Owner-backed
            // dispatch has only a short reborrow of the caller's loan.
            let release = matches!(dispatch, ProviderDispatch::Scoped).then(|| quote! { ::core::mem::drop(#value_ident); });
            quote! {
                let #result_local = #invoke;
                #release
                #check_completion
                match #result_local {
                    #success_arm
                    #error_arm
                }
            }
        };
        quote! {
            #(#source_docs)*
            /// Validates arguments and dispatches through the caller's live target borrow.
            /// Ordinary borrowed results retain the caller's receiver lifetime.
            /// Scoped delivery completes before its provider-side lender ends.
            ///
            /// # Safety
            /// The interface belongs to the exact live provider storage. The
            /// receiver and every input must jointly satisfy their declared
            /// lifetime and aliasing contracts through the call and any returned loan.
            unsafe extern "C" fn #thunk_ident(
                #this_local: *mut ::core::ffi::c_void,
                #(#params,)*
                #out_param
            ) -> #nc::NcStatus {
                #pointer_check

                // All possible outputs must fit before any owning input is adopted.
                #(#output_preflight)*
                #(#arg_conversions)*
                // SAFETY: The paired table identifies the storage. The caller
                // supplies the lifetime and access declared by this receiver.
                let #receiver_mut #value_ident = match unsafe { #borrow } {
                    ::core::result::Result::Ok(#value_local) => #value_local,
                    ::core::result::Result::Err(#status_local) => return #status_local,
                };
                #pending_group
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

    // Generate one safe lowering for each source method. Both owning `ComPtr`
    // and borrowed `ComRef` handles lend this wrapper, and a derived view
    // dereferences through its generated base views for inherited calls.
    let mut wrapper_methods = Vec::new();
    let mut relay_methods = Vec::new();
    for method in methods.iter().filter(|method| !matches!(method.ok.kind, AbiReturnKind::ScopedLoan { .. })) {
        let user_docs = &method.doc_attrs;
        let generated_docs = safe_method_docs(trait_ident, method, nc);
        let (body, relay) = safe_wrapper_method_body(nc, method, &mode, &wrapper_ident, &mut names);
        wrapper_methods.push(quote! { #(#user_docs)* #(#generated_docs)* pub #body });
        relay_methods.extend(relay);
    }

    let output_contracts = methods
        .iter()
        .flat_map(|method| {
            if !method.args.iter().any(AbiArg::is_owner) {
                return Vec::new();
            }
            let mut proofs = Vec::new();
            if matches!(method.ok.kind, AbiReturnKind::Plain) {
                let ty = &method.ok.rust_ty;
                proofs.push(quote! {
                    ::core::assert!(<#ty as #nc::ComValue>::MAX_COST.is_some(),
                        "consuming COM copied output requires an allocation-free MAX_COST");
                });
            }
            for arg in &method.args {
                if let AbiArgKind::OutputBuffer { element_ty } = &arg.kind {
                    proofs.push(quote! {
                        ::core::assert!(<#element_ty as #nc::ComValue>::BORROW_ABI_REPR || <#element_ty as #nc::ComValue>::MAX_COST.is_some(),
                            "consuming COM converted buffer output requires an allocation-free MAX_COST");
                    });
                }
            }
            proofs
        })
        .collect::<Vec<_>>();
    let output_contracts = match output_contracts.is_empty() {
        true => quote! {},
        false => quote! { const _: () = { #(#output_contracts)* }; },
    };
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
    let marker_methods = if scoped_methods.is_empty() && relay_methods.is_empty() {
        quote! {}
    } else {
        quote! {
            impl #abi_ident {
                #(#scoped_methods)*
                #(#relay_methods)*
            }
        }
    };
    let binding_imports = names.binding_imports();
    let marker_doc = literal_doc(
        format!("Interface marker for [`{trait_ident}`]; handles carry its object/table pair."),
        trait_ident.span(),
    );
    let table_doc = literal_doc(format!("C-compatible vtable for [`{trait_ident}`]."), trait_ident.span());
    let wrapper_doc = literal_doc(format!("Borrowed Rust method wrapper for [`{trait_ident}`]."), trait_ident.span());
    let abi = quote! {
        #input

        // Even unused declarations must prove allocation-free converted completion.
        // IDL and handwritten interfaces share this codec-level requirement.
        #output_contracts


        // The marker gives ComRaw/ComPtr their static interface contract.
        // No IFooAbi instance is stored in the object allocation.
        #marker_doc
        #vis enum #abi_ident {}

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
            const IID: #nc::NcGuid = #guid;
            const INTERFACE_ID: #nc::NcInterfaceId =
                #nc::NcInterfaceId::new(#guid, #abi_ident::ABI_SIGNATURE);
            type VTable = #vtable_ident;
            type Threading = #threading;


        }

        // Opaque core storage is itself unsized. Even code in this generated
        // module cannot swap its inner field and replace the lender's pair.
        #[repr(transparent)]
        #wrapper_doc
        #vis struct #wrapper_ident<#mode: #nc::ThreadingModel = #nc::ThreadLocal> {
            /// Opaque pointer borrowed from retained interface/control storage; provider entry admits value access.
            __nc_pointer: #nc::ComInterfacePointer<#abi_ident, #mode>,
        }

        // SAFETY: the wrapper is transparent over the opaque zero-tail storage;
        // both hooks preserve its exact borrow, metadata and threading marker.
        unsafe impl #nc::ComRustInterface for #abi_ident {
            type Wrapper<#mode: #nc::ThreadingModel> = #wrapper_ident<#mode>;

            fn __nc_wrapper_ref<#mode: #nc::ThreadingModel>(
                pointer: &#nc::ComInterfacePointer<Self, #mode>,
            ) -> &Self::Wrapper<#mode> {
                // SAFETY: concrete transparent DST wrappers share zero-tail metadata.
                unsafe { &*(::core::ptr::from_ref(pointer) as *const #wrapper_ident<#mode>) }
            }

            fn __nc_wrapper_mut<#mode: #nc::ThreadingModel>(
                pointer: &mut #nc::ComInterfacePointer<Self, #mode>,
            ) -> &mut Self::Wrapper<#mode> {
                // SAFETY: same layout/metadata proof within the exclusive source borrow.
                unsafe { &mut *(::core::ptr::from_mut(pointer) as *mut #wrapper_ident<#mode>) }
            }
        }

        const _: () = {
        #binding_imports
        impl<#mode: #nc::ThreadingModel> #wrapper_ident<#mode> {
            #(#wrapper_methods)*
        }

        #wrapper_base
        #marker_methods
        #(#scoped_witnesses)*
        };

        impl #abi_ident {
            #[doc = "Canonical validation form of this interface's typed ABI contract."]
            pub const ABI_SIGNATURE: #nc::NcAbiDigest =
                #nc::NcAbiDigest::from_static(#assigned_signature);

            #[doc = "Static descriptors for this interface's ABI methods."]
            pub const METHOD_DESCRIPTORS: [#nc::NcMethodDescriptor; #method_count_usize] = [
                #(#method_descriptors,)*
            ];

            #[doc = "Static ABI descriptor for this interface."]
            pub const INTERFACE_DESCRIPTOR: #nc::NcInterfaceDescriptor = #nc::NcInterfaceDescriptor {
                interface_id: <Self as #nc::ComInterface>::IID,
                qualified_name: #nc::NcStaticUtf8::from_static(#qualified_name),
                abi_signature: Self::ABI_SIGNATURE,
                base: #base_identity,
                method_count: #method_count,
                methods: Self::METHOD_DESCRIPTORS.as_ptr(),
            };

            /// Distinct projections in derived-first, declared-parent order.
            /// Shared ancestors occur once; repeated identities must have the same ABI.
            pub const INTERFACE_CHAIN: [&'static #nc::NcInterfaceDescriptor; #projection_count] =
                [&Self::INTERFACE_DESCRIPTOR, #(#inherited_descriptors,)*];
        }

    };
    let object_bound = match dispatch {
        ProviderDispatch::Owned if requires_exclusive => quote! { + #nc::ComExclusiveObject },
        ProviderDispatch::Owned => quote! { + #nc::ComObject },
        ProviderDispatch::Scoped => quote! {},
    };
    let interface_table = match dispatch {
        ProviderDispatch::Owned => quote! {
            /// Distinct interface entries in the canonical metadata order.
            /// T fixes each vtable's implementation; entries own no object state.
            pub const INTERFACE_TABLE: [#nc::ComInterfaceTableEntry<#provider>; #projection_count] = {
                // Each supplying provider must build the table type selected
                // by its marker, including when a facade reexports companions.
                #(
                    let _: fn(&'static #nc::NcInterfaceId) -> <#required_abis as #nc::ComInterface>::VTable =
                        #required_providers::<#provider>::with_identity;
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
        ProviderDispatch::Scoped => quote! {},
    };
    let provider = quote! {
        #[doc(hidden)]
        /// Statically typed vtable and lifecycle adapters for one provider type.
        #vis struct #vtable_for_ident<#provider>(
            /// Associates dispatch with T without allocating or owning a value.
            ::core::marker::PhantomData<#provider>
        );

        const _: () = {
        #binding_imports
        impl<#provider> #vtable_for_ident<#provider>
        where
            #provider: #trait_ident #object_bound,
        {
            #interface_table

            /// Table for a standalone projection of this interface.
            pub const VTABLE: #vtable_ident = Self::with_identity(&<#abi_ident as #nc::ComInterface>::INTERFACE_ID);

            /// Builds an inherited prefix advertising the actual outer projection.
            pub const fn with_identity(#identity_local: &'static #nc::NcInterfaceId) -> #vtable_ident {
                #vtable_ident {
                    #prefix_value
                    #(#vtable_entries,)*
                }
            }

            #(#thunks)*
        }
        };
    };
    Ok(InterfaceExpansion { abi, provider })
}

/// Emits the sole safe Rust-to-ABI body for one generated interface method.
///
/// `ComPtr` and `ComRef` both dereference to the wrapper containing this
/// body. Derived wrappers also dereference to their base wrapper, so one
/// emitted implementation serves owned, borrowed, and inherited calls.
/// The trait and its relay agree on one ordered type for the admitted group.
pub(super) fn pending_type(nc: &syn::Path, method: &AbiMethod, lifetime: &Lifetime) -> Option<proc_macro2::TokenStream> {
    let owners = method
        .args
        .iter()
        .filter_map(|arg| match &arg.kind {
            AbiArgKind::ComBox { interface_ty, mode_ty } => {
                let mode = mode_ty.as_ref().map(|ty| quote! { #ty }).unwrap_or_else(|| quote! { #nc::ThreadLocal });
                Some((interface_ty, mode, &arg.rust_ty))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    match owners.as_slice() {
        [] => None,
        [(interface, mode, _)] => Some(quote! { #nc::PendingBox<#lifetime, #interface, #mode> }),
        _ => {
            let slots = owners
                .iter()
                .map(|(interface, mode, _)| quote! { #nc::OwnerSlot<#lifetime, #interface, #mode> });
            let boxes = owners.iter().map(|(_, _, ty)| ty);
            Some(quote! { #nc::PendingOwners<#lifetime, (#(#slots,)*), (#(#boxes,)*)> })
        }
    }
}

/// Emits an ordinary Rust wrapper and, for consuming calls, its checked relay.
fn safe_wrapper_method_body(
    nc: &syn::Path,
    method: &AbiMethod,
    mode: &syn::Ident,
    wrapper: &syn::Ident,
    names: &mut PrivateNames,
) -> (proc_macro2::TokenStream, Option<proc_macro2::TokenStream>) {
    // Private locals cannot capture authored const expressions in value types.
    let this_local = names.binding("__nc_this");
    let status_local = names.binding("__nc_status");
    let result_local = names.binding("__nc_result");
    let output_local = names.binding("__nc_out");
    let method_ident = &method.ident;
    let parameters = |arg: &AbiArg| {
        let ident = &arg.binding;
        match &arg.kind {
            AbiArgKind::OutputBuffer { element_ty } => quote! { #ident: #nc::NcOutput<'_, #element_ty> },
            _ => {
                let ty = &arg.rust_ty;
                quote! { #ident: #ty }
            }
        }
    };
    let args = method.args.iter().map(parameters);
    let owners = method.args.iter().filter(|arg| arg.is_owner()).collect::<Vec<_>>();
    let call_lifetime = names.fresh("__nc_call");
    let call_lifetime = Lifetime::new(&format!("'{call_lifetime}"), call_lifetime.span());
    let pending_type = pending_type(nc, method, &call_lifetime);
    let has_owners = pending_type.is_some();
    let phase = has_owners.then(|| names.binding("__nc_owner_phase"));
    let lend = has_owners.then(|| names.binding("__nc_lend_owners"));
    let slots = owners.iter().map(|arg| owner_slot_ident(&arg.binding)).collect::<Vec<_>>();
    let originals = owners.iter().map(|arg| owner_original_ident(&arg.binding)).collect::<Vec<_>>();
    let arg_preparations = method.args.iter().filter_map(|arg| safe_arg_preparation(nc, arg));
    let output_checks = consuming_return_checks(nc, method);
    // completeOwners in proof/ComProof/Wire.lean covers checking every slot
    // before inspecting any output or reconstructing an owner on rejection.
    let transfer = has_owners.then(|| {
        quote! {
            let (#(#slots,)*) = #lend();
            #(let #originals = *#slots;)*
            *#phase = #nc::OwnerPhase::InFlight;
        }
    });
    let check = has_owners.then(|| {
        quote! {
            #(
                match #status_local.is_ok() {
                    true => ::core::assert!(#slots.is_null(), "successful COM call did not consume its owner"),
                    false => ::core::assert!(*#slots == #originals, "rejected COM call changed its owner pair"),
                }
            )*
            if #status_local.is_err() { *#phase = #nc::OwnerPhase::Pending; }
        }
    });
    let finish = has_owners.then(|| quote! { *#phase = #nc::OwnerPhase::Committed; });
    // Malformed output after a successful ownership commit is a provider
    // violation: the caller no longer has input owners to return as an error.
    let acquire = match has_owners {
        false => quote! { ? },
        true => quote! { .expect("invalid output after COM ownership commit") },
    };
    let arg_names = method.args.iter().flat_map(safe_vtable_call_args).collect::<Vec<_>>();
    let buffer_acquisition = method
        .args
        .iter()
        .filter_map(|arg| {
            let AbiArgKind::OutputBuffer { .. } = &arg.kind else {
                return None;
            };
            let ident = &arg.binding;
            Some(quote! {
                // SAFETY: successful raw providers initialize their reported
                // prefix; acquisition checks bounds and every restricted field.
                (unsafe { #ident.convert_output() }) #acquire;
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
    // Output shape is the only return-specific part of a caller call. Keep one
    // admission, ownership handshake and error path for every method shape.
    let (output_storage, output_argument, success) = match &method.ok.kind {
        AbiReturnKind::Void => (quote! {}, quote! {}, quote! { () }),
        kind => {
            let abi_ret = &method.ok.abi_ty;
            let decode = match kind {
                AbiReturnKind::Plain => quote! {
                    (unsafe { #nc::decode_inline::<#rust_ret>(#output_local.assume_init_ref()) }) #acquire
                },
                AbiReturnKind::ComPtr {
                    optional: true, interface_ty, mode_ty, ..
                } => {
                    let mode = mode_ty.as_ref().map(|ty| quote! { #ty }).unwrap_or_else(|| quote! { #nc::ThreadLocal });
                    quote! {
                        (unsafe { #nc::ComPtr::<#interface_ty, #mode>::__nc_from_raw_optional_owned_checked(#output_local.assume_init()) }) #acquire
                    }
                }
                AbiReturnKind::ComPtr { optional: false, .. } => quote! {
                    (unsafe { <#rust_ret>::__nc_from_raw_owned_checked(#output_local.assume_init()) }) #acquire
                },
                AbiReturnKind::BorrowedLoan { interface_ty, mode_ty, mutable, optional } => {
                    // Borrow.exclusive_source_suspends_lender in proof/ComProof/Borrow.lean
                    // describes the source authority after checked acquisition.
                    let mode = mode_ty.as_deref().map_or_else(|| quote! { #nc::ThreadLocal }, |mode| quote! { #mode });
                    let handle = if *mutable {
                        quote! { ComMut }
                    } else {
                        quote! { ComRef }
                    };
                    let decode = if *optional {
                        quote! { __nc_from_raw_optional_borrowed_checked }
                    } else {
                        quote! { __nc_from_raw_borrowed_checked }
                    };
                    quote! {
                        // SAFETY: native success lends the exact interface
                        // from this receiver's borrow, which bounds the result.
                        (unsafe { #nc::#handle::<#interface_ty, #mode>::#decode(#output_local.assume_init()) }) #acquire
                    }
                }
                AbiReturnKind::Void | AbiReturnKind::ScopedLoan { .. } => unreachable!(),
            };
            (
                quote! { let mut #output_local = ::core::mem::MaybeUninit::<#abi_ret>::uninit(); },
                quote! { #output_local.as_mut_ptr(), },
                decode,
            )
        }
    };
    // failed_result_ignores_output in proof/ComProof/Wire.lean describes the
    // status check before the generated caller decodes ordinary output storage.
    let body = quote! {
        #(#output_checks?;)*
        #(#arg_preparations)*
        #output_storage
        let #this_local = self.__nc_pointer.as_raw();
        #transfer
        // SAFETY: this view borrows retained interface storage. Prepared input
        // buffers, owner slots and optional output storage remain live for the
        // synchronous call. The provider validates its own object admission.
        let #status_local = unsafe {
            ((*#this_local.vtable).#method_ident)(#this_local.object, #(#arg_names,)* #output_argument)
        };
        #check
        if #status_local.is_err() { return ::core::result::Result::Err(#status_local); }
        // ABI success promises initialized output. Acquire owned results before
        // validating mutable buffers so a buffer error cannot leak that result.
        let #result_local = #success;
        #(#buffer_acquisition)*
        // Publish only after all converted outputs, including the result, validated.
        #(#buffer_publication)*
        #finish
        ::core::result::Result::Ok(#result_local)
    };
    let checked_return = quote! { ::core::result::Result<#rust_ret, #nc::NcStatus> };
    if let Some(pending_type) = pending_type {
        let invoke = names.fresh("__nc_invoke_consuming");
        let phase_local = names.binding("__nc_pending_phase");
        let held = names.binding("__nc_held_boxes");
        let pending = names.binding("__nc_pending_group");
        let target = names.binding("__nc_relay_target");
        let slot_lifetime = names.fresh("__nc_slot");
        let slot_lifetime = syn::Lifetime::new(&format!("'{slot_lifetime}"), slot_lifetime.span());
        let relay = format_ident!("relay_{}", method_ident.unraw(), span = method_ident.span());
        let nonowner = method.args.iter().filter(|arg| !arg.is_owner()).collect::<Vec<_>>();
        let nonowner_params = nonowner.iter().map(|arg| parameters(arg)).collect::<Vec<_>>();
        let nonowner_args = nonowner.iter().map(|arg| &arg.binding).collect::<Vec<_>>();
        let owner_args = owners.iter().map(|arg| &arg.binding).collect::<Vec<_>>();
        let owner_types = owners.iter().map(|arg| &arg.rust_ty);
        let slot_types = owners.iter().map(|arg| {
            let ty = &arg.abi_ty;
            // The interface is encoded in the slot, not the pointer to it.
            let syn::Type::Ptr(ptr) = ty else { unreachable!("boxed ABI input slot") };
            let raw = &ptr.elem;
            quote! { &#slot_lifetime mut #raw }
        });
        let relay_target = match method.receiver {
            AbiReceiver::Shared => quote! { &#wrapper<#mode> },
            AbiReceiver::Mutable => quote! { &mut #wrapper<#mode> },
        };
        let wrapper_methods = quote! {
            fn #method_ident(#receiver, #(#args),*) -> ::core::result::Result<#rust_ret, (#nc::NcStatus, #(#owner_types),*)> {
                let mut #held = ::core::option::Option::Some((#(#owner_args,)*));
                #(let mut #slots = #nc::ComRaw::null();)*
                let mut #phase_local = #nc::OwnerPhase::Pending;
                // SAFETY: Only successful preparation lends the actual owners.
                // Supply each distinct slot exactly once to the checked call.
                let #result_local = unsafe {
                    let #held = &mut #held;
                    #(let #slots = &mut #slots;)*
                    self.#invoke(#(#nonowner_args,)* &mut #phase_local, move || {
                        let (#(#owner_args,)*) = #held.take().expect("prepared COM inputs");
                        #(*#slots = #owner_args.into_raw();)*
                        (#(#slots,)*)
                    })
                };
                #result_local.map_err(|#status_local| {
                    let (#(#owner_args,)*) = #held.unwrap_or_else(|| {
                        // SAFETY: negative completion verified every returned
                        // slot. The raw provider returns each original live owner.
                        unsafe { (#(#nc::ComBox::from_raw_owned(::core::mem::take(&mut #slots)).expect("returned COM owner"),)*) }
                    });
                    (#status_local, #(#owner_args),*)
                })
            }

            /// Checks preparation, raw ownership settlement and output completion
            /// for both an ordinary call and a provider forwarding a pending group.
            ///
            /// # Safety
            /// The lender supplies live, distinct slots with the declared owners
            /// and no outstanding access loans. The originating thunk shares
            /// this phase for the entire forwarding operation.
            unsafe fn #invoke<#slot_lifetime>(
                #receiver, #(#nonowner_params,)*
                #phase: &mut #nc::OwnerPhase,
                #lend: impl ::core::ops::FnOnce() -> (#(#slot_types,)*),
            ) -> #checked_return {
                #body
            }
        };
        let relay_method = quote! {
            /// Calls this method with the original pending input slots.
            /// Return the relay result to the caller. A downstream rejection
            /// preserves the input group and a success commits it.
            pub fn #relay<#call_lifetime, #mode: #nc::ThreadingModel>(
                #target: #relay_target,
                #pending: #pending_type,
                #(#nonowner_params,)*
            ) -> #checked_return {
                // SAFETY: the only pending values come from admitted thunks.
                // The checked call uses the whole group and its original phase.
                unsafe {
                    let ((#(#slots,)*), #phase) = #pending.__nc_relay();
                    #target.#invoke(#(#nonowner_args,)* #phase, || (#(#slots.__nc_into_slot(),)*))
                }
            }
        };
        return (wrapper_methods, Some(relay_method));
    }
    let (return_clause, body) = match method.projection {
        crate::ReturnProjection::Fallible => (quote! { -> #checked_return }, body),
        crate::ReturnProjection::Direct => {
            let return_clause = (!matches!(method.ok.kind, AbiReturnKind::Void)).then(|| quote! { -> #rust_ret });
            let project = match method.ok.kind {
                AbiReturnKind::Void => quote! { let _ = #result_local; },
                AbiReturnKind::ComPtr { optional: true, .. } => quote! { #result_local.ok().flatten() },
                AbiReturnKind::Plain | AbiReturnKind::BorrowedLoan { .. } => quote! {
                    #result_local.unwrap_or_else(|status| {
                        ::core::panic!(::core::concat!("COM method ", ::core::stringify!(#method_ident), " failed: {:?}"), status)
                    })
                },
                _ => unreachable!("unsupported direct return"),
            };
            (
                quote! { #return_clause },
                quote! {
                    let #result_local: #checked_return = (|| { #body })();
                    #project
                },
            )
        }
    };
    (
        quote! {
            fn #method_ident (#receiver, #(#args),*) #return_clause {
                #body
            }
        },
        None,
    )
}

/// Admits a consuming copied return before any owner transfer.
/// Output buffers enforce their own whole-capacity policy during argument
/// preparation on both sides; repeating it here would add redundant checks.
/// Ordinary copied returns still use actual-output accounting after dispatch.
fn consuming_return_checks(nc: &syn::Path, method: &AbiMethod) -> Vec<proc_macro2::TokenStream> {
    match (method.args.iter().any(AbiArg::is_owner), &method.ok.kind) {
        (true, AbiReturnKind::Plain) => {
            let ty = &method.ok.rust_ty;
            vec![quote! { #nc::check_inline_output::<#ty>() }]
        }
        _ => Vec::new(),
    }
}

/// Emits the safe Rust receiver corresponding to one validated COM method.
fn safe_receiver(receiver: AbiReceiver) -> proc_macro2::TokenStream {
    match receiver {
        AbiReceiver::Shared => quote! { &self },
        AbiReceiver::Mutable => quote! { &mut self },
    }
}

/// Emits the physical descriptor for one lowered parameter.
fn method_param_descriptor(nc: &syn::Path, arg: &crate::codegen::model::AbiArg) -> proc_macro2::TokenStream {
    let name = arg.ident.to_string();
    let passing = arg_passing_descriptor(nc, arg);
    let ty = arg_type_descriptor(nc, arg);
    quote! {
        #nc::NcMethodParamDescriptor {
            name: #nc::NcStaticUtf8::from_static(#name),
            passing: #passing,
            ty: #ty,
        }
    }
}

/// Emits the physical descriptor for one successful return contract.
fn method_return_descriptor(nc: &syn::Path, method: &AbiMethod) -> proc_macro2::TokenStream {
    let passing = return_passing_descriptor(nc, method);
    let ty = return_type_descriptor(nc, method);
    quote! {
        #nc::NcMethodReturnDescriptor {
            passing: #passing,
            ty: #ty,
        }
    }
}

/// Maps an argument kind to its C-shaped passing descriptor.
fn arg_passing_descriptor(nc: &syn::Path, arg: &crate::codegen::model::AbiArg) -> proc_macro2::TokenStream {
    match &arg.kind {
        AbiArgKind::ComBox { mode_ty, .. } => {
            let mode = threading_mode_expr(nc, mode_ty.as_deref());
            quote! { #nc::NcAbiPassingDescriptor::from_abi_passing(#nc::NcAbiPassing::ComBoxIn { mode: #mode }) }
        }
        AbiArgKind::BorrowedValue { .. } => quote! {
            #nc::NcAbiPassingDescriptor::from_abi_passing(#nc::NcAbiPassing::BorrowedValue)
        },
        AbiArgKind::Plain => quote! {
            #nc::NcAbiPassingDescriptor::from_abi_passing(#nc::NcAbiPassing::Value)
        },
        AbiArgKind::CopyFromBufferOffset { .. } => quote! {
            #nc::NcAbiPassingDescriptor::from_abi_passing(#nc::NcAbiPassing::CopyFromBufferOffset)
        },
        AbiArgKind::OutputBuffer { .. } => quote! {
            #nc::NcAbiPassingDescriptor::from_abi_passing(#nc::NcAbiPassing::OutputBuffer)
        },
        AbiArgKind::ComRef { mode_ty, access, .. } => {
            let mode = threading_mode_expr(nc, mode_ty.as_deref());
            let passing = match access {
                InterfaceBorrow::Shared => quote! { ComRef },
                InterfaceBorrow::OptionalShared => quote! { OptionalComRef },
                InterfaceBorrow::Mutable => quote! { ComMut },
                InterfaceBorrow::OptionalMutable => quote! { OptionalComMut },
            };
            quote! {
                #nc::NcAbiPassingDescriptor::from_abi_passing(#nc::NcAbiPassing::#passing {
                    mode: #mode,
                })
            }
        }
    }
}

/// Maps an argument's source type to its canonical ABI type descriptor.
fn arg_type_descriptor(nc: &syn::Path, arg: &crate::codegen::model::AbiArg) -> proc_macro2::TokenStream {
    match &arg.kind {
        AbiArgKind::BorrowedValue { value_ty } => quote! {
            #nc::NcAbiTypeDescriptor::from_abi_type(#nc::NcAbiType::Aggregate(
                <#value_ty as #nc::ComValueType>::VALUE_SIGNATURE
            ))
        },
        AbiArgKind::Plain => {
            let ty = &arg.rust_ty;
            quote! {
                #nc::NcAbiTypeDescriptor::from_abi_type(#nc::__nc_abi_type::<#ty>())
            }
        }
        AbiArgKind::CopyFromBufferOffset { element_ty } | AbiArgKind::OutputBuffer { element_ty } => {
            let element_ty = element_ty.as_ref();
            quote! {
                #nc::NcAbiTypeDescriptor::from_abi_type(#nc::__nc_abi_plain_type::<#element_ty>())
            }
        }
        AbiArgKind::ComRef { interface_ty, .. } | AbiArgKind::ComBox { interface_ty, .. } => {
            let interface_ty = interface_ty.as_ref();
            quote! {
                #nc::NcAbiTypeDescriptor::from_interface(
                    <#interface_ty as #nc::ComInterface>::INTERFACE_ID,
                )
            }
        }
    }
}

/// Maps a return kind to its C-shaped output passing descriptor.
fn return_passing_descriptor(nc: &syn::Path, method: &AbiMethod) -> proc_macro2::TokenStream {
    match &method.ok.kind {
        AbiReturnKind::ScopedLoan { mode_ty, mutable, .. } => {
            let mode = threading_mode_expr(nc, mode_ty.as_deref());
            let passing = if *mutable {
                quote! { ScopedComMutOut }
            } else {
                quote! { ScopedComRefOut }
            };
            quote! { #nc::NcAbiPassingDescriptor::from_abi_passing(#nc::NcAbiPassing::#passing { mode: #mode }) }
        }
        AbiReturnKind::BorrowedLoan { mode_ty, mutable, optional, .. } => {
            let mode = threading_mode_expr(nc, mode_ty.as_deref());
            let passing = match (mutable, optional) {
                (false, false) => quote! { ComRefOut },
                (false, true) => quote! { OptionalComRefOut },
                (true, false) => quote! { ComMutOut },
                (true, true) => quote! { OptionalComMutOut },
            };
            quote! { #nc::NcAbiPassingDescriptor::from_abi_passing(#nc::NcAbiPassing::#passing { mode: #mode }) }
        }
        AbiReturnKind::Void => quote! {
            #nc::NcAbiPassingDescriptor::from_abi_passing(#nc::NcAbiPassing::Void)
        },
        AbiReturnKind::Plain => quote! {
            #nc::NcAbiPassingDescriptor::from_abi_passing(#nc::NcAbiPassing::Out)
        },
        AbiReturnKind::ComPtr { mode_ty, ownership, optional, .. } => {
            let mode = threading_mode_expr(nc, mode_ty.as_deref());
            let passing = match ownership {
                crate::codegen::model::InterfaceOwnership::Shared if *optional => quote! { OptionalComPtrOut },
                crate::codegen::model::InterfaceOwnership::Shared => quote! { ComPtrOut },
                crate::codegen::model::InterfaceOwnership::Exclusive => quote! { ComBoxOut },
                crate::codegen::model::InterfaceOwnership::WeakShared => quote! { WeakComPtrOut },
            };
            quote! {
                #nc::NcAbiPassingDescriptor::from_abi_passing(#nc::NcAbiPassing::#passing {
                    mode: #mode,
                })
            }
        }
    }
}

/// Maps a successful return type to its canonical ABI type descriptor.
fn return_type_descriptor(nc: &syn::Path, method: &AbiMethod) -> proc_macro2::TokenStream {
    match &method.ok.kind {
        AbiReturnKind::Void => quote! {
            #nc::NcAbiTypeDescriptor::from_abi_type(#nc::NcAbiType::Void)
        },
        AbiReturnKind::Plain => {
            let ty = &method.ok.rust_ty;
            quote! {
                #nc::NcAbiTypeDescriptor::from_abi_type(#nc::__nc_abi_type::<#ty>())
            }
        }
        AbiReturnKind::ComPtr { interface_ty, .. } | AbiReturnKind::ScopedLoan { interface_ty, .. } | AbiReturnKind::BorrowedLoan { interface_ty, .. } => {
            let interface_ty = interface_ty.as_ref();
            quote! {
                #nc::NcAbiTypeDescriptor::from_interface(
                    <#interface_ty as #nc::ComInterface>::INTERFACE_ID,
                )
            }
        }
    }
}

/// Expands one logical argument into its raw vtable parameter list.
/// Buffer counts always use core's u64, independent of application type aliases.
fn raw_vtable_arg_params(arg: &crate::codegen::model::AbiArg) -> Vec<proc_macro2::TokenStream> {
    let ident = &arg.binding;
    match &arg.kind {
        AbiArgKind::Plain | AbiArgKind::BorrowedValue { .. } | AbiArgKind::ComRef { .. } | AbiArgKind::ComBox { .. } => {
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
fn safe_arg_preparation(nc: &syn::Path, arg: &crate::codegen::model::AbiArg) -> Option<proc_macro2::TokenStream> {
    match &arg.kind {
        AbiArgKind::ComBox { .. } => None,
        AbiArgKind::Plain => {
            let ident = &arg.binding;
            Some(quote! { let #ident = #nc::encode_inline(&#ident)?; })
        }
        AbiArgKind::OutputBuffer { .. } => {
            let ident = &arg.binding;
            Some(quote! { let mut #ident = #ident.prepare()?; })
        }
        AbiArgKind::CopyFromBufferOffset { .. } => {
            let ident = &arg.binding;
            Some(quote! { let #ident = #nc::EncodedInput::new(#ident)?; })
        }
        AbiArgKind::BorrowedValue { .. } | AbiArgKind::ComRef { .. } => None,
    }
}

/// Emits the raw values passed for one source-level safe argument.
fn safe_vtable_call_args(arg: &crate::codegen::model::AbiArg) -> Vec<proc_macro2::TokenStream> {
    let ident = &arg.binding;
    match &arg.kind {
        AbiArgKind::ComBox { .. } => {
            let slot = owner_slot_ident(ident);
            vec![quote! { #slot }]
        }
        AbiArgKind::BorrowedValue { .. } => vec![quote! { #ident.as_ptr() }],
        AbiArgKind::Plain => vec![quote! { #ident }],
        AbiArgKind::ComRef {
            access: InterfaceBorrow::OptionalShared | InterfaceBorrow::OptionalMutable,
            ..
        } => {
            vec![quote! { #ident.as_ref().map(|#ident| #ident.as_raw()).unwrap_or_default() }]
        }
        AbiArgKind::ComRef { .. } => vec![quote! { #ident.as_raw() }],
        AbiArgKind::CopyFromBufferOffset { .. } => vec![quote! { #ident.offset() }, quote! { #ident.len() }, quote! { #ident.as_ptr() }],
        AbiArgKind::OutputBuffer { .. } => vec![
            quote! { #ident.offset() },
            quote! { #ident.capacity() },
            quote! { #ident.as_mut_ptr() },
            quote! { #ident.written_ptr() },
        ],
    }
}

/// Names private owner wire slots hygienically so user arguments cannot alias them.
fn owner_slot_ident(ident: &syn::Ident) -> syn::Ident {
    private_ident(&format!("{ident}_owner_slot"))
}

/// Names a snapshot of the exact pair checked at ownership completion.
fn owner_original_ident(ident: &syn::Ident) -> syn::Ident {
    private_ident(&format!("{ident}_owner_original"))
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

/// Names the decoded backing retained until provider buffer writeback completes.
fn buffer_values_ident(ident: &syn::Ident) -> syn::Ident {
    private_ident(&format!("{ident}_values"))
}

/// Emits the logical threading mode for an optional pointer marker type.
fn threading_mode_expr(nc: &syn::Path, mode_ty: Option<&syn::Type>) -> proc_macro2::TokenStream {
    match mode_ty {
        Some(mode_ty) => quote! { <#mode_ty as #nc::ThreadingModel>::ABI_THREADING_MODE },
        None => quote! { <#nc::ThreadLocal as #nc::ThreadingModel>::ABI_THREADING_MODE },
    }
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
