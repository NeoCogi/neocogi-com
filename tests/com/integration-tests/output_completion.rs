//! Buffer completion reuses storage reserved before native dispatch.
#![recursion_limit = "256"]
#[allow(unused_imports, unused_macros)]
mod test_contracts {
    include!(concat!(env!("OUT_DIR"), "/test_contracts.rs"));
}
use neocogi_com_sdk::*;
#[path = "support/allocation_probe.rs"]
mod allocation_probe;

extern crate self as fixture_output_completion;
test_contracts::output_completion!();

#[path = "support/output_completion_fixture.rs"]
mod generated_calls;
use generated_calls::Excessive;

#[com_object(IOrdinaryOutputs)]
/// Deliberately produces valid native outputs exceeding ordinary conversion limits.
struct OrdinaryOutputs;
impl IOrdinaryOutputs for OrdinaryOutputs {
    /// A Filled prefix may exceed this buffer's independent value budget.
    fn buffers(&self, mut flags: NcOutputWriter<'_, bool>, mut choices: NcOutputWriter<'_, Choice>) -> ComResult<(), NcStatus> {
        ComResult::from_fn(|| {
            for _ in 0..flags.capacity() {
                flags.push(true)?;
            }
            for _ in 0..choices.capacity() {
                choices.push(Choice::Filled(Details { flags: [true; 2] }))?;
            }
            Ok(())
        })
    }
    /// Returns a compact array that exceeds the logical value limit.
    fn result(&self, mut flags: NcOutputWriter<'_, bool>) -> ComResult<Excessive, NcStatus> {
        ComResult::from_fn(|| {
            for _ in 0..flags.capacity() {
                flags.push(true)?;
            }
            Ok(generated_calls::excessive_payload())
        })
    }
}

#[test]
fn implementation_validates_all_converted_outputs_before_publishing_any() {
    let implementation = ::neocogi_com_sdk::ComArc::<IOrdinaryOutputsAbi>::new(OrdinaryOutputs);
    let raw = implementation.as_raw();
    let mut flags = [0_u8];
    let mut flags_written = 0;
    let mut choices_written = 0;
    let mut choices = vec![encode_inline(&Choice::Idle).unwrap(); MAX_VALUE_COUNT / 5 + 1];
    // SAFETY: live initialized writable wire buffers and a valid implementation object.
    let status = unsafe {
        ((*raw.vtable).buffers)(
            raw.object,
            0,
            1,
            flags.as_mut_ptr(),
            &mut flags_written,
            0,
            choices.len() as u64,
            choices.as_mut_ptr(),
            &mut choices_written,
            core::mem::MaybeUninit::uninit().as_mut_ptr(),
        )
    };
    assert_eq!(status, NC_E_OUT_OF_RANGE);
    assert_eq!(flags, [0]);
    assert!(choices.iter().all(|wire| unsafe { decode_inline::<Choice>(wire) }.unwrap() == Choice::Idle));
    let mut out = std::mem::MaybeUninit::uninit();
    // SAFETY: output storage matches the copied wire and cannot alias the buffer.
    let status = unsafe { ((*raw.vtable).result)(raw.object, 0, 1, flags.as_mut_ptr(), &mut flags_written, out.as_mut_ptr()) };
    assert_eq!(status, NC_E_OUT_OF_RANGE);
    assert_eq!(flags_written, 0);
}

