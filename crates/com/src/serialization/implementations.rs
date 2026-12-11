// Generated from core/schemas/neocogi/com/serialization/formats.ncidl.
// Regenerate: NC_UPDATE_PERSISTENCE_BINDINGS=1 cargo test -p neocogi-idl serialization_bindings_match_idl

use super::*;
#[allow(non_upper_case_globals)]
static __nc_idl_type_definition_DiagnosticInfo: crate::idl_metadata::TypeMetadata = crate::idl_metadata::TypeMetadata {
    id: crate::NcGuid::from_fields(
        1801825169u32,
        42387u16,
        22781u16,
        [164u8, 116u8, 34u8, 49u8, 32u8, 129u8, 155u8, 0u8],
    ),
    abi_signature: b"^\xF51\x18\xAA\xB8\x1F3.\x1B8z\th\x0B\x95\xE8W\x8F\xCEXC=\x83\xEF\xDC\xB0\xB1'\x9C\xA4\xF6",
    qualified_name: "neocogi.com.serialization.DiagnosticInfo",
    rust_type: "neocogi_com_sdk::serialization::DiagnosticInfo",
    shape: crate::idl_metadata::TypeShape::Struct(
        &[
            crate::idl_metadata::FieldMetadata {
                name: "status",
                ty: crate::idl_metadata::ValueType::Scalar(
                    crate::idl_metadata::ScalarType::Status,
                ),
            },
            crate::idl_metadata::FieldMetadata {
                name: "byte_offset",
                ty: crate::idl_metadata::ValueType::Scalar(
                    crate::idl_metadata::ScalarType::U64,
                ),
            },
            crate::idl_metadata::FieldMetadata {
                name: "line",
                ty: crate::idl_metadata::ValueType::Scalar(
                    crate::idl_metadata::ScalarType::U32,
                ),
            },
            crate::idl_metadata::FieldMetadata {
                name: "column",
                ty: crate::idl_metadata::ValueType::Scalar(
                    crate::idl_metadata::ScalarType::U32,
                ),
            },
            crate::idl_metadata::FieldMetadata {
                name: "message_len",
                ty: crate::idl_metadata::ValueType::Scalar(
                    crate::idl_metadata::ScalarType::U64,
                ),
            },
            crate::idl_metadata::FieldMetadata {
                name: "path_len",
                ty: crate::idl_metadata::ValueType::Scalar(
                    crate::idl_metadata::ScalarType::U64,
                ),
            },
        ],
    ),
    standard_option: false,
};
///The definition is emitted from this exact bound declaration and signed dependency graph.
unsafe impl crate::idl_metadata::__NcIdlDefinition for DiagnosticInfo {
    const DEFINITION: &'static crate::idl_metadata::TypeMetadata = &__nc_idl_type_definition_DiagnosticInfo;
}
crate::__nc_with_alloc! {
    const _ : () = { #[allow(unused_imports)] use ::core::convert:: { identity as
    __nc_persist_writer, identity as __nc_persist_reader, identity as
    __nc_persist_value_0, identity as __nc_persist_value_1, identity as
    __nc_persist_value_2, identity as __nc_persist_value_3, identity as
    __nc_persist_value_4, identity as __nc_persist_value_5 }; impl crate
    ::persistence::PersistField for DiagnosticInfo { const TYPE : crate
    ::idl_metadata::ValueType = crate ::idl_metadata::ValueType::Named(crate
    ::idl_metadata::NamedValue::of:: < DiagnosticInfo > ()); fn write_field(& self,
    __nc_persist_writer : & mut crate ::persistence::ObjectWriter < '_ >) ->
    ::core::result::Result < (), crate ::NcStatus > { let Self { status :
    __nc_persist_value_0, byte_offset : __nc_persist_value_1, line :
    __nc_persist_value_2, column : __nc_persist_value_3, message_len :
    __nc_persist_value_4, path_len : __nc_persist_value_5, } = self; __nc_persist_writer
    .record(6usize, | __nc_persist_writer | { __nc_persist_writer.field("status", |
    __nc_persist_writer | < crate ::NcStatus as crate ::persistence::PersistField >
    ::write_field(__nc_persist_value_0, __nc_persist_writer)) ?; __nc_persist_writer
    .field("byte_offset", | __nc_persist_writer | < ::core::primitive::u64 as crate
    ::persistence::PersistField > ::write_field(__nc_persist_value_1,
    __nc_persist_writer)) ?; __nc_persist_writer.field("line", | __nc_persist_writer | <
    ::core::primitive::u32 as crate ::persistence::PersistField >
    ::write_field(__nc_persist_value_2, __nc_persist_writer)) ?; __nc_persist_writer
    .field("column", | __nc_persist_writer | < ::core::primitive::u32 as crate
    ::persistence::PersistField > ::write_field(__nc_persist_value_3,
    __nc_persist_writer)) ?; __nc_persist_writer.field("message_len", |
    __nc_persist_writer | < ::core::primitive::u64 as crate ::persistence::PersistField >
    ::write_field(__nc_persist_value_4, __nc_persist_writer)) ?; __nc_persist_writer
    .field("path_len", | __nc_persist_writer | < ::core::primitive::u64 as crate
    ::persistence::PersistField > ::write_field(__nc_persist_value_5,
    __nc_persist_writer)) ?; ::core::result::Result::Ok(()) }) } fn
    read_field(__nc_persist_reader : & mut crate ::persistence::ObjectReader < '_ >) ->
    ::core::result::Result < Self, crate ::NcStatus > { __nc_persist_reader
    .record(6usize, | __nc_persist_reader | ::core::result::Result::Ok(Self { status :
    __nc_persist_reader.required("status", < crate ::NcStatus as crate
    ::persistence::PersistField > ::read_field) ?, byte_offset : __nc_persist_reader
    .required("byte_offset", < ::core::primitive::u64 as crate
    ::persistence::PersistField > ::read_field) ?, line : __nc_persist_reader
    .required("line", < ::core::primitive::u32 as crate ::persistence::PersistField >
    ::read_field) ?, column : __nc_persist_reader.required("column", <
    ::core::primitive::u32 as crate ::persistence::PersistField > ::read_field) ?,
    message_len : __nc_persist_reader.required("message_len", < ::core::primitive::u64 as
    crate ::persistence::PersistField > ::read_field) ?, path_len : __nc_persist_reader
    .required("path_len", < ::core::primitive::u64 as crate ::persistence::PersistField >
    ::read_field) ?, })) } } };
}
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
        identity as __nc_arg_1_values, identity as __nc_arg_0_3,
        identity as __nc_arg_1_0, identity as __nc_arg_1_0_offset,
        identity as __nc_arg_1_0_len, identity as __nc_arg_1_0_ptr,
        identity as __nc_arg_1_0_values, identity as __nc_this, identity as __nc_status,
        identity as __nc_value, identity as __nc_raw, identity as __nc_result,
        identity as __nc_values, identity as __nc_writer, identity as __nc_out,
        identity as __nc_identity,
    };
    impl<__NcImplementation> IDeserializerVtblFor<__NcImplementation>
    where
        __NcImplementation: IDeserializer + crate::ComExclusiveObject,
    {
        /// Distinct interface entries in the canonical metadata order.
        /// T fixes each vtable's implementation; entries own no object state.
        pub const INTERFACE_TABLE: [crate::ComInterfaceTableEntry<
            __NcImplementation,
        >; 1usize] = {
            [
                unsafe {
                    crate::ComInterfaceTableEntry::new(
                        <IDeserializerAbi as crate::ComInterface>::INTERFACE_ID,
                        &Self::VTABLE as *const IDeserializerVTable
                            as *const crate::IUnknownVTable,
                    )
                },
            ]
        };
        /// Table for a standalone projection of this interface.
        pub const VTABLE: IDeserializerVTable = Self::with_identity(
            &<IDeserializerAbi as crate::ComInterface>::INTERFACE_ID,
        );
        /// Builds an inherited prefix advertising the actual outer projection.
        pub const fn with_identity(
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
                option_present: Self::option_present_thunk,
                begin_record: Self::begin_record_thunk,
                field: Self::field_thunk,
                end_record: Self::end_record_thunk,
                begin_sequence: Self::begin_sequence_thunk,
                end_sequence: Self::end_sequence_thunk,
                begin_map: Self::begin_map_thunk,
                end_map: Self::end_map_thunk,
                variant_is: Self::variant_is_thunk,
                fail: Self::fail_thunk,
                finish: Self::finish_thunk,
            }
        }
        /// Opens one typed value, charging nesting and construction limits.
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
        unsafe extern "C" fn enter_value_thunk(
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
            let __nc_result = <__NcImplementation as IDeserializer>::enter_value(
                __nc_dispatch_value,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Completes the current typed value after its children have been consumed.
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
        unsafe extern "C" fn leave_value_thunk(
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
            let __nc_result = <__NcImplementation as IDeserializer>::leave_value(
                __nc_dispatch_value,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Reads a unit value.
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
        unsafe extern "C" fn deserialize_unit_thunk(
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
            let __nc_result = <__NcImplementation as IDeserializer>::deserialize_unit(
                __nc_dispatch_value,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Acquires one validated bool value.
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
        unsafe extern "C" fn deserialize_bool_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut <::core::primitive::bool as crate::ComValue>::AbiRepr,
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
            let __nc_result = <__NcImplementation as IDeserializer>::deserialize_bool(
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
        /// Acquires one validated u8 value.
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
        unsafe extern "C" fn deserialize_u8_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut <::core::primitive::u8 as crate::ComValue>::AbiRepr,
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
            let __nc_result = <__NcImplementation as IDeserializer>::deserialize_u8(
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
        /// Acquires one validated u16 value.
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
        unsafe extern "C" fn deserialize_u16_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut <::core::primitive::u16 as crate::ComValue>::AbiRepr,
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
            let __nc_result = <__NcImplementation as IDeserializer>::deserialize_u16(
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
        /// Acquires one validated u32 value.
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
        unsafe extern "C" fn deserialize_u32_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut <::core::primitive::u32 as crate::ComValue>::AbiRepr,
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
            let __nc_result = <__NcImplementation as IDeserializer>::deserialize_u32(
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
        /// Acquires one validated u64 value.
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
        unsafe extern "C" fn deserialize_u64_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut <::core::primitive::u64 as crate::ComValue>::AbiRepr,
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
            let __nc_result = <__NcImplementation as IDeserializer>::deserialize_u64(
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
        /// Acquires one validated i8 value.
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
        unsafe extern "C" fn deserialize_i8_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut <::core::primitive::i8 as crate::ComValue>::AbiRepr,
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
            let __nc_result = <__NcImplementation as IDeserializer>::deserialize_i8(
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
        /// Acquires one validated i16 value.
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
        unsafe extern "C" fn deserialize_i16_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut <::core::primitive::i16 as crate::ComValue>::AbiRepr,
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
            let __nc_result = <__NcImplementation as IDeserializer>::deserialize_i16(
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
        /// Acquires one validated i32 value.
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
        unsafe extern "C" fn deserialize_i32_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut <::core::primitive::i32 as crate::ComValue>::AbiRepr,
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
            let __nc_result = <__NcImplementation as IDeserializer>::deserialize_i32(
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
        /// Acquires one validated i64 value.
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
        unsafe extern "C" fn deserialize_i64_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut <::core::primitive::i64 as crate::ComValue>::AbiRepr,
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
            let __nc_result = <__NcImplementation as IDeserializer>::deserialize_i64(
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
        /// Acquires one validated f32 value.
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
        unsafe extern "C" fn deserialize_f32_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut <::core::primitive::f32 as crate::ComValue>::AbiRepr,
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
            let __nc_result = <__NcImplementation as IDeserializer>::deserialize_f32(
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
        /// Acquires one validated f64 value.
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
        unsafe extern "C" fn deserialize_f64_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut <::core::primitive::f64 as crate::ComValue>::AbiRepr,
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
            let __nc_result = <__NcImplementation as IDeserializer>::deserialize_f64(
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
        /// Admits a complete UTF-8 string and reports its byte length before allocation.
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
        unsafe extern "C" fn string_len_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut <::core::primitive::u32 as crate::ComValue>::AbiRepr,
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
            let __nc_result = <__NcImplementation as IDeserializer>::string_len(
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
        /// Copies exactly the admitted string into fresh caller-owned output.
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
        unsafe extern "C" fn copy_string_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_offset: ::core::primitive::u64,
            __nc_arg_0_len: ::core::primitive::u64,
            __nc_arg_0_ptr: *mut <::core::primitive::u8 as crate::ComValue>::AbiRepr,
            __nc_arg_0_written: *mut ::core::primitive::u64,
            __nc_out: *mut <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        ) -> crate::NcStatus {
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
            let __nc_result = <__NcImplementation as IDeserializer>::copy_string(
                __nc_dispatch_value,
                __nc_arg_0,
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
                        *__nc_arg_0_written = __nc_arg_0_values;
                    }
                    unsafe {
                        __nc_out.write(__nc_raw);
                    }
                    crate::NC_OK
                }
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Reads optional presence; a present child follows within this value scope.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:93:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn option_present_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut <::core::primitive::bool as crate::ComValue>::AbiRepr,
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
            let __nc_result = <__NcImplementation as IDeserializer>::option_present(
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
        /// Opens a record and rejects more than maximum fields.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:95:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn begin_record_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_0: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            __nc_out: *mut <::core::primitive::u32 as crate::ComValue>::AbiRepr,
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
            let __nc_result = <__NcImplementation as IDeserializer>::begin_record(
                __nc_dispatch_value,
                __nc_arg_0_0,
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
        /// Selects a named field in schema order; false means genuinely absent.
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
        unsafe extern "C" fn field_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_1_offset: ::core::primitive::u64,
            __nc_arg_0_1_len: ::core::primitive::u64,
            __nc_arg_0_1_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
            __nc_out: *mut <::core::primitive::bool as crate::ComValue>::AbiRepr,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_1_values = match unsafe {
                crate::DecodedInput::<
                    ::core::primitive::u8,
                >::from_call(__nc_arg_0_1_ptr, __nc_arg_0_1_len)
            } {
                ::core::result::Result::Ok(__nc_values) => __nc_values,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_arg_0_1 = crate::NcCopyFromBufferOffset::new(
                __nc_arg_0_1_offset,
                __nc_arg_0_1_values.as_slice(),
            );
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
            let __nc_result = <__NcImplementation as IDeserializer>::field(
                __nc_dispatch_value,
                __nc_arg_0_1,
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
        /// Completes the record, rejecting unconsumed or unknown fields.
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
        unsafe extern "C" fn end_record_thunk(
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
            let __nc_result = <__NcImplementation as IDeserializer>::end_record(
                __nc_dispatch_value,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Opens an ordered collection and reports its bounded element count.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:101:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn begin_sequence_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut <::core::primitive::u32 as crate::ComValue>::AbiRepr,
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
            let __nc_result = <__NcImplementation as IDeserializer>::begin_sequence(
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
        /// Completes the collection, rejecting unconsumed elements.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:103:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn end_sequence_thunk(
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
            let __nc_result = <__NcImplementation as IDeserializer>::end_sequence(
                __nc_dispatch_value,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Opens a map and reports its bounded pair count.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:105:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn begin_map_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut <::core::primitive::u32 as crate::ComValue>::AbiRepr,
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
            let __nc_result = <__NcImplementation as IDeserializer>::begin_map(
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
        /// Completes the map.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:107:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn end_map_thunk(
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
            let __nc_result = <__NcImplementation as IDeserializer>::end_map(
                __nc_dispatch_value,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Probes cases in declaration order; a match selects the following payload.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:109:8` (module `neocogi.com.serialization`).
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
            __nc_out: *mut <::core::primitive::bool as crate::ComValue>::AbiRepr,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_2 = match unsafe {
                crate::decode_inline::<::core::primitive::u32>(&__nc_arg_0_2)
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
            let __nc_result = <__NcImplementation as IDeserializer>::variant_is(
                __nc_dispatch_value,
                __nc_arg_0_2,
                __nc_arg_1,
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
        /// Records a failure reported by the typed caller and returns its status.
        /// A failed session returns its first stored status.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:112:8` (module `neocogi.com.serialization`).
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
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_3 = match unsafe {
                crate::decode_inline::<crate::NcStatus>(&__nc_arg_0_3)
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
            let __nc_result = <__NcImplementation as IDeserializer>::fail(
                __nc_dispatch_value,
                __nc_arg_0_3,
                __nc_arg_1_0,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Requires a complete root with no trailing input and closes the session.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:114:8` (module `neocogi.com.serialization`).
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
            let __nc_result = <__NcImplementation as IDeserializer>::finish(
                __nc_dispatch_value,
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
pub struct ISerializationDiagnosticsVtblFor<__NcImplementation>(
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
        identity as __nc_arg_0_0_offset, identity as __nc_arg_0_0_len,
        identity as __nc_arg_0_0_ptr, identity as __nc_arg_0_0_values,
        identity as __nc_arg_0_0_written, identity as __nc_this, identity as __nc_status,
        identity as __nc_value, identity as __nc_raw, identity as __nc_result,
        identity as __nc_writer, identity as __nc_out, identity as __nc_identity,
    };
    impl<__NcImplementation> ISerializationDiagnosticsVtblFor<__NcImplementation>
    where
        __NcImplementation: ISerializationDiagnostics + crate::ComObject,
    {
        /// Distinct interface entries in the canonical metadata order.
        /// T fixes each vtable's implementation; entries own no object state.
        pub const INTERFACE_TABLE: [crate::ComInterfaceTableEntry<
            __NcImplementation,
        >; 1usize] = {
            [
                unsafe {
                    crate::ComInterfaceTableEntry::new(
                        <ISerializationDiagnosticsAbi as crate::ComInterface>::INTERFACE_ID,
                        &Self::VTABLE as *const ISerializationDiagnosticsVTable
                            as *const crate::IUnknownVTable,
                    )
                },
            ]
        };
        /// Table for a standalone projection of this interface.
        pub const VTABLE: ISerializationDiagnosticsVTable = Self::with_identity(
            &<ISerializationDiagnosticsAbi as crate::ComInterface>::INTERFACE_ID,
        );
        /// Builds an inherited prefix advertising the actual outer projection.
        pub const fn with_identity(
            __nc_identity: &'static crate::NcInterfaceId,
        ) -> ISerializationDiagnosticsVTable {
            ISerializationDiagnosticsVTable {
                unknown: crate::IUnknownVTable {
                    interface_id: __nc_identity,
                },
                metadata: Self::metadata_thunk,
                copy_message: Self::copy_message_thunk,
                copy_path: Self::copy_path_thunk,
            }
        }
        /// Copies the first failure's status, coordinates and both text lengths.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:176:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn metadata_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut <self::DiagnosticInfo as crate::ComValue>::AbiRepr,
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
            let __nc_result = <__NcImplementation as ISerializationDiagnostics>::metadata(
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
        /// Copies the complete message to fresh output; short capacity writes no prefix.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:178:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn copy_message_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_offset: ::core::primitive::u64,
            __nc_arg_0_len: ::core::primitive::u64,
            __nc_arg_0_ptr: *mut <::core::primitive::u8 as crate::ComValue>::AbiRepr,
            __nc_arg_0_written: *mut ::core::primitive::u64,
            __nc_out: *mut <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        ) -> crate::NcStatus {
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
            let __nc_result = <__NcImplementation as ISerializationDiagnostics>::copy_message(
                __nc_dispatch_value,
                __nc_arg_0,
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
                        *__nc_arg_0_written = __nc_arg_0_values;
                    }
                    unsafe {
                        __nc_out.write(__nc_raw);
                    }
                    crate::NC_OK
                }
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Copies the complete logical path, rooted at $, into fresh output.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:180:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn copy_path_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_0_offset: ::core::primitive::u64,
            __nc_arg_0_0_len: ::core::primitive::u64,
            __nc_arg_0_0_ptr: *mut <::core::primitive::u8 as crate::ComValue>::AbiRepr,
            __nc_arg_0_0_written: *mut ::core::primitive::u64,
            __nc_out: *mut <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            unsafe {
                *__nc_arg_0_0_written = 0;
            }
            let mut __nc_arg_0_0_values = 0_u64;
            let __nc_arg_0_0 = match unsafe {
                crate::NcOutputWriter::<
                    ::core::primitive::u8,
                >::from_call(
                    __nc_arg_0_0_offset,
                    __nc_arg_0_0_ptr,
                    __nc_arg_0_0_len,
                    &mut __nc_arg_0_0_values,
                )
            } {
                ::core::result::Result::Ok(__nc_writer) => __nc_writer,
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
            let __nc_result = <__NcImplementation as ISerializationDiagnostics>::copy_path(
                __nc_dispatch_value,
                __nc_arg_0_0,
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
                        *__nc_arg_0_0_written = __nc_arg_0_0_values;
                    }
                    unsafe {
                        __nc_out.write(__nc_raw);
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
pub struct ISerializationFormatVtblFor<__NcImplementation>(
    /// Associates dispatch with T without allocating or owning a value.
    ::core::marker::PhantomData<__NcImplementation>,
);
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_dispatch_value, identity as __nc_arg_0, identity as __nc_arg_1,
        identity as __nc_arg_2, identity as __nc_arg_3, identity as __nc_arg_0_0,
        identity as __nc_arg_0_0_offset, identity as __nc_arg_0_0_len,
        identity as __nc_arg_0_0_ptr, identity as __nc_arg_0_0_values,
        identity as __nc_arg_1_0, identity as __nc_arg_2_0, identity as __nc_arg_3_0,
        identity as __nc_arg_4, identity as __nc_this, identity as __nc_status,
        identity as __nc_value, identity as __nc_result, identity as __nc_values,
        identity as __nc_out, identity as __nc_identity,
    };
    impl<__NcImplementation> ISerializationFormatVtblFor<__NcImplementation>
    where
        __NcImplementation: ISerializationFormat + crate::ComObject,
    {
        /// Distinct interface entries in the canonical metadata order.
        /// T fixes each vtable's implementation; entries own no object state.
        pub const INTERFACE_TABLE: [crate::ComInterfaceTableEntry<
            __NcImplementation,
        >; 1usize] = {
            [
                unsafe {
                    crate::ComInterfaceTableEntry::new(
                        <ISerializationFormatAbi as crate::ComInterface>::INTERFACE_ID,
                        &Self::VTABLE as *const ISerializationFormatVTable
                            as *const crate::IUnknownVTable,
                    )
                },
            ]
        };
        /// Table for a standalone projection of this interface.
        pub const VTABLE: ISerializationFormatVTable = Self::with_identity(
            &<ISerializationFormatAbi as crate::ComInterface>::INTERFACE_ID,
        );
        /// Builds an inherited prefix advertising the actual outer projection.
        pub const fn with_identity(
            __nc_identity: &'static crate::NcInterfaceId,
        ) -> ISerializationFormatVTable {
            ISerializationFormatVTable {
                unknown: crate::IUnknownVTable {
                    interface_id: __nc_identity,
                },
                create_serializer: Self::create_serializer_thunk,
                create_deserializer: Self::create_deserializer_thunk,
            }
        }
        /// Creates a bounded serializer with format-owned output storage.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:144:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn create_serializer_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0: <::core::primitive::u64 as crate::ComValue>::AbiRepr,
            __nc_arg_1: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            __nc_arg_2: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            __nc_arg_3: <::core::primitive::u64 as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ComBox<self::ISerializerAbi>,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0 = match unsafe {
                crate::decode_inline::<::core::primitive::u64>(&__nc_arg_0)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_arg_1 = match unsafe {
                crate::decode_inline::<::core::primitive::u32>(&__nc_arg_1)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_arg_2 = match unsafe {
                crate::decode_inline::<::core::primitive::u32>(&__nc_arg_2)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_arg_3 = match unsafe {
                crate::decode_inline::<::core::primitive::u64>(&__nc_arg_3)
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
            let __nc_result = <__NcImplementation as ISerializationFormat>::create_serializer(
                __nc_dispatch_value,
                __nc_arg_0,
                __nc_arg_1,
                __nc_arg_2,
                __nc_arg_3,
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
        /// Copies the complete borrowed document into a new bounded source session.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:146:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn create_deserializer_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_0_offset: ::core::primitive::u64,
            __nc_arg_0_0_len: ::core::primitive::u64,
            __nc_arg_0_0_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
            __nc_arg_1_0: <::core::primitive::u64 as crate::ComValue>::AbiRepr,
            __nc_arg_2_0: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            __nc_arg_3_0: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            __nc_arg_4: <::core::primitive::u64 as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ComBox<self::IDeserializerAbi>,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_0_values = match unsafe {
                crate::DecodedInput::<
                    ::core::primitive::u8,
                >::from_call(__nc_arg_0_0_ptr, __nc_arg_0_0_len)
            } {
                ::core::result::Result::Ok(__nc_values) => __nc_values,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_arg_0_0 = crate::NcCopyFromBufferOffset::new(
                __nc_arg_0_0_offset,
                __nc_arg_0_0_values.as_slice(),
            );
            let __nc_arg_1_0 = match unsafe {
                crate::decode_inline::<::core::primitive::u64>(&__nc_arg_1_0)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_arg_2_0 = match unsafe {
                crate::decode_inline::<::core::primitive::u32>(&__nc_arg_2_0)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_arg_3_0 = match unsafe {
                crate::decode_inline::<::core::primitive::u32>(&__nc_arg_3_0)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_arg_4 = match unsafe {
                crate::decode_inline::<::core::primitive::u64>(&__nc_arg_4)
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
            let __nc_result = <__NcImplementation as ISerializationFormat>::create_deserializer(
                __nc_dispatch_value,
                __nc_arg_0_0,
                __nc_arg_1_0,
                __nc_arg_2_0,
                __nc_arg_3_0,
                __nc_arg_4,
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
pub struct ISerializationOutputVtblFor<__NcImplementation>(
    /// Associates dispatch with T without allocating or owning a value.
    ::core::marker::PhantomData<__NcImplementation>,
);
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_dispatch_value, identity as __nc_arg_0,
        identity as __nc_arg_0_offset, identity as __nc_arg_0_len,
        identity as __nc_arg_0_ptr, identity as __nc_arg_0_values,
        identity as __nc_arg_0_written, identity as __nc_this, identity as __nc_status,
        identity as __nc_value, identity as __nc_raw, identity as __nc_result,
        identity as __nc_writer, identity as __nc_out, identity as __nc_identity,
    };
    impl<__NcImplementation> ISerializationOutputVtblFor<__NcImplementation>
    where
        __NcImplementation: ISerializationOutput + crate::ComObject,
    {
        /// Distinct interface entries in the canonical metadata order.
        /// T fixes each vtable's implementation; entries own no object state.
        pub const INTERFACE_TABLE: [crate::ComInterfaceTableEntry<
            __NcImplementation,
        >; 1usize] = {
            [
                unsafe {
                    crate::ComInterfaceTableEntry::new(
                        <ISerializationOutputAbi as crate::ComInterface>::INTERFACE_ID,
                        &Self::VTABLE as *const ISerializationOutputVTable
                            as *const crate::IUnknownVTable,
                    )
                },
            ]
        };
        /// Table for a standalone projection of this interface.
        pub const VTABLE: ISerializationOutputVTable = Self::with_identity(
            &<ISerializationOutputAbi as crate::ComInterface>::INTERFACE_ID,
        );
        /// Builds an inherited prefix advertising the actual outer projection.
        pub const fn with_identity(
            __nc_identity: &'static crate::NcInterfaceId,
        ) -> ISerializationOutputVTable {
            ISerializationOutputVTable {
                unknown: crate::IUnknownVTable {
                    interface_id: __nc_identity,
                },
                byte_len: Self::byte_len_thunk,
                copy_to: Self::copy_to_thunk,
            }
        }
        /// Reports the complete document length after successful finish.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:120:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn byte_len_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut <::core::primitive::u64 as crate::ComValue>::AbiRepr,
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
            let __nc_result = <__NcImplementation as ISerializationOutput>::byte_len(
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
        /// Copies the complete document; insufficient capacity publishes no prefix.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:122:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn copy_to_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_offset: ::core::primitive::u64,
            __nc_arg_0_len: ::core::primitive::u64,
            __nc_arg_0_ptr: *mut <::core::primitive::u8 as crate::ComValue>::AbiRepr,
            __nc_arg_0_written: *mut ::core::primitive::u64,
            __nc_out: *mut <::core::primitive::u64 as crate::ComValue>::AbiRepr,
        ) -> crate::NcStatus {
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
            let __nc_result = <__NcImplementation as ISerializationOutput>::copy_to(
                __nc_dispatch_value,
                __nc_arg_0,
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
                        *__nc_arg_0_written = __nc_arg_0_values;
                    }
                    unsafe {
                        __nc_out.write(__nc_raw);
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
pub struct ISerializationPluginVtblFor<__NcImplementation>(
    /// Associates dispatch with T without allocating or owning a value.
    ::core::marker::PhantomData<__NcImplementation>,
);
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_dispatch_value, identity as __nc_arg_0,
        identity as __nc_arg_0_offset, identity as __nc_arg_0_len,
        identity as __nc_arg_0_ptr, identity as __nc_arg_0_values, identity as __nc_this,
        identity as __nc_status, identity as __nc_value, identity as __nc_result,
        identity as __nc_values, identity as __nc_out, identity as __nc_identity,
    };
    impl<__NcImplementation> ISerializationPluginVtblFor<__NcImplementation>
    where
        __NcImplementation: ISerializationPlugin + crate::ComObject,
    {
        /// Distinct interface entries in the canonical metadata order.
        /// T fixes each vtable's implementation; entries own no object state.
        pub const INTERFACE_TABLE: [crate::ComInterfaceTableEntry<
            __NcImplementation,
        >; 1usize] = {
            [
                unsafe {
                    crate::ComInterfaceTableEntry::new(
                        <ISerializationPluginAbi as crate::ComInterface>::INTERFACE_ID,
                        &Self::VTABLE as *const ISerializationPluginVTable
                            as *const crate::IUnknownVTable,
                    )
                },
            ]
        };
        /// Table for a standalone projection of this interface.
        pub const VTABLE: ISerializationPluginVTable = Self::with_identity(
            &<ISerializationPluginAbi as crate::ComInterface>::INTERFACE_ID,
        );
        /// Builds an inherited prefix advertising the actual outer projection.
        pub const fn with_identity(
            __nc_identity: &'static crate::NcInterfaceId,
        ) -> ISerializationPluginVTable {
            ISerializationPluginVTable {
                unknown: crate::IUnknownVTable {
                    interface_id: __nc_identity,
                },
                default_format: Self::default_format_thunk,
                format: Self::format_thunk,
            }
        }
        /// Returns the unconditional default NCB format factory.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:152:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn default_format_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_out: *mut crate::ComArc<self::ISerializationFormatAbi>,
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
            let __nc_result = <__NcImplementation as ISerializationPlugin>::default_format(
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
        /// Selects ncb, json or json-graph; disabled and unknown names return NC_E_NOINTERFACE.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:154:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn format_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_offset: ::core::primitive::u64,
            __nc_arg_0_len: ::core::primitive::u64,
            __nc_arg_0_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
            __nc_out: *mut crate::ComArc<self::ISerializationFormatAbi>,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_values = match unsafe {
                crate::DecodedInput::<
                    ::core::primitive::u8,
                >::from_call(__nc_arg_0_ptr, __nc_arg_0_len)
            } {
                ::core::result::Result::Ok(__nc_values) => __nc_values,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_arg_0 = crate::NcCopyFromBufferOffset::new(
                __nc_arg_0_offset,
                __nc_arg_0_values.as_slice(),
            );
            let __nc_dispatch_value = match unsafe {
                <__NcImplementation as crate::ComObject>::borrow_abi_ref(__nc_this)
            } {
                ::core::result::Result::Ok(__nc_value) => __nc_value,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_result = <__NcImplementation as ISerializationPlugin>::format(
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
pub struct ISerializationSequenceAssemblyVtblFor<__NcImplementation>(
    /// Associates dispatch with T without allocating or owning a value.
    ::core::marker::PhantomData<__NcImplementation>,
);
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_dispatch_value, identity as __nc_arg_0,
        identity as __nc_arg_0_0, identity as __nc_arg_0_1,
        identity as __nc_arg_0_1_offset, identity as __nc_arg_0_1_len,
        identity as __nc_arg_0_1_ptr, identity as __nc_arg_0_1_values,
        identity as __nc_arg_1, identity as __nc_arg_1_offset,
        identity as __nc_arg_1_len, identity as __nc_arg_1_ptr,
        identity as __nc_arg_1_values, identity as __nc_this, identity as __nc_status,
        identity as __nc_value, identity as __nc_raw, identity as __nc_result,
        identity as __nc_values, identity as __nc_out, identity as __nc_identity,
    };
    impl<__NcImplementation> ISerializationSequenceAssemblyVtblFor<__NcImplementation>
    where
        __NcImplementation: ISerializationSequenceAssembly + crate::ComExclusiveObject,
    {
        /// Distinct interface entries in the canonical metadata order.
        /// T fixes each vtable's implementation; entries own no object state.
        pub const INTERFACE_TABLE: [crate::ComInterfaceTableEntry<
            __NcImplementation,
        >; 1usize] = {
            [
                unsafe {
                    crate::ComInterfaceTableEntry::new(
                        <ISerializationSequenceAssemblyAbi as crate::ComInterface>::INTERFACE_ID,
                        &Self::VTABLE as *const ISerializationSequenceAssemblyVTable
                            as *const crate::IUnknownVTable,
                    )
                },
            ]
        };
        /// Table for a standalone projection of this interface.
        pub const VTABLE: ISerializationSequenceAssemblyVTable = Self::with_identity(
            &<ISerializationSequenceAssemblyAbi as crate::ComInterface>::INTERFACE_ID,
        );
        /// Builds an inherited prefix advertising the actual outer projection.
        pub const fn with_identity(
            __nc_identity: &'static crate::NcInterfaceId,
        ) -> ISerializationSequenceAssemblyVTable {
            ISerializationSequenceAssemblyVTable {
                unknown: crate::IUnknownVTable {
                    interface_id: __nc_identity,
                },
                begin_sequence_assembly: Self::begin_sequence_assembly_thunk,
                serialize_deferred_u32: Self::serialize_deferred_u32_thunk,
                end_sequence_assembly: Self::end_sequence_assembly_thunk,
                end_sequence_with_last_first: Self::end_sequence_with_last_first_thunk,
            }
        }
        /// Starts one sequence in the current document. A false result leaves the writer unchanged.
        /// If trailing_first is true, the first completed value becomes the sibling after the sequence.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:129:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn begin_sequence_assembly_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0: <::core::primitive::bool as crate::ComValue>::AbiRepr,
            __nc_out: *mut <::core::primitive::bool as crate::ComValue>::AbiRepr,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0 = match unsafe {
                crate::decode_inline::<::core::primitive::bool>(&__nc_arg_0)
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
            let __nc_result = <__NcImplementation as ISerializationSequenceAssembly>::begin_sequence_assembly(
                __nc_dispatch_value,
                __nc_arg_0,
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
        /// Writes a u32 at the selected value position, to be resolved from the supplied table.
        /// Only available inside an assembly, including its trailing sibling.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:132:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn serialize_deferred_u32_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_0: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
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
            let __nc_result = <__NcImplementation as ISerializationSequenceAssembly>::serialize_deferred_u32(
                __nc_dispatch_value,
                __nc_arg_0_0,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Finishes with a permutation of the completed sequence value indices, starting at zero.
        /// The trailing sibling, if present, is excluded from indices and placed after the sequence.
        /// Each deferred u32 must name an entry in values. Ordinary u32 values are unchanged.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:136:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn end_sequence_assembly_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_1_offset: ::core::primitive::u64,
            __nc_arg_0_1_len: ::core::primitive::u64,
            __nc_arg_0_1_ptr: *const <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            __nc_arg_1_offset: ::core::primitive::u64,
            __nc_arg_1_len: ::core::primitive::u64,
            __nc_arg_1_ptr: *const <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_1_values = match unsafe {
                crate::DecodedInput::<
                    ::core::primitive::u32,
                >::from_call(__nc_arg_0_1_ptr, __nc_arg_0_1_len)
            } {
                ::core::result::Result::Ok(__nc_values) => __nc_values,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_arg_0_1 = crate::NcCopyFromBufferOffset::new(
                __nc_arg_0_1_offset,
                __nc_arg_0_1_values.as_slice(),
            );
            let __nc_arg_1_values = match unsafe {
                crate::DecodedInput::<
                    ::core::primitive::u32,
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
            let __nc_result = <__NcImplementation as ISerializationSequenceAssembly>::end_sequence_assembly(
                __nc_dispatch_value,
                __nc_arg_0_1,
                __nc_arg_1,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Closes a nonempty counted sequence with its last supplied member moved to the front.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:138:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn end_sequence_with_last_first_thunk(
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
            let __nc_result = <__NcImplementation as ISerializationSequenceAssembly>::end_sequence_with_last_first(
                __nc_dispatch_value,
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
        identity as __nc_arg_1_values, identity as __nc_arg_0_17,
        identity as __nc_arg_1_0, identity as __nc_arg_1_0_offset,
        identity as __nc_arg_1_0_len, identity as __nc_arg_1_0_ptr,
        identity as __nc_arg_1_0_values, identity as __nc_this, identity as __nc_status,
        identity as __nc_value, identity as __nc_result, identity as __nc_values,
        identity as __nc_identity,
    };
    impl<__NcImplementation> ISerializerVtblFor<__NcImplementation>
    where
        __NcImplementation: ISerializer + crate::ComExclusiveObject,
    {
        /// Distinct interface entries in the canonical metadata order.
        /// T fixes each vtable's implementation; entries own no object state.
        pub const INTERFACE_TABLE: [crate::ComInterfaceTableEntry<
            __NcImplementation,
        >; 1usize] = {
            [
                unsafe {
                    crate::ComInterfaceTableEntry::new(
                        <ISerializerAbi as crate::ComInterface>::INTERFACE_ID,
                        &Self::VTABLE as *const ISerializerVTable
                            as *const crate::IUnknownVTable,
                    )
                },
            ]
        };
        /// Table for a standalone projection of this interface.
        pub const VTABLE: ISerializerVTable = Self::with_identity(
            &<ISerializerAbi as crate::ComInterface>::INTERFACE_ID,
        );
        /// Builds an inherited prefix advertising the actual outer projection.
        pub const fn with_identity(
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
                begin_option: Self::begin_option_thunk,
                end_option: Self::end_option_thunk,
                begin_record: Self::begin_record_thunk,
                field: Self::field_thunk,
                end_record: Self::end_record_thunk,
                begin_sequence: Self::begin_sequence_thunk,
                end_sequence: Self::end_sequence_thunk,
                begin_map: Self::begin_map_thunk,
                end_map: Self::end_map_thunk,
                begin_variant: Self::begin_variant_thunk,
                end_variant: Self::end_variant_thunk,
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_unit(
                __nc_dispatch_value,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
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
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0 = match unsafe {
                crate::decode_inline::<::core::primitive::bool>(&__nc_arg_0)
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_bool(
                __nc_dispatch_value,
                __nc_arg_0,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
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
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_0 = match unsafe {
                crate::decode_inline::<::core::primitive::u8>(&__nc_arg_0_0)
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_u8(
                __nc_dispatch_value,
                __nc_arg_0_0,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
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
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_1 = match unsafe {
                crate::decode_inline::<::core::primitive::u16>(&__nc_arg_0_1)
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_u16(
                __nc_dispatch_value,
                __nc_arg_0_1,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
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
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_2 = match unsafe {
                crate::decode_inline::<::core::primitive::u32>(&__nc_arg_0_2)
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_u32(
                __nc_dispatch_value,
                __nc_arg_0_2,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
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
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_3 = match unsafe {
                crate::decode_inline::<::core::primitive::u64>(&__nc_arg_0_3)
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_u64(
                __nc_dispatch_value,
                __nc_arg_0_3,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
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
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_4 = match unsafe {
                crate::decode_inline::<::core::primitive::i8>(&__nc_arg_0_4)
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_i8(
                __nc_dispatch_value,
                __nc_arg_0_4,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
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
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_5 = match unsafe {
                crate::decode_inline::<::core::primitive::i16>(&__nc_arg_0_5)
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_i16(
                __nc_dispatch_value,
                __nc_arg_0_5,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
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
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_6 = match unsafe {
                crate::decode_inline::<::core::primitive::i32>(&__nc_arg_0_6)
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_i32(
                __nc_dispatch_value,
                __nc_arg_0_6,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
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
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_7 = match unsafe {
                crate::decode_inline::<::core::primitive::i64>(&__nc_arg_0_7)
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_i64(
                __nc_dispatch_value,
                __nc_arg_0_7,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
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
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_8 = match unsafe {
                crate::decode_inline::<::core::primitive::f32>(&__nc_arg_0_8)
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_f32(
                __nc_dispatch_value,
                __nc_arg_0_8,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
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
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_9 = match unsafe {
                crate::decode_inline::<::core::primitive::f64>(&__nc_arg_0_9)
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_f64(
                __nc_dispatch_value,
                __nc_arg_0_9,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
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
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_10_values = match unsafe {
                crate::DecodedInput::<
                    ::core::primitive::u8,
                >::from_call(__nc_arg_0_10_ptr, __nc_arg_0_10_len)
            } {
                ::core::result::Result::Ok(__nc_values) => __nc_values,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_arg_0_10 = crate::NcCopyFromBufferOffset::new(
                __nc_arg_0_10_offset,
                __nc_arg_0_10_values.as_slice(),
            );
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
            let __nc_result = <__NcImplementation as ISerializer>::serialize_string(
                __nc_dispatch_value,
                __nc_arg_0_10,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Opens optional presence; the present child follows before end_option.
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
        unsafe extern "C" fn begin_option_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_11: <::core::primitive::bool as crate::ComValue>::AbiRepr,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_11 = match unsafe {
                crate::decode_inline::<::core::primitive::bool>(&__nc_arg_0_11)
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
            let __nc_result = <__NcImplementation as ISerializer>::begin_option(
                __nc_dispatch_value,
                __nc_arg_0_11,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Completes the optional value.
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
        unsafe extern "C" fn end_option_thunk(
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
            let __nc_result = <__NcImplementation as ISerializer>::end_option(
                __nc_dispatch_value,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Opens a named record containing exactly fields members.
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
        unsafe extern "C" fn begin_record_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_12: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_12 = match unsafe {
                crate::decode_inline::<::core::primitive::u32>(&__nc_arg_0_12)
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
            let __nc_result = <__NcImplementation as ISerializer>::begin_record(
                __nc_dispatch_value,
                __nc_arg_0_12,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Selects the next named field before writing its typed value.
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
        unsafe extern "C" fn field_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_13_offset: ::core::primitive::u64,
            __nc_arg_0_13_len: ::core::primitive::u64,
            __nc_arg_0_13_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_13_values = match unsafe {
                crate::DecodedInput::<
                    ::core::primitive::u8,
                >::from_call(__nc_arg_0_13_ptr, __nc_arg_0_13_len)
            } {
                ::core::result::Result::Ok(__nc_values) => __nc_values,
                ::core::result::Result::Err(__nc_status) => {
                    return __nc_status.normalize_error();
                }
            };
            let __nc_arg_0_13 = crate::NcCopyFromBufferOffset::new(
                __nc_arg_0_13_offset,
                __nc_arg_0_13_values.as_slice(),
            );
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
            let __nc_result = <__NcImplementation as ISerializer>::field(
                __nc_dispatch_value,
                __nc_arg_0_13,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Completes the record.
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
        unsafe extern "C" fn end_record_thunk(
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
            let __nc_result = <__NcImplementation as ISerializer>::end_record(
                __nc_dispatch_value,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Opens a counted sequence. A nonempty sequence requires room for an immediate element in the writer's depth limit.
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
        unsafe extern "C" fn begin_sequence_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_14: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_14 = match unsafe {
                crate::decode_inline::<::core::primitive::u32>(&__nc_arg_0_14)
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
            let __nc_result = <__NcImplementation as ISerializer>::begin_sequence(
                __nc_dispatch_value,
                __nc_arg_0_14,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Completes the collection.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:42:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn end_sequence_thunk(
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
            let __nc_result = <__NcImplementation as ISerializer>::end_sequence(
                __nc_dispatch_value,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Opens a map; keys and values alternate for exactly pairs entries.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:44:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn begin_map_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_15: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_15 = match unsafe {
                crate::decode_inline::<::core::primitive::u32>(&__nc_arg_0_15)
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
            let __nc_result = <__NcImplementation as ISerializer>::begin_map(
                __nc_dispatch_value,
                __nc_arg_0_15,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Completes the map.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:46:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn end_map_thunk(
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
            let __nc_result = <__NcImplementation as ISerializer>::end_map(
                __nc_dispatch_value,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Opens a case identified by both declaration ordinal and authored name.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:48:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn begin_variant_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_16: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            __nc_arg_1_offset: ::core::primitive::u64,
            __nc_arg_1_len: ::core::primitive::u64,
            __nc_arg_1_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_16 = match unsafe {
                crate::decode_inline::<::core::primitive::u32>(&__nc_arg_0_16)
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
            let __nc_result = <__NcImplementation as ISerializer>::begin_variant(
                __nc_dispatch_value,
                __nc_arg_0_16,
                __nc_arg_1,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Completes the selected case and its optional payload.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:50:8` (module `neocogi.com.serialization`).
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
        unsafe extern "C" fn end_variant_thunk(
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
            let __nc_result = <__NcImplementation as ISerializer>::end_variant(
                __nc_dispatch_value,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Records a failure reported by the typed caller and returns its status.
        /// A failed session returns its first stored status.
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
        unsafe extern "C" fn fail_thunk(
            __nc_this: *mut ::core::ffi::c_void,
            __nc_arg_0_17: <crate::NcStatus as crate::ComValue>::AbiRepr,
            __nc_arg_1_0_offset: ::core::primitive::u64,
            __nc_arg_1_0_len: ::core::primitive::u64,
            __nc_arg_1_0_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
        ) -> crate::NcStatus {
            let __nc_this = unsafe { ::core::ptr::NonNull::new_unchecked(__nc_this) };
            let __nc_arg_0_17 = match unsafe {
                crate::decode_inline::<crate::NcStatus>(&__nc_arg_0_17)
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
            let __nc_result = <__NcImplementation as ISerializer>::fail(
                __nc_dispatch_value,
                __nc_arg_0_17,
                __nc_arg_1_0,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
        /// Commits a complete document; repeated finish and further writes fail.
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
        unsafe extern "C" fn finish_thunk(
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
            let __nc_result = <__NcImplementation as ISerializer>::finish(
                __nc_dispatch_value,
            );
            match __nc_result {
                ::core::result::Result::Ok(()) => crate::NC_OK,
                ::core::result::Result::Err(__nc_status) => __nc_status.normalize_error(),
            }
        }
    }
};
