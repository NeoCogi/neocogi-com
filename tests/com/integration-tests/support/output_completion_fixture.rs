//! Shared real-ABI regressions, compiled against independently generated IDL declarations.
use super::*;
use neocogi_com_sdk::ComOption;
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
    #[com_persist(skip)]
    drops: Arc<AtomicUsize>,
}
impl IItem for Item {
    fn value(&self) -> u32 {
        42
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
    #[com_persist(skip)]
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
    ) -> neocogi_com_sdk::ComResult<Choice, NcStatus> {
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
            true => neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG),
            false => {
                self.children = [Some(first), Some(second)];
                neocogi_com_sdk::ComResult::Ok(Choice::Filled(Details { flags: [false, true] }))
            }
        }
    }
    /// Direct writable integers require neither staging nor output allocation.
    fn direct(&mut self, first: ComBox<IItemAbi>, mut values: NcOutputWriter<'_, u64>) -> neocogi_com_sdk::ComResult<u32, NcStatus> {
        neocogi_com_sdk::ComResult::from_fn(|| {
            self.calls.fetch_add(1, SeqCst);
            if values.offset() == 1 {
                values.push(33)?;
                return Err(NC_E_CLOSED);
            }
            for _ in 0..values.capacity() {
                values.push(9)?;
            }
            self.children[0] = Some(first);
            Ok(42)
        })
    }
    /// Returns a value that exceeds the logical output limit after storing the input.
    fn excessive(&mut self, first: ComBox<IItemAbi>) -> neocogi_com_sdk::ComResult<Excessive, NcStatus> {
        self.calls.fetch_add(1, SeqCst);
        self.children[0] = Some(first);
        neocogi_com_sdk::ComResult::Ok(excessive_payload())
    }

    /// Stores the moved input and transfers the previous owner after writing short prefixes.
    fn exchange_with_outputs(
        &mut self,
        item: ComBox<IItemAbi>,
        mut words: NcOutputWriter<'_, u64>,
        mut flags: NcOutputWriter<'_, bool>,
    ) -> neocogi_com_sdk::ComResult<ComBox<IItemAbi>, NcStatus> {
        neocogi_com_sdk::ComResult::from_fn(|| {
            self.calls.fetch_add(1, SeqCst);
            words.push(37)?;
            flags.push(true)?;
            self.children[0].replace(item).ok_or(NC_E_INVALID_ARG)
        })
    }

    fn visit_input<R>(
        &self,
        item: ComBox<IItemAbi>,
        flags: NcCopyFromBufferOffset<'_, ComOption<()>>,
        callback: impl for<'borrow> FnOnce(neocogi_com_sdk::ComResult<neocogi_com_sdk::ComOption<ComRef<'borrow, IItemAbi>>, NcStatus>) -> R,
    ) -> R {
        self.calls.fetch_add(1, SeqCst);
        let present = matches!(flags.as_slice().first(), Some(ComOption::Some(())));
        callback(neocogi_com_sdk::ComResult::Ok(present.then(|| item.as_com_ref()).into()))
    }
}

/// Constructs an implementation plus observations before enabling allocation injection.
fn receiver() -> (ComBox<ICompleteAbi>, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let owner = ComBox::new(Receiver {
        children: [None, None],
        calls: calls.clone(),
    });
    (owner, calls)
}
/// Constructs two independently identifiable owners sharing only a drop counter.
fn items() -> ([ComBox<IItemAbi>; 2], Arc<AtomicUsize>) {
    let drops = Arc::new(AtomicUsize::new(0));
    let make = || ComBox::new(Item { drops: drops.clone() });
    ([make(), make()], drops)
}

/// A delivered error discards the count even if the implementation wrote numeric storage.
#[test]
fn delivered_error_discards_prefix_and_initializes_result() {
    let (mut receiver, calls) = receiver();
    let ([first, spare], drops) = items();
    let raw = receiver.as_com_mut().as_raw();
    let mut word = 0;
    let mut written = 99;
    let mut result = neocogi_com_sdk::NcMethodResult::ok(17);
    // SAFETY: this provides a live exclusive receiver, transfers the boxed argument
    // once, and supplies separate writable wire, count and result storage.
    let status = unsafe { ((*raw.vtable).direct)(raw.object, first, 1, 1, &mut word, &mut written, &mut result) };
    assert_eq!((status, word, written), (NC_OK, 33, 0));
    // SAFETY: native success initialized this tagged result.
    assert_eq!(unsafe { result.take() }, Err(NC_E_CLOSED));
    assert_eq!(calls.load(SeqCst), 1);
    assert_eq!(drops.load(SeqCst), 1);
    drop(spare);
}

