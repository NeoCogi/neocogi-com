//! Shared real-ABI regressions, compiled against independently generated IDL declarations.
use super::*;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering::SeqCst},
};
use allocation_probe::Probe;

/// A copied result with 100,000 bytes and 1,000,001 logical values.
pub(super) type Excessive = [CountAtom; 100_000];

/// Constructs a valid value whose logical cost exceeds the call budget.
pub(super) fn excessive_payload() -> Excessive {
    [CountAtom { value: Default::default() }; 100_000]
}

#[com_object(IItem, ownership = exclusive)]
/// Exclusive input with independently observable destruction.
struct Item {
    /// Shared only with the test, never passed over the ABI.
    drops: Arc<AtomicUsize>,
}
impl IItem for Item {
    fn value(&self) -> Result<u32, NcStatus> {
        Ok(42)
    }
}
impl Drop for Item {
    /// Count concrete destruction, independently of the caller's observations.
    fn drop(&mut self) {
        self.drops.fetch_add(1, SeqCst);
    }
}

#[com_object(IComplete, ownership = exclusive)]
/// Stores accepted owners in ordinary fields; generated code cannot reclaim them.
struct Receiver {
    /// Holds the owners retained by successful operations.
    children: [Option<ComBox<IItemAbi>>; 2],
    /// Counts actual dispatch independently of preparation and receiver queries.
    calls: Arc<AtomicUsize>,
}

impl IComplete for Receiver {
    /// Writes two converted outputs and stores both input owners on success.
    fn complete(
        &mut self,
        first: ComBox<IItemAbi>,
        second: ComBox<IItemAbi>,
        mut choices: NcOutputWriter<'_, Choice>,
        mut flags: NcOutputWriter<'_, bool>,
        reject: bool,
        deny_after_entry: bool,
    ) -> Result<Choice, NcStatus> {
        if deny_after_entry {
            allocation_probe::deny_remaining();
        }
        self.calls.fetch_add(1, SeqCst);
        for _ in 0..choices.capacity() {
            choices.push(Choice::Filled(Details { flags: [true, false] })).unwrap();
        }
        for _ in 0..flags.capacity() {
            flags.push(true).unwrap();
        }
        match reject {
            true => Err(NC_E_INVALID_ARG),
            false => {
                self.children = [Some(first), Some(second)];
                Ok(Choice::Filled(Details { flags: [false, true] }))
            }
        }
    }
    /// Direct writable integers require neither staging nor output allocation.
    fn direct(&mut self, first: ComBox<IItemAbi>, mut values: NcOutputWriter<'_, u64>) -> Result<u32, NcStatus> {
        self.calls.fetch_add(1, SeqCst);
        for _ in 0..values.capacity() {
            values.push(9).unwrap();
        }
        self.children[0] = Some(first);
        Ok(42)
    }
    /// Returns a value that exceeds the logical output limit after storing the input.
    fn excessive(&mut self, first: ComBox<IItemAbi>) -> Result<Excessive, NcStatus> {
        self.calls.fetch_add(1, SeqCst);
        self.children[0] = Some(first);
        Ok(excessive_payload())
    }
}

/// Constructs a provider plus observations before enabling allocation injection.
fn receiver() -> (ComBox<ICompleteAbi>, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let owner = Receiver::into_box(Receiver {
        children: [None, None],
        calls: calls.clone(),
    })
    .query()
    .unwrap();
    (owner, calls)
}
/// Constructs two independently identifiable owners sharing only a drop counter.
fn items() -> ([ComBox<IItemAbi>; 2], Arc<AtomicUsize>) {
    let drops = Arc::new(AtomicUsize::new(0));
    let make = || Item::into_box(Item { drops: drops.clone() }).query().unwrap();
    ([make(), make()], drops)
}

