//! Check native count conversion independently of allocator and compiler width.

use core::ptr;
use neocogi_com::{DecodedInput, NC_E_OUT_OF_RANGE, NC_E_POINTER, NcOutputWriter, check_buffer_output};

/// The first count beyond u32 must never wrap to an empty region on a 32-bit host.
#[test]
fn count_conversion_precedes_checked_pointer_admission() {
    let len = 1_u64 << 32;
    let expected = if usize::BITS == 32 { NC_E_OUT_OF_RANGE } else { NC_E_POINTER };
    // SAFETY: Checked imports reject a null nonempty region before borrowing.
    let input = unsafe { DecodedInput::<u8>::from_raw(ptr::null(), len) };
    assert!(matches!(input, Err(status) if status == expected));
    let mut written = 7;
    // SAFETY: No nonempty null region can pass admission. The count is writable.
    let output = unsafe { NcOutputWriter::<u8>::from_raw(0, ptr::null_mut(), len, &mut written) };
    assert!(matches!(output, Err(status) if status == expected));
    assert_eq!(written, 7);
}

/// Identity output needs a representable byte extent even without a conversion budget.
#[test]
fn output_extent_is_checked_before_borrowing_or_resetting_the_count() {
    let limit = isize::MAX as u64 / 4;
    assert_eq!(check_buffer_output::<u32>(limit), Ok(()));
    assert_eq!(check_buffer_output::<u32>(limit + 1), Err(NC_E_OUT_OF_RANGE));
    let mut written = 9;
    // SAFETY: The checked importer rejects this extent before using the pointer.
    let output = unsafe { NcOutputWriter::<u32>::from_raw(0, ptr::null_mut(), limit + 1, &mut written) };
    assert!(matches!(output, Err(NC_E_OUT_OF_RANGE)));
    assert_eq!(written, 9);
    // SAFETY: Empty matched calls permit null storage.
    let empty = unsafe { NcOutputWriter::<u32>::from_call(0, ptr::null_mut(), 0, &mut written) }.unwrap();
    assert_eq!(empty.capacity(), 0);
    assert_eq!(written, 0);
}

/// Direct input borrows the original region even in builds without allocation support.
#[test]
fn direct_input_keeps_the_original_pointer_and_allows_empty_null() {
    let values = [3_u32, 7];
    // SAFETY: Both imports borrow these initialized immutable u32 values.
    let checked = unsafe { DecodedInput::<u32>::from_raw(values.as_ptr(), 2) }.unwrap();
    let matched = unsafe { DecodedInput::<u32>::from_call(values.as_ptr(), 2) }.unwrap();
    for input in [checked, matched] {
        assert_eq!(input.as_slice(), values);
        assert_eq!(input.as_slice().as_ptr(), values.as_ptr());
    }
    // SAFETY: An empty region needs no backing storage.
    let empty = unsafe { DecodedInput::<u32>::from_call(ptr::null(), 0) }.unwrap();
    assert!(empty.as_slice().is_empty());
}

/// A representable count reaches shape validation even above local traversal
/// limits. Valid backing still requires valid active fields before acquisition.
#[cfg(feature = "alloc")]
#[test]
fn converted_input_checks_shape_and_values_without_a_traversal_limit() {
    use neocogi_com::{MAX_VALUE_COUNT, NC_E_INVALID_ARG, decode_value_buffer};

    // SAFETY: Checked imports admit null only for the empty region.
    let decode_null = |len| unsafe { decode_value_buffer::<bool>(ptr::null(), len) };
    assert_eq!(decode_null(MAX_VALUE_COUNT as u64 + 1), Err(NC_E_POINTER));
    assert_eq!(decode_null(1), Err(NC_E_POINTER));
    assert_eq!(decode_null(0), Ok(Vec::new()));
    let raw = [1_u8, 0, 2];
    // SAFETY: The byte array is live throughout both checked conversions.
    let decode = |bytes: &[u8]| unsafe { decode_value_buffer::<bool>(bytes.as_ptr(), bytes.len() as u64) };
    assert_eq!(decode(&raw[..2]), Ok(vec![true, false]));
    assert_eq!(decode(&raw), Err(NC_E_INVALID_ARG));
}

/// The same byte count bounds a vector and a string. Only text requires UTF-8.
#[cfg(feature = "alloc")]
#[test]
fn vector_and_string_charge_the_byte_count_before_decoding() {
    use neocogi_com::{ComValue, NC_E_INVALID_ARG, ValueBudget, ValueSlice};

    let bytes = [0xc3_u8, 0xa9, 0xff];
    let mut wire = ValueSlice { pointer: bytes.as_ptr(), len: 3 };
    // SAFETY: Both decoders borrow the same three live bytes for each call.
    unsafe {
        assert_eq!(Vec::<u8>::decode_value(&wire, &mut ValueBudget::new(2, 4, 2)), Err(NC_E_OUT_OF_RANGE));
        assert_eq!(String::decode_value(&wire, &mut ValueBudget::new(2, 4, 2)), Err(NC_E_OUT_OF_RANGE));
        assert_eq!(Vec::<u8>::decode_value(&wire, &mut ValueBudget::new(3, 4, 2)), Ok(bytes.to_vec()));
        assert_eq!(String::decode_value(&wire, &mut ValueBudget::new(3, 4, 2)), Err(NC_E_INVALID_ARG));
    }
    wire.len = 2;
    // SAFETY: The first two bytes stay live for the shorter borrow.
    assert_eq!(unsafe { String::decode_value(&wire, &mut ValueBudget::new(2, 1, 1)) }.unwrap(), "é");
}
