//! Marker traits and layout helpers for values lowered across the C ABI.
//!
//! This module distinguishes ordinary by-value ABI types, durable plain values,
//! and generated nominal identities. Application layouts are local implementation
//! details. Native enums use these identities with the same checked field
//! codecs as records; their compiler-specific application layout stays local.

use crate::guid::NcGuid;
use crate::metadata::NcAbiType;
use crate::abi_digest::NcAbiDigest;
use crate::status::NcStatus;

/// Canonical type metadata for copied application values with checked wire codecs.
///
/// Generated calls transport [`crate::ComValue::AbiRepr`], never `Self` directly.
/// A native Rust enum is a valid application value even when its local layout
/// differs between compilers. [`crate::ComInlineValue`] proves that its separate
/// wire record is self-contained; this trait only supplies type identity. Call
/// generation separately requires that codec and its inline-storage proof.
///
/// # Safety
///
/// `ABI_TYPE` must describe the logical scalar or aggregate identity encoded by
/// [`crate::ComValue`]. Named aggregate signatures must be assigned by the IDL
/// compiler, and intrinsic identities must follow their canonical encoding.
/// This trait does not grant permission to reinterpret `Self` as foreign bytes;
/// only the codec's explicit wire layout and validation may cross COM.
pub unsafe trait AbiType: Copy + 'static {
    /// Logical identity used to derive intrinsic array signatures.
    const ABI_TYPE: NcAbiType;
}

/// Marker for copyable ABI values with no hidden pointer lifetime or ownership.
///
/// # Safety
///
/// Implementors must satisfy [`AbiType`], must be safe to copy as durable data,
/// and must not encode borrowed addresses, borrowed references, or ownership
/// obligations that require a separate release/drop protocol.
///
/// This marker does not assert that every bit pattern is a valid `Self`, that
/// arbitrary storage is initialized, or that a tagged union's discriminant and
/// active member agree. APIs that materialize a Rust value must establish those
/// validity requirements separately before reading the value.
pub unsafe trait AbiPlainValue: AbiType {}

macro_rules! impl_abi_plain_value {
    ($($ty:ty => $abi_type:expr),* $(,)?) => {
        $(
            // SAFETY: These types are `Copy` with stable C-compatible representations
            // in the COM ABI and carry no Rust-owned resources or borrowed lifetimes.
            unsafe impl AbiType for $ty {
                const ABI_TYPE: NcAbiType = $abi_type;
            }
            // SAFETY: The same types are durable plain values with no release
            // protocol or hidden ownership.
            unsafe impl AbiPlainValue for $ty {}
        )*
    };
}

impl_abi_plain_value!(
    bool => NcAbiType::Bool,
    u8 => NcAbiType::U8,
    u16 => NcAbiType::U16,
    u32 => NcAbiType::U32,
    u64 => NcAbiType::U64,
    usize => NcAbiType::USize,
    i8 => NcAbiType::I8,
    i16 => NcAbiType::I16,
    i32 => NcAbiType::I32,
    i64 => NcAbiType::I64,
    isize => NcAbiType::ISize,
    f32 => NcAbiType::F32,
    f64 => NcAbiType::F64,
    NcGuid => NcAbiType::NcGuid,
    NcStatus => NcAbiType::NcStatus,
);

/// Intrinsic unit data identity. A unit value has a checked one-byte wire;
/// neither the native zero-sized layout nor status-only Void describes that data.
/// The exact sixteen-byte domain includes its terminating NUL.
const UNIT_SIGNATURE: [u8; 32] = crate::__nc_abi_digest(b"neocogi.unit:v1\0");

// SAFETY: this core-owned intrinsic describes ComValue's checked unit codec.
unsafe impl AbiType for () {
    const ABI_TYPE: NcAbiType = NcAbiType::Aggregate(NcAbiDigest::from_static(&UNIT_SIGNATURE));
}
// SAFETY: unit is durable Copy data with no pointer or release obligations.
unsafe impl AbiPlainValue for () {}

