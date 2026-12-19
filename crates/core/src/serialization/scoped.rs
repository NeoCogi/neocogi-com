// Generated from core/schemas/neocogi/com/serialization/formats.ncidl.
// Regenerate: NC_UPDATE_PERSISTENCE_BINDINGS=1 cargo test -p neocogi-idl serialization_bindings_match_idl

use super::*;
#[doc(hidden)]
/// Statically typed vtable and lifecycle adapters for one implementation type.
pub struct IDeserializerVtblFor<__NcImplementation>(
    /// Associates dispatch with T without allocating or owning a value.
    ::core::marker::PhantomData<__NcImplementation>,
);
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_dispatch_value, identity as __nc_arg_0,
        identity as __nc_arg_0_offset, identity as __nc_arg_0_len,
        identity as __nc_arg_0_ptr, identity as __nc_arg_0_values,
        identity as __nc_arg_0_written, identity as __nc_arg_0_0,
        identity as __nc_arg_0_1, identity as __nc_arg_0_1_offset,
        identity as __nc_arg_0_1_len, identity as __nc_arg_0_1_ptr,
        identity as __nc_arg_0_1_values, identity as __nc_arg_0_2,
        identity as __nc_arg_1, identity as __nc_arg_1_offset,
        identity as __nc_arg_1_len, identity as __nc_arg_1_ptr,
        identity as __nc_arg_1_values, identity as __nc_arg_2, identity as __nc_arg_0_3,
        identity as __nc_arg_1_0, identity as __nc_arg_1_0_offset,
        identity as __nc_arg_1_0_len, identity as __nc_arg_1_0_ptr,
        identity as __nc_arg_1_0_values, identity as __nc_this, identity as __nc_status,
        identity as __nc_value, identity as __nc_result, identity as __nc_values,
        identity as __nc_writer, identity as __nc_out, identity as __nc_identity,
    };
    impl<__NcImplementation> IDeserializerVtblFor<__NcImplementation>
    where
        __NcImplementation: IDeserializer,
    {
        /// Borrows the scope's local interface mutably for the lifetime of `scope`.
        pub fn borrow_mut(
            scope: &mut crate::serialization::scope::ScopedComObject<__NcImplementation>,
        ) -> crate::ComMut<'_, IDeserializerAbi> {
            unsafe { scope.interface(&Self::VTABLE) }
        }
        /// Table for a standalone projection of this interface.
        pub(crate) const VTABLE: IDeserializerVTable = Self::with_identity(
            &<IDeserializerAbi as crate::ComInterface>::INTERFACE_ID,
        );
        /// Builds an inherited prefix advertising the actual outer projection.
        pub(crate) const fn with_identity(
            __nc_identity: &'static crate::NcInterfaceId,
        ) -> IDeserializerVTable {
            IDeserializerVTable {
                unknown: crate::IUnknownVTable {
                    interface_id: __nc_identity,
                },
                enter_value: Self::enter_value_thunk,
                leave_value: Self::leave_value_thunk,
                deserialize_unit: Self::deserialize_unit_thunk,
                deserialize_bool: Self::deserialize_bool_thunk,
                deserialize_u8: Self::deserialize_u8_thunk,
                deserialize_u16: Self::deserialize_u16_thunk,
                deserialize_u32: Self::deserialize_u32_thunk,
                deserialize_u64: Self::deserialize_u64_thunk,
                deserialize_i8: Self::deserialize_i8_thunk,
                deserialize_i16: Self::deserialize_i16_thunk,
                deserialize_i32: Self::deserialize_i32_thunk,
                deserialize_i64: Self::deserialize_i64_thunk,
                deserialize_f32: Self::deserialize_f32_thunk,
                deserialize_f64: Self::deserialize_f64_thunk,
                string_len: Self::string_len_thunk,
                copy_string: Self::copy_string_thunk,
                read_option: Self::read_option_thunk,
                read_record: Self::read_record_thunk,
                field: Self::field_thunk,
                read_sequence: Self::read_sequence_thunk,
                read_map: Self::read_map_thunk,
                variant_is: Self::variant_is_thunk,
                fail: Self::fail_thunk,
                finish: Self::finish_thunk,
            }
        }
        /// Opens one typed value, charging nesting and construction limits.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:51:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn enter_value_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as IDeserializer>::enter_value(
                &mut *__nc_dispatch_value,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Validates complete consumption, including the children of a selected container.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:53:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn leave_value_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as IDeserializer>::leave_value(
                &mut *__nc_dispatch_value,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Reads a unit value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:55:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn deserialize_unit_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as IDeserializer>::deserialize_unit(
                &mut *__nc_dispatch_value,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Acquires one validated bool value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:57:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn deserialize_bool_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ValueResult<
                <::core::primitive::bool as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as IDeserializer>::deserialize_bool(
                &mut *__nc_dispatch_value,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Acquires one validated u8 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:59:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn deserialize_u8_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ValueResult<
                <::core::primitive::u8 as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as IDeserializer>::deserialize_u8(
                &mut *__nc_dispatch_value,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Acquires one validated u16 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:61:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn deserialize_u16_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ValueResult<
                <::core::primitive::u16 as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as IDeserializer>::deserialize_u16(
                &mut *__nc_dispatch_value,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Acquires one validated u32 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:63:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn deserialize_u32_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ValueResult<
                <::core::primitive::u32 as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as IDeserializer>::deserialize_u32(
                &mut *__nc_dispatch_value,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Acquires one validated u64 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:65:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn deserialize_u64_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ValueResult<
                <::core::primitive::u64 as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as IDeserializer>::deserialize_u64(
                &mut *__nc_dispatch_value,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Acquires one validated i8 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:67:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn deserialize_i8_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ValueResult<
                <::core::primitive::i8 as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as IDeserializer>::deserialize_i8(
                &mut *__nc_dispatch_value,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Acquires one validated i16 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:69:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn deserialize_i16_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ValueResult<
                <::core::primitive::i16 as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as IDeserializer>::deserialize_i16(
                &mut *__nc_dispatch_value,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Acquires one validated i32 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:71:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn deserialize_i32_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ValueResult<
                <::core::primitive::i32 as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as IDeserializer>::deserialize_i32(
                &mut *__nc_dispatch_value,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Acquires one validated i64 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:73:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn deserialize_i64_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ValueResult<
                <::core::primitive::i64 as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as IDeserializer>::deserialize_i64(
                &mut *__nc_dispatch_value,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Acquires one validated f32 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:75:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn deserialize_f32_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ValueResult<
                <::core::primitive::f32 as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as IDeserializer>::deserialize_f32(
                &mut *__nc_dispatch_value,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Acquires one validated f64 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:77:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn deserialize_f64_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ValueResult<
                <::core::primitive::f64 as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as IDeserializer>::deserialize_f64(
                &mut *__nc_dispatch_value,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Admits a complete UTF-8 string and reports its byte length before allocation.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:79:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn string_len_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ValueResult<
                <::core::primitive::u32 as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as IDeserializer>::string_len(
                &mut *__nc_dispatch_value,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Copies exactly the admitted string into fresh caller-owned output.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:81:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn copy_string_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_offset: ::core::primitive::u64,
            __nc_arg_0_len: ::core::primitive::u64,
            __nc_arg_0_ptr: *mut <::core::primitive::u8 as crate::ComValue>::AbiRepr,
            __nc_arg_0_written: *mut ::core::primitive::u64,
            __nc_out: *mut crate::ValueResult<
                <::core::primitive::u32 as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            unsafe {
                *__nc_arg_0_written = 0;
            }
            let mut __nc_arg_0_values = 0_u64;
            let __nc_arg_0 = match unsafe {
                crate::NcOutputWriter::<
                    ::core::primitive::u8,
                >::from_call(
                    __nc_arg_0_offset,
                    __nc_arg_0_ptr,
                    __nc_arg_0_len,
                    &mut __nc_arg_0_values,
                )
            } {
                ::core::result::Result::Ok(__nc_writer) => __nc_writer,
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
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as IDeserializer>::copy_string(
                &mut *__nc_dispatch_value,
                __nc_arg_0,
            );
            ::core::mem::drop(__nc_dispatch_value);
            match __nc_result {
                crate::ComResult::Ok(ref __nc_value) => {
                    match unsafe { crate::ValueResult::write_ok(__nc_out, __nc_value) } {
                        ::core::result::Result::Ok(()) => {
                            unsafe {
                                *__nc_arg_0_written = __nc_arg_0_values;
                            }
                        }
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
        /// Reads optional presence; a present child follows within this value scope.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:83:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn read_option_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ValueResult<
                <::core::primitive::bool as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as IDeserializer>::read_option(
                &mut *__nc_dispatch_value,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Opens a record and rejects more than maximum fields.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:85:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn read_record_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_0: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ValueResult<
                <::core::primitive::u32 as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_0 = match unsafe {
                crate::decode_inline::<::core::primitive::u32>(&__nc_arg_0_0)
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
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as IDeserializer>::read_record(
                &mut *__nc_dispatch_value,
                __nc_arg_0_0,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Selects a named field in schema order; false means genuinely absent.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:87:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn field_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_1_offset: ::core::primitive::u64,
            __nc_arg_0_1_len: ::core::primitive::u64,
            __nc_arg_0_1_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ValueResult<
                <::core::primitive::bool as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_1_values = match unsafe {
                crate::DecodedInput::<
                    ::core::primitive::u8,
                >::from_call(__nc_arg_0_1_ptr, __nc_arg_0_1_len)
            } {
                ::core::result::Result::Ok(__nc_values) => __nc_values,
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
            let __nc_arg_0_1 = crate::NcCopyFromBufferOffset::new(
                __nc_arg_0_1_offset,
                __nc_arg_0_1_values.as_slice(),
            );
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as IDeserializer>::field(
                &mut *__nc_dispatch_value,
                __nc_arg_0_1,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Opens an ordered collection and reports its bounded element count.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:89:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn read_sequence_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ValueResult<
                <::core::primitive::u32 as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as IDeserializer>::read_sequence(
                &mut *__nc_dispatch_value,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Opens a map and reports its bounded pair count.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:91:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn read_map_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ValueResult<
                <::core::primitive::u32 as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as IDeserializer>::read_map(
                &mut *__nc_dispatch_value,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Tests one declared case by ordinal and name. A match selects its declared payload.
        /// A nonmatch leaves the payload unselected.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:94:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn variant_is_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_2: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            __nc_arg_1_offset: ::core::primitive::u64,
            __nc_arg_1_len: ::core::primitive::u64,
            __nc_arg_1_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
            __nc_arg_2: <::core::primitive::bool as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ValueResult<
                <::core::primitive::bool as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_2 = match unsafe {
                crate::decode_inline::<::core::primitive::u32>(&__nc_arg_0_2)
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
            let __nc_arg_1_values = match unsafe {
                crate::DecodedInput::<
                    ::core::primitive::u8,
                >::from_call(__nc_arg_1_ptr, __nc_arg_1_len)
            } {
                ::core::result::Result::Ok(__nc_values) => __nc_values,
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
            let __nc_arg_1 = crate::NcCopyFromBufferOffset::new(
                __nc_arg_1_offset,
                __nc_arg_1_values.as_slice(),
            );
            let __nc_arg_2 = match unsafe {
                crate::decode_inline::<::core::primitive::bool>(&__nc_arg_2)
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
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as IDeserializer>::variant_is(
                &mut *__nc_dispatch_value,
                __nc_arg_0_2,
                __nc_arg_1,
                __nc_arg_2,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Records a failure reported by the typed caller and returns its status.
        /// A failed session returns its first stored status.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:97:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn fail_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_3: <crate::NcStatus as crate::ComValue>::AbiRepr,
            __nc_arg_1_0_offset: ::core::primitive::u64,
            __nc_arg_1_0_len: ::core::primitive::u64,
            __nc_arg_1_0_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_3 = match unsafe {
                crate::decode_inline::<crate::NcStatus>(&__nc_arg_0_3)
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
            let __nc_arg_1_0_values = match unsafe {
                crate::DecodedInput::<
                    ::core::primitive::u8,
                >::from_call(__nc_arg_1_0_ptr, __nc_arg_1_0_len)
            } {
                ::core::result::Result::Ok(__nc_values) => __nc_values,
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
            let __nc_arg_1_0 = crate::NcCopyFromBufferOffset::new(
                __nc_arg_1_0_offset,
                __nc_arg_1_0_values.as_slice(),
            );
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as IDeserializer>::fail(
                &mut *__nc_dispatch_value,
                __nc_arg_0_3,
                __nc_arg_1_0,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Requires a complete root with no trailing input and closes the session.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:99:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn finish_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as IDeserializer>::finish(
                &mut *__nc_dispatch_value,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
pub struct ISerializerVtblFor<__NcImplementation>(
    /// Associates dispatch with T without allocating or owning a value.
    ::core::marker::PhantomData<__NcImplementation>,
);
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_dispatch_value, identity as __nc_arg_0,
        identity as __nc_arg_0_0, identity as __nc_arg_0_1, identity as __nc_arg_0_2,
        identity as __nc_arg_0_3, identity as __nc_arg_0_4, identity as __nc_arg_0_5,
        identity as __nc_arg_0_6, identity as __nc_arg_0_7, identity as __nc_arg_0_8,
        identity as __nc_arg_0_9, identity as __nc_arg_0_10,
        identity as __nc_arg_0_10_offset, identity as __nc_arg_0_10_len,
        identity as __nc_arg_0_10_ptr, identity as __nc_arg_0_10_values,
        identity as __nc_arg_0_11, identity as __nc_arg_0_12, identity as __nc_arg_0_13,
        identity as __nc_arg_0_13_offset, identity as __nc_arg_0_13_len,
        identity as __nc_arg_0_13_ptr, identity as __nc_arg_0_13_values,
        identity as __nc_arg_0_14, identity as __nc_arg_0_15, identity as __nc_arg_0_16,
        identity as __nc_arg_1, identity as __nc_arg_1_offset,
        identity as __nc_arg_1_len, identity as __nc_arg_1_ptr,
        identity as __nc_arg_1_values, identity as __nc_arg_2, identity as __nc_arg_0_17,
        identity as __nc_arg_1_0, identity as __nc_arg_1_0_offset,
        identity as __nc_arg_1_0_len, identity as __nc_arg_1_0_ptr,
        identity as __nc_arg_1_0_values, identity as __nc_this, identity as __nc_status,
        identity as __nc_value, identity as __nc_result, identity as __nc_values,
        identity as __nc_out, identity as __nc_identity,
    };
    impl<__NcImplementation> ISerializerVtblFor<__NcImplementation>
    where
        __NcImplementation: ISerializer,
    {
        /// Borrows the scope's local interface mutably for the lifetime of `scope`.
        pub fn borrow_mut(
            scope: &mut crate::serialization::scope::ScopedComObject<__NcImplementation>,
        ) -> crate::ComMut<'_, ISerializerAbi> {
            unsafe { scope.interface(&Self::VTABLE) }
        }
        /// Table for a standalone projection of this interface.
        pub(crate) const VTABLE: ISerializerVTable = Self::with_identity(
            &<ISerializerAbi as crate::ComInterface>::INTERFACE_ID,
        );
        /// Builds an inherited prefix advertising the actual outer projection.
        pub(crate) const fn with_identity(
            __nc_identity: &'static crate::NcInterfaceId,
        ) -> ISerializerVTable {
            ISerializerVTable {
                unknown: crate::IUnknownVTable {
                    interface_id: __nc_identity,
                },
                serialize_unit: Self::serialize_unit_thunk,
                serialize_bool: Self::serialize_bool_thunk,
                serialize_u8: Self::serialize_u8_thunk,
                serialize_u16: Self::serialize_u16_thunk,
                serialize_u32: Self::serialize_u32_thunk,
                serialize_u64: Self::serialize_u64_thunk,
                serialize_i8: Self::serialize_i8_thunk,
                serialize_i16: Self::serialize_i16_thunk,
                serialize_i32: Self::serialize_i32_thunk,
                serialize_i64: Self::serialize_i64_thunk,
                serialize_f32: Self::serialize_f32_thunk,
                serialize_f64: Self::serialize_f64_thunk,
                serialize_string: Self::serialize_string_thunk,
                write_option: Self::write_option_thunk,
                write_record: Self::write_record_thunk,
                field: Self::field_thunk,
                write_sequence: Self::write_sequence_thunk,
                write_map: Self::write_map_thunk,
                write_variant: Self::write_variant_thunk,
                fail: Self::fail_thunk,
                finish: Self::finish_thunk,
            }
        }
        /// Writes a unit value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:4:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn serialize_unit_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_unit(
                &mut *__nc_dispatch_value,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Writes a bool value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:6:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn serialize_bool_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0: <::core::primitive::bool as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0 = match unsafe {
                crate::decode_inline::<::core::primitive::bool>(&__nc_arg_0)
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
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_bool(
                &mut *__nc_dispatch_value,
                __nc_arg_0,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Writes a u8 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:8:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn serialize_u8_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_0: <::core::primitive::u8 as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_0 = match unsafe {
                crate::decode_inline::<::core::primitive::u8>(&__nc_arg_0_0)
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
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_u8(
                &mut *__nc_dispatch_value,
                __nc_arg_0_0,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Writes a u16 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:10:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn serialize_u16_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_1: <::core::primitive::u16 as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_1 = match unsafe {
                crate::decode_inline::<::core::primitive::u16>(&__nc_arg_0_1)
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
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_u16(
                &mut *__nc_dispatch_value,
                __nc_arg_0_1,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Writes a u32 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:12:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn serialize_u32_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_2: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_2 = match unsafe {
                crate::decode_inline::<::core::primitive::u32>(&__nc_arg_0_2)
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
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_u32(
                &mut *__nc_dispatch_value,
                __nc_arg_0_2,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Writes a u64 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:14:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn serialize_u64_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_3: <::core::primitive::u64 as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_3 = match unsafe {
                crate::decode_inline::<::core::primitive::u64>(&__nc_arg_0_3)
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
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_u64(
                &mut *__nc_dispatch_value,
                __nc_arg_0_3,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Writes a i8 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:16:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn serialize_i8_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_4: <::core::primitive::i8 as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_4 = match unsafe {
                crate::decode_inline::<::core::primitive::i8>(&__nc_arg_0_4)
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
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_i8(
                &mut *__nc_dispatch_value,
                __nc_arg_0_4,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Writes a i16 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:18:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn serialize_i16_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_5: <::core::primitive::i16 as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_5 = match unsafe {
                crate::decode_inline::<::core::primitive::i16>(&__nc_arg_0_5)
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
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_i16(
                &mut *__nc_dispatch_value,
                __nc_arg_0_5,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Writes a i32 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:20:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn serialize_i32_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_6: <::core::primitive::i32 as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_6 = match unsafe {
                crate::decode_inline::<::core::primitive::i32>(&__nc_arg_0_6)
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
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_i32(
                &mut *__nc_dispatch_value,
                __nc_arg_0_6,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Writes a i64 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:22:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn serialize_i64_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_7: <::core::primitive::i64 as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_7 = match unsafe {
                crate::decode_inline::<::core::primitive::i64>(&__nc_arg_0_7)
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
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_i64(
                &mut *__nc_dispatch_value,
                __nc_arg_0_7,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Writes a f32 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:24:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn serialize_f32_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_8: <::core::primitive::f32 as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_8 = match unsafe {
                crate::decode_inline::<::core::primitive::f32>(&__nc_arg_0_8)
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
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_f32(
                &mut *__nc_dispatch_value,
                __nc_arg_0_8,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Writes a f64 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:26:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn serialize_f64_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_9: <::core::primitive::f64 as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_9 = match unsafe {
                crate::decode_inline::<::core::primitive::f64>(&__nc_arg_0_9)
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
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_f64(
                &mut *__nc_dispatch_value,
                __nc_arg_0_9,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Copies one UTF-8 string during this call.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:28:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn serialize_string_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_10_offset: ::core::primitive::u64,
            __nc_arg_0_10_len: ::core::primitive::u64,
            __nc_arg_0_10_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_10_values = match unsafe {
                crate::DecodedInput::<
                    ::core::primitive::u8,
                >::from_call(__nc_arg_0_10_ptr, __nc_arg_0_10_len)
            } {
                ::core::result::Result::Ok(__nc_values) => __nc_values,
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
            let __nc_arg_0_10 = crate::NcCopyFromBufferOffset::new(
                __nc_arg_0_10_offset,
                __nc_arg_0_10_values.as_slice(),
            );
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_string(
                &mut *__nc_dispatch_value,
                __nc_arg_0_10,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Opens optional presence; the present child completes the option.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:30:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn write_option_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_11: <::core::primitive::bool as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_11 = match unsafe {
                crate::decode_inline::<::core::primitive::bool>(&__nc_arg_0_11)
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
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as ISerializer>::write_option(
                &mut *__nc_dispatch_value,
                __nc_arg_0_11,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Opens a named record containing exactly fields members.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:32:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn write_record_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_12: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_12 = match unsafe {
                crate::decode_inline::<::core::primitive::u32>(&__nc_arg_0_12)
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
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as ISerializer>::write_record(
                &mut *__nc_dispatch_value,
                __nc_arg_0_12,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Selects the next named field before writing its typed value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:34:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn field_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_13_offset: ::core::primitive::u64,
            __nc_arg_0_13_len: ::core::primitive::u64,
            __nc_arg_0_13_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_13_values = match unsafe {
                crate::DecodedInput::<
                    ::core::primitive::u8,
                >::from_call(__nc_arg_0_13_ptr, __nc_arg_0_13_len)
            } {
                ::core::result::Result::Ok(__nc_values) => __nc_values,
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
            let __nc_arg_0_13 = crate::NcCopyFromBufferOffset::new(
                __nc_arg_0_13_offset,
                __nc_arg_0_13_values.as_slice(),
            );
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as ISerializer>::field(
                &mut *__nc_dispatch_value,
                __nc_arg_0_13,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Opens a counted sequence. A nonempty sequence requires room for an immediate element in the writer's depth limit.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:36:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn write_sequence_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_14: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_14 = match unsafe {
                crate::decode_inline::<::core::primitive::u32>(&__nc_arg_0_14)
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
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as ISerializer>::write_sequence(
                &mut *__nc_dispatch_value,
                __nc_arg_0_14,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Opens a map; keys and values alternate for exactly pairs entries.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:38:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn write_map_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_15: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_15 = match unsafe {
                crate::decode_inline::<::core::primitive::u32>(&__nc_arg_0_15)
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
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as ISerializer>::write_map(
                &mut *__nc_dispatch_value,
                __nc_arg_0_15,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Writes a case identified by ordinal and name. A present payload completes the case.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:40:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn write_variant_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_16: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            __nc_arg_1_offset: ::core::primitive::u64,
            __nc_arg_1_len: ::core::primitive::u64,
            __nc_arg_1_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
            __nc_arg_2: <::core::primitive::bool as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_16 = match unsafe {
                crate::decode_inline::<::core::primitive::u32>(&__nc_arg_0_16)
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
            let __nc_arg_1_values = match unsafe {
                crate::DecodedInput::<
                    ::core::primitive::u8,
                >::from_call(__nc_arg_1_ptr, __nc_arg_1_len)
            } {
                ::core::result::Result::Ok(__nc_values) => __nc_values,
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
            let __nc_arg_1 = crate::NcCopyFromBufferOffset::new(
                __nc_arg_1_offset,
                __nc_arg_1_values.as_slice(),
            );
            let __nc_arg_2 = match unsafe {
                crate::decode_inline::<::core::primitive::bool>(&__nc_arg_2)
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
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as ISerializer>::write_variant(
                &mut *__nc_dispatch_value,
                __nc_arg_0_16,
                __nc_arg_1,
                __nc_arg_2,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Records a failure reported by the typed caller and returns its status.
        /// A failed session returns its first stored status.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:43:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn fail_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_17: <crate::NcStatus as crate::ComValue>::AbiRepr,
            __nc_arg_1_0_offset: ::core::primitive::u64,
            __nc_arg_1_0_len: ::core::primitive::u64,
            __nc_arg_1_0_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_17 = match unsafe {
                crate::decode_inline::<crate::NcStatus>(&__nc_arg_0_17)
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
            let __nc_arg_1_0_values = match unsafe {
                crate::DecodedInput::<
                    ::core::primitive::u8,
                >::from_call(__nc_arg_1_0_ptr, __nc_arg_1_0_len)
            } {
                ::core::result::Result::Ok(__nc_values) => __nc_values,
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
            let __nc_arg_1_0 = crate::NcCopyFromBufferOffset::new(
                __nc_arg_1_0_offset,
                __nc_arg_1_0_values.as_slice(),
            );
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as ISerializer>::fail(
                &mut *__nc_dispatch_value,
                __nc_arg_0_17,
                __nc_arg_1_0,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
        /// Commits a complete document; repeated finish and further writes fail.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:45:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn finish_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ValueResult<
                <() as crate::ComValue>::AbiRepr,
                crate::NcStatus,
            >,
        ) {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let mut __nc_dispatch_value = match unsafe {
                crate::serialization::scope::ScopedComObject::<
                    __NcImplementation,
                >::borrow_mut(__nc_this)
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
            let __nc_result = <__NcImplementation as ISerializer>::finish(
                &mut *__nc_dispatch_value,
            );
            ::core::mem::drop(__nc_dispatch_value);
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
