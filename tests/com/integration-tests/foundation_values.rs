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
/// Entry counting distinguishes producer rejection from provider acquisition.
struct Receiver {
    /// Shared observation only; the receiver records only its invocation count.
    entries: Arc<AtomicUsize>,
}
impl IReceiver for Receiver {
    fn retain(&self, value: NcValueRef<'_, Payload>) -> Result<u32, NcStatus> {
        self.entries.fetch_add(1, Ordering::SeqCst);
        let owned = value.to_owned()?;
        Ok(owned.batches.iter().map(Vec::len).sum::<usize>() as u32)
    }
}

/// Every sibling permutation must consume exactly the same selected nodes.
#[test]
fn shared_nested_sequences_charge_actual_count_and_depth() {
    for value in [
        vec![vec![None, None], vec![Some(7), Some(7), Some(7)]],
        vec![vec![Some(7), Some(7), Some(7)], vec![None, None]],
    ] {
        // Outer Vec + two Vecs + five options + three payloads = eleven.
        let (wire, _storage) = value.encode_value(&mut ValueBudget::new(MAX_VALUE_BYTES, 11, 4)).unwrap();
        // SAFETY: checked producer and retained source/storage own every wire region.
        let decoded = unsafe { Vec::<Vec<Option<u8>>>::decode_value(&wire, &mut ValueBudget::new(MAX_VALUE_BYTES, 11, 4)) }.unwrap();
        assert_eq!(decoded, value);
        for (count, depth) in [(10, 4), (11, 3)] {
            assert!(matches!(
                value.encode_value(&mut ValueBudget::new(MAX_VALUE_BYTES, count, depth)),
                Err(NC_E_OUT_OF_RANGE)
            ));
            // SAFETY: only resource bounds change; the same valid backing stays live.
            assert!(matches!(
                unsafe { Vec::<Vec<Option<u8>>>::decode_value(&wire, &mut ValueBudget::new(MAX_VALUE_BYTES, count, depth)) },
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

/// The default-limit example crosses wrapper, thunk and explicit owned acquisition.
#[test]
fn generated_calls_accept_fitting_values_in_both_sibling_orders() {
    let entries = Arc::new(AtomicUsize::new(0));
    let receiver = Receiver::from_value(Receiver { entries: entries.clone() }).query::<IReceiverAbi>().unwrap();
    for reverse in [false, true] {
        let mut value = Payload {
            batches: vec![vec![MaybeBytes::None; 100_000], vec![MaybeBytes::Some([7; 6]); 100_000]],
        };
        if reverse {
            value.batches.reverse();
        }
        assert_eq!(receiver.retain(NcValueRef::new(&value).unwrap()), Ok(200_000));
        let (wire, _storage) = value.encode_value(&mut ValueBudget::new(MAX_VALUE_BYTES, 900_004, 6)).unwrap();
        // SAFETY: independently initialized raw input shares the retained producer backing.
        assert_eq!(receiver.retain(unsafe { NcValueRef::from_raw(&wire) }.unwrap()), Ok(200_000));
    }
    assert_eq!(entries.load(Ordering::SeqCst), 4);
}

/// Identity Vec producers need no wire allocation; retention still acquires ownership.
#[test]
fn identity_vec_borrows_its_source_without_allocating() {
    let source = vec![13_u32; 65_536];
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
/// A one-byte identity value with logical depth65 exceeds ordinary conversion depth.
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
    drops: Arc<AtomicUsize>,
}
impl IItem for Item {
    fn value(&self) -> Result<u32, NcStatus> {
        Ok(73)
    }
}
impl Drop for Item {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}

#[com_object(IOutput)]
/// Stateless provider deliberately uses individual writes on the consuming path.
struct Output;
impl IOutput for Output {
    fn ordinary(&self, bulk: bool, mut output: NcOutputWriter<'_, Deep>) -> Result<(), NcStatus> {
        match bulk {
            true => output.extend_from_slice(&[deep()]),
            false => output.push(deep()),
        }
    }
    fn consuming(&self, input: PendingBox<'_, IItemAbi>, mut output: NcOutputWriter<'_, Deep>) -> Result<ComBox<IItemAbi>, NcStatus> {
        output.push(deep())?;
        let (owner,) = input.commit();
        Ok(owner)
    }
}

/// Safe generated calls and raw provider admission agree, with stack-only output.
#[test]
fn admitted_identity_push_and_bulk_complete_through_generated_calls() {
    const { assert!(Deep::BORROW_ABI_REPR) };
    assert_eq!(check_buffer_output::<Deep>(1), Ok(()));
    let provider = Output::from_value(Output).query::<IOutputAbi>().unwrap();
    for bulk in [false, true] {
        let mut slots = [core::mem::MaybeUninit::<Deep>::uninit(); 1];
        let mut count = 0;
        provider.ordinary(bulk, NcOutput::from_slots(0, &mut slots, &mut count).unwrap()).unwrap();
        assert_eq!(count, 1);
        // SAFETY: successful generated publication initialized precisely one element.
        assert_eq!(unsafe { slots[0].assume_init() }, deep());
    }
    let owner = Item::into_box(Item { drops: Arc::default() }).query::<IItemAbi>().unwrap();
    let identity = owner.as_raw().object;
    let mut output = NcOutputBuffer::new();
    let owner = provider.consuming(owner, output.output(0, 1)).unwrap();
    assert_eq!(owner.as_raw().object, identity);
    assert_eq!(owner.value(), Ok(73));
    assert_eq!(output.as_slice(), &[deep()]);
    let mut raw_output = core::mem::MaybeUninit::<<Deep as ComValue>::AbiRepr>::uninit();
    let mut written = 99;
    let raw = provider.as_raw();
    // SAFETY: a live receiver, one aligned writable wire slot, and separate count.
    assert_eq!(
        unsafe { ((*raw.vtable).ordinary)(raw.object, 0, 0, 1, raw_output.as_mut_ptr(), &mut written) },
        NC_OK
    );
    assert_eq!(written, 1);
    // Ordinary inline conversion remains budgeted: only admitted identity buffers
    // get this exemption, not arbitrary deep copied results.
    assert!(matches!(encode_inline(&deep()), Err(NC_E_OUT_OF_RANGE)));
}

/// Consumes a live input and initializes every output. Only the required
/// result violates its declaration by being absent.
unsafe extern "C" fn absent_committed_result(
    _this: *mut core::ffi::c_void,
    input: *mut ComRaw<IItemAbi>,
    _offset: u64,
    _capacity: u64,
    _output: *mut <Deep as ComValue>::AbiRepr,
    written: *mut u64,
    result: *mut ComRaw<IItemAbi>,
) -> NcStatus {
    // SAFETY: the generated caller supplies distinct writable addresses and
    // one genuine boxed token. This fixture publishes an empty output buffer.
    unsafe {
        let token = core::mem::replace(&mut *input, ComRaw::null());
        drop(ComBox::<IItemAbi>::from_raw_owned(token).unwrap());
        written.write(0);
        result.write(ComRaw::null());
    }
    NC_OK
}

#[test]
fn absent_required_result_after_commit_cannot_return_the_input_owner() {
    let provider = Output::from_value(Output).query::<IOutputAbi>().unwrap();
    let mut raw = provider.as_raw();
    // SAFETY: the live provider supplies initialized, read-only vtable fields.
    let mut table = unsafe { core::ptr::read(raw.vtable) };
    table.consuming = absent_committed_result;
    raw.vtable = &table;
    // SAFETY: the receiver and copied exact table outlive the call. The test
    // slot consumes the real input and writes all promised output storage.
    let caller = unsafe { ComRef::<IOutputAbi>::__nc_from_raw_borrowed_checked(raw) }.unwrap();
    let drops = Arc::new(AtomicUsize::new(0));
    let owner = Item::into_box(Item { drops: drops.clone() }).query::<IItemAbi>().unwrap();
    let mut output = NcOutputBuffer::new();
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| caller.consuming(owner, output.output(0, 0))))
        .expect_err("a committed caller cannot return the input owner");
    let message = failure.downcast_ref::<String>().unwrap();
    assert!(message.contains("invalid output after COM ownership commit"), "{message}");
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

#[com_object(IOutput)]
/// Delegates the owner group and output storage to another provider.
struct ForwardOutput {
    target: ComPtr<IOutputAbi>,
    recover: Option<bool>,
}

impl IOutput for ForwardOutput {
    fn ordinary(&self, bulk: bool, output: NcOutputWriter<'_, Deep>) -> Result<(), NcStatus> {
        self.target.ordinary(bulk, output.forward()?)
    }

    fn consuming(&self, input: PendingBox<'_, IItemAbi>, output: NcOutputWriter<'_, Deep>) -> Result<ComBox<IItemAbi>, NcStatus> {
        let output = output.forward()?;
        let Some(success) = self.recover else {
            return IOutputAbi::relay_consuming(&self.target, input, output);
        };
        let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| IOutputAbi::relay_consuming(&self.target, input, output)))
            .expect_err("downstream required output is absent");
        let message = failure.downcast_ref::<String>().unwrap();
        assert!(message.contains("invalid output after COM ownership commit"), "{message}");
        // Either attempted recovery violates the originating thunk's phase.
        if success {
            Ok(Item::into_box(Item { drops: Arc::default() }).query::<IItemAbi>().unwrap())
        } else {
            Err(NC_E_INVALID_ARG)
        }
    }
}

/// Reuses pre-admitted buffer storage and returns the committed item.
#[test]
fn consuming_relay_completes_the_forwarded_writer() {
    let target = Output::from_value(Output).query::<IOutputAbi>().unwrap();
    let outer = ForwardOutput::from_value(ForwardOutput { target, recover: None })
        .query::<IOutputAbi>()
        .unwrap();
    let owner = Item::into_box(Item { drops: Arc::default() }).query::<IItemAbi>().unwrap();
    let original = owner.as_raw().object;
    let mut output = NcOutputBuffer::new();
    let owner = outer.consuming(owner, output.output(0, 1)).unwrap();
    assert_eq!(owner.as_raw().object, original);
    assert_eq!(output.as_slice(), &[deep()]);
}

#[test]
#[cfg(not(miri))]
fn caught_relay_output_failure_cannot_publish_a_status() {
    const CHILD: &str = "NC_TEST_CONSUMING_RELAY_PHASE";
    if let Ok(status) = std::env::var(CHILD) {
        static MALFORMED: IOutputVTable = IOutputVTable {
            consuming: absent_committed_result,
            ..IOutputVtblFor::<Output>::VTABLE
        };
        let mut raw = Output::from_value(Output).query::<IOutputAbi>().unwrap().into_raw();
        raw.vtable = &MALFORMED;
        // SAFETY: this is the live Output allocation, with its exact lifecycle
        // table and one retained reference. Only the test result is malformed.
        let target = unsafe { ComPtr::from_raw_owned(raw) }.unwrap();
        let outer = ForwardOutput::from_value(ForwardOutput {
            target,
            recover: Some(status == "success"),
        })
        .query::<IOutputAbi>()
        .unwrap();
        let owner = Item::into_box(Item { drops: Arc::default() }).query::<IItemAbi>().unwrap();
        let mut output = NcOutputBuffer::new();
        let _ = outer.consuming(owner, output.output(0, 0));
        std::process::exit(97);
    }
    for attempt in ["rejection", "success"] {
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "caught_relay_output_failure_cannot_publish_a_status", "--nocapture"])
            .env(CHILD, attempt)
            .output()
            .unwrap();
        let errors = String::from_utf8_lossy(&child.stderr);
        assert!(!child.status.success() && child.status.code() != Some(97), "{attempt}: {errors}");
        assert!(errors.contains("invalid consuming COM provider completion"), "{attempt}: {errors}");
    }
}
