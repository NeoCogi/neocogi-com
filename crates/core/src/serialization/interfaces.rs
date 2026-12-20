// Generated from core/schemas/neocogi/com/serialization/formats.ncidl.
// Regenerate: NC_UPDATE_PERSISTENCE_BINDINGS=1 cargo test -p neocogi-idl serialization_bindings_match_idl

const _: () = ::core::assert!(
    ::core::matches!(crate ::ComResult:: < (), crate ::NcStatus > ::__NC_IDL_TEMPLATE,
    b"enum ComResult < T, E > { Ok (T), Err (E), }"),
    "IDL binding mismatch for supplied template ComResult",
);
/// Stable logical identity of this generated contract module.
pub const MODULE_ID: crate::NcGuid = crate::NcGuid::from_fields(
    3124728653u32,
    64204u16,
    23363u16,
    [130u8, 201u8, 97u8, 37u8, 55u8, 221u8, 57u8, 31u8],
);
/// Transitive canonical ABI fingerprint of this generated module.
pub const ABI_FINGERPRINT: [::core::primitive::u8; 32] = [
    120u8, 123u8, 0u8, 179u8, 98u8, 62u8, 234u8, 193u8, 117u8, 222u8, 209u8, 238u8, 68u8,
    79u8, 206u8, 58u8, 4u8, 130u8, 238u8, 22u8, 186u8, 41u8, 225u8, 171u8, 33u8, 10u8,
    85u8, 190u8, 177u8, 135u8, 115u8, 138u8,
];
/// Exact dotted module name derived from the normalized IDL path.
pub const MODULE_NAME: &::core::primitive::str = "neocogi.com.serialization";
#[derive(
    ::core::clone::Clone,
    ::core::marker::Copy,
    ::core::fmt::Debug,
    ::core::cmp::PartialEq
)]
/// Copied status, source coordinates and UTF-8 lengths for one failed operation.
/// IDL source: `neocogi/com/serialization/formats.ncidl:127:8` (module `neocogi.com.serialization`).
#[repr(C)]
pub struct DiagnosticInfo {
    /// Original failed operation's status, independent of the metadata call.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:129:5` (module `neocogi.com.serialization`).
    pub status: crate::NcStatus,
    /// Zero-based byte cursor/offset, or u64::MAX when unavailable.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:131:5` (module `neocogi.com.serialization`).
    pub byte_offset: ::core::primitive::u64,
    /// One-based source line, or zero when unavailable.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:133:5` (module `neocogi.com.serialization`).
    pub line: ::core::primitive::u32,
    /// One-based source column, or zero when unavailable.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:135:5` (module `neocogi.com.serialization`).
    pub column: ::core::primitive::u32,
    /// Diagnostic message's UTF-8 byte length.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:137:5` (module `neocogi.com.serialization`).
    pub message_len: ::core::primitive::u64,
    /// Logical field/index path's UTF-8 byte length.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:139:5` (module `neocogi.com.serialization`).
    pub path_len: ::core::primitive::u64,
}
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_budget, identity as __nc_wire, identity as __nc_raw_record,
        identity as __nc_cost, identity as __nc_layout_valid, identity as __nc_field_0,
        identity as __nc_wire_field_0, identity as __nc_storage_field_0,
        identity as __nc_field_1, identity as __nc_wire_field_1,
        identity as __nc_storage_field_1, identity as __nc_field_2,
        identity as __nc_wire_field_2, identity as __nc_storage_field_2,
        identity as __nc_field_3, identity as __nc_wire_field_3,
        identity as __nc_storage_field_3, identity as __nc_field_4,
        identity as __nc_wire_field_4, identity as __nc_storage_field_4,
        identity as __nc_field_5, identity as __nc_wire_field_5,
        identity as __nc_storage_field_5,
    };
    #[doc(hidden)]
    #[repr(C)]
    #[derive(::core::clone::Clone, ::core::marker::Copy)]
    /// Raw fields for one structural value alternative.
    pub struct __NcAbiRepr {
        /// Recursively checked raw field; never an application reference.
        pub status: <crate::NcStatus as crate::ComValue>::AbiRepr,
        /// Recursively checked raw field; never an application reference.
        pub byte_offset: <::core::primitive::u64 as crate::ComValue>::AbiRepr,
        /// Recursively checked raw field; never an application reference.
        pub line: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        /// Recursively checked raw field; never an application reference.
        pub column: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        /// Recursively checked raw field; never an application reference.
        pub message_len: <::core::primitive::u64 as crate::ComValue>::AbiRepr,
        /// Recursively checked raw field; never an application reference.
        pub path_len: <::core::primitive::u64 as crate::ComValue>::AbiRepr,
    }
    const _: () = {
        const fn __nc_require_inline<__NcInline: crate::ComInlineValue>() {
            ::core::assert!(
                < __NcInline as crate ::ComValue > ::INLINE,
                "a copied ABI field needs an allocation-free inline codec"
            );
        }
        const fn __nc_inline_fields() {
            __nc_require_inline::<crate::NcStatus>();
            __nc_require_inline::<::core::primitive::u64>();
            __nc_require_inline::<::core::primitive::u32>();
            __nc_require_inline::<::core::primitive::u32>();
            __nc_require_inline::<::core::primitive::u64>();
            __nc_require_inline::<::core::primitive::u64>();
        }
        __nc_inline_fields();
    };
    unsafe impl crate::ComValue for DiagnosticInfo {
        const BORROW_MATCHED_ABI_REPR: ::core::primitive::bool = {
            let mut __nc_layout_valid = true;
            __nc_layout_valid = __nc_layout_valid
                && (<crate::NcStatus as crate::ComValue>::BORROW_MATCHED_ABI_REPR
                    || <crate::NcStatus as crate::ComValue>::BORROW_ABI_REPR);
            __nc_layout_valid = __nc_layout_valid
                && (<::core::primitive::u64 as crate::ComValue>::BORROW_MATCHED_ABI_REPR
                    || <::core::primitive::u64 as crate::ComValue>::BORROW_ABI_REPR);
            __nc_layout_valid = __nc_layout_valid
                && (<::core::primitive::u32 as crate::ComValue>::BORROW_MATCHED_ABI_REPR
                    || <::core::primitive::u32 as crate::ComValue>::BORROW_ABI_REPR);
            __nc_layout_valid = __nc_layout_valid
                && (<::core::primitive::u32 as crate::ComValue>::BORROW_MATCHED_ABI_REPR
                    || <::core::primitive::u32 as crate::ComValue>::BORROW_ABI_REPR);
            __nc_layout_valid = __nc_layout_valid
                && (<::core::primitive::u64 as crate::ComValue>::BORROW_MATCHED_ABI_REPR
                    || <::core::primitive::u64 as crate::ComValue>::BORROW_ABI_REPR);
            __nc_layout_valid = __nc_layout_valid
                && (<::core::primitive::u64 as crate::ComValue>::BORROW_MATCHED_ABI_REPR
                    || <::core::primitive::u64 as crate::ComValue>::BORROW_ABI_REPR);
            __nc_layout_valid = __nc_layout_valid
                && ::core::mem::size_of::<Self>()
                    == ::core::mem::size_of::<<Self as crate::ComValue>::AbiRepr>();
            __nc_layout_valid = __nc_layout_valid
                && ::core::mem::align_of::<Self>()
                    == ::core::mem::align_of::<<Self as crate::ComValue>::AbiRepr>();
            __nc_layout_valid = __nc_layout_valid
                && ::core::mem::offset_of!(Self, status)
                    == ::core::mem::offset_of!(
                        < Self as crate ::ComValue > ::AbiRepr, status
                    );
            __nc_layout_valid = __nc_layout_valid
                && ::core::mem::offset_of!(Self, byte_offset)
                    == ::core::mem::offset_of!(
                        < Self as crate ::ComValue > ::AbiRepr, byte_offset
                    );
            __nc_layout_valid = __nc_layout_valid
                && ::core::mem::offset_of!(Self, line)
                    == ::core::mem::offset_of!(
                        < Self as crate ::ComValue > ::AbiRepr, line
                    );
            __nc_layout_valid = __nc_layout_valid
                && ::core::mem::offset_of!(Self, column)
                    == ::core::mem::offset_of!(
                        < Self as crate ::ComValue > ::AbiRepr, column
                    );
            __nc_layout_valid = __nc_layout_valid
                && ::core::mem::offset_of!(Self, message_len)
                    == ::core::mem::offset_of!(
                        < Self as crate ::ComValue > ::AbiRepr, message_len
                    );
            __nc_layout_valid = __nc_layout_valid
                && ::core::mem::offset_of!(Self, path_len)
                    == ::core::mem::offset_of!(
                        < Self as crate ::ComValue > ::AbiRepr, path_len
                    );
            __nc_layout_valid
        };
        const BORROW_ABI_REPR: ::core::primitive::bool = {
            let mut __nc_layout_valid = <Self as crate::ComValue>::BORROW_MATCHED_ABI_REPR;
            __nc_layout_valid = __nc_layout_valid
                && <crate::NcStatus as crate::ComValue>::BORROW_ABI_REPR;
            __nc_layout_valid = __nc_layout_valid
                && <::core::primitive::u64 as crate::ComValue>::BORROW_ABI_REPR;
            __nc_layout_valid = __nc_layout_valid
                && <::core::primitive::u32 as crate::ComValue>::BORROW_ABI_REPR;
            __nc_layout_valid = __nc_layout_valid
                && <::core::primitive::u32 as crate::ComValue>::BORROW_ABI_REPR;
            __nc_layout_valid = __nc_layout_valid
                && <::core::primitive::u64 as crate::ComValue>::BORROW_ABI_REPR;
            __nc_layout_valid = __nc_layout_valid
                && <::core::primitive::u64 as crate::ComValue>::BORROW_ABI_REPR;
            __nc_layout_valid
        };
        const FIXED_COST: ::core::option::Option<crate::ValueCost> = crate::ValueCost::aggregate(
            &[
                <crate::NcStatus as crate::ComValue>::FIXED_COST,
                <::core::primitive::u64 as crate::ComValue>::FIXED_COST,
                <::core::primitive::u32 as crate::ComValue>::FIXED_COST,
                <::core::primitive::u32 as crate::ComValue>::FIXED_COST,
                <::core::primitive::u64 as crate::ComValue>::FIXED_COST,
                <::core::primitive::u64 as crate::ComValue>::FIXED_COST,
            ],
        );
        const INLINE: ::core::primitive::bool = true;
        const INFALLIBLE_INLINE: ::core::primitive::bool = {
            let mut __nc_layout_valid = true;
            __nc_layout_valid = __nc_layout_valid
                && <crate::NcStatus as crate::ComValue>::INFALLIBLE_INLINE;
            __nc_layout_valid = __nc_layout_valid
                && <::core::primitive::u64 as crate::ComValue>::INFALLIBLE_INLINE;
            __nc_layout_valid = __nc_layout_valid
                && <::core::primitive::u32 as crate::ComValue>::INFALLIBLE_INLINE;
            __nc_layout_valid = __nc_layout_valid
                && <::core::primitive::u32 as crate::ComValue>::INFALLIBLE_INLINE;
            __nc_layout_valid = __nc_layout_valid
                && <::core::primitive::u64 as crate::ComValue>::INFALLIBLE_INLINE;
            __nc_layout_valid = __nc_layout_valid
                && <::core::primitive::u64 as crate::ComValue>::INFALLIBLE_INLINE;
            __nc_layout_valid
        };
        type AbiRepr = __NcAbiRepr;
        type KeepAlive = ();
        /// Retains the storage required by every recursively converted child.
        /// A bounded traversal shares accounting across all active fields.
        #[inline(never)]
        fn encode_value(
            &self,
            __nc_budget: &mut crate::ValueBudget,
        ) -> ::core::result::Result<
            (<Self as crate::ComValue>::AbiRepr, <Self as crate::ComValue>::KeepAlive),
            crate::NcStatus,
        > {
            match <Self as crate::ComValue>::FIXED_COST {
                ::core::option::Option::Some(__nc_cost) => {
                    __nc_budget.fixed(__nc_cost)?;
                    unsafe { <Self as crate::ComValue>::encode_prechecked(self) }
                }
                ::core::option::Option::None => {
                    match *self {
                        Self {
                            status: __nc_field_0,
                            byte_offset: __nc_field_1,
                            line: __nc_field_2,
                            column: __nc_field_3,
                            message_len: __nc_field_4,
                            path_len: __nc_field_5,
                        } => {
                            const __NC_CASE_COST: ::core::option::Option<
                                crate::ValueCost,
                            > = crate::ValueCost::known_fields(
                                &[
                                    <crate::NcStatus as crate::ComValue>::FIXED_COST,
                                    <::core::primitive::u64 as crate::ComValue>::FIXED_COST,
                                    <::core::primitive::u32 as crate::ComValue>::FIXED_COST,
                                    <::core::primitive::u32 as crate::ComValue>::FIXED_COST,
                                    <::core::primitive::u64 as crate::ComValue>::FIXED_COST,
                                    <::core::primitive::u64 as crate::ComValue>::FIXED_COST,
                                ],
                            );
                            __nc_budget
                                .aggregate(
                                    __NC_CASE_COST.ok_or(crate::NC_E_OUT_OF_RANGE)?,
                                    |__nc_budget| {
                                        let (__nc_wire_field_0, __nc_storage_field_0) = match <crate::NcStatus as crate::ComValue>::FIXED_COST {
                                            ::core::option::Option::Some(_) => {
                                                unsafe {
                                                    <crate::NcStatus as crate::ComValue>::encode_prechecked(
                                                        &__nc_field_0,
                                                    )
                                                }
                                            }
                                            ::core::option::Option::None => {
                                                <crate::NcStatus as crate::ComValue>::encode_value(
                                                    &__nc_field_0,
                                                    __nc_budget,
                                                )
                                            }
                                        }?;
                                        let (__nc_wire_field_1, __nc_storage_field_1) = match <::core::primitive::u64 as crate::ComValue>::FIXED_COST {
                                            ::core::option::Option::Some(_) => {
                                                unsafe {
                                                    <::core::primitive::u64 as crate::ComValue>::encode_prechecked(
                                                        &__nc_field_1,
                                                    )
                                                }
                                            }
                                            ::core::option::Option::None => {
                                                <::core::primitive::u64 as crate::ComValue>::encode_value(
                                                    &__nc_field_1,
                                                    __nc_budget,
                                                )
                                            }
                                        }?;
                                        let (__nc_wire_field_2, __nc_storage_field_2) = match <::core::primitive::u32 as crate::ComValue>::FIXED_COST {
                                            ::core::option::Option::Some(_) => {
                                                unsafe {
                                                    <::core::primitive::u32 as crate::ComValue>::encode_prechecked(
                                                        &__nc_field_2,
                                                    )
                                                }
                                            }
                                            ::core::option::Option::None => {
                                                <::core::primitive::u32 as crate::ComValue>::encode_value(
                                                    &__nc_field_2,
                                                    __nc_budget,
                                                )
                                            }
                                        }?;
                                        let (__nc_wire_field_3, __nc_storage_field_3) = match <::core::primitive::u32 as crate::ComValue>::FIXED_COST {
                                            ::core::option::Option::Some(_) => {
                                                unsafe {
                                                    <::core::primitive::u32 as crate::ComValue>::encode_prechecked(
                                                        &__nc_field_3,
                                                    )
                                                }
                                            }
                                            ::core::option::Option::None => {
                                                <::core::primitive::u32 as crate::ComValue>::encode_value(
                                                    &__nc_field_3,
                                                    __nc_budget,
                                                )
                                            }
                                        }?;
                                        let (__nc_wire_field_4, __nc_storage_field_4) = match <::core::primitive::u64 as crate::ComValue>::FIXED_COST {
                                            ::core::option::Option::Some(_) => {
                                                unsafe {
                                                    <::core::primitive::u64 as crate::ComValue>::encode_prechecked(
                                                        &__nc_field_4,
                                                    )
                                                }
                                            }
                                            ::core::option::Option::None => {
                                                <::core::primitive::u64 as crate::ComValue>::encode_value(
                                                    &__nc_field_4,
                                                    __nc_budget,
                                                )
                                            }
                                        }?;
                                        let (__nc_wire_field_5, __nc_storage_field_5) = match <::core::primitive::u64 as crate::ComValue>::FIXED_COST {
                                            ::core::option::Option::Some(_) => {
                                                unsafe {
                                                    <::core::primitive::u64 as crate::ComValue>::encode_prechecked(
                                                        &__nc_field_5,
                                                    )
                                                }
                                            }
                                            ::core::option::Option::None => {
                                                <::core::primitive::u64 as crate::ComValue>::encode_value(
                                                    &__nc_field_5,
                                                    __nc_budget,
                                                )
                                            }
                                        }?;
                                        ::core::result::Result::Ok((
                                            __NcAbiRepr {
                                                status: __nc_wire_field_0,
                                                byte_offset: __nc_wire_field_1,
                                                line: __nc_wire_field_2,
                                                column: __nc_wire_field_3,
                                                message_len: __nc_wire_field_4,
                                                path_len: __nc_wire_field_5,
                                            },
                                            (),
                                        ))
                                    },
                                )
                        }
                    }
                }
            }
        }
        /// Selects the valid alternative before decoding any application field.
        /// A bounded traversal charges only the active fields.
        #[inline(never)]
        unsafe fn decode_value(
            __nc_wire: &<Self as crate::ComValue>::AbiRepr,
            __nc_budget: &mut crate::ValueBudget,
        ) -> ::core::result::Result<Self, crate::NcStatus> {
            match <Self as crate::ComValue>::FIXED_COST {
                ::core::option::Option::Some(__nc_cost) => {
                    __nc_budget.fixed(__nc_cost)?;
                    unsafe { <Self as crate::ComValue>::decode_prechecked(__nc_wire) }
                }
                ::core::option::Option::None => {
                    const __NC_CASE_COST: ::core::option::Option<crate::ValueCost> = crate::ValueCost::known_fields(
                        &[
                            <crate::NcStatus as crate::ComValue>::FIXED_COST,
                            <::core::primitive::u64 as crate::ComValue>::FIXED_COST,
                            <::core::primitive::u32 as crate::ComValue>::FIXED_COST,
                            <::core::primitive::u32 as crate::ComValue>::FIXED_COST,
                            <::core::primitive::u64 as crate::ComValue>::FIXED_COST,
                            <::core::primitive::u64 as crate::ComValue>::FIXED_COST,
                        ],
                    );
                    __nc_budget
                        .aggregate(
                            __NC_CASE_COST.ok_or(crate::NC_E_OUT_OF_RANGE)?,
                            |__nc_budget| {
                                let __nc_raw_record = __nc_wire;
                                ::core::result::Result::Ok(Self {
                                    status: match <crate::NcStatus as crate::ComValue>::FIXED_COST {
                                        ::core::option::Option::Some(_) => {
                                            unsafe {
                                                <crate::NcStatus as crate::ComValue>::decode_prechecked(
                                                    &__nc_raw_record.status,
                                                )
                                            }
                                        }
                                        ::core::option::Option::None => {
                                            unsafe {
                                                <crate::NcStatus as crate::ComValue>::decode_value(
                                                    &__nc_raw_record.status,
                                                    __nc_budget,
                                                )
                                            }
                                        }
                                    }?,
                                    byte_offset: match <::core::primitive::u64 as crate::ComValue>::FIXED_COST {
                                        ::core::option::Option::Some(_) => {
                                            unsafe {
                                                <::core::primitive::u64 as crate::ComValue>::decode_prechecked(
                                                    &__nc_raw_record.byte_offset,
                                                )
                                            }
                                        }
                                        ::core::option::Option::None => {
                                            unsafe {
                                                <::core::primitive::u64 as crate::ComValue>::decode_value(
                                                    &__nc_raw_record.byte_offset,
                                                    __nc_budget,
                                                )
                                            }
                                        }
                                    }?,
                                    line: match <::core::primitive::u32 as crate::ComValue>::FIXED_COST {
                                        ::core::option::Option::Some(_) => {
                                            unsafe {
                                                <::core::primitive::u32 as crate::ComValue>::decode_prechecked(
                                                    &__nc_raw_record.line,
                                                )
                                            }
                                        }
                                        ::core::option::Option::None => {
                                            unsafe {
                                                <::core::primitive::u32 as crate::ComValue>::decode_value(
                                                    &__nc_raw_record.line,
                                                    __nc_budget,
                                                )
                                            }
                                        }
                                    }?,
                                    column: match <::core::primitive::u32 as crate::ComValue>::FIXED_COST {
                                        ::core::option::Option::Some(_) => {
                                            unsafe {
                                                <::core::primitive::u32 as crate::ComValue>::decode_prechecked(
                                                    &__nc_raw_record.column,
                                                )
                                            }
                                        }
                                        ::core::option::Option::None => {
                                            unsafe {
                                                <::core::primitive::u32 as crate::ComValue>::decode_value(
                                                    &__nc_raw_record.column,
                                                    __nc_budget,
                                                )
                                            }
                                        }
                                    }?,
                                    message_len: match <::core::primitive::u64 as crate::ComValue>::FIXED_COST {
                                        ::core::option::Option::Some(_) => {
                                            unsafe {
                                                <::core::primitive::u64 as crate::ComValue>::decode_prechecked(
                                                    &__nc_raw_record.message_len,
                                                )
                                            }
                                        }
                                        ::core::option::Option::None => {
                                            unsafe {
                                                <::core::primitive::u64 as crate::ComValue>::decode_value(
                                                    &__nc_raw_record.message_len,
                                                    __nc_budget,
                                                )
                                            }
                                        }
                                    }?,
                                    path_len: match <::core::primitive::u64 as crate::ComValue>::FIXED_COST {
                                        ::core::option::Option::Some(_) => {
                                            unsafe {
                                                <::core::primitive::u64 as crate::ComValue>::decode_prechecked(
                                                    &__nc_raw_record.path_len,
                                                )
                                            }
                                        }
                                        ::core::option::Option::None => {
                                            unsafe {
                                                <::core::primitive::u64 as crate::ComValue>::decode_value(
                                                    &__nc_raw_record.path_len,
                                                    __nc_budget,
                                                )
                                            }
                                        }
                                    }?,
                                })
                            },
                        )
                }
            }
        }
        /// Converts inline or exactly accounted fields with the same validators.
        #[inline]
        unsafe fn encode_prechecked(
            &self,
        ) -> ::core::result::Result<
            (<Self as crate::ComValue>::AbiRepr, <Self as crate::ComValue>::KeepAlive),
            crate::NcStatus,
        > {
            if <Self as crate::ComValue>::BORROW_ABI_REPR {
                let __nc_wire = unsafe {
                    ::core::ptr::from_ref(self)
                        .cast::<<Self as crate::ComValue>::AbiRepr>()
                        .read()
                };
                return ::core::result::Result::Ok((__nc_wire, ()));
            }
            match *self {
                Self {
                    status: __nc_field_0,
                    byte_offset: __nc_field_1,
                    line: __nc_field_2,
                    column: __nc_field_3,
                    message_len: __nc_field_4,
                    path_len: __nc_field_5,
                } => {
                    let (__nc_wire_field_0, __nc_storage_field_0) = unsafe {
                        <crate::NcStatus as crate::ComValue>::encode_prechecked(
                            &__nc_field_0,
                        )
                    }?;
                    let (__nc_wire_field_1, __nc_storage_field_1) = unsafe {
                        <::core::primitive::u64 as crate::ComValue>::encode_prechecked(
                            &__nc_field_1,
                        )
                    }?;
                    let (__nc_wire_field_2, __nc_storage_field_2) = unsafe {
                        <::core::primitive::u32 as crate::ComValue>::encode_prechecked(
                            &__nc_field_2,
                        )
                    }?;
                    let (__nc_wire_field_3, __nc_storage_field_3) = unsafe {
                        <::core::primitive::u32 as crate::ComValue>::encode_prechecked(
                            &__nc_field_3,
                        )
                    }?;
                    let (__nc_wire_field_4, __nc_storage_field_4) = unsafe {
                        <::core::primitive::u64 as crate::ComValue>::encode_prechecked(
                            &__nc_field_4,
                        )
                    }?;
                    let (__nc_wire_field_5, __nc_storage_field_5) = unsafe {
                        <::core::primitive::u64 as crate::ComValue>::encode_prechecked(
                            &__nc_field_5,
                        )
                    }?;
                    ::core::result::Result::Ok((
                        __NcAbiRepr {
                            status: __nc_wire_field_0,
                            byte_offset: __nc_wire_field_1,
                            line: __nc_wire_field_2,
                            column: __nc_wire_field_3,
                            message_len: __nc_wire_field_4,
                            path_len: __nc_wire_field_5,
                        },
                        (),
                    ))
                }
            }
        }
        /// Checks tags and selected fields for inline or exactly accounted conversions.
        #[inline]
        unsafe fn decode_prechecked(
            __nc_wire: &<Self as crate::ComValue>::AbiRepr,
        ) -> ::core::result::Result<Self, crate::NcStatus> {
            if <Self as crate::ComValue>::BORROW_ABI_REPR {
                return ::core::result::Result::Ok(unsafe {
                    ::core::ptr::from_ref(__nc_wire).cast::<Self>().read()
                });
            }
            let __nc_raw_record = __nc_wire;
            ::core::result::Result::Ok(Self {
                status: unsafe {
                    <crate::NcStatus as crate::ComValue>::decode_prechecked(
                        &__nc_raw_record.status,
                    )
                }?,
                byte_offset: unsafe {
                    <::core::primitive::u64 as crate::ComValue>::decode_prechecked(
                        &__nc_raw_record.byte_offset,
                    )
                }?,
                line: unsafe {
                    <::core::primitive::u32 as crate::ComValue>::decode_prechecked(
                        &__nc_raw_record.line,
                    )
                }?,
                column: unsafe {
                    <::core::primitive::u32 as crate::ComValue>::decode_prechecked(
                        &__nc_raw_record.column,
                    )
                }?,
                message_len: unsafe {
                    <::core::primitive::u64 as crate::ComValue>::decode_prechecked(
                        &__nc_raw_record.message_len,
                    )
                }?,
                path_len: unsafe {
                    <::core::primitive::u64 as crate::ComValue>::decode_prechecked(
                        &__nc_raw_record.path_len,
                    )
                }?,
            })
        }
    }
    impl crate::ComValueType for DiagnosticInfo {
        const VALUE_SIGNATURE: crate::NcAbiDigest = crate::NcAbiDigest::from_static(
            b"?\x9E\x0E\x0Ed$\xE7\xAA\xD5\xE3,\xB3\xD2\x8D\xCF\x98\0HY@[3\xFC\x87\xF0\x97`\xB1FUE\x99",
        );
    }
    unsafe impl crate::ComInlineValue for DiagnosticInfo {
        /// Checks an inline output element in place, visiting only active fields.
        unsafe fn validate_prechecked(
            __nc_wire: &<Self as crate::ComValue>::AbiRepr,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_raw_record = __nc_wire;
            if !<crate::NcStatus as crate::ComValue>::BORROW_ABI_REPR {
                unsafe {
                    <crate::NcStatus as crate::ComInlineValue>::validate_prechecked(
                        &__nc_raw_record.status,
                    )
                }?;
            }
            if !<::core::primitive::u64 as crate::ComValue>::BORROW_ABI_REPR {
                unsafe {
                    <::core::primitive::u64 as crate::ComInlineValue>::validate_prechecked(
                        &__nc_raw_record.byte_offset,
                    )
                }?;
            }
            if !<::core::primitive::u32 as crate::ComValue>::BORROW_ABI_REPR {
                unsafe {
                    <::core::primitive::u32 as crate::ComInlineValue>::validate_prechecked(
                        &__nc_raw_record.line,
                    )
                }?;
            }
            if !<::core::primitive::u32 as crate::ComValue>::BORROW_ABI_REPR {
                unsafe {
                    <::core::primitive::u32 as crate::ComInlineValue>::validate_prechecked(
                        &__nc_raw_record.column,
                    )
                }?;
            }
            if !<::core::primitive::u64 as crate::ComValue>::BORROW_ABI_REPR {
                unsafe {
                    <::core::primitive::u64 as crate::ComInlineValue>::validate_prechecked(
                        &__nc_raw_record.message_len,
                    )
                }?;
            }
            if !<::core::primitive::u64 as crate::ComValue>::BORROW_ABI_REPR {
                unsafe {
                    <::core::primitive::u64 as crate::ComInlineValue>::validate_prechecked(
                        &__nc_raw_record.path_len,
                    )
                }?;
            }
            ::core::result::Result::Ok(())
        }
    }
};
unsafe impl crate::AbiType for DiagnosticInfo {
    const ABI_TYPE: crate::NcAbiType = crate::NcAbiType::Aggregate(
        <Self as crate::ComValueType>::VALUE_SIGNATURE,
    );
}
unsafe impl crate::AbiPlainValue for DiagnosticInfo {}
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_reader, identity as __nc_fields, identity as __nc_value,
        identity as __nc_field,
    };
    impl crate::ComDeserialize for DiagnosticInfo {
        /// Acquires this value's declared fields through the selected COM format.
        fn com_deserialize(
            __nc_reader: &mut crate::serialization::Deserializer<'_>,
        ) -> ::core::result::Result<Self, crate::NcStatus> {
            __nc_reader
                .record(
                    6usize,
                    |__nc_fields| ::core::result::Result::Ok(Self {
                        status: __nc_fields
                            .read_field("status")?
                            .ok_or_else(|| __nc_fields.error("missing field"))?,
                        byte_offset: __nc_fields
                            .read_field("byte_offset")?
                            .ok_or_else(|| __nc_fields.error("missing field"))?,
                        line: __nc_fields
                            .read_field("line")?
                            .ok_or_else(|| __nc_fields.error("missing field"))?,
                        column: __nc_fields
                            .read_field("column")?
                            .ok_or_else(|| __nc_fields.error("missing field"))?,
                        message_len: __nc_fields
                            .read_field("message_len")?
                            .ok_or_else(|| __nc_fields.error("missing field"))?,
                        path_len: __nc_fields
                            .read_field("path_len")?
                            .ok_or_else(|| __nc_fields.error("missing field"))?,
                    }),
                )
        }
    }
};
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::identity as __nc_serializer;
    impl crate::ComSerialize for DiagnosticInfo {
        /// Emits the declared persistent members without native memory layout.
        fn com_serialize(
            &self,
            __nc_serializer: &mut crate::serialization::Serializer<'_>,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            __nc_serializer
                .record(
                    6usize,
                    |__nc_serializer| {
                        __nc_serializer.write_field("status", &self.status)?;
                        __nc_serializer.write_field("byte_offset", &self.byte_offset)?;
                        __nc_serializer.write_field("line", &self.line)?;
                        __nc_serializer.write_field("column", &self.column)?;
                        __nc_serializer.write_field("message_len", &self.message_len)?;
                        __nc_serializer.write_field("path_len", &self.path_len)?;
                        ::core::result::Result::Ok(())
                    },
                )?;
            ::core::result::Result::Ok(())
        }
    }
};
impl DiagnosticInfo {
    #[doc(hidden)]
    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [
        40u8, 81u8, 100u8, 33u8, 53u8, 20u8, 237u8, 238u8, 95u8, 242u8, 0u8, 203u8,
        118u8, 244u8, 50u8, 172u8, 255u8, 34u8, 250u8, 220u8, 199u8, 117u8, 148u8, 155u8,
        112u8, 20u8, 237u8, 169u8, 20u8, 117u8, 43u8, 125u8,
    ];
}
const _: () = {
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::bool as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u8 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u16 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u32 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u64 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::i8 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::i16 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::i32 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::i64 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::f32 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::f64 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u32 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u8 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < ::core::primitive::u32 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::bool as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u32 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < ::core::primitive::u32 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u8 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < ::core::primitive::bool as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u32 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u32 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u32 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < ::core::primitive::u8 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < ::core::primitive::bool as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < ::core::primitive::bool as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < crate ::NcStatus as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < ::core::primitive::u8 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
/// A mutable typed source; each value scope constructs one caller-owned value.
/// IDL source: `neocogi/com/serialization/formats.ncidl:49:11` (module `neocogi.com.serialization`).
pub trait IDeserializer {
    /// Opens one typed value, charging nesting and construction limits.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:51:8` (module `neocogi.com.serialization`).
    fn enter_value(&mut self) -> crate::ComResult<(), crate::NcStatus>;
    /// Validates complete consumption, including the children of a selected container.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:53:8` (module `neocogi.com.serialization`).
    fn leave_value(&mut self) -> crate::ComResult<(), crate::NcStatus>;
    /// Reads a unit value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:55:8` (module `neocogi.com.serialization`).
    fn deserialize_unit(&mut self) -> crate::ComResult<(), crate::NcStatus>;
    /// Acquires one validated bool value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:57:8` (module `neocogi.com.serialization`).
    fn deserialize_bool(
        &mut self,
    ) -> crate::ComResult<::core::primitive::bool, crate::NcStatus>;
    /// Acquires one validated u8 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:59:8` (module `neocogi.com.serialization`).
    fn deserialize_u8(
        &mut self,
    ) -> crate::ComResult<::core::primitive::u8, crate::NcStatus>;
    /// Acquires one validated u16 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:61:8` (module `neocogi.com.serialization`).
    fn deserialize_u16(
        &mut self,
    ) -> crate::ComResult<::core::primitive::u16, crate::NcStatus>;
    /// Acquires one validated u32 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:63:8` (module `neocogi.com.serialization`).
    fn deserialize_u32(
        &mut self,
    ) -> crate::ComResult<::core::primitive::u32, crate::NcStatus>;
    /// Acquires one validated u64 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:65:8` (module `neocogi.com.serialization`).
    fn deserialize_u64(
        &mut self,
    ) -> crate::ComResult<::core::primitive::u64, crate::NcStatus>;
    /// Acquires one validated i8 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:67:8` (module `neocogi.com.serialization`).
    fn deserialize_i8(
        &mut self,
    ) -> crate::ComResult<::core::primitive::i8, crate::NcStatus>;
    /// Acquires one validated i16 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:69:8` (module `neocogi.com.serialization`).
    fn deserialize_i16(
        &mut self,
    ) -> crate::ComResult<::core::primitive::i16, crate::NcStatus>;
    /// Acquires one validated i32 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:71:8` (module `neocogi.com.serialization`).
    fn deserialize_i32(
        &mut self,
    ) -> crate::ComResult<::core::primitive::i32, crate::NcStatus>;
    /// Acquires one validated i64 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:73:8` (module `neocogi.com.serialization`).
    fn deserialize_i64(
        &mut self,
    ) -> crate::ComResult<::core::primitive::i64, crate::NcStatus>;
    /// Acquires one validated f32 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:75:8` (module `neocogi.com.serialization`).
    fn deserialize_f32(
        &mut self,
    ) -> crate::ComResult<::core::primitive::f32, crate::NcStatus>;
    /// Acquires one validated f64 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:77:8` (module `neocogi.com.serialization`).
    fn deserialize_f64(
        &mut self,
    ) -> crate::ComResult<::core::primitive::f64, crate::NcStatus>;
    /// Admits a complete UTF-8 string and reports its byte length before allocation.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:79:8` (module `neocogi.com.serialization`).
    fn string_len(
        &mut self,
    ) -> crate::ComResult<::core::primitive::u32, crate::NcStatus>;
    /// Copies exactly the admitted string into fresh caller-owned output.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:81:8` (module `neocogi.com.serialization`).
    fn copy_string(
        &mut self,
        output: crate::NcOutputWriter<'_, ::core::primitive::u8>,
    ) -> crate::ComResult<::core::primitive::u32, crate::NcStatus>;
    /// Reads optional presence; a present child follows within this value scope.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:83:8` (module `neocogi.com.serialization`).
    fn read_option(
        &mut self,
    ) -> crate::ComResult<::core::primitive::bool, crate::NcStatus>;
    /// Opens a record and rejects more than maximum fields.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:85:8` (module `neocogi.com.serialization`).
    fn read_record(
        &mut self,
        maximum: ::core::primitive::u32,
    ) -> crate::ComResult<::core::primitive::u32, crate::NcStatus>;
    /// Selects a named field in schema order; false means genuinely absent.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:87:8` (module `neocogi.com.serialization`).
    fn field(
        &mut self,
        name: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
    ) -> crate::ComResult<::core::primitive::bool, crate::NcStatus>;
    /// Opens an ordered collection and reports its bounded element count.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:89:8` (module `neocogi.com.serialization`).
    fn read_sequence(
        &mut self,
    ) -> crate::ComResult<::core::primitive::u32, crate::NcStatus>;
    /// Opens a map and reports its bounded pair count.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:91:8` (module `neocogi.com.serialization`).
    fn read_map(&mut self) -> crate::ComResult<::core::primitive::u32, crate::NcStatus>;
    /// Tests one declared case by ordinal and name. A match selects its declared payload.
    /// A nonmatch leaves the payload unselected.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:94:8` (module `neocogi.com.serialization`).
    fn variant_is(
        &mut self,
        index: ::core::primitive::u32,
        name: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
        has_payload: ::core::primitive::bool,
    ) -> crate::ComResult<::core::primitive::bool, crate::NcStatus>;
    /// Records a failure reported by the typed caller and returns its status.
    /// A failed session returns its first stored status.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:97:8` (module `neocogi.com.serialization`).
    fn fail(
        &mut self,
        status: crate::NcStatus,
        message: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
    ) -> crate::ComResult<(), crate::NcStatus>;
    /// Requires a complete root with no trailing input and closes the session.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:99:8` (module `neocogi.com.serialization`).
    fn finish(&mut self) -> crate::ComResult<(), crate::NcStatus>;
}
///Interface marker for [`IDeserializer`]; handles carry its object/table pair.
pub struct IDeserializerAbi {
    _never: ::core::convert::Infallible,
    _worker_traits: ::core::marker::PhantomData<*mut ()>,
}
unsafe impl<__NcSource: ?Sized> crate::__NcSupportedBy<__NcSource> for IDeserializerAbi {}
#[repr(C)]
///C-compatible vtable for [`IDeserializer`].
pub struct IDeserializerVTable {
    /// Common exact interface identity.
    pub unknown: crate::IUnknownVTable,
    /// Opens one typed value, charging nesting and construction limits.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:51:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::enter_value`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub enter_value: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Validates complete consumption, including the children of a selected container.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:53:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::leave_value`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub leave_value: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Reads a unit value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:55:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_unit`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_unit: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Acquires one validated bool value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:57:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_bool`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `< :: core :: primitive :: bool as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_bool: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            <::core::primitive::bool as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Acquires one validated u8 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:59:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_u8`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `< :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_u8: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            <::core::primitive::u8 as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Acquires one validated u16 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:61:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_u16`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `< :: core :: primitive :: u16 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_u16: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            <::core::primitive::u16 as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Acquires one validated u32 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:63:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_u32`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_u32: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Acquires one validated u64 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:65:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_u64`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `< :: core :: primitive :: u64 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_u64: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            <::core::primitive::u64 as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Acquires one validated i8 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:67:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_i8`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `< :: core :: primitive :: i8 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_i8: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            <::core::primitive::i8 as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Acquires one validated i16 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:69:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_i16`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `< :: core :: primitive :: i16 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_i16: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            <::core::primitive::i16 as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Acquires one validated i32 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:71:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_i32`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `< :: core :: primitive :: i32 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_i32: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            <::core::primitive::i32 as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Acquires one validated i64 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:73:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_i64`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `< :: core :: primitive :: i64 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_i64: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            <::core::primitive::i64 as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Acquires one validated f32 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:75:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_f32`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `< :: core :: primitive :: f32 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_f32: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            <::core::primitive::f32 as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Acquires one validated f64 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:77:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_f64`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `< :: core :: primitive :: f64 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_f64: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            <::core::primitive::f64 as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Admits a complete UTF-8 string and reports its byte length before allocation.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:79:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::string_len`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub string_len: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Copies exactly the admitted string into fresh caller-owned output.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:81:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::copy_string`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `output` uses ABI storage `* mut < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcOutputWriter < '_ , :: core :: primitive :: u8 >`. Supply the offset, capacity and aligned, exclusively writable wire storage. Empty capacity may use a null element pointer. Supply a distinct, aligned writable `written: *mut u64` even for empty storage. Zero the count before any fallible preparation and keep it zero on error. On success delivering outputs the producer must report at most capacity elements and initialize every active field of that prefix with a valid value, including booleans and enum tags. Matched callers can use these elements without rechecking their contents.
    ///
    ///The success payload is `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub copy_string: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_offset: ::core::primitive::u64,
        __nc_arg_0_len: ::core::primitive::u64,
        __nc_arg_0_ptr: *mut <::core::primitive::u8 as crate::ComValue>::AbiRepr,
        __nc_arg_0_written: *mut ::core::primitive::u64,
        __nc_out: *mut crate::ValueResult<
            <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Reads optional presence; a present child follows within this value scope.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:83:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::read_option`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `< :: core :: primitive :: bool as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub read_option: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            <::core::primitive::bool as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Opens a record and rejects more than maximum fields.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:85:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::read_record`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `maximum` uses ABI storage `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u32`. Passed by value.
    ///
    ///The success payload is `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub read_record: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_0: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ValueResult<
            <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Selects a named field in schema order; false means genuinely absent.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:87:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::field`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `name` uses ABI storage `* const < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcCopyFromBufferOffset < '_ , :: core :: primitive :: u8 >`. Supply the offset, length and pointer to aligned storage holding valid wire elements that remain live and immutable for the call. An empty buffer may use a null pointer.
    ///
    ///The success payload is `< :: core :: primitive :: bool as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub field: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_1_offset: ::core::primitive::u64,
        __nc_arg_0_1_len: ::core::primitive::u64,
        __nc_arg_0_1_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ValueResult<
            <::core::primitive::bool as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Opens an ordered collection and reports its bounded element count.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:89:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::read_sequence`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub read_sequence: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Opens a map and reports its bounded pair count.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:91:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::read_map`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub read_map: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Tests one declared case by ordinal and name. A match selects its declared payload.
    /// A nonmatch leaves the payload unselected.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:94:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::variant_is`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `index` uses ABI storage `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u32`. Passed by value.
    ///- `name` uses ABI storage `* const < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcCopyFromBufferOffset < '_ , :: core :: primitive :: u8 >`. Supply the offset, length and pointer to aligned storage holding valid wire elements that remain live and immutable for the call. An empty buffer may use a null pointer.
    ///- `has_payload` uses ABI storage `< :: core :: primitive :: bool as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: bool`. Passed by value.
    ///
    ///The success payload is `< :: core :: primitive :: bool as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub variant_is: unsafe extern "C" fn(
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
    ),
    /// Records a failure reported by the typed caller and returns its status.
    /// A failed session returns its first stored status.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:97:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::fail`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `status` uses ABI storage `< crate :: NcStatus as crate :: ComValue > :: AbiRepr` for `crate :: NcStatus`. Passed by value.
    ///- `message` uses ABI storage `* const < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcCopyFromBufferOffset < '_ , :: core :: primitive :: u8 >`. Supply the offset, length and pointer to aligned storage holding valid wire elements that remain live and immutable for the call. An empty buffer may use a null pointer.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub fail: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_3: <crate::NcStatus as crate::ComValue>::AbiRepr,
        __nc_arg_1_0_offset: ::core::primitive::u64,
        __nc_arg_1_0_len: ::core::primitive::u64,
        __nc_arg_1_0_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Requires a complete root with no trailing input and closes the session.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:99:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::finish`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub finish: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
}
unsafe impl crate::ComInterface for IDeserializerAbi {
    const INTERFACE_ID: crate::NcInterfaceId = crate::NcInterfaceId::new(
        crate::NcGuid {
            data1: 974314803u32,
            data2: 29229u16,
            data3: 22088u16,
            data4: [191u8, 77u8, 115u8, 178u8, 221u8, 193u8, 18u8, 230u8],
        },
        crate::NcAbiDigest::from_static(
            b"\xC4\x85\xD7\xFB\xFFhvz_\r \xEF\x05\x97\"`\xB6?f\xD7\x0B\xBB%\\\xA2\x8Cx\xFD\xACM(\xED",
        ),
    );
    type VTable = IDeserializerVTable;
    const THREADING: crate::NcAbiThreadingMode = crate::NcAbiThreadingMode::LocalOnly;
}
#[repr(transparent)]
///Borrowed Rust method wrapper for [`IDeserializer`].
pub struct IDeserializerWrapper {
    /// Object and method-table pointers borrowed from the caller's live handle.
    __nc_pointer: crate::ComInterfacePointer<IDeserializerAbi>,
}
unsafe impl crate::ComRustInterface for IDeserializerAbi {
    type Wrapper = IDeserializerWrapper;
    const __NC_INTERFACE_CHAIN: &'static [crate::NcInterfaceId] = &Self::INTERFACE_CHAIN;
    fn __nc_wrapper_ref(
        __nc_pointer: &crate::ComInterfacePointer<Self>,
    ) -> &Self::Wrapper {
        unsafe { &*(::core::ptr::from_ref(__nc_pointer) as *const IDeserializerWrapper) }
    }
    fn __nc_wrapper_mut(
        __nc_pointer: &mut crate::ComInterfacePointer<Self>,
    ) -> &mut Self::Wrapper {
        unsafe {
            &mut *(::core::ptr::from_mut(__nc_pointer) as *mut IDeserializerWrapper)
        }
    }
}
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_arg_0, identity as __nc_arg_0_0, identity as __nc_arg_0_1,
        identity as __nc_arg_0_2, identity as __nc_arg_1, identity as __nc_arg_2,
        identity as __nc_arg_0_3, identity as __nc_arg_1_0, identity as __nc_this_0,
        identity as __nc_result_0, identity as __nc_out_0, identity as __nc_ok,
        identity as __nc_error, identity as __nc_ok_0, identity as __nc_error_0,
        identity as __nc_this_1, identity as __nc_result_1, identity as __nc_out_1,
        identity as __nc_ok_1, identity as __nc_error_1, identity as __nc_ok_2,
        identity as __nc_error_2, identity as __nc_this_2, identity as __nc_result_2,
        identity as __nc_out_2, identity as __nc_ok_3, identity as __nc_error_3,
        identity as __nc_ok_4, identity as __nc_error_4, identity as __nc_this_3,
        identity as __nc_result_3, identity as __nc_out_3, identity as __nc_ok_5,
        identity as __nc_error_5, identity as __nc_ok_6, identity as __nc_error_6,
        identity as __nc_this_4, identity as __nc_result_4, identity as __nc_out_4,
        identity as __nc_ok_7, identity as __nc_error_7, identity as __nc_ok_8,
        identity as __nc_error_8, identity as __nc_this_5, identity as __nc_result_5,
        identity as __nc_out_5, identity as __nc_ok_9, identity as __nc_error_9,
        identity as __nc_ok_10, identity as __nc_error_10, identity as __nc_this_6,
        identity as __nc_result_6, identity as __nc_out_6, identity as __nc_ok_11,
        identity as __nc_error_11, identity as __nc_ok_12, identity as __nc_error_12,
        identity as __nc_this_7, identity as __nc_result_7, identity as __nc_out_7,
        identity as __nc_ok_13, identity as __nc_error_13, identity as __nc_ok_14,
        identity as __nc_error_14, identity as __nc_this_8, identity as __nc_result_8,
        identity as __nc_out_8, identity as __nc_ok_15, identity as __nc_error_15,
        identity as __nc_ok_16, identity as __nc_error_16, identity as __nc_this_9,
        identity as __nc_result_9, identity as __nc_out_9, identity as __nc_ok_17,
        identity as __nc_error_17, identity as __nc_ok_18, identity as __nc_error_18,
        identity as __nc_this_10, identity as __nc_result_10, identity as __nc_out_10,
        identity as __nc_ok_19, identity as __nc_error_19, identity as __nc_ok_20,
        identity as __nc_error_20, identity as __nc_this_11, identity as __nc_result_11,
        identity as __nc_out_11, identity as __nc_ok_21, identity as __nc_error_21,
        identity as __nc_ok_22, identity as __nc_error_22, identity as __nc_this_12,
        identity as __nc_result_12, identity as __nc_out_12, identity as __nc_ok_23,
        identity as __nc_error_23, identity as __nc_ok_24, identity as __nc_error_24,
        identity as __nc_this_13, identity as __nc_result_13, identity as __nc_out_13,
        identity as __nc_ok_25, identity as __nc_error_25, identity as __nc_ok_26,
        identity as __nc_error_26, identity as __nc_this_14, identity as __nc_result_14,
        identity as __nc_out_14, identity as __nc_ok_27, identity as __nc_error_27,
        identity as __nc_ok_28, identity as __nc_error_28, identity as __nc_this_15,
        identity as __nc_result_15, identity as __nc_out_15, identity as __nc_ok_29,
        identity as __nc_error_29, identity as __nc_ok_30, identity as __nc_error_30,
        identity as __nc_ok_31, identity as __nc_error_31, identity as __nc_ok_32,
        identity as __nc_error_32, identity as __nc_this_16, identity as __nc_result_16,
        identity as __nc_out_16, identity as __nc_ok_33, identity as __nc_error_33,
        identity as __nc_ok_34, identity as __nc_error_34, identity as __nc_this_17,
        identity as __nc_result_17, identity as __nc_out_17, identity as __nc_ok_35,
        identity as __nc_error_35, identity as __nc_ok_36, identity as __nc_error_36,
        identity as __nc_ok_37, identity as __nc_error_37, identity as __nc_this_18,
        identity as __nc_result_18, identity as __nc_out_18, identity as __nc_ok_38,
        identity as __nc_error_38, identity as __nc_ok_39, identity as __nc_error_39,
        identity as __nc_ok_40, identity as __nc_error_40, identity as __nc_this_19,
        identity as __nc_result_19, identity as __nc_out_19, identity as __nc_ok_41,
        identity as __nc_error_41, identity as __nc_ok_42, identity as __nc_error_42,
        identity as __nc_this_20, identity as __nc_result_20, identity as __nc_out_20,
        identity as __nc_ok_43, identity as __nc_error_43, identity as __nc_ok_44,
        identity as __nc_error_44, identity as __nc_this_21, identity as __nc_result_21,
        identity as __nc_out_21, identity as __nc_ok_45, identity as __nc_error_45,
        identity as __nc_ok_46, identity as __nc_error_46, identity as __nc_ok_47,
        identity as __nc_error_47, identity as __nc_ok_48, identity as __nc_error_48,
        identity as __nc_ok_49, identity as __nc_error_49, identity as __nc_this_22,
        identity as __nc_result_22, identity as __nc_out_22, identity as __nc_ok_50,
        identity as __nc_error_50, identity as __nc_ok_51, identity as __nc_error_51,
        identity as __nc_ok_52, identity as __nc_error_52, identity as __nc_ok_53,
        identity as __nc_error_53, identity as __nc_this_23, identity as __nc_result_23,
        identity as __nc_out_23, identity as __nc_ok_54, identity as __nc_error_54,
        identity as __nc_ok_55, identity as __nc_error_55,
    };
    impl IDeserializerWrapper {
        /// Opens one typed value, charging nesting and construction limits.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:51:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::enter_value`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn enter_value(&mut self) -> crate::ComResult<(), crate::NcStatus> {
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_0.vtable)
                    .enter_value)(__nc_this_0.object, __nc_out_0.as_mut_ptr())
            };
            {
                let () = {
                    let __nc_result_0 = match unsafe {
                        __nc_out_0.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok) => __nc_ok,
                        ::core::result::Result::Err(__nc_error) => {
                            return crate::ComResult::Err(__nc_error);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_0) } {
                        ::core::result::Result::Ok(__nc_ok_0) => __nc_ok_0,
                        ::core::result::Result::Err(__nc_error_0) => {
                            return crate::ComResult::Err(__nc_error_0.normalize_error());
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Validates complete consumption, including the children of a selected container.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:53:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::leave_value`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn leave_value(&mut self) -> crate::ComResult<(), crate::NcStatus> {
            let mut __nc_out_1 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_1 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_1.vtable)
                    .leave_value)(__nc_this_1.object, __nc_out_1.as_mut_ptr())
            };
            {
                let () = {
                    let __nc_result_1 = match unsafe {
                        __nc_out_1.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_1) => __nc_ok_1,
                        ::core::result::Result::Err(__nc_error_1) => {
                            return crate::ComResult::Err(__nc_error_1);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_1) } {
                        ::core::result::Result::Ok(__nc_ok_2) => __nc_ok_2,
                        ::core::result::Result::Err(__nc_error_2) => {
                            return crate::ComResult::Err(__nc_error_2.normalize_error());
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Reads a unit value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:55:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_unit`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn deserialize_unit(&mut self) -> crate::ComResult<(), crate::NcStatus> {
            let mut __nc_out_2 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_2 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_2.vtable)
                    .deserialize_unit)(__nc_this_2.object, __nc_out_2.as_mut_ptr())
            };
            {
                let () = {
                    let __nc_result_2 = match unsafe {
                        __nc_out_2.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_3) => __nc_ok_3,
                        ::core::result::Result::Err(__nc_error_3) => {
                            return crate::ComResult::Err(__nc_error_3);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_2) } {
                        ::core::result::Result::Ok(__nc_ok_4) => __nc_ok_4,
                        ::core::result::Result::Err(__nc_error_4) => {
                            return crate::ComResult::Err(__nc_error_4.normalize_error());
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Acquires one validated bool value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:57:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_bool`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: bool` from the ABI out slot.
        pub fn deserialize_bool(
            &mut self,
        ) -> crate::ComResult<::core::primitive::bool, crate::NcStatus> {
            let mut __nc_out_3 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    <::core::primitive::bool as crate::ComValue>::AbiRepr,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_3 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_3.vtable)
                    .deserialize_bool)(__nc_this_3.object, __nc_out_3.as_mut_ptr())
            };
            crate::ComResult::Ok({
                let __nc_result_3 = match unsafe {
                    __nc_out_3.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok_5) => __nc_ok_5,
                    ::core::result::Result::Err(__nc_error_5) => {
                        return crate::ComResult::Err(__nc_error_5);
                    }
                };
                match unsafe {
                    crate::decode_inline::<::core::primitive::bool>(__nc_result_3)
                } {
                    ::core::result::Result::Ok(__nc_ok_6) => __nc_ok_6,
                    ::core::result::Result::Err(__nc_error_6) => {
                        return crate::ComResult::Err(__nc_error_6.normalize_error());
                    }
                }
            })
        }
        /// Acquires one validated u8 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:59:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_u8`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: u8` from the ABI out slot.
        pub fn deserialize_u8(
            &mut self,
        ) -> crate::ComResult<::core::primitive::u8, crate::NcStatus> {
            let mut __nc_out_4 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    <::core::primitive::u8 as crate::ComValue>::AbiRepr,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_4 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_4.vtable)
                    .deserialize_u8)(__nc_this_4.object, __nc_out_4.as_mut_ptr())
            };
            crate::ComResult::Ok({
                let __nc_result_4 = match unsafe {
                    __nc_out_4.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok_7) => __nc_ok_7,
                    ::core::result::Result::Err(__nc_error_7) => {
                        return crate::ComResult::Err(__nc_error_7);
                    }
                };
                match unsafe {
                    crate::decode_inline::<::core::primitive::u8>(__nc_result_4)
                } {
                    ::core::result::Result::Ok(__nc_ok_8) => __nc_ok_8,
                    ::core::result::Result::Err(__nc_error_8) => {
                        return crate::ComResult::Err(__nc_error_8.normalize_error());
                    }
                }
            })
        }
        /// Acquires one validated u16 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:61:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_u16`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: u16` from the ABI out slot.
        pub fn deserialize_u16(
            &mut self,
        ) -> crate::ComResult<::core::primitive::u16, crate::NcStatus> {
            let mut __nc_out_5 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    <::core::primitive::u16 as crate::ComValue>::AbiRepr,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_5 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_5.vtable)
                    .deserialize_u16)(__nc_this_5.object, __nc_out_5.as_mut_ptr())
            };
            crate::ComResult::Ok({
                let __nc_result_5 = match unsafe {
                    __nc_out_5.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok_9) => __nc_ok_9,
                    ::core::result::Result::Err(__nc_error_9) => {
                        return crate::ComResult::Err(__nc_error_9);
                    }
                };
                match unsafe {
                    crate::decode_inline::<::core::primitive::u16>(__nc_result_5)
                } {
                    ::core::result::Result::Ok(__nc_ok_10) => __nc_ok_10,
                    ::core::result::Result::Err(__nc_error_10) => {
                        return crate::ComResult::Err(__nc_error_10.normalize_error());
                    }
                }
            })
        }
        /// Acquires one validated u32 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:63:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_u32`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: u32` from the ABI out slot.
        pub fn deserialize_u32(
            &mut self,
        ) -> crate::ComResult<::core::primitive::u32, crate::NcStatus> {
            let mut __nc_out_6 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    <::core::primitive::u32 as crate::ComValue>::AbiRepr,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_6 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_6.vtable)
                    .deserialize_u32)(__nc_this_6.object, __nc_out_6.as_mut_ptr())
            };
            crate::ComResult::Ok({
                let __nc_result_6 = match unsafe {
                    __nc_out_6.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok_11) => __nc_ok_11,
                    ::core::result::Result::Err(__nc_error_11) => {
                        return crate::ComResult::Err(__nc_error_11);
                    }
                };
                match unsafe {
                    crate::decode_inline::<::core::primitive::u32>(__nc_result_6)
                } {
                    ::core::result::Result::Ok(__nc_ok_12) => __nc_ok_12,
                    ::core::result::Result::Err(__nc_error_12) => {
                        return crate::ComResult::Err(__nc_error_12.normalize_error());
                    }
                }
            })
        }
        /// Acquires one validated u64 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:65:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_u64`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: u64` from the ABI out slot.
        pub fn deserialize_u64(
            &mut self,
        ) -> crate::ComResult<::core::primitive::u64, crate::NcStatus> {
            let mut __nc_out_7 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    <::core::primitive::u64 as crate::ComValue>::AbiRepr,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_7 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_7.vtable)
                    .deserialize_u64)(__nc_this_7.object, __nc_out_7.as_mut_ptr())
            };
            crate::ComResult::Ok({
                let __nc_result_7 = match unsafe {
                    __nc_out_7.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok_13) => __nc_ok_13,
                    ::core::result::Result::Err(__nc_error_13) => {
                        return crate::ComResult::Err(__nc_error_13);
                    }
                };
                match unsafe {
                    crate::decode_inline::<::core::primitive::u64>(__nc_result_7)
                } {
                    ::core::result::Result::Ok(__nc_ok_14) => __nc_ok_14,
                    ::core::result::Result::Err(__nc_error_14) => {
                        return crate::ComResult::Err(__nc_error_14.normalize_error());
                    }
                }
            })
        }
        /// Acquires one validated i8 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:67:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_i8`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: i8` from the ABI out slot.
        pub fn deserialize_i8(
            &mut self,
        ) -> crate::ComResult<::core::primitive::i8, crate::NcStatus> {
            let mut __nc_out_8 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    <::core::primitive::i8 as crate::ComValue>::AbiRepr,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_8 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_8.vtable)
                    .deserialize_i8)(__nc_this_8.object, __nc_out_8.as_mut_ptr())
            };
            crate::ComResult::Ok({
                let __nc_result_8 = match unsafe {
                    __nc_out_8.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok_15) => __nc_ok_15,
                    ::core::result::Result::Err(__nc_error_15) => {
                        return crate::ComResult::Err(__nc_error_15);
                    }
                };
                match unsafe {
                    crate::decode_inline::<::core::primitive::i8>(__nc_result_8)
                } {
                    ::core::result::Result::Ok(__nc_ok_16) => __nc_ok_16,
                    ::core::result::Result::Err(__nc_error_16) => {
                        return crate::ComResult::Err(__nc_error_16.normalize_error());
                    }
                }
            })
        }
        /// Acquires one validated i16 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:69:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_i16`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: i16` from the ABI out slot.
        pub fn deserialize_i16(
            &mut self,
        ) -> crate::ComResult<::core::primitive::i16, crate::NcStatus> {
            let mut __nc_out_9 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    <::core::primitive::i16 as crate::ComValue>::AbiRepr,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_9 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_9.vtable)
                    .deserialize_i16)(__nc_this_9.object, __nc_out_9.as_mut_ptr())
            };
            crate::ComResult::Ok({
                let __nc_result_9 = match unsafe {
                    __nc_out_9.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok_17) => __nc_ok_17,
                    ::core::result::Result::Err(__nc_error_17) => {
                        return crate::ComResult::Err(__nc_error_17);
                    }
                };
                match unsafe {
                    crate::decode_inline::<::core::primitive::i16>(__nc_result_9)
                } {
                    ::core::result::Result::Ok(__nc_ok_18) => __nc_ok_18,
                    ::core::result::Result::Err(__nc_error_18) => {
                        return crate::ComResult::Err(__nc_error_18.normalize_error());
                    }
                }
            })
        }
        /// Acquires one validated i32 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:71:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_i32`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: i32` from the ABI out slot.
        pub fn deserialize_i32(
            &mut self,
        ) -> crate::ComResult<::core::primitive::i32, crate::NcStatus> {
            let mut __nc_out_10 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    <::core::primitive::i32 as crate::ComValue>::AbiRepr,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_10 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_10.vtable)
                    .deserialize_i32)(__nc_this_10.object, __nc_out_10.as_mut_ptr())
            };
            crate::ComResult::Ok({
                let __nc_result_10 = match unsafe {
                    __nc_out_10.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok_19) => __nc_ok_19,
                    ::core::result::Result::Err(__nc_error_19) => {
                        return crate::ComResult::Err(__nc_error_19);
                    }
                };
                match unsafe {
                    crate::decode_inline::<::core::primitive::i32>(__nc_result_10)
                } {
                    ::core::result::Result::Ok(__nc_ok_20) => __nc_ok_20,
                    ::core::result::Result::Err(__nc_error_20) => {
                        return crate::ComResult::Err(__nc_error_20.normalize_error());
                    }
                }
            })
        }
        /// Acquires one validated i64 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:73:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_i64`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: i64` from the ABI out slot.
        pub fn deserialize_i64(
            &mut self,
        ) -> crate::ComResult<::core::primitive::i64, crate::NcStatus> {
            let mut __nc_out_11 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    <::core::primitive::i64 as crate::ComValue>::AbiRepr,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_11 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_11.vtable)
                    .deserialize_i64)(__nc_this_11.object, __nc_out_11.as_mut_ptr())
            };
            crate::ComResult::Ok({
                let __nc_result_11 = match unsafe {
                    __nc_out_11.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok_21) => __nc_ok_21,
                    ::core::result::Result::Err(__nc_error_21) => {
                        return crate::ComResult::Err(__nc_error_21);
                    }
                };
                match unsafe {
                    crate::decode_inline::<::core::primitive::i64>(__nc_result_11)
                } {
                    ::core::result::Result::Ok(__nc_ok_22) => __nc_ok_22,
                    ::core::result::Result::Err(__nc_error_22) => {
                        return crate::ComResult::Err(__nc_error_22.normalize_error());
                    }
                }
            })
        }
        /// Acquires one validated f32 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:75:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_f32`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: f32` from the ABI out slot.
        pub fn deserialize_f32(
            &mut self,
        ) -> crate::ComResult<::core::primitive::f32, crate::NcStatus> {
            let mut __nc_out_12 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    <::core::primitive::f32 as crate::ComValue>::AbiRepr,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_12 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_12.vtable)
                    .deserialize_f32)(__nc_this_12.object, __nc_out_12.as_mut_ptr())
            };
            crate::ComResult::Ok({
                let __nc_result_12 = match unsafe {
                    __nc_out_12.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok_23) => __nc_ok_23,
                    ::core::result::Result::Err(__nc_error_23) => {
                        return crate::ComResult::Err(__nc_error_23);
                    }
                };
                match unsafe {
                    crate::decode_inline::<::core::primitive::f32>(__nc_result_12)
                } {
                    ::core::result::Result::Ok(__nc_ok_24) => __nc_ok_24,
                    ::core::result::Result::Err(__nc_error_24) => {
                        return crate::ComResult::Err(__nc_error_24.normalize_error());
                    }
                }
            })
        }
        /// Acquires one validated f64 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:77:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_f64`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: f64` from the ABI out slot.
        pub fn deserialize_f64(
            &mut self,
        ) -> crate::ComResult<::core::primitive::f64, crate::NcStatus> {
            let mut __nc_out_13 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    <::core::primitive::f64 as crate::ComValue>::AbiRepr,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_13 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_13.vtable)
                    .deserialize_f64)(__nc_this_13.object, __nc_out_13.as_mut_ptr())
            };
            crate::ComResult::Ok({
                let __nc_result_13 = match unsafe {
                    __nc_out_13.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok_25) => __nc_ok_25,
                    ::core::result::Result::Err(__nc_error_25) => {
                        return crate::ComResult::Err(__nc_error_25);
                    }
                };
                match unsafe {
                    crate::decode_inline::<::core::primitive::f64>(__nc_result_13)
                } {
                    ::core::result::Result::Ok(__nc_ok_26) => __nc_ok_26,
                    ::core::result::Result::Err(__nc_error_26) => {
                        return crate::ComResult::Err(__nc_error_26.normalize_error());
                    }
                }
            })
        }
        /// Admits a complete UTF-8 string and reports its byte length before allocation.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:79:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::string_len`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: u32` from the ABI out slot.
        pub fn string_len(
            &mut self,
        ) -> crate::ComResult<::core::primitive::u32, crate::NcStatus> {
            let mut __nc_out_14 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    <::core::primitive::u32 as crate::ComValue>::AbiRepr,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_14 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_14.vtable)
                    .string_len)(__nc_this_14.object, __nc_out_14.as_mut_ptr())
            };
            crate::ComResult::Ok({
                let __nc_result_14 = match unsafe {
                    __nc_out_14.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok_27) => __nc_ok_27,
                    ::core::result::Result::Err(__nc_error_27) => {
                        return crate::ComResult::Err(__nc_error_27);
                    }
                };
                match unsafe {
                    crate::decode_inline::<::core::primitive::u32>(__nc_result_14)
                } {
                    ::core::result::Result::Ok(__nc_ok_28) => __nc_ok_28,
                    ::core::result::Result::Err(__nc_error_28) => {
                        return crate::ComResult::Err(__nc_error_28.normalize_error());
                    }
                }
            })
        }
        /// Copies exactly the admitted string into fresh caller-owned output.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:81:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::copy_string`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `output` supplies output storage for `:: core :: primitive :: u8` through [`crate::NcOutput`]. See its lifecycle contract for acquisition, preparation and publication.
        ///
        ///On success, returns `:: core :: primitive :: u32` from the ABI out slot.
        pub fn copy_string(
            &mut self,
            __nc_arg_0: crate::NcOutput<'_, ::core::primitive::u8>,
        ) -> crate::ComResult<::core::primitive::u32, crate::NcStatus> {
            let mut __nc_arg_0 = match __nc_arg_0.prepare() {
                ::core::result::Result::Ok(__nc_ok_29) => __nc_ok_29,
                ::core::result::Result::Err(__nc_error_29) => {
                    return crate::ComResult::Err(__nc_error_29.normalize_error());
                }
            };
            let mut __nc_out_15 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    <::core::primitive::u32 as crate::ComValue>::AbiRepr,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_15 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_15.vtable)
                    .copy_string)(
                    __nc_this_15.object,
                    __nc_arg_0.offset(),
                    __nc_arg_0.capacity(),
                    __nc_arg_0.as_mut_ptr(),
                    __nc_arg_0.written_ptr(),
                    __nc_out_15.as_mut_ptr(),
                )
            };
            let __nc_result_15 = crate::ComResult::Ok({
                let __nc_result_15 = match unsafe {
                    __nc_out_15.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok_31) => __nc_ok_31,
                    ::core::result::Result::Err(__nc_error_31) => {
                        return crate::ComResult::Err(__nc_error_31);
                    }
                };
                match unsafe {
                    crate::decode_inline::<::core::primitive::u32>(__nc_result_15)
                } {
                    ::core::result::Result::Ok(__nc_ok_32) => __nc_ok_32,
                    ::core::result::Result::Err(__nc_error_32) => {
                        return crate::ComResult::Err(__nc_error_32.normalize_error());
                    }
                }
            });
            let __nc_arg_0 = match unsafe { __nc_arg_0.acquire_from_call() } {
                ::core::result::Result::Ok(__nc_ok_30) => __nc_ok_30,
                ::core::result::Result::Err(__nc_error_30) => {
                    return crate::ComResult::Err(__nc_error_30.normalize_error());
                }
            };
            __nc_arg_0.publish();
            __nc_result_15
        }
        /// Reads optional presence; a present child follows within this value scope.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:83:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::read_option`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: bool` from the ABI out slot.
        pub fn read_option(
            &mut self,
        ) -> crate::ComResult<::core::primitive::bool, crate::NcStatus> {
            let mut __nc_out_16 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    <::core::primitive::bool as crate::ComValue>::AbiRepr,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_16 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_16.vtable)
                    .read_option)(__nc_this_16.object, __nc_out_16.as_mut_ptr())
            };
            crate::ComResult::Ok({
                let __nc_result_16 = match unsafe {
                    __nc_out_16.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok_33) => __nc_ok_33,
                    ::core::result::Result::Err(__nc_error_33) => {
                        return crate::ComResult::Err(__nc_error_33);
                    }
                };
                match unsafe {
                    crate::decode_inline::<::core::primitive::bool>(__nc_result_16)
                } {
                    ::core::result::Result::Ok(__nc_ok_34) => __nc_ok_34,
                    ::core::result::Result::Err(__nc_error_34) => {
                        return crate::ComResult::Err(__nc_error_34.normalize_error());
                    }
                }
            })
        }
        /// Opens a record and rejects more than maximum fields.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:85:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::read_record`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `maximum` is passed by value as `:: core :: primitive :: u32`.
        ///
        ///On success, returns `:: core :: primitive :: u32` from the ABI out slot.
        pub fn read_record(
            &mut self,
            __nc_arg_0_0: ::core::primitive::u32,
        ) -> crate::ComResult<::core::primitive::u32, crate::NcStatus> {
            let __nc_arg_0_0 = match crate::encode_inline(&__nc_arg_0_0) {
                ::core::result::Result::Ok(__nc_ok_35) => __nc_ok_35,
                ::core::result::Result::Err(__nc_error_35) => {
                    return crate::ComResult::Err(__nc_error_35.normalize_error());
                }
            };
            let mut __nc_out_17 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    <::core::primitive::u32 as crate::ComValue>::AbiRepr,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_17 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_17.vtable)
                    .read_record)(
                    __nc_this_17.object,
                    __nc_arg_0_0,
                    __nc_out_17.as_mut_ptr(),
                )
            };
            crate::ComResult::Ok({
                let __nc_result_17 = match unsafe {
                    __nc_out_17.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok_36) => __nc_ok_36,
                    ::core::result::Result::Err(__nc_error_36) => {
                        return crate::ComResult::Err(__nc_error_36);
                    }
                };
                match unsafe {
                    crate::decode_inline::<::core::primitive::u32>(__nc_result_17)
                } {
                    ::core::result::Result::Ok(__nc_ok_37) => __nc_ok_37,
                    ::core::result::Result::Err(__nc_error_37) => {
                        return crate::ComResult::Err(__nc_error_37.normalize_error());
                    }
                }
            })
        }
        /// Selects a named field in schema order; false means genuinely absent.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:87:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::field`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `name` is passed as a safe readable `:: core :: primitive :: u8` buffer plus offset.
        ///
        ///On success, returns `:: core :: primitive :: bool` from the ABI out slot.
        pub fn field(
            &mut self,
            __nc_arg_0_1: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
        ) -> crate::ComResult<::core::primitive::bool, crate::NcStatus> {
            let __nc_arg_0_1 = match crate::EncodedInput::new(__nc_arg_0_1) {
                ::core::result::Result::Ok(__nc_ok_38) => __nc_ok_38,
                ::core::result::Result::Err(__nc_error_38) => {
                    return crate::ComResult::Err(__nc_error_38.normalize_error());
                }
            };
            let mut __nc_out_18 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    <::core::primitive::bool as crate::ComValue>::AbiRepr,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_18 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_18.vtable)
                    .field)(
                    __nc_this_18.object,
                    __nc_arg_0_1.offset(),
                    __nc_arg_0_1.len(),
                    __nc_arg_0_1.as_ptr(),
                    __nc_out_18.as_mut_ptr(),
                )
            };
            crate::ComResult::Ok({
                let __nc_result_18 = match unsafe {
                    __nc_out_18.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok_39) => __nc_ok_39,
                    ::core::result::Result::Err(__nc_error_39) => {
                        return crate::ComResult::Err(__nc_error_39);
                    }
                };
                match unsafe {
                    crate::decode_inline::<::core::primitive::bool>(__nc_result_18)
                } {
                    ::core::result::Result::Ok(__nc_ok_40) => __nc_ok_40,
                    ::core::result::Result::Err(__nc_error_40) => {
                        return crate::ComResult::Err(__nc_error_40.normalize_error());
                    }
                }
            })
        }
        /// Opens an ordered collection and reports its bounded element count.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:89:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::read_sequence`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: u32` from the ABI out slot.
        pub fn read_sequence(
            &mut self,
        ) -> crate::ComResult<::core::primitive::u32, crate::NcStatus> {
            let mut __nc_out_19 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    <::core::primitive::u32 as crate::ComValue>::AbiRepr,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_19 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_19.vtable)
                    .read_sequence)(__nc_this_19.object, __nc_out_19.as_mut_ptr())
            };
            crate::ComResult::Ok({
                let __nc_result_19 = match unsafe {
                    __nc_out_19.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok_41) => __nc_ok_41,
                    ::core::result::Result::Err(__nc_error_41) => {
                        return crate::ComResult::Err(__nc_error_41);
                    }
                };
                match unsafe {
                    crate::decode_inline::<::core::primitive::u32>(__nc_result_19)
                } {
                    ::core::result::Result::Ok(__nc_ok_42) => __nc_ok_42,
                    ::core::result::Result::Err(__nc_error_42) => {
                        return crate::ComResult::Err(__nc_error_42.normalize_error());
                    }
                }
            })
        }
        /// Opens a map and reports its bounded pair count.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:91:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::read_map`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: u32` from the ABI out slot.
        pub fn read_map(
            &mut self,
        ) -> crate::ComResult<::core::primitive::u32, crate::NcStatus> {
            let mut __nc_out_20 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    <::core::primitive::u32 as crate::ComValue>::AbiRepr,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_20 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_20.vtable)
                    .read_map)(__nc_this_20.object, __nc_out_20.as_mut_ptr())
            };
            crate::ComResult::Ok({
                let __nc_result_20 = match unsafe {
                    __nc_out_20.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok_43) => __nc_ok_43,
                    ::core::result::Result::Err(__nc_error_43) => {
                        return crate::ComResult::Err(__nc_error_43);
                    }
                };
                match unsafe {
                    crate::decode_inline::<::core::primitive::u32>(__nc_result_20)
                } {
                    ::core::result::Result::Ok(__nc_ok_44) => __nc_ok_44,
                    ::core::result::Result::Err(__nc_error_44) => {
                        return crate::ComResult::Err(__nc_error_44.normalize_error());
                    }
                }
            })
        }
        /// Tests one declared case by ordinal and name. A match selects its declared payload.
        /// A nonmatch leaves the payload unselected.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:94:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::variant_is`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `index` is passed by value as `:: core :: primitive :: u32`.
        ///- `name` is passed as a safe readable `:: core :: primitive :: u8` buffer plus offset.
        ///- `has_payload` is passed by value as `:: core :: primitive :: bool`.
        ///
        ///On success, returns `:: core :: primitive :: bool` from the ABI out slot.
        pub fn variant_is(
            &mut self,
            __nc_arg_0_2: ::core::primitive::u32,
            __nc_arg_1: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
            __nc_arg_2: ::core::primitive::bool,
        ) -> crate::ComResult<::core::primitive::bool, crate::NcStatus> {
            let __nc_arg_0_2 = match crate::encode_inline(&__nc_arg_0_2) {
                ::core::result::Result::Ok(__nc_ok_45) => __nc_ok_45,
                ::core::result::Result::Err(__nc_error_45) => {
                    return crate::ComResult::Err(__nc_error_45.normalize_error());
                }
            };
            let __nc_arg_1 = match crate::EncodedInput::new(__nc_arg_1) {
                ::core::result::Result::Ok(__nc_ok_46) => __nc_ok_46,
                ::core::result::Result::Err(__nc_error_46) => {
                    return crate::ComResult::Err(__nc_error_46.normalize_error());
                }
            };
            let __nc_arg_2 = match crate::encode_inline(&__nc_arg_2) {
                ::core::result::Result::Ok(__nc_ok_47) => __nc_ok_47,
                ::core::result::Result::Err(__nc_error_47) => {
                    return crate::ComResult::Err(__nc_error_47.normalize_error());
                }
            };
            let mut __nc_out_21 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    <::core::primitive::bool as crate::ComValue>::AbiRepr,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_21 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_21.vtable)
                    .variant_is)(
                    __nc_this_21.object,
                    __nc_arg_0_2,
                    __nc_arg_1.offset(),
                    __nc_arg_1.len(),
                    __nc_arg_1.as_ptr(),
                    __nc_arg_2,
                    __nc_out_21.as_mut_ptr(),
                )
            };
            crate::ComResult::Ok({
                let __nc_result_21 = match unsafe {
                    __nc_out_21.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok_48) => __nc_ok_48,
                    ::core::result::Result::Err(__nc_error_48) => {
                        return crate::ComResult::Err(__nc_error_48);
                    }
                };
                match unsafe {
                    crate::decode_inline::<::core::primitive::bool>(__nc_result_21)
                } {
                    ::core::result::Result::Ok(__nc_ok_49) => __nc_ok_49,
                    ::core::result::Result::Err(__nc_error_49) => {
                        return crate::ComResult::Err(__nc_error_49.normalize_error());
                    }
                }
            })
        }
        /// Records a failure reported by the typed caller and returns its status.
        /// A failed session returns its first stored status.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:97:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::fail`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `status` is passed by value as `crate :: NcStatus`.
        ///- `message` is passed as a safe readable `:: core :: primitive :: u8` buffer plus offset.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn fail(
            &mut self,
            __nc_arg_0_3: crate::NcStatus,
            __nc_arg_1_0: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let __nc_arg_0_3 = match crate::encode_inline(&__nc_arg_0_3) {
                ::core::result::Result::Ok(__nc_ok_50) => __nc_ok_50,
                ::core::result::Result::Err(__nc_error_50) => {
                    return crate::ComResult::Err(__nc_error_50.normalize_error());
                }
            };
            let __nc_arg_1_0 = match crate::EncodedInput::new(__nc_arg_1_0) {
                ::core::result::Result::Ok(__nc_ok_51) => __nc_ok_51,
                ::core::result::Result::Err(__nc_error_51) => {
                    return crate::ComResult::Err(__nc_error_51.normalize_error());
                }
            };
            let mut __nc_out_22 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_22 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_22.vtable)
                    .fail)(
                    __nc_this_22.object,
                    __nc_arg_0_3,
                    __nc_arg_1_0.offset(),
                    __nc_arg_1_0.len(),
                    __nc_arg_1_0.as_ptr(),
                    __nc_out_22.as_mut_ptr(),
                )
            };
            {
                let () = {
                    let __nc_result_22 = match unsafe {
                        __nc_out_22.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_52) => __nc_ok_52,
                        ::core::result::Result::Err(__nc_error_52) => {
                            return crate::ComResult::Err(__nc_error_52);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_22) } {
                        ::core::result::Result::Ok(__nc_ok_53) => __nc_ok_53,
                        ::core::result::Result::Err(__nc_error_53) => {
                            return crate::ComResult::Err(
                                __nc_error_53.normalize_error(),
                            );
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Requires a complete root with no trailing input and closes the session.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:99:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::finish`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn finish(&mut self) -> crate::ComResult<(), crate::NcStatus> {
            let mut __nc_out_23 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_23 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_23.vtable)
                    .finish)(__nc_this_23.object, __nc_out_23.as_mut_ptr())
            };
            {
                let () = {
                    let __nc_result_23 = match unsafe {
                        __nc_out_23.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_54) => __nc_ok_54,
                        ::core::result::Result::Err(__nc_error_54) => {
                            return crate::ComResult::Err(__nc_error_54);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_23) } {
                        ::core::result::Result::Ok(__nc_ok_55) => __nc_ok_55,
                        ::core::result::Result::Err(__nc_error_55) => {
                            return crate::ComResult::Err(
                                __nc_error_55.normalize_error(),
                            );
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
    }
};
impl IDeserializerAbi {
    /// Distinct projections in derived-first, declared-parent order.
    /// Shared ancestors occur once; repeated identities must have the same ABI.
    pub const INTERFACE_CHAIN: [crate::NcInterfaceId; 1usize] = [
        <Self as crate::ComInterface>::INTERFACE_ID,
    ];
}
impl IDeserializerAbi {
    #[doc(hidden)]
    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [
        158u8, 203u8, 239u8, 37u8, 183u8, 101u8, 50u8, 242u8, 152u8, 78u8, 186u8, 116u8,
        137u8, 90u8, 131u8, 39u8, 42u8, 169u8, 210u8, 8u8, 43u8, 34u8, 173u8, 121u8,
        97u8, 131u8, 191u8, 75u8, 63u8, 59u8, 220u8, 120u8,
    ];
}
const _: () = {
    ::core::assert!(
        < self::DiagnosticInfo as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u8 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < ::core::primitive::u32 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u8 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < ::core::primitive::u32 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
/// Immutable first-failure details on an owning serializer/deserializer session.
/// IDL source: `neocogi/com/serialization/formats.ncidl:143:11` (module `neocogi.com.serialization`).
pub trait ISerializationDiagnostics {
    /// Copies the first failure's status, coordinates and both text lengths.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:145:8` (module `neocogi.com.serialization`).
    fn metadata(&self) -> crate::ComResult<self::DiagnosticInfo, crate::NcStatus>;
    /// Copies the complete message to fresh output; short capacity writes no prefix.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:147:8` (module `neocogi.com.serialization`).
    fn copy_message(
        &self,
        output: crate::NcOutputWriter<'_, ::core::primitive::u8>,
    ) -> crate::ComResult<::core::primitive::u32, crate::NcStatus>;
    /// Copies the complete logical path, rooted at $, into fresh output.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:149:8` (module `neocogi.com.serialization`).
    fn copy_path(
        &self,
        output: crate::NcOutputWriter<'_, ::core::primitive::u8>,
    ) -> crate::ComResult<::core::primitive::u32, crate::NcStatus>;
}
///Interface marker for [`ISerializationDiagnostics`]; handles carry its object/table pair.
pub struct ISerializationDiagnosticsAbi {
    _never: ::core::convert::Infallible,
    _worker_traits: ::core::marker::PhantomData<*mut ()>,
}
unsafe impl<__NcSource: ?Sized> crate::__NcSupportedBy<__NcSource>
for ISerializationDiagnosticsAbi {}
#[repr(C)]
///C-compatible vtable for [`ISerializationDiagnostics`].
pub struct ISerializationDiagnosticsVTable {
    /// Common exact interface identity.
    pub unknown: crate::IUnknownVTable,
    /// Copies the first failure's status, coordinates and both text lengths.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:145:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationDiagnostics::metadata`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `< self :: DiagnosticInfo as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub metadata: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            <self::DiagnosticInfo as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Copies the complete message to fresh output; short capacity writes no prefix.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:147:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationDiagnostics::copy_message`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `output` uses ABI storage `* mut < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcOutputWriter < '_ , :: core :: primitive :: u8 >`. Supply the offset, capacity and aligned, exclusively writable wire storage. Empty capacity may use a null element pointer. Supply a distinct, aligned writable `written: *mut u64` even for empty storage. Zero the count before any fallible preparation and keep it zero on error. On success delivering outputs the producer must report at most capacity elements and initialize every active field of that prefix with a valid value, including booleans and enum tags. Matched callers can use these elements without rechecking their contents.
    ///
    ///The success payload is `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub copy_message: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_offset: ::core::primitive::u64,
        __nc_arg_0_len: ::core::primitive::u64,
        __nc_arg_0_ptr: *mut <::core::primitive::u8 as crate::ComValue>::AbiRepr,
        __nc_arg_0_written: *mut ::core::primitive::u64,
        __nc_out: *mut crate::ValueResult<
            <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Copies the complete logical path, rooted at $, into fresh output.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:149:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationDiagnostics::copy_path`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `output` uses ABI storage `* mut < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcOutputWriter < '_ , :: core :: primitive :: u8 >`. Supply the offset, capacity and aligned, exclusively writable wire storage. Empty capacity may use a null element pointer. Supply a distinct, aligned writable `written: *mut u64` even for empty storage. Zero the count before any fallible preparation and keep it zero on error. On success delivering outputs the producer must report at most capacity elements and initialize every active field of that prefix with a valid value, including booleans and enum tags. Matched callers can use these elements without rechecking their contents.
    ///
    ///The success payload is `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub copy_path: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_0_offset: ::core::primitive::u64,
        __nc_arg_0_0_len: ::core::primitive::u64,
        __nc_arg_0_0_ptr: *mut <::core::primitive::u8 as crate::ComValue>::AbiRepr,
        __nc_arg_0_0_written: *mut ::core::primitive::u64,
        __nc_out: *mut crate::ValueResult<
            <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
}
unsafe impl crate::ComInterface for ISerializationDiagnosticsAbi {
    const INTERFACE_ID: crate::NcInterfaceId = crate::NcInterfaceId::new(
        crate::NcGuid {
            data1: 3478217469u32,
            data2: 8526u16,
            data3: 23497u16,
            data4: [162u8, 217u8, 71u8, 39u8, 16u8, 184u8, 184u8, 223u8],
        },
        crate::NcAbiDigest::from_static(
            b"\tq'K~\xDA}\x9F/\xFF\x92\xB2\xC3-\xA0\xB1\xC1\x1E\x15\xEF\x882 T\x86\xC2Y\xC7YXV\xC2",
        ),
    );
    type VTable = ISerializationDiagnosticsVTable;
    const THREADING: crate::NcAbiThreadingMode = crate::NcAbiThreadingMode::LocalOnly;
}
#[repr(transparent)]
///Borrowed Rust method wrapper for [`ISerializationDiagnostics`].
pub struct ISerializationDiagnosticsWrapper {
    /// Object and method-table pointers borrowed from the caller's live handle.
    __nc_pointer: crate::ComInterfacePointer<ISerializationDiagnosticsAbi>,
}
unsafe impl crate::ComRustInterface for ISerializationDiagnosticsAbi {
    type Wrapper = ISerializationDiagnosticsWrapper;
    const __NC_INTERFACE_CHAIN: &'static [crate::NcInterfaceId] = &Self::INTERFACE_CHAIN;
    fn __nc_wrapper_ref(
        __nc_pointer: &crate::ComInterfacePointer<Self>,
    ) -> &Self::Wrapper {
        unsafe {
            &*(::core::ptr::from_ref(__nc_pointer)
                as *const ISerializationDiagnosticsWrapper)
        }
    }
    fn __nc_wrapper_mut(
        __nc_pointer: &mut crate::ComInterfacePointer<Self>,
    ) -> &mut Self::Wrapper {
        unsafe {
            &mut *(::core::ptr::from_mut(__nc_pointer)
                as *mut ISerializationDiagnosticsWrapper)
        }
    }
}
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_arg_0, identity as __nc_arg_0_0, identity as __nc_this_0,
        identity as __nc_result_0, identity as __nc_out_0, identity as __nc_ok,
        identity as __nc_error, identity as __nc_ok_0, identity as __nc_error_0,
        identity as __nc_this_1, identity as __nc_result_1, identity as __nc_out_1,
        identity as __nc_ok_1, identity as __nc_error_1, identity as __nc_ok_2,
        identity as __nc_error_2, identity as __nc_ok_3, identity as __nc_error_3,
        identity as __nc_ok_4, identity as __nc_error_4, identity as __nc_this_2,
        identity as __nc_result_2, identity as __nc_out_2, identity as __nc_ok_5,
        identity as __nc_error_5, identity as __nc_ok_6, identity as __nc_error_6,
        identity as __nc_ok_7, identity as __nc_error_7, identity as __nc_ok_8,
        identity as __nc_error_8,
    };
    impl ISerializationDiagnosticsWrapper {
        /// Copies the first failure's status, coordinates and both text lengths.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:145:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationDiagnostics::metadata`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `self :: DiagnosticInfo` from the ABI out slot.
        pub fn metadata(
            &self,
        ) -> crate::ComResult<self::DiagnosticInfo, crate::NcStatus> {
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    <self::DiagnosticInfo as crate::ComValue>::AbiRepr,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_0.vtable)
                    .metadata)(__nc_this_0.object, __nc_out_0.as_mut_ptr())
            };
            crate::ComResult::Ok({
                let __nc_result_0 = match unsafe {
                    __nc_out_0.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok) => __nc_ok,
                    ::core::result::Result::Err(__nc_error) => {
                        return crate::ComResult::Err(__nc_error);
                    }
                };
                match unsafe {
                    crate::decode_inline::<self::DiagnosticInfo>(__nc_result_0)
                } {
                    ::core::result::Result::Ok(__nc_ok_0) => __nc_ok_0,
                    ::core::result::Result::Err(__nc_error_0) => {
                        return crate::ComResult::Err(__nc_error_0.normalize_error());
                    }
                }
            })
        }
        /// Copies the complete message to fresh output; short capacity writes no prefix.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:147:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationDiagnostics::copy_message`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `output` supplies output storage for `:: core :: primitive :: u8` through [`crate::NcOutput`]. See its lifecycle contract for acquisition, preparation and publication.
        ///
        ///On success, returns `:: core :: primitive :: u32` from the ABI out slot.
        pub fn copy_message(
            &self,
            __nc_arg_0: crate::NcOutput<'_, ::core::primitive::u8>,
        ) -> crate::ComResult<::core::primitive::u32, crate::NcStatus> {
            let mut __nc_arg_0 = match __nc_arg_0.prepare() {
                ::core::result::Result::Ok(__nc_ok_1) => __nc_ok_1,
                ::core::result::Result::Err(__nc_error_1) => {
                    return crate::ComResult::Err(__nc_error_1.normalize_error());
                }
            };
            let mut __nc_out_1 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    <::core::primitive::u32 as crate::ComValue>::AbiRepr,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_1 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_1.vtable)
                    .copy_message)(
                    __nc_this_1.object,
                    __nc_arg_0.offset(),
                    __nc_arg_0.capacity(),
                    __nc_arg_0.as_mut_ptr(),
                    __nc_arg_0.written_ptr(),
                    __nc_out_1.as_mut_ptr(),
                )
            };
            let __nc_result_1 = crate::ComResult::Ok({
                let __nc_result_1 = match unsafe {
                    __nc_out_1.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok_3) => __nc_ok_3,
                    ::core::result::Result::Err(__nc_error_3) => {
                        return crate::ComResult::Err(__nc_error_3);
                    }
                };
                match unsafe {
                    crate::decode_inline::<::core::primitive::u32>(__nc_result_1)
                } {
                    ::core::result::Result::Ok(__nc_ok_4) => __nc_ok_4,
                    ::core::result::Result::Err(__nc_error_4) => {
                        return crate::ComResult::Err(__nc_error_4.normalize_error());
                    }
                }
            });
            let __nc_arg_0 = match unsafe { __nc_arg_0.acquire_from_call() } {
                ::core::result::Result::Ok(__nc_ok_2) => __nc_ok_2,
                ::core::result::Result::Err(__nc_error_2) => {
                    return crate::ComResult::Err(__nc_error_2.normalize_error());
                }
            };
            __nc_arg_0.publish();
            __nc_result_1
        }
        /// Copies the complete logical path, rooted at $, into fresh output.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:149:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationDiagnostics::copy_path`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `output` supplies output storage for `:: core :: primitive :: u8` through [`crate::NcOutput`]. See its lifecycle contract for acquisition, preparation and publication.
        ///
        ///On success, returns `:: core :: primitive :: u32` from the ABI out slot.
        pub fn copy_path(
            &self,
            __nc_arg_0_0: crate::NcOutput<'_, ::core::primitive::u8>,
        ) -> crate::ComResult<::core::primitive::u32, crate::NcStatus> {
            let mut __nc_arg_0_0 = match __nc_arg_0_0.prepare() {
                ::core::result::Result::Ok(__nc_ok_5) => __nc_ok_5,
                ::core::result::Result::Err(__nc_error_5) => {
                    return crate::ComResult::Err(__nc_error_5.normalize_error());
                }
            };
            let mut __nc_out_2 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    <::core::primitive::u32 as crate::ComValue>::AbiRepr,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_2 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_2.vtable)
                    .copy_path)(
                    __nc_this_2.object,
                    __nc_arg_0_0.offset(),
                    __nc_arg_0_0.capacity(),
                    __nc_arg_0_0.as_mut_ptr(),
                    __nc_arg_0_0.written_ptr(),
                    __nc_out_2.as_mut_ptr(),
                )
            };
            let __nc_result_2 = crate::ComResult::Ok({
                let __nc_result_2 = match unsafe {
                    __nc_out_2.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok_7) => __nc_ok_7,
                    ::core::result::Result::Err(__nc_error_7) => {
                        return crate::ComResult::Err(__nc_error_7);
                    }
                };
                match unsafe {
                    crate::decode_inline::<::core::primitive::u32>(__nc_result_2)
                } {
                    ::core::result::Result::Ok(__nc_ok_8) => __nc_ok_8,
                    ::core::result::Result::Err(__nc_error_8) => {
                        return crate::ComResult::Err(__nc_error_8.normalize_error());
                    }
                }
            });
            let __nc_arg_0_0 = match unsafe { __nc_arg_0_0.acquire_from_call() } {
                ::core::result::Result::Ok(__nc_ok_6) => __nc_ok_6,
                ::core::result::Result::Err(__nc_error_6) => {
                    return crate::ComResult::Err(__nc_error_6.normalize_error());
                }
            };
            __nc_arg_0_0.publish();
            __nc_result_2
        }
    }
};
impl ISerializationDiagnosticsAbi {
    /// Distinct projections in derived-first, declared-parent order.
    /// Shared ancestors occur once; repeated identities must have the same ABI.
    pub const INTERFACE_CHAIN: [crate::NcInterfaceId; 1usize] = [
        <Self as crate::ComInterface>::INTERFACE_ID,
    ];
}
impl ISerializationDiagnosticsAbi {
    #[doc(hidden)]
    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [
        70u8, 102u8, 185u8, 237u8, 42u8, 181u8, 120u8, 221u8, 232u8, 254u8, 5u8, 38u8,
        96u8, 205u8, 80u8, 77u8, 175u8, 198u8, 5u8, 165u8, 113u8, 94u8, 74u8, 36u8,
        107u8, 252u8, 222u8, 234u8, 59u8, 129u8, 13u8, 174u8,
    ];
}
const _: () = {
    ::core::assert!(
        < ::core::primitive::u64 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < ::core::primitive::u32 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < ::core::primitive::u32 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < ::core::primitive::u64 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u8 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < ::core::primitive::u64 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < ::core::primitive::u32 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < ::core::primitive::u32 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < ::core::primitive::u64 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
/// A format plugin's shared root; each document receives its own exclusive session.
/// IDL source: `neocogi/com/serialization/formats.ncidl:111:11` (module `neocogi.com.serialization`).
pub trait ISerializationFormat {
    /// Creates a bounded serializer with format-owned output storage.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:113:8` (module `neocogi.com.serialization`).
    fn create_serializer(
        &self,
        max_bytes: ::core::primitive::u64,
        max_elements: ::core::primitive::u32,
        max_depth: ::core::primitive::u32,
        max_values: ::core::primitive::u64,
    ) -> crate::ComResult<crate::ComBox<self::ISerializerAbi>, crate::NcStatus>;
    /// Copies the complete borrowed document into a new bounded source session.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:115:8` (module `neocogi.com.serialization`).
    fn create_deserializer(
        &self,
        input: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
        max_bytes: ::core::primitive::u64,
        max_elements: ::core::primitive::u32,
        max_depth: ::core::primitive::u32,
        max_values: ::core::primitive::u64,
    ) -> crate::ComResult<crate::ComBox<self::IDeserializerAbi>, crate::NcStatus>;
}
///Interface marker for [`ISerializationFormat`]; handles carry its object/table pair.
pub struct ISerializationFormatAbi {
    _never: ::core::convert::Infallible,
    _worker_traits: ::core::marker::PhantomData<*mut ()>,
}
unsafe impl<__NcSource: ?Sized> crate::__NcSupportedBy<__NcSource>
for ISerializationFormatAbi {}
#[repr(C)]
///C-compatible vtable for [`ISerializationFormat`].
pub struct ISerializationFormatVTable {
    /// Common exact interface identity.
    pub unknown: crate::IUnknownVTable,
    /// Creates a bounded serializer with format-owned output storage.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:113:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationFormat::create_serializer`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `max_bytes` uses ABI storage `< :: core :: primitive :: u64 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u64`. Passed by value.
    ///- `max_elements` uses ABI storage `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u32`. Passed by value.
    ///- `max_depth` uses ABI storage `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u32`. Passed by value.
    ///- `max_values` uses ABI storage `< :: core :: primitive :: u64 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u64`. Passed by value.
    ///
    ///The success payload is `crate :: ComBox < self :: ISerializerAbi >` for `crate :: ComBox < self :: ISerializerAbi >`. The caller receives the sole exclusive owner; interface queries cannot duplicate it.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub create_serializer: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0: <::core::primitive::u64 as crate::ComValue>::AbiRepr,
        __nc_arg_1: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        __nc_arg_2: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        __nc_arg_3: <::core::primitive::u64 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ValueResult<
            crate::ComBox<self::ISerializerAbi>,
            crate::NcStatus,
        >,
    ),
    /// Copies the complete borrowed document into a new bounded source session.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:115:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationFormat::create_deserializer`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `input` uses ABI storage `* const < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcCopyFromBufferOffset < '_ , :: core :: primitive :: u8 >`. Supply the offset, length and pointer to aligned storage holding valid wire elements that remain live and immutable for the call. An empty buffer may use a null pointer.
    ///- `max_bytes` uses ABI storage `< :: core :: primitive :: u64 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u64`. Passed by value.
    ///- `max_elements` uses ABI storage `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u32`. Passed by value.
    ///- `max_depth` uses ABI storage `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u32`. Passed by value.
    ///- `max_values` uses ABI storage `< :: core :: primitive :: u64 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u64`. Passed by value.
    ///
    ///The success payload is `crate :: ComBox < self :: IDeserializerAbi >` for `crate :: ComBox < self :: IDeserializerAbi >`. The caller receives the sole exclusive owner; interface queries cannot duplicate it.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub create_deserializer: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_0_offset: ::core::primitive::u64,
        __nc_arg_0_0_len: ::core::primitive::u64,
        __nc_arg_0_0_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
        __nc_arg_1_0: <::core::primitive::u64 as crate::ComValue>::AbiRepr,
        __nc_arg_2_0: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        __nc_arg_3_0: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        __nc_arg_4: <::core::primitive::u64 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ValueResult<
            crate::ComBox<self::IDeserializerAbi>,
            crate::NcStatus,
        >,
    ),
}
unsafe impl crate::ComInterface for ISerializationFormatAbi {
    const INTERFACE_ID: crate::NcInterfaceId = crate::NcInterfaceId::new(
        crate::NcGuid {
            data1: 2495874208u32,
            data2: 33281u16,
            data3: 23583u16,
            data4: [151u8, 222u8, 148u8, 217u8, 21u8, 175u8, 146u8, 255u8],
        },
        crate::NcAbiDigest::from_static(
            b"-\x90\x19\xCFB\xD7\xF5\x88\xC9\xA4\xE8)g\xEB\xDF\x06\x0C\x9B\xA6\x95\x0F%~\xE9H\x12\x17s=\xD7\x96\x7F",
        ),
    );
    type VTable = ISerializationFormatVTable;
    const THREADING: crate::NcAbiThreadingMode = crate::NcAbiThreadingMode::LocalOnly;
}
#[repr(transparent)]
///Borrowed Rust method wrapper for [`ISerializationFormat`].
pub struct ISerializationFormatWrapper {
    /// Object and method-table pointers borrowed from the caller's live handle.
    __nc_pointer: crate::ComInterfacePointer<ISerializationFormatAbi>,
}
unsafe impl crate::ComRustInterface for ISerializationFormatAbi {
    type Wrapper = ISerializationFormatWrapper;
    const __NC_INTERFACE_CHAIN: &'static [crate::NcInterfaceId] = &Self::INTERFACE_CHAIN;
    fn __nc_wrapper_ref(
        __nc_pointer: &crate::ComInterfacePointer<Self>,
    ) -> &Self::Wrapper {
        unsafe {
            &*(::core::ptr::from_ref(__nc_pointer) as *const ISerializationFormatWrapper)
        }
    }
    fn __nc_wrapper_mut(
        __nc_pointer: &mut crate::ComInterfacePointer<Self>,
    ) -> &mut Self::Wrapper {
        unsafe {
            &mut *(::core::ptr::from_mut(__nc_pointer)
                as *mut ISerializationFormatWrapper)
        }
    }
}
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_arg_0, identity as __nc_arg_1, identity as __nc_arg_2,
        identity as __nc_arg_3, identity as __nc_arg_0_0, identity as __nc_arg_1_0,
        identity as __nc_arg_2_0, identity as __nc_arg_3_0, identity as __nc_arg_4,
        identity as __nc_this_0, identity as __nc_out_0, identity as __nc_ok,
        identity as __nc_error, identity as __nc_ok_0, identity as __nc_error_0,
        identity as __nc_ok_1, identity as __nc_error_1, identity as __nc_ok_2,
        identity as __nc_error_2, identity as __nc_ok_3, identity as __nc_error_3,
        identity as __nc_this_1, identity as __nc_out_1, identity as __nc_ok_4,
        identity as __nc_error_4, identity as __nc_ok_5, identity as __nc_error_5,
        identity as __nc_ok_6, identity as __nc_error_6, identity as __nc_ok_7,
        identity as __nc_error_7, identity as __nc_ok_8, identity as __nc_error_8,
        identity as __nc_ok_9, identity as __nc_error_9,
    };
    impl ISerializationFormatWrapper {
        /// Creates a bounded serializer with format-owned output storage.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:113:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationFormat::create_serializer`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `max_bytes` is passed by value as `:: core :: primitive :: u64`.
        ///- `max_elements` is passed by value as `:: core :: primitive :: u32`.
        ///- `max_depth` is passed by value as `:: core :: primitive :: u32`.
        ///- `max_values` is passed by value as `:: core :: primitive :: u64`.
        ///
        ///On success, returns `crate :: ComBox < self :: ISerializerAbi >`. The caller receives the sole exclusive owner; interface queries cannot duplicate it.
        pub fn create_serializer(
            &self,
            __nc_arg_0: ::core::primitive::u64,
            __nc_arg_1: ::core::primitive::u32,
            __nc_arg_2: ::core::primitive::u32,
            __nc_arg_3: ::core::primitive::u64,
        ) -> crate::ComResult<crate::ComBox<self::ISerializerAbi>, crate::NcStatus> {
            let __nc_arg_0 = match crate::encode_inline(&__nc_arg_0) {
                ::core::result::Result::Ok(__nc_ok) => __nc_ok,
                ::core::result::Result::Err(__nc_error) => {
                    return crate::ComResult::Err(__nc_error.normalize_error());
                }
            };
            let __nc_arg_1 = match crate::encode_inline(&__nc_arg_1) {
                ::core::result::Result::Ok(__nc_ok_0) => __nc_ok_0,
                ::core::result::Result::Err(__nc_error_0) => {
                    return crate::ComResult::Err(__nc_error_0.normalize_error());
                }
            };
            let __nc_arg_2 = match crate::encode_inline(&__nc_arg_2) {
                ::core::result::Result::Ok(__nc_ok_1) => __nc_ok_1,
                ::core::result::Result::Err(__nc_error_1) => {
                    return crate::ComResult::Err(__nc_error_1.normalize_error());
                }
            };
            let __nc_arg_3 = match crate::encode_inline(&__nc_arg_3) {
                ::core::result::Result::Ok(__nc_ok_2) => __nc_ok_2,
                ::core::result::Result::Err(__nc_error_2) => {
                    return crate::ComResult::Err(__nc_error_2.normalize_error());
                }
            };
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                crate::ValueResult<crate::ComBox<self::ISerializerAbi>, crate::NcStatus>,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_0.vtable)
                    .create_serializer)(
                    __nc_this_0.object,
                    __nc_arg_0,
                    __nc_arg_1,
                    __nc_arg_2,
                    __nc_arg_3,
                    __nc_out_0.as_mut_ptr(),
                )
            };
            crate::ComResult::Ok(
                match unsafe { __nc_out_0.assume_init().take() } {
                    ::core::result::Result::Ok(__nc_ok_3) => __nc_ok_3,
                    ::core::result::Result::Err(__nc_error_3) => {
                        return crate::ComResult::Err(__nc_error_3);
                    }
                },
            )
        }
        /// Copies the complete borrowed document into a new bounded source session.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:115:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationFormat::create_deserializer`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `input` is passed as a safe readable `:: core :: primitive :: u8` buffer plus offset.
        ///- `max_bytes` is passed by value as `:: core :: primitive :: u64`.
        ///- `max_elements` is passed by value as `:: core :: primitive :: u32`.
        ///- `max_depth` is passed by value as `:: core :: primitive :: u32`.
        ///- `max_values` is passed by value as `:: core :: primitive :: u64`.
        ///
        ///On success, returns `crate :: ComBox < self :: IDeserializerAbi >`. The caller receives the sole exclusive owner; interface queries cannot duplicate it.
        pub fn create_deserializer(
            &self,
            __nc_arg_0_0: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
            __nc_arg_1_0: ::core::primitive::u64,
            __nc_arg_2_0: ::core::primitive::u32,
            __nc_arg_3_0: ::core::primitive::u32,
            __nc_arg_4: ::core::primitive::u64,
        ) -> crate::ComResult<crate::ComBox<self::IDeserializerAbi>, crate::NcStatus> {
            let __nc_arg_0_0 = match crate::EncodedInput::new(__nc_arg_0_0) {
                ::core::result::Result::Ok(__nc_ok_4) => __nc_ok_4,
                ::core::result::Result::Err(__nc_error_4) => {
                    return crate::ComResult::Err(__nc_error_4.normalize_error());
                }
            };
            let __nc_arg_1_0 = match crate::encode_inline(&__nc_arg_1_0) {
                ::core::result::Result::Ok(__nc_ok_5) => __nc_ok_5,
                ::core::result::Result::Err(__nc_error_5) => {
                    return crate::ComResult::Err(__nc_error_5.normalize_error());
                }
            };
            let __nc_arg_2_0 = match crate::encode_inline(&__nc_arg_2_0) {
                ::core::result::Result::Ok(__nc_ok_6) => __nc_ok_6,
                ::core::result::Result::Err(__nc_error_6) => {
                    return crate::ComResult::Err(__nc_error_6.normalize_error());
                }
            };
            let __nc_arg_3_0 = match crate::encode_inline(&__nc_arg_3_0) {
                ::core::result::Result::Ok(__nc_ok_7) => __nc_ok_7,
                ::core::result::Result::Err(__nc_error_7) => {
                    return crate::ComResult::Err(__nc_error_7.normalize_error());
                }
            };
            let __nc_arg_4 = match crate::encode_inline(&__nc_arg_4) {
                ::core::result::Result::Ok(__nc_ok_8) => __nc_ok_8,
                ::core::result::Result::Err(__nc_error_8) => {
                    return crate::ComResult::Err(__nc_error_8.normalize_error());
                }
            };
            let mut __nc_out_1 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    crate::ComBox<self::IDeserializerAbi>,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_1 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_1.vtable)
                    .create_deserializer)(
                    __nc_this_1.object,
                    __nc_arg_0_0.offset(),
                    __nc_arg_0_0.len(),
                    __nc_arg_0_0.as_ptr(),
                    __nc_arg_1_0,
                    __nc_arg_2_0,
                    __nc_arg_3_0,
                    __nc_arg_4,
                    __nc_out_1.as_mut_ptr(),
                )
            };
            crate::ComResult::Ok(
                match unsafe { __nc_out_1.assume_init().take() } {
                    ::core::result::Result::Ok(__nc_ok_9) => __nc_ok_9,
                    ::core::result::Result::Err(__nc_error_9) => {
                        return crate::ComResult::Err(__nc_error_9);
                    }
                },
            )
        }
    }
};
impl ISerializationFormatAbi {
    /// Distinct projections in derived-first, declared-parent order.
    /// Shared ancestors occur once; repeated identities must have the same ABI.
    pub const INTERFACE_CHAIN: [crate::NcInterfaceId; 1usize] = [
        <Self as crate::ComInterface>::INTERFACE_ID,
    ];
}
impl ISerializationFormatAbi {
    #[doc(hidden)]
    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [
        215u8, 180u8, 227u8, 133u8, 86u8, 173u8, 114u8, 16u8, 166u8, 19u8, 38u8, 226u8,
        81u8, 132u8, 19u8, 140u8, 177u8, 151u8, 221u8, 8u8, 253u8, 3u8, 205u8, 129u8,
        129u8, 30u8, 139u8, 70u8, 39u8, 117u8, 215u8, 222u8,
    ];
}
const _: () = {
    ::core::assert!(
        < ::core::primitive::u64 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u8 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < ::core::primitive::u64 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
/// Byte output of a completed serializer, independent of its document format.
/// IDL source: `neocogi/com/serialization/formats.ncidl:103:11` (module `neocogi.com.serialization`).
pub trait ISerializationOutput {
    /// Reports the complete document length after successful finish.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:105:8` (module `neocogi.com.serialization`).
    fn byte_len(&self) -> crate::ComResult<::core::primitive::u64, crate::NcStatus>;
    /// Copies the complete document; insufficient capacity publishes no prefix.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:107:8` (module `neocogi.com.serialization`).
    fn copy_to(
        &self,
        output: crate::NcOutputWriter<'_, ::core::primitive::u8>,
    ) -> crate::ComResult<::core::primitive::u64, crate::NcStatus>;
}
///Interface marker for [`ISerializationOutput`]; handles carry its object/table pair.
pub struct ISerializationOutputAbi {
    _never: ::core::convert::Infallible,
    _worker_traits: ::core::marker::PhantomData<*mut ()>,
}
unsafe impl<__NcSource: ?Sized> crate::__NcSupportedBy<__NcSource>
for ISerializationOutputAbi {}
#[repr(C)]
///C-compatible vtable for [`ISerializationOutput`].
pub struct ISerializationOutputVTable {
    /// Common exact interface identity.
    pub unknown: crate::IUnknownVTable,
    /// Reports the complete document length after successful finish.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:105:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationOutput::byte_len`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `< :: core :: primitive :: u64 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub byte_len: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            <::core::primitive::u64 as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Copies the complete document; insufficient capacity publishes no prefix.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:107:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationOutput::copy_to`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `output` uses ABI storage `* mut < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcOutputWriter < '_ , :: core :: primitive :: u8 >`. Supply the offset, capacity and aligned, exclusively writable wire storage. Empty capacity may use a null element pointer. Supply a distinct, aligned writable `written: *mut u64` even for empty storage. Zero the count before any fallible preparation and keep it zero on error. On success delivering outputs the producer must report at most capacity elements and initialize every active field of that prefix with a valid value, including booleans and enum tags. Matched callers can use these elements without rechecking their contents.
    ///
    ///The success payload is `< :: core :: primitive :: u64 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub copy_to: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_offset: ::core::primitive::u64,
        __nc_arg_0_len: ::core::primitive::u64,
        __nc_arg_0_ptr: *mut <::core::primitive::u8 as crate::ComValue>::AbiRepr,
        __nc_arg_0_written: *mut ::core::primitive::u64,
        __nc_out: *mut crate::ValueResult<
            <::core::primitive::u64 as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
}
unsafe impl crate::ComInterface for ISerializationOutputAbi {
    const INTERFACE_ID: crate::NcInterfaceId = crate::NcInterfaceId::new(
        crate::NcGuid {
            data1: 2336143355u32,
            data2: 4644u16,
            data3: 21403u16,
            data4: [188u8, 180u8, 231u8, 2u8, 75u8, 94u8, 81u8, 217u8],
        },
        crate::NcAbiDigest::from_static(
            b"W\xB9\xF9\xE9\x80\x7F\xEA\xE0\x1C\xFBFi\x18,\xA3\xC6\xF2\xE9\x98\xF6q\xF1\xEC\x0Ffu\xE8e\x8F\x9E\xA8\xFC",
        ),
    );
    type VTable = ISerializationOutputVTable;
    const THREADING: crate::NcAbiThreadingMode = crate::NcAbiThreadingMode::LocalOnly;
}
#[repr(transparent)]
///Borrowed Rust method wrapper for [`ISerializationOutput`].
pub struct ISerializationOutputWrapper {
    /// Object and method-table pointers borrowed from the caller's live handle.
    __nc_pointer: crate::ComInterfacePointer<ISerializationOutputAbi>,
}
unsafe impl crate::ComRustInterface for ISerializationOutputAbi {
    type Wrapper = ISerializationOutputWrapper;
    const __NC_INTERFACE_CHAIN: &'static [crate::NcInterfaceId] = &Self::INTERFACE_CHAIN;
    fn __nc_wrapper_ref(
        __nc_pointer: &crate::ComInterfacePointer<Self>,
    ) -> &Self::Wrapper {
        unsafe {
            &*(::core::ptr::from_ref(__nc_pointer) as *const ISerializationOutputWrapper)
        }
    }
    fn __nc_wrapper_mut(
        __nc_pointer: &mut crate::ComInterfacePointer<Self>,
    ) -> &mut Self::Wrapper {
        unsafe {
            &mut *(::core::ptr::from_mut(__nc_pointer)
                as *mut ISerializationOutputWrapper)
        }
    }
}
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_arg_0, identity as __nc_this_0, identity as __nc_result_0,
        identity as __nc_out_0, identity as __nc_ok, identity as __nc_error,
        identity as __nc_ok_0, identity as __nc_error_0, identity as __nc_this_1,
        identity as __nc_result_1, identity as __nc_out_1, identity as __nc_ok_1,
        identity as __nc_error_1, identity as __nc_ok_2, identity as __nc_error_2,
        identity as __nc_ok_3, identity as __nc_error_3, identity as __nc_ok_4,
        identity as __nc_error_4,
    };
    impl ISerializationOutputWrapper {
        /// Reports the complete document length after successful finish.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:105:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationOutput::byte_len`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: u64` from the ABI out slot.
        pub fn byte_len(
            &self,
        ) -> crate::ComResult<::core::primitive::u64, crate::NcStatus> {
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    <::core::primitive::u64 as crate::ComValue>::AbiRepr,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_0.vtable)
                    .byte_len)(__nc_this_0.object, __nc_out_0.as_mut_ptr())
            };
            crate::ComResult::Ok({
                let __nc_result_0 = match unsafe {
                    __nc_out_0.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok) => __nc_ok,
                    ::core::result::Result::Err(__nc_error) => {
                        return crate::ComResult::Err(__nc_error);
                    }
                };
                match unsafe {
                    crate::decode_inline::<::core::primitive::u64>(__nc_result_0)
                } {
                    ::core::result::Result::Ok(__nc_ok_0) => __nc_ok_0,
                    ::core::result::Result::Err(__nc_error_0) => {
                        return crate::ComResult::Err(__nc_error_0.normalize_error());
                    }
                }
            })
        }
        /// Copies the complete document; insufficient capacity publishes no prefix.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:107:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationOutput::copy_to`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `output` supplies output storage for `:: core :: primitive :: u8` through [`crate::NcOutput`]. See its lifecycle contract for acquisition, preparation and publication.
        ///
        ///On success, returns `:: core :: primitive :: u64` from the ABI out slot.
        pub fn copy_to(
            &self,
            __nc_arg_0: crate::NcOutput<'_, ::core::primitive::u8>,
        ) -> crate::ComResult<::core::primitive::u64, crate::NcStatus> {
            let mut __nc_arg_0 = match __nc_arg_0.prepare() {
                ::core::result::Result::Ok(__nc_ok_1) => __nc_ok_1,
                ::core::result::Result::Err(__nc_error_1) => {
                    return crate::ComResult::Err(__nc_error_1.normalize_error());
                }
            };
            let mut __nc_out_1 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    <::core::primitive::u64 as crate::ComValue>::AbiRepr,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_1 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_1.vtable)
                    .copy_to)(
                    __nc_this_1.object,
                    __nc_arg_0.offset(),
                    __nc_arg_0.capacity(),
                    __nc_arg_0.as_mut_ptr(),
                    __nc_arg_0.written_ptr(),
                    __nc_out_1.as_mut_ptr(),
                )
            };
            let __nc_result_1 = crate::ComResult::Ok({
                let __nc_result_1 = match unsafe {
                    __nc_out_1.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok_3) => __nc_ok_3,
                    ::core::result::Result::Err(__nc_error_3) => {
                        return crate::ComResult::Err(__nc_error_3);
                    }
                };
                match unsafe {
                    crate::decode_inline::<::core::primitive::u64>(__nc_result_1)
                } {
                    ::core::result::Result::Ok(__nc_ok_4) => __nc_ok_4,
                    ::core::result::Result::Err(__nc_error_4) => {
                        return crate::ComResult::Err(__nc_error_4.normalize_error());
                    }
                }
            });
            let __nc_arg_0 = match unsafe { __nc_arg_0.acquire_from_call() } {
                ::core::result::Result::Ok(__nc_ok_2) => __nc_ok_2,
                ::core::result::Result::Err(__nc_error_2) => {
                    return crate::ComResult::Err(__nc_error_2.normalize_error());
                }
            };
            __nc_arg_0.publish();
            __nc_result_1
        }
    }
};
impl ISerializationOutputAbi {
    /// Distinct projections in derived-first, declared-parent order.
    /// Shared ancestors occur once; repeated identities must have the same ABI.
    pub const INTERFACE_CHAIN: [crate::NcInterfaceId; 1usize] = [
        <Self as crate::ComInterface>::INTERFACE_ID,
    ];
}
impl ISerializationOutputAbi {
    #[doc(hidden)]
    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [
        164u8, 77u8, 77u8, 99u8, 78u8, 176u8, 88u8, 27u8, 123u8, 3u8, 0u8, 154u8, 246u8,
        6u8, 38u8, 201u8, 42u8, 237u8, 194u8, 109u8, 36u8, 51u8, 183u8, 175u8, 223u8,
        23u8, 144u8, 44u8, 71u8, 25u8, 72u8, 143u8,
    ];
}
const _: () = {
    ::core::assert!(
        < ::core::primitive::u8 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
};
/// One serialization plugin bundles its enabled codecs, with NCB always available.
/// IDL source: `neocogi/com/serialization/formats.ncidl:119:11` (module `neocogi.com.serialization`).
pub trait ISerializationPlugin {
    /// Returns the unconditional default NCB format factory.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:121:8` (module `neocogi.com.serialization`).
    fn default_format(
        &self,
    ) -> crate::ComResult<crate::ComArc<self::ISerializationFormatAbi>, crate::NcStatus>;
    /// Selects ncb or json. Disabled and unknown names return NC_E_NOINTERFACE.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:123:8` (module `neocogi.com.serialization`).
    fn format(
        &self,
        name: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
    ) -> crate::ComResult<crate::ComArc<self::ISerializationFormatAbi>, crate::NcStatus>;
}
///Interface marker for [`ISerializationPlugin`]; handles carry its object/table pair.
pub struct ISerializationPluginAbi {
    _never: ::core::convert::Infallible,
    _worker_traits: ::core::marker::PhantomData<*mut ()>,
}
unsafe impl<__NcSource: ?Sized> crate::__NcSupportedBy<__NcSource>
for ISerializationPluginAbi {}
#[repr(C)]
///C-compatible vtable for [`ISerializationPlugin`].
pub struct ISerializationPluginVTable {
    /// Common exact interface identity.
    pub unknown: crate::IUnknownVTable,
    /// Returns the unconditional default NCB format factory.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:121:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationPlugin::default_format`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `crate :: NcRawSharedOwner < self :: ISerializationFormatAbi >` for `crate :: ComArc < self :: ISerializationFormatAbi >`. The caller receives one shared owner and releases it when finished.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub default_format: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            crate::NcRawSharedOwner<self::ISerializationFormatAbi>,
            crate::NcStatus,
        >,
    ),
    /// Selects ncb or json. Disabled and unknown names return NC_E_NOINTERFACE.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:123:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationPlugin::format`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `name` uses ABI storage `* const < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcCopyFromBufferOffset < '_ , :: core :: primitive :: u8 >`. Supply the offset, length and pointer to aligned storage holding valid wire elements that remain live and immutable for the call. An empty buffer may use a null pointer.
    ///
    ///The success payload is `crate :: NcRawSharedOwner < self :: ISerializationFormatAbi >` for `crate :: ComArc < self :: ISerializationFormatAbi >`. The caller receives one shared owner and releases it when finished.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub format: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_offset: ::core::primitive::u64,
        __nc_arg_0_len: ::core::primitive::u64,
        __nc_arg_0_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ValueResult<
            crate::NcRawSharedOwner<self::ISerializationFormatAbi>,
            crate::NcStatus,
        >,
    ),
}
unsafe impl crate::ComInterface for ISerializationPluginAbi {
    const INTERFACE_ID: crate::NcInterfaceId = crate::NcInterfaceId::new(
        crate::NcGuid {
            data1: 2947607689u32,
            data2: 56026u16,
            data3: 22309u16,
            data4: [151u8, 196u8, 39u8, 112u8, 37u8, 75u8, 55u8, 139u8],
        },
        crate::NcAbiDigest::from_static(
            b"\x97=\xD6]\xCE\xCC\x0F\xCCQ\x1EV\xA2[P\x06\xAF[\xDA\xB1xE\x1B\xFB\xF7\xD4]\xAFLh_\x1D\x92",
        ),
    );
    type VTable = ISerializationPluginVTable;
    const THREADING: crate::NcAbiThreadingMode = crate::NcAbiThreadingMode::LocalOnly;
}
#[repr(transparent)]
///Borrowed Rust method wrapper for [`ISerializationPlugin`].
pub struct ISerializationPluginWrapper {
    /// Object and method-table pointers borrowed from the caller's live handle.
    __nc_pointer: crate::ComInterfacePointer<ISerializationPluginAbi>,
}
unsafe impl crate::ComRustInterface for ISerializationPluginAbi {
    type Wrapper = ISerializationPluginWrapper;
    const __NC_INTERFACE_CHAIN: &'static [crate::NcInterfaceId] = &Self::INTERFACE_CHAIN;
    fn __nc_wrapper_ref(
        __nc_pointer: &crate::ComInterfacePointer<Self>,
    ) -> &Self::Wrapper {
        unsafe {
            &*(::core::ptr::from_ref(__nc_pointer) as *const ISerializationPluginWrapper)
        }
    }
    fn __nc_wrapper_mut(
        __nc_pointer: &mut crate::ComInterfacePointer<Self>,
    ) -> &mut Self::Wrapper {
        unsafe {
            &mut *(::core::ptr::from_mut(__nc_pointer)
                as *mut ISerializationPluginWrapper)
        }
    }
}
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_arg_0, identity as __nc_this_0, identity as __nc_result_0,
        identity as __nc_out_0, identity as __nc_ok, identity as __nc_error,
        identity as __nc_ok_0, identity as __nc_error_0, identity as __nc_this_1,
        identity as __nc_result_1, identity as __nc_out_1, identity as __nc_ok_1,
        identity as __nc_error_1, identity as __nc_ok_2, identity as __nc_error_2,
        identity as __nc_ok_3, identity as __nc_error_3,
    };
    impl ISerializationPluginWrapper {
        /// Returns the unconditional default NCB format factory.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:121:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationPlugin::default_format`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `crate :: ComArc < self :: ISerializationFormatAbi >`. The caller receives one shared owner and releases it when finished.
        pub fn default_format(
            &self,
        ) -> crate::ComResult<
            crate::ComArc<self::ISerializationFormatAbi>,
            crate::NcStatus,
        > {
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    crate::NcRawSharedOwner<self::ISerializationFormatAbi>,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_0.vtable)
                    .default_format)(__nc_this_0.object, __nc_out_0.as_mut_ptr())
            };
            crate::ComResult::Ok({
                let __nc_result_0 = match unsafe { __nc_out_0.assume_init().take() } {
                    ::core::result::Result::Ok(__nc_ok) => __nc_ok,
                    ::core::result::Result::Err(__nc_error) => {
                        return crate::ComResult::Err(__nc_error);
                    }
                };
                match unsafe { crate::ComArc::try_from_raw(__nc_result_0) } {
                    ::core::result::Result::Ok(__nc_ok_0) => __nc_ok_0,
                    ::core::result::Result::Err(__nc_error_0) => {
                        return crate::ComResult::Err(__nc_error_0.normalize_error());
                    }
                }
            })
        }
        /// Selects ncb or json. Disabled and unknown names return NC_E_NOINTERFACE.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:123:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationPlugin::format`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `name` is passed as a safe readable `:: core :: primitive :: u8` buffer plus offset.
        ///
        ///On success, returns `crate :: ComArc < self :: ISerializationFormatAbi >`. The caller receives one shared owner and releases it when finished.
        pub fn format(
            &self,
            __nc_arg_0: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
        ) -> crate::ComResult<
            crate::ComArc<self::ISerializationFormatAbi>,
            crate::NcStatus,
        > {
            let __nc_arg_0 = match crate::EncodedInput::new(__nc_arg_0) {
                ::core::result::Result::Ok(__nc_ok_1) => __nc_ok_1,
                ::core::result::Result::Err(__nc_error_1) => {
                    return crate::ComResult::Err(__nc_error_1.normalize_error());
                }
            };
            let mut __nc_out_1 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    crate::NcRawSharedOwner<self::ISerializationFormatAbi>,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_1 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_1.vtable)
                    .format)(
                    __nc_this_1.object,
                    __nc_arg_0.offset(),
                    __nc_arg_0.len(),
                    __nc_arg_0.as_ptr(),
                    __nc_out_1.as_mut_ptr(),
                )
            };
            crate::ComResult::Ok({
                let __nc_result_1 = match unsafe { __nc_out_1.assume_init().take() } {
                    ::core::result::Result::Ok(__nc_ok_2) => __nc_ok_2,
                    ::core::result::Result::Err(__nc_error_2) => {
                        return crate::ComResult::Err(__nc_error_2);
                    }
                };
                match unsafe { crate::ComArc::try_from_raw(__nc_result_1) } {
                    ::core::result::Result::Ok(__nc_ok_3) => __nc_ok_3,
                    ::core::result::Result::Err(__nc_error_3) => {
                        return crate::ComResult::Err(__nc_error_3.normalize_error());
                    }
                }
            })
        }
    }
};
impl ISerializationPluginAbi {
    /// Distinct projections in derived-first, declared-parent order.
    /// Shared ancestors occur once; repeated identities must have the same ABI.
    pub const INTERFACE_CHAIN: [crate::NcInterfaceId; 1usize] = [
        <Self as crate::ComInterface>::INTERFACE_ID,
    ];
}
impl ISerializationPluginAbi {
    #[doc(hidden)]
    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [
        45u8, 36u8, 254u8, 102u8, 204u8, 127u8, 149u8, 183u8, 248u8, 30u8, 206u8, 146u8,
        116u8, 222u8, 145u8, 97u8, 238u8, 217u8, 47u8, 197u8, 180u8, 122u8, 183u8, 25u8,
        12u8, 227u8, 157u8, 144u8, 233u8, 104u8, 129u8, 44u8,
    ];
}
const _: () = {
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::bool as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u8 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u16 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u32 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u64 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::i8 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::i16 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::i32 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::i64 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::f32 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::f64 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u8 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::bool as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u32 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u8 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u32 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u32 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < ::core::primitive::u32 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < ::core::primitive::u8 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < ::core::primitive::bool as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < crate ::NcStatus as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < ::core::primitive::u8 as crate ::ComValue > ::INLINE,
        "matched ABI requires an inline codec"
    );
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
/// A mutable format session. Failures poison it; finish commits one complete document.
/// IDL source: `neocogi/com/serialization/formats.ncidl:2:11` (module `neocogi.com.serialization`).
pub trait ISerializer {
    /// Writes a unit value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:4:8` (module `neocogi.com.serialization`).
    fn serialize_unit(&mut self) -> crate::ComResult<(), crate::NcStatus>;
    /// Writes a bool value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:6:8` (module `neocogi.com.serialization`).
    fn serialize_bool(
        &mut self,
        value: ::core::primitive::bool,
    ) -> crate::ComResult<(), crate::NcStatus>;
    /// Writes a u8 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:8:8` (module `neocogi.com.serialization`).
    fn serialize_u8(
        &mut self,
        value: ::core::primitive::u8,
    ) -> crate::ComResult<(), crate::NcStatus>;
    /// Writes a u16 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:10:8` (module `neocogi.com.serialization`).
    fn serialize_u16(
        &mut self,
        value: ::core::primitive::u16,
    ) -> crate::ComResult<(), crate::NcStatus>;
    /// Writes a u32 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:12:8` (module `neocogi.com.serialization`).
    fn serialize_u32(
        &mut self,
        value: ::core::primitive::u32,
    ) -> crate::ComResult<(), crate::NcStatus>;
    /// Writes a u64 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:14:8` (module `neocogi.com.serialization`).
    fn serialize_u64(
        &mut self,
        value: ::core::primitive::u64,
    ) -> crate::ComResult<(), crate::NcStatus>;
    /// Writes a i8 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:16:8` (module `neocogi.com.serialization`).
    fn serialize_i8(
        &mut self,
        value: ::core::primitive::i8,
    ) -> crate::ComResult<(), crate::NcStatus>;
    /// Writes a i16 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:18:8` (module `neocogi.com.serialization`).
    fn serialize_i16(
        &mut self,
        value: ::core::primitive::i16,
    ) -> crate::ComResult<(), crate::NcStatus>;
    /// Writes a i32 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:20:8` (module `neocogi.com.serialization`).
    fn serialize_i32(
        &mut self,
        value: ::core::primitive::i32,
    ) -> crate::ComResult<(), crate::NcStatus>;
    /// Writes a i64 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:22:8` (module `neocogi.com.serialization`).
    fn serialize_i64(
        &mut self,
        value: ::core::primitive::i64,
    ) -> crate::ComResult<(), crate::NcStatus>;
    /// Writes a f32 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:24:8` (module `neocogi.com.serialization`).
    fn serialize_f32(
        &mut self,
        value: ::core::primitive::f32,
    ) -> crate::ComResult<(), crate::NcStatus>;
    /// Writes a f64 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:26:8` (module `neocogi.com.serialization`).
    fn serialize_f64(
        &mut self,
        value: ::core::primitive::f64,
    ) -> crate::ComResult<(), crate::NcStatus>;
    /// Copies one UTF-8 string during this call.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:28:8` (module `neocogi.com.serialization`).
    fn serialize_string(
        &mut self,
        value: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
    ) -> crate::ComResult<(), crate::NcStatus>;
    /// Opens optional presence; the present child completes the option.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:30:8` (module `neocogi.com.serialization`).
    fn write_option(
        &mut self,
        present: ::core::primitive::bool,
    ) -> crate::ComResult<(), crate::NcStatus>;
    /// Opens a named record containing exactly fields members.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:32:8` (module `neocogi.com.serialization`).
    fn write_record(
        &mut self,
        fields: ::core::primitive::u32,
    ) -> crate::ComResult<(), crate::NcStatus>;
    /// Selects the next named field before writing its typed value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:34:8` (module `neocogi.com.serialization`).
    fn field(
        &mut self,
        name: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
    ) -> crate::ComResult<(), crate::NcStatus>;
    /// Opens a counted sequence. A nonempty sequence requires room for an immediate element in the writer's depth limit.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:36:8` (module `neocogi.com.serialization`).
    fn write_sequence(
        &mut self,
        length: ::core::primitive::u32,
    ) -> crate::ComResult<(), crate::NcStatus>;
    /// Opens a map; keys and values alternate for exactly pairs entries.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:38:8` (module `neocogi.com.serialization`).
    fn write_map(
        &mut self,
        pairs: ::core::primitive::u32,
    ) -> crate::ComResult<(), crate::NcStatus>;
    /// Writes a case identified by ordinal and name. A present payload completes the case.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:40:8` (module `neocogi.com.serialization`).
    fn write_variant(
        &mut self,
        index: ::core::primitive::u32,
        name: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
        has_payload: ::core::primitive::bool,
    ) -> crate::ComResult<(), crate::NcStatus>;
    /// Records a failure reported by the typed caller and returns its status.
    /// A failed session returns its first stored status.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:43:8` (module `neocogi.com.serialization`).
    fn fail(
        &mut self,
        status: crate::NcStatus,
        message: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
    ) -> crate::ComResult<(), crate::NcStatus>;
    /// Commits a complete document; repeated finish and further writes fail.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:45:8` (module `neocogi.com.serialization`).
    fn finish(&mut self) -> crate::ComResult<(), crate::NcStatus>;
}
///Interface marker for [`ISerializer`]; handles carry its object/table pair.
pub struct ISerializerAbi {
    _never: ::core::convert::Infallible,
    _worker_traits: ::core::marker::PhantomData<*mut ()>,
}
unsafe impl<__NcSource: ?Sized> crate::__NcSupportedBy<__NcSource> for ISerializerAbi {}
#[repr(C)]
///C-compatible vtable for [`ISerializer`].
pub struct ISerializerVTable {
    /// Common exact interface identity.
    pub unknown: crate::IUnknownVTable,
    /// Writes a unit value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:4:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_unit`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_unit: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Writes a bool value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:6:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_bool`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `value` uses ABI storage `< :: core :: primitive :: bool as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: bool`. Passed by value.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_bool: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0: <::core::primitive::bool as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Writes a u8 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:8:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_u8`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `value` uses ABI storage `< :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u8`. Passed by value.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_u8: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_0: <::core::primitive::u8 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Writes a u16 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:10:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_u16`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `value` uses ABI storage `< :: core :: primitive :: u16 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u16`. Passed by value.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_u16: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_1: <::core::primitive::u16 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Writes a u32 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:12:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_u32`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `value` uses ABI storage `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u32`. Passed by value.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_u32: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_2: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Writes a u64 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:14:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_u64`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `value` uses ABI storage `< :: core :: primitive :: u64 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u64`. Passed by value.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_u64: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_3: <::core::primitive::u64 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Writes a i8 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:16:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_i8`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `value` uses ABI storage `< :: core :: primitive :: i8 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: i8`. Passed by value.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_i8: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_4: <::core::primitive::i8 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Writes a i16 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:18:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_i16`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `value` uses ABI storage `< :: core :: primitive :: i16 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: i16`. Passed by value.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_i16: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_5: <::core::primitive::i16 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Writes a i32 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:20:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_i32`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `value` uses ABI storage `< :: core :: primitive :: i32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: i32`. Passed by value.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_i32: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_6: <::core::primitive::i32 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Writes a i64 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:22:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_i64`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `value` uses ABI storage `< :: core :: primitive :: i64 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: i64`. Passed by value.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_i64: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_7: <::core::primitive::i64 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Writes a f32 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:24:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_f32`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `value` uses ABI storage `< :: core :: primitive :: f32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: f32`. Passed by value.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_f32: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_8: <::core::primitive::f32 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Writes a f64 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:26:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_f64`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `value` uses ABI storage `< :: core :: primitive :: f64 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: f64`. Passed by value.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_f64: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_9: <::core::primitive::f64 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Copies one UTF-8 string during this call.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:28:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_string`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `value` uses ABI storage `* const < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcCopyFromBufferOffset < '_ , :: core :: primitive :: u8 >`. Supply the offset, length and pointer to aligned storage holding valid wire elements that remain live and immutable for the call. An empty buffer may use a null pointer.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_string: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_10_offset: ::core::primitive::u64,
        __nc_arg_0_10_len: ::core::primitive::u64,
        __nc_arg_0_10_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Opens optional presence; the present child completes the option.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:30:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::write_option`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `present` uses ABI storage `< :: core :: primitive :: bool as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: bool`. Passed by value.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub write_option: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_11: <::core::primitive::bool as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Opens a named record containing exactly fields members.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:32:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::write_record`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `fields` uses ABI storage `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u32`. Passed by value.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub write_record: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_12: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Selects the next named field before writing its typed value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:34:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::field`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `name` uses ABI storage `* const < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcCopyFromBufferOffset < '_ , :: core :: primitive :: u8 >`. Supply the offset, length and pointer to aligned storage holding valid wire elements that remain live and immutable for the call. An empty buffer may use a null pointer.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub field: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_13_offset: ::core::primitive::u64,
        __nc_arg_0_13_len: ::core::primitive::u64,
        __nc_arg_0_13_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Opens a counted sequence. A nonempty sequence requires room for an immediate element in the writer's depth limit.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:36:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::write_sequence`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `length` uses ABI storage `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u32`. Passed by value.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub write_sequence: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_14: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Opens a map; keys and values alternate for exactly pairs entries.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:38:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::write_map`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `pairs` uses ABI storage `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u32`. Passed by value.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub write_map: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_15: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Writes a case identified by ordinal and name. A present payload completes the case.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:40:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::write_variant`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `index` uses ABI storage `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u32`. Passed by value.
    ///- `name` uses ABI storage `* const < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcCopyFromBufferOffset < '_ , :: core :: primitive :: u8 >`. Supply the offset, length and pointer to aligned storage holding valid wire elements that remain live and immutable for the call. An empty buffer may use a null pointer.
    ///- `has_payload` uses ABI storage `< :: core :: primitive :: bool as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: bool`. Passed by value.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub write_variant: unsafe extern "C" fn(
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
    ),
    /// Records a failure reported by the typed caller and returns its status.
    /// A failed session returns its first stored status.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:43:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::fail`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///- `status` uses ABI storage `< crate :: NcStatus as crate :: ComValue > :: AbiRepr` for `crate :: NcStatus`. Passed by value.
    ///- `message` uses ABI storage `* const < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcCopyFromBufferOffset < '_ , :: core :: primitive :: u8 >`. Supply the offset, length and pointer to aligned storage holding valid wire elements that remain live and immutable for the call. An empty buffer may use a null pointer.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub fail: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_17: <crate::NcStatus as crate::ComValue>::AbiRepr,
        __nc_arg_1_0_offset: ::core::primitive::u64,
        __nc_arg_1_0_len: ::core::primitive::u64,
        __nc_arg_1_0_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Commits a complete document; repeated finish and further writes fail.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:45:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::finish`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub finish: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
}
unsafe impl crate::ComInterface for ISerializerAbi {
    const INTERFACE_ID: crate::NcInterfaceId = crate::NcInterfaceId::new(
        crate::NcGuid {
            data1: 1280412527u32,
            data2: 27648u16,
            data3: 22052u16,
            data4: [170u8, 83u8, 45u8, 140u8, 69u8, 140u8, 91u8, 193u8],
        },
        crate::NcAbiDigest::from_static(
            b"J\xFB\xB0\x03%\xF5C\x9A\x98CJ\x89\x05\x91\x0F>{\x93\xF7v\x14\xC7A/\x81\xAC\xF2\x0B\xEB\xC7\xADa",
        ),
    );
    type VTable = ISerializerVTable;
    const THREADING: crate::NcAbiThreadingMode = crate::NcAbiThreadingMode::LocalOnly;
}
#[repr(transparent)]
///Borrowed Rust method wrapper for [`ISerializer`].
pub struct ISerializerWrapper {
    /// Object and method-table pointers borrowed from the caller's live handle.
    __nc_pointer: crate::ComInterfacePointer<ISerializerAbi>,
}
unsafe impl crate::ComRustInterface for ISerializerAbi {
    type Wrapper = ISerializerWrapper;
    const __NC_INTERFACE_CHAIN: &'static [crate::NcInterfaceId] = &Self::INTERFACE_CHAIN;
    fn __nc_wrapper_ref(
        __nc_pointer: &crate::ComInterfacePointer<Self>,
    ) -> &Self::Wrapper {
        unsafe { &*(::core::ptr::from_ref(__nc_pointer) as *const ISerializerWrapper) }
    }
    fn __nc_wrapper_mut(
        __nc_pointer: &mut crate::ComInterfacePointer<Self>,
    ) -> &mut Self::Wrapper {
        unsafe { &mut *(::core::ptr::from_mut(__nc_pointer) as *mut ISerializerWrapper) }
    }
}
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_arg_0, identity as __nc_arg_0_0, identity as __nc_arg_0_1,
        identity as __nc_arg_0_2, identity as __nc_arg_0_3, identity as __nc_arg_0_4,
        identity as __nc_arg_0_5, identity as __nc_arg_0_6, identity as __nc_arg_0_7,
        identity as __nc_arg_0_8, identity as __nc_arg_0_9, identity as __nc_arg_0_10,
        identity as __nc_arg_0_11, identity as __nc_arg_0_12, identity as __nc_arg_0_13,
        identity as __nc_arg_0_14, identity as __nc_arg_0_15, identity as __nc_arg_0_16,
        identity as __nc_arg_1, identity as __nc_arg_2, identity as __nc_arg_0_17,
        identity as __nc_arg_1_0, identity as __nc_this_0, identity as __nc_result_0,
        identity as __nc_out_0, identity as __nc_ok, identity as __nc_error,
        identity as __nc_ok_0, identity as __nc_error_0, identity as __nc_this_1,
        identity as __nc_result_1, identity as __nc_out_1, identity as __nc_ok_1,
        identity as __nc_error_1, identity as __nc_ok_2, identity as __nc_error_2,
        identity as __nc_ok_3, identity as __nc_error_3, identity as __nc_this_2,
        identity as __nc_result_2, identity as __nc_out_2, identity as __nc_ok_4,
        identity as __nc_error_4, identity as __nc_ok_5, identity as __nc_error_5,
        identity as __nc_ok_6, identity as __nc_error_6, identity as __nc_this_3,
        identity as __nc_result_3, identity as __nc_out_3, identity as __nc_ok_7,
        identity as __nc_error_7, identity as __nc_ok_8, identity as __nc_error_8,
        identity as __nc_ok_9, identity as __nc_error_9, identity as __nc_this_4,
        identity as __nc_result_4, identity as __nc_out_4, identity as __nc_ok_10,
        identity as __nc_error_10, identity as __nc_ok_11, identity as __nc_error_11,
        identity as __nc_ok_12, identity as __nc_error_12, identity as __nc_this_5,
        identity as __nc_result_5, identity as __nc_out_5, identity as __nc_ok_13,
        identity as __nc_error_13, identity as __nc_ok_14, identity as __nc_error_14,
        identity as __nc_ok_15, identity as __nc_error_15, identity as __nc_this_6,
        identity as __nc_result_6, identity as __nc_out_6, identity as __nc_ok_16,
        identity as __nc_error_16, identity as __nc_ok_17, identity as __nc_error_17,
        identity as __nc_ok_18, identity as __nc_error_18, identity as __nc_this_7,
        identity as __nc_result_7, identity as __nc_out_7, identity as __nc_ok_19,
        identity as __nc_error_19, identity as __nc_ok_20, identity as __nc_error_20,
        identity as __nc_ok_21, identity as __nc_error_21, identity as __nc_this_8,
        identity as __nc_result_8, identity as __nc_out_8, identity as __nc_ok_22,
        identity as __nc_error_22, identity as __nc_ok_23, identity as __nc_error_23,
        identity as __nc_ok_24, identity as __nc_error_24, identity as __nc_this_9,
        identity as __nc_result_9, identity as __nc_out_9, identity as __nc_ok_25,
        identity as __nc_error_25, identity as __nc_ok_26, identity as __nc_error_26,
        identity as __nc_ok_27, identity as __nc_error_27, identity as __nc_this_10,
        identity as __nc_result_10, identity as __nc_out_10, identity as __nc_ok_28,
        identity as __nc_error_28, identity as __nc_ok_29, identity as __nc_error_29,
        identity as __nc_ok_30, identity as __nc_error_30, identity as __nc_this_11,
        identity as __nc_result_11, identity as __nc_out_11, identity as __nc_ok_31,
        identity as __nc_error_31, identity as __nc_ok_32, identity as __nc_error_32,
        identity as __nc_ok_33, identity as __nc_error_33, identity as __nc_this_12,
        identity as __nc_result_12, identity as __nc_out_12, identity as __nc_ok_34,
        identity as __nc_error_34, identity as __nc_ok_35, identity as __nc_error_35,
        identity as __nc_ok_36, identity as __nc_error_36, identity as __nc_this_13,
        identity as __nc_result_13, identity as __nc_out_13, identity as __nc_ok_37,
        identity as __nc_error_37, identity as __nc_ok_38, identity as __nc_error_38,
        identity as __nc_ok_39, identity as __nc_error_39, identity as __nc_this_14,
        identity as __nc_result_14, identity as __nc_out_14, identity as __nc_ok_40,
        identity as __nc_error_40, identity as __nc_ok_41, identity as __nc_error_41,
        identity as __nc_ok_42, identity as __nc_error_42, identity as __nc_this_15,
        identity as __nc_result_15, identity as __nc_out_15, identity as __nc_ok_43,
        identity as __nc_error_43, identity as __nc_ok_44, identity as __nc_error_44,
        identity as __nc_ok_45, identity as __nc_error_45, identity as __nc_this_16,
        identity as __nc_result_16, identity as __nc_out_16, identity as __nc_ok_46,
        identity as __nc_error_46, identity as __nc_ok_47, identity as __nc_error_47,
        identity as __nc_ok_48, identity as __nc_error_48, identity as __nc_this_17,
        identity as __nc_result_17, identity as __nc_out_17, identity as __nc_ok_49,
        identity as __nc_error_49, identity as __nc_ok_50, identity as __nc_error_50,
        identity as __nc_ok_51, identity as __nc_error_51, identity as __nc_this_18,
        identity as __nc_result_18, identity as __nc_out_18, identity as __nc_ok_52,
        identity as __nc_error_52, identity as __nc_ok_53, identity as __nc_error_53,
        identity as __nc_ok_54, identity as __nc_error_54, identity as __nc_ok_55,
        identity as __nc_error_55, identity as __nc_ok_56, identity as __nc_error_56,
        identity as __nc_this_19, identity as __nc_result_19, identity as __nc_out_19,
        identity as __nc_ok_57, identity as __nc_error_57, identity as __nc_ok_58,
        identity as __nc_error_58, identity as __nc_ok_59, identity as __nc_error_59,
        identity as __nc_ok_60, identity as __nc_error_60, identity as __nc_this_20,
        identity as __nc_result_20, identity as __nc_out_20, identity as __nc_ok_61,
        identity as __nc_error_61, identity as __nc_ok_62, identity as __nc_error_62,
    };
    impl ISerializerWrapper {
        /// Writes a unit value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:4:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_unit`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn serialize_unit(&mut self) -> crate::ComResult<(), crate::NcStatus> {
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_0.vtable)
                    .serialize_unit)(__nc_this_0.object, __nc_out_0.as_mut_ptr())
            };
            {
                let () = {
                    let __nc_result_0 = match unsafe {
                        __nc_out_0.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok) => __nc_ok,
                        ::core::result::Result::Err(__nc_error) => {
                            return crate::ComResult::Err(__nc_error);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_0) } {
                        ::core::result::Result::Ok(__nc_ok_0) => __nc_ok_0,
                        ::core::result::Result::Err(__nc_error_0) => {
                            return crate::ComResult::Err(__nc_error_0.normalize_error());
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Writes a bool value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:6:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_bool`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `value` is passed by value as `:: core :: primitive :: bool`.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn serialize_bool(
            &mut self,
            __nc_arg_0: ::core::primitive::bool,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let __nc_arg_0 = match crate::encode_inline(&__nc_arg_0) {
                ::core::result::Result::Ok(__nc_ok_1) => __nc_ok_1,
                ::core::result::Result::Err(__nc_error_1) => {
                    return crate::ComResult::Err(__nc_error_1.normalize_error());
                }
            };
            let mut __nc_out_1 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_1 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_1.vtable)
                    .serialize_bool)(
                    __nc_this_1.object,
                    __nc_arg_0,
                    __nc_out_1.as_mut_ptr(),
                )
            };
            {
                let () = {
                    let __nc_result_1 = match unsafe {
                        __nc_out_1.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_2) => __nc_ok_2,
                        ::core::result::Result::Err(__nc_error_2) => {
                            return crate::ComResult::Err(__nc_error_2);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_1) } {
                        ::core::result::Result::Ok(__nc_ok_3) => __nc_ok_3,
                        ::core::result::Result::Err(__nc_error_3) => {
                            return crate::ComResult::Err(__nc_error_3.normalize_error());
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Writes a u8 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:8:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_u8`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `value` is passed by value as `:: core :: primitive :: u8`.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn serialize_u8(
            &mut self,
            __nc_arg_0_0: ::core::primitive::u8,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let __nc_arg_0_0 = match crate::encode_inline(&__nc_arg_0_0) {
                ::core::result::Result::Ok(__nc_ok_4) => __nc_ok_4,
                ::core::result::Result::Err(__nc_error_4) => {
                    return crate::ComResult::Err(__nc_error_4.normalize_error());
                }
            };
            let mut __nc_out_2 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_2 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_2.vtable)
                    .serialize_u8)(
                    __nc_this_2.object,
                    __nc_arg_0_0,
                    __nc_out_2.as_mut_ptr(),
                )
            };
            {
                let () = {
                    let __nc_result_2 = match unsafe {
                        __nc_out_2.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_5) => __nc_ok_5,
                        ::core::result::Result::Err(__nc_error_5) => {
                            return crate::ComResult::Err(__nc_error_5);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_2) } {
                        ::core::result::Result::Ok(__nc_ok_6) => __nc_ok_6,
                        ::core::result::Result::Err(__nc_error_6) => {
                            return crate::ComResult::Err(__nc_error_6.normalize_error());
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Writes a u16 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:10:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_u16`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `value` is passed by value as `:: core :: primitive :: u16`.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn serialize_u16(
            &mut self,
            __nc_arg_0_1: ::core::primitive::u16,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let __nc_arg_0_1 = match crate::encode_inline(&__nc_arg_0_1) {
                ::core::result::Result::Ok(__nc_ok_7) => __nc_ok_7,
                ::core::result::Result::Err(__nc_error_7) => {
                    return crate::ComResult::Err(__nc_error_7.normalize_error());
                }
            };
            let mut __nc_out_3 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_3 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_3.vtable)
                    .serialize_u16)(
                    __nc_this_3.object,
                    __nc_arg_0_1,
                    __nc_out_3.as_mut_ptr(),
                )
            };
            {
                let () = {
                    let __nc_result_3 = match unsafe {
                        __nc_out_3.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_8) => __nc_ok_8,
                        ::core::result::Result::Err(__nc_error_8) => {
                            return crate::ComResult::Err(__nc_error_8);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_3) } {
                        ::core::result::Result::Ok(__nc_ok_9) => __nc_ok_9,
                        ::core::result::Result::Err(__nc_error_9) => {
                            return crate::ComResult::Err(__nc_error_9.normalize_error());
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Writes a u32 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:12:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_u32`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `value` is passed by value as `:: core :: primitive :: u32`.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn serialize_u32(
            &mut self,
            __nc_arg_0_2: ::core::primitive::u32,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let __nc_arg_0_2 = match crate::encode_inline(&__nc_arg_0_2) {
                ::core::result::Result::Ok(__nc_ok_10) => __nc_ok_10,
                ::core::result::Result::Err(__nc_error_10) => {
                    return crate::ComResult::Err(__nc_error_10.normalize_error());
                }
            };
            let mut __nc_out_4 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_4 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_4.vtable)
                    .serialize_u32)(
                    __nc_this_4.object,
                    __nc_arg_0_2,
                    __nc_out_4.as_mut_ptr(),
                )
            };
            {
                let () = {
                    let __nc_result_4 = match unsafe {
                        __nc_out_4.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_11) => __nc_ok_11,
                        ::core::result::Result::Err(__nc_error_11) => {
                            return crate::ComResult::Err(__nc_error_11);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_4) } {
                        ::core::result::Result::Ok(__nc_ok_12) => __nc_ok_12,
                        ::core::result::Result::Err(__nc_error_12) => {
                            return crate::ComResult::Err(
                                __nc_error_12.normalize_error(),
                            );
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Writes a u64 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:14:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_u64`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `value` is passed by value as `:: core :: primitive :: u64`.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn serialize_u64(
            &mut self,
            __nc_arg_0_3: ::core::primitive::u64,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let __nc_arg_0_3 = match crate::encode_inline(&__nc_arg_0_3) {
                ::core::result::Result::Ok(__nc_ok_13) => __nc_ok_13,
                ::core::result::Result::Err(__nc_error_13) => {
                    return crate::ComResult::Err(__nc_error_13.normalize_error());
                }
            };
            let mut __nc_out_5 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_5 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_5.vtable)
                    .serialize_u64)(
                    __nc_this_5.object,
                    __nc_arg_0_3,
                    __nc_out_5.as_mut_ptr(),
                )
            };
            {
                let () = {
                    let __nc_result_5 = match unsafe {
                        __nc_out_5.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_14) => __nc_ok_14,
                        ::core::result::Result::Err(__nc_error_14) => {
                            return crate::ComResult::Err(__nc_error_14);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_5) } {
                        ::core::result::Result::Ok(__nc_ok_15) => __nc_ok_15,
                        ::core::result::Result::Err(__nc_error_15) => {
                            return crate::ComResult::Err(
                                __nc_error_15.normalize_error(),
                            );
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Writes a i8 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:16:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_i8`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `value` is passed by value as `:: core :: primitive :: i8`.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn serialize_i8(
            &mut self,
            __nc_arg_0_4: ::core::primitive::i8,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let __nc_arg_0_4 = match crate::encode_inline(&__nc_arg_0_4) {
                ::core::result::Result::Ok(__nc_ok_16) => __nc_ok_16,
                ::core::result::Result::Err(__nc_error_16) => {
                    return crate::ComResult::Err(__nc_error_16.normalize_error());
                }
            };
            let mut __nc_out_6 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_6 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_6.vtable)
                    .serialize_i8)(
                    __nc_this_6.object,
                    __nc_arg_0_4,
                    __nc_out_6.as_mut_ptr(),
                )
            };
            {
                let () = {
                    let __nc_result_6 = match unsafe {
                        __nc_out_6.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_17) => __nc_ok_17,
                        ::core::result::Result::Err(__nc_error_17) => {
                            return crate::ComResult::Err(__nc_error_17);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_6) } {
                        ::core::result::Result::Ok(__nc_ok_18) => __nc_ok_18,
                        ::core::result::Result::Err(__nc_error_18) => {
                            return crate::ComResult::Err(
                                __nc_error_18.normalize_error(),
                            );
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Writes a i16 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:18:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_i16`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `value` is passed by value as `:: core :: primitive :: i16`.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn serialize_i16(
            &mut self,
            __nc_arg_0_5: ::core::primitive::i16,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let __nc_arg_0_5 = match crate::encode_inline(&__nc_arg_0_5) {
                ::core::result::Result::Ok(__nc_ok_19) => __nc_ok_19,
                ::core::result::Result::Err(__nc_error_19) => {
                    return crate::ComResult::Err(__nc_error_19.normalize_error());
                }
            };
            let mut __nc_out_7 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_7 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_7.vtable)
                    .serialize_i16)(
                    __nc_this_7.object,
                    __nc_arg_0_5,
                    __nc_out_7.as_mut_ptr(),
                )
            };
            {
                let () = {
                    let __nc_result_7 = match unsafe {
                        __nc_out_7.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_20) => __nc_ok_20,
                        ::core::result::Result::Err(__nc_error_20) => {
                            return crate::ComResult::Err(__nc_error_20);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_7) } {
                        ::core::result::Result::Ok(__nc_ok_21) => __nc_ok_21,
                        ::core::result::Result::Err(__nc_error_21) => {
                            return crate::ComResult::Err(
                                __nc_error_21.normalize_error(),
                            );
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Writes a i32 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:20:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_i32`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `value` is passed by value as `:: core :: primitive :: i32`.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn serialize_i32(
            &mut self,
            __nc_arg_0_6: ::core::primitive::i32,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let __nc_arg_0_6 = match crate::encode_inline(&__nc_arg_0_6) {
                ::core::result::Result::Ok(__nc_ok_22) => __nc_ok_22,
                ::core::result::Result::Err(__nc_error_22) => {
                    return crate::ComResult::Err(__nc_error_22.normalize_error());
                }
            };
            let mut __nc_out_8 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_8 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_8.vtable)
                    .serialize_i32)(
                    __nc_this_8.object,
                    __nc_arg_0_6,
                    __nc_out_8.as_mut_ptr(),
                )
            };
            {
                let () = {
                    let __nc_result_8 = match unsafe {
                        __nc_out_8.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_23) => __nc_ok_23,
                        ::core::result::Result::Err(__nc_error_23) => {
                            return crate::ComResult::Err(__nc_error_23);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_8) } {
                        ::core::result::Result::Ok(__nc_ok_24) => __nc_ok_24,
                        ::core::result::Result::Err(__nc_error_24) => {
                            return crate::ComResult::Err(
                                __nc_error_24.normalize_error(),
                            );
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Writes a i64 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:22:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_i64`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `value` is passed by value as `:: core :: primitive :: i64`.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn serialize_i64(
            &mut self,
            __nc_arg_0_7: ::core::primitive::i64,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let __nc_arg_0_7 = match crate::encode_inline(&__nc_arg_0_7) {
                ::core::result::Result::Ok(__nc_ok_25) => __nc_ok_25,
                ::core::result::Result::Err(__nc_error_25) => {
                    return crate::ComResult::Err(__nc_error_25.normalize_error());
                }
            };
            let mut __nc_out_9 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_9 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_9.vtable)
                    .serialize_i64)(
                    __nc_this_9.object,
                    __nc_arg_0_7,
                    __nc_out_9.as_mut_ptr(),
                )
            };
            {
                let () = {
                    let __nc_result_9 = match unsafe {
                        __nc_out_9.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_26) => __nc_ok_26,
                        ::core::result::Result::Err(__nc_error_26) => {
                            return crate::ComResult::Err(__nc_error_26);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_9) } {
                        ::core::result::Result::Ok(__nc_ok_27) => __nc_ok_27,
                        ::core::result::Result::Err(__nc_error_27) => {
                            return crate::ComResult::Err(
                                __nc_error_27.normalize_error(),
                            );
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Writes a f32 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:24:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_f32`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `value` is passed by value as `:: core :: primitive :: f32`.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn serialize_f32(
            &mut self,
            __nc_arg_0_8: ::core::primitive::f32,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let __nc_arg_0_8 = match crate::encode_inline(&__nc_arg_0_8) {
                ::core::result::Result::Ok(__nc_ok_28) => __nc_ok_28,
                ::core::result::Result::Err(__nc_error_28) => {
                    return crate::ComResult::Err(__nc_error_28.normalize_error());
                }
            };
            let mut __nc_out_10 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_10 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_10.vtable)
                    .serialize_f32)(
                    __nc_this_10.object,
                    __nc_arg_0_8,
                    __nc_out_10.as_mut_ptr(),
                )
            };
            {
                let () = {
                    let __nc_result_10 = match unsafe {
                        __nc_out_10.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_29) => __nc_ok_29,
                        ::core::result::Result::Err(__nc_error_29) => {
                            return crate::ComResult::Err(__nc_error_29);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_10) } {
                        ::core::result::Result::Ok(__nc_ok_30) => __nc_ok_30,
                        ::core::result::Result::Err(__nc_error_30) => {
                            return crate::ComResult::Err(
                                __nc_error_30.normalize_error(),
                            );
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Writes a f64 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:26:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_f64`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `value` is passed by value as `:: core :: primitive :: f64`.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn serialize_f64(
            &mut self,
            __nc_arg_0_9: ::core::primitive::f64,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let __nc_arg_0_9 = match crate::encode_inline(&__nc_arg_0_9) {
                ::core::result::Result::Ok(__nc_ok_31) => __nc_ok_31,
                ::core::result::Result::Err(__nc_error_31) => {
                    return crate::ComResult::Err(__nc_error_31.normalize_error());
                }
            };
            let mut __nc_out_11 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_11 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_11.vtable)
                    .serialize_f64)(
                    __nc_this_11.object,
                    __nc_arg_0_9,
                    __nc_out_11.as_mut_ptr(),
                )
            };
            {
                let () = {
                    let __nc_result_11 = match unsafe {
                        __nc_out_11.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_32) => __nc_ok_32,
                        ::core::result::Result::Err(__nc_error_32) => {
                            return crate::ComResult::Err(__nc_error_32);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_11) } {
                        ::core::result::Result::Ok(__nc_ok_33) => __nc_ok_33,
                        ::core::result::Result::Err(__nc_error_33) => {
                            return crate::ComResult::Err(
                                __nc_error_33.normalize_error(),
                            );
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Copies one UTF-8 string during this call.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:28:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_string`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `value` is passed as a safe readable `:: core :: primitive :: u8` buffer plus offset.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn serialize_string(
            &mut self,
            __nc_arg_0_10: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let __nc_arg_0_10 = match crate::EncodedInput::new(__nc_arg_0_10) {
                ::core::result::Result::Ok(__nc_ok_34) => __nc_ok_34,
                ::core::result::Result::Err(__nc_error_34) => {
                    return crate::ComResult::Err(__nc_error_34.normalize_error());
                }
            };
            let mut __nc_out_12 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_12 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_12.vtable)
                    .serialize_string)(
                    __nc_this_12.object,
                    __nc_arg_0_10.offset(),
                    __nc_arg_0_10.len(),
                    __nc_arg_0_10.as_ptr(),
                    __nc_out_12.as_mut_ptr(),
                )
            };
            {
                let () = {
                    let __nc_result_12 = match unsafe {
                        __nc_out_12.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_35) => __nc_ok_35,
                        ::core::result::Result::Err(__nc_error_35) => {
                            return crate::ComResult::Err(__nc_error_35);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_12) } {
                        ::core::result::Result::Ok(__nc_ok_36) => __nc_ok_36,
                        ::core::result::Result::Err(__nc_error_36) => {
                            return crate::ComResult::Err(
                                __nc_error_36.normalize_error(),
                            );
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Opens optional presence; the present child completes the option.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:30:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::write_option`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `present` is passed by value as `:: core :: primitive :: bool`.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn write_option(
            &mut self,
            __nc_arg_0_11: ::core::primitive::bool,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let __nc_arg_0_11 = match crate::encode_inline(&__nc_arg_0_11) {
                ::core::result::Result::Ok(__nc_ok_37) => __nc_ok_37,
                ::core::result::Result::Err(__nc_error_37) => {
                    return crate::ComResult::Err(__nc_error_37.normalize_error());
                }
            };
            let mut __nc_out_13 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_13 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_13.vtable)
                    .write_option)(
                    __nc_this_13.object,
                    __nc_arg_0_11,
                    __nc_out_13.as_mut_ptr(),
                )
            };
            {
                let () = {
                    let __nc_result_13 = match unsafe {
                        __nc_out_13.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_38) => __nc_ok_38,
                        ::core::result::Result::Err(__nc_error_38) => {
                            return crate::ComResult::Err(__nc_error_38);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_13) } {
                        ::core::result::Result::Ok(__nc_ok_39) => __nc_ok_39,
                        ::core::result::Result::Err(__nc_error_39) => {
                            return crate::ComResult::Err(
                                __nc_error_39.normalize_error(),
                            );
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Opens a named record containing exactly fields members.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:32:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::write_record`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `fields` is passed by value as `:: core :: primitive :: u32`.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn write_record(
            &mut self,
            __nc_arg_0_12: ::core::primitive::u32,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let __nc_arg_0_12 = match crate::encode_inline(&__nc_arg_0_12) {
                ::core::result::Result::Ok(__nc_ok_40) => __nc_ok_40,
                ::core::result::Result::Err(__nc_error_40) => {
                    return crate::ComResult::Err(__nc_error_40.normalize_error());
                }
            };
            let mut __nc_out_14 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_14 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_14.vtable)
                    .write_record)(
                    __nc_this_14.object,
                    __nc_arg_0_12,
                    __nc_out_14.as_mut_ptr(),
                )
            };
            {
                let () = {
                    let __nc_result_14 = match unsafe {
                        __nc_out_14.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_41) => __nc_ok_41,
                        ::core::result::Result::Err(__nc_error_41) => {
                            return crate::ComResult::Err(__nc_error_41);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_14) } {
                        ::core::result::Result::Ok(__nc_ok_42) => __nc_ok_42,
                        ::core::result::Result::Err(__nc_error_42) => {
                            return crate::ComResult::Err(
                                __nc_error_42.normalize_error(),
                            );
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Selects the next named field before writing its typed value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:34:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::field`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `name` is passed as a safe readable `:: core :: primitive :: u8` buffer plus offset.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn field(
            &mut self,
            __nc_arg_0_13: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let __nc_arg_0_13 = match crate::EncodedInput::new(__nc_arg_0_13) {
                ::core::result::Result::Ok(__nc_ok_43) => __nc_ok_43,
                ::core::result::Result::Err(__nc_error_43) => {
                    return crate::ComResult::Err(__nc_error_43.normalize_error());
                }
            };
            let mut __nc_out_15 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_15 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_15.vtable)
                    .field)(
                    __nc_this_15.object,
                    __nc_arg_0_13.offset(),
                    __nc_arg_0_13.len(),
                    __nc_arg_0_13.as_ptr(),
                    __nc_out_15.as_mut_ptr(),
                )
            };
            {
                let () = {
                    let __nc_result_15 = match unsafe {
                        __nc_out_15.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_44) => __nc_ok_44,
                        ::core::result::Result::Err(__nc_error_44) => {
                            return crate::ComResult::Err(__nc_error_44);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_15) } {
                        ::core::result::Result::Ok(__nc_ok_45) => __nc_ok_45,
                        ::core::result::Result::Err(__nc_error_45) => {
                            return crate::ComResult::Err(
                                __nc_error_45.normalize_error(),
                            );
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Opens a counted sequence. A nonempty sequence requires room for an immediate element in the writer's depth limit.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:36:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::write_sequence`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `length` is passed by value as `:: core :: primitive :: u32`.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn write_sequence(
            &mut self,
            __nc_arg_0_14: ::core::primitive::u32,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let __nc_arg_0_14 = match crate::encode_inline(&__nc_arg_0_14) {
                ::core::result::Result::Ok(__nc_ok_46) => __nc_ok_46,
                ::core::result::Result::Err(__nc_error_46) => {
                    return crate::ComResult::Err(__nc_error_46.normalize_error());
                }
            };
            let mut __nc_out_16 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_16 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_16.vtable)
                    .write_sequence)(
                    __nc_this_16.object,
                    __nc_arg_0_14,
                    __nc_out_16.as_mut_ptr(),
                )
            };
            {
                let () = {
                    let __nc_result_16 = match unsafe {
                        __nc_out_16.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_47) => __nc_ok_47,
                        ::core::result::Result::Err(__nc_error_47) => {
                            return crate::ComResult::Err(__nc_error_47);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_16) } {
                        ::core::result::Result::Ok(__nc_ok_48) => __nc_ok_48,
                        ::core::result::Result::Err(__nc_error_48) => {
                            return crate::ComResult::Err(
                                __nc_error_48.normalize_error(),
                            );
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Opens a map; keys and values alternate for exactly pairs entries.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:38:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::write_map`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `pairs` is passed by value as `:: core :: primitive :: u32`.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn write_map(
            &mut self,
            __nc_arg_0_15: ::core::primitive::u32,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let __nc_arg_0_15 = match crate::encode_inline(&__nc_arg_0_15) {
                ::core::result::Result::Ok(__nc_ok_49) => __nc_ok_49,
                ::core::result::Result::Err(__nc_error_49) => {
                    return crate::ComResult::Err(__nc_error_49.normalize_error());
                }
            };
            let mut __nc_out_17 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_17 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_17.vtable)
                    .write_map)(
                    __nc_this_17.object,
                    __nc_arg_0_15,
                    __nc_out_17.as_mut_ptr(),
                )
            };
            {
                let () = {
                    let __nc_result_17 = match unsafe {
                        __nc_out_17.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_50) => __nc_ok_50,
                        ::core::result::Result::Err(__nc_error_50) => {
                            return crate::ComResult::Err(__nc_error_50);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_17) } {
                        ::core::result::Result::Ok(__nc_ok_51) => __nc_ok_51,
                        ::core::result::Result::Err(__nc_error_51) => {
                            return crate::ComResult::Err(
                                __nc_error_51.normalize_error(),
                            );
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Writes a case identified by ordinal and name. A present payload completes the case.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:40:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::write_variant`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `index` is passed by value as `:: core :: primitive :: u32`.
        ///- `name` is passed as a safe readable `:: core :: primitive :: u8` buffer plus offset.
        ///- `has_payload` is passed by value as `:: core :: primitive :: bool`.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn write_variant(
            &mut self,
            __nc_arg_0_16: ::core::primitive::u32,
            __nc_arg_1: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
            __nc_arg_2: ::core::primitive::bool,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let __nc_arg_0_16 = match crate::encode_inline(&__nc_arg_0_16) {
                ::core::result::Result::Ok(__nc_ok_52) => __nc_ok_52,
                ::core::result::Result::Err(__nc_error_52) => {
                    return crate::ComResult::Err(__nc_error_52.normalize_error());
                }
            };
            let __nc_arg_1 = match crate::EncodedInput::new(__nc_arg_1) {
                ::core::result::Result::Ok(__nc_ok_53) => __nc_ok_53,
                ::core::result::Result::Err(__nc_error_53) => {
                    return crate::ComResult::Err(__nc_error_53.normalize_error());
                }
            };
            let __nc_arg_2 = match crate::encode_inline(&__nc_arg_2) {
                ::core::result::Result::Ok(__nc_ok_54) => __nc_ok_54,
                ::core::result::Result::Err(__nc_error_54) => {
                    return crate::ComResult::Err(__nc_error_54.normalize_error());
                }
            };
            let mut __nc_out_18 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_18 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_18.vtable)
                    .write_variant)(
                    __nc_this_18.object,
                    __nc_arg_0_16,
                    __nc_arg_1.offset(),
                    __nc_arg_1.len(),
                    __nc_arg_1.as_ptr(),
                    __nc_arg_2,
                    __nc_out_18.as_mut_ptr(),
                )
            };
            {
                let () = {
                    let __nc_result_18 = match unsafe {
                        __nc_out_18.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_55) => __nc_ok_55,
                        ::core::result::Result::Err(__nc_error_55) => {
                            return crate::ComResult::Err(__nc_error_55);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_18) } {
                        ::core::result::Result::Ok(__nc_ok_56) => __nc_ok_56,
                        ::core::result::Result::Err(__nc_error_56) => {
                            return crate::ComResult::Err(
                                __nc_error_56.normalize_error(),
                            );
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Records a failure reported by the typed caller and returns its status.
        /// A failed session returns its first stored status.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:43:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::fail`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `status` is passed by value as `crate :: NcStatus`.
        ///- `message` is passed as a safe readable `:: core :: primitive :: u8` buffer plus offset.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn fail(
            &mut self,
            __nc_arg_0_17: crate::NcStatus,
            __nc_arg_1_0: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let __nc_arg_0_17 = match crate::encode_inline(&__nc_arg_0_17) {
                ::core::result::Result::Ok(__nc_ok_57) => __nc_ok_57,
                ::core::result::Result::Err(__nc_error_57) => {
                    return crate::ComResult::Err(__nc_error_57.normalize_error());
                }
            };
            let __nc_arg_1_0 = match crate::EncodedInput::new(__nc_arg_1_0) {
                ::core::result::Result::Ok(__nc_ok_58) => __nc_ok_58,
                ::core::result::Result::Err(__nc_error_58) => {
                    return crate::ComResult::Err(__nc_error_58.normalize_error());
                }
            };
            let mut __nc_out_19 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_19 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_19.vtable)
                    .fail)(
                    __nc_this_19.object,
                    __nc_arg_0_17,
                    __nc_arg_1_0.offset(),
                    __nc_arg_1_0.len(),
                    __nc_arg_1_0.as_ptr(),
                    __nc_out_19.as_mut_ptr(),
                )
            };
            {
                let () = {
                    let __nc_result_19 = match unsafe {
                        __nc_out_19.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_59) => __nc_ok_59,
                        ::core::result::Result::Err(__nc_error_59) => {
                            return crate::ComResult::Err(__nc_error_59);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_19) } {
                        ::core::result::Result::Ok(__nc_ok_60) => __nc_ok_60,
                        ::core::result::Result::Err(__nc_error_60) => {
                            return crate::ComResult::Err(
                                __nc_error_60.normalize_error(),
                            );
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Commits a complete document; repeated finish and further writes fail.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:45:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::finish`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn finish(&mut self) -> crate::ComResult<(), crate::NcStatus> {
            let mut __nc_out_20 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_20 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_20.vtable)
                    .finish)(__nc_this_20.object, __nc_out_20.as_mut_ptr())
            };
            {
                let () = {
                    let __nc_result_20 = match unsafe {
                        __nc_out_20.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_61) => __nc_ok_61,
                        ::core::result::Result::Err(__nc_error_61) => {
                            return crate::ComResult::Err(__nc_error_61);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_20) } {
                        ::core::result::Result::Ok(__nc_ok_62) => __nc_ok_62,
                        ::core::result::Result::Err(__nc_error_62) => {
                            return crate::ComResult::Err(
                                __nc_error_62.normalize_error(),
                            );
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
    }
};
impl ISerializerAbi {
    /// Distinct projections in derived-first, declared-parent order.
    /// Shared ancestors occur once; repeated identities must have the same ABI.
    pub const INTERFACE_CHAIN: [crate::NcInterfaceId; 1usize] = [
        <Self as crate::ComInterface>::INTERFACE_ID,
    ];
}
impl ISerializerAbi {
    #[doc(hidden)]
    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [
        238u8, 171u8, 153u8, 239u8, 196u8, 227u8, 171u8, 37u8, 158u8, 50u8, 214u8, 100u8,
        203u8, 53u8, 160u8, 111u8, 137u8, 238u8, 242u8, 48u8, 104u8, 27u8, 184u8, 103u8,
        229u8, 64u8, 14u8, 110u8, 68u8, 192u8, 246u8, 196u8,
    ];
}
