//! One-way output primitives before and after a synchronous raw implementation call.
//! Generated-call and independent-implementation tests additionally cover the binding layer.
#[allow(unused_imports, unused_macros)]
mod test_contracts {
    include!(concat!(env!("OUT_DIR"), "/test_contracts.rs"));
}
use neocogi_com_sdk::*;
use std::mem::MaybeUninit;
#[path = "support/allocation_probe.rs"]
mod allocation_probe;
use allocation_probe::Probe;

extern crate self as fixture_output_buffers;
test_contracts::output_buffers!();

/// Produces two booleans through the real raw pointer/capacity/count protocol.
unsafe extern "C" fn flags(pointer: *mut u8, capacity: u64, written: *mut u64) -> NcStatus {
    let operation = || -> Result<(), NcStatus> {
        // SAFETY: fixture caller grants aligned, distinct raw output/count storage.
        let mut output = unsafe { NcOutputWriter::<bool>::from_raw(9, pointer, capacity, &mut *written) }?;
        assert_eq!(output.offset(), 9);
        output.push(true)?;
        output.push(false)?;
        Ok(())
    };
    match operation() {
        Ok(()) => NC_OK,
        Err(status) => status,
    }
}

#[test]
fn raw_output_initializes_only_reported_prefix_and_reuses_capacity() {
    let mut buffer = NcOutputBuffer::<bool>::new();
    for round in 0..3 {
        let probe = Probe::start(None);
        let mut prepared = buffer.output(9, 4).prepare().unwrap();
        assert_eq!(probe.finish().attempts, usize::from(round == 0));
        let pointer = prepared.as_mut_ptr();
        let probe = Probe::start(Some(0));
        // SAFETY: prepared storage and its distinct count remain live for this call.
        assert_eq!(unsafe { flags(prepared.as_mut_ptr(), prepared.capacity(), prepared.written_ptr()) }, NC_OK);
        // SAFETY: the implementation initialized exactly the reported prefix.
        unsafe { prepared.convert_output() }.unwrap().publish();
        assert_eq!(probe.finish().attempts, 0, "round {round}");
        assert_eq!(buffer.as_slice(), &[true, false]);
        assert_eq!(pointer.cast_const(), buffer.as_ptr().cast());
        let probe = Probe::start(Some(0));
        let _prepared = buffer.output(0, 4).prepare().unwrap();
        assert_eq!(probe.finish().attempts, 0);
        assert!(buffer.is_empty());
    }
}

/// Produces a previous successful boolean result without manufacturing initialized buffer state.
fn seeded_flags() -> NcOutputBuffer<bool> {
    let mut buffer = NcOutputBuffer::new();
    let mut prepared = buffer.output(9, 4).prepare().unwrap();
    // SAFETY: the primitive supplies live wire/count storage; flags initializes its prefix.
    unsafe {
        assert_eq!(flags(prepared.as_mut_ptr(), prepared.capacity(), prepared.written_ptr()), NC_OK);
        prepared.convert_output().unwrap().publish();
    }
    buffer
}

/// Freshness begins when the view is obtained, even if it is abandoned without preparation.
#[test]
fn output_view_acquisition_discards_previous_results_without_allocation() {
    for capacity in [0, 4, usize::MAX] {
        let mut buffer = seeded_flags();
        let retained_capacity = buffer.capacity();
        let probe = Probe::start(Some(0));
        {
            let _view = buffer.output(0, capacity);
        }
        assert_eq!(probe.finish().attempts, 0);
        assert!(buffer.is_empty());
        assert_eq!(buffer.capacity(), retained_capacity);
        // The retained allocation survives abandonment of the view.
        let probe = Probe::start(Some(0));
        let mut prepared = buffer.output(9, 4).prepare().unwrap();
        // SAFETY: prepared grants exactly the wire/count region needed by flags.
        unsafe {
            assert_eq!(flags(prepared.as_mut_ptr(), prepared.capacity(), prepared.written_ptr()), NC_OK);
            prepared.convert_output().unwrap().publish();
        }
        assert_eq!(probe.finish().attempts, 0);
        assert_eq!(buffer.as_slice(), &[true, false]);
    }
}

