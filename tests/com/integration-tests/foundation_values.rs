//! Shared resource accounting and admitted output exercise real generated calls.
#![recursion_limit = "512"]
#[allow(unused_imports, unused_macros)]
mod test_contracts {
    include!(concat!(env!("OUT_DIR"), "/test_contracts.rs"));
}
use neocogi_com_sdk::*;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
#[path = "support/allocation_probe.rs"]
mod allocation_probe;

extern crate self as fixture_foundation_values;
test_contracts::foundation_values!();

#[com_object(IReceiver)]
/// Entry counting distinguishes producer rejection from implementation acquisition.
struct Receiver {
    /// Shared observation only; the receiver records only its invocation count.
    #[com_persist(skip)]
    entries: Arc<AtomicUsize>,
}
impl IReceiver for Receiver {
    fn consume(
        &self,
        item: ComBox<IItemAbi>,
        input: NcCopyFromBufferOffset<'_, ComOption<()>>,
        mut flags: NcOutputWriter<'_, bool>,
    ) -> ComResult<u32, NcStatus> {
        self.entries.fetch_add(1, Ordering::SeqCst);
        allocation_probe::deny_remaining();
        ComResult::from_fn(|| {
            flags.push(true)?;
            Ok(item.value() + input.len() as u32)
        })
    }

    fn retain(&self, value: NcValueRef<'_, Payload>) -> ComResult<u32, NcStatus> {
        ComResult::from_fn(|| {
            self.entries.fetch_add(1, Ordering::SeqCst);
            let owned = value.to_owned()?;
            Ok(owned.batches.iter().map(Vec::len).sum::<usize>() as u32)
        })
    }
}

/// Every sibling permutation must consume exactly the same selected nodes.
#[test]
fn shared_nested_sequences_charge_actual_count_and_depth() {
    for value in [
        vec![vec![neocogi_com_sdk::ComOption::None; 2], vec![neocogi_com_sdk::ComOption::Some(7); 3]],
        vec![vec![neocogi_com_sdk::ComOption::Some(7); 3], vec![neocogi_com_sdk::ComOption::None; 2]],
    ] {
        // Outer Vec + two Vecs + five options + three payloads = eleven.
        let (wire, _storage) = value.encode_value(&mut ValueBudget::new(MAX_VALUE_BYTES, 11, 4)).unwrap();
        // SAFETY: checked producer and retained source/storage own every wire region.
        let decoded = unsafe { Vec::<Vec<neocogi_com_sdk::ComOption<u8>>>::decode_value(&wire, &mut ValueBudget::new(MAX_VALUE_BYTES, 11, 4)) }.unwrap();
        assert_eq!(decoded, value);
        for (count, depth) in [(10, 4), (11, 3)] {
            assert!(matches!(
                value.encode_value(&mut ValueBudget::new(MAX_VALUE_BYTES, count, depth)),
                Err(NC_E_OUT_OF_RANGE)
            ));
            // SAFETY: only resource bounds change; the same valid backing stays live.
            assert!(matches!(
                unsafe { Vec::<Vec<neocogi_com_sdk::ComOption<u8>>>::decode_value(&wire, &mut ValueBudget::new(MAX_VALUE_BYTES, count, depth)) },
                Err(NC_E_OUT_OF_RANGE)
            ));
        }
    }
}

/// Selected record fields and later dynamic fields share one ledger as well.
#[test]
fn mixed_record_and_sequence_permutations_retain_exact_boundaries() {
    for batches in [
        vec![vec![MaybeBytes::None, MaybeBytes::None], vec![MaybeBytes::Some([7; 6]); 3]],
        vec![vec![MaybeBytes::Some([7; 6]); 3], vec![MaybeBytes::None, MaybeBytes::None]],
    ] {
        let value = Payload { batches };
        let (wire, _storage) = value.encode_value(&mut ValueBudget::new(MAX_VALUE_BYTES, 30, 6)).unwrap();
        // SAFETY: the concrete producer/guard retain all active option payloads.
        let decoded = unsafe { Payload::decode_value(&wire, &mut ValueBudget::new(MAX_VALUE_BYTES, 30, 6)) }.unwrap();
        assert_eq!(decoded.batches, value.batches);
        assert!(matches!(
            value.encode_value(&mut ValueBudget::new(MAX_VALUE_BYTES, 29, 6)),
            Err(NC_E_OUT_OF_RANGE)
        ));
    }
}

