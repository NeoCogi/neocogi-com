//! Typed call guards for readable buffers.
//!
//! Matched calls borrow layout-identical elements supplied by their typed
//! producer. Checked imports use the stronger direct-borrow proof and convert
//! restricted raw elements before exposing them as typed values.
#[cfg(not(feature = "alloc"))]
use crate::NC_E_OUT_OF_MEMORY;
use crate::{ComInlineValue, NcCopyFromBufferOffset, NcStatus, value::NativeSlice};
#[cfg(feature = "alloc")]
use alloc::vec::Vec;

/// Prepared readable argument with its original logical offset.
pub struct EncodedInput<'a, T: ComInlineValue> {
    /// Logical source offset, independent of the temporary allocation.
    offset: u64,
    /// Keeps either the original values or their converted wire storage live.
    storage: InputWire<'a, T>,
}
/// Statically typed alternatives for readable producer storage.
enum InputWire<'a, T: ComInlineValue> {
    /// Zero elements, independent of layout and feature support.
    Empty,
    /// The typed producer supplies values with the exact matched layout.
    Direct(&'a [T]),
    /// The call needs separately converted raw elements.
    #[cfg(feature = "alloc")]
    Converted(Vec<T::AbiRepr>),
}
impl<'a, T: ComInlineValue> EncodedInput<'a, T> {
    /// Retains a direct borrow or prepares checked raw elements before the call.
    pub fn new(value: NcCopyFromBufferOffset<'a, T>) -> Result<Self, NcStatus> {
        const { assert!(T::INLINE, "copied input needs an allocation-free inline codec") };
        let storage = if value.is_empty() {
            InputWire::Empty
        } else if T::BORROW_MATCHED_ABI_REPR {
            InputWire::Direct(value.as_slice())
        } else {
            #[cfg(feature = "alloc")]
            {
                InputWire::Converted(crate::encode_value_buffer(value.as_slice())?)
            }
            #[cfg(not(feature = "alloc"))]
            {
                return Err(NC_E_OUT_OF_MEMORY);
            }
        };
        Ok(Self { offset: value.offset(), storage })
    }
    /// Preserves the authored buffer operation's offset.
    pub fn offset(&self) -> u64 {
        self.offset
    }
    /// Returns the retained initialized element count.
    pub fn len(&self) -> u64 {
        match &self.storage {
            InputWire::Empty => 0,
            InputWire::Direct(values) => values.len() as u64,
            #[cfg(feature = "alloc")]
            InputWire::Converted(values) => values.len() as u64,
        }
    }
    /// Returns true when no element is addressed.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Supplies the matched ABI pointer. A zero-element buffer supplies null.
    pub fn as_ptr(&self) -> *const T::AbiRepr {
        match &self.storage {
            InputWire::Empty => core::ptr::null(),
            InputWire::Direct(values) => values.as_ptr().cast(),
            #[cfg(feature = "alloc")]
            InputWire::Converted(values) => values.as_ptr(),
        }
    }
}

/// Acquired readable storage supplied to an application implementation.
pub enum DecodedInput<'a, T: ComInlineValue> {
    /// Layout-identical storage whose validity is proved by the entry's contract.
    Direct(&'a [T]),
    /// Restricted fields have been recursively validated and acquired.
    #[cfg(feature = "alloc")]
    Converted(Vec<T>),
}
impl<'a, T: ComInlineValue> DecodedInput<'a, T> {
    /// Checks pointer shape and recursively validates any restricted elements.
    ///
    /// # Safety
    /// A nonempty region that passes the shape checks contains `len` initialized
    /// wire elements in one allocation, live and immutable throughout the
    /// returned borrow.
    pub unsafe fn from_raw(pointer: *const T::AbiRepr, len: u64) -> Result<Self, NcStatus> {
        unsafe { Self::decode::<true>(pointer, len, T::BORROW_ABI_REPR) }
    }

    /// Decodes a buffer borrowed by a matched generated method.
    ///
    /// # Safety
    /// Nonempty input supplies an aligned, non-null pointer to live, immutable
    /// wire elements in a single allocation for the full borrow. Each active
    /// field must satisfy the declared ABI type, including Boolean and enum
    /// validity. Padding and inactive fields are not read. Empty input may be null.
    #[doc(hidden)]
    pub unsafe fn from_call(pointer: *const T::AbiRepr, len: u64) -> Result<Self, NcStatus> {
        unsafe { Self::decode::<false>(pointer, len, T::BORROW_MATCHED_ABI_REPR) }
    }