/// Unwinding before a later preparation discards old results and the stack's old published count.
#[test]
fn output_view_acquisition_is_fresh_across_unwinding() {
    for prepare_first in [false, true] {
        let mut first = seeded_flags();
        let mut second = seeded_flags();
        let mut slots = [MaybeUninit::<u32>::uninit(); 1];
        let mut count = 1;
        let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let first = first.output(0, 4);
            let second = second.output(0, 4);
            let direct = NcOutput::from_slots(0, &mut slots, &mut count).unwrap();
            if prepare_first {
                let _prepared = first.prepare().unwrap();
            }
            let _retained_unprepared = (second, direct);
            panic!("stop before later output preparation");
        }));
        assert!(failure.is_err());
        assert!(first.is_empty() && second.is_empty());
        assert_eq!(count, 0);
    }
}

#[test]
fn either_preparation_allocation_can_fail_before_any_implementation_runs() {
    fn deny_reservation<T: ComInlineValue>(ordinal: usize) {
        let mut buffer = NcOutputBuffer::<T>::new();
        let probe = Probe::start(Some(ordinal));
        let result = buffer.output(0, 4).prepare();
        assert!(matches!(result, Err(NC_E_OUT_OF_MEMORY)));
        drop(result);
        assert_eq!(probe.finish().denied, 1);
        assert!(buffer.is_empty());
    }
    deny_reservation::<bool>(1);
    // A stored unit still needs a separate raw byte, even inside an option.
    for ordinal in 1..=2 {
        deny_reservation::<ComOption<()>>(ordinal);
    }
}

#[test]
fn direct_numeric_output_has_no_wire_allocation_and_retains_its_native_pointer() {
    let mut buffer = NcOutputBuffer::from_vec(vec![0_u32; 3]);
    let mut prepared = buffer.output(0, 3).prepare().unwrap();
    let pointer = prepared.as_mut_ptr();
    let probe = Probe::start(Some(0));
    let mut written = 0;
    {
        // SAFETY: prepared grants exclusive writable wire slots and a distinct local count.
        let mut output = unsafe { NcOutputWriter::<u32>::from_raw(0, pointer, 3, &mut written) }.unwrap();
        output.extend_from_slice(&[4, 5]).unwrap();
    }
    unsafe {
        *prepared.written_ptr() = written;
        prepared.convert_output().unwrap().publish();
    }
    assert_eq!(probe.finish().attempts, 0);
    assert_eq!(buffer.as_slice(), &[4, 5]);
    assert_eq!(buffer.as_slice().as_ptr(), pointer);
}

#[test]
fn bad_later_enum_or_nested_bool_discards_the_entire_result() {
    for malformed_tag in [true, false] {
        let mut buffer = NcOutputBuffer::<Choice>::new();
        let mut prepared = buffer.output(0, 2).prepare().unwrap();
        let good = encode_inline(&Choice::Empty).unwrap();
        let mut bad = encode_inline(&Choice::Value(Flag { enabled: true })).unwrap();
        match malformed_tag {
            true => bad.tag = 99,
            false => bad.payload.case_1.field_0.enabled = 7,
        }
        // SAFETY: valid prepared storage receives two initialized wire records;
        // only restricted bits are malformed, not pointer/lifetime obligations.
        unsafe {
            prepared.as_mut_ptr().write(good);
            prepared.as_mut_ptr().add(1).write(bad);
            *prepared.written_ptr() = 2;
        }
        assert_eq!(
            unsafe { prepared.convert_output() }.err(),
            Some(match malformed_tag {
                true => NC_E_INVALID_TAG,
                false => NC_E_INVALID_ARG,
            })
        );
        assert!(buffer.is_empty());
    }
}

