#![recursion_limit = "512"]
//! Restricted nested fields cross real generated COM slots only as checked wire values.
#[allow(unused_imports, unused_macros)]
mod test_contracts {
    include!(concat!(env!("OUT_DIR"), "/test_contracts.rs"));
}
#[path = "support/allocation_probe.rs"]
mod allocation_probe;
// The inline regression deliberately instantiates a 65-level wire type.
// Stable std versions may wrap MaybeUninit in additional private types; leave
// room for their Freeze/Copy proofs.
use neocogi_com_sdk::*;

extern crate self as fixture_checked_values;
test_contracts::checked_values!();
extern crate self as fixture_copied_layout;
test_contracts::copied_layout!();

#[com_object(ICheck)]
/// Stateless implementation; errors must originate before method dispatch.
struct Check;
impl ICheck for Check {
    fn settings(&self, value: Settings) -> ComResult<Settings, NcStatus> {
        ComResult::Ok(value)
    }
    fn action(&self, value: Action) -> ComResult<Action, NcStatus> {
        ComResult::Ok(value)
    }
    fn action_set(&self, value: ActionSet) -> ComResult<ActionSet, NcStatus> {
        ComResult::Ok(value)
    }
    fn actions(&self, input: NcCopyFromBufferOffset<'_, Action>, mut value: NcOutputWriter<'_, Action>) -> ComResult<(), NcStatus> {
        ComResult::from_fn(|| {
            // Transform only explicit checked inputs, never destination contents.
            for &action in input.as_slice() {
                value.push(match action {
                    Action::Idle => Action::Configure(Settings { flags: Flags { enabled: true } }),
                    Action::Configure(_) => Action::Idle,
                })?;
            }
            Ok(())
        })
    }
    fn input(&self, value: NcCopyFromBufferOffset<'_, Settings>) -> ComResult<u32, NcStatus> {
        ComResult::Ok(value.len() as u32)
    }
    fn output(&self, mut value: NcOutputWriter<'_, Settings>) -> ComResult<(), NcStatus> {
        ComResult::from_fn(|| {
            for _ in 0..value.capacity() {
                value.push(Settings { flags: Flags { enabled: true } })?;
            }
            Ok(())
        })
    }
}

#[test]
fn invalid_nested_bool_fails_copied_and_explicit_raw_imports() {
    let check = ::neocogi_com_sdk::ComArc::<ICheckAbi>::new(Check);
    let ptr = check.as_raw();
    let mut wire = encode_inline(&Settings { flags: Flags { enabled: true } }).unwrap();
    wire.flags.enabled = 2;
    let mut out = core::mem::MaybeUninit::uninit();
    // SAFETY: all raw storage is initialized, aligned and live; invalid bytes
    // deliberately test conversion before a restricted Rust value is created.
    unsafe {
        ((*ptr.vtable).settings)(ptr.object, wire, out.as_mut_ptr());
        assert_eq!(out.assume_init().take().err(), Some(NC_E_INVALID_ARG));
        assert!(matches!(DecodedInput::<Settings>::from_raw(&wire, 1), Err(NC_E_INVALID_ARG)));
        // Old output bytes are not input, even when they contain invalid booleans.
        let mut destination = wire;
        let mut written = 99;
        let mut unit = core::mem::MaybeUninit::uninit();
        ((*ptr.vtable).output)(ptr.object, 0, 1, &mut destination, &mut written, unit.as_mut_ptr());
        assert_eq!(unit.assume_init().take(), Ok(0));
        assert_eq!(written, 1);
        assert_eq!(destination.flags.enabled, 1);
    }
}

#[test]
fn enum_tag_is_checked_before_payload_and_nested_field_is_checked_afterward() {
    let check = ::neocogi_com_sdk::ComArc::<ICheckAbi>::new(Check);
    let ptr = check.as_raw();
    let mut bad_field = encode_inline(&Action::Configure(Settings { flags: Flags { enabled: true } })).unwrap();
    // Start with the encoded active alternative, then change only its raw bool byte.
    bad_field.payload.case_0.field_0.flags.enabled = 3;
    let mut bad_tag = encode_inline(&Action::Idle).unwrap();
    bad_tag.tag = 99;
    let mut out = core::mem::MaybeUninit::uninit();
    unsafe {
        ((*ptr.vtable).action)(ptr.object, bad_field, out.as_mut_ptr());
        assert_eq!(out.assume_init().take().err(), Some(NC_E_INVALID_ARG));
        ((*ptr.vtable).action)(ptr.object, bad_tag, out.as_mut_ptr());
        assert_eq!(out.assume_init().take().err(), Some(NC_E_INVALID_TAG));
    }
}