/// Simulates a foreign implementation violating the boolean output representation.
/// The raw wire remains initialized u8 storage; no invalid Rust bool is created.
unsafe extern "C" fn invalid_later_buffer(
    _this: *mut std::ffi::c_void,
    _flags_offset: u64,
    flags_len: u64,
    flags: *mut u8,
    flags_written: *mut u64,
    _choices_offset: u64,
    choices_len: u64,
    choices: *mut <Choice as ComValue>::AbiRepr,
    choices_written: *mut u64,
    result: *mut neocogi_com_sdk::NcMethodResult<u8>,
) -> NcStatus {
    assert_eq!((flags_len, choices_len), (1, 1));
    let mut malformed = encode_inline(&Choice::Filled(Details { flags: [true; 2] })).unwrap();
    // The generated wire exposes the raw enum tag independently of its payload.
    malformed.tag = 99;
    // SAFETY: this test's caller supplies two distinct writable single-element buffers.
    unsafe {
        *flags = 1;
        *choices = malformed;
        *flags_written = 1;
        *choices_written = 1;
        result.write(neocogi_com_sdk::NcMethodResult::ok(0));
    }
    NC_OK
}

#[test]
fn caller_validates_later_output_before_publishing_earlier_buffer() {
    let implementation = ::neocogi_com_sdk::ComArc::<IOrdinaryOutputsAbi>::new(OrdinaryOutputs);
    let mut raw = implementation.as_raw();
    // SAFETY: the generated vtable contains only function pointers/static metadata;
    // duplicating it locally does not transfer ownership or change implementation storage.
    let mut table = unsafe { std::ptr::read(raw.vtable) };
    table.buffers = invalid_later_buffer;
    raw.vtable = &table;
    // SAFETY: the implementation and substituted C-shaped table remain live throughout
    // this scoped borrow. Only the output-writing slot is deliberately malformed.
    let outputs = unsafe { ComRef::<IOrdinaryOutputsAbi>::try_from_raw(raw) }.unwrap();
    let mut flags = generated_calls::seeded_output(true);
    let mut choices = generated_calls::seeded_output(Choice::Idle);
    let status = outputs.buffers(flags.output(0, 1), choices.output(0, 1));
    assert_eq!(status, ComResult::Err(NC_E_INVALID_TAG));
    assert!(flags.is_empty());
    assert!(choices.is_empty());
}

/// Native success does not make an arbitrary byte a valid unit payload.
#[test]
fn invalid_tagged_unit_keeps_both_outputs_private() {
    // SAFETY: the table below is used only with a live OrdinaryOutputs receiver.
    unsafe extern "C" fn invalid_unit(
        this: *mut std::ffi::c_void,
        offset: u64,
        capacity: u64,
        flags: *mut u8,
        written: *mut u64,
        second_offset: u64,
        second_capacity: u64,
        choices: *mut <Choice as ComValue>::AbiRepr,
        second_written: *mut u64,
        result: *mut neocogi_com_sdk::NcMethodResult<u8>,
    ) -> NcStatus {
        // SAFETY: all arguments are the wrapper's original prepared slots.
        let status = unsafe {
            (IOrdinaryOutputsVtblFor::<OrdinaryOutputs>::VTABLE.buffers)(
                this,
                offset,
                capacity,
                flags,
                written,
                second_offset,
                second_capacity,
                choices,
                second_written,
                result,
            )
        };
        assert_eq!(status, NC_OK);
        // SAFETY: replace the successful result with initialized, invalid wire data.
        unsafe { result.write(neocogi_com_sdk::NcMethodResult::ok(7)) };
        status
    }

    let owner = ComArc::<IOrdinaryOutputsAbi>::new(OrdinaryOutputs);
    let table = IOrdinaryOutputsVTable {
        buffers: invalid_unit,
        ..IOrdinaryOutputsVtblFor::<OrdinaryOutputs>::VTABLE
    };
    let mut raw = owner.as_raw();
    raw.vtable = &table;
    // SAFETY: the receiver and substituted table stay live through the call.
    let outputs = unsafe { ComRef::<IOrdinaryOutputsAbi>::try_from_raw(raw) }.unwrap();
    let mut flags = generated_calls::seeded_output(true);
    let mut choices = generated_calls::seeded_output(Choice::Idle);
    assert_eq!(outputs.buffers(flags.output(0, 1), choices.output(0, 1)), ComResult::Err(NC_E_INVALID_ARG));
    assert!(flags.is_empty() && choices.is_empty());
}