/// Competing malformed values belong only on the explicit checked entry.
/// The first error in element order wins and no prefix becomes visible.
#[test]
fn raw_output_stops_at_the_first_invalid_element() {
    let mut tag = encode_inline(&Choice::Empty).unwrap();
    tag.tag = 99;
    let mut flag = encode_inline(&Choice::Value(Flag { enabled: false })).unwrap();
    flag.payload.case_1.field_0.enabled = 7;
    for (pair, expected) in [([tag, flag], NC_E_INVALID_TAG), ([flag, tag], NC_E_INVALID_ARG)] {
        let mut buffer = NcOutputBuffer::<Choice>::new();
        let mut prepared = buffer.output(0, 2).prepare().unwrap();
        // SAFETY: both proposals have initialized active raw fields. Only the
        // checked entry can inspect these bytes before creating a typed value.
        unsafe {
            prepared.as_mut_ptr().write(pair[0]);
            prepared.as_mut_ptr().add(1).write(pair[1]);
            *prepared.written_ptr() = 2;
            assert_eq!(prepared.convert_output().err(), Some(expected));
        }
        assert!(buffer.is_empty());
    }
}

#[test]
fn acquired_first_output_is_discarded_when_a_later_output_fails() {
    let mut first = NcOutputBuffer::<bool>::new();
    let mut second = NcOutputBuffer::<bool>::new();
    let mut a = first.output(0, 1).prepare().unwrap();
    let mut b = second.output(0, 1).prepare().unwrap();
    // SAFETY: all slots are live initialized raw bytes; 7 is deliberately invalid.
    unsafe {
        a.as_mut_ptr().write(1);
        *a.written_ptr() = 1;
        b.as_mut_ptr().write(7);
        *b.written_ptr() = 1;
    }
    let _acquired = unsafe { a.convert_output() }.unwrap();
    assert_eq!(unsafe { b.convert_output() }.err(), Some(NC_E_INVALID_ARG));
    assert!(first.is_empty() && second.is_empty());
}

#[test]
fn count_shape_capacity_and_budget_fail_without_exposing_output() {
    // Identity outputs still reject unrepresentable regions before trying allocation.
    let mut numeric = NcOutputBuffer::<u64>::new();
    assert_eq!(numeric.output(0, usize::MAX).prepare().err().unwrap(), NC_E_OUT_OF_RANGE);
    let mut written = 3;
    {
        // SAFETY: empty storage permits null; nonempty null is rejected before access.
        let empty = unsafe { NcOutputWriter::<bool>::from_raw(0, std::ptr::null_mut(), 0, &mut written) }.unwrap();
        assert_eq!(empty.capacity(), 0);
    }
    assert_eq!(written, 0);
    assert!(matches!(
        unsafe { NcOutputWriter::<bool>::from_raw(0, std::ptr::null_mut(), 1, &mut written) },
        Err(NC_E_POINTER)
    ));
    assert!(matches!(
        unsafe { NcOutputWriter::<bool>::from_raw(0, std::ptr::null_mut(), u64::MAX, &mut written) },
        Err(NC_E_OUT_OF_RANGE)
    ));
    let mut slots = [MaybeUninit::<u32>::uninit(); 1];
    {
        let mut writer = unsafe { NcOutputWriter::<u32>::from_raw(0, slots.as_mut_ptr().cast(), 1, &mut written) }.unwrap();
        assert_eq!(writer.extend_from_slice(&[1, 2]), Err(NC_E_OUT_OF_RANGE));
        assert_eq!(writer.written(), 0);
        writer.push(4).unwrap();
        assert_eq!(writer.push(5), Err(NC_E_OUT_OF_RANGE));
    }
    let mut buffer = NcOutputBuffer::<bool>::new();
    let mut prepared = buffer.output(0, 1).prepare().unwrap();
    unsafe {
        *prepared.written_ptr() = 2;
    }
    assert_eq!(unsafe { prepared.convert_output() }.err(), Some(NC_E_OUT_OF_RANGE));
    assert!(buffer.is_empty());
    let mut prepared = buffer.output(0, 1).prepare().unwrap();
    // SAFETY: an excessive count requires no initialized elements. The caller
    // must reject it against the request even if more capacity was reserved.
    unsafe {
        *prepared.written_ptr() = u64::MAX;
        assert_eq!(prepared.acquire_from_call().err(), Some(NC_E_OUT_OF_RANGE));
    }
    assert!(buffer.is_empty());
    let prepared = buffer.output(0, 0).prepare().unwrap();
    unsafe { prepared.convert_output() }.unwrap().publish();
    assert!(buffer.is_empty());
}