#[test]
fn valid_calls_acquire_output_buffers_and_nested_return_values() {
    let check = ::neocogi_com_sdk::ComArc::<ICheckAbi>::new(Check);
    let settings = Settings { flags: Flags { enabled: false } };
    assert_eq!(check.settings(settings).into_result().unwrap(), settings);
    let mut values = NcOutputBuffer::new();
    check.output(values.output(0, 1)).into_result().unwrap();
    assert!(values[0].flags.enabled);
    assert_eq!(check.input(NcCopyFromBufferOffset::new(0, &values)).into_result().unwrap(), 1);
}

/// Observe entry without shared counters or a second owner.
#[com_object(ILayout, ownership = exclusive, persist = false)]
struct LayoutProbe(u32);

impl ILayout for LayoutProbe {
    fn calls(&self) -> u32 {
        self.0
    }

    fn count(&mut self, input: NcCopyFromBufferOffset<'_, Action>) -> u64 {
        self.0 += 1;
        // This fixture passes the source address as a logical offset solely
        // to distinguish direct storage from a temporary on either side.
        assert_eq!(input.offset(), input.as_ptr() as usize as u64);
        input.len() as u64
    }

    fn converted(&mut self, input: NcCopyFromBufferOffset<'_, ComOption<()>>, mut output: NcOutputWriter<'_, u8>) -> ComResult<(), NcStatus> {
        self.0 += 1;
        ComResult::from(output.push(input.len() as u8))
    }
}

/// Cross both the old count and storage defaults in native tests. The
/// interpreter exercises the identical code paths with a short buffer.
const BUFFER_LEN: usize = if cfg!(miri) { 7 } else { 1_000_001 };

/// A converted readable slice can need separate caller and provider allocations.
/// Reuse the output allocation so those are the only two reservations.
#[test]
fn early_readable_input_rejection_discards_the_previous_output_result() {
    let mut check = ComBox::<ILayoutAbi>::new(LayoutProbe(0));
    let mut output = NcOutputBuffer::new();
    let input = [ComOption::Some(())];
    for ordinal in 1..=2 {
        check.converted(input.as_slice().into(), output.output(0, 1)).into_result().unwrap();
        assert_eq!(output.as_slice(), &[1]);
        let probe = allocation_probe::Probe::start(Some(ordinal));
        let result = check.converted(input.as_slice().into(), output.output(0, 1));
        let report = probe.finish();
        assert_eq!((report.attempts, report.denied), (ordinal, 1));
        assert_eq!(result, ComResult::Err(NC_E_OUT_OF_MEMORY));
        assert!(output.is_empty());
        assert_eq!(check.calls(), ordinal as u32);
    }
}

#[test]
fn converted_buffers_cross_local_traversal_limits() {
    let mut check = ComBox::<ILayoutAbi>::new(LayoutProbe(0));
    let mut output = NcOutputBuffer::new();
    let input = vec![ComOption::Some(()); BUFFER_LEN];
    check.converted(input.as_slice().into(), output.output(0, 1)).into_result().unwrap();
    assert_eq!(output.as_slice(), &[input.len() as u8]);
    assert_eq!(check.calls(), 1);
}

/// A direct borrow requires no per-element conversion budget, even when
/// every element has an inactive payload with unspecified bytes.
#[test]
fn copied_enums_reach_the_provider_without_conversion() {
    let mut check = ComBox::<ILayoutAbi>::new(LayoutProbe(0));
    let input = vec![Action::Idle; BUFFER_LEN];
    let offset = input.as_ptr() as usize as u64;
    assert_eq!(check.count(NcCopyFromBufferOffset::new(offset, &input)), input.len() as u64);
    assert_eq!(check.calls(), 1);
}