/// The two explicit acquisition APIs use the same shared traversal rules.
#[test]
fn typed_dynamic_views_accept_caller_selected_limits() {
    let value = Payload {
        batches: vec![vec![MaybeBytes::None, MaybeBytes::Some([4; 6])]],
    };
    // Record, two Vecs, None, Some, one array and six bytes.
    let mut encoding = ValueBudget::new(MAX_VALUE_BYTES, 12, 6);
    let view = NcValueRef::new_with_budget(&value, &mut encoding).unwrap();
    assert!(matches!(NcValueRef::new_with_budget(&value, &mut encoding), Err(NC_E_OUT_OF_RANGE)));
    let mut decoding = ValueBudget::new(MAX_VALUE_BYTES, 12, 6);
    assert_eq!(view.to_owned_with_budget(&mut decoding).unwrap().batches, value.batches);
    assert!(matches!(view.to_owned_with_budget(&mut decoding), Err(NC_E_OUT_OF_RANGE)));
    assert_eq!(view.to_owned().unwrap().batches, value.batches);
}

/// The default-limit example crosses wrapper, thunk and explicit owned acquisition.
#[test]
fn generated_calls_accept_fitting_values_in_both_sibling_orders() {
    // The interpreter exercises the same sibling-order and acquisition paths.
    let batch_len = if cfg!(miri) { 3 } else { 100_000 };
    let expected = ComResult::Ok((batch_len * 2) as u32);
    let entries = Arc::new(AtomicUsize::new(0));
    let receiver = ::neocogi_com_sdk::ComArc::<IReceiverAbi>::new(Receiver { entries: entries.clone() });
    for reverse in [false, true] {
        let mut value = Payload {
            batches: vec![vec![MaybeBytes::None; batch_len], vec![MaybeBytes::Some([7; 6]); batch_len]],
        };
        if reverse {
            value.batches.reverse();
        }
        assert_eq!(receiver.retain(NcValueRef::new(&value).unwrap()), expected);
        let (wire, _storage) = value.encode_value(&mut ValueBudget::new(MAX_VALUE_BYTES, 9 * batch_len + 4, 6)).unwrap();
        // SAFETY: independently initialized raw input shares the retained producer backing.
        assert_eq!(receiver.retain(unsafe { NcValueRef::from_raw(&wire) }.unwrap()), expected);
    }
    assert_eq!(entries.load(Ordering::SeqCst), 4);
}

/// Identity Vec producers need no wire allocation; retention still acquires ownership.
#[test]
fn identity_vec_borrows_its_source_without_allocating() {
    let source = vec![13_u32; if cfg!(miri) { 7 } else { 65_536 }];
    let probe = allocation_probe::Probe::start(Some(0));
    let guard = NcValueRef::new(&source);
    let report = probe.finish();
    let guard = guard.unwrap();
    assert_eq!(report.attempts, 0);
    assert_eq!(report.denied, 0);
    let (wire, _storage) = source.encode_value(&mut ValueBudget::default()).unwrap();
    assert_eq!(wire.pointer, source.as_ptr());
    let owned = guard.to_owned().unwrap();
    assert_eq!(owned, source);
    assert_ne!(owned.as_ptr(), source.as_ptr());
    let empty: Vec<u32> = Vec::new();
    assert!(NcValueRef::new(&empty).unwrap().to_owned().unwrap().is_empty());
    // Direct storage does not bypass the enclosing value-tree limits.
    assert!(matches!(
        source.encode_value(&mut ValueBudget::new(MAX_VALUE_BYTES, source.len(), 2)),
        Err(NC_E_OUT_OF_RANGE)
    ));
}