/// Publication cannot rely on a guard destructor. Safe Rust can forget the guard.
#[test]
fn forgotten_acquisition_leaves_both_wire_layouts_empty() {
    fn check<T: ComInlineValue>(value: T) {
        let mut buffer = NcOutputBuffer::from_vec(vec![value]);
        let allocation = buffer.as_ptr();
        let wire = encode_inline(&value).unwrap();
        let mut prepared = buffer.output(0, 1).prepare().unwrap();
        // SAFETY: a valid encoded element initializes the entire reported prefix.
        let acquired = unsafe {
            prepared.as_mut_ptr().write(wire);
            *prepared.written_ptr() = 1;
            prepared.convert_output().unwrap()
        };
        // Exercise this safe operation even if a future guard gains a destructor.
        #[allow(clippy::forget_non_drop)]
        core::mem::forget(acquired);
        assert!(buffer.is_empty());
        assert_eq!(buffer.as_ptr(), allocation);
    }
    check(true);
    check(37u32);
}

/// One fully admitted array would overflow an ordinary test thread's stack
/// if validation built a temporary native array even for a single slot.
#[test]
fn largest_boolean_array_validates_in_place() {
    // Exercise the same pointer protocol with a short array in the interpreter.
    #[cfg(miri)]
    type Large = [bool; 31];
    #[cfg(not(miri))]
    type Large = LargeFlags;
    const N: usize = core::mem::size_of::<Large>();
    #[cfg(not(miri))]
    const {
        assert!(N == MAX_VALUE_COUNT - 2)
    };
    let mut out = NcOutputBuffer::<Large>::new();
    for (last, expected) in [(1, Ok(())), (2, Err(NC_E_INVALID_ARG))] {
        let mut prepared = out.output(0, 1).prepare().unwrap();
        let ptr = prepared.as_mut_ptr();
        // SAFETY: the single prepaid array consists entirely of raw boolean
        // bytes. Initialize all of them before reporting its one-element prefix.
        let result = unsafe {
            let bytes = ptr.cast::<u8>();
            bytes.write_bytes(0, N);
            bytes.add(N - 1).write(last);
            *prepared.written_ptr() = 1;
            prepared.convert_output().map(|acquired| acquired.publish())
        };
        assert_eq!(result, expected);
        assert_eq!(out.len(), usize::from(expected.is_ok()));
        assert_eq!(ptr.cast_const(), out.as_ptr().cast());
        if result.is_ok() {
            // The writer must not reserve a temporary array on the stack either.
            let mut copy = NcOutputBuffer::<Large>::new();
            let mut prepared = copy.output(0, 1).prepare().unwrap();
            let mut written = 0;
            // SAFETY: one exclusively borrowed, admitted slot with a private count.
            unsafe {
                let mut writer = NcOutputWriter::<Large>::from_call(0, prepared.as_mut_ptr(), 1, &mut written).unwrap();
                writer.extend_from_slice(out.as_slice()).unwrap();
                *prepared.written_ptr() = written;
                prepared.convert_output().unwrap().publish();
            }
            assert_eq!(copy.len(), 1);
        }
    }
    let mut excessive = NcOutputBuffer::<[bool; MAX_VALUE_COUNT]>::new();
    assert!(matches!(excessive.output(0, 1).prepare(), Err(NC_E_OUT_OF_RANGE)));
}