/// Compare actual payload addresses to the C records without reading padding.
#[test]
fn copied_enums_match_active_fields_and_fixed_array_stride() {
    use core::mem::{align_of, offset_of, size_of};
    type Raw = <Aligned as ComValue>::AbiRepr;
    const {
        assert!(Action::BORROW_MATCHED_ABI_REPR && ActionSet::BORROW_MATCHED_ABI_REPR);
        assert!(Aligned::BORROW_MATCHED_ABI_REPR && !Aligned::BORROW_ABI_REPR);
        assert!(!StoredUnit::BORROW_MATCHED_ABI_REPR);
        assert!(!Restricted::BORROW_MATCHED_ABI_REPR);
        assert!(size_of::<Action>() == 2 && size_of::<ActionSet>() == 4);
        assert!(size_of::<Aligned>() == size_of::<Raw>());
        assert!(align_of::<Aligned>() == align_of::<Raw>());
        assert!(offset_of!(Raw, payload) == align_of::<u64>());
    }
    let pair = Aligned::Pair(7, 12345);
    let named = Aligned::Fields { flag: true, delta: 10 };
    for value in [pair, named, Aligned::Empty] {
        let wire = encode_inline(&value).unwrap();
        let tag: i16 = wire.tag;
        let base = &value as *const _ as usize;
        let raw = &wire as *const _ as usize;
        // SAFETY: the matching encoder initialized exactly the selected case.
        unsafe {
            match &value {
                Aligned::Pair(left, right) => {
                    assert_eq!(tag, 1);
                    let case = &wire.payload.case_1;
                    assert_eq!(left as *const _ as usize - base, &case.field_0 as *const _ as usize - raw);
                    assert_eq!(right as *const _ as usize - base, &case.field_1 as *const _ as usize - raw);
                }
                Aligned::Fields { flag, delta } => {
                    assert_eq!(tag, 2);
                    let case = &wire.payload.case_2;
                    assert_eq!(flag as *const _ as usize - base, &case.flag as *const _ as usize - raw);
                    assert_eq!(delta as *const _ as usize - base, &case.delta as *const _ as usize - raw);
                }
                Aligned::Empty => assert_eq!(tag, 0),
            }
        }
    }
    let mut wire = encode_inline(&pair).unwrap();
    wire.tag = -1;
    // SAFETY: the checked importer must reject this tag before selecting an arm.
    assert_eq!(unsafe { decode_inline::<Aligned>(&wire) }, Err(NC_E_INVALID_TAG));
}

/// Native enums round-trip directly, nested in copied records, and through writable buffers.
#[test]
fn native_enums_cross_copied_nested_array_and_buffer_slots() {
    let check = ::neocogi_com_sdk::ComArc::<ICheckAbi>::new(Check);
    let configured = Action::Configure(Settings { flags: Flags { enabled: true } });
    for action in [Action::Idle, configured] {
        assert_eq!(check.action(action).into_result().unwrap(), action);
    }
    let set = ActionSet { actions: [Action::Idle, configured] };
    assert_eq!(check.action_set(set).into_result().unwrap(), set);
    let mut actions = NcOutputBuffer::new();
    check
        .actions(NcCopyFromBufferOffset::new(0, &set.actions), actions.output(0, 2))
        .into_result()
        .unwrap();
    assert_eq!(actions.as_slice(), [configured, Action::Idle]);
    // The checked raw view and native storage share one declared identity.
    assert!(matches!(Action::ABI_TYPE, NcAbiType::Aggregate(signature) if signature == Action::VALUE_SIGNATURE));
    assert!(matches!(Flags::ABI_TYPE, NcAbiType::Aggregate(signature) if signature == Flags::VALUE_SIGNATURE));
    assert!(matches!(Settings::ABI_TYPE, NcAbiType::Aggregate(signature) if signature == Settings::VALUE_SIGNATURE));
    assert!(matches!(ActionSet::ABI_TYPE, NcAbiType::Aggregate(signature) if signature == ActionSet::VALUE_SIGNATURE));
    const { assert!(!Action::BORROW_ABI_REPR) };
    const { assert!(!ActionSet::BORROW_ABI_REPR) };
}