/// Ordinary callers have the same freshness rule even when an earlier output never prepares.
#[test]
fn ordinary_admission_rejection_discards_seeded_outputs_in_either_order() {
    for reject_first in [true, false] {
        let implementation = ::neocogi_com_sdk::ComArc::<IOrdinaryOutputsAbi>::new(OrdinaryOutputs);
        let mut flags = generated_calls::seeded_output(true);
        let mut choices = generated_calls::seeded_output(Choice::Idle);
        let result = implementation.buffers(
            flags.output(0, if reject_first { usize::MAX } else { 1 }),
            choices.output(0, if reject_first { 1 } else { usize::MAX }),
        );
        assert_eq!(result, ComResult::Err(NC_E_OUT_OF_RANGE));
        assert!(flags.is_empty() && choices.is_empty());
    }
}

/// A successful empty replacement publishes an empty group without retaining old values.
#[test]
fn ordinary_empty_success_replaces_seeded_outputs() {
    let implementation = ::neocogi_com_sdk::ComArc::<IOrdinaryOutputsAbi>::new(OrdinaryOutputs);
    let mut flags = generated_calls::seeded_output(true);
    let mut choices = generated_calls::seeded_output(Choice::Idle);
    assert_eq!(implementation.buffers(flags.output(0, 0), choices.output(0, 0)), ComResult::Ok(()));
    assert!(flags.is_empty() && choices.is_empty());
}

#[test]
fn consuming_output_admission_checks_bytes_count_depth_and_exact_boundaries() {
    // bool is restricted, whereas u64 remains a direct in-place buffer.
    assert_eq!(check_buffer_output::<bool>(MAX_VALUE_COUNT as u64), Ok(()));
    assert_eq!(check_buffer_output::<bool>(MAX_VALUE_COUNT as u64 + 1), Err(NC_E_OUT_OF_RANGE));
    assert_eq!(check_buffer_output::<u64>(u64::MAX), Err(NC_E_OUT_OF_RANGE));
    // Identity output has no conversion budget, but its region must still fit
    // pointer arithmetic before allocation or a raw implementation call.
    assert_eq!(check_buffer_output::<Choice>((MAX_VALUE_COUNT / 5) as u64), Ok(()));
    assert_eq!(check_buffer_output::<Choice>((MAX_VALUE_COUNT / 5 + 1) as u64), Err(NC_E_OUT_OF_RANGE));
    assert_eq!(check_buffer_output::<Choice>(u64::MAX), Err(NC_E_OUT_OF_RANGE));
    assert_eq!(check_buffer_output::<[u64; 2]>((MAX_VALUE_BYTES / 16 + 1) as u64), Ok(()));
    // This test codec deliberately pads wire and native storage differently, as
    // an independent implementation can. Padding adds bytes, not logical bool values.
    #[derive(Clone, Copy)]
    #[repr(align(64))]
    struct Padded(bool);
    // SAFETY: initialized raw bytes are checked as a boolean plus inert padding.
    // The one-value maximum and both prechecked converters allocate nothing.
    unsafe impl ComValue for Padded {
        const FIXED_COST: Option<ValueCost> = Some(ValueCost::SCALAR);
        type AbiRepr = [u8; 128];
        type KeepAlive = ();
        fn encode_value(&self, budget: &mut ValueBudget) -> Result<(Self::AbiRepr, ()), NcStatus> {
            budget.value(|_| unsafe { self.encode_prechecked() })
        }
        unsafe fn decode_value(wire: &Self::AbiRepr, budget: &mut ValueBudget) -> Result<Self, NcStatus> {
            budget.value(|_| unsafe { Self::decode_prechecked(wire) })
        }
        unsafe fn encode_prechecked(&self) -> Result<(Self::AbiRepr, ()), NcStatus> {
            let mut raw = [0; 128];
            raw[0] = u8::from(self.0);
            Ok((raw, ()))
        }
        unsafe fn decode_prechecked(wire: &Self::AbiRepr) -> Result<Self, NcStatus> {
            // SAFETY: the first initialized wire byte has the checked bool format.
            unsafe { bool::decode_prechecked(&wire[0]) }.map(Self)
        }
    }
    // SAFETY: the initialized wire contains no references or owned resources.
    unsafe impl ComInlineValue for Padded {}
    assert_eq!(check_buffer_output::<Padded>((MAX_VALUE_BYTES / 128) as u64), Ok(()));
    assert_eq!(check_buffer_output::<Padded>((MAX_VALUE_BYTES / 128 + 1) as u64), Err(NC_E_OUT_OF_RANGE));
    // Option nesting tests admission without materializing a recursive ABI layout.
    type Optional8<T> = ComOption<ComOption<ComOption<ComOption<ComOption<ComOption<ComOption<ComOption<T>>>>>>>>;
    type TooDeep = Optional8<Optional8<Optional8<Optional8<Optional8<Optional8<Optional8<Optional8<bool>>>>>>>>;
    assert_eq!(check_buffer_output::<TooDeep>(1), Err(NC_E_OUT_OF_RANGE));
    assert_eq!(check_buffer_output::<TooDeep>(0), Ok(()));
}