/// Restricted native values still receive converted backing and content validation.
#[test]
fn restricted_vec_retains_conversion_and_rejects_bad_wire_bits() {
    let source = vec![true, false];
    let (wire, _storage) = source.encode_value(&mut ValueBudget::default()).unwrap();
    assert_ne!(wire.pointer, source.as_ptr().cast::<u8>());
    let malformed = [1_u8, 2];
    let wire = ValueSlice { pointer: malformed.as_ptr(), len: 2 };
    // SAFETY: both initialized raw bytes are readable; the second is an invalid bool.
    assert!(matches!(
        unsafe { Vec::<bool>::decode_value(&wire, &mut ValueBudget::default()) },
        Err(NC_E_INVALID_ARG)
    ));
}

/// Eight single-element arrays add eight logical levels without growing storage.
type Array8<T> = [[[[[[[[T; 1]; 1]; 1]; 1]; 1]; 1]; 1]; 1];
/// A one-byte identity value with depth 65 exceeds the default traversal allowance.
type Deep = Array8<Array8<Array8<Array8<Array8<Array8<Array8<Array8<u8>>>>>>>>;
/// Constructs eight array levels in ordinary initialized Rust storage.
fn array8<T>(value: T) -> Array8<T> {
    [[[[[[[[value]]]]]]]]
}
/// Constructs the deep identity value without an enormous array or stack allocation.
fn deep() -> Deep {
    array8(array8(array8(array8(array8(array8(array8(array8(7))))))))
}

#[com_object(interfaces(IItem), ownership = exclusive)]
/// Exclusive transfer fixture observed independently of its box.
struct Item {
    /// Counts concrete value destruction even after the owner is consumed.
    #[com_persist(skip)]
    drops: Arc<AtomicUsize>,
}
impl IItem for Item {
    fn value(&self) -> u32 {
        73
    }
}
impl Drop for Item {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}

/// Count native entries independently of the application body. Caller
/// reservation failure occurs before transfer, provider failure after it.
#[test]
fn converted_input_reservation_failure_settles_exactly_one_owner() {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    static PUBLISHED: AtomicUsize = AtomicUsize::new(99);
    /// Preserve a nonzero sentinel until the generated thunk clears it. The
    /// output argument follows the readable input whose conversion can fail.
    unsafe extern "C" fn observe(
        object: *mut core::ffi::c_void,
        owner: ComBox<IItemAbi>,
        offset: u64,
        count: u64,
        input: *const <ComOption<()> as ComValue>::AbiRepr,
        start: u64,
        capacity: u64,
        flags: *mut u8,
        written: *mut u64,
        result: *mut ValueResult<u32, NcStatus>,
    ) {
        CALLS.fetch_add(1, Ordering::SeqCst);
        // SAFETY: forward the live object's generated slot with the same
        // arguments. The distinct count is writable before and after this call.
        unsafe {
            written.write(99);
            (IReceiverVtblFor::<Receiver>::VTABLE.consume)(object, owner, offset, count, input, start, capacity, flags, written, result);
            PUBLISHED.store(*written as usize, Ordering::SeqCst);
        }
    }
    static TABLE: IReceiverVTable = IReceiverVTable {
        consume: observe,
        ..IReceiverVtblFor::<Receiver>::VTABLE
    };
    let entries = Arc::new(AtomicUsize::new(0));
    let receiver = ComArc::<IReceiverAbi>::new(Receiver { entries: entries.clone() });
    let raw = ComRaw {
        object: receiver.as_raw().object,
        vtable: &TABLE,
    };
    // SAFETY: receiver owns the object throughout the borrow. The observing
    // table preserves the exact generated interface and transfer contract.
    let caller = unsafe { ComRef::<IReceiverAbi>::try_from_raw(raw) }.unwrap();
    let input = [ComOption::Some(())];
    for (denied, expected_calls, expected_entries, expected_count) in [(Some(1), 0, 0, 99), (Some(2), 1, 0, 0), (None, 2, 1, 1)] {
        let drops = Arc::new(AtomicUsize::new(0));
        let owner = ComBox::<IItemAbi>::new(Item { drops: drops.clone() });
        let mut slots = [core::mem::MaybeUninit::uninit()];
        let mut written = 99;
        let flags = NcOutput::from_slots(0, &mut slots, &mut written).unwrap();
        let probe = allocation_probe::Probe::start(denied);
        let result = caller.consume(owner, input.as_slice().into(), flags);
        let report = probe.finish();
        assert_eq!(report.attempts, denied.unwrap_or(2));
        assert_eq!(report.denied, usize::from(denied.is_some()));
        assert_eq!(
            result,
            if denied.is_some() {
                ComResult::Err(NC_E_OUT_OF_MEMORY)
            } else {
                ComResult::Ok(74)
            }
        );
        assert_eq!(CALLS.load(Ordering::SeqCst), expected_calls);
        assert_eq!(entries.load(Ordering::SeqCst), expected_entries);
        assert_eq!(PUBLISHED.load(Ordering::SeqCst), expected_count);
        assert_eq!(written, expected_entries);
        assert_eq!(drops.load(Ordering::SeqCst), 1);
    }
}