/// An explicit raw import rejects the whole slice when a later element is invalid.
#[test]
fn checked_enum_buffer_import_rejects_malformed_elements() {
    for (tag, enabled, expected) in [(99, 1, NC_E_INVALID_TAG), (0, 3, NC_E_INVALID_ARG)] {
        let mut wire = [
            encode_inline(&Action::Idle).unwrap(),
            encode_inline(&Action::Configure(Settings { flags: Flags { enabled: true } })).unwrap(),
        ];
        wire[1].tag = tag;
        wire[1].payload.case_0.field_0.flags.enabled = enabled;
        // SAFETY: both records are readable raw storage. This is a checked import.
        let decoded = unsafe { DecodedInput::<Action>::from_raw(wire.as_ptr(), 2) };
        assert!(matches!(decoded, Err(status) if status == expected));
        assert_eq!(wire[0].tag, 1);
        assert_eq!(wire[1].tag, tag);
    }
}

/// A matched call can borrow a Boolean-bearing record. Checked import acquires a separate slice.
#[test]
fn matched_buffers_borrow_valid_records_and_raw_import_still_checks() {
    let values = [Coordinates { x: 1.0, y: 2.0 }];
    let encoded = EncodedInput::new(NcCopyFromBufferOffset::new(7, &values)).unwrap();
    assert_eq!(encoded.as_ptr().cast::<Coordinates>(), values.as_ptr());
    assert_eq!(encoded.offset(), 7);
    let decoded = unsafe { DecodedInput::<Coordinates>::from_raw(encoded.as_ptr(), encoded.len()) }.unwrap();
    assert_eq!(decoded.as_slice().as_ptr(), values.as_ptr());
    let restricted = [Settings { flags: Flags { enabled: true } }];
    let encoded = EncodedInput::new(NcCopyFromBufferOffset::new(0, &restricted)).unwrap();
    assert_eq!(encoded.as_ptr().cast::<Settings>(), restricted.as_ptr());
    // SAFETY: the encoded pointer comes from the valid matched Rust argument.
    let matched = unsafe { DecodedInput::<Settings>::from_call(encoded.as_ptr(), encoded.len()) }.unwrap();
    assert_eq!(matched.as_slice().as_ptr(), restricted.as_ptr());
    let decoded = unsafe { DecodedInput::<Settings>::from_raw(encoded.as_ptr(), encoded.len()) }.unwrap();
    assert_ne!(decoded.as_slice().as_ptr(), restricted.as_ptr());
}

/// Checked importers can reject a proposed address before reading or writing it.
#[test]
fn checked_raw_pointer_imports_reject_null_and_misalignment() {
    let mut storage = [0u32; 2];
    let unaligned = storage.as_mut_ptr().cast::<u8>().wrapping_add(1).cast::<u32>();
    let mut count = 9;
    for (pointer, status) in [(core::ptr::null_mut(), NC_E_POINTER), (unaligned, NC_E_INVALID_ARG)] {
        // SAFETY: these explicit importers check pointer shape before accessing storage.
        unsafe {
            assert!(matches!(NcValueRef::<u32>::from_raw(pointer), Err(error) if error == status));
            assert!(matches!(DecodedInput::<u32>::from_raw(pointer, 1), Err(error) if error == status));
            assert!(matches!(NcOutputWriter::<u32>::from_raw(0, pointer, 1, &mut count), Err(NC_E_POINTER)));
        }
    }
    assert_eq!(count, 9);
}

/// Output identity storage stays allocation-free and exposes only the written prefix.
#[test]
fn writable_identity_buffers_retain_the_original_allocation() {
    let mut slots = [core::mem::MaybeUninit::<u32>::uninit(); 3];
    let pointer = slots.as_mut_ptr();
    let mut count = 0;
    let mut prepared = NcOutput::from_slots(9, &mut slots, &mut count).unwrap().prepare().unwrap();
    assert_eq!(prepared.as_mut_ptr(), pointer.cast());
    let mut written = 0;
    // SAFETY: the prepared output provides the same exclusive, properly sized wire slots.
    {
        let mut writer = unsafe { NcOutputWriter::<u32>::from_raw(9, prepared.as_mut_ptr(), 3, &mut written) }.unwrap();
        writer.extend_from_slice(&[1, 8]).unwrap();
    }
    unsafe {
        *prepared.written_ptr() = written;
        prepared.convert_output().unwrap().publish();
    }
    assert_eq!(count, 2);
    // SAFETY: only this successfully published prefix was initialized.
    assert_eq!(unsafe { slots[1].assume_init() }, 8);
}