/// Publishes one valid old result through the real output primitive before fault injection.
/// Both native and converted-wire capacities remain reusable by the next generated call.
pub(super) fn seeded_output<T: ComInlineValue>(value: T) -> NcOutputBuffer<T> {
    let mut buffer = NcOutputBuffer::<T>::new();
    let mut prepared = buffer.output(0, 1).prepare().unwrap();
    let wire = encode_inline(&value).unwrap();
    // SAFETY: preparation reserved one writable wire slot and a distinct count;
    // this initialized wire is produced by T's checked codec.
    unsafe {
        prepared.as_mut_ptr().write(wire);
        *prepared.written_ptr() = 1;
        prepared.convert_output().unwrap();
    }
    prepared.publish();
    buffer
}

#[test]
fn generated_preparation_failures_drop_both_owners() {
    let capacity = 2;
    // Two caller allocations per converted output; providers allocate no scratch.
    for ordinal in 1..=4 {
        let (mut receiver, calls) = receiver();
        let ([first, second], drops) = items();
        let mut choices = seeded_output(Choice::Idle);
        let mut flags = seeded_output(true);
        let probe = Probe::start(Some(ordinal));
        let result = receiver.complete(first, second, choices.output(0, capacity), flags.output(0, capacity), false, false);
        let report = probe.finish();
        let status = result.unwrap_err();
        assert_eq!(status, NC_E_OUT_OF_MEMORY, "allocation {ordinal}");
        assert_eq!(report.denied, 1);
        assert_eq!(calls.load(SeqCst), 0);
        assert!(choices.is_empty());
        assert!(flags.is_empty());
        assert_eq!(drops.load(SeqCst), 2);
    }
}

/// First and later admission rejection discard every supplied old result before owner transfer.
#[test]
fn generated_admission_rejection_discards_seeded_outputs_in_either_order() {
    for reject_first in [true, false] {
        let (mut receiver, calls) = receiver();
        let ([first, second], drops) = items();
        let mut choices = seeded_output(Choice::Idle);
        let mut flags = seeded_output(true);
        let result = receiver.complete(
            first,
            second,
            choices.output(0, if reject_first { usize::MAX } else { 1 }),
            flags.output(0, if reject_first { 1 } else { usize::MAX }),
            false,
            false,
        );
        let status = result.unwrap_err();
        assert_eq!(status, NC_E_OUT_OF_RANGE);
        assert_eq!(calls.load(SeqCst), 0);
        assert!(choices.is_empty() && flags.is_empty());
        assert_eq!(drops.load(SeqCst), 2);
    }
}

#[test]
fn generated_move_completes_with_all_further_allocation_denied() {
    let capacity = 2;
    let (mut receiver, calls) = receiver();
    let ([first, second], drops) = items();
    let mut choices = NcOutputBuffer::<Choice>::new();
    let mut flags = NcOutputBuffer::<bool>::new();
    let probe = Probe::start(None);
    let result = receiver.complete(first, second, choices.output(0, capacity), flags.output(0, capacity), false, true);
    let report = probe.finish();
    assert_eq!(result.unwrap(), Choice::Filled(Details { flags: [false, true] }));
    assert_eq!(report.attempts, 4);
    assert_eq!(report.denied, 0);
    assert_eq!(choices.as_slice(), &[Choice::Filled(Details { flags: [true, false] }); 2]);
    assert_eq!(flags.as_slice(), &[true; 2]);
    assert_eq!(calls.load(SeqCst), 1);
    assert_eq!(drops.load(SeqCst), 0);
    drop(receiver);
    assert_eq!(drops.load(SeqCst), 2);
}

#[test]
fn implementation_rejection_drops_owners_without_publishing_outputs() {
    let capacity = 1;
    let (mut receiver, calls) = receiver();
    let ([first, second], drops) = items();
    let mut choices = seeded_output(Choice::Idle);
    let mut flags = seeded_output(true);
    let probe = Probe::start(None);
    let result = receiver.complete(first, second, choices.output(0, capacity), flags.output(0, capacity), true, true);
    let report = probe.finish();
    let status = result.unwrap_err();
    assert_eq!(status, NC_E_INVALID_ARG);
    assert_eq!(report.denied, 0);
    assert_eq!(calls.load(SeqCst), 1);
    assert!(choices.is_empty());
    assert!(flags.is_empty());
    assert_eq!(drops.load(SeqCst), 2);
}

