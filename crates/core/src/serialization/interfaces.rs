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
    14u8, 174u8, 2u8, 218u8, 220u8, 84u8, 42u8, 71u8, 167u8, 1u8, 189u8, 123u8, 154u8,
    46u8, 22u8, 33u8, 60u8, 20u8, 45u8, 249u8, 145u8, 194u8, 212u8, 167u8, 236u8, 139u8,
    22u8, 189u8, 1u8, 11u8, 38u8, 224u8,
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
/// IDL source: `neocogi/com/serialization/formats.ncidl:142:8` (module `neocogi.com.serialization`).
#[repr(C)]
pub struct DiagnosticInfo {
    /// Original failed operation's status, independent of the metadata call.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:144:5` (module `neocogi.com.serialization`).
    pub status: crate::NcStatus,
    /// Zero-based byte cursor/offset, or u64::MAX when unavailable.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:146:5` (module `neocogi.com.serialization`).
    pub byte_offset: ::core::primitive::u64,
    /// One-based source line, or zero when unavailable.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:148:5` (module `neocogi.com.serialization`).
    pub line: ::core::primitive::u32,
    /// One-based source column, or zero when unavailable.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:150:5` (module `neocogi.com.serialization`).
    pub column: ::core::primitive::u32,
    /// Diagnostic message's UTF-8 byte length.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:152:5` (module `neocogi.com.serialization`).
    pub message_len: ::core::primitive::u64,
    /// Logical field/index path's UTF-8 byte length.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:154:5` (module `neocogi.com.serialization`).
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
        fn __nc_require_inline<__NcInline: crate::ComInlineValue>() {}
        fn __nc_inline_fields() {
            __nc_require_inline::<crate::NcStatus>();
            __nc_require_inline::<::core::primitive::u64>();
            __nc_require_inline::<::core::primitive::u32>();
            __nc_require_inline::<::core::primitive::u32>();
            __nc_require_inline::<::core::primitive::u64>();
            __nc_require_inline::<::core::primitive::u64>();
        }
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
        const MAX_COST: ::core::option::Option<crate::ValueCost> = crate::ValueCost::aggregate(
            &[
                <crate::NcStatus as crate::ComValue>::MAX_COST,
                <::core::primitive::u64 as crate::ComValue>::MAX_COST,
                <::core::primitive::u32 as crate::ComValue>::MAX_COST,
                <::core::primitive::u32 as crate::ComValue>::MAX_COST,
                <::core::primitive::u64 as crate::ComValue>::MAX_COST,
                <::core::primitive::u64 as crate::ComValue>::MAX_COST,
            ],
        );
        type AbiRepr = __NcAbiRepr;
        type KeepAlive = ();
        /// Retains the storage required by every recursively converted child.
        /// Keep the budgeted traversal shared; isolated small copies use prechecked conversion.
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
        /// A shared traversal avoids duplicating its budget handling into every buffer adapter.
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
        /// Converts fields through their same validators after the resource preflight.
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
        /// Checks tags and every field after the whole conversion was proved to fit.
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
            b"\xF6\x08G\xE6\x1A\xA0>\x07\xE0]\xEF7,[\x87w\\\xE9%\xBA\xD6&\x0C\xB8?\x12t\xEE\xD5\xB3%t",
        );
    }
    unsafe impl crate::ComInlineValue for DiagnosticInfo {
        /// Checks a prepaid output element in place, visiting only active fields.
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
        11u8, 240u8, 180u8, 62u8, 153u8, 135u8, 194u8, 241u8, 111u8, 147u8, 71u8, 190u8,
        178u8, 150u8, 78u8, 73u8, 148u8, 84u8, 45u8, 136u8, 32u8, 203u8, 158u8, 113u8,
        189u8, 75u8, 179u8, 15u8, 127u8, 134u8, 99u8, 119u8,
    ];
}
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
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub enter_value: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Validates complete consumption, including the children of a selected container.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:53:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::leave_value`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub leave_value: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Reads a unit value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:55:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_unit`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_unit: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Acquires one validated bool value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:57:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_bool`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `< :: core :: primitive :: bool as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_bool: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<
            <::core::primitive::bool as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
    /// Acquires one validated u8 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:59:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_u8`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `< :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_u8: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<
            <::core::primitive::u8 as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
    /// Acquires one validated u16 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:61:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_u16`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `< :: core :: primitive :: u16 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_u16: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<
            <::core::primitive::u16 as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
    /// Acquires one validated u32 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:63:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_u32`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_u32: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<
            <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
    /// Acquires one validated u64 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:65:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_u64`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `< :: core :: primitive :: u64 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_u64: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<
            <::core::primitive::u64 as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
    /// Acquires one validated i8 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:67:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_i8`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `< :: core :: primitive :: i8 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_i8: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<
            <::core::primitive::i8 as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
    /// Acquires one validated i16 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:69:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_i16`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `< :: core :: primitive :: i16 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_i16: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<
            <::core::primitive::i16 as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
    /// Acquires one validated i32 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:71:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_i32`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `< :: core :: primitive :: i32 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_i32: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<
            <::core::primitive::i32 as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
    /// Acquires one validated i64 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:73:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_i64`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `< :: core :: primitive :: i64 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_i64: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<
            <::core::primitive::i64 as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
    /// Acquires one validated f32 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:75:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_f32`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `< :: core :: primitive :: f32 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_f32: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<
            <::core::primitive::f32 as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
    /// Acquires one validated f64 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:77:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_f64`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `< :: core :: primitive :: f64 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_f64: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<
            <::core::primitive::f64 as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
    /// Admits a complete UTF-8 string and reports its byte length before allocation.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:79:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::string_len`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub string_len: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<
            <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
    /// Copies exactly the admitted string into fresh caller-owned output.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:81:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::copy_string`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///- `output` uses ABI storage `* mut < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcOutputWriter < '_ , :: core :: primitive :: u8 >`. Supply the offset, capacity and aligned, exclusively writable wire storage. Empty capacity may use a null element pointer. Supply a distinct, aligned writable `written: *mut u64` even for empty storage. On success delivering outputs the producer must report at most capacity elements and initialize every active field of that prefix with a valid value, including booleans and enum tags. Matched callers can use these elements without rechecking their contents.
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
        __nc_out: *mut crate::NcMethodResult<
            <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
    /// Reads optional presence; a present child follows within this value scope.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:83:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::read_option`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `< :: core :: primitive :: bool as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub read_option: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<
            <::core::primitive::bool as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
    /// Opens a record and rejects more than maximum fields.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:85:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::read_record`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<
            <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
    /// Selects a named field in schema order; false means genuinely absent.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:87:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::field`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<
            <::core::primitive::bool as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
    /// Opens an ordered collection and reports its bounded element count.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:89:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::read_sequence`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub read_sequence: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<
            <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
    /// Opens a map and reports its bounded pair count.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:91:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::read_map`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub read_map: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<
            <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
    /// Tests one declared case by ordinal and name. A match selects its declared payload.
    /// A nonmatch leaves the payload unselected.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:94:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::variant_is`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<
            <::core::primitive::bool as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
    /// Records a failure reported by the typed caller and returns its status.
    /// A failed session returns its first stored status.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:97:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::fail`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Requires a complete root with no trailing input and closes the session.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:99:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::finish`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub finish: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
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
            b"k\xD8,VPC\x0F;\xB7\x04\x81\xF5\xA9\xBA\xA8}o\x8Fd\xC6qP\x06\"`\xE3\x9D\x84\xF6\x96\x8F\xF4",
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
    fn __nc_wrapper_ref(pointer: &crate::ComInterfacePointer<Self>) -> &Self::Wrapper {
        unsafe { &*(::core::ptr::from_ref(pointer) as *const IDeserializerWrapper) }
    }
    fn __nc_wrapper_mut(
        pointer: &mut crate::ComInterfacePointer<Self>,
    ) -> &mut Self::Wrapper {
        unsafe { &mut *(::core::ptr::from_mut(pointer) as *mut IDeserializerWrapper) }
    }
}
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_arg_0, identity as __nc_arg_0_0, identity as __nc_arg_0_1,
        identity as __nc_arg_0_2, identity as __nc_arg_1, identity as __nc_arg_2,
        identity as __nc_arg_0_3, identity as __nc_arg_1_0, identity as __nc_this_0,
        identity as __nc_status_0, identity as __nc_result_0, identity as __nc_out_0,
        identity as __nc_ok, identity as __nc_error, identity as __nc_ok_0,
        identity as __nc_error_0, identity as __nc_this_1, identity as __nc_status_1,
        identity as __nc_result_1, identity as __nc_out_1, identity as __nc_ok_1,
        identity as __nc_error_1, identity as __nc_ok_2, identity as __nc_error_2,
        identity as __nc_this_2, identity as __nc_status_2, identity as __nc_result_2,
        identity as __nc_out_2, identity as __nc_ok_3, identity as __nc_error_3,
        identity as __nc_ok_4, identity as __nc_error_4, identity as __nc_this_3,
        identity as __nc_status_3, identity as __nc_result_3, identity as __nc_out_3,
        identity as __nc_ok_5, identity as __nc_error_5, identity as __nc_ok_6,
        identity as __nc_error_6, identity as __nc_this_4, identity as __nc_status_4,
        identity as __nc_result_4, identity as __nc_out_4, identity as __nc_ok_7,
        identity as __nc_error_7, identity as __nc_ok_8, identity as __nc_error_8,
        identity as __nc_this_5, identity as __nc_status_5, identity as __nc_result_5,
        identity as __nc_out_5, identity as __nc_ok_9, identity as __nc_error_9,
        identity as __nc_ok_10, identity as __nc_error_10, identity as __nc_this_6,
        identity as __nc_status_6, identity as __nc_result_6, identity as __nc_out_6,
        identity as __nc_ok_11, identity as __nc_error_11, identity as __nc_ok_12,
        identity as __nc_error_12, identity as __nc_this_7, identity as __nc_status_7,
        identity as __nc_result_7, identity as __nc_out_7, identity as __nc_ok_13,
        identity as __nc_error_13, identity as __nc_ok_14, identity as __nc_error_14,
        identity as __nc_this_8, identity as __nc_status_8, identity as __nc_result_8,
        identity as __nc_out_8, identity as __nc_ok_15, identity as __nc_error_15,
        identity as __nc_ok_16, identity as __nc_error_16, identity as __nc_this_9,
        identity as __nc_status_9, identity as __nc_result_9, identity as __nc_out_9,
        identity as __nc_ok_17, identity as __nc_error_17, identity as __nc_ok_18,
        identity as __nc_error_18, identity as __nc_this_10, identity as __nc_status_10,
        identity as __nc_result_10, identity as __nc_out_10, identity as __nc_ok_19,
        identity as __nc_error_19, identity as __nc_ok_20, identity as __nc_error_20,
        identity as __nc_this_11, identity as __nc_status_11, identity as __nc_result_11,
        identity as __nc_out_11, identity as __nc_ok_21, identity as __nc_error_21,
        identity as __nc_ok_22, identity as __nc_error_22, identity as __nc_this_12,
        identity as __nc_status_12, identity as __nc_result_12, identity as __nc_out_12,
        identity as __nc_ok_23, identity as __nc_error_23, identity as __nc_ok_24,
        identity as __nc_error_24, identity as __nc_this_13, identity as __nc_status_13,
        identity as __nc_result_13, identity as __nc_out_13, identity as __nc_ok_25,
        identity as __nc_error_25, identity as __nc_ok_26, identity as __nc_error_26,
        identity as __nc_this_14, identity as __nc_status_14, identity as __nc_result_14,
        identity as __nc_out_14, identity as __nc_ok_27, identity as __nc_error_27,
        identity as __nc_ok_28, identity as __nc_error_28, identity as __nc_this_15,
        identity as __nc_status_15, identity as __nc_result_15, identity as __nc_out_15,
        identity as __nc_ok_29, identity as __nc_error_29, identity as __nc_ok_30,
        identity as __nc_error_30, identity as __nc_ok_31, identity as __nc_error_31,
        identity as __nc_ok_32, identity as __nc_error_32, identity as __nc_this_16,
        identity as __nc_status_16, identity as __nc_result_16, identity as __nc_out_16,
        identity as __nc_ok_33, identity as __nc_error_33, identity as __nc_ok_34,
        identity as __nc_error_34, identity as __nc_this_17, identity as __nc_status_17,
        identity as __nc_result_17, identity as __nc_out_17, identity as __nc_ok_35,
        identity as __nc_error_35, identity as __nc_ok_36, identity as __nc_error_36,
        identity as __nc_ok_37, identity as __nc_error_37, identity as __nc_this_18,
        identity as __nc_status_18, identity as __nc_result_18, identity as __nc_out_18,
        identity as __nc_ok_38, identity as __nc_error_38, identity as __nc_ok_39,
        identity as __nc_error_39, identity as __nc_ok_40, identity as __nc_error_40,
        identity as __nc_this_19, identity as __nc_status_19, identity as __nc_result_19,
        identity as __nc_out_19, identity as __nc_ok_41, identity as __nc_error_41,
        identity as __nc_ok_42, identity as __nc_error_42, identity as __nc_this_20,
        identity as __nc_status_20, identity as __nc_result_20, identity as __nc_out_20,
        identity as __nc_ok_43, identity as __nc_error_43, identity as __nc_ok_44,
        identity as __nc_error_44, identity as __nc_this_21, identity as __nc_status_21,
        identity as __nc_result_21, identity as __nc_out_21, identity as __nc_ok_45,
        identity as __nc_error_45, identity as __nc_ok_46, identity as __nc_error_46,
        identity as __nc_ok_47, identity as __nc_error_47, identity as __nc_ok_48,
        identity as __nc_error_48, identity as __nc_ok_49, identity as __nc_error_49,
        identity as __nc_this_22, identity as __nc_status_22, identity as __nc_result_22,
        identity as __nc_out_22, identity as __nc_ok_50, identity as __nc_error_50,
        identity as __nc_ok_51, identity as __nc_error_51, identity as __nc_ok_52,
        identity as __nc_error_52, identity as __nc_ok_53, identity as __nc_error_53,
        identity as __nc_this_23, identity as __nc_status_23, identity as __nc_result_23,
        identity as __nc_out_23, identity as __nc_ok_54, identity as __nc_error_54,
        identity as __nc_ok_55, identity as __nc_error_55,
    };
    impl IDeserializerWrapper {
        /// Opens one typed value, charging nesting and construction limits.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:51:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::enter_value`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn enter_value(&mut self) -> crate::ComResult<(), crate::NcStatus> {
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            let __nc_status_0 = unsafe {
                ((*__nc_this_0.vtable)
                    .enter_value)(__nc_this_0.object, __nc_out_0.as_mut_ptr())
            };
            if __nc_status_0.is_err() {
                return crate::ComResult::Err(__nc_status_0);
            }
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
                            return crate::ComResult::Err(__nc_error_0);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn leave_value(&mut self) -> crate::ComResult<(), crate::NcStatus> {
            let mut __nc_out_1 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_1 = self.__nc_pointer.as_raw();
            let __nc_status_1 = unsafe {
                ((*__nc_this_1.vtable)
                    .leave_value)(__nc_this_1.object, __nc_out_1.as_mut_ptr())
            };
            if __nc_status_1.is_err() {
                return crate::ComResult::Err(__nc_status_1);
            }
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
                            return crate::ComResult::Err(__nc_error_2);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn deserialize_unit(&mut self) -> crate::ComResult<(), crate::NcStatus> {
            let mut __nc_out_2 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_2 = self.__nc_pointer.as_raw();
            let __nc_status_2 = unsafe {
                ((*__nc_this_2.vtable)
                    .deserialize_unit)(__nc_this_2.object, __nc_out_2.as_mut_ptr())
            };
            if __nc_status_2.is_err() {
                return crate::ComResult::Err(__nc_status_2);
            }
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
                            return crate::ComResult::Err(__nc_error_4);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: bool` from the ABI out slot.
        pub fn deserialize_bool(
            &mut self,
        ) -> crate::ComResult<::core::primitive::bool, crate::NcStatus> {
            let mut __nc_out_3 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    <::core::primitive::bool as crate::ComValue>::AbiRepr,
                >,
            >::uninit();
            let __nc_this_3 = self.__nc_pointer.as_raw();
            let __nc_status_3 = unsafe {
                ((*__nc_this_3.vtable)
                    .deserialize_bool)(__nc_this_3.object, __nc_out_3.as_mut_ptr())
            };
            if __nc_status_3.is_err() {
                return crate::ComResult::Err(__nc_status_3);
            }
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
                        return crate::ComResult::Err(__nc_error_6);
                    }
                }
            })
        }
        /// Acquires one validated u8 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:59:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_u8`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: u8` from the ABI out slot.
        pub fn deserialize_u8(
            &mut self,
        ) -> crate::ComResult<::core::primitive::u8, crate::NcStatus> {
            let mut __nc_out_4 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    <::core::primitive::u8 as crate::ComValue>::AbiRepr,
                >,
            >::uninit();
            let __nc_this_4 = self.__nc_pointer.as_raw();
            let __nc_status_4 = unsafe {
                ((*__nc_this_4.vtable)
                    .deserialize_u8)(__nc_this_4.object, __nc_out_4.as_mut_ptr())
            };
            if __nc_status_4.is_err() {
                return crate::ComResult::Err(__nc_status_4);
            }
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
                        return crate::ComResult::Err(__nc_error_8);
                    }
                }
            })
        }
        /// Acquires one validated u16 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:61:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_u16`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: u16` from the ABI out slot.
        pub fn deserialize_u16(
            &mut self,
        ) -> crate::ComResult<::core::primitive::u16, crate::NcStatus> {
            let mut __nc_out_5 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    <::core::primitive::u16 as crate::ComValue>::AbiRepr,
                >,
            >::uninit();
            let __nc_this_5 = self.__nc_pointer.as_raw();
            let __nc_status_5 = unsafe {
                ((*__nc_this_5.vtable)
                    .deserialize_u16)(__nc_this_5.object, __nc_out_5.as_mut_ptr())
            };
            if __nc_status_5.is_err() {
                return crate::ComResult::Err(__nc_status_5);
            }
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
                        return crate::ComResult::Err(__nc_error_10);
                    }
                }
            })
        }
        /// Acquires one validated u32 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:63:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_u32`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: u32` from the ABI out slot.
        pub fn deserialize_u32(
            &mut self,
        ) -> crate::ComResult<::core::primitive::u32, crate::NcStatus> {
            let mut __nc_out_6 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    <::core::primitive::u32 as crate::ComValue>::AbiRepr,
                >,
            >::uninit();
            let __nc_this_6 = self.__nc_pointer.as_raw();
            let __nc_status_6 = unsafe {
                ((*__nc_this_6.vtable)
                    .deserialize_u32)(__nc_this_6.object, __nc_out_6.as_mut_ptr())
            };
            if __nc_status_6.is_err() {
                return crate::ComResult::Err(__nc_status_6);
            }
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
                        return crate::ComResult::Err(__nc_error_12);
                    }
                }
            })
        }
        /// Acquires one validated u64 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:65:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_u64`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: u64` from the ABI out slot.
        pub fn deserialize_u64(
            &mut self,
        ) -> crate::ComResult<::core::primitive::u64, crate::NcStatus> {
            let mut __nc_out_7 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    <::core::primitive::u64 as crate::ComValue>::AbiRepr,
                >,
            >::uninit();
            let __nc_this_7 = self.__nc_pointer.as_raw();
            let __nc_status_7 = unsafe {
                ((*__nc_this_7.vtable)
                    .deserialize_u64)(__nc_this_7.object, __nc_out_7.as_mut_ptr())
            };
            if __nc_status_7.is_err() {
                return crate::ComResult::Err(__nc_status_7);
            }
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
                        return crate::ComResult::Err(__nc_error_14);
                    }
                }
            })
        }
        /// Acquires one validated i8 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:67:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_i8`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: i8` from the ABI out slot.
        pub fn deserialize_i8(
            &mut self,
        ) -> crate::ComResult<::core::primitive::i8, crate::NcStatus> {
            let mut __nc_out_8 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    <::core::primitive::i8 as crate::ComValue>::AbiRepr,
                >,
            >::uninit();
            let __nc_this_8 = self.__nc_pointer.as_raw();
            let __nc_status_8 = unsafe {
                ((*__nc_this_8.vtable)
                    .deserialize_i8)(__nc_this_8.object, __nc_out_8.as_mut_ptr())
            };
            if __nc_status_8.is_err() {
                return crate::ComResult::Err(__nc_status_8);
            }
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
                        return crate::ComResult::Err(__nc_error_16);
                    }
                }
            })
        }
        /// Acquires one validated i16 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:69:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_i16`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: i16` from the ABI out slot.
        pub fn deserialize_i16(
            &mut self,
        ) -> crate::ComResult<::core::primitive::i16, crate::NcStatus> {
            let mut __nc_out_9 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    <::core::primitive::i16 as crate::ComValue>::AbiRepr,
                >,
            >::uninit();
            let __nc_this_9 = self.__nc_pointer.as_raw();
            let __nc_status_9 = unsafe {
                ((*__nc_this_9.vtable)
                    .deserialize_i16)(__nc_this_9.object, __nc_out_9.as_mut_ptr())
            };
            if __nc_status_9.is_err() {
                return crate::ComResult::Err(__nc_status_9);
            }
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
                        return crate::ComResult::Err(__nc_error_18);
                    }
                }
            })
        }
        /// Acquires one validated i32 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:71:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_i32`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: i32` from the ABI out slot.
        pub fn deserialize_i32(
            &mut self,
        ) -> crate::ComResult<::core::primitive::i32, crate::NcStatus> {
            let mut __nc_out_10 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    <::core::primitive::i32 as crate::ComValue>::AbiRepr,
                >,
            >::uninit();
            let __nc_this_10 = self.__nc_pointer.as_raw();
            let __nc_status_10 = unsafe {
                ((*__nc_this_10.vtable)
                    .deserialize_i32)(__nc_this_10.object, __nc_out_10.as_mut_ptr())
            };
            if __nc_status_10.is_err() {
                return crate::ComResult::Err(__nc_status_10);
            }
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
                        return crate::ComResult::Err(__nc_error_20);
                    }
                }
            })
        }
        /// Acquires one validated i64 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:73:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_i64`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: i64` from the ABI out slot.
        pub fn deserialize_i64(
            &mut self,
        ) -> crate::ComResult<::core::primitive::i64, crate::NcStatus> {
            let mut __nc_out_11 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    <::core::primitive::i64 as crate::ComValue>::AbiRepr,
                >,
            >::uninit();
            let __nc_this_11 = self.__nc_pointer.as_raw();
            let __nc_status_11 = unsafe {
                ((*__nc_this_11.vtable)
                    .deserialize_i64)(__nc_this_11.object, __nc_out_11.as_mut_ptr())
            };
            if __nc_status_11.is_err() {
                return crate::ComResult::Err(__nc_status_11);
            }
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
                        return crate::ComResult::Err(__nc_error_22);
                    }
                }
            })
        }
        /// Acquires one validated f32 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:75:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_f32`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: f32` from the ABI out slot.
        pub fn deserialize_f32(
            &mut self,
        ) -> crate::ComResult<::core::primitive::f32, crate::NcStatus> {
            let mut __nc_out_12 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    <::core::primitive::f32 as crate::ComValue>::AbiRepr,
                >,
            >::uninit();
            let __nc_this_12 = self.__nc_pointer.as_raw();
            let __nc_status_12 = unsafe {
                ((*__nc_this_12.vtable)
                    .deserialize_f32)(__nc_this_12.object, __nc_out_12.as_mut_ptr())
            };
            if __nc_status_12.is_err() {
                return crate::ComResult::Err(__nc_status_12);
            }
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
                        return crate::ComResult::Err(__nc_error_24);
                    }
                }
            })
        }
        /// Acquires one validated f64 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:77:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_f64`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: f64` from the ABI out slot.
        pub fn deserialize_f64(
            &mut self,
        ) -> crate::ComResult<::core::primitive::f64, crate::NcStatus> {
            let mut __nc_out_13 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    <::core::primitive::f64 as crate::ComValue>::AbiRepr,
                >,
            >::uninit();
            let __nc_this_13 = self.__nc_pointer.as_raw();
            let __nc_status_13 = unsafe {
                ((*__nc_this_13.vtable)
                    .deserialize_f64)(__nc_this_13.object, __nc_out_13.as_mut_ptr())
            };
            if __nc_status_13.is_err() {
                return crate::ComResult::Err(__nc_status_13);
            }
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
                        return crate::ComResult::Err(__nc_error_26);
                    }
                }
            })
        }
        /// Admits a complete UTF-8 string and reports its byte length before allocation.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:79:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::string_len`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: u32` from the ABI out slot.
        pub fn string_len(
            &mut self,
        ) -> crate::ComResult<::core::primitive::u32, crate::NcStatus> {
            let mut __nc_out_14 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    <::core::primitive::u32 as crate::ComValue>::AbiRepr,
                >,
            >::uninit();
            let __nc_this_14 = self.__nc_pointer.as_raw();
            let __nc_status_14 = unsafe {
                ((*__nc_this_14.vtable)
                    .string_len)(__nc_this_14.object, __nc_out_14.as_mut_ptr())
            };
            if __nc_status_14.is_err() {
                return crate::ComResult::Err(__nc_status_14);
            }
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
                        return crate::ComResult::Err(__nc_error_28);
                    }
                }
            })
        }
        /// Copies exactly the admitted string into fresh caller-owned output.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:81:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::copy_string`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_29);
                }
            };
            let mut __nc_out_15 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    <::core::primitive::u32 as crate::ComValue>::AbiRepr,
                >,
            >::uninit();
            let __nc_this_15 = self.__nc_pointer.as_raw();
            let __nc_status_15 = unsafe {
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
            if __nc_status_15.is_err() {
                return crate::ComResult::Err(__nc_status_15);
            }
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
                        return crate::ComResult::Err(__nc_error_32);
                    }
                }
            });
            let __nc_arg_0 = match unsafe { __nc_arg_0.acquire_from_call() } {
                ::core::result::Result::Ok(__nc_ok_30) => __nc_ok_30,
                ::core::result::Result::Err(__nc_error_30) => {
                    return crate::ComResult::Err(__nc_error_30);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: bool` from the ABI out slot.
        pub fn read_option(
            &mut self,
        ) -> crate::ComResult<::core::primitive::bool, crate::NcStatus> {
            let mut __nc_out_16 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    <::core::primitive::bool as crate::ComValue>::AbiRepr,
                >,
            >::uninit();
            let __nc_this_16 = self.__nc_pointer.as_raw();
            let __nc_status_16 = unsafe {
                ((*__nc_this_16.vtable)
                    .read_option)(__nc_this_16.object, __nc_out_16.as_mut_ptr())
            };
            if __nc_status_16.is_err() {
                return crate::ComResult::Err(__nc_status_16);
            }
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
                        return crate::ComResult::Err(__nc_error_34);
                    }
                }
            })
        }
        /// Opens a record and rejects more than maximum fields.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:85:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::read_record`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_35);
                }
            };
            let mut __nc_out_17 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    <::core::primitive::u32 as crate::ComValue>::AbiRepr,
                >,
            >::uninit();
            let __nc_this_17 = self.__nc_pointer.as_raw();
            let __nc_status_17 = unsafe {
                ((*__nc_this_17.vtable)
                    .read_record)(
                    __nc_this_17.object,
                    __nc_arg_0_0,
                    __nc_out_17.as_mut_ptr(),
                )
            };
            if __nc_status_17.is_err() {
                return crate::ComResult::Err(__nc_status_17);
            }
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
                        return crate::ComResult::Err(__nc_error_37);
                    }
                }
            })
        }
        /// Selects a named field in schema order; false means genuinely absent.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:87:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::field`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_38);
                }
            };
            let mut __nc_out_18 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    <::core::primitive::bool as crate::ComValue>::AbiRepr,
                >,
            >::uninit();
            let __nc_this_18 = self.__nc_pointer.as_raw();
            let __nc_status_18 = unsafe {
                ((*__nc_this_18.vtable)
                    .field)(
                    __nc_this_18.object,
                    __nc_arg_0_1.offset(),
                    __nc_arg_0_1.len(),
                    __nc_arg_0_1.as_ptr(),
                    __nc_out_18.as_mut_ptr(),
                )
            };
            if __nc_status_18.is_err() {
                return crate::ComResult::Err(__nc_status_18);
            }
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
                        return crate::ComResult::Err(__nc_error_40);
                    }
                }
            })
        }
        /// Opens an ordered collection and reports its bounded element count.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:89:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::read_sequence`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: u32` from the ABI out slot.
        pub fn read_sequence(
            &mut self,
        ) -> crate::ComResult<::core::primitive::u32, crate::NcStatus> {
            let mut __nc_out_19 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    <::core::primitive::u32 as crate::ComValue>::AbiRepr,
                >,
            >::uninit();
            let __nc_this_19 = self.__nc_pointer.as_raw();
            let __nc_status_19 = unsafe {
                ((*__nc_this_19.vtable)
                    .read_sequence)(__nc_this_19.object, __nc_out_19.as_mut_ptr())
            };
            if __nc_status_19.is_err() {
                return crate::ComResult::Err(__nc_status_19);
            }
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
                        return crate::ComResult::Err(__nc_error_42);
                    }
                }
            })
        }
        /// Opens a map and reports its bounded pair count.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:91:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::read_map`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: u32` from the ABI out slot.
        pub fn read_map(
            &mut self,
        ) -> crate::ComResult<::core::primitive::u32, crate::NcStatus> {
            let mut __nc_out_20 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    <::core::primitive::u32 as crate::ComValue>::AbiRepr,
                >,
            >::uninit();
            let __nc_this_20 = self.__nc_pointer.as_raw();
            let __nc_status_20 = unsafe {
                ((*__nc_this_20.vtable)
                    .read_map)(__nc_this_20.object, __nc_out_20.as_mut_ptr())
            };
            if __nc_status_20.is_err() {
                return crate::ComResult::Err(__nc_status_20);
            }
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
                        return crate::ComResult::Err(__nc_error_44);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_45);
                }
            };
            let __nc_arg_1 = match crate::EncodedInput::new(__nc_arg_1) {
                ::core::result::Result::Ok(__nc_ok_46) => __nc_ok_46,
                ::core::result::Result::Err(__nc_error_46) => {
                    return crate::ComResult::Err(__nc_error_46);
                }
            };
            let __nc_arg_2 = match crate::encode_inline(&__nc_arg_2) {
                ::core::result::Result::Ok(__nc_ok_47) => __nc_ok_47,
                ::core::result::Result::Err(__nc_error_47) => {
                    return crate::ComResult::Err(__nc_error_47);
                }
            };
            let mut __nc_out_21 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    <::core::primitive::bool as crate::ComValue>::AbiRepr,
                >,
            >::uninit();
            let __nc_this_21 = self.__nc_pointer.as_raw();
            let __nc_status_21 = unsafe {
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
            if __nc_status_21.is_err() {
                return crate::ComResult::Err(__nc_status_21);
            }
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
                        return crate::ComResult::Err(__nc_error_49);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_50);
                }
            };
            let __nc_arg_1_0 = match crate::EncodedInput::new(__nc_arg_1_0) {
                ::core::result::Result::Ok(__nc_ok_51) => __nc_ok_51,
                ::core::result::Result::Err(__nc_error_51) => {
                    return crate::ComResult::Err(__nc_error_51);
                }
            };
            let mut __nc_out_22 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_22 = self.__nc_pointer.as_raw();
            let __nc_status_22 = unsafe {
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
            if __nc_status_22.is_err() {
                return crate::ComResult::Err(__nc_status_22);
            }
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
                            return crate::ComResult::Err(__nc_error_53);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn finish(&mut self) -> crate::ComResult<(), crate::NcStatus> {
            let mut __nc_out_23 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_23 = self.__nc_pointer.as_raw();
            let __nc_status_23 = unsafe {
                ((*__nc_this_23.vtable)
                    .finish)(__nc_this_23.object, __nc_out_23.as_mut_ptr())
            };
            if __nc_status_23.is_err() {
                return crate::ComResult::Err(__nc_status_23);
            }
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
                            return crate::ComResult::Err(__nc_error_55);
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
        81u8, 115u8, 219u8, 85u8, 150u8, 77u8, 2u8, 102u8, 63u8, 57u8, 142u8, 237u8,
        165u8, 60u8, 233u8, 81u8, 147u8, 161u8, 174u8, 184u8, 6u8, 236u8, 66u8, 64u8,
        75u8, 95u8, 106u8, 136u8, 230u8, 28u8, 136u8, 127u8,
    ];
}
/// Immutable first-failure details on an owning serializer/deserializer session.
/// IDL source: `neocogi/com/serialization/formats.ncidl:158:11` (module `neocogi.com.serialization`).
pub trait ISerializationDiagnostics {
    /// Copies the first failure's status, coordinates and both text lengths.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:160:8` (module `neocogi.com.serialization`).
    fn metadata(&self) -> crate::ComResult<self::DiagnosticInfo, crate::NcStatus>;
    /// Copies the complete message to fresh output; short capacity writes no prefix.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:162:8` (module `neocogi.com.serialization`).
    fn copy_message(
        &self,
        output: crate::NcOutputWriter<'_, ::core::primitive::u8>,
    ) -> crate::ComResult<::core::primitive::u32, crate::NcStatus>;
    /// Copies the complete logical path, rooted at $, into fresh output.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:164:8` (module `neocogi.com.serialization`).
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
    /// IDL source: `neocogi/com/serialization/formats.ncidl:160:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationDiagnostics::metadata`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `< self :: DiagnosticInfo as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub metadata: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<
            <self::DiagnosticInfo as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
    /// Copies the complete message to fresh output; short capacity writes no prefix.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:162:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationDiagnostics::copy_message`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///- `output` uses ABI storage `* mut < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcOutputWriter < '_ , :: core :: primitive :: u8 >`. Supply the offset, capacity and aligned, exclusively writable wire storage. Empty capacity may use a null element pointer. Supply a distinct, aligned writable `written: *mut u64` even for empty storage. On success delivering outputs the producer must report at most capacity elements and initialize every active field of that prefix with a valid value, including booleans and enum tags. Matched callers can use these elements without rechecking their contents.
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
        __nc_out: *mut crate::NcMethodResult<
            <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
    /// Copies the complete logical path, rooted at $, into fresh output.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:164:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationDiagnostics::copy_path`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///- `output` uses ABI storage `* mut < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcOutputWriter < '_ , :: core :: primitive :: u8 >`. Supply the offset, capacity and aligned, exclusively writable wire storage. Empty capacity may use a null element pointer. Supply a distinct, aligned writable `written: *mut u64` even for empty storage. On success delivering outputs the producer must report at most capacity elements and initialize every active field of that prefix with a valid value, including booleans and enum tags. Matched callers can use these elements without rechecking their contents.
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
        __nc_out: *mut crate::NcMethodResult<
            <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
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
            b"8f\xFC[\x9D\x8F\x86tg!K\x85\xE4\x15\x9E\x8E6A\xFF\x80^\x97\xFE\xA2h\xFDn\x8B\x84U]\"",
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
    fn __nc_wrapper_ref(pointer: &crate::ComInterfacePointer<Self>) -> &Self::Wrapper {
        unsafe {
            &*(::core::ptr::from_ref(pointer) as *const ISerializationDiagnosticsWrapper)
        }
    }
    fn __nc_wrapper_mut(
        pointer: &mut crate::ComInterfacePointer<Self>,
    ) -> &mut Self::Wrapper {
        unsafe {
            &mut *(::core::ptr::from_mut(pointer)
                as *mut ISerializationDiagnosticsWrapper)
        }
    }
}
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_arg_0, identity as __nc_arg_0_0, identity as __nc_this_0,
        identity as __nc_status_0, identity as __nc_result_0, identity as __nc_out_0,
        identity as __nc_ok, identity as __nc_error, identity as __nc_ok_0,
        identity as __nc_error_0, identity as __nc_this_1, identity as __nc_status_1,
        identity as __nc_result_1, identity as __nc_out_1, identity as __nc_ok_1,
        identity as __nc_error_1, identity as __nc_ok_2, identity as __nc_error_2,
        identity as __nc_ok_3, identity as __nc_error_3, identity as __nc_ok_4,
        identity as __nc_error_4, identity as __nc_this_2, identity as __nc_status_2,
        identity as __nc_result_2, identity as __nc_out_2, identity as __nc_ok_5,
        identity as __nc_error_5, identity as __nc_ok_6, identity as __nc_error_6,
        identity as __nc_ok_7, identity as __nc_error_7, identity as __nc_ok_8,
        identity as __nc_error_8,
    };
    impl ISerializationDiagnosticsWrapper {
        /// Copies the first failure's status, coordinates and both text lengths.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:160:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationDiagnostics::metadata`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `self :: DiagnosticInfo` from the ABI out slot.
        pub fn metadata(
            &self,
        ) -> crate::ComResult<self::DiagnosticInfo, crate::NcStatus> {
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<self::DiagnosticInfo as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            let __nc_status_0 = unsafe {
                ((*__nc_this_0.vtable)
                    .metadata)(__nc_this_0.object, __nc_out_0.as_mut_ptr())
            };
            if __nc_status_0.is_err() {
                return crate::ComResult::Err(__nc_status_0);
            }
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
                        return crate::ComResult::Err(__nc_error_0);
                    }
                }
            })
        }
        /// Copies the complete message to fresh output; short capacity writes no prefix.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:162:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationDiagnostics::copy_message`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_1);
                }
            };
            let mut __nc_out_1 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    <::core::primitive::u32 as crate::ComValue>::AbiRepr,
                >,
            >::uninit();
            let __nc_this_1 = self.__nc_pointer.as_raw();
            let __nc_status_1 = unsafe {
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
            if __nc_status_1.is_err() {
                return crate::ComResult::Err(__nc_status_1);
            }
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
                        return crate::ComResult::Err(__nc_error_4);
                    }
                }
            });
            let __nc_arg_0 = match unsafe { __nc_arg_0.acquire_from_call() } {
                ::core::result::Result::Ok(__nc_ok_2) => __nc_ok_2,
                ::core::result::Result::Err(__nc_error_2) => {
                    return crate::ComResult::Err(__nc_error_2);
                }
            };
            __nc_arg_0.publish();
            __nc_result_1
        }
        /// Copies the complete logical path, rooted at $, into fresh output.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:164:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationDiagnostics::copy_path`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_5);
                }
            };
            let mut __nc_out_2 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    <::core::primitive::u32 as crate::ComValue>::AbiRepr,
                >,
            >::uninit();
            let __nc_this_2 = self.__nc_pointer.as_raw();
            let __nc_status_2 = unsafe {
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
            if __nc_status_2.is_err() {
                return crate::ComResult::Err(__nc_status_2);
            }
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
                        return crate::ComResult::Err(__nc_error_8);
                    }
                }
            });
            let __nc_arg_0_0 = match unsafe { __nc_arg_0_0.acquire_from_call() } {
                ::core::result::Result::Ok(__nc_ok_6) => __nc_ok_6,
                ::core::result::Result::Err(__nc_error_6) => {
                    return crate::ComResult::Err(__nc_error_6);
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
        187u8, 180u8, 115u8, 220u8, 114u8, 81u8, 15u8, 36u8, 129u8, 30u8, 190u8, 162u8,
        46u8, 236u8, 233u8, 27u8, 226u8, 20u8, 56u8, 64u8, 74u8, 167u8, 121u8, 170u8,
        149u8, 40u8, 220u8, 129u8, 31u8, 30u8, 19u8, 182u8,
    ];
}
/// A format plugin's shared root; each document receives its own exclusive session.
/// IDL source: `neocogi/com/serialization/formats.ncidl:126:11` (module `neocogi.com.serialization`).
pub trait ISerializationFormat {
    /// Creates a bounded serializer with format-owned output storage.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:128:8` (module `neocogi.com.serialization`).
    fn create_serializer(
        &self,
        max_bytes: ::core::primitive::u64,
        max_elements: ::core::primitive::u32,
        max_depth: ::core::primitive::u32,
        max_values: ::core::primitive::u64,
    ) -> crate::ComResult<crate::ComBox<self::ISerializerAbi>, crate::NcStatus>;
    /// Copies the complete borrowed document into a new bounded source session.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:130:8` (module `neocogi.com.serialization`).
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
    /// IDL source: `neocogi/com/serialization/formats.ncidl:128:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationFormat::create_serializer`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<crate::ComBox<self::ISerializerAbi>>,
    ) -> crate::NcStatus,
    /// Copies the complete borrowed document into a new bounded source session.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:130:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationFormat::create_deserializer`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<crate::ComBox<self::IDeserializerAbi>>,
    ) -> crate::NcStatus,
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
            b"=b9\xD0\x0E)\xEE\xA2Bi\xD8\xB5F\xB6\xA4\xB0\x7F]jD\xDCI\x07b\xB8j\x8B\x03Ab\x0C[",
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
    fn __nc_wrapper_ref(pointer: &crate::ComInterfacePointer<Self>) -> &Self::Wrapper {
        unsafe {
            &*(::core::ptr::from_ref(pointer) as *const ISerializationFormatWrapper)
        }
    }
    fn __nc_wrapper_mut(
        pointer: &mut crate::ComInterfacePointer<Self>,
    ) -> &mut Self::Wrapper {
        unsafe {
            &mut *(::core::ptr::from_mut(pointer) as *mut ISerializationFormatWrapper)
        }
    }
}
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_arg_0, identity as __nc_arg_1, identity as __nc_arg_2,
        identity as __nc_arg_3, identity as __nc_arg_0_0, identity as __nc_arg_1_0,
        identity as __nc_arg_2_0, identity as __nc_arg_3_0, identity as __nc_arg_4,
        identity as __nc_this_0, identity as __nc_status_0, identity as __nc_out_0,
        identity as __nc_ok, identity as __nc_error, identity as __nc_ok_0,
        identity as __nc_error_0, identity as __nc_ok_1, identity as __nc_error_1,
        identity as __nc_ok_2, identity as __nc_error_2, identity as __nc_ok_3,
        identity as __nc_error_3, identity as __nc_this_1, identity as __nc_status_1,
        identity as __nc_out_1, identity as __nc_ok_4, identity as __nc_error_4,
        identity as __nc_ok_5, identity as __nc_error_5, identity as __nc_ok_6,
        identity as __nc_error_6, identity as __nc_ok_7, identity as __nc_error_7,
        identity as __nc_ok_8, identity as __nc_error_8, identity as __nc_ok_9,
        identity as __nc_error_9,
    };
    impl ISerializationFormatWrapper {
        /// Creates a bounded serializer with format-owned output storage.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:128:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationFormat::create_serializer`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error);
                }
            };
            let __nc_arg_1 = match crate::encode_inline(&__nc_arg_1) {
                ::core::result::Result::Ok(__nc_ok_0) => __nc_ok_0,
                ::core::result::Result::Err(__nc_error_0) => {
                    return crate::ComResult::Err(__nc_error_0);
                }
            };
            let __nc_arg_2 = match crate::encode_inline(&__nc_arg_2) {
                ::core::result::Result::Ok(__nc_ok_1) => __nc_ok_1,
                ::core::result::Result::Err(__nc_error_1) => {
                    return crate::ComResult::Err(__nc_error_1);
                }
            };
            let __nc_arg_3 = match crate::encode_inline(&__nc_arg_3) {
                ::core::result::Result::Ok(__nc_ok_2) => __nc_ok_2,
                ::core::result::Result::Err(__nc_error_2) => {
                    return crate::ComResult::Err(__nc_error_2);
                }
            };
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<crate::ComBox<self::ISerializerAbi>>,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            let __nc_status_0 = unsafe {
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
            if __nc_status_0.is_err() {
                return crate::ComResult::Err(__nc_status_0);
            }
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
        /// IDL source: `neocogi/com/serialization/formats.ncidl:130:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationFormat::create_deserializer`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_4);
                }
            };
            let __nc_arg_1_0 = match crate::encode_inline(&__nc_arg_1_0) {
                ::core::result::Result::Ok(__nc_ok_5) => __nc_ok_5,
                ::core::result::Result::Err(__nc_error_5) => {
                    return crate::ComResult::Err(__nc_error_5);
                }
            };
            let __nc_arg_2_0 = match crate::encode_inline(&__nc_arg_2_0) {
                ::core::result::Result::Ok(__nc_ok_6) => __nc_ok_6,
                ::core::result::Result::Err(__nc_error_6) => {
                    return crate::ComResult::Err(__nc_error_6);
                }
            };
            let __nc_arg_3_0 = match crate::encode_inline(&__nc_arg_3_0) {
                ::core::result::Result::Ok(__nc_ok_7) => __nc_ok_7,
                ::core::result::Result::Err(__nc_error_7) => {
                    return crate::ComResult::Err(__nc_error_7);
                }
            };
            let __nc_arg_4 = match crate::encode_inline(&__nc_arg_4) {
                ::core::result::Result::Ok(__nc_ok_8) => __nc_ok_8,
                ::core::result::Result::Err(__nc_error_8) => {
                    return crate::ComResult::Err(__nc_error_8);
                }
            };
            let mut __nc_out_1 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<crate::ComBox<self::IDeserializerAbi>>,
            >::uninit();
            let __nc_this_1 = self.__nc_pointer.as_raw();
            let __nc_status_1 = unsafe {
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
            if __nc_status_1.is_err() {
                return crate::ComResult::Err(__nc_status_1);
            }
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
        39u8, 70u8, 98u8, 93u8, 140u8, 89u8, 232u8, 196u8, 11u8, 132u8, 210u8, 212u8,
        134u8, 201u8, 145u8, 64u8, 130u8, 92u8, 228u8, 120u8, 11u8, 154u8, 96u8, 89u8,
        112u8, 76u8, 65u8, 232u8, 15u8, 186u8, 19u8, 214u8,
    ];
}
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
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `< :: core :: primitive :: u64 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub byte_len: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<
            <::core::primitive::u64 as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
    /// Copies the complete document; insufficient capacity publishes no prefix.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:107:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationOutput::copy_to`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///- `output` uses ABI storage `* mut < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcOutputWriter < '_ , :: core :: primitive :: u8 >`. Supply the offset, capacity and aligned, exclusively writable wire storage. Empty capacity may use a null element pointer. Supply a distinct, aligned writable `written: *mut u64` even for empty storage. On success delivering outputs the producer must report at most capacity elements and initialize every active field of that prefix with a valid value, including booleans and enum tags. Matched callers can use these elements without rechecking their contents.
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
        __nc_out: *mut crate::NcMethodResult<
            <::core::primitive::u64 as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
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
            b"[\xBE\xAF\xAE\xB0S\xFB\x01\x12\xFF\x82K\x1A\xB3\x13\x80|y\xBB.\xDD\x17\x0B>\x8D~\x97\x04\xBB\xED7\xFB",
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
    fn __nc_wrapper_ref(pointer: &crate::ComInterfacePointer<Self>) -> &Self::Wrapper {
        unsafe {
            &*(::core::ptr::from_ref(pointer) as *const ISerializationOutputWrapper)
        }
    }
    fn __nc_wrapper_mut(
        pointer: &mut crate::ComInterfacePointer<Self>,
    ) -> &mut Self::Wrapper {
        unsafe {
            &mut *(::core::ptr::from_mut(pointer) as *mut ISerializationOutputWrapper)
        }
    }
}
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_arg_0, identity as __nc_this_0, identity as __nc_status_0,
        identity as __nc_result_0, identity as __nc_out_0, identity as __nc_ok,
        identity as __nc_error, identity as __nc_ok_0, identity as __nc_error_0,
        identity as __nc_this_1, identity as __nc_status_1, identity as __nc_result_1,
        identity as __nc_out_1, identity as __nc_ok_1, identity as __nc_error_1,
        identity as __nc_ok_2, identity as __nc_error_2, identity as __nc_ok_3,
        identity as __nc_error_3, identity as __nc_ok_4, identity as __nc_error_4,
    };
    impl ISerializationOutputWrapper {
        /// Reports the complete document length after successful finish.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:105:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationOutput::byte_len`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `:: core :: primitive :: u64` from the ABI out slot.
        pub fn byte_len(
            &self,
        ) -> crate::ComResult<::core::primitive::u64, crate::NcStatus> {
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    <::core::primitive::u64 as crate::ComValue>::AbiRepr,
                >,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            let __nc_status_0 = unsafe {
                ((*__nc_this_0.vtable)
                    .byte_len)(__nc_this_0.object, __nc_out_0.as_mut_ptr())
            };
            if __nc_status_0.is_err() {
                return crate::ComResult::Err(__nc_status_0);
            }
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
                        return crate::ComResult::Err(__nc_error_0);
                    }
                }
            })
        }
        /// Copies the complete document; insufficient capacity publishes no prefix.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:107:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationOutput::copy_to`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_1);
                }
            };
            let mut __nc_out_1 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    <::core::primitive::u64 as crate::ComValue>::AbiRepr,
                >,
            >::uninit();
            let __nc_this_1 = self.__nc_pointer.as_raw();
            let __nc_status_1 = unsafe {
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
            if __nc_status_1.is_err() {
                return crate::ComResult::Err(__nc_status_1);
            }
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
                        return crate::ComResult::Err(__nc_error_4);
                    }
                }
            });
            let __nc_arg_0 = match unsafe { __nc_arg_0.acquire_from_call() } {
                ::core::result::Result::Ok(__nc_ok_2) => __nc_ok_2,
                ::core::result::Result::Err(__nc_error_2) => {
                    return crate::ComResult::Err(__nc_error_2);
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
        239u8, 45u8, 108u8, 170u8, 226u8, 152u8, 245u8, 124u8, 58u8, 114u8, 113u8, 54u8,
        252u8, 175u8, 11u8, 210u8, 135u8, 180u8, 128u8, 153u8, 78u8, 6u8, 239u8, 67u8,
        192u8, 208u8, 90u8, 59u8, 203u8, 130u8, 196u8, 119u8,
    ];
}
/// One serialization plugin bundles its enabled codecs, with NCB always available.
/// IDL source: `neocogi/com/serialization/formats.ncidl:134:11` (module `neocogi.com.serialization`).
pub trait ISerializationPlugin {
    /// Returns the unconditional default NCB format factory.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:136:8` (module `neocogi.com.serialization`).
    fn default_format(
        &self,
    ) -> crate::ComResult<crate::ComArc<self::ISerializationFormatAbi>, crate::NcStatus>;
    /// Selects ncb, json or json-graph; disabled and unknown names return NC_E_NOINTERFACE.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:138:8` (module `neocogi.com.serialization`).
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
    /// IDL source: `neocogi/com/serialization/formats.ncidl:136:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationPlugin::default_format`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `crate :: NcRawSharedOwner < self :: ISerializationFormatAbi >` for `crate :: ComArc < self :: ISerializationFormatAbi >`. The caller receives one shared owner and releases it when finished.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub default_format: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<
            crate::NcRawSharedOwner<self::ISerializationFormatAbi>,
        >,
    ) -> crate::NcStatus,
    /// Selects ncb, json or json-graph; disabled and unknown names return NC_E_NOINTERFACE.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:138:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationPlugin::format`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<
            crate::NcRawSharedOwner<self::ISerializationFormatAbi>,
        >,
    ) -> crate::NcStatus,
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
            b"^\x1F\xAC_\x1FA\xAF\xB0\xC6\xFF\x8Dk\xE4)\xE8\x13w\xE6\x15\xBB\xC0\xFC/'\x08~\x98\"\xCC\xFD\nW",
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
    fn __nc_wrapper_ref(pointer: &crate::ComInterfacePointer<Self>) -> &Self::Wrapper {
        unsafe {
            &*(::core::ptr::from_ref(pointer) as *const ISerializationPluginWrapper)
        }
    }
    fn __nc_wrapper_mut(
        pointer: &mut crate::ComInterfacePointer<Self>,
    ) -> &mut Self::Wrapper {
        unsafe {
            &mut *(::core::ptr::from_mut(pointer) as *mut ISerializationPluginWrapper)
        }
    }
}
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_arg_0, identity as __nc_this_0, identity as __nc_status_0,
        identity as __nc_result_0, identity as __nc_out_0, identity as __nc_ok,
        identity as __nc_error, identity as __nc_ok_0, identity as __nc_error_0,
        identity as __nc_this_1, identity as __nc_status_1, identity as __nc_result_1,
        identity as __nc_out_1, identity as __nc_ok_1, identity as __nc_error_1,
        identity as __nc_ok_2, identity as __nc_error_2, identity as __nc_ok_3,
        identity as __nc_error_3,
    };
    impl ISerializationPluginWrapper {
        /// Returns the unconditional default NCB format factory.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:136:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationPlugin::default_format`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                crate::NcMethodResult<
                    crate::NcRawSharedOwner<self::ISerializationFormatAbi>,
                >,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            let __nc_status_0 = unsafe {
                ((*__nc_this_0.vtable)
                    .default_format)(__nc_this_0.object, __nc_out_0.as_mut_ptr())
            };
            if __nc_status_0.is_err() {
                return crate::ComResult::Err(__nc_status_0);
            }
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
                        return crate::ComResult::Err(__nc_error_0);
                    }
                }
            })
        }
        /// Selects ncb, json or json-graph; disabled and unknown names return NC_E_NOINTERFACE.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:138:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationPlugin::format`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_1);
                }
            };
            let mut __nc_out_1 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    crate::NcRawSharedOwner<self::ISerializationFormatAbi>,
                >,
            >::uninit();
            let __nc_this_1 = self.__nc_pointer.as_raw();
            let __nc_status_1 = unsafe {
                ((*__nc_this_1.vtable)
                    .format)(
                    __nc_this_1.object,
                    __nc_arg_0.offset(),
                    __nc_arg_0.len(),
                    __nc_arg_0.as_ptr(),
                    __nc_out_1.as_mut_ptr(),
                )
            };
            if __nc_status_1.is_err() {
                return crate::ComResult::Err(__nc_status_1);
            }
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
                        return crate::ComResult::Err(__nc_error_3);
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
        34u8, 70u8, 205u8, 195u8, 39u8, 91u8, 22u8, 138u8, 77u8, 135u8, 7u8, 115u8,
        140u8, 164u8, 119u8, 38u8, 221u8, 52u8, 47u8, 249u8, 203u8, 53u8, 51u8, 138u8,
        115u8, 47u8, 66u8, 60u8, 174u8, 209u8, 100u8, 148u8,
    ];
}
/// An optional serializer capability for producing values before their sequence order is known.
/// IDL source: `neocogi/com/serialization/formats.ncidl:111:11` (module `neocogi.com.serialization`).
pub trait ISerializationSequenceAssembly {
    /// Starts a sequence of captured values. A false result leaves the writer unchanged.
    /// If last_first is true, the pristine three-member root moves its last completed member to the front.
    /// If trailing_first is true, the first completed value becomes the sibling after the sequence.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:115:8` (module `neocogi.com.serialization`).
    fn begin_sequence_assembly(
        &mut self,
        trailing_first: ::core::primitive::bool,
        last_first: ::core::primitive::bool,
    ) -> crate::ComResult<::core::primitive::bool, crate::NcStatus>;
    /// Writes a u32 at the selected value position, to be resolved from the supplied table.
    /// Only available inside an assembly, including its trailing sibling.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:118:8` (module `neocogi.com.serialization`).
    fn serialize_deferred_u32(
        &mut self,
        index: ::core::primitive::u32,
    ) -> crate::ComResult<(), crate::NcStatus>;
    /// Finishes with a permutation of the completed sequence value indices, starting at zero.
    /// The trailing sibling, if present, is excluded from indices and placed after the sequence.
    /// Each deferred u32 must name an entry in values. Ordinary u32 values are unchanged.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:122:8` (module `neocogi.com.serialization`).
    fn end_sequence_assembly(
        &mut self,
        order: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u32>,
        values: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u32>,
    ) -> crate::ComResult<(), crate::NcStatus>;
}
///Interface marker for [`ISerializationSequenceAssembly`]; handles carry its object/table pair.
pub struct ISerializationSequenceAssemblyAbi {
    _never: ::core::convert::Infallible,
    _worker_traits: ::core::marker::PhantomData<*mut ()>,
}
unsafe impl<__NcSource: ?Sized> crate::__NcSupportedBy<__NcSource>
for ISerializationSequenceAssemblyAbi {}
#[repr(C)]
///C-compatible vtable for [`ISerializationSequenceAssembly`].
pub struct ISerializationSequenceAssemblyVTable {
    /// Common exact interface identity.
    pub unknown: crate::IUnknownVTable,
    /// Starts a sequence of captured values. A false result leaves the writer unchanged.
    /// If last_first is true, the pristine three-member root moves its last completed member to the front.
    /// If trailing_first is true, the first completed value becomes the sibling after the sequence.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:115:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationSequenceAssembly::begin_sequence_assembly`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///- `trailing_first` uses ABI storage `< :: core :: primitive :: bool as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: bool`. Passed by value.
    ///- `last_first` uses ABI storage `< :: core :: primitive :: bool as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: bool`. Passed by value.
    ///
    ///The success payload is `< :: core :: primitive :: bool as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub begin_sequence_assembly: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0: <::core::primitive::bool as crate::ComValue>::AbiRepr,
        __nc_arg_1: <::core::primitive::bool as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::NcMethodResult<
            <::core::primitive::bool as crate::ComValue>::AbiRepr,
        >,
    ) -> crate::NcStatus,
    /// Writes a u32 at the selected value position, to be resolved from the supplied table.
    /// Only available inside an assembly, including its trailing sibling.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:118:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationSequenceAssembly::serialize_deferred_u32`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///- `index` uses ABI storage `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u32`. Passed by value.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_deferred_u32: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_0: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Finishes with a permutation of the completed sequence value indices, starting at zero.
    /// The trailing sibling, if present, is excluded from indices and placed after the sequence.
    /// Each deferred u32 must name an entry in values. Ordinary u32 values are unchanged.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:122:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationSequenceAssembly::end_sequence_assembly`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///- `order` uses ABI storage `* const < :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `crate :: NcCopyFromBufferOffset < '_ , :: core :: primitive :: u32 >`. Supply the offset, length and pointer to aligned storage holding valid wire elements that remain live and immutable for the call. An empty buffer may use a null pointer.
    ///- `values` uses ABI storage `* const < :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `crate :: NcCopyFromBufferOffset < '_ , :: core :: primitive :: u32 >`. Supply the offset, length and pointer to aligned storage holding valid wire elements that remain live and immutable for the call. An empty buffer may use a null pointer.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub end_sequence_assembly: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_1_offset: ::core::primitive::u64,
        __nc_arg_0_1_len: ::core::primitive::u64,
        __nc_arg_0_1_ptr: *const <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        __nc_arg_1_0_offset: ::core::primitive::u64,
        __nc_arg_1_0_len: ::core::primitive::u64,
        __nc_arg_1_0_ptr: *const <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
}
unsafe impl crate::ComInterface for ISerializationSequenceAssemblyAbi {
    const INTERFACE_ID: crate::NcInterfaceId = crate::NcInterfaceId::new(
        crate::NcGuid {
            data1: 906786780u32,
            data2: 39827u16,
            data3: 23873u16,
            data4: [142u8, 195u8, 115u8, 136u8, 245u8, 94u8, 179u8, 18u8],
        },
        crate::NcAbiDigest::from_static(
            b"[c*,J1ci\xCC\xAF\x12f\x1Ei\xC01\xD9\x99\x82\x95\xC8\x91\xB5=\xAA\xA1l\x81\xBE\xA7\xD9j",
        ),
    );
    type VTable = ISerializationSequenceAssemblyVTable;
    const THREADING: crate::NcAbiThreadingMode = crate::NcAbiThreadingMode::LocalOnly;
}
#[repr(transparent)]
///Borrowed Rust method wrapper for [`ISerializationSequenceAssembly`].
pub struct ISerializationSequenceAssemblyWrapper {
    /// Object and method-table pointers borrowed from the caller's live handle.
    __nc_pointer: crate::ComInterfacePointer<ISerializationSequenceAssemblyAbi>,
}
unsafe impl crate::ComRustInterface for ISerializationSequenceAssemblyAbi {
    type Wrapper = ISerializationSequenceAssemblyWrapper;
    const __NC_INTERFACE_CHAIN: &'static [crate::NcInterfaceId] = &Self::INTERFACE_CHAIN;
    fn __nc_wrapper_ref(pointer: &crate::ComInterfacePointer<Self>) -> &Self::Wrapper {
        unsafe {
            &*(::core::ptr::from_ref(pointer)
                as *const ISerializationSequenceAssemblyWrapper)
        }
    }
    fn __nc_wrapper_mut(
        pointer: &mut crate::ComInterfacePointer<Self>,
    ) -> &mut Self::Wrapper {
        unsafe {
            &mut *(::core::ptr::from_mut(pointer)
                as *mut ISerializationSequenceAssemblyWrapper)
        }
    }
}
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_arg_0, identity as __nc_arg_1, identity as __nc_arg_0_0,
        identity as __nc_arg_0_1, identity as __nc_arg_1_0, identity as __nc_this_0,
        identity as __nc_status_0, identity as __nc_result_0, identity as __nc_out_0,
        identity as __nc_ok, identity as __nc_error, identity as __nc_ok_0,
        identity as __nc_error_0, identity as __nc_ok_1, identity as __nc_error_1,
        identity as __nc_ok_2, identity as __nc_error_2, identity as __nc_this_1,
        identity as __nc_status_1, identity as __nc_result_1, identity as __nc_out_1,
        identity as __nc_ok_3, identity as __nc_error_3, identity as __nc_ok_4,
        identity as __nc_error_4, identity as __nc_ok_5, identity as __nc_error_5,
        identity as __nc_this_2, identity as __nc_status_2, identity as __nc_result_2,
        identity as __nc_out_2, identity as __nc_ok_6, identity as __nc_error_6,
        identity as __nc_ok_7, identity as __nc_error_7, identity as __nc_ok_8,
        identity as __nc_error_8, identity as __nc_ok_9, identity as __nc_error_9,
    };
    impl ISerializationSequenceAssemblyWrapper {
        /// Starts a sequence of captured values. A false result leaves the writer unchanged.
        /// If last_first is true, the pristine three-member root moves its last completed member to the front.
        /// If trailing_first is true, the first completed value becomes the sibling after the sequence.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:115:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationSequenceAssembly::begin_sequence_assembly`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `trailing_first` is passed by value as `:: core :: primitive :: bool`.
        ///- `last_first` is passed by value as `:: core :: primitive :: bool`.
        ///
        ///On success, returns `:: core :: primitive :: bool` from the ABI out slot.
        pub fn begin_sequence_assembly(
            &mut self,
            __nc_arg_0: ::core::primitive::bool,
            __nc_arg_1: ::core::primitive::bool,
        ) -> crate::ComResult<::core::primitive::bool, crate::NcStatus> {
            let __nc_arg_0 = match crate::encode_inline(&__nc_arg_0) {
                ::core::result::Result::Ok(__nc_ok) => __nc_ok,
                ::core::result::Result::Err(__nc_error) => {
                    return crate::ComResult::Err(__nc_error);
                }
            };
            let __nc_arg_1 = match crate::encode_inline(&__nc_arg_1) {
                ::core::result::Result::Ok(__nc_ok_0) => __nc_ok_0,
                ::core::result::Result::Err(__nc_error_0) => {
                    return crate::ComResult::Err(__nc_error_0);
                }
            };
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    <::core::primitive::bool as crate::ComValue>::AbiRepr,
                >,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            let __nc_status_0 = unsafe {
                ((*__nc_this_0.vtable)
                    .begin_sequence_assembly)(
                    __nc_this_0.object,
                    __nc_arg_0,
                    __nc_arg_1,
                    __nc_out_0.as_mut_ptr(),
                )
            };
            if __nc_status_0.is_err() {
                return crate::ComResult::Err(__nc_status_0);
            }
            crate::ComResult::Ok({
                let __nc_result_0 = match unsafe {
                    __nc_out_0.assume_init_ref().ok_ref()
                } {
                    ::core::result::Result::Ok(__nc_ok_1) => __nc_ok_1,
                    ::core::result::Result::Err(__nc_error_1) => {
                        return crate::ComResult::Err(__nc_error_1);
                    }
                };
                match unsafe {
                    crate::decode_inline::<::core::primitive::bool>(__nc_result_0)
                } {
                    ::core::result::Result::Ok(__nc_ok_2) => __nc_ok_2,
                    ::core::result::Result::Err(__nc_error_2) => {
                        return crate::ComResult::Err(__nc_error_2);
                    }
                }
            })
        }
        /// Writes a u32 at the selected value position, to be resolved from the supplied table.
        /// Only available inside an assembly, including its trailing sibling.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:118:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationSequenceAssembly::serialize_deferred_u32`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `index` is passed by value as `:: core :: primitive :: u32`.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn serialize_deferred_u32(
            &mut self,
            __nc_arg_0_0: ::core::primitive::u32,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let __nc_arg_0_0 = match crate::encode_inline(&__nc_arg_0_0) {
                ::core::result::Result::Ok(__nc_ok_3) => __nc_ok_3,
                ::core::result::Result::Err(__nc_error_3) => {
                    return crate::ComResult::Err(__nc_error_3);
                }
            };
            let mut __nc_out_1 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_1 = self.__nc_pointer.as_raw();
            let __nc_status_1 = unsafe {
                ((*__nc_this_1.vtable)
                    .serialize_deferred_u32)(
                    __nc_this_1.object,
                    __nc_arg_0_0,
                    __nc_out_1.as_mut_ptr(),
                )
            };
            if __nc_status_1.is_err() {
                return crate::ComResult::Err(__nc_status_1);
            }
            {
                let () = {
                    let __nc_result_1 = match unsafe {
                        __nc_out_1.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_4) => __nc_ok_4,
                        ::core::result::Result::Err(__nc_error_4) => {
                            return crate::ComResult::Err(__nc_error_4);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_1) } {
                        ::core::result::Result::Ok(__nc_ok_5) => __nc_ok_5,
                        ::core::result::Result::Err(__nc_error_5) => {
                            return crate::ComResult::Err(__nc_error_5);
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Finishes with a permutation of the completed sequence value indices, starting at zero.
        /// The trailing sibling, if present, is excluded from indices and placed after the sequence.
        /// Each deferred u32 must name an entry in values. Ordinary u32 values are unchanged.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:122:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationSequenceAssembly::end_sequence_assembly`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `order` is passed as a safe readable `:: core :: primitive :: u32` buffer plus offset.
        ///- `values` is passed as a safe readable `:: core :: primitive :: u32` buffer plus offset.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn end_sequence_assembly(
            &mut self,
            __nc_arg_0_1: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u32>,
            __nc_arg_1_0: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u32>,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let __nc_arg_0_1 = match crate::EncodedInput::new(__nc_arg_0_1) {
                ::core::result::Result::Ok(__nc_ok_6) => __nc_ok_6,
                ::core::result::Result::Err(__nc_error_6) => {
                    return crate::ComResult::Err(__nc_error_6);
                }
            };
            let __nc_arg_1_0 = match crate::EncodedInput::new(__nc_arg_1_0) {
                ::core::result::Result::Ok(__nc_ok_7) => __nc_ok_7,
                ::core::result::Result::Err(__nc_error_7) => {
                    return crate::ComResult::Err(__nc_error_7);
                }
            };
            let mut __nc_out_2 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_2 = self.__nc_pointer.as_raw();
            let __nc_status_2 = unsafe {
                ((*__nc_this_2.vtable)
                    .end_sequence_assembly)(
                    __nc_this_2.object,
                    __nc_arg_0_1.offset(),
                    __nc_arg_0_1.len(),
                    __nc_arg_0_1.as_ptr(),
                    __nc_arg_1_0.offset(),
                    __nc_arg_1_0.len(),
                    __nc_arg_1_0.as_ptr(),
                    __nc_out_2.as_mut_ptr(),
                )
            };
            if __nc_status_2.is_err() {
                return crate::ComResult::Err(__nc_status_2);
            }
            {
                let () = {
                    let __nc_result_2 = match unsafe {
                        __nc_out_2.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_8) => __nc_ok_8,
                        ::core::result::Result::Err(__nc_error_8) => {
                            return crate::ComResult::Err(__nc_error_8);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_2) } {
                        ::core::result::Result::Ok(__nc_ok_9) => __nc_ok_9,
                        ::core::result::Result::Err(__nc_error_9) => {
                            return crate::ComResult::Err(__nc_error_9);
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
    }
};
impl ISerializationSequenceAssemblyAbi {
    /// Distinct projections in derived-first, declared-parent order.
    /// Shared ancestors occur once; repeated identities must have the same ABI.
    pub const INTERFACE_CHAIN: [crate::NcInterfaceId; 1usize] = [
        <Self as crate::ComInterface>::INTERFACE_ID,
    ];
}
impl ISerializationSequenceAssemblyAbi {
    #[doc(hidden)]
    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [
        48u8, 229u8, 77u8, 118u8, 105u8, 80u8, 111u8, 215u8, 187u8, 249u8, 191u8, 121u8,
        75u8, 167u8, 158u8, 237u8, 203u8, 102u8, 119u8, 181u8, 14u8, 120u8, 76u8, 242u8,
        230u8, 156u8, 36u8, 252u8, 59u8, 13u8, 163u8, 120u8,
    ];
}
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
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_unit: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Writes a bool value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:6:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_bool`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Writes a u8 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:8:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_u8`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Writes a u16 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:10:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_u16`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Writes a u32 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:12:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_u32`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Writes a u64 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:14:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_u64`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Writes a i8 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:16:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_i8`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Writes a i16 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:18:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_i16`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Writes a i32 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:20:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_i32`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Writes a i64 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:22:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_i64`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Writes a f32 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:24:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_f32`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Writes a f64 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:26:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_f64`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Copies one UTF-8 string during this call.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:28:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_string`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Opens optional presence; the present child completes the option.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:30:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::write_option`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Opens a named record containing exactly fields members.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:32:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::write_record`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Selects the next named field before writing its typed value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:34:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::field`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Opens a counted sequence. A nonempty sequence requires room for an immediate element in the writer's depth limit.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:36:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::write_sequence`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Opens a map; keys and values alternate for exactly pairs entries.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:38:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::write_map`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Writes a case identified by ordinal and name. A present payload completes the case.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:40:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::write_variant`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Records a failure reported by the typed caller and returns its status.
    /// A failed session returns its first stored status.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:43:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::fail`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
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
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Commits a complete document; repeated finish and further writes fail.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:45:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::finish`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub finish: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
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
            b"\xBD\r@\xB2j\xBB_\xE8\xDDX\xDC\xF9\xC42k\x8D\"\x10\xF5\x0E\xFF\xB7Q\xD4\xC8\xAA\x0F\xF5\xE3}0N",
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
    fn __nc_wrapper_ref(pointer: &crate::ComInterfacePointer<Self>) -> &Self::Wrapper {
        unsafe { &*(::core::ptr::from_ref(pointer) as *const ISerializerWrapper) }
    }
    fn __nc_wrapper_mut(
        pointer: &mut crate::ComInterfacePointer<Self>,
    ) -> &mut Self::Wrapper {
        unsafe { &mut *(::core::ptr::from_mut(pointer) as *mut ISerializerWrapper) }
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
        identity as __nc_arg_1_0, identity as __nc_this_0, identity as __nc_status_0,
        identity as __nc_result_0, identity as __nc_out_0, identity as __nc_ok,
        identity as __nc_error, identity as __nc_ok_0, identity as __nc_error_0,
        identity as __nc_this_1, identity as __nc_status_1, identity as __nc_result_1,
        identity as __nc_out_1, identity as __nc_ok_1, identity as __nc_error_1,
        identity as __nc_ok_2, identity as __nc_error_2, identity as __nc_ok_3,
        identity as __nc_error_3, identity as __nc_this_2, identity as __nc_status_2,
        identity as __nc_result_2, identity as __nc_out_2, identity as __nc_ok_4,
        identity as __nc_error_4, identity as __nc_ok_5, identity as __nc_error_5,
        identity as __nc_ok_6, identity as __nc_error_6, identity as __nc_this_3,
        identity as __nc_status_3, identity as __nc_result_3, identity as __nc_out_3,
        identity as __nc_ok_7, identity as __nc_error_7, identity as __nc_ok_8,
        identity as __nc_error_8, identity as __nc_ok_9, identity as __nc_error_9,
        identity as __nc_this_4, identity as __nc_status_4, identity as __nc_result_4,
        identity as __nc_out_4, identity as __nc_ok_10, identity as __nc_error_10,
        identity as __nc_ok_11, identity as __nc_error_11, identity as __nc_ok_12,
        identity as __nc_error_12, identity as __nc_this_5, identity as __nc_status_5,
        identity as __nc_result_5, identity as __nc_out_5, identity as __nc_ok_13,
        identity as __nc_error_13, identity as __nc_ok_14, identity as __nc_error_14,
        identity as __nc_ok_15, identity as __nc_error_15, identity as __nc_this_6,
        identity as __nc_status_6, identity as __nc_result_6, identity as __nc_out_6,
        identity as __nc_ok_16, identity as __nc_error_16, identity as __nc_ok_17,
        identity as __nc_error_17, identity as __nc_ok_18, identity as __nc_error_18,
        identity as __nc_this_7, identity as __nc_status_7, identity as __nc_result_7,
        identity as __nc_out_7, identity as __nc_ok_19, identity as __nc_error_19,
        identity as __nc_ok_20, identity as __nc_error_20, identity as __nc_ok_21,
        identity as __nc_error_21, identity as __nc_this_8, identity as __nc_status_8,
        identity as __nc_result_8, identity as __nc_out_8, identity as __nc_ok_22,
        identity as __nc_error_22, identity as __nc_ok_23, identity as __nc_error_23,
        identity as __nc_ok_24, identity as __nc_error_24, identity as __nc_this_9,
        identity as __nc_status_9, identity as __nc_result_9, identity as __nc_out_9,
        identity as __nc_ok_25, identity as __nc_error_25, identity as __nc_ok_26,
        identity as __nc_error_26, identity as __nc_ok_27, identity as __nc_error_27,
        identity as __nc_this_10, identity as __nc_status_10, identity as __nc_result_10,
        identity as __nc_out_10, identity as __nc_ok_28, identity as __nc_error_28,
        identity as __nc_ok_29, identity as __nc_error_29, identity as __nc_ok_30,
        identity as __nc_error_30, identity as __nc_this_11, identity as __nc_status_11,
        identity as __nc_result_11, identity as __nc_out_11, identity as __nc_ok_31,
        identity as __nc_error_31, identity as __nc_ok_32, identity as __nc_error_32,
        identity as __nc_ok_33, identity as __nc_error_33, identity as __nc_this_12,
        identity as __nc_status_12, identity as __nc_result_12, identity as __nc_out_12,
        identity as __nc_ok_34, identity as __nc_error_34, identity as __nc_ok_35,
        identity as __nc_error_35, identity as __nc_ok_36, identity as __nc_error_36,
        identity as __nc_this_13, identity as __nc_status_13, identity as __nc_result_13,
        identity as __nc_out_13, identity as __nc_ok_37, identity as __nc_error_37,
        identity as __nc_ok_38, identity as __nc_error_38, identity as __nc_ok_39,
        identity as __nc_error_39, identity as __nc_this_14, identity as __nc_status_14,
        identity as __nc_result_14, identity as __nc_out_14, identity as __nc_ok_40,
        identity as __nc_error_40, identity as __nc_ok_41, identity as __nc_error_41,
        identity as __nc_ok_42, identity as __nc_error_42, identity as __nc_this_15,
        identity as __nc_status_15, identity as __nc_result_15, identity as __nc_out_15,
        identity as __nc_ok_43, identity as __nc_error_43, identity as __nc_ok_44,
        identity as __nc_error_44, identity as __nc_ok_45, identity as __nc_error_45,
        identity as __nc_this_16, identity as __nc_status_16, identity as __nc_result_16,
        identity as __nc_out_16, identity as __nc_ok_46, identity as __nc_error_46,
        identity as __nc_ok_47, identity as __nc_error_47, identity as __nc_ok_48,
        identity as __nc_error_48, identity as __nc_this_17, identity as __nc_status_17,
        identity as __nc_result_17, identity as __nc_out_17, identity as __nc_ok_49,
        identity as __nc_error_49, identity as __nc_ok_50, identity as __nc_error_50,
        identity as __nc_ok_51, identity as __nc_error_51, identity as __nc_this_18,
        identity as __nc_status_18, identity as __nc_result_18, identity as __nc_out_18,
        identity as __nc_ok_52, identity as __nc_error_52, identity as __nc_ok_53,
        identity as __nc_error_53, identity as __nc_ok_54, identity as __nc_error_54,
        identity as __nc_ok_55, identity as __nc_error_55, identity as __nc_ok_56,
        identity as __nc_error_56, identity as __nc_this_19, identity as __nc_status_19,
        identity as __nc_result_19, identity as __nc_out_19, identity as __nc_ok_57,
        identity as __nc_error_57, identity as __nc_ok_58, identity as __nc_error_58,
        identity as __nc_ok_59, identity as __nc_error_59, identity as __nc_ok_60,
        identity as __nc_error_60, identity as __nc_this_20, identity as __nc_status_20,
        identity as __nc_result_20, identity as __nc_out_20, identity as __nc_ok_61,
        identity as __nc_error_61, identity as __nc_ok_62, identity as __nc_error_62,
    };
    impl ISerializerWrapper {
        /// Writes a unit value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:4:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_unit`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn serialize_unit(&mut self) -> crate::ComResult<(), crate::NcStatus> {
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            let __nc_status_0 = unsafe {
                ((*__nc_this_0.vtable)
                    .serialize_unit)(__nc_this_0.object, __nc_out_0.as_mut_ptr())
            };
            if __nc_status_0.is_err() {
                return crate::ComResult::Err(__nc_status_0);
            }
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
                            return crate::ComResult::Err(__nc_error_0);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_1);
                }
            };
            let mut __nc_out_1 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_1 = self.__nc_pointer.as_raw();
            let __nc_status_1 = unsafe {
                ((*__nc_this_1.vtable)
                    .serialize_bool)(
                    __nc_this_1.object,
                    __nc_arg_0,
                    __nc_out_1.as_mut_ptr(),
                )
            };
            if __nc_status_1.is_err() {
                return crate::ComResult::Err(__nc_status_1);
            }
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
                            return crate::ComResult::Err(__nc_error_3);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_4);
                }
            };
            let mut __nc_out_2 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_2 = self.__nc_pointer.as_raw();
            let __nc_status_2 = unsafe {
                ((*__nc_this_2.vtable)
                    .serialize_u8)(
                    __nc_this_2.object,
                    __nc_arg_0_0,
                    __nc_out_2.as_mut_ptr(),
                )
            };
            if __nc_status_2.is_err() {
                return crate::ComResult::Err(__nc_status_2);
            }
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
                            return crate::ComResult::Err(__nc_error_6);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_7);
                }
            };
            let mut __nc_out_3 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_3 = self.__nc_pointer.as_raw();
            let __nc_status_3 = unsafe {
                ((*__nc_this_3.vtable)
                    .serialize_u16)(
                    __nc_this_3.object,
                    __nc_arg_0_1,
                    __nc_out_3.as_mut_ptr(),
                )
            };
            if __nc_status_3.is_err() {
                return crate::ComResult::Err(__nc_status_3);
            }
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
                            return crate::ComResult::Err(__nc_error_9);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_10);
                }
            };
            let mut __nc_out_4 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_4 = self.__nc_pointer.as_raw();
            let __nc_status_4 = unsafe {
                ((*__nc_this_4.vtable)
                    .serialize_u32)(
                    __nc_this_4.object,
                    __nc_arg_0_2,
                    __nc_out_4.as_mut_ptr(),
                )
            };
            if __nc_status_4.is_err() {
                return crate::ComResult::Err(__nc_status_4);
            }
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
                            return crate::ComResult::Err(__nc_error_12);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_13);
                }
            };
            let mut __nc_out_5 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_5 = self.__nc_pointer.as_raw();
            let __nc_status_5 = unsafe {
                ((*__nc_this_5.vtable)
                    .serialize_u64)(
                    __nc_this_5.object,
                    __nc_arg_0_3,
                    __nc_out_5.as_mut_ptr(),
                )
            };
            if __nc_status_5.is_err() {
                return crate::ComResult::Err(__nc_status_5);
            }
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
                            return crate::ComResult::Err(__nc_error_15);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_16);
                }
            };
            let mut __nc_out_6 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_6 = self.__nc_pointer.as_raw();
            let __nc_status_6 = unsafe {
                ((*__nc_this_6.vtable)
                    .serialize_i8)(
                    __nc_this_6.object,
                    __nc_arg_0_4,
                    __nc_out_6.as_mut_ptr(),
                )
            };
            if __nc_status_6.is_err() {
                return crate::ComResult::Err(__nc_status_6);
            }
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
                            return crate::ComResult::Err(__nc_error_18);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_19);
                }
            };
            let mut __nc_out_7 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_7 = self.__nc_pointer.as_raw();
            let __nc_status_7 = unsafe {
                ((*__nc_this_7.vtable)
                    .serialize_i16)(
                    __nc_this_7.object,
                    __nc_arg_0_5,
                    __nc_out_7.as_mut_ptr(),
                )
            };
            if __nc_status_7.is_err() {
                return crate::ComResult::Err(__nc_status_7);
            }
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
                            return crate::ComResult::Err(__nc_error_21);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_22);
                }
            };
            let mut __nc_out_8 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_8 = self.__nc_pointer.as_raw();
            let __nc_status_8 = unsafe {
                ((*__nc_this_8.vtable)
                    .serialize_i32)(
                    __nc_this_8.object,
                    __nc_arg_0_6,
                    __nc_out_8.as_mut_ptr(),
                )
            };
            if __nc_status_8.is_err() {
                return crate::ComResult::Err(__nc_status_8);
            }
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
                            return crate::ComResult::Err(__nc_error_24);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_25);
                }
            };
            let mut __nc_out_9 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_9 = self.__nc_pointer.as_raw();
            let __nc_status_9 = unsafe {
                ((*__nc_this_9.vtable)
                    .serialize_i64)(
                    __nc_this_9.object,
                    __nc_arg_0_7,
                    __nc_out_9.as_mut_ptr(),
                )
            };
            if __nc_status_9.is_err() {
                return crate::ComResult::Err(__nc_status_9);
            }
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
                            return crate::ComResult::Err(__nc_error_27);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_28);
                }
            };
            let mut __nc_out_10 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_10 = self.__nc_pointer.as_raw();
            let __nc_status_10 = unsafe {
                ((*__nc_this_10.vtable)
                    .serialize_f32)(
                    __nc_this_10.object,
                    __nc_arg_0_8,
                    __nc_out_10.as_mut_ptr(),
                )
            };
            if __nc_status_10.is_err() {
                return crate::ComResult::Err(__nc_status_10);
            }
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
                            return crate::ComResult::Err(__nc_error_30);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_31);
                }
            };
            let mut __nc_out_11 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_11 = self.__nc_pointer.as_raw();
            let __nc_status_11 = unsafe {
                ((*__nc_this_11.vtable)
                    .serialize_f64)(
                    __nc_this_11.object,
                    __nc_arg_0_9,
                    __nc_out_11.as_mut_ptr(),
                )
            };
            if __nc_status_11.is_err() {
                return crate::ComResult::Err(__nc_status_11);
            }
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
                            return crate::ComResult::Err(__nc_error_33);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_34);
                }
            };
            let mut __nc_out_12 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_12 = self.__nc_pointer.as_raw();
            let __nc_status_12 = unsafe {
                ((*__nc_this_12.vtable)
                    .serialize_string)(
                    __nc_this_12.object,
                    __nc_arg_0_10.offset(),
                    __nc_arg_0_10.len(),
                    __nc_arg_0_10.as_ptr(),
                    __nc_out_12.as_mut_ptr(),
                )
            };
            if __nc_status_12.is_err() {
                return crate::ComResult::Err(__nc_status_12);
            }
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
                            return crate::ComResult::Err(__nc_error_36);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_37);
                }
            };
            let mut __nc_out_13 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_13 = self.__nc_pointer.as_raw();
            let __nc_status_13 = unsafe {
                ((*__nc_this_13.vtable)
                    .write_option)(
                    __nc_this_13.object,
                    __nc_arg_0_11,
                    __nc_out_13.as_mut_ptr(),
                )
            };
            if __nc_status_13.is_err() {
                return crate::ComResult::Err(__nc_status_13);
            }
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
                            return crate::ComResult::Err(__nc_error_39);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_40);
                }
            };
            let mut __nc_out_14 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_14 = self.__nc_pointer.as_raw();
            let __nc_status_14 = unsafe {
                ((*__nc_this_14.vtable)
                    .write_record)(
                    __nc_this_14.object,
                    __nc_arg_0_12,
                    __nc_out_14.as_mut_ptr(),
                )
            };
            if __nc_status_14.is_err() {
                return crate::ComResult::Err(__nc_status_14);
            }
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
                            return crate::ComResult::Err(__nc_error_42);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_43);
                }
            };
            let mut __nc_out_15 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_15 = self.__nc_pointer.as_raw();
            let __nc_status_15 = unsafe {
                ((*__nc_this_15.vtable)
                    .field)(
                    __nc_this_15.object,
                    __nc_arg_0_13.offset(),
                    __nc_arg_0_13.len(),
                    __nc_arg_0_13.as_ptr(),
                    __nc_out_15.as_mut_ptr(),
                )
            };
            if __nc_status_15.is_err() {
                return crate::ComResult::Err(__nc_status_15);
            }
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
                            return crate::ComResult::Err(__nc_error_45);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_46);
                }
            };
            let mut __nc_out_16 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_16 = self.__nc_pointer.as_raw();
            let __nc_status_16 = unsafe {
                ((*__nc_this_16.vtable)
                    .write_sequence)(
                    __nc_this_16.object,
                    __nc_arg_0_14,
                    __nc_out_16.as_mut_ptr(),
                )
            };
            if __nc_status_16.is_err() {
                return crate::ComResult::Err(__nc_status_16);
            }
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
                            return crate::ComResult::Err(__nc_error_48);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_49);
                }
            };
            let mut __nc_out_17 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_17 = self.__nc_pointer.as_raw();
            let __nc_status_17 = unsafe {
                ((*__nc_this_17.vtable)
                    .write_map)(
                    __nc_this_17.object,
                    __nc_arg_0_15,
                    __nc_out_17.as_mut_ptr(),
                )
            };
            if __nc_status_17.is_err() {
                return crate::ComResult::Err(__nc_status_17);
            }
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
                            return crate::ComResult::Err(__nc_error_51);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_52);
                }
            };
            let __nc_arg_1 = match crate::EncodedInput::new(__nc_arg_1) {
                ::core::result::Result::Ok(__nc_ok_53) => __nc_ok_53,
                ::core::result::Result::Err(__nc_error_53) => {
                    return crate::ComResult::Err(__nc_error_53);
                }
            };
            let __nc_arg_2 = match crate::encode_inline(&__nc_arg_2) {
                ::core::result::Result::Ok(__nc_ok_54) => __nc_ok_54,
                ::core::result::Result::Err(__nc_error_54) => {
                    return crate::ComResult::Err(__nc_error_54);
                }
            };
            let mut __nc_out_18 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_18 = self.__nc_pointer.as_raw();
            let __nc_status_18 = unsafe {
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
            if __nc_status_18.is_err() {
                return crate::ComResult::Err(__nc_status_18);
            }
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
                            return crate::ComResult::Err(__nc_error_56);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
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
                    return crate::ComResult::Err(__nc_error_57);
                }
            };
            let __nc_arg_1_0 = match crate::EncodedInput::new(__nc_arg_1_0) {
                ::core::result::Result::Ok(__nc_ok_58) => __nc_ok_58,
                ::core::result::Result::Err(__nc_error_58) => {
                    return crate::ComResult::Err(__nc_error_58);
                }
            };
            let mut __nc_out_19 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_19 = self.__nc_pointer.as_raw();
            let __nc_status_19 = unsafe {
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
            if __nc_status_19.is_err() {
                return crate::ComResult::Err(__nc_status_19);
            }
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
                            return crate::ComResult::Err(__nc_error_60);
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn finish(&mut self) -> crate::ComResult<(), crate::NcStatus> {
            let mut __nc_out_20 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_20 = self.__nc_pointer.as_raw();
            let __nc_status_20 = unsafe {
                ((*__nc_this_20.vtable)
                    .finish)(__nc_this_20.object, __nc_out_20.as_mut_ptr())
            };
            if __nc_status_20.is_err() {
                return crate::ComResult::Err(__nc_status_20);
            }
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
                            return crate::ComResult::Err(__nc_error_62);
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
        140u8, 3u8, 79u8, 37u8, 97u8, 70u8, 111u8, 112u8, 182u8, 178u8, 152u8, 228u8,
        234u8, 154u8, 150u8, 173u8, 104u8, 121u8, 26u8, 100u8, 21u8, 199u8, 160u8, 12u8,
        30u8, 71u8, 112u8, 195u8, 3u8, 183u8, 71u8, 198u8,
    ];
}