/// Fixed-shape optimization must preserve the exact nested count/depth contract.
#[test]
fn copied_aggregate_budget_boundaries_remain_exact() {
    use neocogi_com_sdk::{ValueBudget, NC_E_OUT_OF_RANGE};
    let value = Settings { flags: Flags { enabled: true } };
    // Settings -> Flags -> bool is three logical values and three levels deep.
    let (wire, _) = value.encode_value(&mut ValueBudget::new(0, 3, 3)).unwrap();
    for (values, depth) in [(2, 3), (3, 2)] {
        assert!(matches!(value.encode_value(&mut ValueBudget::new(0, values, depth)), Err(NC_E_OUT_OF_RANGE)));
        // SAFETY: the successful encoding supplies a fully initialized raw record.
        assert_eq!(
            unsafe { Settings::decode_value(&wire, &mut ValueBudget::new(0, values, depth)) },
            Err(NC_E_OUT_OF_RANGE)
        );
    }
    // Siblings share the cumulative count, but each completed subtree restores depth.
    let mut encode_budget = ValueBudget::new(0, 4, 3);
    value.encode_value(&mut encode_budget).unwrap();
    true.encode_value(&mut encode_budget).unwrap();
    assert!(matches!(true.encode_value(&mut encode_budget), Err(NC_E_OUT_OF_RANGE)));
    let mut decode_budget = ValueBudget::new(0, 4, 3);
    // SAFETY: wire came from the checked encoder and bool uses an unrestricted byte.
    unsafe {
        assert_eq!(Settings::decode_value(&wire, &mut decode_budget), Ok(value));
        assert_eq!(bool::decode_value(&1, &mut decode_budget), Ok(true));
        assert_eq!(bool::decode_value(&1, &mut decode_budget), Err(NC_E_OUT_OF_RANGE));
    }
}

/// Array preflight must include its root and every nested record, then validate bits.
#[test]
fn fixed_arrays_charge_whole_subtrees_and_still_validate_each_element() {
    let value = [Settings { flags: Flags { enabled: true } }; 2];
    // One array plus two Settings/Flags/bool subtrees: seven values, depth four.
    let (mut wire, _) = value.encode_value(&mut ValueBudget::new(0, 7, 4)).unwrap();
    assert!(matches!(value.encode_value(&mut ValueBudget::new(0, 6, 4)), Err(NC_E_OUT_OF_RANGE)));
    assert!(matches!(value.encode_value(&mut ValueBudget::new(0, 7, 3)), Err(NC_E_OUT_OF_RANGE)));
    wire.elements[1].flags.enabled = 7;
    // SAFETY: the raw array is initialized; its invalid boolean must be rejected.
    assert_eq!(
        unsafe { <[Settings; 2]>::decode_value(&wire, &mut ValueBudget::new(0, 7, 4)) },
        Err(NC_E_INVALID_ARG)
    );
}

/// Unequal enum alternatives must pay their selected shape, not the maximum shape.
#[test]
fn variant_dependent_shapes_retain_exact_dynamic_accounting() {
    let idle = Action::Idle;
    let configured = Action::Configure(Settings { flags: Flags { enabled: true } });
    assert_eq!(Action::FIXED_COST, None);
    let (idle_wire, _) = idle.encode_value(&mut ValueBudget::new(0, 1, 1)).unwrap();
    let (configured_wire, _) = configured.encode_value(&mut ValueBudget::new(0, 4, 4)).unwrap();
    assert!(matches!(configured.encode_value(&mut ValueBudget::new(0, 3, 4)), Err(NC_E_OUT_OF_RANGE)));
    // SAFETY: both wires came from checked conversion and contain no indirect data.
    unsafe {
        assert_eq!(Action::decode_value(&idle_wire, &mut ValueBudget::new(0, 1, 1)), Ok(idle));
        assert_eq!(Action::decode_value(&configured_wire, &mut ValueBudget::new(0, 4, 4)), Ok(configured));
        assert_eq!(Action::decode_value(&configured_wire, &mut ValueBudget::new(0, 4, 3)), Err(NC_E_OUT_OF_RANGE));
    }
}