/// Caller-side encoding failure drops the undispatched owner before the visit.
#[test]
fn scoped_preparation_failure_settles_the_moved_owner_locally() {
    let (receiver, calls) = receiver();
    let ([first, second], drops) = items();
    let visits = AtomicUsize::new(0);
    let visit = |borrow: neocogi_com_sdk::ComOption<ComRef<'_, IItemAbi>>| {
        visits.fetch_add(1, SeqCst);
        Option::<ComRef<'_, IItemAbi>>::from(borrow).unwrap().value()
    };
    // The ABI represents unit with a byte, so this input requires conversion.
    let flags = NcCopyFromBufferOffset::new(0, &[ComOption::Some(())]);
    let probe = Probe::start(Some(0));
    let failed = ICompleteAbi::with_visit_input(receiver.as_com_ref(), first, flags, visit);
    assert!(probe.finish().attempts > 0);
    assert_eq!(failed, neocogi_com_sdk::ComResult::Err(neocogi_com_sdk::NC_E_OUT_OF_MEMORY));
    assert_eq!(calls.load(SeqCst), 0);
    assert_eq!(visits.load(SeqCst), 0);
    assert_eq!(drops.load(SeqCst), 1);
    assert_eq!(
        ICompleteAbi::with_visit_input(receiver.as_com_ref(), second, flags, visit),
        neocogi_com_sdk::ComResult::Ok(42)
    );
    assert_eq!(calls.load(SeqCst), 1);
    assert_eq!(visits.load(SeqCst), 1);
    assert_eq!(drops.load(SeqCst), 2);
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
        prepared.convert_output().unwrap().publish();
    }
    buffer
}