/// Fixed element codes in the array SHA-256 input. Preserve these even if
/// the Rust enum changes order or the inspection API changes representation.
const fn array_element_code(element: NcAbiType) -> u32 {
    match element {
        NcAbiType::Bool => 0x01,
        NcAbiType::U8 => 0x02,
        NcAbiType::U16 => 0x03,
        NcAbiType::U32 => 0x04,
        NcAbiType::U64 => 0x05,
        NcAbiType::USize => 0x06,
        NcAbiType::I8 => 0x07,
        NcAbiType::I16 => 0x08,
        NcAbiType::I32 => 0x09,
        NcAbiType::I64 => 0x0a,
        NcAbiType::ISize => 0x0b,
        NcAbiType::F32 => 0x0c,
        NcAbiType::F64 => 0x0d,
        NcAbiType::NcGuid => 0x0e,
        NcAbiType::NcStatus => 0x0f,
        NcAbiType::Aggregate(_) => 0x11,
    }
}

/// Derives an intrinsic array identity from its element contract and fixed length.
/// The domain, little-endian tag/count and zero-filled digest slot are normative.
/// This constant-size calculation never hashes a declaration graph or its fields.
const fn array_signature(element: NcAbiType, len: usize) -> [u8; 32] {
    let mut input = [0u8; 60];
    let domain = b"neocogi.array:v1";
    let mut index = 0;
    while index < domain.len() {
        input[index] = domain[index];
        index += 1;
    }
    let tag = array_element_code(element).to_le_bytes();
    index = 0;
    while index < tag.len() {
        input[16 + index] = tag[index];
        index += 1;
    }
    let count = (len as u64).to_le_bytes();
    index = 0;
    while index < count.len() {
        input[20 + index] = count[index];
        index += 1;
    }
    if let NcAbiType::Aggregate(signature) = element {
        let digest = signature.const_bytes();
        index = 0;
        while index < digest.len() {
            input[28 + index] = digest[index];
            index += 1;
        }
    }
    crate::__nc_abi_digest(&input)
}

// SAFETY: This identity depends only on element contracts and length. The
// application array may contain native enums; calls use ValueArray<T::AbiRepr, N>
// and validate each element instead of exposing local application layout.
unsafe impl<T: AbiPlainValue, const N: usize> AbiType for [T; N] {
    const ABI_TYPE: NcAbiType = NcAbiType::Aggregate(NcAbiDigest::from_static(&array_signature(T::ABI_TYPE, N)));
}
// SAFETY: Arrays introduce no resources or lifetime obligations beyond T.
unsafe impl<T: AbiPlainValue, const N: usize> AbiPlainValue for [T; N] {}

#[cfg(test)]
mod array_tests {
    use super::*;
    /// Independently computed SHA-256 pins the intrinsic without allocation.
    #[test]
    fn unit_is_checked_data_with_a_distinct_intrinsic_identity() {
        const EXPECTED: [u8; 32] = [
            0x88, 0x89, 0x5e, 0xc8, 0xe3, 0x4f, 0x7f, 0x3c, 0x98, 0x9d, 0x6c, 0x94, 0x0d, 0x69, 0xec, 0x39, 0x51, 0x65, 0x8e, 0x68, 0x94, 0x01, 0xce, 0x5d,
            0xfa, 0x79, 0x6c, 0xd0, 0x6f, 0xfe, 0x08, 0x91,
        ];
        assert_eq!(<()>::ABI_TYPE, NcAbiType::Aggregate(NcAbiDigest::from_static(&EXPECTED)));
        assert_ne!(<()>::ABI_TYPE, u8::ABI_TYPE);
        assert_ne!(<[(); 0]>::ABI_TYPE, <[u8; 0]>::ABI_TYPE);
        assert_ne!(<[(); 2]>::ABI_TYPE, <[u8; 2]>::ABI_TYPE);
        const {
            assert!(!<() as crate::ComValue>::BORROW_ABI_REPR);
        }
        const {
            assert!(!<[(); 2] as crate::ComValue>::BORROW_ABI_REPR);
        }
        assert_eq!(crate::encode_inline(&()), Ok(0));
        // SAFETY: initialized u8 storage tests semantic validity, not pointer validity.
        unsafe {
            assert_eq!(crate::decode_inline::<()>(&0), Ok(()));
            assert_eq!(crate::decode_inline::<()>(&1), Err(crate::NC_E_INVALID_ARG));
        }
        fn plain<T: AbiPlainValue>() {}
        plain::<()>();
    }
    /// Check all element encodings, including pointer-width integers on both targets.
    #[test]
    fn array_element_codes_match_the_original_contract() {
        for (element, code) in [
            (NcAbiType::Bool, 0x01),
            (NcAbiType::U8, 0x02),
            (NcAbiType::U16, 0x03),
            (NcAbiType::U32, 0x04),
            (NcAbiType::U64, 0x05),
            (NcAbiType::USize, 0x06),
            (NcAbiType::I8, 0x07),
            (NcAbiType::I16, 0x08),
            (NcAbiType::I32, 0x09),
            (NcAbiType::I64, 0x0a),
            (NcAbiType::ISize, 0x0b),
            (NcAbiType::F32, 0x0c),
            (NcAbiType::F64, 0x0d),
            (NcAbiType::NcGuid, 0x0e),
            (NcAbiType::NcStatus, 0x0f),
            (<()>::ABI_TYPE, 0x11),
        ] {
            assert_eq!(array_element_code(element), code);
        }
    }

