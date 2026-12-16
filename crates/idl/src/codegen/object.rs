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
use syn::{ItemStruct, ext::IdentExt};

use crate::codegen::args::{ObjectArgs, ObjectInterface, ObjectOwnership, ObjectPersistence};
use crate::codegen::util::{PrivateNames, sdk_crate_path};

/// Generates compact interface bindings, typed borrow adapters and legal constructors.
pub fn expand_com_object(mut args: ObjectArgs, mut input: ItemStruct) -> proc_macro2::TokenStream {
    let nc = sdk_crate_path(args.runtime_crate.as_ref());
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
    if generic && (matches!(args.persist, ObjectPersistence::Named(_)) || args.after_deserialize.is_some()) {
        return syn::Error::new_spanned(&input.generics, "give the persisted specialization a named concrete COM struct").to_compile_error();
    }
    let generate_persistence = !generic && !matches!(args.persist, ObjectPersistence::Disabled);
    let authored_roots = args.interfaces.len();
    if generate_persistence {
        args.interfaces.push(ObjectInterface {
            abi_path: syn::parse_quote!(#nc::persistence::IPersistableAbi),
            vtable_for_path: syn::parse_quote!(#nc::persistence::IPersistableVtblFor),
        });
    }
    let declared_paths = args.interfaces.iter().map(|interface| &interface.abi_path);
    let hook = &args.after_deserialize;
    let mut names = PrivateNames::new(quote! { #input #nc #(#declared_paths)* #hook });
    let persisted = match generate_persistence
        .then(|| super::object_persistence::lower(&mut input, &args, &nc, &mut names))
        .transpose()
    {
        Ok(persisted) => persisted,
        Err(error) => return error.to_compile_error(),
    };
    let object_pointer = names.binding("__nc_object_pointer");
    let target_interface = names.fresh("__NcTargetInterface");
    let object_ident = &input.ident;
    let class_name = object_ident.unraw().to_string();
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
    let interface_count = if authored_roots == 0 || (generic && matches!(args.persist, ObjectPersistence::Implicit)) {
        interface_count
    } else if !generate_persistence {
        // An authored interface could inherit IPersistable under another name.
        // Adding its chain must contribute exactly one new IID.
        let count = names.binding("__nc_object_interface_count");
        quote! {{
            let #count = #interface_count;
            ::core::assert!(
                #count + 1 == #nc::__nc_count_object_interfaces(&[#(#declared_chains,)* &#nc::persistence::IPersistableAbi::INTERFACE_CHAIN]),
                "persist = false excludes IPersistable from the declared interfaces",
            );
            #count
        }}
    } else {
        let authored = &declared_chains[..authored_roots];
        let count = names.binding("__nc_object_interface_count");
        // The catalog keeps the first root claiming an IID. Its persistence
        // facet must come from the generated root, after the authored roots.
        quote! {{
            let #count = #interface_count;
            ::core::assert!(
                #count == #nc::__nc_count_object_interfaces(&[#(#authored,)*]) + 1,
                "concrete #[com_object] supplies IPersistable automatically. Remove it from the declared interfaces.",
            );
            #count
        }}
    };
    let implementations = args.interfaces.iter().map(|iface| &iface.vtable_for_path).collect::<Vec<_>>();
    let abis = args.interfaces.iter().map(|iface| &iface.abi_path).collect::<Vec<_>>();
    // Generate the concrete storage type once. Method thunks borrow the
    // receiver through that type's layout.
    let ordinary_vtable = quote! {
        &#nc::NcObjectUnknownVTable::ordinary(
            ::core::concat!(::core::module_path!(), "::", #class_name),
        )
    };
    let (unknown_vtable, persistence_definitions) = match persisted {
        Some(persisted) => (persisted.table, persisted.definitions),
        None => (ordinary_vtable, Default::default()),
    };
    let storage = match args.ownership {
        ObjectOwnership::Shared => quote! { #nc::__ComSharedInner<Self> },
        ObjectOwnership::Exclusive => quote! { #nc::__ComBoxedInner<Self> },
    };
    let shared = matches!(args.ownership, ObjectOwnership::Shared).then(|| {
        quote! {
            impl #impl_generics #nc::__NcSharedConstructor for #object_type #where_clause {
                fn __nc_construct_shared<#target_interface: #nc::ComInterface>(self) -> #nc::ComArc<#target_interface>
                where
                    #target_interface: #nc::__NcSupportedBy<Self>,
                {
                    // SAFETY: generated tables and borrow adapters use this exact shared storage.
                    unsafe { <#storage>::into_shared::<#target_interface>(self) }
                }

                fn __nc_try_construct_shared<#target_interface: #nc::ComInterface>(self)
                    -> ::core::result::Result<#nc::ComArc<#target_interface>, #nc::NcStatus>
                where
                    #target_interface: #nc::__NcSupportedBy<Self>,
                {
                    // SAFETY: the same typed storage supplies the infallible constructor.
                    unsafe { <#storage>::try_into_shared::<#target_interface>(self) }
                }
            }
        }
    });

    // Shared allocations cannot manufacture a whole-value writer, even if
    // this class later gains another interface or a typed local projection.
    let exclusive = matches!(args.ownership, ObjectOwnership::Exclusive).then(|| {
        quote! {
            // SAFETY: this class supplies unique storage and native callers provide
            // an exclusive target through each mutable slot.
            unsafe impl #impl_generics #nc::ComExclusiveObject for #object_type #where_clause {
                unsafe fn borrow_abi_mut<'a>(
                    #object_pointer: ::core::ptr::NonNull<::core::ffi::c_void>,
                ) -> ::core::result::Result<&'a mut Self, #nc::NcStatus> {
                    // SAFETY: the caller grants live, exclusive access to this allocation.
                    ::core::result::Result::Ok(unsafe { <#storage>::borrow_mut(#object_pointer) })
                }
            }

            impl #impl_generics #nc::__NcBoxConstructor for #object_type #where_clause {
                fn __nc_construct_box<#target_interface: #nc::ComInterface>(self) -> #nc::ComBox<#target_interface>
                where
                    #target_interface: #nc::__NcSupportedBy<Self>,
                {
                    // SAFETY: the generated boxed borrow adapters and interface tables select
                    // this implementation's exact storage and signed dispatch.
                    unsafe { <#storage>::into_exclusive::<#target_interface>(self) }
                }

                fn __nc_try_construct_box<#target_interface: #nc::ComInterface>(self)
                    -> ::core::result::Result<#nc::ComBox<#target_interface>, #nc::NcStatus>
                where
                    #target_interface: #nc::__NcSupportedBy<Self>,
                {
                    // SAFETY: the same typed storage supplies the infallible constructor.
                    unsafe { <#storage>::try_into_exclusive::<#target_interface>(self) }
                }
            }
        }
    });
    let binding_imports = names.binding_imports();
    quote! {
        #input
        const _: () = {
        #binding_imports
        #persistence_definitions

        impl #impl_generics #object_type #where_clause {
            /// Number of interfaces implemented by this object, including `IUnknown`.
            /// The expression depends on contract types, never implementation generics.
            /// The count type remains primitive even when a generic is named usize.
            pub const COM_INTERFACE_COUNT: ::core::primitive::usize = #interface_count;

        }

        // SAFETY: construction, typed storage recovery, tables, and threading
        // are generated together and select one concrete ownership policy.
        unsafe impl #impl_generics #nc::ComObject for #object_type #where_clause {
            /// The allocating module's `IUnknown` vtable.
            const UNKNOWN_VTABLE: &'static #nc::NcObjectUnknownVTable = #unknown_vtable;
            /// The vtables for this object's interfaces, with `IUnknown` at index zero.
            const VTABLES: &'static [*const #nc::IUnknownVTable] = &{
                // Explicit Rust roots may use aliases. Each implementation's nominal
                // vtable must agree with the marker supplying its identity chain.
                #(
                    let _: fn(&'static #nc::NcInterfaceId) -> <#abis as #nc::ComInterface>::VTable =
                        #implementations::<Self>::with_identity;
                )*
                #nc::__nc_object_interface_vtables::<Self, { #interface_count }>(
                    #interface_chains,
                    &[#(&#implementations::<Self>::INTERFACE_TABLE,)*],
                )
            };

            unsafe fn borrow_abi_ref<'a>(
                #object_pointer: ::core::ptr::NonNull<::core::ffi::c_void>,
            ) -> ::core::result::Result<&'a Self, #nc::NcStatus> {
                // SAFETY: caller retains the exact storage allocated by our constructor.
                ::core::result::Result::Ok(unsafe { <#storage>::borrow_ref(#object_pointer) })
            }

        }

        #shared
        #exclusive
        };
    }
}
