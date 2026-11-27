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
    /// Rejected owners remain callable when their token is returned.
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
    /// Empty until the implementation commits both owning inputs.
    children: [Option<ComBox<IItemAbi>>; 2],
    /// Counts actual dispatch independently of preparation and receiver queries.
    calls: Arc<AtomicUsize>,
}
/// Admitted inputs in declaration order for the two-owner method.
type Items<'call> = PendingOwners<'call, (OwnerSlot<'call, IItemAbi>, OwnerSlot<'call, IItemAbi>), (ComBox<IItemAbi>, ComBox<IItemAbi>)>;

impl IComplete for Receiver {
    /// A single commit mutates two converted outputs and stores both input owners.
    fn complete(
        &mut self,
        inputs: Items<'_>,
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
                let (first, second) = inputs.commit();
                self.children = [Some(first), Some(second)];
                Ok(Choice::Filled(Details { flags: [false, true] }))
            }
        }
    }
    /// Direct writable integers require neither staging nor output allocation.
    fn direct(&mut self, input: PendingBox<'_, IItemAbi>, mut values: NcOutputWriter<'_, u64>) -> Result<u32, NcStatus> {
        self.calls.fetch_add(1, SeqCst);
        for _ in 0..values.capacity() {
            values.push(9).unwrap();
        }
        let (first,) = input.commit();
        self.children[0] = Some(first);
        Ok(42)
    }
    /// The copied return must fit the logical limit before any owner commits.
    fn excessive(&mut self, input: PendingBox<'_, IItemAbi>) -> Result<Excessive, NcStatus> {
        self.calls.fetch_add(1, SeqCst);
        let (first,) = input.commit();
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
fn every_generated_preparation_failure_returns_both_original_owners() {
    let capacity = 2;
    // Two caller allocations per converted output; providers allocate no scratch.
    for ordinal in 1..=4 {
        let (mut receiver, calls) = receiver();
        let ([first, second], drops) = items();
        let identities = [first.as_raw().object, second.as_raw().object];
        let mut choices = seeded_output(Choice::Idle);
        let mut flags = seeded_output(true);
        let probe = Probe::start(Some(ordinal));
        let result = receiver.complete(
            first,
            second,
            choices.output(0, capacity),
            flags.output(0, if capacity > 2 { 0 } else { capacity }),
            false,
            false,
        );
        let report = probe.finish();
        let (status, first, second) = result.unwrap_err();
        assert_eq!(status, NC_E_OUT_OF_MEMORY, "allocation {ordinal}");
        assert_eq!(report.denied, 1);
        assert_eq!([first.as_raw().object, second.as_raw().object], identities);
        assert_eq!(calls.load(SeqCst), 0);
        assert_eq!(drops.load(SeqCst), 0);
        assert_eq!(first.value(), Ok(42));
        assert_eq!(second.value(), Ok(42));
        assert!(choices.is_empty());
        assert!(flags.is_empty());
        drop((first, second));
        assert_eq!(drops.load(SeqCst), 2);
    }
}

/// First and later admission rejection discard every supplied old result before owner transfer.
#[test]
fn generated_admission_rejection_discards_seeded_outputs_in_either_order() {
    for reject_first in [true, false] {
        let (mut receiver, calls) = receiver();
        let ([first, second], drops) = items();
        let identities = [first.as_raw().object, second.as_raw().object];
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
        let (status, first, second) = result.unwrap_err();
        assert_eq!(status, NC_E_OUT_OF_RANGE);
        assert_eq!([first.as_raw().object, second.as_raw().object], identities);
        assert_eq!(calls.load(SeqCst), 0);
        assert_eq!(drops.load(SeqCst), 0);
        assert!(choices.is_empty() && flags.is_empty());
        assert_eq!(first.value(), Ok(42));
        assert_eq!(second.value(), Ok(42));
        drop((first, second));
        assert_eq!(drops.load(SeqCst), 2);
    }
}

#[test]
fn generated_commit_completes_with_all_further_allocation_denied() {
    let capacity = 2;
    let (mut receiver, calls) = receiver();
    let ([first, second], drops) = items();
    let mut choices = NcOutputBuffer::<Choice>::new();
    let mut flags = NcOutputBuffer::<bool>::new();
    let probe = Probe::start(None);
    let result = receiver.complete(
        first,
        second,
        choices.output(0, capacity),
        flags.output(0, if capacity > 2 { 0 } else { capacity }),
        false,
        true,
    );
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
fn implementation_rejection_restores_owners_without_publishing_outputs() {
    let capacity = 1;
    let (mut receiver, calls) = receiver();
    let ([first, second], drops) = items();
    let identities = [first.as_raw().object, second.as_raw().object];
    let mut choices = seeded_output(Choice::Idle);
    let mut flags = seeded_output(true);
    let probe = Probe::start(None);
    let result = receiver.complete(
        first,
        second,
        choices.output(0, capacity),
        flags.output(0, if capacity > 2 { 0 } else { capacity }),
        true,
        true,
    );
    let report = probe.finish();
    let (status, first, second) = result.unwrap_err();
    assert_eq!(status, NC_E_INVALID_ARG);
    assert_eq!([first.as_raw().object, second.as_raw().object], identities);
    assert_eq!(report.denied, 0);
    assert_eq!(calls.load(SeqCst), 1);
    assert!(choices.is_empty());
    assert!(flags.is_empty());
    drop((first, second));
    assert_eq!(drops.load(SeqCst), 2);
}

#[test]
fn maximum_variant_cost_is_admitted_before_dispatch_on_both_sides() {
    let capacity = MAX_VALUE_COUNT / 5 + 1;
    // Choice::Filled costs five values: enum, record, array, and two bools.
    // The current Idle variant is cheap; the possible output determines admission.
    let count = MAX_VALUE_COUNT / 5 + 1;
    let (mut receiver, calls) = receiver();
    let ([first, second], drops) = items();
    let identities = [first.as_raw().object, second.as_raw().object];
    let mut choices = NcOutputBuffer::<Choice>::new();
    let mut flags = NcOutputBuffer::<bool>::new();
    let probe = Probe::start(Some(0));
    let result = receiver.complete(
        first,
        second,
        choices.output(0, capacity),
        flags.output(0, if capacity > 2 { 0 } else { capacity }),
        false,
        false,
    );
    let report = probe.finish();
    let (status, first, second) = result.unwrap_err();
    assert_eq!(status, NC_E_OUT_OF_RANGE);
    assert_eq!(report.attempts, 0);
    assert_eq!([first.as_raw().object, second.as_raw().object], identities);

    // Bypass the safe caller and prove the provider enforces the same contract.
    let mut wires = vec![encode_inline(&Choice::Idle).unwrap(); count];
    let mut first_raw = first.into_raw();
    let mut second_raw = second.into_raw();
    let raw = receiver.as_raw();
    let mut output = std::mem::MaybeUninit::uninit();
    let mut choices_written = 0_u64;
    let mut flags_written = 0_u64;
    let probe = Probe::start(Some(0));
    // SAFETY: owners remain in their unique transfer slots, buffers are initialized
    // and exclusively writable, and output storage has the generated wire type.
    let status = unsafe {
        ((*raw.vtable).complete)(
            raw.object,
            &mut first_raw,
            &mut second_raw,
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
    assert_eq!([first_raw.object, second_raw.object], identities);
    assert_eq!(calls.load(SeqCst), 0);
    // SAFETY: rejection left both original ownership tokens in their caller slots.
    unsafe {
        drop((
            ComBox::<IItemAbi>::from_raw_owned(first_raw).unwrap(),
            ComBox::<IItemAbi>::from_raw_owned(second_raw).unwrap(),
        ));
    }
    assert_eq!(drops.load(SeqCst), 2);
}

#[test]
fn raw_provider_count_failure_never_adopts_an_owner() {
    let (receiver, calls) = receiver();
    let ([first, second], drops) = items();
    let mut first = first.into_raw();
    let mut second = second.into_raw();
    let identities = [first.object, second.object];
    let mut choice = std::mem::MaybeUninit::<<Choice as ComValue>::AbiRepr>::uninit();
    let mut flag = std::mem::MaybeUninit::<u8>::uninit();
    let mut output = std::mem::MaybeUninit::uninit();
    let mut flags_written = 0;
    let raw = receiver.as_raw();
    let probe = Probe::start(Some(0));
    // SAFETY: all owners and wire capacity are valid; the absent count pointer
    // must be rejected before implementation entry or ownership adoption.
    let status = unsafe {
        ((*raw.vtable).complete)(
            raw.object,
            &mut first,
            &mut second,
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
    assert_eq!([first.object, second.object], identities);
    assert_eq!(calls.load(SeqCst), 0);
    // SAFETY: rejection kept both original unique tokens in their transfer slots.
    unsafe {
        drop((
            ComBox::<IItemAbi>::from_raw_owned(first).unwrap(),
            ComBox::<IItemAbi>::from_raw_owned(second).unwrap(),
        ));
    }
    assert_eq!(drops.load(SeqCst), 2);
}

#[test]
fn copied_return_bound_rejects_before_acceptance_even_if_actual_result_is_small() {
    let cost = Excessive::MAX_COST.unwrap();
    assert_eq!(std::mem::size_of::<<Excessive as ComValue>::AbiRepr>(), 100_000);
    assert_eq!(
        ValueBudget::new(MAX_VALUE_BYTES, MAX_VALUE_COUNT, MAX_VALUE_DEPTH).fixed(cost),
        Err(NC_E_OUT_OF_RANGE)
    );
    assert_eq!(ValueBudget::new(MAX_VALUE_BYTES, MAX_VALUE_COUNT + 1, MAX_VALUE_DEPTH).fixed(cost), Ok(()));
    let (mut receiver, calls) = receiver();
    let ([first, second], drops) = items();
    let identity = first.as_raw().object;
    let probe = Probe::start(Some(0));
    let result = receiver.excessive(first);
    let report = probe.finish();
    let (status, first) = result.unwrap_err();
    assert_eq!(status, NC_E_OUT_OF_RANGE);
    assert_eq!(report.attempts, 0);
    assert_eq!(first.as_raw().object, identity);
    let mut slot = first.into_raw();
    let raw = receiver.as_raw();
    let mut output = std::mem::MaybeUninit::uninit();
    let probe = Probe::start(Some(0));
    // SAFETY: the original token occupies one unique live slot. The generated
    // output pointer is aligned and addresses separate writable storage.
    let status = unsafe { ((*raw.vtable).excessive)(raw.object, &mut slot, output.as_mut_ptr()) };
    let report = probe.finish();
    assert_eq!(status, NC_E_OUT_OF_RANGE);
    assert_eq!(slot.object, identity);
    assert_eq!(report.attempts, 0);
    assert_eq!(calls.load(SeqCst), 0);
    // SAFETY: rejection left the original owner unconsumed in its caller slot.
    let first = unsafe { ComBox::<IItemAbi>::from_raw_owned(slot) }.unwrap();
    drop((first, second));
    assert_eq!(drops.load(SeqCst), 2);
}

/// A foreign provider can violate content validity even after resource admission.
/// This test consumes both owners correctly, then writes an invalid raw bool byte.
unsafe extern "C" fn invalid_committed_output(
    _this: *mut std::ffi::c_void,
    first: *mut ComRaw<IItemAbi>,
    second: *mut ComRaw<IItemAbi>,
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
    // SAFETY: the fixture supplies unique live tokens in distinct writable slots.
    // Clearing each slot implements successful consumption; releasing the adopted
    // owner is this deliberately adversarial provider's chosen implementation.
    unsafe {
        drop(ComBox::<IItemAbi>::from_raw_owned(std::mem::replace(&mut *first, ComRaw::null())).unwrap());
        drop(ComBox::<IItemAbi>::from_raw_owned(std::mem::replace(&mut *second, ComRaw::null())).unwrap());
        *choices = encode_inline(&Choice::Filled(Details { flags: [true; 2] })).unwrap();
        *flags = 7;
        *choices_written = 1;
        *flags_written = 1;
        *result = encode_inline(&Choice::Idle).unwrap();
    }
    NC_OK
}

#[test]
fn invalid_committed_output_is_a_contract_violation_not_an_owner_rejection() {
    let capacity = 1;
    let (receiver, _) = receiver();
    let ([first, second], drops) = items();
    let mut raw = receiver.as_raw();
    // SAFETY: vtable entries are copyable static metadata and C function pointers.
    let mut table = unsafe { std::ptr::read(raw.vtable) };
    table.complete = invalid_committed_output;
    raw.vtable = &table;
    // SAFETY: receiver and substituted table outlive this borrowed test caller.
    let mut outputs = unsafe { ComMut::<ICompleteAbi>::__nc_from_raw_borrowed_checked(raw) }.unwrap();
    let mut choices = seeded_output(Choice::Idle);
    let mut flags = seeded_output(true);
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        outputs.complete(
            first,
            second,
            choices.output(0, capacity),
            flags.output(0, if capacity > 2 { 0 } else { capacity }),
            false,
            false,
        )
    }));
    assert!(failure.is_err(), "a consumed owner cannot be reconstructed on invalid successful output");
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
    let result = receiver.complete(
        first,
        second,
        choices.output(0, capacity),
        flags.output(0, if capacity > 2 { 0 } else { capacity }),
        false,
        true,
    );
    let report = probe.finish();
    assert!(result.is_ok());
    assert_eq!(report.attempts, 0);
    drop(receiver);
    assert_eq!(drops.load(SeqCst), 2);
}