/// Both sides of the copy preserve inactive payloads. Only the initialized
/// prefix becomes visible after all its active fields have been checked.
#[test]
fn restricted_bulk_copy_and_checked_stack_prefix() {
    let values = [Choice::Empty, Choice::Value(Flag { enabled: true }), Choice::Empty];
    let mut slots = [MaybeUninit::<Choice>::uninit(); 3];
    let mut count = 7;
    let mut prepared = NcOutput::from_slots(0, &mut slots, &mut count).unwrap().prepare().unwrap();
    let ptr = prepared.as_mut_ptr();
    let mut written = 0;
    {
        // SAFETY: prepare grants three exclusive slots and a distinct count.
        let mut writer = unsafe { NcOutputWriter::<Choice>::from_call(0, ptr, 3, &mut written) }.unwrap();
        writer.push(Choice::Empty).unwrap();
        assert_eq!(writer.extend_from_slice(&values), Err(NC_E_OUT_OF_RANGE));
        assert_eq!(writer.written(), 1);
        writer.extend_from_slice(&values[1..2]).unwrap();
    }
    // SAFETY: the writer initialized two elements, leaving the third untouched.
    unsafe {
        *prepared.written_ptr() = written;
        prepared.convert_output().unwrap().publish();
    }
    assert_eq!(count, 2);
    // SAFETY: only the checked prefix is accessed.
    assert_eq!(unsafe { [slots[0].assume_init(), slots[1].assume_init()] }, values[..2]);

    for (tag, byte, expected) in [(99, 0, NC_E_INVALID_TAG), (1, 3, NC_E_INVALID_ARG)] {
        let mut prepared = NcOutput::from_slots(0, &mut slots, &mut count).unwrap().prepare().unwrap();
        let ptr = prepared.as_mut_ptr();
        // SAFETY: a bad tag needs no payload. For a recognized tag write the
        // active raw boolean, which may be invalid until checked.
        unsafe {
            ptr.write(encode_inline(&Choice::Empty).unwrap());
            (*ptr).tag = tag;
            if tag == 1 {
                (*ptr).payload.case_1.field_0.enabled = byte;
            } else {
                (*ptr).payload.inactive = MaybeUninit::uninit();
            }
            *prepared.written_ptr() = 1;
            assert_eq!(prepared.convert_output().err(), Some(expected));
        }
        assert_eq!(count, 0);
    }
}

/// An explicit raw import checks a forwarded unit. Matched forwarding defers
/// conversion to the outer caller that owns the separate native allocation.
#[test]
fn stored_unit_requires_conversion_even_when_forwarded() {
    type Element = ComOption<()>;
    let mut slots = [MaybeUninit::<Element>::uninit()];
    let mut count = 0;
    assert!(matches!(NcOutput::from_slots(0, &mut slots, &mut count), Err(NC_E_INVALID_ARG)));
    let mut out = NcOutputBuffer::<Element>::new();
    let mut prepared = out.output(0, 1).prepare().unwrap();
    let mut written = 0;
    // SAFETY: reborrow one writable raw slot with an independent count.
    unsafe {
        let writer = NcOutputWriter::<Element>::from_call(0, prepared.as_mut_ptr(), 1, &mut written).unwrap();
        let mut inner = writer.forward().unwrap().prepare().unwrap();
        let mut invalid = encode_inline(&ComOption::Some(())).unwrap();
        invalid.payload.some = 1;
        inner.as_mut_ptr().write(invalid);
        *inner.written_ptr() = 1;
        assert_eq!(inner.convert_output().err(), Some(NC_E_INVALID_ARG));
        assert_eq!(written, 0);
        let writer = NcOutputWriter::<Element>::from_call(0, prepared.as_mut_ptr(), 1, &mut written).unwrap();
        let mut inner = writer.forward().unwrap().prepare().unwrap();
        // The second producer supplies a valid Some with an initialized unit byte.
        inner.as_mut_ptr().write(encode_inline(&ComOption::Some(())).unwrap());
        *inner.written_ptr() = 1;
        inner.acquire_from_call().unwrap().publish();
        assert_eq!(written, 1);
        *prepared.written_ptr() = written;
        prepared.acquire_from_call().unwrap().publish();
    }
    assert_eq!(out.as_slice(), &[ComOption::Some(())]);
}