#[com_object(IOutput)]
/// Stateless implementation deliberately uses individual writes on the consuming path.
struct Output;
impl IOutput for Output {
    fn units(&self, mut output: NcOutputWriter<'_, ComOption<()>>) {
        let values = [ComOption::Some(()), ComOption::None];
        output.extend_from_slice(&values[..output.capacity().min(values.len())]).unwrap();
    }

    fn mirror(&self, input: NcValueRef<'_, DeepRecord>) -> DeepRecord {
        input.to_owned().unwrap()
    }
    fn ordinary(&self, bulk: bool, mut output: NcOutputWriter<'_, Deep>) -> ComResult<(), NcStatus> {
        match bulk {
            true => output.extend_from_slice(&[deep()]).into(),
            false => output.push(deep()).into(),
        }
    }
    fn consuming(&self, owner: ComBox<IItemAbi>, mut output: NcOutputWriter<'_, Deep>) -> ComResult<ComBox<IItemAbi>, NcStatus> {
        ComResult::from_fn(|| {
            output.push(deep())?;
            Ok(owner)
        })
    }
}

/// Safe generated calls and raw implementation admission agree, with stack-only output.
#[test]
fn admitted_identity_push_and_bulk_complete_through_generated_calls() {
    const { assert!(Deep::BORROW_ABI_REPR) };
    assert_eq!(check_buffer_output::<Deep>(1), Ok(()));
    let implementation = ::neocogi_com_sdk::ComArc::<IOutputAbi>::new(Output);
    for bulk in [false, true] {
        let mut slots = [core::mem::MaybeUninit::<Deep>::uninit(); 1];
        let mut count = 0;
        implementation
            .ordinary(bulk, NcOutput::from_slots(0, &mut slots, &mut count).unwrap())
            .into_result()
            .unwrap();
        assert_eq!(count, 1);
        // SAFETY: successful generated publication initialized precisely one element.
        assert_eq!(unsafe { slots[0].assume_init() }, deep());
    }
    let owner = ComBox::<IItemAbi>::new(Item { drops: Arc::default() });
    let identity = owner.as_raw().object;
    let mut output = NcOutputBuffer::new();
    let owner = implementation.consuming(owner, output.output(0, 1)).into_result().unwrap();
    assert_eq!(owner.as_raw().object, identity);
    assert_eq!(owner.value(), 73);
    assert_eq!(output.as_slice(), &[deep()]);
    let mut raw_output = core::mem::MaybeUninit::<<Deep as ComValue>::AbiRepr>::uninit();
    let mut written = 99;
    let raw = implementation.as_raw();
    let mut unit = core::mem::MaybeUninit::uninit();
    // SAFETY: a live receiver, one aligned writable wire slot, and separate count.
    unsafe { ((*raw.vtable).ordinary)(raw.object, 0, 0, 1, raw_output.as_mut_ptr(), &mut written, unit.as_mut_ptr()) };
    // SAFETY: normal return initialized the tagged unit result.
    assert_eq!(unsafe { unit.assume_init().take() }, Ok(0));
    assert_eq!(written, 1);
    let wire = encode_inline(&deep()).unwrap();
    // SAFETY: the checked encoder initialized the entire array.
    assert_eq!(unsafe { decode_inline::<Deep>(&wire) }, Ok(deep()));
    assert!(matches!(deep().encode_value(&mut ValueBudget::new(0, 65, 64)), Err(NC_E_OUT_OF_RANGE)));
}

