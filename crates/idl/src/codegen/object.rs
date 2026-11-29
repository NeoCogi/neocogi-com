//! Binds Rust implementations to static COM interfaces and typed storage.
//!
//! Each private allocation owns the common lifetime header, ownership-specific
//! borrow authority, and a fully initialized Rust value. Static tables carry interfaces.
//! Metadata, table bindings, and QueryInterface share the same compile-time set.
//! Typed storage helpers, threading proofs, and generated constructors
//! preserve the one allocation and its concrete implementation type.
//! Weak references can retain storage after value destruction, but no constructor
//! exposes an allocation before initializing that value.

use quote::quote;
use syn::ItemStruct;

use crate::codegen::args::{ObjectArgs, ObjectOwnership};
use crate::codegen::util::{PrivateNames, sdk_crate_path};

/// Generates compact interface bindings, typed borrow adapters and legal constructors.
pub fn expand_com_object(args: ObjectArgs, input: ItemStruct) -> proc_macro2::TokenStream {
    let nc = sdk_crate_path(args.runtime_crate.as_ref());
    let declared_paths = args.interfaces.iter().map(|interface| &interface.abi_path);
    let mut names = PrivateNames::new(quote! { #input #nc #(#declared_paths)* });
    let object_pointer = names.binding("__nc_object_pointer");
    let target_interface = names.fresh("__NcTargetInterface");
    let object_ident = &input.ident;
    // Rust implementation generics stay inside the allocating binary, and COM
    // pointers cannot carry the lifetime of borrowed application storage.
    let generic = !input.generics.params.is_empty();
    if input.generics.lifetimes().next().is_some() {
        return syn::Error::new_spanned(
            &input.generics,
            "COM implementation objects must own their state; lifetime parameters are not supported",
        )
        .to_compile_error();
    }
    let mut generics = input.generics.clone();
    if generic {
        let (_, types, _) = input.generics.split_for_impl();
        generics.make_where_clause().predicates.push(syn::parse_quote!(#object_ident #types: 'static));
    }
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    let object_type = quote! { #object_ident #type_generics };

    // Query order and exported metadata use the same derived-first ancestry.
    // Shared bases are advertised once even when several branches expose them.
    let declared_chains = args
        .interfaces
        .iter()
        .map(|iface| {
            let abi = &iface.abi_path;
            quote! { &#abi::INTERFACE_CHAIN }
        })
        .collect::<Vec<_>>();
    let interface_chains = quote! { &[#(#declared_chains,)*] };
    // This expression contains contract types only, never implementation type
    // parameters. Fixed-size arrays therefore also work for generic Rust owners.
    let interface_count = quote! { #nc::__nc_count_object_interfaces(#interface_chains) };
    let providers = args.interfaces.iter().map(|iface| &iface.vtable_for_path).collect::<Vec<_>>();
    let abis = args.interfaces.iter().map(|iface| &iface.abi_path).collect::<Vec<_>>();
    // Only the selected provider policy exists; shared calls have no dynamic
    // exclusive-admission branch. All unsafe layout work belongs to typed support.
    let unknown_vtable = match args.ownership {
        ObjectOwnership::Shared => quote! { &#nc::lifetime::SHARED_UNKNOWN_VTABLE },
        ObjectOwnership::Exclusive => quote! { &#nc::lifetime::EXCLUSIVE_UNKNOWN_VTABLE },
    };
    let storage = match args.ownership {
        ObjectOwnership::Shared => quote! { #nc::__ComSharedInner<Self> },
        ObjectOwnership::Exclusive => quote! { #nc::__ComBoxedInner<Self> },
    };
    let shared = matches!(args.ownership, ObjectOwnership::Shared).then(|| {
        quote! {
            impl #impl_generics #nc::__NcSharedConstructor for #object_type #where_clause {
                fn __nc_construct_shared<#target_interface: #nc::ComInterface>(self) -> #nc::ComPtr<#target_interface>
                where
                    Self: #nc::__ComSupportsInterfaceThreading<<#target_interface as #nc::ComInterface>::Threading>,
                {
                    // SAFETY: generated tables and borrow adapters use this exact shared storage.
                    unsafe { <#storage>::into_shared::<#target_interface>(self) }
                }
            }
        }
    });

    // Shared allocations cannot manufacture a whole-value writer, even if
    // this class later gains another interface or a typed local projection.
    let exclusive = matches!(args.ownership, ObjectOwnership::Exclusive).then(|| {
        quote! {
            // SAFETY: this class supplies unique storage and native callers lend
            // an exclusive target through each mutable slot.
            unsafe impl #impl_generics #nc::ComExclusiveObject for #object_type #where_clause {
                unsafe fn borrow_abi_mut<'a>(
                    #object_pointer: *mut ::core::ffi::c_void,
                ) -> ::core::result::Result<&'a mut Self, #nc::NcStatus> {
                    // SAFETY: the caller grants live, exclusive access to this allocation.
                    unsafe { <#storage>::borrow_mut(#object_pointer) }
                }
            }

            impl #impl_generics #nc::__NcBoxConstructor for #object_type #where_clause {
                fn __nc_construct_box<#target_interface: #nc::ComInterface>(self) -> #nc::ComBox<#target_interface>
                where
                    Self: #nc::__ComSupportsInterfaceThreading<<#target_interface as #nc::ComInterface>::Threading>,
                {
                    // SAFETY: the generated boxed borrow adapters and catalog select
                    // this implementation's exact storage and signed dispatch.
                    unsafe { <#storage>::into_exclusive::<#target_interface>(self) }
                }
            }
        }
    });
    let binding_imports = names.binding_imports();
    quote! {
        #input
        const _: () = {
        #binding_imports

        impl #impl_generics #object_type #where_clause {
            /// Number of queryable contracts, including canonical IUnknown.
            /// The expression depends on contract types, never implementation generics.
            /// The count type remains primitive even when a generic is named usize.
            pub const COM_INTERFACE_COUNT: ::core::primitive::usize = #interface_count;

        }

        // SAFETY: construction, typed storage recovery, tables, and threading
        // are generated together and select one concrete ownership policy.
        unsafe impl #impl_generics #nc::ComObject for #object_type #where_clause {
            /// Canonical lifecycle prefix selected with the concrete storage policy.
            const UNKNOWN_VTABLE: &'static #nc::IUnknownVTable = #unknown_vtable;
            /// One trait-owned static table; no inherent forwarding member is emitted.
            const VTABLES: &'static [*const #nc::IUnknownVTable] = &{
                // Explicit Rust roots may use aliases. Each provider's nominal
                // vtable must agree with the marker supplying its descriptors.
                #(
                    let _: fn(&'static #nc::NcInterfaceId) -> <#abis as #nc::ComInterface>::VTable =
                        #providers::<Self>::with_identity;
                )*
                #nc::__nc_object_interface_vtables::<Self, { #interface_count }>(
                    <Self as #nc::ComObject>::UNKNOWN_VTABLE,
                    #interface_chains,
                    &[#(&#providers::<Self>::INTERFACE_TABLE,)*],
                )
            };

            unsafe fn borrow_abi_ref<'a>(
                #object_pointer: *mut ::core::ffi::c_void,
            ) -> ::core::result::Result<&'a Self, #nc::NcStatus> {
                // SAFETY: caller retains the exact storage allocated by our constructor.
                unsafe { <#storage>::borrow_ref(#object_pointer) }
            }

        }

        #shared
        #exclusive
        };
    }
}