#[test]
fn maximum_variant_cost_is_admitted_before_dispatch_on_both_sides() {
    // Choice::Filled costs five values: enum, record, array, and two bools.
    // The current Idle variant is cheap; the possible output determines admission.
    let count = MAX_VALUE_COUNT / 5 + 1;
    let (mut receiver, calls) = receiver();
    let ([first, second], drops) = items();
    let mut choices = NcOutputBuffer::<Choice>::new();
    let mut flags = NcOutputBuffer::<bool>::new();
    let probe = Probe::start(Some(0));
    let result = receiver.complete(first, second, choices.output(0, count), flags.output(0, 0), false, false);
    let report = probe.finish();
    let status = result.unwrap_err();
    assert_eq!(status, NC_E_OUT_OF_RANGE);
    assert_eq!(report.attempts, 0);

    assert_eq!(drops.load(SeqCst), 2);
    assert_eq!(calls.load(SeqCst), 0);

    // Bypass the safe caller and prove the provider enforces the same contract.
    let ([first, second], drops) = items();
    let mut wires = vec![encode_inline(&Choice::Idle).unwrap(); count];
    let raw = receiver.as_raw();
    let mut output = std::mem::MaybeUninit::uninit();
    let mut choices_written = 0_u64;
    let mut flags_written = 0_u64;
    let probe = Probe::start(Some(0));
    // SAFETY: both transfers are independent boxed owners. Buffers and output
    // storage use valid separate, writable regions of the generated wire types.
    let status = unsafe {
        ((*raw.vtable).complete)(
            raw.object,
            first.into_raw(),
            second.into_raw(),
            0,
            count as u64,
            wires.as_mut_ptr(),
            &mut choices_written,
            0,
            0,
            std::ptr::null_mut(),
            &mut flags_written,
            0,
            0,
            output.as_mut_ptr(),
        )
    };
    let report = probe.finish();
    assert_eq!(status, NC_E_OUT_OF_RANGE);
    assert_eq!(report.attempts, 0);
    assert_eq!(calls.load(SeqCst), 0);
    assert_eq!(drops.load(SeqCst), 2);
}

#[test]
fn raw_provider_count_failure_drops_both_owners() {
    let (receiver, calls) = receiver();
    let ([first, second], drops) = items();
    let mut choice = std::mem::MaybeUninit::<<Choice as ComValue>::AbiRepr>::uninit();
    let mut flag = std::mem::MaybeUninit::<u8>::uninit();
    let mut output = std::mem::MaybeUninit::uninit();
    let mut flags_written = 0;
    let raw = receiver.as_raw();
    let probe = Probe::start(Some(0));
    // SAFETY: all owners and wire capacity are valid; the absent count pointer
    // must be rejected before implementation entry and both transfers must settle.
    let status = unsafe {
        ((*raw.vtable).complete)(
            raw.object,
            first.into_raw(),
            second.into_raw(),
            0,
            1,
            choice.as_mut_ptr(),
            std::ptr::null_mut(),
            0,
            1,
            flag.as_mut_ptr(),
            &mut flags_written,
            0,
            0,
            output.as_mut_ptr(),
        )
    };
    let report = probe.finish();
    assert_eq!(status, NC_E_POINTER);
    assert_eq!(report.attempts, 0);
    assert_eq!(calls.load(SeqCst), 0);
    assert_eq!(drops.load(SeqCst), 2);
}

#[test]
fn excessive_copied_result_fails_after_provider_retains_owner() {
    let (mut receiver, calls) = receiver();
    let ([first, second], drops) = items();
    let probe = Probe::start(Some(0));
    let result = receiver.excessive(first);
    let report = probe.finish();
    assert_eq!(result.unwrap_err(), NC_E_OUT_OF_RANGE);
    assert_eq!(report.attempts, 0);
    assert_eq!(calls.load(SeqCst), 1);
    assert_eq!(drops.load(SeqCst), 0);
    drop((receiver, second));
    assert_eq!(drops.load(SeqCst), 2);
}