/// Counting known fields together must leave exact shared limits for dynamic fields.
#[test]
fn mixed_records_preserve_cumulative_bytes_values_and_depth() {
    let value = MixedSettings {
        settings: Settings { flags: Flags { enabled: true } },
        title: "ok".to_owned(),
        action: Action::Configure(Settings { flags: Flags { enabled: false } }),
    };
    // Root + Settings(3) + String(1) + Configure(4) = nine values, depth five.
    const { assert!(!MixedSettings::INLINE) };
    let (wire, _storage) = value.encode_value(&mut ValueBudget::new(2, 9, 5)).unwrap();
    for (bytes, values, depth) in [(1, 9, 5), (2, 8, 5), (2, 9, 4)] {
        assert!(matches!(
            value.encode_value(&mut ValueBudget::new(bytes, values, depth)),
            Err(NC_E_OUT_OF_RANGE)
        ));
        // SAFETY: the source and typed guard retain every active wire field.
        assert!(matches!(
            unsafe { MixedSettings::decode_value(&wire, &mut ValueBudget::new(bytes, values, depth)) },
            Err(NC_E_OUT_OF_RANGE)
        ));
    }
    // SAFETY: the retained source supplies the valid string backing.
    let decoded = unsafe { MixedSettings::decode_value(&wire, &mut ValueBudget::new(2, 9, 5)) }.unwrap();
    assert_eq!(decoded.settings, value.settings);
    assert_eq!(decoded.title, value.title);
    assert_eq!(decoded.action, value.action);
}

/// Eight optional levels compose a small value whose largest shape exceeds depth 64.
type Optional8<T> = ComOption<ComOption<ComOption<ComOption<ComOption<ComOption<ComOption<ComOption<T>>>>>>>>;
/// A 64-option chain adds one more level for its scalar leaf.
type Optional64 = Optional8<Optional8<Optional8<Optional8<Optional8<Optional8<Optional8<Optional8<bool>>>>>>>>;

/// Builds eight present levels without allocation or an untyped payload.
fn present8<T>(value: T) -> Optional8<T> {
    use ComOption::Some;
    Some(Some(Some(Some(Some(Some(Some(Some(value))))))))
}

/// A fixed type has the same checked conversion at either depth. Explicit
/// acquisition limits still count only the active fields.
#[test]
fn inline_conversion_checks_active_fields_without_a_default_depth_cap() {
    const { assert!(Optional64::INFALLIBLE_INLINE) };
    let absent: Optional64 = ComOption::None;
    let wire = encode_inline(&absent).unwrap();
    // SAFETY: absent storage has no initialized payload requirement.
    assert_eq!(unsafe { decode_inline::<Optional64>(&wire) }, Ok(absent));
    let deepest = present8(present8(present8(present8(present8(present8(present8(present8(true))))))));
    let wire = encode_inline(&deepest).unwrap();
    // SAFETY: the checked encoder initialized all selected optional fields.
    assert_eq!(unsafe { decode_inline::<Optional64>(&wire) }, Ok(deepest));
    assert!(matches!(
        NcValueRef::new_with_budget(&deepest, &mut ValueBudget::new(0, 65, 64)),
        Err(NC_E_OUT_OF_RANGE)
    ));
    let view = NcValueRef::new_with_budget(&deepest, &mut ValueBudget::new(0, 65, 65)).unwrap();
    assert_eq!(view.to_owned_with_budget(&mut ValueBudget::new(0, 65, 64)), Err(NC_E_OUT_OF_RANGE));
    assert_eq!(view.to_owned_with_budget(&mut ValueBudget::new(0, 65, 65)), Ok(deepest));
}

/// Size does not excuse checking the final active tag.
#[test]
fn large_enum_buffer_still_rejects_malformed_last_tag() {
    let values = vec![Action::Idle; BUFFER_LEN];
    let mut wire = encode_value_buffer(&values).unwrap();
    // SAFETY: wire owns initialized, self-contained enum representations.
    let decoded = unsafe { decode_value_buffer::<Action>(wire.as_ptr(), wire.len() as u64) }.unwrap();
    assert_eq!(decoded.len(), values.len());
    assert!(decoded.iter().all(|value| *value == Action::Idle));
    wire.last_mut().unwrap().tag = 99;
    // SAFETY: unknown raw tags are valid wire integers and must be rejected.
    assert!(matches!(
        unsafe { decode_value_buffer::<Action>(wire.as_ptr(), wire.len() as u64) },
        Err(NC_E_INVALID_TAG)
    ));
}