/// Consumes a live input, then rejects a raw absent boxed result before publication.
unsafe extern "C" fn absent_moved_result(
    _this: *mut core::ffi::c_void,
    input: ComBox<IItemAbi>,
    _offset: u64,
    _capacity: u64,
    _output: *mut <Deep as ComValue>::AbiRepr,
    written: *mut u64,
    result: *mut ValueResult<ComBox<IItemAbi>, NcStatus>,
) {
    // SAFETY: the generated caller supplies distinct writable addresses and
    // one genuine boxed token. This fixture publishes an empty output buffer.
    unsafe {
        drop(input);
        written.write(0);
    }
    // SAFETY: null is a checked absence and the caller supplied a fresh slot.
    unsafe {
        result.write(match ComBox::try_from_raw(ComRaw::null()) {
            Ok(owner) => ValueResult::ok(owner),
            Err(status) => ValueResult::err(status),
        });
    }
}

#[test]
fn absent_required_result_returns_status_after_input_move() {
    let implementation = ::neocogi_com_sdk::ComArc::<IOutputAbi>::new(Output);
    let mut raw = implementation.as_raw();
    // SAFETY: the live implementation supplies initialized, read-only vtable fields.
    let mut table = unsafe { core::ptr::read(raw.vtable) };
    table.consuming = absent_moved_result;
    raw.vtable = &table;
    // SAFETY: the receiver and copied exact table outlive the call. The test
    // slot consumes the real input and writes all promised output storage.
    let caller = unsafe { ComRef::<IOutputAbi>::try_from_raw(raw) }.unwrap();
    let drops = Arc::new(AtomicUsize::new(0));
    let owner = ComBox::<IItemAbi>::new(Item { drops: drops.clone() });
    let mut output = NcOutputBuffer::new();
    assert!(matches!(caller.consuming(owner, output.output(0, 0)), ComResult::Err(NC_E_POINTER)));
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

#[com_object(IOutput)]
/// Forwards the owner and pre-admitted buffer storage to another implementation.
struct ForwardOutput {
    target: ComArc<IOutputAbi>,
}

impl IOutput for ForwardOutput {
    fn units(&self, output: NcOutputWriter<'_, ComOption<()>>) {
        self.target.units(output.forward().unwrap().prepare().unwrap());
    }

    fn mirror(&self, input: NcValueRef<'_, DeepRecord>) -> DeepRecord {
        self.target.mirror(input)
    }
    fn ordinary(&self, bulk: bool, output: NcOutputWriter<'_, Deep>) -> ComResult<(), NcStatus> {
        ComResult::from_fn(|| self.target.ordinary(bulk, output.forward()?).into_result())
    }

    fn consuming(&self, owner: ComBox<IItemAbi>, output: NcOutputWriter<'_, Deep>) -> ComResult<ComBox<IItemAbi>, NcStatus> {
        ComResult::from_fn(|| self.target.consuming(owner, output.forward()?).into_result())
    }
}

/// A prepared plain output can be forwarded through another plain call.
/// Both allocations precede dispatch, including when the writer returns short.
#[test]
fn prepared_converted_output_needs_no_allocation_during_plain_calls() {
    let target = ComArc::<IOutputAbi>::new(Output);
    let outer = ComArc::<IOutputAbi>::new(ForwardOutput { target });
    for ordinal in 1..=2 {
        let mut buffer = NcOutputBuffer::<ComOption<()>>::new();
        let probe = allocation_probe::Probe::start(Some(ordinal));
        let failed = buffer.output(0, 3).prepare().err();
        let report = probe.finish();
        assert_eq!((report.attempts, report.denied), (ordinal, 1));
        assert_eq!(failed, Some(NC_E_OUT_OF_MEMORY));
        assert!(buffer.is_empty());
        for capacity in [3, 1, 0] {
            let prepared = buffer.output(0, capacity).prepare().unwrap();
            let probe = allocation_probe::Probe::start(Some(0));
            outer.units(prepared);
            assert_eq!(probe.finish().attempts, 0);
            assert_eq!(buffer.as_slice(), &[ComOption::Some(()), ComOption::None][..capacity.min(2)]);
        }
    }
}

/// Ordinary views can cross two vtables before acquisition. A smaller
/// explicitly requested budget can still reject the same fixed shape.
#[test]
fn deep_named_view_survives_forwarding_and_copied_return() {
    let target = ComArc::<IOutputAbi>::new(Output);
    let outer = ComArc::<IOutputAbi>::new(ForwardOutput { target });
    let value = DeepRecord { value: deep() };
    let view = NcValueRef::new(&value).unwrap();
    assert!(matches!(view.to_owned_with_budget(&mut ValueBudget::new(0, 66, 64)), Err(NC_E_OUT_OF_RANGE)));
    let probe = allocation_probe::Probe::start(Some(0));
    let result = outer.mirror(view);
    assert_eq!(probe.finish().attempts, 0);
    assert_eq!(result.value, value.value);
}

/// Reuses pre-admitted buffer storage and returns the explicitly declared owned result.
#[test]
fn moving_input_completes_the_forwarded_writer() {
    let target = ::neocogi_com_sdk::ComArc::<IOutputAbi>::new(Output);
    let outer = ::neocogi_com_sdk::ComArc::<IOutputAbi>::new(ForwardOutput { target });
    let drops = Arc::new(AtomicUsize::new(0));
    let owner = ComBox::<IItemAbi>::new(Item { drops: drops.clone() });
    let original = owner.as_raw();
    let mut output = NcOutputBuffer::new();
    let owner = outer.consuming(owner, output.output(0, 1)).into_result().unwrap();
    assert_eq!(owner.as_raw(), original);
    assert_eq!(output.as_slice(), &[deep()]);
    drop(outer);
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(owner);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

/// Moves the input through the generated method, then supplies an out-of-range
/// companion count. The caller must dispose of the returned box before publishing.
unsafe extern "C" fn overreport_after_echo(
    object: *mut core::ffi::c_void,
    input: ComBox<IItemAbi>,
    offset: u64,
    capacity: u64,
    output: *mut <Deep as ComValue>::AbiRepr,
    written: *mut u64,
    result: *mut ValueResult<ComBox<IItemAbi>, NcStatus>,
) {
    // SAFETY: the test calls this slot through the live Output object with the generated signature.
    unsafe { (IOutputVtblFor::<Output>::VTABLE.consuming)(object, input, offset, capacity, output, written, result) };
    // SAFETY: every normal return initialized the tag, including a rejected input.
    if unsafe { (*result).tag } == 0 {
        // SAFETY: the caller provides the count slot. No out-of-bounds data is written.
        unsafe { written.write(capacity + 1) };
    }
}

#[test]
fn returned_input_drops_once_on_bad_companion_count() {
    static TABLE: IOutputVTable = IOutputVTable {
        consuming: overreport_after_echo,
        ..IOutputVtblFor::<Output>::VTABLE
    };
    let output = ComArc::<IOutputAbi>::new(Output);
    let raw = ComRaw {
        object: output.as_raw().object,
        vtable: &TABLE,
    };
    // SAFETY: output holds the live allocation for this call. TABLE implements its exact interface.
    let caller = unsafe { ComRef::<IOutputAbi>::try_from_raw(raw) }.unwrap();
    let drops = Arc::new(AtomicUsize::new(0));
    let input = ComBox::<IItemAbi>::new(Item { drops: drops.clone() });
    let mut buffer = NcOutputBuffer::new();
    assert_eq!(caller.consuming(input, buffer.output(0, 1)).into_result().unwrap_err(), NC_E_OUT_OF_RANGE);
    assert!(buffer.is_empty());
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    drop(output);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}