#[com_object(IOneWay)]
/// Source implementation writes a short prefix and can reject after production.
struct OneWay;
impl IOneWay for OneWay {
    /// Failure deliberately leaves raw writes, but no prefix may be published.
    fn get(&self, reject: bool, mut output: NcOutputWriter<'_, Choice>) -> ComResult<u32, NcStatus> {
        ComResult::from_fn(|| {
            output.push(Choice::Filled(Details { flags: [true, false] }))?;
            match reject {
                true => Err(NC_E_INVALID_ARG),
                false => Ok(37), // Required total is independent of initialized prefix.
            }
        })
    }

    fn siblings(&self, left: NcOutputWriter<'_, Choice>, right: NcOutputWriter<'_, Choice>) -> ComResult<u32, NcStatus> {
        ComResult::from_fn(|| {
            for mut output in [left, right] {
                for _ in 0..output.capacity() {
                    output.push(Choice::Filled(Details { flags: [true, false] }))?;
                }
            }
            Ok(37)
        })
    }

    fn words(&self, mut output: NcOutputWriter<'_, u64>) -> ComResult<u32, NcStatus> {
        ComResult::from_fn(|| {
            output.push(19)?;
            Ok(37)
        })
    }
}

/// The delegating provider can settle the nested call in different ways.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Forwarding {
    Propagate,
    Recover,
    RefuseAfterSuccess,
    FreshLeft,
    FreshRight,
}

#[com_object(IOneWay, persist = false)]
/// Real COM delegation provides the same raw wire slots and requires no scratch storage.
struct Forwarded {
    /// Owning shared handle keeps only the implementation alive, not caller storage.
    source: ComArc<IOneWayAbi>,
    /// Controls the fixture's handling of the inner result and destinations.
    mode: Forwarding,
}
impl IOneWay for Forwarded {
    /// The nested generated wrapper validates its prefix before the outer thunk publishes.
    fn get(&self, reject: bool, output: NcOutputWriter<'_, Choice>) -> ComResult<u32, NcStatus> {
        ComResult::from_fn(|| {
            let inner = self.source.get(reject, output.forward()?);
            match (self.mode, inner) {
                (Forwarding::Recover, ComResult::Err(NC_E_INVALID_TAG)) => Ok(101),
                (Forwarding::Recover, ComResult::Err(NC_E_OUT_OF_RANGE)) => Ok(102),
                (Forwarding::RefuseAfterSuccess, ComResult::Ok(37)) => Err(NC_E_CLOSED),
                (_, other) => other.into_result(),
            }
        })
    }