/// Size does not excuse checking a restricted field in the final record.
#[test]
fn large_fixed_buffer_still_rejects_malformed_last_field() {
    let values = vec![Settings { flags: Flags { enabled: true } }; BUFFER_LEN];
    let mut wire = encode_value_buffer(&values).unwrap();
    // SAFETY: the encoder initialized all wire records.
    let decoded = unsafe { decode_value_buffer::<Settings>(wire.as_ptr(), wire.len() as u64) }.unwrap();
    assert_eq!(decoded, values);
    wire.last_mut().unwrap().flags.enabled = 3;
    // SAFETY: this checked import receives initialized raw bytes.
    assert!(matches!(
        unsafe { decode_value_buffer::<Settings>(wire.as_ptr(), wire.len() as u64) },
        Err(NC_E_INVALID_ARG)
    ));
}

/// Array identity propagates only when every nested element has unrestricted bits.
#[test]
fn numeric_arrays_borrow_in_place_but_boolean_arrays_are_checked() {
    let values = [[Coordinates { x: 1.0, y: 2.0 }; 2]];
    let encoded = EncodedInput::new(NcCopyFromBufferOffset::new(0, &values)).unwrap();
    assert_eq!(encoded.as_ptr().cast::<[Coordinates; 2]>(), values.as_ptr());
    // SAFETY: the encoded guard borrows the original initialized numeric array.
    let decoded = unsafe { DecodedInput::<[Coordinates; 2]>::from_raw(encoded.as_ptr(), encoded.len()) }.unwrap();
    assert_eq!(decoded.as_slice().as_ptr(), values.as_ptr());
    const { assert!(!<[Settings; 2]>::BORROW_ABI_REPR) };
}

/// Identity decode must address the raw pointee rather than a reference variable.
#[test]
fn borrowed_identity_decoder_preserves_distinct_fields_and_array_elements() {
    let values = [Coordinates { x: 13.25, y: -91.5 }, Coordinates { x: -0.125, y: 4097.0 }];
    for value in &values {
        let wire = encode_inline(value).unwrap();
        // SAFETY: this is the initialized wire produced from the live numeric record.
        assert_eq!(unsafe { decode_inline::<Coordinates>(&wire) }.unwrap(), *value);
    }
    let wire = encode_inline(&values).unwrap();
    // SAFETY: array and field bits are initialized and unrestricted.
    assert_eq!(unsafe { decode_inline::<[Coordinates; 2]>(&wire) }.unwrap(), values);
    assert_eq!(NcValueRef::new(&values).unwrap().to_owned().unwrap(), values);
}

/// The live enum layout is independent of saved ordinals. A saved object
/// reference, in contrast, includes the complete declared interface signature.
#[test]
fn copied_layout_saved_identities() {
    use neocogi_com_sdk::idl_metadata::{FieldMetadata, InterfaceIdentity, NamedValue, ValueType};
    use neocogi_com_sdk::persistence::schema::{ClassSchema, encode_schema, saved_type_id, schema_len};

    const SHAPE: ClassSchema = ClassSchema::record(
        "test.Action",
        &[FieldMetadata {
            name: "action",
            ty: ValueType::Named(NamedValue::of::<Action>()),
        }],
    );
    const ID: NcInterfaceId = ICheckAbi::INTERFACE_ID;
    const LINK: ClassSchema = ClassSchema::record(
        "test.Target",
        &[FieldMetadata {
            name: "target",
            ty: ValueType::Object(InterfaceIdentity {
                iid: ID.iid,
                // SAFETY: the generated interface supplies a static digest.
                abi_signature: unsafe { ID.abi_signature.as_digest() }.unwrap(),
            }),
        }],
    );
    const SHAPE_BYTES: [u8; schema_len(SHAPE)] = encode_schema(SHAPE);
    const LINK_BYTES: [u8; schema_len(LINK)] = encode_schema(LINK);
    // Captured from the identical schema on the previous ABI v4 WIP head.
    assert_eq!(
        saved_type_id(SHAPE.nominal, &SHAPE_BYTES).guid,
        "57766fa9-b3d0-5ffa-8381-d0e956883ae6".parse().unwrap()
    );
    let current = saved_type_id(LINK.nominal, &LINK_BYTES).guid;
    assert_ne!(current, "7607bfe6-9952-5f1f-af52-6d2df223ff40".parse().unwrap());
    assert_ne!(current, "11434163-6558-53e7-8631-e4886c3833ba".parse().unwrap());
    assert_ne!(current, "cb665971-4a18-5e75-94d0-da6b78f31203".parse().unwrap());
    assert_eq!(current, "b4039b8b-07f7-5d66-bac1-57115601c02b".parse().unwrap());
}

