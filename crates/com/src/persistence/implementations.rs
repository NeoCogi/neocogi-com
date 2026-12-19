// Generated from core/schemas/neocogi/com/persistence/objects.ncidl.
// Regenerate: NC_UPDATE_PERSISTENCE_BINDINGS=1 cargo test -p neocogi-idl persistence_bindings_match_idl

use super::*;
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
        identity as __nc_status, identity as __nc_value, identity as __nc_raw,
        identity as __nc_result, identity as __nc_out, identity as __nc_identity,
    };
    impl<__NcImplementation> IObjectReaderVtblFor<__NcImplementation>
    where
        __NcImplementation: IObjectReader + crate::ComExclusiveObject,
    {
        /// Distinct interface entries in the identity chain order.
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
        /// IDL source: `neocogi/com/persistence/objects.ncidl:24:8` (module `neocogi.com.persistence`).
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
            __nc_out: *mut crate::ValueResult<
                crate::NcRawSharedOwner<crate::IUnknown>,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComExclusiveObject>::borrow_abi_mut(
                    __nc_this,
                )
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    unsafe {
                        crate::ValueResult::write_err(
                            __nc_out,
                            __nc_status.normalize_error(),
                        );
                    }
                    return;
                }
            };
            let __nc_result = <__NcImplementation as IObjectReader>::read_arc(
                __nc_dispatch_value,
            );
            match __nc_result {
                crate::ComResult::Ok(__nc_value) => {
                    let __nc_raw = __nc_value.into_raw();
                    unsafe {
                        __nc_out.write(crate::ValueResult::ok(__nc_raw));
                    }
                }
                crate::ComResult::Err(__nc_status) => {
                    unsafe {
                        __nc_out.write(crate::ValueResult::err(__nc_status));
                    }
                }
            }
        }
        /// Constructs and returns an inline exclusive owner.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:26:8` (module `neocogi.com.persistence`).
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
            __nc_out: *mut crate::ValueResult<
                crate::ComBox<crate::IUnknown>,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComExclusiveObject>::borrow_abi_mut(
                    __nc_this,
                )
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    unsafe {
                        crate::ValueResult::write_err(
                            __nc_out,
                            __nc_status.normalize_error(),
                        );
                    }
                    return;
                }
            };
            let __nc_result = <__NcImplementation as IObjectReader>::read_box(
                __nc_dispatch_value,
            );
            match __nc_result {
                crate::ComResult::Ok(__nc_value) => {
                    let __nc_raw = __nc_value;
                    unsafe {
                        __nc_out.write(crate::ValueResult::ok(__nc_raw));
                    }
                }
                crate::ComResult::Err(__nc_status) => {
                    unsafe {
                        __nc_out.write(crate::ValueResult::err(__nc_status));
                    }
                }
            }
        }
        /// Binds a weak field once all of the shared definitions are available.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:28:8` (module `neocogi.com.persistence`).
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
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0 = match unsafe {
                crate::SharedBorrow::<self::IWeakAssignmentAbi>::try_from_raw(__nc_arg_0)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    unsafe {
                        crate::ValueResult::write_err(
                            __nc_out,
                            __nc_status.normalize_error(),
                        );
                    }
                    return;
                }
            };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComExclusiveObject>::borrow_abi_mut(
                    __nc_this,
                )
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    unsafe {
                        crate::ValueResult::write_err(
                            __nc_out,
                            __nc_status.normalize_error(),
                        );
                    }
                    return;
                }
            };
            let __nc_result = <__NcImplementation as IObjectReader>::read_weak_into(
                __nc_dispatch_value,
                __nc_arg_0,
            );
            match __nc_result {
                crate::ComResult::Ok(ref __nc_value) => {
                    match unsafe { crate::ValueResult::write_ok(__nc_out, __nc_value) } {
                        ::core::result::Result::Ok(()) => {}
                        ::core::result::Result::Err(__nc_status) => {
                            unsafe {
                                crate::ValueResult::write_err(
                                    __nc_out,
                                    __nc_status.normalize_error(),
                                );
                            }
                        }
                    }
                }
                crate::ComResult::Err(__nc_status) => {
                    unsafe {
                        crate::ValueResult::write_err(__nc_out, __nc_status);
                    }
                }
            }
        }
        /// Provides an optional caller-supplied construction capability.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:30:8` (module `neocogi.com.persistence`).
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
            __nc_out: *mut crate::ValueResult<
                self::__nc_idl_type_definition_0_2bb307c883f75d859a4aee695ae73155_wire,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComExclusiveObject>::borrow_abi_mut(
                    __nc_this,
                )
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    unsafe {
                        crate::ValueResult::write_err(
                            __nc_out,
                            __nc_status.normalize_error(),
                        );
                    }
                    return;
                }
            };
            let __nc_result = <__NcImplementation as IObjectReader>::construction_context(
                __nc_dispatch_value,
            );
            match __nc_result {
                crate::ComResult::Ok(__nc_value) => {
                    let __nc_raw = match self::__nc_idl_type_definition_0_2bb307c883f75d859a4aee695ae73155_wire::__nc_encode(
                        __nc_value,
                    ) {
                        ::core::result::Result::Ok(__nc_raw) => __nc_raw,
                        ::core::result::Result::Err(__nc_status) => {
                            unsafe {
                                crate::ValueResult::write_err(
                                    __nc_out,
                                    __nc_status.normalize_error(),
                                );
                            }
                            return;
                        }
                    };
                    unsafe {
                        __nc_out.write(crate::ValueResult::ok(__nc_raw));
                    }
                }
                crate::ComResult::Err(__nc_status) => {
                    unsafe {
                        __nc_out.write(crate::ValueResult::err(__nc_status));
                    }
                }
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
        identity as __nc_arg_0_0, identity as __nc_arg_0_1, identity as __nc_this,
        identity as __nc_status, identity as __nc_value, identity as __nc_result,
        identity as __nc_out, identity as __nc_identity,
    };
    impl<__NcImplementation> IObjectWriterVtblFor<__NcImplementation>
    where
        __NcImplementation: IObjectWriter + crate::ComExclusiveObject,
    {
        /// Distinct interface entries in the identity chain order.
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
                write_arc: Self::write_arc_thunk,
                write_weak: Self::write_weak_thunk,
                write_box: Self::write_box_thunk,
            }
        }
        /// Writes an owning reference to an Arc definition.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:14:8` (module `neocogi.com.persistence`).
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
            __nc_arg_0: crate::NcRawSharedBorrow<crate::IUnknown>,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0 = match unsafe {
                crate::SharedBorrow::<crate::IUnknown>::try_from_raw(__nc_arg_0)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    unsafe {
                        crate::ValueResult::write_err(
                            __nc_out,
                            __nc_status.normalize_error(),
                        );
                    }
                    return;
                }
            };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComExclusiveObject>::borrow_abi_mut(
                    __nc_this,
                )
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    unsafe {
                        crate::ValueResult::write_err(
                            __nc_out,
                            __nc_status.normalize_error(),
                        );
                    }
                    return;
                }
            };
            let __nc_result = <__NcImplementation as IObjectWriter>::write_arc(
                __nc_dispatch_value,
                __nc_arg_0,
            );
            match __nc_result {
                crate::ComResult::Ok(ref __nc_value) => {
                    match unsafe { crate::ValueResult::write_ok(__nc_out, __nc_value) } {
                        ::core::result::Result::Ok(()) => {}
                        ::core::result::Result::Err(__nc_status) => {
                            unsafe {
                                crate::ValueResult::write_err(
                                    __nc_out,
                                    __nc_status.normalize_error(),
                                );
                            }
                        }
                    }
                }
                crate::ComResult::Err(__nc_status) => {
                    unsafe {
                        crate::ValueResult::write_err(__nc_out, __nc_status);
                    }
                }
            }
        }
        /// Writes a weak reference to an Arc definition.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:16:8` (module `neocogi.com.persistence`).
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
            __nc_arg_0_0: crate::NcSharedWeakRaw,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_0 = match unsafe {
                crate::WeakBorrow::<crate::IUnknown>::try_from_raw(__nc_arg_0_0)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    unsafe {
                        crate::ValueResult::write_err(
                            __nc_out,
                            __nc_status.normalize_error(),
                        );
                    }
                    return;
                }
            };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComExclusiveObject>::borrow_abi_mut(
                    __nc_this,
                )
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    unsafe {
                        crate::ValueResult::write_err(
                            __nc_out,
                            __nc_status.normalize_error(),
                        );
                    }
                    return;
                }
            };
            let __nc_result = <__NcImplementation as IObjectWriter>::write_weak(
                __nc_dispatch_value,
                __nc_arg_0_0,
            );
            match __nc_result {
                crate::ComResult::Ok(ref __nc_value) => {
                    match unsafe { crate::ValueResult::write_ok(__nc_out, __nc_value) } {
                        ::core::result::Result::Ok(()) => {}
                        ::core::result::Result::Err(__nc_status) => {
                            unsafe {
                                crate::ValueResult::write_err(
                                    __nc_out,
                                    __nc_status.normalize_error(),
                                );
                            }
                        }
                    }
                }
                crate::ComResult::Err(__nc_status) => {
                    unsafe {
                        crate::ValueResult::write_err(__nc_out, __nc_status);
                    }
                }
            }
        }
        /// Writes an inline exclusive object.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:18:8` (module `neocogi.com.persistence`).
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
            __nc_arg_0_1: crate::NcRawBoxedBorrow<self::IPersistableAbi>,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_1 = match unsafe {
                crate::BoxBorrow::<self::IPersistableAbi>::try_from_raw(__nc_arg_0_1)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    unsafe {
                        crate::ValueResult::write_err(
                            __nc_out,
                            __nc_status.normalize_error(),
                        );
                    }
                    return;
                }
            };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComExclusiveObject>::borrow_abi_mut(
                    __nc_this,
                )
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    unsafe {
                        crate::ValueResult::write_err(
                            __nc_out,
                            __nc_status.normalize_error(),
                        );
                    }
                    return;
                }
            };
            let __nc_result = <__NcImplementation as IObjectWriter>::write_box(
                __nc_dispatch_value,
                __nc_arg_0_1,
            );
            match __nc_result {
                crate::ComResult::Ok(ref __nc_value) => {
                    match unsafe { crate::ValueResult::write_ok(__nc_out, __nc_value) } {
                        ::core::result::Result::Ok(()) => {}
                        ::core::result::Result::Err(__nc_status) => {
                            unsafe {
                                crate::ValueResult::write_err(
                                    __nc_out,
                                    __nc_status.normalize_error(),
                                );
                            }
                        }
                    }
                }
                crate::ComResult::Err(__nc_status) => {
                    unsafe {
                        crate::ValueResult::write_err(__nc_out, __nc_status);
                    }
                }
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
        identity as __nc_dispatch_value, identity as __nc_arg_0, identity as __nc_this,
        identity as __nc_status, identity as __nc_value, identity as __nc_result,
        identity as __nc_out, identity as __nc_identity,
    };
    impl<__NcImplementation> IPersistableVtblFor<__NcImplementation>
    where
        __NcImplementation: IPersistable + crate::ComObject,
    {
        /// Distinct interface entries in the identity chain order.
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
                write: Self::write_thunk,
            }
        }
        /// Writes the current concrete object's typed fields.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:8:8` (module `neocogi.com.persistence`).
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
            __nc_arg_0: crate::ComRaw<self::IObjectWriterAbi>,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0 = unsafe {
                crate::ComMut::<self::IObjectWriterAbi>::from_raw(__nc_arg_0)
            };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComObject>::borrow_abi_ref(__nc_this)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    unsafe {
                        crate::ValueResult::write_err(
                            __nc_out,
                            __nc_status.normalize_error(),
                        );
                    }
                    return;
                }
            };
            let __nc_result = <__NcImplementation as IPersistable>::write(
                __nc_dispatch_value,
                __nc_arg_0,
            );
            match __nc_result {
                crate::ComResult::Ok(ref __nc_value) => {
                    match unsafe { crate::ValueResult::write_ok(__nc_out, __nc_value) } {
                        ::core::result::Result::Ok(()) => {}
                        ::core::result::Result::Err(__nc_status) => {
                            unsafe {
                                crate::ValueResult::write_err(
                                    __nc_out,
                                    __nc_status.normalize_error(),
                                );
                            }
                        }
                    }
                }
                crate::ComResult::Err(__nc_status) => {
                    unsafe {
                        crate::ValueResult::write_err(__nc_out, __nc_status);
                    }
                }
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
        identity as __nc_out, identity as __nc_identity,
    };
    impl<__NcImplementation> IWeakAssignmentVtblFor<__NcImplementation>
    where
        __NcImplementation: IWeakAssignment + crate::ComObject,
    {
        /// Distinct interface entries in the identity chain order.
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
        /// IDL source: `neocogi/com/persistence/objects.ncidl:36:8` (module `neocogi.com.persistence`).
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
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0 = match unsafe {
                crate::SharedBorrow::<crate::IUnknown>::try_from_raw(__nc_arg_0)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    unsafe {
                        crate::ValueResult::write_err(
                            __nc_out,
                            __nc_status.normalize_error(),
                        );
                    }
                    return;
                }
            };
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComObject>::borrow_abi_ref(__nc_this)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    unsafe {
                        crate::ValueResult::write_err(
                            __nc_out,
                            __nc_status.normalize_error(),
                        );
                    }
                    return;
                }
            };
            let __nc_result = <__NcImplementation as IWeakAssignment>::assign(
                __nc_dispatch_value,
                __nc_arg_0,
            );
            match __nc_result {
                crate::ComResult::Ok(ref __nc_value) => {
                    match unsafe { crate::ValueResult::write_ok(__nc_out, __nc_value) } {
                        ::core::result::Result::Ok(()) => {}
                        ::core::result::Result::Err(__nc_status) => {
                            unsafe {
                                crate::ValueResult::write_err(
                                    __nc_out,
                                    __nc_status.normalize_error(),
                                );
                            }
                        }
                    }
                }
                crate::ComResult::Err(__nc_status) => {
                    unsafe {
                        crate::ValueResult::write_err(__nc_out, __nc_status);
                    }
                }
            }
        }
    }
};
