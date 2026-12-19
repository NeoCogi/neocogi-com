#![no_std]

mod contract;

#[cfg(test)]
mod tests {
    use super::contract::{IInputAbi, IInputVTable};
    use core::{cell::Cell, ffi::c_void, ptr};
    use neocogi_com_sdk::{
        ComInlineValue, ComInterface, ComOption, ComRaw, ComRef, DecodedInput, IUnknownVTable, NC_E_INVALID_ARG, NC_E_OUT_OF_MEMORY,
        NcCopyFromBufferOffset,
    };

    const OFFSET: u64 = 29;

    /// Caller-owned storage and observations for the stack receiver.
    struct Receiver<'a> {
        flags: &'a [bool],
        numbers: &'a [u32],
        slots: &'a [ComOption<u32>],
        empty_calls: Cell<u32>,
    }

    /// Checks that the call preserved the values and borrowed the original array.
    unsafe fn check<T: ComInlineValue + PartialEq>(offset: u64, count: u64, data: *const T::AbiRepr, expected: &[T]) {
        // SAFETY: Each unretained call provides readable, correctly typed storage until the callback returns.
        match unsafe { DecodedInput::<T>::from_call(data, count) } {
            Ok(input) if offset == OFFSET && input.as_slice().as_ptr() == expected.as_ptr() && input.as_slice() == expected => (),
            _ => panic!("direct input was not borrowed"),
        }
    }

    /// Receives the generated wrapper's Boolean argument.
    unsafe extern "C" fn flags(object: *mut c_void, offset: u64, count: u64, data: *const u8) {
        // SAFETY: The caller installed this table for the live receiver and retains both buffer slices.
        unsafe { check(offset, count, data, (*object.cast::<Receiver<'_>>()).flags) }
    }

    /// Receives an unrestricted numeric argument through the existing direct path.
    unsafe extern "C" fn numbers(object: *mut c_void, offset: u64, count: u64, data: *const u32) {
        // SAFETY: The caller installed this table for the live receiver and retains both buffer slices.
        unsafe { check(offset, count, data, (*object.cast::<Receiver<'_>>()).numbers) }
    }

    /// Receives the generated wrapper's tagged enum argument.
    unsafe extern "C" fn slots(object: *mut c_void, offset: u64, count: u64, data: *const <ComOption<u32> as neocogi_com_sdk::ComValue>::AbiRepr) {
        // SAFETY: The caller installed this table for the live receiver and retains both buffer slices.
        unsafe { check(offset, count, data, (*object.cast::<Receiver<'_>>()).slots) }
    }

    /// Receives an empty argument whose populated unit payload would need conversion.
    unsafe extern "C" fn units(object: *mut c_void, offset: u64, count: u64, data: *const <ComOption<()> as neocogi_com_sdk::ComValue>::AbiRepr, out: *mut neocogi_com_sdk::ValueResult<u8, neocogi_com_sdk::NcStatus>) {
        // SAFETY: Storage is supplied by the matched generated call and lasts for this callback.
        match unsafe { DecodedInput::<ComOption<()>>::from_call(data, count) } {
            Ok(input) if offset == OFFSET && count == 0 && data.is_null() && input.as_slice().is_empty() => {
                // SAFETY: The caller installed this table for a live receiver shared through its Cell.
                let observed = unsafe { &(*object.cast::<Receiver<'_>>()).empty_calls };
                observed.set(observed.get() + 1);
                // SAFETY: The caller reserves one writable tagged unit result.
                unsafe { out.write(neocogi_com_sdk::ValueResult::ok(0)) };
            }
            Ok(_) => unsafe { out.write(neocogi_com_sdk::ValueResult::err(NC_E_INVALID_ARG)) },
            Err(status) => unsafe { out.write(neocogi_com_sdk::ValueResult::err(status)) },
        }
    }

    static VTABLE: IInputVTable = IInputVTable {
        unknown: IUnknownVTable { interface_id: &IInputAbi::INTERFACE_ID },
        flags,
        numbers,
        slots,
        units,
    };

    #[test]
    fn generated_wrapper_borrows_without_alloc() {
        let receiver = Receiver {
            flags: &[false, true],
            numbers: &[13, 21],
            slots: &[ComOption::None, ComOption::Some(34)],
            empty_calls: Cell::new(0),
        };
        // SAFETY: The receiver, its buffers and the exact generated vtable remain live through all shared calls.
        let view = unsafe { ComRef::<IInputAbi>::from_raw(ComRaw { object: ptr::from_ref(&receiver).cast_mut().cast(), vtable: &VTABLE }) };
        view.flags(NcCopyFromBufferOffset::new(OFFSET, receiver.flags));
        view.numbers(NcCopyFromBufferOffset::new(OFFSET, receiver.numbers));
        view.slots(NcCopyFromBufferOffset::new(OFFSET, receiver.slots));
        assert_eq!(view.units(NcCopyFromBufferOffset::new(OFFSET, &[])), neocogi_com_sdk::ComResult::Ok(()));
        assert_eq!(view.units(NcCopyFromBufferOffset::new(OFFSET, &[ComOption::Some(())])), neocogi_com_sdk::ComResult::Err(NC_E_OUT_OF_MEMORY));
        assert_eq!(receiver.empty_calls.get(), 1);
    }

    #[test]
    fn explicit_raw_import_keeps_checked_conversion_without_alloc() {
        let raw = [1_u8];
        // SAFETY: The initialized byte remains live, and the matched caller guarantees a valid Boolean.
        let matched = unsafe { DecodedInput::<bool>::from_call(raw.as_ptr(), 1) }.unwrap();
        assert_eq!(matched.as_slice(), &[true]);
        assert_eq!(matched.as_slice().as_ptr().cast::<u8>(), raw.as_ptr());
        // SAFETY: This same byte is readable for explicit checked import, which still requires conversion storage.
        let checked = unsafe { DecodedInput::<bool>::from_raw(raw.as_ptr(), 1) };
        assert!(matches!(checked, Err(NC_E_OUT_OF_MEMORY)));
        // SAFETY: The explicit raw input contract accepts null when the count is zero.
        let empty = unsafe { DecodedInput::<ComOption<()>>::from_raw(ptr::null(), 0) }.unwrap();
        assert!(empty.as_slice().is_empty());
    }
}