    /// Check only actual region extents. When the receiver needs a native
    /// conversion, it may independently fail to allocate its own storage.
    unsafe fn decode<const CHECK_POINTER: bool>(pointer: *const T::AbiRepr, len: u64, may_borrow_directly: bool) -> Result<Self, NcStatus> {
        if len == 0 {
            return Ok(Self::Direct(&[]));
        }
        if may_borrow_directly {
            let len = NativeSlice::new(pointer, len)?.checked_len::<CHECK_POINTER>()?;
            // SAFETY: the entry's proof establishes identical layout and valid
            // typed contents. The caller keeps the bounded storage live and
            // immutable. Borrow T directly so no raw reference is created.
            return Ok(Self::Direct(unsafe { core::slice::from_raw_parts(pointer.cast(), len) }));
        }
        #[cfg(feature = "alloc")]
        {
            Ok(Self::Converted(unsafe { crate::value::decode_buffer::<T, CHECK_POINTER>(pointer, len) }?))
        }
        #[cfg(not(feature = "alloc"))]
        {
            Err(NC_E_OUT_OF_MEMORY)
        }
    }
    /// Borrows validated application values for the implementation method.
    pub fn as_slice(&self) -> &[T] {
        match self {
            Self::Direct(values) => values,
            #[cfg(feature = "alloc")]
            Self::Converted(values) => values,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ComOption, ComResult};
    use core::{fmt::Debug, ptr};

    /// The sender and receiver borrow the same storage even for restricted values.
    fn assert_direct<T: ComInlineValue + Debug + PartialEq>(values: &[T]) {
        let input = EncodedInput::new(NcCopyFromBufferOffset::new(9, values)).unwrap();
        assert_eq!(input.as_ptr().cast::<T>(), values.as_ptr());
        assert_eq!(input.offset(), 9);
        // SAFETY: the sender provides valid values and retains them through the borrow.
        let decoded = unsafe { DecodedInput::<T>::from_call(input.as_ptr(), input.len()) }.unwrap();
        let borrowed = decoded.as_slice();
        assert_eq!(borrowed.as_ptr(), values.as_ptr());
        assert_eq!(borrowed, values);
    }

    #[test]
    fn matched_buffers_borrow_valid_copied_values_in_place() {
        assert_direct(&[true, false]);
        assert_direct(&[ComOption::None, ComOption::Some(7u32)]);
        assert_direct(&[ComResult::Ok(17u32), ComResult::Err(3u16)]);
        assert_direct(&[[ComOption::None, ComOption::Some(ComResult::<u32, bool>::Err(false))]]);
    }

    #[test]
    fn empty_mismatched_buffers_need_no_storage() {
        let values: &[ComOption<()>] = &[];
        let input = EncodedInput::new(NcCopyFromBufferOffset::new(9, values)).unwrap();
        assert_eq!((input.offset(), input.len(), input.as_ptr()), (9, 0, ptr::null()));
        // SAFETY: neither entry reads a pointer for zero elements.
        let matched = unsafe { DecodedInput::<ComOption<()>>::from_call(ptr::null(), 0) }.unwrap();
        let checked = unsafe { DecodedInput::<ComOption<()>>::from_raw(ptr::null(), 0) }.unwrap();
        assert!(matched.as_slice().is_empty());
        assert!(checked.as_slice().is_empty());
    }

    #[test]
    fn populated_mismatched_buffers_require_conversion() {
        let values = [ComOption::Some(())];
        let input = EncodedInput::new(NcCopyFromBufferOffset::new(9, &values));
        #[cfg(feature = "alloc")]
        {
            let input = input.unwrap();
            assert_ne!(input.as_ptr().cast::<ComOption<()>>(), values.as_ptr());
            // SAFETY: the converted source supplies valid initialized elements.
            let decoded = unsafe { DecodedInput::<ComOption<()>>::from_call(input.as_ptr(), input.len()) }.unwrap();
            assert!(matches!(decoded, DecodedInput::Converted(_)));
            assert_eq!(decoded.as_slice(), &values);
        }
        #[cfg(not(feature = "alloc"))]
        {
            assert!(matches!(input, Err(NC_E_OUT_OF_MEMORY)));
            let wire = [crate::ValueOption::from_option(Some(0u8))];
            // SAFETY: the unit's raw byte and its enclosing present tag are valid.
            let decoded = unsafe { DecodedInput::<ComOption<()>>::from_call(wire.as_ptr(), 1) };
            assert!(matches!(decoded, Err(NC_E_OUT_OF_MEMORY)));
        }
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn checked_import_keeps_its_value_checks_after_matched_borrows() {
        use crate::{NC_E_INVALID_ARG, NC_E_INVALID_TAG, ValueOption, ValueOptionPayload};

        let raw_bool = [2u8];
        let raw_tag = [ValueOption {
            tag: 2,
            payload: ValueOptionPayload {
                inactive: core::mem::MaybeUninit::uninit(),
            },
        }];
        // SAFETY: both arrays hold live raw storage. Invalid tag and Boolean
        // values are passed only to the checked import, before any typed borrow.
        assert!(matches!(unsafe { DecodedInput::<bool>::from_raw(raw_bool.as_ptr(), 1) }, Err(NC_E_INVALID_ARG)));
        assert!(matches!(
            unsafe { DecodedInput::<ComOption<u32>>::from_raw(raw_tag.as_ptr(), 1) },
            Err(NC_E_INVALID_TAG)
        ));

        let absent = [ComOption::<u32>::None];
        let input = EncodedInput::new(NcCopyFromBufferOffset::new(0, &absent)).unwrap();
        // SAFETY: the matched layout permits an uninitialized absent payload.
        // The checked importer reads its initialized tag and no payload field.
        let decoded = unsafe { DecodedInput::<ComOption<u32>>::from_raw(input.as_ptr(), input.len()) }.unwrap();
        assert!(matches!(decoded, DecodedInput::Converted(_)));
        assert_eq!(decoded.as_slice(), &absent);
    }
}