/// A foreign provider can violate content validity even after resource admission.
/// This test consumes both owners correctly, then writes an invalid raw bool byte.
unsafe extern "C" fn invalid_moved_output(
    _this: *mut std::ffi::c_void,
    first: ComRaw<IItemAbi>,
    second: ComRaw<IItemAbi>,
    _choices_offset: u64,
    choices_len: u64,
    choices: *mut <Choice as ComValue>::AbiRepr,
    choices_written: *mut u64,
    _flags_offset: u64,
    flags_len: u64,
    flags: *mut u8,
    flags_written: *mut u64,
    _reject: u8,
    _deny: u8,
    result: *mut <Choice as ComValue>::AbiRepr,
) -> NcStatus {
    assert_eq!((choices_len, flags_len), (1, 1));
    // SAFETY: the fixture transfers independent boxed owners. Output buffers
    // have distinct initialized writable capacity for one element each.
    unsafe {
        drop(ComBox::<IItemAbi>::from_raw_owned(first).unwrap());
        drop(ComBox::<IItemAbi>::from_raw_owned(second).unwrap());
        *choices = encode_inline(&Choice::Filled(Details { flags: [true; 2] })).unwrap();
        *flags = 7;
        *choices_written = 1;
        *flags_written = 1;
        *result = encode_inline(&Choice::Idle).unwrap();
    }
    NC_OK
}

#[test]
fn invalid_moved_output_returns_error_without_publishing_buffers() {
    let capacity = 1;
    let (receiver, _) = receiver();
    let ([first, second], drops) = items();
    let mut raw = receiver.as_raw();
    // SAFETY: vtable entries are copyable static metadata and C function pointers.
    let mut table = unsafe { std::ptr::read(raw.vtable) };
    table.complete = invalid_moved_output;
    raw.vtable = &table;
    // SAFETY: receiver and substituted table outlive this borrowed test caller.
    let mut outputs = unsafe { ComMut::<ICompleteAbi>::__nc_from_raw_borrowed_checked(raw) }.unwrap();
    let mut choices = seeded_output(Choice::Idle);
    let mut flags = seeded_output(true);
    let failure = outputs.complete(first, second, choices.output(0, capacity), flags.output(0, capacity), false, false);
    assert_eq!(failure, Err(NC_E_INVALID_ARG));
    assert_eq!(drops.load(SeqCst), 2);
    assert!(choices.is_empty());
    assert!(flags.is_empty());
}

#[test]
fn generated_direct_buffers_and_empty_converted_buffers_need_no_allocation() {
    let capacity = 0;
    let (mut receiver, calls) = receiver();
    let ([first, second], drops) = items();
    let mut values = [std::mem::MaybeUninit::<u64>::uninit(); 3];
    let mut values_written = 0;
    let probe = Probe::start(Some(0));
    let result = receiver.direct(first, NcOutput::from_slots(0, &mut values, &mut values_written).unwrap());
    let report = probe.finish();
    assert_eq!(result.unwrap(), 42);
    assert_eq!(report.attempts, 0);
    assert_eq!(values_written, 3);
    assert_eq!(unsafe { values.map(|value| value.assume_init()) }, [9; 3]);
    assert_eq!(calls.load(SeqCst), 1);
    drop((receiver, second));
    assert_eq!(drops.load(SeqCst), 2);

    let (mut receiver, _) = self::receiver();
    let ([first, second], drops) = items();
    let mut choices = NcOutputBuffer::<Choice>::new();
    let mut flags = NcOutputBuffer::<bool>::new();
    let probe = Probe::start(Some(0));
    let result = receiver.complete(first, second, choices.output(0, capacity), flags.output(0, capacity), false, true);
    let report = probe.finish();
    assert!(result.is_ok());
    assert_eq!(report.attempts, 0);
    drop(receiver);
    assert_eq!(drops.load(SeqCst), 2);
}