    /// Hashes computed independently from the framed little-endian input.
    #[test]
    fn array_signatures_pin_empty_and_recursive_elements() {
        const EMPTY: [u8; 32] = [
            0x4f, 0x92, 0x7c, 0x89, 0xdf, 0x6c, 0xd7, 0xf8, 0x83, 0xe4, 0x19, 0x86, 0x0f, 0x92, 0x8f, 0x77, 0xb7, 0x03, 0xc7, 0x78, 0x9b, 0x66, 0x82, 0x4f,
            0xbd, 0xe0, 0x8b, 0x0f, 0x10, 0x91, 0x96, 0x91,
        ];
        assert_eq!(<[u16; 0]>::ABI_TYPE, NcAbiType::Aggregate(NcAbiDigest::from_static(&EMPTY)));
        const UNIT_ARRAY: [u8; 32] = [
            0xc1, 0xca, 0x7d, 0xfd, 0x62, 0xa9, 0x32, 0xc9, 0x12, 0xf0, 0xa7, 0xc9, 0xaa, 0xd1, 0x3f, 0xd8, 0xbd, 0x3f, 0xaf, 0x1c, 0x78, 0xcc, 0x9e, 0x7f,
            0x8d, 0xe0, 0x8c, 0x1c, 0xdb, 0x56, 0xce, 0xa8,
        ];
        assert_eq!(<[(); 2]>::ABI_TYPE, NcAbiType::Aggregate(NcAbiDigest::from_static(&UNIT_ARRAY)));
        const NESTED: [u8; 32] = [
            0xd5, 0xab, 0x94, 0x63, 0xb7, 0xe8, 0x3f, 0xd9, 0x66, 0xbc, 0xdb, 0x32, 0x6c, 0x34, 0xbd, 0x38, 0xb1, 0xa4, 0xbd, 0xb0, 0xcd, 0x54, 0x6e, 0xe6,
            0x3a, 0x16, 0x43, 0xf6, 0xf5, 0x09, 0x12, 0x61,
        ];
        assert_eq!(<[[bool; 3]; 2]>::ABI_TYPE, NcAbiType::Aggregate(NcAbiDigest::from_static(&NESTED)));
    }

    /// Pins the intrinsic's domain and byte encoding independently of Rust layout.
    #[test]
    fn array_signature_matches_known_sha256_and_distinguishes_shapes() {
        let bools = <[bool; 3] as AbiType>::ABI_TYPE;
        const EXPECTED: [u8; 32] = [
            0x34, 0xa4, 0x31, 0xc9, 0xb2, 0xe9, 0xf3, 0x54, 0xf8, 0xce, 0x68, 0x9b, 0xbc, 0xe6, 0xc2, 0x2b, 0xd4, 0x85, 0x69, 0xb4, 0x95, 0xa3, 0x9d, 0x52,
            0xd0, 0xa3, 0x79, 0x94, 0x79, 0x77, 0x5b, 0x80,
        ];
        assert_eq!(bools, NcAbiType::Aggregate(NcAbiDigest::from_static(&EXPECTED)));
        assert_ne!(bools, <[u8; 3] as AbiType>::ABI_TYPE);
        assert_ne!(bools, <[bool; 4] as AbiType>::ABI_TYPE);
        assert_ne!(<[bool; 4] as AbiType>::ABI_TYPE, <[[bool; 2]; 2] as AbiType>::ABI_TYPE);
        assert_ne!(<[u8; 0] as AbiType>::ABI_TYPE, <[u16; 0] as AbiType>::ABI_TYPE);
    }
}