#[test]
fn generated_preparation_failures_drop_both_owners() {
    let capacity = 2;
    // Two caller allocations per converted output; implementations allocate no scratch.
    for ordinal in 1..=4 {
        let (mut receiver, calls) = receiver();
        let ([first, second], drops) = items();
        let mut choices = seeded_output(Choice::Idle);
        let mut flags = seeded_output(true);
        let probe = Probe::start(Some(ordinal));
        let result = receiver.complete(first, second, choices.output(0, capacity), flags.output(0, capacity), false, false);
        let report = probe.finish();
        let status = result.into_result().unwrap_err();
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
        let status = result.into_result().unwrap_err();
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
    assert_eq!(result.into_result().unwrap(), Choice::Filled(Details { flags: [false, true] }));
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
    let status = result.into_result().unwrap_err();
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
    let status = result.into_result().unwrap_err();
    assert_eq!(status, NC_E_OUT_OF_RANGE);
    assert_eq!(report.attempts, 0);

    assert_eq!(drops.load(SeqCst), 2);
    assert_eq!(calls.load(SeqCst), 0);

    // Bypass the safe caller and prove the implementation enforces the same contract.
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
            first,
            second,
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
fn excessive_copied_result_fails_after_implementation_retains_owner() {
    let (mut receiver, calls) = receiver();
    let ([first, second], drops) = items();
    let probe = Probe::start(Some(0));
    let result = receiver.excessive(first);
    let report = probe.finish();
    assert_eq!(result.into_result().unwrap_err(), NC_E_OUT_OF_RANGE);
    assert_eq!(report.attempts, 0);
    assert_eq!(calls.load(SeqCst), 1);
    assert_eq!(drops.load(SeqCst), 0);
    drop((receiver, second));
    assert_eq!(drops.load(SeqCst), 2);
}

/// A foreign implementation can violate content validity even after resource admission.
/// This test consumes both owners correctly, then writes an invalid raw bool byte.
unsafe extern "C" fn invalid_moved_output(
    _this: *mut std::ffi::c_void,
    first: ComBox<IItemAbi>,
    second: ComBox<IItemAbi>,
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
    result: *mut neocogi_com_sdk::NcMethodResult<<Choice as ComValue>::AbiRepr>,
) -> NcStatus {
    assert_eq!((choices_len, flags_len), (1, 1));
    // SAFETY: the fixture transfers independent boxed owners. Output buffers
    // have distinct initialized writable capacity for one element each.
    unsafe {
        drop(first);
        drop(second);
        *choices = encode_inline(&Choice::Filled(Details { flags: [true; 2] })).unwrap();
        *flags = 7;
        *choices_written = 1;
        *flags_written = 1;
        result.write(neocogi_com_sdk::NcMethodResult::ok(encode_inline(&Choice::Idle).unwrap()));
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
    let mut outputs = unsafe { ComMut::<ICompleteAbi>::try_from_raw(raw) }.unwrap();
    let mut choices = seeded_output(Choice::Idle);
    let mut flags = seeded_output(true);
    let failure = outputs.complete(first, second, choices.output(0, capacity), flags.output(0, capacity), false, false);
    assert_eq!(failure, neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
    assert_eq!(drops.load(SeqCst), 2);
    assert!(choices.is_empty());
    assert!(flags.is_empty());
}

/// Preserves the real thunk's boxed transfer and numeric prefix while corrupting
/// the initialized flag and, when selected, the return's interface identity.
unsafe extern "C" fn invalid_exchange_output<const INVALID_IDENTITY: bool>(
    this: *mut std::ffi::c_void,
    item: ComBox<IItemAbi>,
    words_offset: u64,
    words_capacity: u64,
    words: *mut u64,
    words_written: *mut u64,
    flags_offset: u64,
    flags_capacity: u64,
    flags: *mut u8,
    flags_written: *mut u64,
    result: *mut neocogi_com_sdk::NcMethodResult<ComBox<IItemAbi>>,
) -> NcStatus {
    let mut returned = core::mem::MaybeUninit::<neocogi_com_sdk::NcMethodResult<ComBox<IItemAbi>>>::uninit();
    // SAFETY: the fixture dispatches with the real receiver, moved owner and
    // distinct caller-prepared storage expected by this exact thunk.
    let status = unsafe {
        (ICompleteVtblFor::<Receiver>::VTABLE.exchange_with_outputs)(
            this,
            item,
            words_offset,
            words_capacity,
            words,
            words_written,
            flags_offset,
            flags_capacity,
            flags,
            flags_written,
            returned.as_mut_ptr(),
        )
    };
    if status == NC_OK {
        // SAFETY: successful dispatch initializes both reported prefixes and
        // transfers a genuine box through the result slot. The replacement
        // table has a readable common prefix and only serves identity rejection.
        // The original object word still carries the declared boxed cleanup.
        unsafe {
            assert_eq!((words_capacity, *words_written), (2, 1));
            assert_eq!((flags_capacity, *flags_written), (2, 1));
            flags.write(7);
        }
        // SAFETY: Native success initialized the complete boxed owner.
        let mut owner = unsafe { returned.assume_init().take() }.unwrap();
        if INVALID_IDENTITY {
            let mut proposed = owner.into_raw();
            proposed.vtable = core::ptr::from_ref(&lifetime::IUNKNOWN_VTABLE).cast();
            // SAFETY: The raw proposal transfers its original sole genuine credit.
            owner = match unsafe { ComBox::try_from_raw(proposed) } {
                Ok(owner) => owner,
                Err(status) => return status,
            };
        }
        unsafe { result.write(neocogi_com_sdk::NcMethodResult::ok(owner)) };
    }
    status
}

/// Result rejection takes precedence over buffer rejection. Both failures
/// settle the returned box and leave the separate input owned by the receiver.
#[test]
fn boxed_return_drops_on_late_output_error() {
    enum ExchangeCase {
        Valid,
        InvalidFlag,
        InvalidIdentityAndFlag,
    }

    for case in [ExchangeCase::Valid, ExchangeCase::InvalidFlag, ExchangeCase::InvalidIdentityAndFlag] {
        let return_drops = Arc::new(AtomicUsize::new(0));
        let input_drops = Arc::new(AtomicUsize::new(0));
        let old = ComBox::<IItemAbi>::new(Item { drops: return_drops.clone() });
        let old_object = old.as_raw().object;
        let input = ComBox::new(Item { drops: input_drops.clone() });
        let calls = Arc::new(AtomicUsize::new(0));
        let mut receiver = ComBox::<ICompleteAbi>::new(Receiver {
            children: [Some(old), None],
            calls: calls.clone(),
        });
        let mut words = [std::mem::MaybeUninit::new(19_u64), std::mem::MaybeUninit::uninit()];
        let mut written = 1;
        let mut flags = seeded_output(false);
        let word_output = NcOutput::from_slots(0, &mut words, &mut written).unwrap();
        let flag_output = flags.output(0, 2);
        let mut table = ICompleteVtblFor::<Receiver>::VTABLE;
        let expected_error = match case {
            ExchangeCase::Valid => None,
            ExchangeCase::InvalidFlag => {
                table.exchange_with_outputs = invalid_exchange_output::<false>;
                Some(NC_E_INVALID_ARG)
            }
            ExchangeCase::InvalidIdentityAndFlag => {
                table.exchange_with_outputs = invalid_exchange_output::<true>;
                Some(NC_E_NOINTERFACE)
            }
        };
        let mut raw = receiver.as_com_mut().as_raw();
        raw.vtable = &table;
        // SAFETY: the receiver and exact replacement table remain live through
        // this exclusive call. Only the two selected result validation cases
        // change the return data produced by the genuine method thunk.
        let mut caller = unsafe { ComMut::<ICompleteAbi>::try_from_raw(raw) }.unwrap();
        let result = caller.exchange_with_outputs(input, word_output, flag_output);

        assert_eq!(calls.load(SeqCst), 1);
        if let Some(status) = expected_error {
            assert_eq!(result.into_result().unwrap_err(), status);
            assert_eq!(written, 0);
            assert!(flags.is_empty());
        } else {
            let returned = result.into_result().unwrap();
            assert_eq!(returned.as_raw().object, old_object);
            assert_eq!(returned.value(), 42);
            assert_eq!(written, 1);
            // SAFETY: the checked stack count publishes the first slot on success.
            assert_eq!(unsafe { words[0].assume_init() }, 37);
            assert_eq!(flags.as_slice(), &[true]);
            assert_eq!(return_drops.load(SeqCst), 0);
            drop(returned);
        }
        assert_eq!(return_drops.load(SeqCst), 1);
        assert_eq!(input_drops.load(SeqCst), 0);
        drop(receiver);
        assert_eq!(input_drops.load(SeqCst), 1);
    }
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
    assert_eq!(result.into_result().unwrap(), 42);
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
    assert!(result.into_result().is_ok());
    assert_eq!(report.attempts, 0);
    drop(receiver);
    assert_eq!(drops.load(SeqCst), 2);
}
