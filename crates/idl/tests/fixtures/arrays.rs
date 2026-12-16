//! Exercises intrinsic arrays through copied, nested, and buffer ABI paths.
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use neocogi_com_sdk::{com_object, ComArc, ComResult, DecodedInput, NcStatus, NcCopyFromBufferOffset, NcOutputWriter, ValueArray, NC_E_INVALID_ARG};

    /// Counts accepted input calls, so validation failures cannot hide dispatch.
    #[com_object(IArrays)]
    struct Arrays {
        /// Calls whose inputs passed the generated wire decoder.
        #[com_persist(skip)]
        accepted: std::rc::Rc<Cell<usize>>,
    }
    impl IArrays for Arrays {
        /// Returns the complete copied array unchanged.
        fn echo(&self, value: [bool; 3]) -> [bool; 3] {
            self.accepted.set(self.accepted.get() + 1);
            value
        }
        /// Preserves arrays inside copied structs as well as direct arrays.
        fn record(&self, value: Flags) -> Flags { value }
        /// Receives the caller's matched array buffer.
        fn input(&self, values: NcCopyFromBufferOffset<'_, [bool; 3]>) -> u32 {
            let decoded = values.as_slice();
            self.accepted.set(self.accepted.get() + decoded.len());
            decoded.len() as u32
        }
        /// Writes owned inline elements through the checked output buffer.
        fn output(&self, mut values: NcOutputWriter<'_, [bool; 3]>) -> ComResult<(), NcStatus> {
            values.extend_from_slice(&[[true, false, true]]).into()
        }
    }

    /// Real generated thunks must reject an invalid nested boolean before dispatch.
    #[test]
    fn copied_arrays_round_trip_and_validate_raw_elements() {
        let calls = std::rc::Rc::new(Cell::new(0));
        let arrays = ::neocogi_com_sdk::ComArc::<IArraysAbi>::new(Arrays { accepted: calls.clone() });
        assert_eq!(arrays.echo([false, true, false]), [false, true, false]);
        assert_eq!(arrays.record(Flags { bits: [[true, false], [false, true]] }).bits, [[true, false], [false, true]]);
        assert_eq!(arrays.input(NcCopyFromBufferOffset::new(0, &[[true; 3]])), 1);
        let mut destination = neocogi_com_sdk::NcOutputBuffer::new();
        assert_eq!(arrays.output(destination.output(0, 1)), ComResult::Ok(()));
        assert_eq!(destination.as_slice(), [[true, false, true]]);
        let raw = arrays.as_raw();
        let bad = ValueArray { elements: [0u8, 2, 1] };
        let mut out = core::mem::MaybeUninit::uninit();
        // SAFETY: all wire storage and the object/table pair are live. The bad
        // byte is legal u8 storage and must never become an unchecked Rust bool.
        unsafe {
            assert_eq!(((*raw.vtable).echo)(raw.object, bad, out.as_mut_ptr()), NC_E_INVALID_ARG);
            assert!(matches!(DecodedInput::<[bool; 3]>::from_raw(&bad, 1), Err(NC_E_INVALID_ARG)));
        }
        assert_eq!(calls.get(), 2);
    }
}
