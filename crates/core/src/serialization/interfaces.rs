// Generated from core/schemas/neocogi/com/serialization/formats.ncidl.
// Regenerate: NC_UPDATE_PERSISTENCE_BINDINGS=1 cargo test -p neocogi-idl serialization_bindings_match_idl

/// Stable logical identity of this generated contract module.
pub const MODULE_ID: crate::NcGuid = crate::NcGuid::from_fields(
    3124728653u32,
    64204u16,
    23363u16,
    [130u8, 201u8, 97u8, 37u8, 55u8, 221u8, 57u8, 31u8],
);
/// Transitive canonical ABI fingerprint of this generated module.
pub const ABI_FINGERPRINT: [::core::primitive::u8; 32] = [
    54u8, 185u8, 34u8, 224u8, 237u8, 17u8, 227u8, 5u8, 26u8, 87u8, 215u8, 198u8, 69u8,
    42u8, 34u8, 36u8, 116u8, 49u8, 40u8, 248u8, 236u8, 216u8, 165u8, 77u8, 250u8, 245u8,
    138u8, 2u8, 160u8, 40u8, 245u8, 174u8,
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
/// IDL source: `neocogi/com/serialization/formats.ncidl:158:8` (module `neocogi.com.serialization`).
pub struct DiagnosticInfo {
    /// Original failed operation's status, independent of the metadata call.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:160:5` (module `neocogi.com.serialization`).
    pub status: crate::NcStatus,
    /// Zero-based byte cursor/offset, or u64::MAX when unavailable.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:162:5` (module `neocogi.com.serialization`).
    pub byte_offset: ::core::primitive::u64,
    /// One-based source line, or zero when unavailable.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:164:5` (module `neocogi.com.serialization`).
    pub line: ::core::primitive::u32,
    /// One-based source column, or zero when unavailable.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:166:5` (module `neocogi.com.serialization`).
    pub column: ::core::primitive::u32,
    /// Diagnostic message's UTF-8 byte length.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:168:5` (module `neocogi.com.serialization`).
    pub message_len: ::core::primitive::u64,
    /// Logical field/index path's UTF-8 byte length.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:170:5` (module `neocogi.com.serialization`).
    pub path_len: ::core::primitive::u64,
}
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_budget, identity as __nc_wire, identity as __nc_raw_record,
        identity as __nc_cost, identity as __nc_field_0, identity as __nc_wire_field_0,
        identity as __nc_storage_field_0, identity as __nc_field_1,
        identity as __nc_wire_field_1, identity as __nc_storage_field_1,
        identity as __nc_field_2, identity as __nc_wire_field_2,
        identity as __nc_storage_field_2, identity as __nc_field_3,
        identity as __nc_wire_field_3, identity as __nc_storage_field_3,
        identity as __nc_field_4, identity as __nc_wire_field_4,
        identity as __nc_storage_field_4, identity as __nc_field_5,
        identity as __nc_wire_field_5, identity as __nc_storage_field_5,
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
    const _: () = {
        /// Requires durable copied identity independently of reflection.
        fn __nc_require_plain<__NcPlain: crate::AbiPlainValue>() {}
        /// Checks compiler-bound fields without runtime work.
        fn __nc_plain_fields() {
            __nc_require_plain::<crate::NcStatus>();
            __nc_require_plain::<::core::primitive::u64>();
            __nc_require_plain::<::core::primitive::u32>();
            __nc_require_plain::<::core::primitive::u32>();
            __nc_require_plain::<::core::primitive::u64>();
            __nc_require_plain::<::core::primitive::u64>();
        }
    };
    unsafe impl crate::ComValue for DiagnosticInfo {
        const BORROW_ABI_REPR: ::core::primitive::bool = {
            let mut valid = true;
            valid = valid && <crate::NcStatus as crate::ComValue>::BORROW_ABI_REPR;
            valid = valid
                && <::core::primitive::u64 as crate::ComValue>::BORROW_ABI_REPR;
            valid = valid
                && <::core::primitive::u32 as crate::ComValue>::BORROW_ABI_REPR;
            valid = valid
                && <::core::primitive::u32 as crate::ComValue>::BORROW_ABI_REPR;
            valid = valid
                && <::core::primitive::u64 as crate::ComValue>::BORROW_ABI_REPR;
            valid = valid
                && <::core::primitive::u64 as crate::ComValue>::BORROW_ABI_REPR;
            valid = valid
                && ::core::mem::size_of::<Self>()
                    == ::core::mem::size_of::<<Self as crate::ComValue>::AbiRepr>();
            valid = valid
                && ::core::mem::align_of::<Self>()
                    == ::core::mem::align_of::<<Self as crate::ComValue>::AbiRepr>();
            valid = valid
                && ::core::mem::offset_of!(Self, status)
                    == ::core::mem::offset_of!(
                        < Self as crate ::ComValue > ::AbiRepr, status
                    );
            valid = valid
                && ::core::mem::offset_of!(Self, byte_offset)
                    == ::core::mem::offset_of!(
                        < Self as crate ::ComValue > ::AbiRepr, byte_offset
                    );
            valid = valid
                && ::core::mem::offset_of!(Self, line)
                    == ::core::mem::offset_of!(
                        < Self as crate ::ComValue > ::AbiRepr, line
                    );
            valid = valid
                && ::core::mem::offset_of!(Self, column)
                    == ::core::mem::offset_of!(
                        < Self as crate ::ComValue > ::AbiRepr, column
                    );
            valid = valid
                && ::core::mem::offset_of!(Self, message_len)
                    == ::core::mem::offset_of!(
                        < Self as crate ::ComValue > ::AbiRepr, message_len
                    );
            valid = valid
                && ::core::mem::offset_of!(Self, path_len)
                    == ::core::mem::offset_of!(
                        < Self as crate ::ComValue > ::AbiRepr, path_len
                    );
            valid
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
            b"^\xF51\x18\xAA\xB8\x1F3.\x1B8z\th\x0B\x95\xE8W\x8F\xCEXC=\x83\xEF\xDC\xB0\xB1'\x9C\xA4\xF6",
        );
    }
    unsafe impl crate::ComInlineValue for DiagnosticInfo {}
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
            __nc_serializer.begin_record(6usize)?;
            __nc_serializer.field("status")?;
            crate::ComSerialize::com_serialize(&self.status, __nc_serializer)?;
            __nc_serializer.field("byte_offset")?;
            crate::ComSerialize::com_serialize(&self.byte_offset, __nc_serializer)?;
            __nc_serializer.field("line")?;
            crate::ComSerialize::com_serialize(&self.line, __nc_serializer)?;
            __nc_serializer.field("column")?;
            crate::ComSerialize::com_serialize(&self.column, __nc_serializer)?;
            __nc_serializer.field("message_len")?;
            crate::ComSerialize::com_serialize(&self.message_len, __nc_serializer)?;
            __nc_serializer.field("path_len")?;
            crate::ComSerialize::com_serialize(&self.path_len, __nc_serializer)?;
            __nc_serializer.end_record()?;
            ::core::result::Result::Ok(())
        }
    }
};
impl DiagnosticInfo {
    #[doc(hidden)]
    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [
        71u8, 146u8, 76u8, 224u8, 202u8, 191u8, 34u8, 121u8, 146u8, 234u8, 99u8, 12u8,
        166u8, 67u8, 24u8, 162u8, 195u8, 144u8, 7u8, 19u8, 88u8, 50u8, 155u8, 7u8, 132u8,
        138u8, 82u8, 15u8, 73u8, 104u8, 180u8, 135u8,
    ];
}
/// A mutable typed source; each value scope constructs one caller-owned value.
/// IDL source: `neocogi/com/serialization/formats.ncidl:59:11` (module `neocogi.com.serialization`).
pub trait IDeserializer {
    /// Opens one typed value, charging nesting and construction limits.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:61:8` (module `neocogi.com.serialization`).
    fn enter_value(&mut self) -> ::core::result::Result<(), crate::NcStatus>;
    /// Completes the current typed value after its children have been consumed.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:63:8` (module `neocogi.com.serialization`).
    fn leave_value(&mut self) -> ::core::result::Result<(), crate::NcStatus>;
    /// Reads a unit value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:65:8` (module `neocogi.com.serialization`).
    fn deserialize_unit(&mut self) -> ::core::result::Result<(), crate::NcStatus>;
    /// Acquires one validated bool value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:67:8` (module `neocogi.com.serialization`).
    fn deserialize_bool(
        &mut self,
    ) -> ::core::result::Result<::core::primitive::bool, crate::NcStatus>;
    /// Acquires one validated u8 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:69:8` (module `neocogi.com.serialization`).
    fn deserialize_u8(
        &mut self,
    ) -> ::core::result::Result<::core::primitive::u8, crate::NcStatus>;
    /// Acquires one validated u16 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:71:8` (module `neocogi.com.serialization`).
    fn deserialize_u16(
        &mut self,
    ) -> ::core::result::Result<::core::primitive::u16, crate::NcStatus>;
    /// Acquires one validated u32 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:73:8` (module `neocogi.com.serialization`).
    fn deserialize_u32(
        &mut self,
    ) -> ::core::result::Result<::core::primitive::u32, crate::NcStatus>;
    /// Acquires one validated u64 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:75:8` (module `neocogi.com.serialization`).
    fn deserialize_u64(
        &mut self,
    ) -> ::core::result::Result<::core::primitive::u64, crate::NcStatus>;
    /// Acquires one validated i8 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:77:8` (module `neocogi.com.serialization`).
    fn deserialize_i8(
        &mut self,
    ) -> ::core::result::Result<::core::primitive::i8, crate::NcStatus>;
    /// Acquires one validated i16 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:79:8` (module `neocogi.com.serialization`).
    fn deserialize_i16(
        &mut self,
    ) -> ::core::result::Result<::core::primitive::i16, crate::NcStatus>;
    /// Acquires one validated i32 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:81:8` (module `neocogi.com.serialization`).
    fn deserialize_i32(
        &mut self,
    ) -> ::core::result::Result<::core::primitive::i32, crate::NcStatus>;
    /// Acquires one validated i64 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:83:8` (module `neocogi.com.serialization`).
    fn deserialize_i64(
        &mut self,
    ) -> ::core::result::Result<::core::primitive::i64, crate::NcStatus>;
    /// Acquires one validated f32 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:85:8` (module `neocogi.com.serialization`).
    fn deserialize_f32(
        &mut self,
    ) -> ::core::result::Result<::core::primitive::f32, crate::NcStatus>;
    /// Acquires one validated f64 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:87:8` (module `neocogi.com.serialization`).
    fn deserialize_f64(
        &mut self,
    ) -> ::core::result::Result<::core::primitive::f64, crate::NcStatus>;
    /// Admits a complete UTF-8 string and reports its byte length before allocation.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:89:8` (module `neocogi.com.serialization`).
    fn string_len(
        &mut self,
    ) -> ::core::result::Result<::core::primitive::u32, crate::NcStatus>;
    /// Copies exactly the admitted string into fresh caller-owned output.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:91:8` (module `neocogi.com.serialization`).
    fn copy_string(
        &mut self,
        output: crate::NcOutputWriter<'_, ::core::primitive::u8>,
    ) -> ::core::result::Result<::core::primitive::u32, crate::NcStatus>;
    /// Reads optional presence; a present child follows within this value scope.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:93:8` (module `neocogi.com.serialization`).
    fn option_present(
        &mut self,
    ) -> ::core::result::Result<::core::primitive::bool, crate::NcStatus>;
    /// Opens a record and rejects more than maximum fields.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:95:8` (module `neocogi.com.serialization`).
    fn begin_record(
        &mut self,
        maximum: ::core::primitive::u32,
    ) -> ::core::result::Result<::core::primitive::u32, crate::NcStatus>;
    /// Selects a named field in schema order; false means genuinely absent.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:97:8` (module `neocogi.com.serialization`).
    fn field(
        &mut self,
        name: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
    ) -> ::core::result::Result<::core::primitive::bool, crate::NcStatus>;
    /// Completes the record, rejecting unconsumed or unknown fields.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:99:8` (module `neocogi.com.serialization`).
    fn end_record(&mut self) -> ::core::result::Result<(), crate::NcStatus>;
    /// Opens an ordered collection and reports its bounded element count.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:101:8` (module `neocogi.com.serialization`).
    fn begin_sequence(
        &mut self,
    ) -> ::core::result::Result<::core::primitive::u32, crate::NcStatus>;
    /// Completes the collection, rejecting unconsumed elements.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:103:8` (module `neocogi.com.serialization`).
    fn end_sequence(&mut self) -> ::core::result::Result<(), crate::NcStatus>;
    /// Opens a map and reports its bounded pair count.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:105:8` (module `neocogi.com.serialization`).
    fn begin_map(
        &mut self,
    ) -> ::core::result::Result<::core::primitive::u32, crate::NcStatus>;
    /// Completes the map.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:107:8` (module `neocogi.com.serialization`).
    fn end_map(&mut self) -> ::core::result::Result<(), crate::NcStatus>;
    /// Probes cases in declaration order; a match selects the following payload.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:109:8` (module `neocogi.com.serialization`).
    fn variant_is(
        &mut self,
        index: ::core::primitive::u32,
        name: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
    ) -> ::core::result::Result<::core::primitive::bool, crate::NcStatus>;
    /// Records a failure reported by the typed caller and returns its status.
    /// A failed session returns its first stored status.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:112:8` (module `neocogi.com.serialization`).
    fn fail(
        &mut self,
        status: crate::NcStatus,
        message: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Requires a complete root with no trailing input and closes the session.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:114:8` (module `neocogi.com.serialization`).
    fn finish(&mut self) -> ::core::result::Result<(), crate::NcStatus>;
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
    /// IDL source: `neocogi/com/serialization/formats.ncidl:61:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::enter_value`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub enter_value: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
    ) -> crate::NcStatus,
    /// Completes the current typed value after its children have been consumed.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:63:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::leave_value`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub leave_value: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
    ) -> crate::NcStatus,
    /// Reads a unit value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:65:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_unit`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_unit: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
    ) -> crate::NcStatus,
    /// Acquires one validated bool value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:67:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_bool`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///On success, `out` receives `< :: core :: primitive :: bool as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_bool: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut <::core::primitive::bool as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Acquires one validated u8 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:69:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_u8`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///On success, `out` receives `< :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_u8: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut <::core::primitive::u8 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Acquires one validated u16 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:71:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_u16`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///On success, `out` receives `< :: core :: primitive :: u16 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_u16: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut <::core::primitive::u16 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Acquires one validated u32 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:73:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_u32`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///On success, `out` receives `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_u32: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut <::core::primitive::u32 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Acquires one validated u64 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:75:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_u64`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///On success, `out` receives `< :: core :: primitive :: u64 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_u64: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut <::core::primitive::u64 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Acquires one validated i8 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:77:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_i8`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///On success, `out` receives `< :: core :: primitive :: i8 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_i8: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut <::core::primitive::i8 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Acquires one validated i16 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:79:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_i16`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///On success, `out` receives `< :: core :: primitive :: i16 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_i16: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut <::core::primitive::i16 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Acquires one validated i32 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:81:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_i32`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///On success, `out` receives `< :: core :: primitive :: i32 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_i32: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut <::core::primitive::i32 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Acquires one validated i64 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:83:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_i64`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///On success, `out` receives `< :: core :: primitive :: i64 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_i64: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut <::core::primitive::i64 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Acquires one validated f32 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:85:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_f32`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///On success, `out` receives `< :: core :: primitive :: f32 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_f32: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut <::core::primitive::f32 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Acquires one validated f64 value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:87:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::deserialize_f64`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///On success, `out` receives `< :: core :: primitive :: f64 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub deserialize_f64: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut <::core::primitive::f64 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Admits a complete UTF-8 string and reports its byte length before allocation.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:89:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::string_len`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///On success, `out` receives `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub string_len: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut <::core::primitive::u32 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Copies exactly the admitted string into fresh caller-owned output.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:91:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::copy_string`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///- `output` uses ABI storage `* mut < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcOutputWriter < '_ , :: core :: primitive :: u8 >`. Supply the offset, capacity and aligned, exclusively writable wire storage. Empty capacity may use a null element pointer. Supply a distinct, aligned writable `written: *mut u64` even for empty storage. Only the successfully reported initialized prefix may be read.
    ///
    ///On success, `out` receives `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr`.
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
        __nc_out: *mut <::core::primitive::u32 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Reads optional presence; a present child follows within this value scope.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:93:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::option_present`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///On success, `out` receives `< :: core :: primitive :: bool as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub option_present: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut <::core::primitive::bool as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Opens a record and rejects more than maximum fields.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:95:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::begin_record`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///- `maximum` uses ABI storage `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u32`. Passed by value.
    ///
    ///On success, `out` receives `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub begin_record: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_0: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        __nc_out: *mut <::core::primitive::u32 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Selects a named field in schema order; false means genuinely absent.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:97:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::field`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///- `name` uses ABI storage `* const < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcCopyFromBufferOffset < '_ , :: core :: primitive :: u8 >`. Supply the offset, length and pointer to aligned, initialized wire elements readable through the call. An empty buffer may use a null pointer.
    ///
    ///On success, `out` receives `< :: core :: primitive :: bool as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub field: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_1_offset: ::core::primitive::u64,
        __nc_arg_0_1_len: ::core::primitive::u64,
        __nc_arg_0_1_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
        __nc_out: *mut <::core::primitive::bool as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Completes the record, rejecting unconsumed or unknown fields.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:99:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::end_record`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub end_record: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
    ) -> crate::NcStatus,
    /// Opens an ordered collection and reports its bounded element count.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:101:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::begin_sequence`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///On success, `out` receives `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub begin_sequence: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut <::core::primitive::u32 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Completes the collection, rejecting unconsumed elements.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:103:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::end_sequence`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub end_sequence: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
    ) -> crate::NcStatus,
    /// Opens a map and reports its bounded pair count.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:105:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::begin_map`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///On success, `out` receives `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub begin_map: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut <::core::primitive::u32 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Completes the map.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:107:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::end_map`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub end_map: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
    ) -> crate::NcStatus,
    /// Probes cases in declaration order; a match selects the following payload.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:109:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::variant_is`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///- `index` uses ABI storage `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u32`. Passed by value.
    ///- `name` uses ABI storage `* const < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcCopyFromBufferOffset < '_ , :: core :: primitive :: u8 >`. Supply the offset, length and pointer to aligned, initialized wire elements readable through the call. An empty buffer may use a null pointer.
    ///
    ///On success, `out` receives `< :: core :: primitive :: bool as crate :: ComValue > :: AbiRepr`.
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
        __nc_out: *mut <::core::primitive::bool as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Records a failure reported by the typed caller and returns its status.
    /// A failed session returns its first stored status.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:112:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::fail`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `status` uses ABI storage `< crate :: NcStatus as crate :: ComValue > :: AbiRepr` for `crate :: NcStatus`. Passed by value.
    ///- `message` uses ABI storage `* const < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcCopyFromBufferOffset < '_ , :: core :: primitive :: u8 >`. Supply the offset, length and pointer to aligned, initialized wire elements readable through the call. An empty buffer may use a null pointer.
    ///
    ///On success, no output value is written.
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
    ) -> crate::NcStatus,
    /// Requires a complete root with no trailing input and closes the session.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:114:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`IDeserializer::finish`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub finish: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
    ) -> crate::NcStatus,
}
unsafe impl crate::ComInterface for IDeserializerAbi {
    const IID: crate::NcGuid = crate::NcGuid {
        data1: 974314803u32,
        data2: 29229u16,
        data3: 22088u16,
        data4: [191u8, 77u8, 115u8, 178u8, 221u8, 193u8, 18u8, 230u8],
    };
    const INTERFACE_ID: crate::NcInterfaceId = crate::NcInterfaceId::new(
        crate::NcGuid {
            data1: 974314803u32,
            data2: 29229u16,
            data3: 22088u16,
            data4: [191u8, 77u8, 115u8, 178u8, 221u8, 193u8, 18u8, 230u8],
        },
        IDeserializerAbi::ABI_SIGNATURE,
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
    const __NC_INTERFACE_CHAIN: &'static [&'static crate::NcInterfaceDescriptor] = &Self::INTERFACE_CHAIN;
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
        identity as __nc_arg_0_2, identity as __nc_arg_1, identity as __nc_arg_0_3,
        identity as __nc_arg_1_0, identity as __nc_this_0, identity as __nc_status_0,
        identity as __nc_result_0, identity as __nc_this_1, identity as __nc_status_1,
        identity as __nc_result_1, identity as __nc_this_2, identity as __nc_status_2,
        identity as __nc_result_2, identity as __nc_this_3, identity as __nc_status_3,
        identity as __nc_result_3, identity as __nc_out_3, identity as __nc_this_4,
        identity as __nc_status_4, identity as __nc_result_4, identity as __nc_out_4,
        identity as __nc_this_5, identity as __nc_status_5, identity as __nc_result_5,
        identity as __nc_out_5, identity as __nc_this_6, identity as __nc_status_6,
        identity as __nc_result_6, identity as __nc_out_6, identity as __nc_this_7,
        identity as __nc_status_7, identity as __nc_result_7, identity as __nc_out_7,
        identity as __nc_this_8, identity as __nc_status_8, identity as __nc_result_8,
        identity as __nc_out_8, identity as __nc_this_9, identity as __nc_status_9,
        identity as __nc_result_9, identity as __nc_out_9, identity as __nc_this_10,
        identity as __nc_status_10, identity as __nc_result_10, identity as __nc_out_10,
        identity as __nc_this_11, identity as __nc_status_11, identity as __nc_result_11,
        identity as __nc_out_11, identity as __nc_this_12, identity as __nc_status_12,
        identity as __nc_result_12, identity as __nc_out_12, identity as __nc_this_13,
        identity as __nc_status_13, identity as __nc_result_13, identity as __nc_out_13,
        identity as __nc_this_14, identity as __nc_status_14, identity as __nc_result_14,
        identity as __nc_out_14, identity as __nc_this_15, identity as __nc_status_15,
        identity as __nc_result_15, identity as __nc_out_15, identity as __nc_this_16,
        identity as __nc_status_16, identity as __nc_result_16, identity as __nc_out_16,
        identity as __nc_this_17, identity as __nc_status_17, identity as __nc_result_17,
        identity as __nc_out_17, identity as __nc_this_18, identity as __nc_status_18,
        identity as __nc_result_18, identity as __nc_out_18, identity as __nc_this_19,
        identity as __nc_status_19, identity as __nc_result_19, identity as __nc_this_20,
        identity as __nc_status_20, identity as __nc_result_20, identity as __nc_out_20,
        identity as __nc_this_21, identity as __nc_status_21, identity as __nc_result_21,
        identity as __nc_this_22, identity as __nc_status_22, identity as __nc_result_22,
        identity as __nc_out_22, identity as __nc_this_23, identity as __nc_status_23,
        identity as __nc_result_23, identity as __nc_this_24, identity as __nc_status_24,
        identity as __nc_result_24, identity as __nc_out_24, identity as __nc_this_25,
        identity as __nc_status_25, identity as __nc_result_25, identity as __nc_this_26,
        identity as __nc_status_26, identity as __nc_result_26,
    };
    impl IDeserializerWrapper {
        /// Opens one typed value, charging nesting and construction limits.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:61:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::enter_value`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `()`.
        pub fn enter_value(&mut self) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_this_0 = self.__nc_pointer.as_raw();
            let __nc_status_0 = unsafe {
                ((*__nc_this_0.vtable).enter_value)(__nc_this_0.object)
            };
            if __nc_status_0.is_err() {
                return ::core::result::Result::Err(__nc_status_0);
            }
            let __nc_result_0 = ();
            ::core::result::Result::Ok(__nc_result_0)
        }
        /// Completes the current typed value after its children have been consumed.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:63:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::leave_value`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `()`.
        pub fn leave_value(&mut self) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_this_1 = self.__nc_pointer.as_raw();
            let __nc_status_1 = unsafe {
                ((*__nc_this_1.vtable).leave_value)(__nc_this_1.object)
            };
            if __nc_status_1.is_err() {
                return ::core::result::Result::Err(__nc_status_1);
            }
            let __nc_result_1 = ();
            ::core::result::Result::Ok(__nc_result_1)
        }
        /// Reads a unit value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:65:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_unit`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `()`.
        pub fn deserialize_unit(
            &mut self,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_this_2 = self.__nc_pointer.as_raw();
            let __nc_status_2 = unsafe {
                ((*__nc_this_2.vtable).deserialize_unit)(__nc_this_2.object)
            };
            if __nc_status_2.is_err() {
                return ::core::result::Result::Err(__nc_status_2);
            }
            let __nc_result_2 = ();
            ::core::result::Result::Ok(__nc_result_2)
        }
        /// Acquires one validated bool value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:67:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_bool`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `:: core :: primitive :: bool` from the ABI out slot.
        pub fn deserialize_bool(
            &mut self,
        ) -> ::core::result::Result<::core::primitive::bool, crate::NcStatus> {
            let mut __nc_out_3 = ::core::mem::MaybeUninit::<
                <::core::primitive::bool as crate::ComValue>::AbiRepr,
            >::uninit();
            let __nc_this_3 = self.__nc_pointer.as_raw();
            let __nc_status_3 = unsafe {
                ((*__nc_this_3.vtable)
                    .deserialize_bool)(__nc_this_3.object, __nc_out_3.as_mut_ptr())
            };
            if __nc_status_3.is_err() {
                return ::core::result::Result::Err(__nc_status_3);
            }
            let __nc_result_3 = (unsafe {
                crate::decode_inline::<
                    ::core::primitive::bool,
                >(__nc_out_3.assume_init_ref())
            })?;
            ::core::result::Result::Ok(__nc_result_3)
        }
        /// Acquires one validated u8 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:69:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_u8`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `:: core :: primitive :: u8` from the ABI out slot.
        pub fn deserialize_u8(
            &mut self,
        ) -> ::core::result::Result<::core::primitive::u8, crate::NcStatus> {
            let mut __nc_out_4 = ::core::mem::MaybeUninit::<
                <::core::primitive::u8 as crate::ComValue>::AbiRepr,
            >::uninit();
            let __nc_this_4 = self.__nc_pointer.as_raw();
            let __nc_status_4 = unsafe {
                ((*__nc_this_4.vtable)
                    .deserialize_u8)(__nc_this_4.object, __nc_out_4.as_mut_ptr())
            };
            if __nc_status_4.is_err() {
                return ::core::result::Result::Err(__nc_status_4);
            }
            let __nc_result_4 = (unsafe {
                crate::decode_inline::<
                    ::core::primitive::u8,
                >(__nc_out_4.assume_init_ref())
            })?;
            ::core::result::Result::Ok(__nc_result_4)
        }
        /// Acquires one validated u16 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:71:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_u16`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `:: core :: primitive :: u16` from the ABI out slot.
        pub fn deserialize_u16(
            &mut self,
        ) -> ::core::result::Result<::core::primitive::u16, crate::NcStatus> {
            let mut __nc_out_5 = ::core::mem::MaybeUninit::<
                <::core::primitive::u16 as crate::ComValue>::AbiRepr,
            >::uninit();
            let __nc_this_5 = self.__nc_pointer.as_raw();
            let __nc_status_5 = unsafe {
                ((*__nc_this_5.vtable)
                    .deserialize_u16)(__nc_this_5.object, __nc_out_5.as_mut_ptr())
            };
            if __nc_status_5.is_err() {
                return ::core::result::Result::Err(__nc_status_5);
            }
            let __nc_result_5 = (unsafe {
                crate::decode_inline::<
                    ::core::primitive::u16,
                >(__nc_out_5.assume_init_ref())
            })?;
            ::core::result::Result::Ok(__nc_result_5)
        }
        /// Acquires one validated u32 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:73:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_u32`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `:: core :: primitive :: u32` from the ABI out slot.
        pub fn deserialize_u32(
            &mut self,
        ) -> ::core::result::Result<::core::primitive::u32, crate::NcStatus> {
            let mut __nc_out_6 = ::core::mem::MaybeUninit::<
                <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            >::uninit();
            let __nc_this_6 = self.__nc_pointer.as_raw();
            let __nc_status_6 = unsafe {
                ((*__nc_this_6.vtable)
                    .deserialize_u32)(__nc_this_6.object, __nc_out_6.as_mut_ptr())
            };
            if __nc_status_6.is_err() {
                return ::core::result::Result::Err(__nc_status_6);
            }
            let __nc_result_6 = (unsafe {
                crate::decode_inline::<
                    ::core::primitive::u32,
                >(__nc_out_6.assume_init_ref())
            })?;
            ::core::result::Result::Ok(__nc_result_6)
        }
        /// Acquires one validated u64 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:75:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_u64`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `:: core :: primitive :: u64` from the ABI out slot.
        pub fn deserialize_u64(
            &mut self,
        ) -> ::core::result::Result<::core::primitive::u64, crate::NcStatus> {
            let mut __nc_out_7 = ::core::mem::MaybeUninit::<
                <::core::primitive::u64 as crate::ComValue>::AbiRepr,
            >::uninit();
            let __nc_this_7 = self.__nc_pointer.as_raw();
            let __nc_status_7 = unsafe {
                ((*__nc_this_7.vtable)
                    .deserialize_u64)(__nc_this_7.object, __nc_out_7.as_mut_ptr())
            };
            if __nc_status_7.is_err() {
                return ::core::result::Result::Err(__nc_status_7);
            }
            let __nc_result_7 = (unsafe {
                crate::decode_inline::<
                    ::core::primitive::u64,
                >(__nc_out_7.assume_init_ref())
            })?;
            ::core::result::Result::Ok(__nc_result_7)
        }
        /// Acquires one validated i8 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:77:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_i8`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `:: core :: primitive :: i8` from the ABI out slot.
        pub fn deserialize_i8(
            &mut self,
        ) -> ::core::result::Result<::core::primitive::i8, crate::NcStatus> {
            let mut __nc_out_8 = ::core::mem::MaybeUninit::<
                <::core::primitive::i8 as crate::ComValue>::AbiRepr,
            >::uninit();
            let __nc_this_8 = self.__nc_pointer.as_raw();
            let __nc_status_8 = unsafe {
                ((*__nc_this_8.vtable)
                    .deserialize_i8)(__nc_this_8.object, __nc_out_8.as_mut_ptr())
            };
            if __nc_status_8.is_err() {
                return ::core::result::Result::Err(__nc_status_8);
            }
            let __nc_result_8 = (unsafe {
                crate::decode_inline::<
                    ::core::primitive::i8,
                >(__nc_out_8.assume_init_ref())
            })?;
            ::core::result::Result::Ok(__nc_result_8)
        }
        /// Acquires one validated i16 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:79:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_i16`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `:: core :: primitive :: i16` from the ABI out slot.
        pub fn deserialize_i16(
            &mut self,
        ) -> ::core::result::Result<::core::primitive::i16, crate::NcStatus> {
            let mut __nc_out_9 = ::core::mem::MaybeUninit::<
                <::core::primitive::i16 as crate::ComValue>::AbiRepr,
            >::uninit();
            let __nc_this_9 = self.__nc_pointer.as_raw();
            let __nc_status_9 = unsafe {
                ((*__nc_this_9.vtable)
                    .deserialize_i16)(__nc_this_9.object, __nc_out_9.as_mut_ptr())
            };
            if __nc_status_9.is_err() {
                return ::core::result::Result::Err(__nc_status_9);
            }
            let __nc_result_9 = (unsafe {
                crate::decode_inline::<
                    ::core::primitive::i16,
                >(__nc_out_9.assume_init_ref())
            })?;
            ::core::result::Result::Ok(__nc_result_9)
        }
        /// Acquires one validated i32 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:81:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_i32`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `:: core :: primitive :: i32` from the ABI out slot.
        pub fn deserialize_i32(
            &mut self,
        ) -> ::core::result::Result<::core::primitive::i32, crate::NcStatus> {
            let mut __nc_out_10 = ::core::mem::MaybeUninit::<
                <::core::primitive::i32 as crate::ComValue>::AbiRepr,
            >::uninit();
            let __nc_this_10 = self.__nc_pointer.as_raw();
            let __nc_status_10 = unsafe {
                ((*__nc_this_10.vtable)
                    .deserialize_i32)(__nc_this_10.object, __nc_out_10.as_mut_ptr())
            };
            if __nc_status_10.is_err() {
                return ::core::result::Result::Err(__nc_status_10);
            }
            let __nc_result_10 = (unsafe {
                crate::decode_inline::<
                    ::core::primitive::i32,
                >(__nc_out_10.assume_init_ref())
            })?;
            ::core::result::Result::Ok(__nc_result_10)
        }
        /// Acquires one validated i64 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:83:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_i64`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `:: core :: primitive :: i64` from the ABI out slot.
        pub fn deserialize_i64(
            &mut self,
        ) -> ::core::result::Result<::core::primitive::i64, crate::NcStatus> {
            let mut __nc_out_11 = ::core::mem::MaybeUninit::<
                <::core::primitive::i64 as crate::ComValue>::AbiRepr,
            >::uninit();
            let __nc_this_11 = self.__nc_pointer.as_raw();
            let __nc_status_11 = unsafe {
                ((*__nc_this_11.vtable)
                    .deserialize_i64)(__nc_this_11.object, __nc_out_11.as_mut_ptr())
            };
            if __nc_status_11.is_err() {
                return ::core::result::Result::Err(__nc_status_11);
            }
            let __nc_result_11 = (unsafe {
                crate::decode_inline::<
                    ::core::primitive::i64,
                >(__nc_out_11.assume_init_ref())
            })?;
            ::core::result::Result::Ok(__nc_result_11)
        }
        /// Acquires one validated f32 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:85:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_f32`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `:: core :: primitive :: f32` from the ABI out slot.
        pub fn deserialize_f32(
            &mut self,
        ) -> ::core::result::Result<::core::primitive::f32, crate::NcStatus> {
            let mut __nc_out_12 = ::core::mem::MaybeUninit::<
                <::core::primitive::f32 as crate::ComValue>::AbiRepr,
            >::uninit();
            let __nc_this_12 = self.__nc_pointer.as_raw();
            let __nc_status_12 = unsafe {
                ((*__nc_this_12.vtable)
                    .deserialize_f32)(__nc_this_12.object, __nc_out_12.as_mut_ptr())
            };
            if __nc_status_12.is_err() {
                return ::core::result::Result::Err(__nc_status_12);
            }
            let __nc_result_12 = (unsafe {
                crate::decode_inline::<
                    ::core::primitive::f32,
                >(__nc_out_12.assume_init_ref())
            })?;
            ::core::result::Result::Ok(__nc_result_12)
        }
        /// Acquires one validated f64 value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:87:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::deserialize_f64`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `:: core :: primitive :: f64` from the ABI out slot.
        pub fn deserialize_f64(
            &mut self,
        ) -> ::core::result::Result<::core::primitive::f64, crate::NcStatus> {
            let mut __nc_out_13 = ::core::mem::MaybeUninit::<
                <::core::primitive::f64 as crate::ComValue>::AbiRepr,
            >::uninit();
            let __nc_this_13 = self.__nc_pointer.as_raw();
            let __nc_status_13 = unsafe {
                ((*__nc_this_13.vtable)
                    .deserialize_f64)(__nc_this_13.object, __nc_out_13.as_mut_ptr())
            };
            if __nc_status_13.is_err() {
                return ::core::result::Result::Err(__nc_status_13);
            }
            let __nc_result_13 = (unsafe {
                crate::decode_inline::<
                    ::core::primitive::f64,
                >(__nc_out_13.assume_init_ref())
            })?;
            ::core::result::Result::Ok(__nc_result_13)
        }
        /// Admits a complete UTF-8 string and reports its byte length before allocation.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:89:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::string_len`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `:: core :: primitive :: u32` from the ABI out slot.
        pub fn string_len(
            &mut self,
        ) -> ::core::result::Result<::core::primitive::u32, crate::NcStatus> {
            let mut __nc_out_14 = ::core::mem::MaybeUninit::<
                <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            >::uninit();
            let __nc_this_14 = self.__nc_pointer.as_raw();
            let __nc_status_14 = unsafe {
                ((*__nc_this_14.vtable)
                    .string_len)(__nc_this_14.object, __nc_out_14.as_mut_ptr())
            };
            if __nc_status_14.is_err() {
                return ::core::result::Result::Err(__nc_status_14);
            }
            let __nc_result_14 = (unsafe {
                crate::decode_inline::<
                    ::core::primitive::u32,
                >(__nc_out_14.assume_init_ref())
            })?;
            ::core::result::Result::Ok(__nc_result_14)
        }
        /// Copies exactly the admitted string into fresh caller-owned output.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:91:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::copy_string`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `output` supplies output storage for `:: core :: primitive :: u8` through [`crate::NcOutput`]. See its lifecycle contract for acquisition, preparation and publication.
        ///
        ///On success, returns `:: core :: primitive :: u32` from the ABI out slot.
        pub fn copy_string(
            &mut self,
            __nc_arg_0: crate::NcOutput<'_, ::core::primitive::u8>,
        ) -> ::core::result::Result<::core::primitive::u32, crate::NcStatus> {
            let mut __nc_arg_0 = __nc_arg_0.prepare()?;
            let mut __nc_out_15 = ::core::mem::MaybeUninit::<
                <::core::primitive::u32 as crate::ComValue>::AbiRepr,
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
                return ::core::result::Result::Err(__nc_status_15);
            }
            let __nc_result_15 = (unsafe {
                crate::decode_inline::<
                    ::core::primitive::u32,
                >(__nc_out_15.assume_init_ref())
            })?;
            let __nc_arg_0 = (unsafe { __nc_arg_0.convert_output() })?;
            __nc_arg_0.publish();
            ::core::result::Result::Ok(__nc_result_15)
        }
        /// Reads optional presence; a present child follows within this value scope.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:93:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::option_present`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `:: core :: primitive :: bool` from the ABI out slot.
        pub fn option_present(
            &mut self,
        ) -> ::core::result::Result<::core::primitive::bool, crate::NcStatus> {
            let mut __nc_out_16 = ::core::mem::MaybeUninit::<
                <::core::primitive::bool as crate::ComValue>::AbiRepr,
            >::uninit();
            let __nc_this_16 = self.__nc_pointer.as_raw();
            let __nc_status_16 = unsafe {
                ((*__nc_this_16.vtable)
                    .option_present)(__nc_this_16.object, __nc_out_16.as_mut_ptr())
            };
            if __nc_status_16.is_err() {
                return ::core::result::Result::Err(__nc_status_16);
            }
            let __nc_result_16 = (unsafe {
                crate::decode_inline::<
                    ::core::primitive::bool,
                >(__nc_out_16.assume_init_ref())
            })?;
            ::core::result::Result::Ok(__nc_result_16)
        }
        /// Opens a record and rejects more than maximum fields.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:95:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::begin_record`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `maximum` is passed by value as `:: core :: primitive :: u32`.
        ///
        ///On success, returns `:: core :: primitive :: u32` from the ABI out slot.
        pub fn begin_record(
            &mut self,
            __nc_arg_0_0: ::core::primitive::u32,
        ) -> ::core::result::Result<::core::primitive::u32, crate::NcStatus> {
            let __nc_arg_0_0 = crate::encode_inline(&__nc_arg_0_0)?;
            let mut __nc_out_17 = ::core::mem::MaybeUninit::<
                <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            >::uninit();
            let __nc_this_17 = self.__nc_pointer.as_raw();
            let __nc_status_17 = unsafe {
                ((*__nc_this_17.vtable)
                    .begin_record)(
                    __nc_this_17.object,
                    __nc_arg_0_0,
                    __nc_out_17.as_mut_ptr(),
                )
            };
            if __nc_status_17.is_err() {
                return ::core::result::Result::Err(__nc_status_17);
            }
            let __nc_result_17 = (unsafe {
                crate::decode_inline::<
                    ::core::primitive::u32,
                >(__nc_out_17.assume_init_ref())
            })?;
            ::core::result::Result::Ok(__nc_result_17)
        }
        /// Selects a named field in schema order; false means genuinely absent.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:97:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::field`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `name` is passed as a safe readable `:: core :: primitive :: u8` buffer plus offset.
        ///
        ///On success, returns `:: core :: primitive :: bool` from the ABI out slot.
        pub fn field(
            &mut self,
            __nc_arg_0_1: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
        ) -> ::core::result::Result<::core::primitive::bool, crate::NcStatus> {
            let __nc_arg_0_1 = crate::EncodedInput::new(__nc_arg_0_1)?;
            let mut __nc_out_18 = ::core::mem::MaybeUninit::<
                <::core::primitive::bool as crate::ComValue>::AbiRepr,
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
                return ::core::result::Result::Err(__nc_status_18);
            }
            let __nc_result_18 = (unsafe {
                crate::decode_inline::<
                    ::core::primitive::bool,
                >(__nc_out_18.assume_init_ref())
            })?;
            ::core::result::Result::Ok(__nc_result_18)
        }
        /// Completes the record, rejecting unconsumed or unknown fields.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:99:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::end_record`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `()`.
        pub fn end_record(&mut self) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_this_19 = self.__nc_pointer.as_raw();
            let __nc_status_19 = unsafe {
                ((*__nc_this_19.vtable).end_record)(__nc_this_19.object)
            };
            if __nc_status_19.is_err() {
                return ::core::result::Result::Err(__nc_status_19);
            }
            let __nc_result_19 = ();
            ::core::result::Result::Ok(__nc_result_19)
        }
        /// Opens an ordered collection and reports its bounded element count.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:101:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::begin_sequence`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `:: core :: primitive :: u32` from the ABI out slot.
        pub fn begin_sequence(
            &mut self,
        ) -> ::core::result::Result<::core::primitive::u32, crate::NcStatus> {
            let mut __nc_out_20 = ::core::mem::MaybeUninit::<
                <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            >::uninit();
            let __nc_this_20 = self.__nc_pointer.as_raw();
            let __nc_status_20 = unsafe {
                ((*__nc_this_20.vtable)
                    .begin_sequence)(__nc_this_20.object, __nc_out_20.as_mut_ptr())
            };
            if __nc_status_20.is_err() {
                return ::core::result::Result::Err(__nc_status_20);
            }
            let __nc_result_20 = (unsafe {
                crate::decode_inline::<
                    ::core::primitive::u32,
                >(__nc_out_20.assume_init_ref())
            })?;
            ::core::result::Result::Ok(__nc_result_20)
        }
        /// Completes the collection, rejecting unconsumed elements.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:103:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::end_sequence`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `()`.
        pub fn end_sequence(&mut self) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_this_21 = self.__nc_pointer.as_raw();
            let __nc_status_21 = unsafe {
                ((*__nc_this_21.vtable).end_sequence)(__nc_this_21.object)
            };
            if __nc_status_21.is_err() {
                return ::core::result::Result::Err(__nc_status_21);
            }
            let __nc_result_21 = ();
            ::core::result::Result::Ok(__nc_result_21)
        }
        /// Opens a map and reports its bounded pair count.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:105:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::begin_map`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `:: core :: primitive :: u32` from the ABI out slot.
        pub fn begin_map(
            &mut self,
        ) -> ::core::result::Result<::core::primitive::u32, crate::NcStatus> {
            let mut __nc_out_22 = ::core::mem::MaybeUninit::<
                <::core::primitive::u32 as crate::ComValue>::AbiRepr,
            >::uninit();
            let __nc_this_22 = self.__nc_pointer.as_raw();
            let __nc_status_22 = unsafe {
                ((*__nc_this_22.vtable)
                    .begin_map)(__nc_this_22.object, __nc_out_22.as_mut_ptr())
            };
            if __nc_status_22.is_err() {
                return ::core::result::Result::Err(__nc_status_22);
            }
            let __nc_result_22 = (unsafe {
                crate::decode_inline::<
                    ::core::primitive::u32,
                >(__nc_out_22.assume_init_ref())
            })?;
            ::core::result::Result::Ok(__nc_result_22)
        }
        /// Completes the map.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:107:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::end_map`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `()`.
        pub fn end_map(&mut self) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_this_23 = self.__nc_pointer.as_raw();
            let __nc_status_23 = unsafe {
                ((*__nc_this_23.vtable).end_map)(__nc_this_23.object)
            };
            if __nc_status_23.is_err() {
                return ::core::result::Result::Err(__nc_status_23);
            }
            let __nc_result_23 = ();
            ::core::result::Result::Ok(__nc_result_23)
        }
        /// Probes cases in declaration order; a match selects the following payload.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:109:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::variant_is`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `index` is passed by value as `:: core :: primitive :: u32`.
        ///- `name` is passed as a safe readable `:: core :: primitive :: u8` buffer plus offset.
        ///
        ///On success, returns `:: core :: primitive :: bool` from the ABI out slot.
        pub fn variant_is(
            &mut self,
            __nc_arg_0_2: ::core::primitive::u32,
            __nc_arg_1: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
        ) -> ::core::result::Result<::core::primitive::bool, crate::NcStatus> {
            let __nc_arg_0_2 = crate::encode_inline(&__nc_arg_0_2)?;
            let __nc_arg_1 = crate::EncodedInput::new(__nc_arg_1)?;
            let mut __nc_out_24 = ::core::mem::MaybeUninit::<
                <::core::primitive::bool as crate::ComValue>::AbiRepr,
            >::uninit();
            let __nc_this_24 = self.__nc_pointer.as_raw();
            let __nc_status_24 = unsafe {
                ((*__nc_this_24.vtable)
                    .variant_is)(
                    __nc_this_24.object,
                    __nc_arg_0_2,
                    __nc_arg_1.offset(),
                    __nc_arg_1.len(),
                    __nc_arg_1.as_ptr(),
                    __nc_out_24.as_mut_ptr(),
                )
            };
            if __nc_status_24.is_err() {
                return ::core::result::Result::Err(__nc_status_24);
            }
            let __nc_result_24 = (unsafe {
                crate::decode_inline::<
                    ::core::primitive::bool,
                >(__nc_out_24.assume_init_ref())
            })?;
            ::core::result::Result::Ok(__nc_result_24)
        }
        /// Records a failure reported by the typed caller and returns its status.
        /// A failed session returns its first stored status.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:112:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::fail`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `status` is passed by value as `crate :: NcStatus`.
        ///- `message` is passed as a safe readable `:: core :: primitive :: u8` buffer plus offset.
        ///
        ///On success, returns `()`.
        pub fn fail(
            &mut self,
            __nc_arg_0_3: crate::NcStatus,
            __nc_arg_1_0: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_arg_0_3 = crate::encode_inline(&__nc_arg_0_3)?;
            let __nc_arg_1_0 = crate::EncodedInput::new(__nc_arg_1_0)?;
            let __nc_this_25 = self.__nc_pointer.as_raw();
            let __nc_status_25 = unsafe {
                ((*__nc_this_25.vtable)
                    .fail)(
                    __nc_this_25.object,
                    __nc_arg_0_3,
                    __nc_arg_1_0.offset(),
                    __nc_arg_1_0.len(),
                    __nc_arg_1_0.as_ptr(),
                )
            };
            if __nc_status_25.is_err() {
                return ::core::result::Result::Err(__nc_status_25);
            }
            let __nc_result_25 = ();
            ::core::result::Result::Ok(__nc_result_25)
        }
        /// Requires a complete root with no trailing input and closes the session.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:114:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`IDeserializer::finish`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `()`.
        pub fn finish(&mut self) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_this_26 = self.__nc_pointer.as_raw();
            let __nc_status_26 = unsafe {
                ((*__nc_this_26.vtable).finish)(__nc_this_26.object)
            };
            if __nc_status_26.is_err() {
                return ::core::result::Result::Err(__nc_status_26);
            }
            let __nc_result_26 = ();
            ::core::result::Result::Ok(__nc_result_26)
        }
    }
};
impl IDeserializerAbi {
    ///Canonical validation form of this interface's typed ABI contract.
    pub const ABI_SIGNATURE: crate::NcAbiDigest = crate::NcAbiDigest::from_static(
        b"\x14\x14\x94\t\xCAh\x10\x82*\x873\x99\x17\xADm\xB3\xAB4\xA8\x01\x92\r\xF5\x1D5r\xC1\x84\x01\xD3\xDF*",
    );
    ///Static descriptors for this interface's ABI methods.
    pub const METHOD_DESCRIPTORS: [crate::NcMethodDescriptor; 27usize] = [
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("enter_value"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("leave_value"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("deserialize_unit"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("deserialize_bool"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<::core::primitive::bool>(),
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("deserialize_u8"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<::core::primitive::u8>(),
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("deserialize_u16"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<::core::primitive::u16>(),
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("deserialize_u32"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<::core::primitive::u32>(),
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("deserialize_u64"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<::core::primitive::u64>(),
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("deserialize_i8"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<::core::primitive::i8>(),
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("deserialize_i16"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<::core::primitive::i16>(),
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("deserialize_i32"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<::core::primitive::i32>(),
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("deserialize_i64"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<::core::primitive::i64>(),
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("deserialize_f32"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<::core::primitive::f32>(),
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("deserialize_f64"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<::core::primitive::f64>(),
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("string_len"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<::core::primitive::u32>(),
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("copy_string"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("output"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::OutputBuffer,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_plain_type::<::core::primitive::u8>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<::core::primitive::u32>(),
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("option_present"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<::core::primitive::bool>(),
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("begin_record"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("maximum"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::u32>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<::core::primitive::u32>(),
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("field"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("name"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::CopyFromBufferOffset,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_plain_type::<::core::primitive::u8>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<::core::primitive::bool>(),
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("end_record"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("begin_sequence"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<::core::primitive::u32>(),
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("end_sequence"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("begin_map"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<::core::primitive::u32>(),
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("end_map"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("variant_is"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 2u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("index"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::u32>(),
                    ),
                },
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("name"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::CopyFromBufferOffset,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_plain_type::<::core::primitive::u8>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<::core::primitive::bool>(),
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("fail"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 2u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("status"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<crate::NcStatus>(),
                    ),
                },
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("message"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::CopyFromBufferOffset,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_plain_type::<::core::primitive::u8>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("finish"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
    ];
    ///Static ABI descriptor for this interface.
    pub const INTERFACE_DESCRIPTOR: crate::NcInterfaceDescriptor = crate::NcInterfaceDescriptor {
        interface_id: <Self as crate::ComInterface>::IID,
        qualified_name: crate::NcStaticUtf8::from_static(
            "neocogi.com.serialization.IDeserializer",
        ),
        abi_signature: Self::ABI_SIGNATURE,
        base: crate::NcInterfaceId::NONE,
        method_count: 27u32,
        methods: Self::METHOD_DESCRIPTORS.as_ptr(),
    };
    /// Distinct projections in derived-first, declared-parent order.
    /// Shared ancestors occur once; repeated identities must have the same ABI.
    pub const INTERFACE_CHAIN: [&'static crate::NcInterfaceDescriptor; 1usize] = [
        &Self::INTERFACE_DESCRIPTOR,
    ];
}
impl IDeserializerAbi {
    #[doc(hidden)]
    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [
        2u8, 169u8, 52u8, 222u8, 249u8, 23u8, 91u8, 24u8, 171u8, 118u8, 168u8, 110u8,
        235u8, 83u8, 97u8, 32u8, 223u8, 28u8, 182u8, 109u8, 228u8, 252u8, 28u8, 241u8,
        159u8, 186u8, 233u8, 200u8, 85u8, 49u8, 46u8, 239u8,
    ];
}
/// Immutable first-failure details on an owning serializer/deserializer session.
/// IDL source: `neocogi/com/serialization/formats.ncidl:174:11` (module `neocogi.com.serialization`).
pub trait ISerializationDiagnostics {
    /// Copies the first failure's status, coordinates and both text lengths.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:176:8` (module `neocogi.com.serialization`).
    fn metadata(&self) -> ::core::result::Result<self::DiagnosticInfo, crate::NcStatus>;
    /// Copies the complete message to fresh output; short capacity writes no prefix.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:178:8` (module `neocogi.com.serialization`).
    fn copy_message(
        &self,
        output: crate::NcOutputWriter<'_, ::core::primitive::u8>,
    ) -> ::core::result::Result<::core::primitive::u32, crate::NcStatus>;
    /// Copies the complete logical path, rooted at $, into fresh output.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:180:8` (module `neocogi.com.serialization`).
    fn copy_path(
        &self,
        output: crate::NcOutputWriter<'_, ::core::primitive::u8>,
    ) -> ::core::result::Result<::core::primitive::u32, crate::NcStatus>;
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
    /// IDL source: `neocogi/com/serialization/formats.ncidl:176:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationDiagnostics::metadata`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///On success, `out` receives `< self :: DiagnosticInfo as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub metadata: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut <self::DiagnosticInfo as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Copies the complete message to fresh output; short capacity writes no prefix.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:178:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationDiagnostics::copy_message`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///- `output` uses ABI storage `* mut < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcOutputWriter < '_ , :: core :: primitive :: u8 >`. Supply the offset, capacity and aligned, exclusively writable wire storage. Empty capacity may use a null element pointer. Supply a distinct, aligned writable `written: *mut u64` even for empty storage. Only the successfully reported initialized prefix may be read.
    ///
    ///On success, `out` receives `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr`.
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
        __nc_out: *mut <::core::primitive::u32 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Copies the complete logical path, rooted at $, into fresh output.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:180:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationDiagnostics::copy_path`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///- `output` uses ABI storage `* mut < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcOutputWriter < '_ , :: core :: primitive :: u8 >`. Supply the offset, capacity and aligned, exclusively writable wire storage. Empty capacity may use a null element pointer. Supply a distinct, aligned writable `written: *mut u64` even for empty storage. Only the successfully reported initialized prefix may be read.
    ///
    ///On success, `out` receives `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr`.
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
        __nc_out: *mut <::core::primitive::u32 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
}
unsafe impl crate::ComInterface for ISerializationDiagnosticsAbi {
    const IID: crate::NcGuid = crate::NcGuid {
        data1: 3478217469u32,
        data2: 8526u16,
        data3: 23497u16,
        data4: [162u8, 217u8, 71u8, 39u8, 16u8, 184u8, 184u8, 223u8],
    };
    const INTERFACE_ID: crate::NcInterfaceId = crate::NcInterfaceId::new(
        crate::NcGuid {
            data1: 3478217469u32,
            data2: 8526u16,
            data3: 23497u16,
            data4: [162u8, 217u8, 71u8, 39u8, 16u8, 184u8, 184u8, 223u8],
        },
        ISerializationDiagnosticsAbi::ABI_SIGNATURE,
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
    const __NC_INTERFACE_CHAIN: &'static [&'static crate::NcInterfaceDescriptor] = &Self::INTERFACE_CHAIN;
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
        identity as __nc_this_1, identity as __nc_status_1, identity as __nc_result_1,
        identity as __nc_out_1, identity as __nc_this_2, identity as __nc_status_2,
        identity as __nc_result_2, identity as __nc_out_2,
    };
    impl ISerializationDiagnosticsWrapper {
        /// Copies the first failure's status, coordinates and both text lengths.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:176:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationDiagnostics::metadata`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `self :: DiagnosticInfo` from the ABI out slot.
        pub fn metadata(
            &self,
        ) -> ::core::result::Result<self::DiagnosticInfo, crate::NcStatus> {
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                <self::DiagnosticInfo as crate::ComValue>::AbiRepr,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            let __nc_status_0 = unsafe {
                ((*__nc_this_0.vtable)
                    .metadata)(__nc_this_0.object, __nc_out_0.as_mut_ptr())
            };
            if __nc_status_0.is_err() {
                return ::core::result::Result::Err(__nc_status_0);
            }
            let __nc_result_0 = (unsafe {
                crate::decode_inline::<
                    self::DiagnosticInfo,
                >(__nc_out_0.assume_init_ref())
            })?;
            ::core::result::Result::Ok(__nc_result_0)
        }
        /// Copies the complete message to fresh output; short capacity writes no prefix.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:178:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationDiagnostics::copy_message`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `output` supplies output storage for `:: core :: primitive :: u8` through [`crate::NcOutput`]. See its lifecycle contract for acquisition, preparation and publication.
        ///
        ///On success, returns `:: core :: primitive :: u32` from the ABI out slot.
        pub fn copy_message(
            &self,
            __nc_arg_0: crate::NcOutput<'_, ::core::primitive::u8>,
        ) -> ::core::result::Result<::core::primitive::u32, crate::NcStatus> {
            let mut __nc_arg_0 = __nc_arg_0.prepare()?;
            let mut __nc_out_1 = ::core::mem::MaybeUninit::<
                <::core::primitive::u32 as crate::ComValue>::AbiRepr,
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
                return ::core::result::Result::Err(__nc_status_1);
            }
            let __nc_result_1 = (unsafe {
                crate::decode_inline::<
                    ::core::primitive::u32,
                >(__nc_out_1.assume_init_ref())
            })?;
            let __nc_arg_0 = (unsafe { __nc_arg_0.convert_output() })?;
            __nc_arg_0.publish();
            ::core::result::Result::Ok(__nc_result_1)
        }
        /// Copies the complete logical path, rooted at $, into fresh output.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:180:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationDiagnostics::copy_path`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `output` supplies output storage for `:: core :: primitive :: u8` through [`crate::NcOutput`]. See its lifecycle contract for acquisition, preparation and publication.
        ///
        ///On success, returns `:: core :: primitive :: u32` from the ABI out slot.
        pub fn copy_path(
            &self,
            __nc_arg_0_0: crate::NcOutput<'_, ::core::primitive::u8>,
        ) -> ::core::result::Result<::core::primitive::u32, crate::NcStatus> {
            let mut __nc_arg_0_0 = __nc_arg_0_0.prepare()?;
            let mut __nc_out_2 = ::core::mem::MaybeUninit::<
                <::core::primitive::u32 as crate::ComValue>::AbiRepr,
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
                return ::core::result::Result::Err(__nc_status_2);
            }
            let __nc_result_2 = (unsafe {
                crate::decode_inline::<
                    ::core::primitive::u32,
                >(__nc_out_2.assume_init_ref())
            })?;
            let __nc_arg_0_0 = (unsafe { __nc_arg_0_0.convert_output() })?;
            __nc_arg_0_0.publish();
            ::core::result::Result::Ok(__nc_result_2)
        }
    }
};
impl ISerializationDiagnosticsAbi {
    ///Canonical validation form of this interface's typed ABI contract.
    pub const ABI_SIGNATURE: crate::NcAbiDigest = crate::NcAbiDigest::from_static(
        b"\xDEM\x17\xD3?\xCBh\x17[\xBF<w~\x7F4\xC2@P(\xBB\x1EP\xD0\x04\xD79\x88.\xD3P\xDFc",
    );
    ///Static descriptors for this interface's ABI methods.
    pub const METHOD_DESCRIPTORS: [crate::NcMethodDescriptor; 3usize] = [
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("metadata"),
            receiver: crate::NC_ABI_RECEIVER_SHARED,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<self::DiagnosticInfo>(),
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("copy_message"),
            receiver: crate::NC_ABI_RECEIVER_SHARED,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("output"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::OutputBuffer,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_plain_type::<::core::primitive::u8>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<::core::primitive::u32>(),
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("copy_path"),
            receiver: crate::NC_ABI_RECEIVER_SHARED,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("output"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::OutputBuffer,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_plain_type::<::core::primitive::u8>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<::core::primitive::u32>(),
                ),
            },
        },
    ];
    ///Static ABI descriptor for this interface.
    pub const INTERFACE_DESCRIPTOR: crate::NcInterfaceDescriptor = crate::NcInterfaceDescriptor {
        interface_id: <Self as crate::ComInterface>::IID,
        qualified_name: crate::NcStaticUtf8::from_static(
            "neocogi.com.serialization.ISerializationDiagnostics",
        ),
        abi_signature: Self::ABI_SIGNATURE,
        base: crate::NcInterfaceId::NONE,
        method_count: 3u32,
        methods: Self::METHOD_DESCRIPTORS.as_ptr(),
    };
    /// Distinct projections in derived-first, declared-parent order.
    /// Shared ancestors occur once; repeated identities must have the same ABI.
    pub const INTERFACE_CHAIN: [&'static crate::NcInterfaceDescriptor; 1usize] = [
        &Self::INTERFACE_DESCRIPTOR,
    ];
}
impl ISerializationDiagnosticsAbi {
    #[doc(hidden)]
    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [
        12u8, 160u8, 66u8, 191u8, 132u8, 205u8, 244u8, 225u8, 255u8, 186u8, 103u8, 43u8,
        197u8, 71u8, 75u8, 4u8, 233u8, 134u8, 140u8, 214u8, 61u8, 118u8, 110u8, 253u8,
        198u8, 99u8, 20u8, 31u8, 245u8, 175u8, 123u8, 20u8,
    ];
}
/// A format plugin's shared root; each document receives its own exclusive session.
/// IDL source: `neocogi/com/serialization/formats.ncidl:142:11` (module `neocogi.com.serialization`).
pub trait ISerializationFormat {
    /// Creates a bounded serializer with format-owned output storage.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:144:8` (module `neocogi.com.serialization`).
    fn create_serializer(
        &self,
        max_bytes: ::core::primitive::u64,
        max_elements: ::core::primitive::u32,
        max_depth: ::core::primitive::u32,
        max_values: ::core::primitive::u64,
    ) -> ::core::result::Result<crate::ComBox<self::ISerializerAbi>, crate::NcStatus>;
    /// Copies the complete borrowed document into a new bounded source session.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:146:8` (module `neocogi.com.serialization`).
    fn create_deserializer(
        &self,
        input: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
        max_bytes: ::core::primitive::u64,
        max_elements: ::core::primitive::u32,
        max_depth: ::core::primitive::u32,
        max_values: ::core::primitive::u64,
    ) -> ::core::result::Result<crate::ComBox<self::IDeserializerAbi>, crate::NcStatus>;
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
    /// IDL source: `neocogi/com/serialization/formats.ncidl:144:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationFormat::create_serializer`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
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
    ///On success, `out` receives `crate :: ComBox < self :: ISerializerAbi >` for `crate :: ComBox < self :: ISerializerAbi >`. The caller receives the sole exclusive owner; interface queries cannot duplicate it.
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
        __nc_out: *mut crate::ComBox<self::ISerializerAbi>,
    ) -> crate::NcStatus,
    /// Copies the complete borrowed document into a new bounded source session.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:146:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationFormat::create_deserializer`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///- `input` uses ABI storage `* const < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcCopyFromBufferOffset < '_ , :: core :: primitive :: u8 >`. Supply the offset, length and pointer to aligned, initialized wire elements readable through the call. An empty buffer may use a null pointer.
    ///- `max_bytes` uses ABI storage `< :: core :: primitive :: u64 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u64`. Passed by value.
    ///- `max_elements` uses ABI storage `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u32`. Passed by value.
    ///- `max_depth` uses ABI storage `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u32`. Passed by value.
    ///- `max_values` uses ABI storage `< :: core :: primitive :: u64 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u64`. Passed by value.
    ///
    ///On success, `out` receives `crate :: ComBox < self :: IDeserializerAbi >` for `crate :: ComBox < self :: IDeserializerAbi >`. The caller receives the sole exclusive owner; interface queries cannot duplicate it.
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
        __nc_out: *mut crate::ComBox<self::IDeserializerAbi>,
    ) -> crate::NcStatus,
}
unsafe impl crate::ComInterface for ISerializationFormatAbi {
    const IID: crate::NcGuid = crate::NcGuid {
        data1: 2495874208u32,
        data2: 33281u16,
        data3: 23583u16,
        data4: [151u8, 222u8, 148u8, 217u8, 21u8, 175u8, 146u8, 255u8],
    };
    const INTERFACE_ID: crate::NcInterfaceId = crate::NcInterfaceId::new(
        crate::NcGuid {
            data1: 2495874208u32,
            data2: 33281u16,
            data3: 23583u16,
            data4: [151u8, 222u8, 148u8, 217u8, 21u8, 175u8, 146u8, 255u8],
        },
        ISerializationFormatAbi::ABI_SIGNATURE,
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
    const __NC_INTERFACE_CHAIN: &'static [&'static crate::NcInterfaceDescriptor] = &Self::INTERFACE_CHAIN;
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
        identity as __nc_this_0, identity as __nc_status_0, identity as __nc_result_0,
        identity as __nc_out_0, identity as __nc_this_1, identity as __nc_status_1,
        identity as __nc_result_1, identity as __nc_out_1,
    };
    impl ISerializationFormatWrapper {
        /// Creates a bounded serializer with format-owned output storage.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:144:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationFormat::create_serializer`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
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
        ) -> ::core::result::Result<
            crate::ComBox<self::ISerializerAbi>,
            crate::NcStatus,
        > {
            let __nc_arg_0 = crate::encode_inline(&__nc_arg_0)?;
            let __nc_arg_1 = crate::encode_inline(&__nc_arg_1)?;
            let __nc_arg_2 = crate::encode_inline(&__nc_arg_2)?;
            let __nc_arg_3 = crate::encode_inline(&__nc_arg_3)?;
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                crate::ComBox<self::ISerializerAbi>,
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
                return ::core::result::Result::Err(__nc_status_0);
            }
            let __nc_result_0 = unsafe { __nc_out_0.assume_init() };
            ::core::result::Result::Ok(__nc_result_0)
        }
        /// Copies the complete borrowed document into a new bounded source session.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:146:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationFormat::create_deserializer`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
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
        ) -> ::core::result::Result<
            crate::ComBox<self::IDeserializerAbi>,
            crate::NcStatus,
        > {
            let __nc_arg_0_0 = crate::EncodedInput::new(__nc_arg_0_0)?;
            let __nc_arg_1_0 = crate::encode_inline(&__nc_arg_1_0)?;
            let __nc_arg_2_0 = crate::encode_inline(&__nc_arg_2_0)?;
            let __nc_arg_3_0 = crate::encode_inline(&__nc_arg_3_0)?;
            let __nc_arg_4 = crate::encode_inline(&__nc_arg_4)?;
            let mut __nc_out_1 = ::core::mem::MaybeUninit::<
                crate::ComBox<self::IDeserializerAbi>,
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
                return ::core::result::Result::Err(__nc_status_1);
            }
            let __nc_result_1 = unsafe { __nc_out_1.assume_init() };
            ::core::result::Result::Ok(__nc_result_1)
        }
    }
};
impl ISerializationFormatAbi {
    ///Canonical validation form of this interface's typed ABI contract.
    pub const ABI_SIGNATURE: crate::NcAbiDigest = crate::NcAbiDigest::from_static(
        b"f\xA5\xA4\0\x83nc\xEC\xA1n\xEA\xF4\xE7h\x88\xC3\xC7\xBDvC\xF4\xABQ=\x99\xCFJ\xC2\x9C\xB0\x18\x01",
    );
    ///Static descriptors for this interface's ABI methods.
    pub const METHOD_DESCRIPTORS: [crate::NcMethodDescriptor; 2usize] = [
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("create_serializer"),
            receiver: crate::NC_ABI_RECEIVER_SHARED,
            param_count: 4u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("max_bytes"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::u64>(),
                    ),
                },
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("max_elements"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::u32>(),
                    ),
                },
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("max_depth"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::u32>(),
                    ),
                },
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("max_values"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::u64>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(crate::NcAbiPassing::ComBoxOut {
                    mode: <self::ISerializerAbi as crate::ComInterface>::THREADING,
                }),
                ty: crate::NcAbiTypeDescriptor::from_interface(
                    <self::ISerializerAbi as crate::ComInterface>::INTERFACE_ID,
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("create_deserializer"),
            receiver: crate::NC_ABI_RECEIVER_SHARED,
            param_count: 5u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("input"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::CopyFromBufferOffset,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_plain_type::<::core::primitive::u8>(),
                    ),
                },
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("max_bytes"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::u64>(),
                    ),
                },
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("max_elements"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::u32>(),
                    ),
                },
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("max_depth"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::u32>(),
                    ),
                },
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("max_values"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::u64>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(crate::NcAbiPassing::ComBoxOut {
                    mode: <self::IDeserializerAbi as crate::ComInterface>::THREADING,
                }),
                ty: crate::NcAbiTypeDescriptor::from_interface(
                    <self::IDeserializerAbi as crate::ComInterface>::INTERFACE_ID,
                ),
            },
        },
    ];
    ///Static ABI descriptor for this interface.
    pub const INTERFACE_DESCRIPTOR: crate::NcInterfaceDescriptor = crate::NcInterfaceDescriptor {
        interface_id: <Self as crate::ComInterface>::IID,
        qualified_name: crate::NcStaticUtf8::from_static(
            "neocogi.com.serialization.ISerializationFormat",
        ),
        abi_signature: Self::ABI_SIGNATURE,
        base: crate::NcInterfaceId::NONE,
        method_count: 2u32,
        methods: Self::METHOD_DESCRIPTORS.as_ptr(),
    };
    /// Distinct projections in derived-first, declared-parent order.
    /// Shared ancestors occur once; repeated identities must have the same ABI.
    pub const INTERFACE_CHAIN: [&'static crate::NcInterfaceDescriptor; 1usize] = [
        &Self::INTERFACE_DESCRIPTOR,
    ];
}
impl ISerializationFormatAbi {
    #[doc(hidden)]
    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [
        228u8, 254u8, 67u8, 151u8, 112u8, 33u8, 24u8, 197u8, 174u8, 125u8, 35u8, 16u8,
        32u8, 94u8, 8u8, 231u8, 99u8, 169u8, 243u8, 89u8, 196u8, 254u8, 32u8, 74u8,
        146u8, 125u8, 255u8, 105u8, 135u8, 49u8, 111u8, 78u8,
    ];
}
/// Byte output of a completed serializer, independent of its document format.
/// IDL source: `neocogi/com/serialization/formats.ncidl:118:11` (module `neocogi.com.serialization`).
pub trait ISerializationOutput {
    /// Reports the complete document length after successful finish.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:120:8` (module `neocogi.com.serialization`).
    fn byte_len(
        &self,
    ) -> ::core::result::Result<::core::primitive::u64, crate::NcStatus>;
    /// Copies the complete document; insufficient capacity publishes no prefix.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:122:8` (module `neocogi.com.serialization`).
    fn copy_to(
        &self,
        output: crate::NcOutputWriter<'_, ::core::primitive::u8>,
    ) -> ::core::result::Result<::core::primitive::u64, crate::NcStatus>;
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
    /// IDL source: `neocogi/com/serialization/formats.ncidl:120:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationOutput::byte_len`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///On success, `out` receives `< :: core :: primitive :: u64 as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub byte_len: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut <::core::primitive::u64 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Copies the complete document; insufficient capacity publishes no prefix.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:122:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationOutput::copy_to`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///- `output` uses ABI storage `* mut < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcOutputWriter < '_ , :: core :: primitive :: u8 >`. Supply the offset, capacity and aligned, exclusively writable wire storage. Empty capacity may use a null element pointer. Supply a distinct, aligned writable `written: *mut u64` even for empty storage. Only the successfully reported initialized prefix may be read.
    ///
    ///On success, `out` receives `< :: core :: primitive :: u64 as crate :: ComValue > :: AbiRepr`.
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
        __nc_out: *mut <::core::primitive::u64 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
}
unsafe impl crate::ComInterface for ISerializationOutputAbi {
    const IID: crate::NcGuid = crate::NcGuid {
        data1: 2336143355u32,
        data2: 4644u16,
        data3: 21403u16,
        data4: [188u8, 180u8, 231u8, 2u8, 75u8, 94u8, 81u8, 217u8],
    };
    const INTERFACE_ID: crate::NcInterfaceId = crate::NcInterfaceId::new(
        crate::NcGuid {
            data1: 2336143355u32,
            data2: 4644u16,
            data3: 21403u16,
            data4: [188u8, 180u8, 231u8, 2u8, 75u8, 94u8, 81u8, 217u8],
        },
        ISerializationOutputAbi::ABI_SIGNATURE,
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
    const __NC_INTERFACE_CHAIN: &'static [&'static crate::NcInterfaceDescriptor] = &Self::INTERFACE_CHAIN;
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
        identity as __nc_result_0, identity as __nc_out_0, identity as __nc_this_1,
        identity as __nc_status_1, identity as __nc_result_1, identity as __nc_out_1,
    };
    impl ISerializationOutputWrapper {
        /// Reports the complete document length after successful finish.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:120:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationOutput::byte_len`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `:: core :: primitive :: u64` from the ABI out slot.
        pub fn byte_len(
            &self,
        ) -> ::core::result::Result<::core::primitive::u64, crate::NcStatus> {
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                <::core::primitive::u64 as crate::ComValue>::AbiRepr,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            let __nc_status_0 = unsafe {
                ((*__nc_this_0.vtable)
                    .byte_len)(__nc_this_0.object, __nc_out_0.as_mut_ptr())
            };
            if __nc_status_0.is_err() {
                return ::core::result::Result::Err(__nc_status_0);
            }
            let __nc_result_0 = (unsafe {
                crate::decode_inline::<
                    ::core::primitive::u64,
                >(__nc_out_0.assume_init_ref())
            })?;
            ::core::result::Result::Ok(__nc_result_0)
        }
        /// Copies the complete document; insufficient capacity publishes no prefix.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:122:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationOutput::copy_to`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `output` supplies output storage for `:: core :: primitive :: u8` through [`crate::NcOutput`]. See its lifecycle contract for acquisition, preparation and publication.
        ///
        ///On success, returns `:: core :: primitive :: u64` from the ABI out slot.
        pub fn copy_to(
            &self,
            __nc_arg_0: crate::NcOutput<'_, ::core::primitive::u8>,
        ) -> ::core::result::Result<::core::primitive::u64, crate::NcStatus> {
            let mut __nc_arg_0 = __nc_arg_0.prepare()?;
            let mut __nc_out_1 = ::core::mem::MaybeUninit::<
                <::core::primitive::u64 as crate::ComValue>::AbiRepr,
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
                return ::core::result::Result::Err(__nc_status_1);
            }
            let __nc_result_1 = (unsafe {
                crate::decode_inline::<
                    ::core::primitive::u64,
                >(__nc_out_1.assume_init_ref())
            })?;
            let __nc_arg_0 = (unsafe { __nc_arg_0.convert_output() })?;
            __nc_arg_0.publish();
            ::core::result::Result::Ok(__nc_result_1)
        }
    }
};
impl ISerializationOutputAbi {
    ///Canonical validation form of this interface's typed ABI contract.
    pub const ABI_SIGNATURE: crate::NcAbiDigest = crate::NcAbiDigest::from_static(
        b"\xCF\xCCS\xA4\x7F\xEB\xBD\xD7M\x8E,y(\xA8\xA2\xB2\xB43\xCC*:QM5\x84{\xB8\xE4W\xEF\x8B\x0C",
    );
    ///Static descriptors for this interface's ABI methods.
    pub const METHOD_DESCRIPTORS: [crate::NcMethodDescriptor; 2usize] = [
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("byte_len"),
            receiver: crate::NC_ABI_RECEIVER_SHARED,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<::core::primitive::u64>(),
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("copy_to"),
            receiver: crate::NC_ABI_RECEIVER_SHARED,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("output"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::OutputBuffer,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_plain_type::<::core::primitive::u8>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<::core::primitive::u64>(),
                ),
            },
        },
    ];
    ///Static ABI descriptor for this interface.
    pub const INTERFACE_DESCRIPTOR: crate::NcInterfaceDescriptor = crate::NcInterfaceDescriptor {
        interface_id: <Self as crate::ComInterface>::IID,
        qualified_name: crate::NcStaticUtf8::from_static(
            "neocogi.com.serialization.ISerializationOutput",
        ),
        abi_signature: Self::ABI_SIGNATURE,
        base: crate::NcInterfaceId::NONE,
        method_count: 2u32,
        methods: Self::METHOD_DESCRIPTORS.as_ptr(),
    };
    /// Distinct projections in derived-first, declared-parent order.
    /// Shared ancestors occur once; repeated identities must have the same ABI.
    pub const INTERFACE_CHAIN: [&'static crate::NcInterfaceDescriptor; 1usize] = [
        &Self::INTERFACE_DESCRIPTOR,
    ];
}
impl ISerializationOutputAbi {
    #[doc(hidden)]
    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [
        60u8, 216u8, 26u8, 231u8, 77u8, 243u8, 147u8, 15u8, 36u8, 17u8, 44u8, 49u8,
        103u8, 174u8, 123u8, 240u8, 212u8, 145u8, 12u8, 128u8, 29u8, 37u8, 68u8, 68u8,
        118u8, 5u8, 192u8, 68u8, 79u8, 255u8, 75u8, 180u8,
    ];
}
/// One serialization plugin bundles its enabled codecs, with NCB always available.
/// IDL source: `neocogi/com/serialization/formats.ncidl:150:11` (module `neocogi.com.serialization`).
pub trait ISerializationPlugin {
    /// Returns the unconditional default NCB format factory.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:152:8` (module `neocogi.com.serialization`).
    fn default_format(
        &self,
    ) -> ::core::result::Result<
        crate::ComArc<self::ISerializationFormatAbi>,
        crate::NcStatus,
    >;
    /// Selects ncb, json or json-graph; disabled and unknown names return NC_E_NOINTERFACE.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:154:8` (module `neocogi.com.serialization`).
    fn format(
        &self,
        name: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
    ) -> ::core::result::Result<
        crate::ComArc<self::ISerializationFormatAbi>,
        crate::NcStatus,
    >;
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
    /// IDL source: `neocogi/com/serialization/formats.ncidl:152:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationPlugin::default_format`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///On success, `out` receives `crate :: ComArc < self :: ISerializationFormatAbi >` for `crate :: ComArc < self :: ISerializationFormatAbi >`. The caller receives one shared owner and releases it when finished.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub default_format: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ComArc<self::ISerializationFormatAbi>,
    ) -> crate::NcStatus,
    /// Selects ncb, json or json-graph; disabled and unknown names return NC_E_NOINTERFACE.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:154:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationPlugin::format`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///- `name` uses ABI storage `* const < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcCopyFromBufferOffset < '_ , :: core :: primitive :: u8 >`. Supply the offset, length and pointer to aligned, initialized wire elements readable through the call. An empty buffer may use a null pointer.
    ///
    ///On success, `out` receives `crate :: ComArc < self :: ISerializationFormatAbi >` for `crate :: ComArc < self :: ISerializationFormatAbi >`. The caller receives one shared owner and releases it when finished.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub format: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_offset: ::core::primitive::u64,
        __nc_arg_0_len: ::core::primitive::u64,
        __nc_arg_0_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
        __nc_out: *mut crate::ComArc<self::ISerializationFormatAbi>,
    ) -> crate::NcStatus,
}
unsafe impl crate::ComInterface for ISerializationPluginAbi {
    const IID: crate::NcGuid = crate::NcGuid {
        data1: 2947607689u32,
        data2: 56026u16,
        data3: 22309u16,
        data4: [151u8, 196u8, 39u8, 112u8, 37u8, 75u8, 55u8, 139u8],
    };
    const INTERFACE_ID: crate::NcInterfaceId = crate::NcInterfaceId::new(
        crate::NcGuid {
            data1: 2947607689u32,
            data2: 56026u16,
            data3: 22309u16,
            data4: [151u8, 196u8, 39u8, 112u8, 37u8, 75u8, 55u8, 139u8],
        },
        ISerializationPluginAbi::ABI_SIGNATURE,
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
    const __NC_INTERFACE_CHAIN: &'static [&'static crate::NcInterfaceDescriptor] = &Self::INTERFACE_CHAIN;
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
        identity as __nc_result_0, identity as __nc_out_0, identity as __nc_this_1,
        identity as __nc_status_1, identity as __nc_result_1, identity as __nc_out_1,
    };
    impl ISerializationPluginWrapper {
        /// Returns the unconditional default NCB format factory.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:152:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationPlugin::default_format`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `crate :: ComArc < self :: ISerializationFormatAbi >`. The caller receives one shared owner and releases it when finished.
        pub fn default_format(
            &self,
        ) -> ::core::result::Result<
            crate::ComArc<self::ISerializationFormatAbi>,
            crate::NcStatus,
        > {
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                crate::ComArc<self::ISerializationFormatAbi>,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            let __nc_status_0 = unsafe {
                ((*__nc_this_0.vtable)
                    .default_format)(__nc_this_0.object, __nc_out_0.as_mut_ptr())
            };
            if __nc_status_0.is_err() {
                return ::core::result::Result::Err(__nc_status_0);
            }
            let __nc_result_0 = unsafe { __nc_out_0.assume_init() };
            ::core::result::Result::Ok(__nc_result_0)
        }
        /// Selects ncb, json or json-graph; disabled and unknown names return NC_E_NOINTERFACE.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:154:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationPlugin::format`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `name` is passed as a safe readable `:: core :: primitive :: u8` buffer plus offset.
        ///
        ///On success, returns `crate :: ComArc < self :: ISerializationFormatAbi >`. The caller receives one shared owner and releases it when finished.
        pub fn format(
            &self,
            __nc_arg_0: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
        ) -> ::core::result::Result<
            crate::ComArc<self::ISerializationFormatAbi>,
            crate::NcStatus,
        > {
            let __nc_arg_0 = crate::EncodedInput::new(__nc_arg_0)?;
            let mut __nc_out_1 = ::core::mem::MaybeUninit::<
                crate::ComArc<self::ISerializationFormatAbi>,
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
                return ::core::result::Result::Err(__nc_status_1);
            }
            let __nc_result_1 = unsafe { __nc_out_1.assume_init() };
            ::core::result::Result::Ok(__nc_result_1)
        }
    }
};
impl ISerializationPluginAbi {
    ///Canonical validation form of this interface's typed ABI contract.
    pub const ABI_SIGNATURE: crate::NcAbiDigest = crate::NcAbiDigest::from_static(
        b"Q\xF7y\xD8\xD8\xBE\xD5r\xD4\xEB\xBB\x92&\x80uN~\xD0w\x9B \xFC\x9BF\x13'\xA2\x91\xC2K\xEE\xCA",
    );
    ///Static descriptors for this interface's ABI methods.
    pub const METHOD_DESCRIPTORS: [crate::NcMethodDescriptor; 2usize] = [
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("default_format"),
            receiver: crate::NC_ABI_RECEIVER_SHARED,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(crate::NcAbiPassing::ComArcOut {
                    mode: <self::ISerializationFormatAbi as crate::ComInterface>::THREADING,
                }),
                ty: crate::NcAbiTypeDescriptor::from_interface(
                    <self::ISerializationFormatAbi as crate::ComInterface>::INTERFACE_ID,
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("format"),
            receiver: crate::NC_ABI_RECEIVER_SHARED,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("name"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::CopyFromBufferOffset,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_plain_type::<::core::primitive::u8>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(crate::NcAbiPassing::ComArcOut {
                    mode: <self::ISerializationFormatAbi as crate::ComInterface>::THREADING,
                }),
                ty: crate::NcAbiTypeDescriptor::from_interface(
                    <self::ISerializationFormatAbi as crate::ComInterface>::INTERFACE_ID,
                ),
            },
        },
    ];
    ///Static ABI descriptor for this interface.
    pub const INTERFACE_DESCRIPTOR: crate::NcInterfaceDescriptor = crate::NcInterfaceDescriptor {
        interface_id: <Self as crate::ComInterface>::IID,
        qualified_name: crate::NcStaticUtf8::from_static(
            "neocogi.com.serialization.ISerializationPlugin",
        ),
        abi_signature: Self::ABI_SIGNATURE,
        base: crate::NcInterfaceId::NONE,
        method_count: 2u32,
        methods: Self::METHOD_DESCRIPTORS.as_ptr(),
    };
    /// Distinct projections in derived-first, declared-parent order.
    /// Shared ancestors occur once; repeated identities must have the same ABI.
    pub const INTERFACE_CHAIN: [&'static crate::NcInterfaceDescriptor; 1usize] = [
        &Self::INTERFACE_DESCRIPTOR,
    ];
}
impl ISerializationPluginAbi {
    #[doc(hidden)]
    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [
        52u8, 179u8, 119u8, 179u8, 85u8, 37u8, 199u8, 201u8, 135u8, 102u8, 205u8, 240u8,
        162u8, 82u8, 69u8, 96u8, 102u8, 207u8, 117u8, 237u8, 141u8, 102u8, 191u8, 173u8,
        131u8, 22u8, 47u8, 114u8, 204u8, 77u8, 215u8, 137u8,
    ];
}
/// An optional serializer capability for producing values before their sequence order is known.
/// IDL source: `neocogi/com/serialization/formats.ncidl:126:11` (module `neocogi.com.serialization`).
pub trait ISerializationSequenceAssembly {
    /// Starts one sequence in the current document. A false result leaves the writer unchanged.
    /// If trailing_first is true, the first completed value becomes the sibling after the sequence.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:129:8` (module `neocogi.com.serialization`).
    fn begin_sequence_assembly(
        &mut self,
        trailing_first: ::core::primitive::bool,
    ) -> ::core::result::Result<::core::primitive::bool, crate::NcStatus>;
    /// Writes a u32 at the selected value position, to be resolved from the supplied table.
    /// Only available inside an assembly, including its trailing sibling.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:132:8` (module `neocogi.com.serialization`).
    fn serialize_deferred_u32(
        &mut self,
        index: ::core::primitive::u32,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Finishes with a permutation of the completed sequence value indices, starting at zero.
    /// The trailing sibling, if present, is excluded from indices and placed after the sequence.
    /// Each deferred u32 must name an entry in values. Ordinary u32 values are unchanged.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:136:8` (module `neocogi.com.serialization`).
    fn end_sequence_assembly(
        &mut self,
        order: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u32>,
        values: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u32>,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Closes a nonempty counted sequence with its last supplied member moved to the front.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:138:8` (module `neocogi.com.serialization`).
    fn end_sequence_with_last_first(
        &mut self,
    ) -> ::core::result::Result<(), crate::NcStatus>;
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
    /// Starts one sequence in the current document. A false result leaves the writer unchanged.
    /// If trailing_first is true, the first completed value becomes the sibling after the sequence.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:129:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationSequenceAssembly::begin_sequence_assembly`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///- `trailing_first` uses ABI storage `< :: core :: primitive :: bool as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: bool`. Passed by value.
    ///
    ///On success, `out` receives `< :: core :: primitive :: bool as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub begin_sequence_assembly: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0: <::core::primitive::bool as crate::ComValue>::AbiRepr,
        __nc_out: *mut <::core::primitive::bool as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Writes a u32 at the selected value position, to be resolved from the supplied table.
    /// Only available inside an assembly, including its trailing sibling.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:132:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationSequenceAssembly::serialize_deferred_u32`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `index` uses ABI storage `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u32`. Passed by value.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_deferred_u32: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_0: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Finishes with a permutation of the completed sequence value indices, starting at zero.
    /// The trailing sibling, if present, is excluded from indices and placed after the sequence.
    /// Each deferred u32 must name an entry in values. Ordinary u32 values are unchanged.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:136:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationSequenceAssembly::end_sequence_assembly`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `order` uses ABI storage `* const < :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `crate :: NcCopyFromBufferOffset < '_ , :: core :: primitive :: u32 >`. Supply the offset, length and pointer to aligned, initialized wire elements readable through the call. An empty buffer may use a null pointer.
    ///- `values` uses ABI storage `* const < :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `crate :: NcCopyFromBufferOffset < '_ , :: core :: primitive :: u32 >`. Supply the offset, length and pointer to aligned, initialized wire elements readable through the call. An empty buffer may use a null pointer.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub end_sequence_assembly: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_1_offset: ::core::primitive::u64,
        __nc_arg_0_1_len: ::core::primitive::u64,
        __nc_arg_0_1_ptr: *const <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        __nc_arg_1_offset: ::core::primitive::u64,
        __nc_arg_1_len: ::core::primitive::u64,
        __nc_arg_1_ptr: *const <::core::primitive::u32 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Closes a nonempty counted sequence with its last supplied member moved to the front.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:138:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializationSequenceAssembly::end_sequence_with_last_first`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub end_sequence_with_last_first: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
    ) -> crate::NcStatus,
}
unsafe impl crate::ComInterface for ISerializationSequenceAssemblyAbi {
    const IID: crate::NcGuid = crate::NcGuid {
        data1: 906786780u32,
        data2: 39827u16,
        data3: 23873u16,
        data4: [142u8, 195u8, 115u8, 136u8, 245u8, 94u8, 179u8, 18u8],
    };
    const INTERFACE_ID: crate::NcInterfaceId = crate::NcInterfaceId::new(
        crate::NcGuid {
            data1: 906786780u32,
            data2: 39827u16,
            data3: 23873u16,
            data4: [142u8, 195u8, 115u8, 136u8, 245u8, 94u8, 179u8, 18u8],
        },
        ISerializationSequenceAssemblyAbi::ABI_SIGNATURE,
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
    const __NC_INTERFACE_CHAIN: &'static [&'static crate::NcInterfaceDescriptor] = &Self::INTERFACE_CHAIN;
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
        identity as __nc_arg_0, identity as __nc_arg_0_0, identity as __nc_arg_0_1,
        identity as __nc_arg_1, identity as __nc_this_0, identity as __nc_status_0,
        identity as __nc_result_0, identity as __nc_out_0, identity as __nc_this_1,
        identity as __nc_status_1, identity as __nc_result_1, identity as __nc_this_2,
        identity as __nc_status_2, identity as __nc_result_2, identity as __nc_this_3,
        identity as __nc_status_3, identity as __nc_result_3,
    };
    impl ISerializationSequenceAssemblyWrapper {
        /// Starts one sequence in the current document. A false result leaves the writer unchanged.
        /// If trailing_first is true, the first completed value becomes the sibling after the sequence.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:129:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationSequenceAssembly::begin_sequence_assembly`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `trailing_first` is passed by value as `:: core :: primitive :: bool`.
        ///
        ///On success, returns `:: core :: primitive :: bool` from the ABI out slot.
        pub fn begin_sequence_assembly(
            &mut self,
            __nc_arg_0: ::core::primitive::bool,
        ) -> ::core::result::Result<::core::primitive::bool, crate::NcStatus> {
            let __nc_arg_0 = crate::encode_inline(&__nc_arg_0)?;
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                <::core::primitive::bool as crate::ComValue>::AbiRepr,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            let __nc_status_0 = unsafe {
                ((*__nc_this_0.vtable)
                    .begin_sequence_assembly)(
                    __nc_this_0.object,
                    __nc_arg_0,
                    __nc_out_0.as_mut_ptr(),
                )
            };
            if __nc_status_0.is_err() {
                return ::core::result::Result::Err(__nc_status_0);
            }
            let __nc_result_0 = (unsafe {
                crate::decode_inline::<
                    ::core::primitive::bool,
                >(__nc_out_0.assume_init_ref())
            })?;
            ::core::result::Result::Ok(__nc_result_0)
        }
        /// Writes a u32 at the selected value position, to be resolved from the supplied table.
        /// Only available inside an assembly, including its trailing sibling.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:132:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationSequenceAssembly::serialize_deferred_u32`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `index` is passed by value as `:: core :: primitive :: u32`.
        ///
        ///On success, returns `()`.
        pub fn serialize_deferred_u32(
            &mut self,
            __nc_arg_0_0: ::core::primitive::u32,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_arg_0_0 = crate::encode_inline(&__nc_arg_0_0)?;
            let __nc_this_1 = self.__nc_pointer.as_raw();
            let __nc_status_1 = unsafe {
                ((*__nc_this_1.vtable)
                    .serialize_deferred_u32)(__nc_this_1.object, __nc_arg_0_0)
            };
            if __nc_status_1.is_err() {
                return ::core::result::Result::Err(__nc_status_1);
            }
            let __nc_result_1 = ();
            ::core::result::Result::Ok(__nc_result_1)
        }
        /// Finishes with a permutation of the completed sequence value indices, starting at zero.
        /// The trailing sibling, if present, is excluded from indices and placed after the sequence.
        /// Each deferred u32 must name an entry in values. Ordinary u32 values are unchanged.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:136:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationSequenceAssembly::end_sequence_assembly`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `order` is passed as a safe readable `:: core :: primitive :: u32` buffer plus offset.
        ///- `values` is passed as a safe readable `:: core :: primitive :: u32` buffer plus offset.
        ///
        ///On success, returns `()`.
        pub fn end_sequence_assembly(
            &mut self,
            __nc_arg_0_1: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u32>,
            __nc_arg_1: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u32>,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_arg_0_1 = crate::EncodedInput::new(__nc_arg_0_1)?;
            let __nc_arg_1 = crate::EncodedInput::new(__nc_arg_1)?;
            let __nc_this_2 = self.__nc_pointer.as_raw();
            let __nc_status_2 = unsafe {
                ((*__nc_this_2.vtable)
                    .end_sequence_assembly)(
                    __nc_this_2.object,
                    __nc_arg_0_1.offset(),
                    __nc_arg_0_1.len(),
                    __nc_arg_0_1.as_ptr(),
                    __nc_arg_1.offset(),
                    __nc_arg_1.len(),
                    __nc_arg_1.as_ptr(),
                )
            };
            if __nc_status_2.is_err() {
                return ::core::result::Result::Err(__nc_status_2);
            }
            let __nc_result_2 = ();
            ::core::result::Result::Ok(__nc_result_2)
        }
        /// Closes a nonempty counted sequence with its last supplied member moved to the front.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:138:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializationSequenceAssembly::end_sequence_with_last_first`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `()`.
        pub fn end_sequence_with_last_first(
            &mut self,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_this_3 = self.__nc_pointer.as_raw();
            let __nc_status_3 = unsafe {
                ((*__nc_this_3.vtable).end_sequence_with_last_first)(__nc_this_3.object)
            };
            if __nc_status_3.is_err() {
                return ::core::result::Result::Err(__nc_status_3);
            }
            let __nc_result_3 = ();
            ::core::result::Result::Ok(__nc_result_3)
        }
    }
};
impl ISerializationSequenceAssemblyAbi {
    ///Canonical validation form of this interface's typed ABI contract.
    pub const ABI_SIGNATURE: crate::NcAbiDigest = crate::NcAbiDigest::from_static(
        b".<2p'\t\x85\x13w\x13\xD4\x93CCOS\xCF\xE7T\xF5e!~\x97vRC\x8A\ta\xB7i",
    );
    ///Static descriptors for this interface's ABI methods.
    pub const METHOD_DESCRIPTORS: [crate::NcMethodDescriptor; 4usize] = [
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("begin_sequence_assembly"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("trailing_first"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::bool>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Out,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(
                    crate::__nc_abi_type::<::core::primitive::bool>(),
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("serialize_deferred_u32"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("index"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::u32>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("end_sequence_assembly"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 2u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("order"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::CopyFromBufferOffset,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_plain_type::<::core::primitive::u32>(),
                    ),
                },
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("values"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::CopyFromBufferOffset,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_plain_type::<::core::primitive::u32>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("end_sequence_with_last_first"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
    ];
    ///Static ABI descriptor for this interface.
    pub const INTERFACE_DESCRIPTOR: crate::NcInterfaceDescriptor = crate::NcInterfaceDescriptor {
        interface_id: <Self as crate::ComInterface>::IID,
        qualified_name: crate::NcStaticUtf8::from_static(
            "neocogi.com.serialization.ISerializationSequenceAssembly",
        ),
        abi_signature: Self::ABI_SIGNATURE,
        base: crate::NcInterfaceId::NONE,
        method_count: 4u32,
        methods: Self::METHOD_DESCRIPTORS.as_ptr(),
    };
    /// Distinct projections in derived-first, declared-parent order.
    /// Shared ancestors occur once; repeated identities must have the same ABI.
    pub const INTERFACE_CHAIN: [&'static crate::NcInterfaceDescriptor; 1usize] = [
        &Self::INTERFACE_DESCRIPTOR,
    ];
}
impl ISerializationSequenceAssemblyAbi {
    #[doc(hidden)]
    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [
        149u8, 65u8, 156u8, 88u8, 128u8, 100u8, 48u8, 89u8, 68u8, 222u8, 38u8, 7u8, 9u8,
        51u8, 250u8, 114u8, 243u8, 12u8, 13u8, 182u8, 68u8, 214u8, 163u8, 28u8, 21u8,
        132u8, 217u8, 31u8, 160u8, 88u8, 215u8, 146u8,
    ];
}
/// A mutable format session. Failures poison it; finish commits one complete document.
/// IDL source: `neocogi/com/serialization/formats.ncidl:2:11` (module `neocogi.com.serialization`).
pub trait ISerializer {
    /// Writes a unit value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:4:8` (module `neocogi.com.serialization`).
    fn serialize_unit(&mut self) -> ::core::result::Result<(), crate::NcStatus>;
    /// Writes a bool value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:6:8` (module `neocogi.com.serialization`).
    fn serialize_bool(
        &mut self,
        value: ::core::primitive::bool,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Writes a u8 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:8:8` (module `neocogi.com.serialization`).
    fn serialize_u8(
        &mut self,
        value: ::core::primitive::u8,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Writes a u16 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:10:8` (module `neocogi.com.serialization`).
    fn serialize_u16(
        &mut self,
        value: ::core::primitive::u16,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Writes a u32 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:12:8` (module `neocogi.com.serialization`).
    fn serialize_u32(
        &mut self,
        value: ::core::primitive::u32,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Writes a u64 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:14:8` (module `neocogi.com.serialization`).
    fn serialize_u64(
        &mut self,
        value: ::core::primitive::u64,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Writes a i8 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:16:8` (module `neocogi.com.serialization`).
    fn serialize_i8(
        &mut self,
        value: ::core::primitive::i8,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Writes a i16 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:18:8` (module `neocogi.com.serialization`).
    fn serialize_i16(
        &mut self,
        value: ::core::primitive::i16,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Writes a i32 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:20:8` (module `neocogi.com.serialization`).
    fn serialize_i32(
        &mut self,
        value: ::core::primitive::i32,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Writes a i64 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:22:8` (module `neocogi.com.serialization`).
    fn serialize_i64(
        &mut self,
        value: ::core::primitive::i64,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Writes a f32 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:24:8` (module `neocogi.com.serialization`).
    fn serialize_f32(
        &mut self,
        value: ::core::primitive::f32,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Writes a f64 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:26:8` (module `neocogi.com.serialization`).
    fn serialize_f64(
        &mut self,
        value: ::core::primitive::f64,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Copies one UTF-8 string during this call.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:28:8` (module `neocogi.com.serialization`).
    fn serialize_string(
        &mut self,
        value: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Opens optional presence; the present child follows before end_option.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:30:8` (module `neocogi.com.serialization`).
    fn begin_option(
        &mut self,
        present: ::core::primitive::bool,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Completes the optional value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:32:8` (module `neocogi.com.serialization`).
    fn end_option(&mut self) -> ::core::result::Result<(), crate::NcStatus>;
    /// Opens a named record containing exactly fields members.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:34:8` (module `neocogi.com.serialization`).
    fn begin_record(
        &mut self,
        fields: ::core::primitive::u32,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Selects the next named field before writing its typed value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:36:8` (module `neocogi.com.serialization`).
    fn field(
        &mut self,
        name: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Completes the record.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:38:8` (module `neocogi.com.serialization`).
    fn end_record(&mut self) -> ::core::result::Result<(), crate::NcStatus>;
    /// Opens a counted sequence. A nonempty sequence requires room for an immediate element in the writer's depth limit.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:40:8` (module `neocogi.com.serialization`).
    fn begin_sequence(
        &mut self,
        length: ::core::primitive::u32,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Completes the collection.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:42:8` (module `neocogi.com.serialization`).
    fn end_sequence(&mut self) -> ::core::result::Result<(), crate::NcStatus>;
    /// Opens a map; keys and values alternate for exactly pairs entries.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:44:8` (module `neocogi.com.serialization`).
    fn begin_map(
        &mut self,
        pairs: ::core::primitive::u32,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Completes the map.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:46:8` (module `neocogi.com.serialization`).
    fn end_map(&mut self) -> ::core::result::Result<(), crate::NcStatus>;
    /// Opens a case identified by both declaration ordinal and authored name.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:48:8` (module `neocogi.com.serialization`).
    fn begin_variant(
        &mut self,
        index: ::core::primitive::u32,
        name: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Completes the selected case and its optional payload.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:50:8` (module `neocogi.com.serialization`).
    fn end_variant(&mut self) -> ::core::result::Result<(), crate::NcStatus>;
    /// Records a failure reported by the typed caller and returns its status.
    /// A failed session returns its first stored status.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:53:8` (module `neocogi.com.serialization`).
    fn fail(
        &mut self,
        status: crate::NcStatus,
        message: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Commits a complete document; repeated finish and further writes fail.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:55:8` (module `neocogi.com.serialization`).
    fn finish(&mut self) -> ::core::result::Result<(), crate::NcStatus>;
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
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_unit: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
    ) -> crate::NcStatus,
    /// Writes a bool value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:6:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_bool`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `value` uses ABI storage `< :: core :: primitive :: bool as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: bool`. Passed by value.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_bool: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0: <::core::primitive::bool as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Writes a u8 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:8:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_u8`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `value` uses ABI storage `< :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u8`. Passed by value.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_u8: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_0: <::core::primitive::u8 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Writes a u16 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:10:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_u16`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `value` uses ABI storage `< :: core :: primitive :: u16 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u16`. Passed by value.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_u16: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_1: <::core::primitive::u16 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Writes a u32 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:12:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_u32`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `value` uses ABI storage `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u32`. Passed by value.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_u32: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_2: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Writes a u64 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:14:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_u64`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `value` uses ABI storage `< :: core :: primitive :: u64 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u64`. Passed by value.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_u64: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_3: <::core::primitive::u64 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Writes a i8 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:16:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_i8`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `value` uses ABI storage `< :: core :: primitive :: i8 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: i8`. Passed by value.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_i8: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_4: <::core::primitive::i8 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Writes a i16 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:18:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_i16`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `value` uses ABI storage `< :: core :: primitive :: i16 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: i16`. Passed by value.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_i16: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_5: <::core::primitive::i16 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Writes a i32 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:20:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_i32`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `value` uses ABI storage `< :: core :: primitive :: i32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: i32`. Passed by value.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_i32: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_6: <::core::primitive::i32 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Writes a i64 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:22:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_i64`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `value` uses ABI storage `< :: core :: primitive :: i64 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: i64`. Passed by value.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_i64: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_7: <::core::primitive::i64 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Writes a f32 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:24:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_f32`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `value` uses ABI storage `< :: core :: primitive :: f32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: f32`. Passed by value.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_f32: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_8: <::core::primitive::f32 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Writes a f64 value with its declared width.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:26:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_f64`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `value` uses ABI storage `< :: core :: primitive :: f64 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: f64`. Passed by value.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_f64: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_9: <::core::primitive::f64 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Copies one UTF-8 string during this call.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:28:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::serialize_string`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `value` uses ABI storage `* const < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcCopyFromBufferOffset < '_ , :: core :: primitive :: u8 >`. Supply the offset, length and pointer to aligned, initialized wire elements readable through the call. An empty buffer may use a null pointer.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub serialize_string: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_10_offset: ::core::primitive::u64,
        __nc_arg_0_10_len: ::core::primitive::u64,
        __nc_arg_0_10_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Opens optional presence; the present child follows before end_option.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:30:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::begin_option`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `present` uses ABI storage `< :: core :: primitive :: bool as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: bool`. Passed by value.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub begin_option: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_11: <::core::primitive::bool as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Completes the optional value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:32:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::end_option`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub end_option: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
    ) -> crate::NcStatus,
    /// Opens a named record containing exactly fields members.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:34:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::begin_record`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `fields` uses ABI storage `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u32`. Passed by value.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub begin_record: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_12: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Selects the next named field before writing its typed value.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:36:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::field`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `name` uses ABI storage `* const < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcCopyFromBufferOffset < '_ , :: core :: primitive :: u8 >`. Supply the offset, length and pointer to aligned, initialized wire elements readable through the call. An empty buffer may use a null pointer.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub field: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_13_offset: ::core::primitive::u64,
        __nc_arg_0_13_len: ::core::primitive::u64,
        __nc_arg_0_13_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Completes the record.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:38:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::end_record`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub end_record: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
    ) -> crate::NcStatus,
    /// Opens a counted sequence. A nonempty sequence requires room for an immediate element in the writer's depth limit.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:40:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::begin_sequence`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `length` uses ABI storage `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u32`. Passed by value.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub begin_sequence: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_14: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Completes the collection.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:42:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::end_sequence`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub end_sequence: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
    ) -> crate::NcStatus,
    /// Opens a map; keys and values alternate for exactly pairs entries.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:44:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::begin_map`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `pairs` uses ABI storage `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u32`. Passed by value.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub begin_map: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_15: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Completes the map.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:46:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::end_map`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub end_map: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
    ) -> crate::NcStatus,
    /// Opens a case identified by both declaration ordinal and authored name.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:48:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::begin_variant`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `index` uses ABI storage `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u32`. Passed by value.
    ///- `name` uses ABI storage `* const < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcCopyFromBufferOffset < '_ , :: core :: primitive :: u8 >`. Supply the offset, length and pointer to aligned, initialized wire elements readable through the call. An empty buffer may use a null pointer.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub begin_variant: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_16: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
        __nc_arg_1_offset: ::core::primitive::u64,
        __nc_arg_1_len: ::core::primitive::u64,
        __nc_arg_1_ptr: *const <::core::primitive::u8 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Completes the selected case and its optional payload.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:50:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::end_variant`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub end_variant: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
    ) -> crate::NcStatus,
    /// Records a failure reported by the typed caller and returns its status.
    /// A failed session returns its first stored status.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:53:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::fail`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `status` uses ABI storage `< crate :: NcStatus as crate :: ComValue > :: AbiRepr` for `crate :: NcStatus`. Passed by value.
    ///- `message` uses ABI storage `* const < :: core :: primitive :: u8 as crate :: ComValue > :: AbiRepr` for `crate :: NcCopyFromBufferOffset < '_ , :: core :: primitive :: u8 >`. Supply the offset, length and pointer to aligned, initialized wire elements readable through the call. An empty buffer may use a null pointer.
    ///
    ///On success, no output value is written.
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
    ) -> crate::NcStatus,
    /// Commits a complete document; repeated finish and further writes fail.
    /// IDL source: `neocogi/com/serialization/formats.ncidl:55:8` (module `neocogi.com.serialization`).
    ///Raw COM ABI vtable slot for [`ISerializer::finish`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub finish: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
    ) -> crate::NcStatus,
}
unsafe impl crate::ComInterface for ISerializerAbi {
    const IID: crate::NcGuid = crate::NcGuid {
        data1: 1280412527u32,
        data2: 27648u16,
        data3: 22052u16,
        data4: [170u8, 83u8, 45u8, 140u8, 69u8, 140u8, 91u8, 193u8],
    };
    const INTERFACE_ID: crate::NcInterfaceId = crate::NcInterfaceId::new(
        crate::NcGuid {
            data1: 1280412527u32,
            data2: 27648u16,
            data3: 22052u16,
            data4: [170u8, 83u8, 45u8, 140u8, 69u8, 140u8, 91u8, 193u8],
        },
        ISerializerAbi::ABI_SIGNATURE,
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
    const __NC_INTERFACE_CHAIN: &'static [&'static crate::NcInterfaceDescriptor] = &Self::INTERFACE_CHAIN;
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
        identity as __nc_arg_1, identity as __nc_arg_0_17, identity as __nc_arg_1_0,
        identity as __nc_this_0, identity as __nc_status_0, identity as __nc_result_0,
        identity as __nc_this_1, identity as __nc_status_1, identity as __nc_result_1,
        identity as __nc_this_2, identity as __nc_status_2, identity as __nc_result_2,
        identity as __nc_this_3, identity as __nc_status_3, identity as __nc_result_3,
        identity as __nc_this_4, identity as __nc_status_4, identity as __nc_result_4,
        identity as __nc_this_5, identity as __nc_status_5, identity as __nc_result_5,
        identity as __nc_this_6, identity as __nc_status_6, identity as __nc_result_6,
        identity as __nc_this_7, identity as __nc_status_7, identity as __nc_result_7,
        identity as __nc_this_8, identity as __nc_status_8, identity as __nc_result_8,
        identity as __nc_this_9, identity as __nc_status_9, identity as __nc_result_9,
        identity as __nc_this_10, identity as __nc_status_10, identity as __nc_result_10,
        identity as __nc_this_11, identity as __nc_status_11, identity as __nc_result_11,
        identity as __nc_this_12, identity as __nc_status_12, identity as __nc_result_12,
        identity as __nc_this_13, identity as __nc_status_13, identity as __nc_result_13,
        identity as __nc_this_14, identity as __nc_status_14, identity as __nc_result_14,
        identity as __nc_this_15, identity as __nc_status_15, identity as __nc_result_15,
        identity as __nc_this_16, identity as __nc_status_16, identity as __nc_result_16,
        identity as __nc_this_17, identity as __nc_status_17, identity as __nc_result_17,
        identity as __nc_this_18, identity as __nc_status_18, identity as __nc_result_18,
        identity as __nc_this_19, identity as __nc_status_19, identity as __nc_result_19,
        identity as __nc_this_20, identity as __nc_status_20, identity as __nc_result_20,
        identity as __nc_this_21, identity as __nc_status_21, identity as __nc_result_21,
        identity as __nc_this_22, identity as __nc_status_22, identity as __nc_result_22,
        identity as __nc_this_23, identity as __nc_status_23, identity as __nc_result_23,
        identity as __nc_this_24, identity as __nc_status_24, identity as __nc_result_24,
        identity as __nc_this_25, identity as __nc_status_25, identity as __nc_result_25,
    };
    impl ISerializerWrapper {
        /// Writes a unit value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:4:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_unit`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `()`.
        pub fn serialize_unit(&mut self) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_this_0 = self.__nc_pointer.as_raw();
            let __nc_status_0 = unsafe {
                ((*__nc_this_0.vtable).serialize_unit)(__nc_this_0.object)
            };
            if __nc_status_0.is_err() {
                return ::core::result::Result::Err(__nc_status_0);
            }
            let __nc_result_0 = ();
            ::core::result::Result::Ok(__nc_result_0)
        }
        /// Writes a bool value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:6:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_bool`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `value` is passed by value as `:: core :: primitive :: bool`.
        ///
        ///On success, returns `()`.
        pub fn serialize_bool(
            &mut self,
            __nc_arg_0: ::core::primitive::bool,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_arg_0 = crate::encode_inline(&__nc_arg_0)?;
            let __nc_this_1 = self.__nc_pointer.as_raw();
            let __nc_status_1 = unsafe {
                ((*__nc_this_1.vtable).serialize_bool)(__nc_this_1.object, __nc_arg_0)
            };
            if __nc_status_1.is_err() {
                return ::core::result::Result::Err(__nc_status_1);
            }
            let __nc_result_1 = ();
            ::core::result::Result::Ok(__nc_result_1)
        }
        /// Writes a u8 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:8:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_u8`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `value` is passed by value as `:: core :: primitive :: u8`.
        ///
        ///On success, returns `()`.
        pub fn serialize_u8(
            &mut self,
            __nc_arg_0_0: ::core::primitive::u8,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_arg_0_0 = crate::encode_inline(&__nc_arg_0_0)?;
            let __nc_this_2 = self.__nc_pointer.as_raw();
            let __nc_status_2 = unsafe {
                ((*__nc_this_2.vtable).serialize_u8)(__nc_this_2.object, __nc_arg_0_0)
            };
            if __nc_status_2.is_err() {
                return ::core::result::Result::Err(__nc_status_2);
            }
            let __nc_result_2 = ();
            ::core::result::Result::Ok(__nc_result_2)
        }
        /// Writes a u16 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:10:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_u16`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `value` is passed by value as `:: core :: primitive :: u16`.
        ///
        ///On success, returns `()`.
        pub fn serialize_u16(
            &mut self,
            __nc_arg_0_1: ::core::primitive::u16,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_arg_0_1 = crate::encode_inline(&__nc_arg_0_1)?;
            let __nc_this_3 = self.__nc_pointer.as_raw();
            let __nc_status_3 = unsafe {
                ((*__nc_this_3.vtable).serialize_u16)(__nc_this_3.object, __nc_arg_0_1)
            };
            if __nc_status_3.is_err() {
                return ::core::result::Result::Err(__nc_status_3);
            }
            let __nc_result_3 = ();
            ::core::result::Result::Ok(__nc_result_3)
        }
        /// Writes a u32 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:12:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_u32`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `value` is passed by value as `:: core :: primitive :: u32`.
        ///
        ///On success, returns `()`.
        pub fn serialize_u32(
            &mut self,
            __nc_arg_0_2: ::core::primitive::u32,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_arg_0_2 = crate::encode_inline(&__nc_arg_0_2)?;
            let __nc_this_4 = self.__nc_pointer.as_raw();
            let __nc_status_4 = unsafe {
                ((*__nc_this_4.vtable).serialize_u32)(__nc_this_4.object, __nc_arg_0_2)
            };
            if __nc_status_4.is_err() {
                return ::core::result::Result::Err(__nc_status_4);
            }
            let __nc_result_4 = ();
            ::core::result::Result::Ok(__nc_result_4)
        }
        /// Writes a u64 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:14:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_u64`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `value` is passed by value as `:: core :: primitive :: u64`.
        ///
        ///On success, returns `()`.
        pub fn serialize_u64(
            &mut self,
            __nc_arg_0_3: ::core::primitive::u64,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_arg_0_3 = crate::encode_inline(&__nc_arg_0_3)?;
            let __nc_this_5 = self.__nc_pointer.as_raw();
            let __nc_status_5 = unsafe {
                ((*__nc_this_5.vtable).serialize_u64)(__nc_this_5.object, __nc_arg_0_3)
            };
            if __nc_status_5.is_err() {
                return ::core::result::Result::Err(__nc_status_5);
            }
            let __nc_result_5 = ();
            ::core::result::Result::Ok(__nc_result_5)
        }
        /// Writes a i8 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:16:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_i8`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `value` is passed by value as `:: core :: primitive :: i8`.
        ///
        ///On success, returns `()`.
        pub fn serialize_i8(
            &mut self,
            __nc_arg_0_4: ::core::primitive::i8,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_arg_0_4 = crate::encode_inline(&__nc_arg_0_4)?;
            let __nc_this_6 = self.__nc_pointer.as_raw();
            let __nc_status_6 = unsafe {
                ((*__nc_this_6.vtable).serialize_i8)(__nc_this_6.object, __nc_arg_0_4)
            };
            if __nc_status_6.is_err() {
                return ::core::result::Result::Err(__nc_status_6);
            }
            let __nc_result_6 = ();
            ::core::result::Result::Ok(__nc_result_6)
        }
        /// Writes a i16 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:18:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_i16`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `value` is passed by value as `:: core :: primitive :: i16`.
        ///
        ///On success, returns `()`.
        pub fn serialize_i16(
            &mut self,
            __nc_arg_0_5: ::core::primitive::i16,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_arg_0_5 = crate::encode_inline(&__nc_arg_0_5)?;
            let __nc_this_7 = self.__nc_pointer.as_raw();
            let __nc_status_7 = unsafe {
                ((*__nc_this_7.vtable).serialize_i16)(__nc_this_7.object, __nc_arg_0_5)
            };
            if __nc_status_7.is_err() {
                return ::core::result::Result::Err(__nc_status_7);
            }
            let __nc_result_7 = ();
            ::core::result::Result::Ok(__nc_result_7)
        }
        /// Writes a i32 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:20:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_i32`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `value` is passed by value as `:: core :: primitive :: i32`.
        ///
        ///On success, returns `()`.
        pub fn serialize_i32(
            &mut self,
            __nc_arg_0_6: ::core::primitive::i32,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_arg_0_6 = crate::encode_inline(&__nc_arg_0_6)?;
            let __nc_this_8 = self.__nc_pointer.as_raw();
            let __nc_status_8 = unsafe {
                ((*__nc_this_8.vtable).serialize_i32)(__nc_this_8.object, __nc_arg_0_6)
            };
            if __nc_status_8.is_err() {
                return ::core::result::Result::Err(__nc_status_8);
            }
            let __nc_result_8 = ();
            ::core::result::Result::Ok(__nc_result_8)
        }
        /// Writes a i64 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:22:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_i64`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `value` is passed by value as `:: core :: primitive :: i64`.
        ///
        ///On success, returns `()`.
        pub fn serialize_i64(
            &mut self,
            __nc_arg_0_7: ::core::primitive::i64,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_arg_0_7 = crate::encode_inline(&__nc_arg_0_7)?;
            let __nc_this_9 = self.__nc_pointer.as_raw();
            let __nc_status_9 = unsafe {
                ((*__nc_this_9.vtable).serialize_i64)(__nc_this_9.object, __nc_arg_0_7)
            };
            if __nc_status_9.is_err() {
                return ::core::result::Result::Err(__nc_status_9);
            }
            let __nc_result_9 = ();
            ::core::result::Result::Ok(__nc_result_9)
        }
        /// Writes a f32 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:24:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_f32`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `value` is passed by value as `:: core :: primitive :: f32`.
        ///
        ///On success, returns `()`.
        pub fn serialize_f32(
            &mut self,
            __nc_arg_0_8: ::core::primitive::f32,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_arg_0_8 = crate::encode_inline(&__nc_arg_0_8)?;
            let __nc_this_10 = self.__nc_pointer.as_raw();
            let __nc_status_10 = unsafe {
                ((*__nc_this_10.vtable).serialize_f32)(__nc_this_10.object, __nc_arg_0_8)
            };
            if __nc_status_10.is_err() {
                return ::core::result::Result::Err(__nc_status_10);
            }
            let __nc_result_10 = ();
            ::core::result::Result::Ok(__nc_result_10)
        }
        /// Writes a f64 value with its declared width.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:26:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_f64`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `value` is passed by value as `:: core :: primitive :: f64`.
        ///
        ///On success, returns `()`.
        pub fn serialize_f64(
            &mut self,
            __nc_arg_0_9: ::core::primitive::f64,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_arg_0_9 = crate::encode_inline(&__nc_arg_0_9)?;
            let __nc_this_11 = self.__nc_pointer.as_raw();
            let __nc_status_11 = unsafe {
                ((*__nc_this_11.vtable).serialize_f64)(__nc_this_11.object, __nc_arg_0_9)
            };
            if __nc_status_11.is_err() {
                return ::core::result::Result::Err(__nc_status_11);
            }
            let __nc_result_11 = ();
            ::core::result::Result::Ok(__nc_result_11)
        }
        /// Copies one UTF-8 string during this call.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:28:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::serialize_string`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `value` is passed as a safe readable `:: core :: primitive :: u8` buffer plus offset.
        ///
        ///On success, returns `()`.
        pub fn serialize_string(
            &mut self,
            __nc_arg_0_10: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_arg_0_10 = crate::EncodedInput::new(__nc_arg_0_10)?;
            let __nc_this_12 = self.__nc_pointer.as_raw();
            let __nc_status_12 = unsafe {
                ((*__nc_this_12.vtable)
                    .serialize_string)(
                    __nc_this_12.object,
                    __nc_arg_0_10.offset(),
                    __nc_arg_0_10.len(),
                    __nc_arg_0_10.as_ptr(),
                )
            };
            if __nc_status_12.is_err() {
                return ::core::result::Result::Err(__nc_status_12);
            }
            let __nc_result_12 = ();
            ::core::result::Result::Ok(__nc_result_12)
        }
        /// Opens optional presence; the present child follows before end_option.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:30:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::begin_option`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `present` is passed by value as `:: core :: primitive :: bool`.
        ///
        ///On success, returns `()`.
        pub fn begin_option(
            &mut self,
            __nc_arg_0_11: ::core::primitive::bool,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_arg_0_11 = crate::encode_inline(&__nc_arg_0_11)?;
            let __nc_this_13 = self.__nc_pointer.as_raw();
            let __nc_status_13 = unsafe {
                ((*__nc_this_13.vtable).begin_option)(__nc_this_13.object, __nc_arg_0_11)
            };
            if __nc_status_13.is_err() {
                return ::core::result::Result::Err(__nc_status_13);
            }
            let __nc_result_13 = ();
            ::core::result::Result::Ok(__nc_result_13)
        }
        /// Completes the optional value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:32:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::end_option`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `()`.
        pub fn end_option(&mut self) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_this_14 = self.__nc_pointer.as_raw();
            let __nc_status_14 = unsafe {
                ((*__nc_this_14.vtable).end_option)(__nc_this_14.object)
            };
            if __nc_status_14.is_err() {
                return ::core::result::Result::Err(__nc_status_14);
            }
            let __nc_result_14 = ();
            ::core::result::Result::Ok(__nc_result_14)
        }
        /// Opens a named record containing exactly fields members.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:34:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::begin_record`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `fields` is passed by value as `:: core :: primitive :: u32`.
        ///
        ///On success, returns `()`.
        pub fn begin_record(
            &mut self,
            __nc_arg_0_12: ::core::primitive::u32,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_arg_0_12 = crate::encode_inline(&__nc_arg_0_12)?;
            let __nc_this_15 = self.__nc_pointer.as_raw();
            let __nc_status_15 = unsafe {
                ((*__nc_this_15.vtable).begin_record)(__nc_this_15.object, __nc_arg_0_12)
            };
            if __nc_status_15.is_err() {
                return ::core::result::Result::Err(__nc_status_15);
            }
            let __nc_result_15 = ();
            ::core::result::Result::Ok(__nc_result_15)
        }
        /// Selects the next named field before writing its typed value.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:36:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::field`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `name` is passed as a safe readable `:: core :: primitive :: u8` buffer plus offset.
        ///
        ///On success, returns `()`.
        pub fn field(
            &mut self,
            __nc_arg_0_13: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_arg_0_13 = crate::EncodedInput::new(__nc_arg_0_13)?;
            let __nc_this_16 = self.__nc_pointer.as_raw();
            let __nc_status_16 = unsafe {
                ((*__nc_this_16.vtable)
                    .field)(
                    __nc_this_16.object,
                    __nc_arg_0_13.offset(),
                    __nc_arg_0_13.len(),
                    __nc_arg_0_13.as_ptr(),
                )
            };
            if __nc_status_16.is_err() {
                return ::core::result::Result::Err(__nc_status_16);
            }
            let __nc_result_16 = ();
            ::core::result::Result::Ok(__nc_result_16)
        }
        /// Completes the record.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:38:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::end_record`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `()`.
        pub fn end_record(&mut self) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_this_17 = self.__nc_pointer.as_raw();
            let __nc_status_17 = unsafe {
                ((*__nc_this_17.vtable).end_record)(__nc_this_17.object)
            };
            if __nc_status_17.is_err() {
                return ::core::result::Result::Err(__nc_status_17);
            }
            let __nc_result_17 = ();
            ::core::result::Result::Ok(__nc_result_17)
        }
        /// Opens a counted sequence. A nonempty sequence requires room for an immediate element in the writer's depth limit.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:40:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::begin_sequence`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `length` is passed by value as `:: core :: primitive :: u32`.
        ///
        ///On success, returns `()`.
        pub fn begin_sequence(
            &mut self,
            __nc_arg_0_14: ::core::primitive::u32,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_arg_0_14 = crate::encode_inline(&__nc_arg_0_14)?;
            let __nc_this_18 = self.__nc_pointer.as_raw();
            let __nc_status_18 = unsafe {
                ((*__nc_this_18.vtable)
                    .begin_sequence)(__nc_this_18.object, __nc_arg_0_14)
            };
            if __nc_status_18.is_err() {
                return ::core::result::Result::Err(__nc_status_18);
            }
            let __nc_result_18 = ();
            ::core::result::Result::Ok(__nc_result_18)
        }
        /// Completes the collection.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:42:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::end_sequence`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `()`.
        pub fn end_sequence(&mut self) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_this_19 = self.__nc_pointer.as_raw();
            let __nc_status_19 = unsafe {
                ((*__nc_this_19.vtable).end_sequence)(__nc_this_19.object)
            };
            if __nc_status_19.is_err() {
                return ::core::result::Result::Err(__nc_status_19);
            }
            let __nc_result_19 = ();
            ::core::result::Result::Ok(__nc_result_19)
        }
        /// Opens a map; keys and values alternate for exactly pairs entries.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:44:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::begin_map`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `pairs` is passed by value as `:: core :: primitive :: u32`.
        ///
        ///On success, returns `()`.
        pub fn begin_map(
            &mut self,
            __nc_arg_0_15: ::core::primitive::u32,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_arg_0_15 = crate::encode_inline(&__nc_arg_0_15)?;
            let __nc_this_20 = self.__nc_pointer.as_raw();
            let __nc_status_20 = unsafe {
                ((*__nc_this_20.vtable).begin_map)(__nc_this_20.object, __nc_arg_0_15)
            };
            if __nc_status_20.is_err() {
                return ::core::result::Result::Err(__nc_status_20);
            }
            let __nc_result_20 = ();
            ::core::result::Result::Ok(__nc_result_20)
        }
        /// Completes the map.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:46:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::end_map`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `()`.
        pub fn end_map(&mut self) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_this_21 = self.__nc_pointer.as_raw();
            let __nc_status_21 = unsafe {
                ((*__nc_this_21.vtable).end_map)(__nc_this_21.object)
            };
            if __nc_status_21.is_err() {
                return ::core::result::Result::Err(__nc_status_21);
            }
            let __nc_result_21 = ();
            ::core::result::Result::Ok(__nc_result_21)
        }
        /// Opens a case identified by both declaration ordinal and authored name.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:48:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::begin_variant`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `index` is passed by value as `:: core :: primitive :: u32`.
        ///- `name` is passed as a safe readable `:: core :: primitive :: u8` buffer plus offset.
        ///
        ///On success, returns `()`.
        pub fn begin_variant(
            &mut self,
            __nc_arg_0_16: ::core::primitive::u32,
            __nc_arg_1: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_arg_0_16 = crate::encode_inline(&__nc_arg_0_16)?;
            let __nc_arg_1 = crate::EncodedInput::new(__nc_arg_1)?;
            let __nc_this_22 = self.__nc_pointer.as_raw();
            let __nc_status_22 = unsafe {
                ((*__nc_this_22.vtable)
                    .begin_variant)(
                    __nc_this_22.object,
                    __nc_arg_0_16,
                    __nc_arg_1.offset(),
                    __nc_arg_1.len(),
                    __nc_arg_1.as_ptr(),
                )
            };
            if __nc_status_22.is_err() {
                return ::core::result::Result::Err(__nc_status_22);
            }
            let __nc_result_22 = ();
            ::core::result::Result::Ok(__nc_result_22)
        }
        /// Completes the selected case and its optional payload.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:50:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::end_variant`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `()`.
        pub fn end_variant(&mut self) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_this_23 = self.__nc_pointer.as_raw();
            let __nc_status_23 = unsafe {
                ((*__nc_this_23.vtable).end_variant)(__nc_this_23.object)
            };
            if __nc_status_23.is_err() {
                return ::core::result::Result::Err(__nc_status_23);
            }
            let __nc_result_23 = ();
            ::core::result::Result::Ok(__nc_result_23)
        }
        /// Records a failure reported by the typed caller and returns its status.
        /// A failed session returns its first stored status.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:53:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::fail`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `status` is passed by value as `crate :: NcStatus`.
        ///- `message` is passed as a safe readable `:: core :: primitive :: u8` buffer plus offset.
        ///
        ///On success, returns `()`.
        pub fn fail(
            &mut self,
            __nc_arg_0_17: crate::NcStatus,
            __nc_arg_1_0: crate::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_arg_0_17 = crate::encode_inline(&__nc_arg_0_17)?;
            let __nc_arg_1_0 = crate::EncodedInput::new(__nc_arg_1_0)?;
            let __nc_this_24 = self.__nc_pointer.as_raw();
            let __nc_status_24 = unsafe {
                ((*__nc_this_24.vtable)
                    .fail)(
                    __nc_this_24.object,
                    __nc_arg_0_17,
                    __nc_arg_1_0.offset(),
                    __nc_arg_1_0.len(),
                    __nc_arg_1_0.as_ptr(),
                )
            };
            if __nc_status_24.is_err() {
                return ::core::result::Result::Err(__nc_status_24);
            }
            let __nc_result_24 = ();
            ::core::result::Result::Ok(__nc_result_24)
        }
        /// Commits a complete document; repeated finish and further writes fail.
        /// IDL source: `neocogi/com/serialization/formats.ncidl:55:8` (module `neocogi.com.serialization`).
        ///
        ///Calls [`ISerializer::finish`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `()`.
        pub fn finish(&mut self) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_this_25 = self.__nc_pointer.as_raw();
            let __nc_status_25 = unsafe {
                ((*__nc_this_25.vtable).finish)(__nc_this_25.object)
            };
            if __nc_status_25.is_err() {
                return ::core::result::Result::Err(__nc_status_25);
            }
            let __nc_result_25 = ();
            ::core::result::Result::Ok(__nc_result_25)
        }
    }
};
impl ISerializerAbi {
    ///Canonical validation form of this interface's typed ABI contract.
    pub const ABI_SIGNATURE: crate::NcAbiDigest = crate::NcAbiDigest::from_static(
        b"\xD7\xCA?\x95\xED\xF9\xEF\xF1\xDE\x18\xA3o\xA39*\x92\x0Ep\xA1\"\t\xF8\x90\x0E\xC5\x1E\xB6\xDEEKp\xFB",
    );
    ///Static descriptors for this interface's ABI methods.
    pub const METHOD_DESCRIPTORS: [crate::NcMethodDescriptor; 26usize] = [
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("serialize_unit"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("serialize_bool"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("value"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::bool>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("serialize_u8"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("value"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::u8>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("serialize_u16"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("value"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::u16>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("serialize_u32"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("value"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::u32>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("serialize_u64"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("value"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::u64>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("serialize_i8"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("value"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::i8>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("serialize_i16"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("value"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::i16>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("serialize_i32"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("value"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::i32>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("serialize_i64"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("value"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::i64>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("serialize_f32"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("value"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::f32>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("serialize_f64"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("value"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::f64>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("serialize_string"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("value"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::CopyFromBufferOffset,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_plain_type::<::core::primitive::u8>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("begin_option"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("present"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::bool>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("end_option"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("begin_record"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("fields"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::u32>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("field"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("name"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::CopyFromBufferOffset,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_plain_type::<::core::primitive::u8>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("end_record"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("begin_sequence"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("length"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::u32>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("end_sequence"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("begin_map"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("pairs"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::u32>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("end_map"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("begin_variant"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 2u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("index"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::u32>(),
                    ),
                },
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("name"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::CopyFromBufferOffset,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_plain_type::<::core::primitive::u8>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("end_variant"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("fail"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 2u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("status"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<crate::NcStatus>(),
                    ),
                },
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("message"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::CopyFromBufferOffset,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_plain_type::<::core::primitive::u8>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("finish"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
    ];
    ///Static ABI descriptor for this interface.
    pub const INTERFACE_DESCRIPTOR: crate::NcInterfaceDescriptor = crate::NcInterfaceDescriptor {
        interface_id: <Self as crate::ComInterface>::IID,
        qualified_name: crate::NcStaticUtf8::from_static(
            "neocogi.com.serialization.ISerializer",
        ),
        abi_signature: Self::ABI_SIGNATURE,
        base: crate::NcInterfaceId::NONE,
        method_count: 26u32,
        methods: Self::METHOD_DESCRIPTORS.as_ptr(),
    };
    /// Distinct projections in derived-first, declared-parent order.
    /// Shared ancestors occur once; repeated identities must have the same ABI.
    pub const INTERFACE_CHAIN: [&'static crate::NcInterfaceDescriptor; 1usize] = [
        &Self::INTERFACE_DESCRIPTOR,
    ];
}
impl ISerializerAbi {
    #[doc(hidden)]
    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [
        44u8, 245u8, 80u8, 50u8, 213u8, 139u8, 83u8, 246u8, 10u8, 226u8, 234u8, 157u8,
        92u8, 241u8, 217u8, 245u8, 253u8, 117u8, 46u8, 145u8, 81u8, 46u8, 201u8, 128u8,
        107u8, 123u8, 110u8, 142u8, 139u8, 207u8, 77u8, 224u8,
    ];
}