    fn siblings(&self, left: NcOutputWriter<'_, Choice>, right: NcOutputWriter<'_, Choice>) -> ComResult<u32, NcStatus> {
        ComResult::from_fn(|| {
            let mut fresh = NcOutputBuffer::new();
            let oversized = MAX_VALUE_COUNT / 5 + 1;
            let inner = match self.mode {
                Forwarding::FreshLeft => self.source.siblings(fresh.output(0, oversized), right.forward()?),
                Forwarding::FreshRight => self.source.siblings(left.forward()?, fresh.output(0, oversized)),
                _ => self.source.siblings(left.forward()?, right.forward()?),
            };
            match inner {
                ComResult::Err(NC_E_INVALID_TAG) if self.mode == Forwarding::Recover => Ok(101),
                other => other.into_result(),
            }
        })
    }

    fn words(&self, output: NcOutputWriter<'_, u64>) -> ComResult<u32, NcStatus> {
        ComResult::from_fn(|| self.source.words(output.forward()?).into_result())
    }
}

/// Mutates only initialized elements after genuine ABI production succeeds.
unsafe extern "C" fn competing_sibling_errors(
    this: *mut core::ffi::c_void,
    scenario: u64,
    left_capacity: u64,
    left: *mut <Choice as ComValue>::AbiRepr,
    left_written: *mut u64,
    right_offset: u64,
    right_capacity: u64,
    right: *mut <Choice as ComValue>::AbiRepr,
    right_written: *mut u64,
    out: *mut neocogi_com_sdk::NcMethodResult<u32>,
) -> NcStatus {
    // SAFETY: callers supply real receiver backing and the generated slots.
    let status = unsafe {
        (IOneWayVtblFor::<OneWay>::VTABLE.siblings)(
            this,
            scenario,
            left_capacity,
            left,
            left_written,
            right_offset,
            right_capacity,
            right,
            right_written,
            out,
        )
    };
    if status == NC_OK {
        // SAFETY: on this successful fixture path both outputs contain two
        // Filled elements. The callback modifies only the raw checked bytes.
        unsafe {
            assert_eq!((*left_written, *right_written), (2, 2));
            let invalid_flag = |element: *mut <Choice as ComValue>::AbiRepr| {
                (*element).payload.case_1.field_0.flags.elements[0] = 7;
            };
            match scenario {
                0 => {
                    (*left).tag = 99;
                    invalid_flag(right);
                }
                1 => {
                    invalid_flag(left);
                    (*right).tag = 99;
                }
                2 => {
                    (*left).tag = 99;
                    invalid_flag(left.add(1));
                }
                3 => {
                    invalid_flag(left);
                    (*left.add(1)).tag = 99;
                }
                4 => (*right).tag = 99,
                _ => unreachable!(),
            }
        }
    }
    status
}

#[test]
fn generated_group_checks_outputs_in_parameter_and_element_order() {
    let table = IOneWayVTable {
        siblings: competing_sibling_errors,
        ..IOneWayVtblFor::<OneWay>::VTABLE
    };
    let source = ComArc::<IOneWayAbi>::new(OneWay);
    let raw = ComRaw {
        object: source.as_raw().object,
        vtable: &table,
    };
    // SAFETY: this scoped table uses the source's real identity and object.
    let source = unsafe { ComRef::<IOneWayAbi>::try_from_raw(raw) }.unwrap();
    for (scenario, expected) in [(0, NC_E_INVALID_TAG), (1, NC_E_INVALID_ARG), (2, NC_E_INVALID_TAG), (3, NC_E_INVALID_ARG)] {
        let mut left = generated_calls::seeded_output(Choice::Idle);
        let mut right = generated_calls::seeded_output(Choice::Idle);
        assert_eq!(source.siblings(left.output(scenario, 2), right.output(0, 2)), ComResult::Err(expected));
        assert!(left.is_empty() && right.is_empty());
    }
}