/// Reject earlier contracts for this IID without invoking an incompatible slot.
#[test]
fn stale_copied_layout_and_output_signatures_are_rejected() {
    const OLD: [u8; 32] = [
        170, 36, 88, 47, 85, 124, 113, 37, 107, 214, 177, 97, 174, 139, 60, 169, 106, 106, 60, 23, 111, 14, 227, 29, 69, 97, 147, 78, 137, 29, 45, 69,
    ];
    // Same physical layout at d03ab616, before signing producer-valid output.
    const CHECKED_OUTPUT: [u8; 32] = [
        3, 125, 71, 168, 65, 72, 84, 52, 121, 160, 147, 210, 175, 0, 67, 119, 194, 230, 5, 79, 180, 230, 177, 202, 230, 151, 102, 74, 42, 37, 63, 108,
    ];
    let id = ICheckAbi::INTERFACE_ID;
    let check = ComArc::<ICheckAbi>::new(Check);
    let raw = check.as_raw();
    let prefix = ComRaw {
        object: raw.object,
        vtable: raw.vtable.cast::<IUnknownVTable>(),
    };
    // Signature at 79291169, with native status on ordinary slots.
    const STATUS_RETURN: &[u8; 32] = b"\x12\x7F\xDA\xA3\xC3\xCD\x96\xB4\xF1\xBD\xDE\xC42\xFCY+;/\xC2\x03X\xF1H\xEB\xCEK\xBD\xE2\x81\xCB\xFB\x16";
    for previous in [&OLD, &CHECKED_OUTPUT, STATUS_RETURN] {
        let stale = NcInterfaceId::new(id.iid, NcAbiDigest::from_static(previous));
        // SAFETY: the live generated table begins with its interface identity.
        assert_eq!(unsafe { neocogi_com::testing::validate_iunknown(prefix, &stale) }, Err(NC_E_ABI_VERSION));
    }
}

/// Transform slices through a real vtable. A failed series of pushes must never
/// publish a prefix, even when the caller reuses a previously successful buffer.
#[test]
fn copied_slices_transform_into_reusable_and_stack_storage() {
    let echo = ComArc::<ICheckAbi>::new(Check);
    let on = Action::Configure(Settings { flags: Flags { enabled: true } });
    let input = [Action::Idle, on, Action::Idle];
    let mut out = NcOutputBuffer::<Action>::new();
    for capacity in [0, 2, 3, 2, 4] {
        let result = echo.actions(input.as_slice().into(), out.output(0, capacity));
        if capacity < input.len() {
            assert_eq!(result, ComResult::Err(NC_E_OUT_OF_RANGE));
            assert!(out.is_empty());
        } else {
            assert_eq!(result, ComResult::Ok(()));
            assert_eq!(out.as_slice(), &[on, Action::Idle, on]);
        }
    }
    let mut slots = [core::mem::MaybeUninit::<Action>::uninit(); 4];
    let mut count = 99;
    let output = NcOutput::from_slots(12, &mut slots, &mut count).unwrap();
    let page = NcCopyFromBufferOffset::new(7, &input[1..]);
    assert_eq!(echo.actions(page, output), ComResult::Ok(()));
    assert_eq!(count, 2);
    // SAFETY: the generated caller published exactly two validated elements.
    assert_eq!(unsafe { [slots[0].assume_init(), slots[1].assume_init()] }, [Action::Idle, on]);
}
