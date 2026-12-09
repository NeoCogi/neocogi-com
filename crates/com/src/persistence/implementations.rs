// Generated from core/schemas/neocogi/com/persistence/objects.ncidl.
// Regenerate: NC_UPDATE_PERSISTENCE_BINDINGS=1 cargo test -p neocogi-idl persistence_bindings_match_idl

use super::*;
#[doc(hidden)]
/// Statically typed vtable and lifecycle adapters for one implementation type.
pub struct IObjectChildrenVtblFor<__NcImplementation>(
    /// Associates dispatch with T without allocating or owning a value.
    ::core::marker::PhantomData<__NcImplementation>,
);
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_dispatch_value, identity as __nc_arg_0, identity as __nc_this,
        identity as __nc_status, identity as __nc_value, identity as __nc_raw,
        identity as __nc_result, identity as __nc_out, identity as __nc_identity,
    };
    impl<__NcImplementation> IObjectChildrenVtblFor<__NcImplementation>
    where
        __NcImplementation: IObjectChildren + crate::ComObject,
    {
        /// Distinct interface entries in the canonical metadata order.
        /// T fixes each vtable's implementation; entries own no object state.
        pub const INTERFACE_TABLE: [crate::ComInterfaceTableEntry<
            __NcImplementation,
        >; 1usize] = {
            [
                unsafe {
                    crate::ComInterfaceTableEntry::new(
                        <IObjectChildrenAbi as crate::ComInterface>::INTERFACE_ID,
                        &Self::VTABLE as *const IObjectChildrenVTable
                            as *const crate::IUnknownVTable,
                    )
                },
            ]
        };
        /// Table for a standalone projection of this interface.
        pub const VTABLE: IObjectChildrenVTable = Self::with_identity(
            &<IObjectChildrenAbi as crate::ComInterface>::INTERFACE_ID,
        );
        /// Builds an inherited prefix advertising the actual outer projection.
        pub const fn with_identity(
            __nc_identity: &'static crate::NcInterfaceId,
        ) -> IObjectChildrenVTable {
            IObjectChildrenVTable {
                unknown: crate::IUnknownVTable {
                    interface_id: __nc_identity,
                },
                count: Self::count_thunk,
                get: Self::get_thunk,
            }
        }
        /// Returns the number of fully initialized child objects.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:7:8` (module `neocogi.com.persistence`).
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
        unsafe extern "C" fn count_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComObject>::borrow_abi_ref(__nc_this)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_result = <__NcImplementation as IObjectChildren>::count(
                __nc_dispatch_value,
            );
            match __nc_result {
                ::core::result::Result::Ok(__nc_value) => {
                    let __nc_raw = match crate::encode_inline(&__nc_value) {
                        ::core::result::Result::Ok(__nc_raw) => __nc_raw,
                        ::core::result::Result::Err(__nc_status) => {
                            return __nc_status.normalize_error();
                        }
                    };
                    unsafe {
                        __nc_out.write(__nc_raw);
                    }
                    crate::NC_OK
                }
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Returns an owned reference; indices must be less than count.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:9:8` (module `neocogi.com.persistence`).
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
        unsafe extern "C" fn get_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ComArc<crate::IUnknown>,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0 = match unsafe {
                crate::decode_inline::<::core::primitive::u32>(&__nc_arg_0)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComObject>::borrow_abi_ref(__nc_this)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_result = <__NcImplementation as IObjectChildren>::get(
                __nc_dispatch_value,
                __nc_arg_0,
            );
            match __nc_result {
                ::core::result::Result::Ok(__nc_value) => {
                    unsafe {
                        __nc_out.write(__nc_value);
                    }
                    crate::NC_OK
                }
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
    }
};
#[doc(hidden)]
/// Statically typed vtable and lifecycle adapters for one implementation type.
pub struct IObjectReaderVtblFor<__NcImplementation>(
    /// Associates dispatch with T without allocating or owning a value.
    ::core::marker::PhantomData<__NcImplementation>,
);
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_dispatch_value, identity as __nc_arg_0, identity as __nc_this,
        identity as __nc_status, identity as __nc_value, identity as __nc_result,
        identity as __nc_out, identity as __nc_identity,
    };
    impl<__NcImplementation> IObjectReaderVtblFor<__NcImplementation>
    where
        __NcImplementation: IObjectReader + crate::ComExclusiveObject,
    {
        /// Distinct interface entries in the canonical metadata order.
        /// T fixes each vtable's implementation; entries own no object state.
        pub const INTERFACE_TABLE: [crate::ComInterfaceTableEntry<
            __NcImplementation,
        >; 2usize] = {
            let _: fn(
                &'static crate::NcInterfaceId,
            ) -> <crate::serialization::IDeserializerAbi as crate::ComInterface>::VTable = crate::serialization::IDeserializerVtblFor::<
                __NcImplementation,
            >::with_identity;
            [
                unsafe {
                    crate::ComInterfaceTableEntry::new(
                        <IObjectReaderAbi as crate::ComInterface>::INTERFACE_ID,
                        &Self::VTABLE as *const IObjectReaderVTable
                            as *const crate::IUnknownVTable,
                    )
                },
                crate::serialization::IDeserializerVtblFor::<
                    __NcImplementation,
                >::INTERFACE_TABLE[0usize]
                    .checked_contract(
                        crate::serialization::IDeserializerAbi::INTERFACE_CHAIN[0usize],
                    ),
            ]
        };
        /// Table for a standalone projection of this interface.
        pub const VTABLE: IObjectReaderVTable = Self::with_identity(
            &<IObjectReaderAbi as crate::ComInterface>::INTERFACE_ID,
        );
        /// Builds an inherited prefix advertising the actual outer projection.
        pub const fn with_identity(
            __nc_identity: &'static crate::NcInterfaceId,
        ) -> IObjectReaderVTable {
            IObjectReaderVTable {
                base: crate::serialization::IDeserializerVtblFor::<
                    __NcImplementation,
                >::with_identity(__nc_identity),
                read_arc: Self::read_arc_thunk,
                read_box: Self::read_box_thunk,
                read_weak_into: Self::read_weak_into_thunk,
                construction_context: Self::construction_context_thunk,
            }
        }
        /// Retrieves an owner of an earlier shared definition.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:54:8` (module `neocogi.com.persistence`).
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
        unsafe extern "C" fn read_arc_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ComArc<crate::IUnknown>,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComExclusiveObject>::borrow_abi_mut(
                    __nc_this,
                )
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_result = <__NcImplementation as IObjectReader>::read_arc(
                __nc_dispatch_value,
            );
            match __nc_result {
                ::core::result::Result::Ok(__nc_value) => {
                    unsafe {
                        __nc_out.write(__nc_value);
                    }
                    crate::NC_OK
                }
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Constructs and returns an inline exclusive owner.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:56:8` (module `neocogi.com.persistence`).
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
        unsafe extern "C" fn read_box_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ComBox<crate::IUnknown>,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComExclusiveObject>::borrow_abi_mut(
                    __nc_this,
                )
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_result = <__NcImplementation as IObjectReader>::read_box(
                __nc_dispatch_value,
            );
            match __nc_result {
                ::core::result::Result::Ok(__nc_value) => {
                    unsafe {
                        __nc_out.write(__nc_value);
                    }
                    crate::NC_OK
                }
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Binds a weak field once all of the shared definitions are available.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:58:8` (module `neocogi.com.persistence`).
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
        unsafe extern "C" fn read_weak_into_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0: crate::NcRawSharedBorrow<self::IWeakAssignmentAbi>,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0 = match unsafe {
                crate::SharedBorrow::<self::IWeakAssignmentAbi>::try_from_raw(__nc_arg_0)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComExclusiveObject>::borrow_abi_mut(
                    __nc_this,
                )
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_result = <__NcImplementation as IObjectReader>::read_weak_into(
                __nc_dispatch_value,
                __nc_arg_0,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Provides an optional caller-supplied construction capability.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:60:8` (module `neocogi.com.persistence`).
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
        unsafe extern "C" fn construction_context_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::NcRawSharedOwner<crate::IUnknown>,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComExclusiveObject>::borrow_abi_mut(
                    __nc_this,
                )
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_result = <__NcImplementation as IObjectReader>::construction_context(
                __nc_dispatch_value,
            );
            match __nc_result {
                ::core::result::Result::Ok(__nc_value) => {
                    unsafe {
                        __nc_out
                            .write(
                                __nc_value.map(crate::ComArc::into_raw).unwrap_or_default(),
                            );
                    }
                    crate::NC_OK
                }
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
    }
};
#[doc(hidden)]
/// Statically typed vtable and lifecycle adapters for one implementation type.
pub struct IObjectWriterVtblFor<__NcImplementation>(
    /// Associates dispatch with T without allocating or owning a value.
    ::core::marker::PhantomData<__NcImplementation>,
);
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_dispatch_value, identity as __nc_arg_0,
        identity as __nc_arg_0_0, identity as __nc_arg_0_1, identity as __nc_arg_0_2,
        identity as __nc_this, identity as __nc_status, identity as __nc_value,
        identity as __nc_result, identity as __nc_identity,
    };
    impl<__NcImplementation> IObjectWriterVtblFor<__NcImplementation>
    where
        __NcImplementation: IObjectWriter + crate::ComExclusiveObject,
    {
        /// Distinct interface entries in the canonical metadata order.
        /// T fixes each vtable's implementation; entries own no object state.
        pub const INTERFACE_TABLE: [crate::ComInterfaceTableEntry<
            __NcImplementation,
        >; 2usize] = {
            let _: fn(
                &'static crate::NcInterfaceId,
            ) -> <crate::serialization::ISerializerAbi as crate::ComInterface>::VTable = crate::serialization::ISerializerVtblFor::<
                __NcImplementation,
            >::with_identity;
            [
                unsafe {
                    crate::ComInterfaceTableEntry::new(
                        <IObjectWriterAbi as crate::ComInterface>::INTERFACE_ID,
                        &Self::VTABLE as *const IObjectWriterVTable
                            as *const crate::IUnknownVTable,
                    )
                },
                crate::serialization::ISerializerVtblFor::<
                    __NcImplementation,
                >::INTERFACE_TABLE[0usize]
                    .checked_contract(
                        crate::serialization::ISerializerAbi::INTERFACE_CHAIN[0usize],
                    ),
            ]
        };
        /// Table for a standalone projection of this interface.
        pub const VTABLE: IObjectWriterVTable = Self::with_identity(
            &<IObjectWriterAbi as crate::ComInterface>::INTERFACE_ID,
        );
        /// Builds an inherited prefix advertising the actual outer projection.
        pub const fn with_identity(
            __nc_identity: &'static crate::NcInterfaceId,
        ) -> IObjectWriterVTable {
            IObjectWriterVTable {
                base: crate::serialization::ISerializerVtblFor::<
                    __NcImplementation,
                >::with_identity(__nc_identity),
                begin_object: Self::begin_object_thunk,
                end_object: Self::end_object_thunk,
                write_arc: Self::write_arc_thunk,
                write_weak: Self::write_weak_thunk,
                write_box: Self::write_box_thunk,
            }
        }
        /// Opens the current concrete object's field record.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:40:8` (module `neocogi.com.persistence`).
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
        unsafe extern "C" fn begin_object_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0 = match unsafe {
                crate::decode_inline::<::core::primitive::u32>(&__nc_arg_0)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComExclusiveObject>::borrow_abi_mut(
                    __nc_this,
                )
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_result = <__NcImplementation as IObjectWriter>::begin_object(
                __nc_dispatch_value,
                __nc_arg_0,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Completes the current object's field record.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:42:8` (module `neocogi.com.persistence`).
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
        unsafe extern "C" fn end_object_thunk(
            __nc_this: *mut ::core::ffi::c_void,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComExclusiveObject>::borrow_abi_mut(
                    __nc_this,
                )
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_result = <__NcImplementation as IObjectWriter>::end_object(
                __nc_dispatch_value,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Writes an owning reference to an Arc definition.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:44:8` (module `neocogi.com.persistence`).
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
        unsafe extern "C" fn write_arc_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_0: crate::NcRawSharedBorrow<crate::IUnknown>,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_0 = match unsafe {
                crate::SharedBorrow::<crate::IUnknown>::try_from_raw(__nc_arg_0_0)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComExclusiveObject>::borrow_abi_mut(
                    __nc_this,
                )
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_result = <__NcImplementation as IObjectWriter>::write_arc(
                __nc_dispatch_value,
                __nc_arg_0_0,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Writes a weak reference to an Arc definition.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:46:8` (module `neocogi.com.persistence`).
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
        unsafe extern "C" fn write_weak_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_1: crate::NcSharedWeakRaw,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_1 = match unsafe {
                crate::WeakBorrow::<crate::IUnknown>::try_from_raw(__nc_arg_0_1)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComExclusiveObject>::borrow_abi_mut(
                    __nc_this,
                )
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_result = <__NcImplementation as IObjectWriter>::write_weak(
                __nc_dispatch_value,
                __nc_arg_0_1,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Writes an inline exclusive object.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:48:8` (module `neocogi.com.persistence`).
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
        unsafe extern "C" fn write_box_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_2: crate::NcRawBoxedBorrow<self::IPersistableAbi>,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_2 = match unsafe {
                crate::BoxBorrow::<self::IPersistableAbi>::try_from_raw(__nc_arg_0_2)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComExclusiveObject>::borrow_abi_mut(
                    __nc_this,
                )
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_result = <__NcImplementation as IObjectWriter>::write_box(
                __nc_dispatch_value,
                __nc_arg_0_2,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
    }
};
#[doc(hidden)]
/// Statically typed vtable and lifecycle adapters for one implementation type.
pub struct IPersistableVtblFor<__NcImplementation>(
    /// Associates dispatch with T without allocating or owning a value.
    ::core::marker::PhantomData<__NcImplementation>,
);
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_dispatch_value, identity as __nc_arg_0,
        identity as __nc_arg_0_0, identity as __nc_this, identity as __nc_status,
        identity as __nc_value, identity as __nc_raw, identity as __nc_result,
        identity as __nc_out, identity as __nc_identity,
    };
    impl<__NcImplementation> IPersistableVtblFor<__NcImplementation>
    where
        __NcImplementation: IPersistable + crate::ComObject,
    {
        /// Distinct interface entries in the canonical metadata order.
        /// T fixes each vtable's implementation; entries own no object state.
        pub const INTERFACE_TABLE: [crate::ComInterfaceTableEntry<
            __NcImplementation,
        >; 1usize] = {
            [
                unsafe {
                    crate::ComInterfaceTableEntry::new(
                        <IPersistableAbi as crate::ComInterface>::INTERFACE_ID,
                        &Self::VTABLE as *const IPersistableVTable
                            as *const crate::IUnknownVTable,
                    )
                },
            ]
        };
        /// Table for a standalone projection of this interface.
        pub const VTABLE: IPersistableVTable = Self::with_identity(
            &<IPersistableAbi as crate::ComInterface>::INTERFACE_ID,
        );
        /// Builds an inherited prefix advertising the actual outer projection.
        pub const fn with_identity(
            __nc_identity: &'static crate::NcInterfaceId,
        ) -> IPersistableVTable {
            IPersistableVTable {
                unknown: crate::IUnknownVTable {
                    interface_id: __nc_identity,
                },
                type_id: Self::type_id_thunk,
                schema_version: Self::schema_version_thunk,
                save_state: Self::save_state_thunk,
                child_count: Self::child_count_thunk,
                child: Self::child_thunk,
                write: Self::write_thunk,
            }
        }
        /// Identifies the registered construction recipe, not this object instance.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:15:8` (module `neocogi.com.persistence`).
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
        unsafe extern "C" fn type_id_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut <crate::NcGuid as crate::ComValue>::AbiRepr,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComObject>::borrow_abi_ref(__nc_this)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_result = <__NcImplementation as IPersistable>::type_id(
                __nc_dispatch_value,
            );
            match __nc_result {
                ::core::result::Result::Ok(__nc_value) => {
                    let __nc_raw = match crate::encode_inline(&__nc_value) {
                        ::core::result::Result::Ok(__nc_raw) => __nc_raw,
                        ::core::result::Result::Err(__nc_status) => {
                            return __nc_status.normalize_error();
                        }
                    };
                    unsafe {
                        __nc_out.write(__nc_raw);
                    }
                    crate::NC_OK
                }
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Identifies the persistent initialization schema, independently of COM ABI.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:17:8` (module `neocogi.com.persistence`).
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
        unsafe extern "C" fn schema_version_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComObject>::borrow_abi_ref(__nc_this)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_result = <__NcImplementation as IPersistable>::schema_version(
                __nc_dispatch_value,
            );
            match __nc_result {
                ::core::result::Result::Ok(__nc_value) => {
                    let __nc_raw = match crate::encode_inline(&__nc_value) {
                        ::core::result::Result::Ok(__nc_raw) => __nc_raw,
                        ::core::result::Result::Err(__nc_status) => {
                            return __nc_status.normalize_error();
                        }
                    };
                    unsafe {
                        __nc_out.write(__nc_raw);
                    }
                    crate::NC_OK
                }
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Exports initialization data without process-local resources. The returned length and contents stay stable throughout the save.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:19:8` (module `neocogi.com.persistence`).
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
        unsafe extern "C" fn save_state_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ComArc<crate::INcBytesAbi>,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComObject>::borrow_abi_ref(__nc_this)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_result = <__NcImplementation as IPersistable>::save_state(
                __nc_dispatch_value,
            );
            match __nc_result {
                ::core::result::Result::Ok(__nc_value) => {
                    unsafe {
                        __nc_out.write(__nc_value);
                    }
                    crate::NC_OK
                }
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Returns the number of owned persistent children; parent links are excluded.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:21:8` (module `neocogi.com.persistence`).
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
        unsafe extern "C" fn child_count_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComObject>::borrow_abi_ref(__nc_this)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_result = <__NcImplementation as IPersistable>::child_count(
                __nc_dispatch_value,
            );
            match __nc_result {
                ::core::result::Result::Ok(__nc_value) => {
                    let __nc_raw = match crate::encode_inline(&__nc_value) {
                        ::core::result::Result::Ok(__nc_raw) => __nc_raw,
                        ::core::result::Result::Err(__nc_status) => {
                            return __nc_status.normalize_error();
                        }
                    };
                    unsafe {
                        __nc_out.write(__nc_raw);
                    }
                    crate::NC_OK
                }
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Returns one child in the order described by the parent's initialization.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:23:8` (module `neocogi.com.persistence`).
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
        unsafe extern "C" fn child_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ComArc<crate::IUnknown>,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0 = match unsafe {
                crate::decode_inline::<::core::primitive::u32>(&__nc_arg_0)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComObject>::borrow_abi_ref(__nc_this)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_result = <__NcImplementation as IPersistable>::child(
                __nc_dispatch_value,
                __nc_arg_0,
            );
            match __nc_result {
                ::core::result::Result::Ok(__nc_value) => {
                    unsafe {
                        __nc_out.write(__nc_value);
                    }
                    crate::NC_OK
                }
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Writes the current concrete object's typed fields.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:25:8` (module `neocogi.com.persistence`).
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
        unsafe extern "C" fn write_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_0: crate::ComRaw<self::IObjectWriterAbi>,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_0 = unsafe {
                crate::ComMut::<self::IObjectWriterAbi>::from_raw(__nc_arg_0_0)
            };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComObject>::borrow_abi_ref(__nc_this)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_result = <__NcImplementation as IPersistable>::write(
                __nc_dispatch_value,
                __nc_arg_0_0,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
    }
};
#[doc(hidden)]
/// Statically typed vtable and lifecycle adapters for one implementation type.
pub struct IWeakAssignmentVtblFor<__NcImplementation>(
    /// Associates dispatch with T without allocating or owning a value.
    ::core::marker::PhantomData<__NcImplementation>,
);
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_dispatch_value, identity as __nc_arg_0, identity as __nc_this,
        identity as __nc_status, identity as __nc_value, identity as __nc_result,
        identity as __nc_identity,
    };
    impl<__NcImplementation> IWeakAssignmentVtblFor<__NcImplementation>
    where
        __NcImplementation: IWeakAssignment + crate::ComObject,
    {
        /// Distinct interface entries in the canonical metadata order.
        /// T fixes each vtable's implementation; entries own no object state.
        pub const INTERFACE_TABLE: [crate::ComInterfaceTableEntry<
            __NcImplementation,
        >; 1usize] = {
            [
                unsafe {
                    crate::ComInterfaceTableEntry::new(
                        <IWeakAssignmentAbi as crate::ComInterface>::INTERFACE_ID,
                        &Self::VTABLE as *const IWeakAssignmentVTable
                            as *const crate::IUnknownVTable,
                    )
                },
            ]
        };
        /// Table for a standalone projection of this interface.
        pub const VTABLE: IWeakAssignmentVTable = Self::with_identity(
            &<IWeakAssignmentAbi as crate::ComInterface>::INTERFACE_ID,
        );
        /// Builds an inherited prefix advertising the actual outer projection.
        pub const fn with_identity(
            __nc_identity: &'static crate::NcInterfaceId,
        ) -> IWeakAssignmentVTable {
            IWeakAssignmentVTable {
                unknown: crate::IUnknownVTable {
                    interface_id: __nc_identity,
                },
                assign: Self::assign_thunk,
            }
        }
        /// Initializes the field with a weak credit of this completed target.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:66:8` (module `neocogi.com.persistence`).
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
        unsafe extern "C" fn assign_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0: crate::NcRawSharedBorrow<crate::IUnknown>,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0 = match unsafe {
                crate::SharedBorrow::<crate::IUnknown>::try_from_raw(__nc_arg_0)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComObject>::borrow_abi_ref(__nc_this)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_result = <__NcImplementation as IWeakAssignment>::assign(
                __nc_dispatch_value,
                __nc_arg_0,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
    }
};
#[doc(hidden)]
/// Statically typed vtable and lifecycle adapters for one implementation type.
pub struct ObjectFactoryVtblFor<__NcImplementation>(
    /// Associates dispatch with T without allocating or owning a value.
    ::core::marker::PhantomData<__NcImplementation>,
);
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_dispatch_value, identity as __nc_arg_0, identity as __nc_arg_1,
        identity as __nc_arg_1_offset, identity as __nc_arg_1_len,
        identity as __nc_arg_1_ptr, identity as __nc_arg_1_values,
        identity as __nc_arg_2, identity as __nc_arg_0_0, identity as __nc_arg_1_0,
        identity as __nc_arg_1_0_offset, identity as __nc_arg_1_0_len,
        identity as __nc_arg_1_0_ptr, identity as __nc_arg_1_0_values,
        identity as __nc_arg_2_0, identity as __nc_this, identity as __nc_status,
        identity as __nc_value, identity as __nc_result, identity as __nc_values,
        identity as __nc_out, identity as __nc_identity,
    };
    impl<__NcImplementation> ObjectFactoryVtblFor<__NcImplementation>
    where
        __NcImplementation: ObjectFactory + crate::ComObject,
    {
        /// Distinct interface entries in the canonical metadata order.
        /// T fixes each vtable's implementation; entries own no object state.
        pub const INTERFACE_TABLE: [crate::ComInterfaceTableEntry<
            __NcImplementation,
        >; 1usize] = {
            [
                unsafe {
                    crate::ComInterfaceTableEntry::new(
                        <ObjectFactoryAbi as crate::ComInterface>::INTERFACE_ID,
                        &Self::VTABLE as *const ObjectFactoryVTable
                            as *const crate::IUnknownVTable,
                    )
                },
            ]
        };
        /// Table for a standalone projection of this interface.
        pub const VTABLE: ObjectFactoryVTable = Self::with_identity(
            &<ObjectFactoryAbi as crate::ComInterface>::INTERFACE_ID,
        );
        /// Builds an inherited prefix advertising the actual outer projection.
        pub const fn with_identity(
            __nc_identity: &'static crate::NcInterfaceId,
        ) -> ObjectFactoryVTable {
            ObjectFactoryVTable {
                unknown: crate::IUnknownVTable {
                    interface_id: __nc_identity,
                },
                validate: Self::validate_thunk,
                restore: Self::restore_thunk,
            }
        }
        /// Rejects unsupported revisions before any child object is constructed.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:31:8` (module `neocogi.com.persistence`).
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
        unsafe extern "C" fn validate_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            __nc_arg_1_offset: ::core::primitive::u64,
            __nc_arg_1_len: ::core::primitive::u64,
            __nc_arg_1_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
            __nc_arg_2: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0 = match unsafe {
                crate::decode_inline::<::core::primitive::u32>(&__nc_arg_0)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_arg_1_values = match unsafe {
                crate::DecodedInput::<
                    ::core::primitive::u8,
                >::from_call(__nc_arg_1_ptr, __nc_arg_1_len)
            } {
                ::core::result::Result::Ok(__nc_values) => __nc_values,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_arg_1 = crate::NcCopyFromBufferOffset::new(
                __nc_arg_1_offset,
                __nc_arg_1_values.as_slice(),
            );
            let __nc_arg_2 = match unsafe {
                crate::decode_inline::<::core::primitive::u32>(&__nc_arg_2)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComObject>::borrow_abi_ref(__nc_this)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_result = <__NcImplementation as ObjectFactory>::validate(
                __nc_dispatch_value,
                __nc_arg_0,
                __nc_arg_1,
                __nc_arg_2,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Returns a fully initialized object. The child list is live for this call and empty for a leaf.
        /// Failure must release resources acquired by this call and publish no root.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:34:8` (module `neocogi.com.persistence`).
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
        unsafe extern "C" fn restore_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_0: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            __nc_arg_1_0_offset: ::core::primitive::u64,
            __nc_arg_1_0_len: ::core::primitive::u64,
            __nc_arg_1_0_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
            __nc_arg_2_0: crate::ComRaw<self::IObjectChildrenAbi>,
            __nc_out: *mut crate::ComArc<crate::IUnknown>,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_0 = match unsafe {
                crate::decode_inline::<::core::primitive::u32>(&__nc_arg_0_0)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_arg_1_0_values = match unsafe {
                crate::DecodedInput::<
                    ::core::primitive::u8,
                >::from_call(__nc_arg_1_0_ptr, __nc_arg_1_0_len)
            } {
                ::core::result::Result::Ok(__nc_values) => __nc_values,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_arg_1_0 = crate::NcCopyFromBufferOffset::new(
                __nc_arg_1_0_offset,
                __nc_arg_1_0_values.as_slice(),
            );
            let __nc_arg_2_0 = unsafe {
                crate::ComRef::<self::IObjectChildrenAbi>::from_raw(__nc_arg_2_0)
            };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComObject>::borrow_abi_ref(__nc_this)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_result = <__NcImplementation as ObjectFactory>::restore(
                __nc_dispatch_value,
                __nc_arg_0_0,
                __nc_arg_1_0,
                __nc_arg_2_0,
            );
            match __nc_result {
                ::core::result::Result::Ok(__nc_value) => {
                    unsafe {
                        __nc_out.write(__nc_value);
                    }
                    crate::NC_OK
                }
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
    }
};