#[test]
fn delegated_sibling_failure_rolls_back_before_outer_success() {
    static TABLE: IOneWayVTable = IOneWayVTable {
        siblings: competing_sibling_errors,
        ..IOneWayVtblFor::<OneWay>::VTABLE
    };
    let mut raw = ComArc::<IOneWayAbi>::new(OneWay).into_raw();
    raw.view.vtable = &TABLE;
    // SAFETY: the static shim preserves the original transfer and lifecycle.
    let source = unsafe { ComArc::from_raw(raw) };
    let outer = ComArc::<IOneWayAbi>::new(Forwarded { source, mode: Forwarding::Recover });
    let mut left = generated_calls::seeded_output(Choice::Idle);
    let mut right = generated_calls::seeded_output(Choice::Idle);
    assert_eq!(outer.siblings(left.output(4, 2), right.output(0, 2)), ComResult::Ok(101));
    assert!(left.is_empty() && right.is_empty());
}

/// Warm direct and delegated getters need no allocation and publish only initialized slots.
#[test]
fn generated_forwarding_preserves_short_prefix_and_discards_failed_output() {
    use allocation_probe::Probe;
    let source = ::neocogi_com_sdk::ComArc::<IOneWayAbi>::new(OneWay);
    let forwarded = ::neocogi_com_sdk::ComArc::<IOneWayAbi>::new(Forwarded { source, mode: Forwarding::Propagate });
    let mut output = NcOutputBuffer::new();
    assert_eq!(forwarded.get(false, output.output(0, 4)), ComResult::Ok(37));
    assert_eq!(output.as_slice(), [Choice::Filled(Details { flags: [true, false] })]);
    // The complete nested call uses already reserved capacity on both sides.
    let probe = Probe::start(Some(0));
    let result = forwarded.get(false, output.output(0, 4));
    let rejected = forwarded.get(true, output.output(0, 4));
    let attempts = probe.finish().attempts;
    assert_eq!(result, ComResult::Ok(37));
    assert_eq!(rejected, ComResult::Err(NC_E_INVALID_ARG));
    assert!(output.is_empty());
    assert_eq!(attempts, 0);
}

/// The inner call wrote one checked value before the outer provider refused it.
#[test]
fn outer_refusal_leaves_a_successfully_forwarded_prefix_private() {
    let source = ComArc::<IOneWayAbi>::new(OneWay);
    let outer = ComArc::<IOneWayAbi>::new(Forwarded {
        source,
        mode: Forwarding::RefuseAfterSuccess,
    });
    let raw = outer.as_raw();
    let mut slot = encode_inline(&Choice::Idle).unwrap();
    let mut written = 0;
    let mut result = neocogi_com_sdk::NcMethodResult::ok(17);
    // SAFETY: the receiver and independent output, count and result slots are live.
    let status = unsafe { ((*raw.vtable).get)(raw.object, 0, 0, 1, &mut slot, &mut written, &mut result) };
    assert_eq!((status, written), (NC_OK, 0));
    // SAFETY: success delivered the tagged error without publishing the prefix.
    assert_eq!(unsafe { result.take() }, Err(NC_E_CLOSED));
    // SAFETY: the test owns the initialized wire and observes the inner write directly.
    assert_eq!(
        unsafe { decode_inline::<Choice>(&slot) }.unwrap(),
        Choice::Filled(Details { flags: [true, false] })
    );
}

/// The nested wrapper still admits a fresh sibling in either argument order.
#[test]
fn forwarding_preserves_fresh_sibling_capacity_checks() {
    use allocation_probe::Probe;
    let source = ComArc::<IOneWayAbi>::new(OneWay);
    for mode in [Forwarding::FreshLeft, Forwarding::FreshRight] {
        let outer = ComArc::<IOneWayAbi>::new(Forwarded { source: source.clone(), mode });
        let mut left = generated_calls::seeded_output(Choice::Idle);
        let mut right = generated_calls::seeded_output(Choice::Idle);
        let probe = Probe::start(Some(0));
        let result = outer.siblings(left.output(0, 1), right.output(0, 1));
        assert_eq!(probe.finish().attempts, 0);
        assert_eq!(result, ComResult::Err(NC_E_OUT_OF_RANGE));
        assert!(left.is_empty() && right.is_empty());
    }
}

/// Identity-wire forwarding keeps a short prefix in caller-owned stack storage.
#[test]
fn identity_forwarding_uses_the_existing_stack_slots() {
    use allocation_probe::Probe;
    let source = ComArc::<IOneWayAbi>::new(OneWay);
    let outer = ComArc::<IOneWayAbi>::new(Forwarded { source, mode: Forwarding::Propagate });
    let mut slots = [core::mem::MaybeUninit::new(5); 2];
    let mut written = 0;
    let probe = Probe::start(Some(0));
    let result = outer.words(NcOutput::from_slots(0, &mut slots, &mut written).unwrap());
    assert_eq!(probe.finish().attempts, 0);
    assert_eq!((result, written), (ComResult::Ok(37), 1));
    // SAFETY: the first slot is in the checked prefix and the second kept its initial value.
    assert_eq!(unsafe { slots.map(|slot| slot.assume_init()) }, [19, 5]);
}

/// A test slot preserves the genuine inner thunk's successful result and changes
/// only one initialized wire tag or the reported count.
unsafe extern "C" fn invalid_forwarded_output(
    this: *mut std::ffi::c_void,
    bad_count: u8,
    offset: u64,
    capacity: u64,
    output: *mut <Choice as ComValue>::AbiRepr,
    written: *mut u64,
    result: *mut neocogi_com_sdk::NcMethodResult<u32>,
) -> NcStatus {
    // SAFETY: the exact OneWay receiver and caller-prepared slots are forwarded.
    let status = unsafe { (IOneWayVtblFor::<OneWay>::VTABLE.get)(this, 0, offset, capacity, output, written, result) };
    assert_eq!(status, NC_OK);
    // SAFETY: OneWay succeeded, so its one reported record and count are initialized.
    unsafe {
        assert_eq!((capacity, *written), (1, 1));
        match bad_count {
            0 => (*output).tag = 99,
            _ => *written = capacity + 1,
        }
    }
    status
}

/// Recovery makes the inner error observable before the final caller can
/// perform its own validation. No inner count propagates on either failure.
#[test]
fn generated_forwarding_validates_before_outer_recovery() {
    static INVALID: IOneWayVTable = IOneWayVTable {
        get: invalid_forwarded_output,
        ..IOneWayVtblFor::<OneWay>::VTABLE
    };
    let mut raw = ::neocogi_com_sdk::ComArc::<IOneWayAbi>::new(OneWay).into_raw();
    raw.view.vtable = &INVALID;
    // SAFETY: the real OneWay owner is transferred unchanged. The static table
    // preserves identity and lifecycle operations and forwards its sole getter.
    let source = unsafe { ComArc::from_raw(raw) };
    let forwarded = ::neocogi_com_sdk::ComArc::<IOneWayAbi>::new(Forwarded { source, mode: Forwarding::Recover });
    let mut output = NcOutputBuffer::new();
    for (bad_count, recovered) in [(false, 101), (true, 102)] {
        assert_eq!(forwarded.get(bad_count, output.output(0, 1)), ComResult::Ok(recovered));
        assert!(output.is_empty());
    }
}

/// A writer that has already produced values cannot reborrow its destination as fresh output.
#[test]
fn forwarding_rejects_an_already_written_prefix() {
    let mut slots = [core::mem::MaybeUninit::<u32>::uninit(); 2];
    let mut written = 0;
    // SAFETY: aligned stack storage and count are distinct, live and exclusive.
    let mut output = unsafe { NcOutputWriter::<u32>::from_raw(0, slots.as_mut_ptr().cast(), 2, &mut written) }.unwrap();
    output.push(9).unwrap();
    assert_eq!(output.forward().err().unwrap(), NC_E_INVALID_ARG);
    assert_eq!(written, 1);
}
