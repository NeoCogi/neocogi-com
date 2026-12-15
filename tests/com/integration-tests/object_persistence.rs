//! Caller-local class admission and retry after allocation refusal.

extern crate neocogi_com_host as _;

#[path = "support/allocation_probe.rs"]
mod allocation_probe;

use neocogi_com_sdk::{
    ComArc, ComBox, ComMut, ComOption, ComRaw, ComResult, IUnknown, NC_E_INVALID_ARG, NC_E_NOT_FOUND, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE, NcRawSharedOwner, NcStatus,
    __ComSharedInner, com_object, guid_from_qualified_name,
};
use neocogi_com_sdk::persistence::{
    GraphLimits, IObjectReaderAbi, IObjectWriterAbi, IPersistable, NcArcReadEntry, NcPersistenceConstructors, ObjectFactoryRegistry, ObjectReader,
    ObjectWriter, ReadObject, WeakSlot, read_arc_for, restore_arc, save_arc, test_support::{ManualWriter, WriteFixture},
};
use neocogi_com_sdk::serialization::Limits;
use std::{cell::Cell, rc::Rc};

#[com_object(persist = "nc.tests.SharedValue")]
struct Value {
    data: u32,
}

impl ReadObject for Value {
    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        let (data,) = Self::read_fields(reader)?;
        Ok(Self { data })
    }
}

#[com_object(persist = "nc.tests.Outcome")]
struct Outcome {
    result: Result<Option<u32>, bool>,
}

impl ReadObject for Outcome {
    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        let (result,) = Self::read_fields(reader)?;
        Ok(Self { result })
    }
}

/// An alternate implementation with the same persisted fields as `Outcome`.
#[com_object(persist = "nc.tests.Outcome")]
struct ComOutcome {
    result: ComResult<ComOption<u32>, bool>,
}

impl ReadObject for ComOutcome {
    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        let (result,) = Self::read_fields(reader)?;
        Ok(Self { result })
    }
}

#[test]
fn result_fields_round_trip_in_canonical_graph_formats() {
    let runtime = neocogi_com_host::initialize_runtime();
    let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
    registry.register_arc::<Outcome>().unwrap();
    let mut com_registry = ObjectFactoryRegistry::new(&runtime).unwrap();
    com_registry.register_arc::<ComOutcome>().unwrap();
    let limits = GraphLimits::default();
    for factory in [neocogi_com_serialization::ncb::factory(), neocogi_com_serialization::json::factory()] {
        let format = neocogi_com_sdk::serialization::Format::new(factory, Limits::default());
        let mut documents = Vec::new();
        for result in [Ok(Some(19)), Ok(None), Err(true)] {
            let original = ComArc::<IUnknown>::new(Outcome { result });
            let alternate = ComArc::<IUnknown>::new(ComOutcome { result: result.map(ComOption::from).into() });
            assert_eq!(original.com_typeid(), alternate.com_typeid());
            let bytes = save_arc(&format, &registry, &original, limits).unwrap();
            assert_eq!(save_arc(&format, &com_registry, &alternate, limits).unwrap(), bytes);
            let restored = restore_arc::<IUnknown>(&format, &registry, &bytes, limits).unwrap();
            assert_eq!(save_arc(&format, &registry, &restored, limits).unwrap(), bytes);
            let restored = restore_arc::<IUnknown>(&format, &com_registry, &bytes, limits).unwrap();
            assert_eq!(save_arc(&format, &com_registry, &restored, limits).unwrap(), bytes);
            assert!(!documents.contains(&bytes));
            documents.push(bytes);
        }
    }
}

mod graph_option_codec {
    use super::*;
    use neocogi_com_sdk::serialization::Format;

    thread_local! {
        /// Only the named format allows fields to be visited out of order.
        static REVERSE_FIELDS: Cell<bool> = const { Cell::new(false) };
    }

    #[com_object(persist = "nc.tests.GraphOptions")]
    struct Generated {
        option: Option<Option<u16>>,
        sequence: [u16; 2],
    }

    impl ReadObject for Generated {
        fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
            let (option, sequence) = Self::read_fields(reader)?;
            Ok(Self { option, sequence })
        }
    }

    #[com_object(persist = "nc.tests.GraphOptions")]
    struct Independent {
        option: Option<Option<u16>>,
        sequence: [u16; 2],
    }

    impl WriteFixture for Independent {
        fn write_fixture(&self, writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus> {
            ObjectWriter::new(writer).object(2, |writer| {
                let option = |writer: &mut ObjectWriter<'_>| writer.field("option", |writer| writer.write_value(&self.option));
                let sequence = |writer: &mut ObjectWriter<'_>| writer.field("sequence", |writer| writer.write_value(&self.sequence));
                if REVERSE_FIELDS.get() {
                    sequence(writer)?;
                    option(writer)
                } else {
                    option(writer)?;
                    sequence(writer)
                }
            })
        }
    }

    impl ReadObject for Independent {
        fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
            reader.record(2, |reader| {
                let (option, sequence) = if REVERSE_FIELDS.get() {
                    let sequence = reader.required("sequence", ObjectReader::read_value)?;
                    let option = reader.required("option", ObjectReader::read_value)?;
                    (option, sequence)
                } else {
                    let option = reader.required("option", ObjectReader::read_value)?;
                    let sequence = reader.required("sequence", ObjectReader::read_value)?;
                    (option, sequence)
                };
                Ok(Self { option, sequence })
            })
        }
    }

    #[test]
    fn object_helpers_and_generated_fields_read_each_others_options_and_sequences() {
        let runtime = neocogi_com_host::initialize_runtime();
        let mut generated = ObjectFactoryRegistry::new(&runtime).unwrap();
        let mut independent = ObjectFactoryRegistry::new(&runtime).unwrap();
        generated.register_arc::<Generated>().unwrap();
        independent.register_arc::<ManualWriter<Independent, false>>().unwrap();
        let graph = GraphLimits::default();
        for (can_reorder, factory) in [
            (false, neocogi_com_serialization::ncb::factory()),
            (true, neocogi_com_serialization::json::factory()),
            (true, neocogi_com_serialization::json::graph_factory()),
        ] {
            let format = Format::new(factory, Limits::default());
            for option in [None, Some(None), Some(Some(17))] {
                let prepare = |sequence| (
                    ComArc::<IUnknown>::new(Generated { option, sequence }),
                    ComArc::<IUnknown>::new(ManualWriter(Independent { option, sequence })),
                );
                let (source, other) = prepare([3, 8]);
                let canonical = save_arc(&format, &generated, &source, graph).unwrap();
                assert_eq!(save_arc(&format, &independent, &other, graph).unwrap(), canonical);

                REVERSE_FIELDS.set(can_reorder);
                let written = save_arc(&format, &independent, &other, graph).unwrap();
                let restored = restore_arc::<IUnknown>(&format, &generated, &written, graph).unwrap();
                assert_eq!(save_arc(&format, &generated, &restored, graph).unwrap(), canonical);
                let restored = restore_arc::<IUnknown>(&format, &independent, &canonical, graph).unwrap();
                assert_eq!(save_arc(&format, &independent, &restored, graph).unwrap(), written);
                REVERSE_FIELDS.set(false);

                let (_, reversed_sequence) = prepare([8, 3]);
                let written = save_arc(&format, &independent, &reversed_sequence, graph).unwrap();
                assert_ne!(written, canonical);
                let restored = restore_arc::<IUnknown>(&format, &generated, &written, graph).unwrap();
                assert_eq!(save_arc(&format, &generated, &restored, graph).unwrap(), written);
            }
        }
    }
}

mod encoded_names {
    use super::*;
    use neocogi_com_sdk::serialization::Format;

    #[allow(unused_imports, unused_macros)]
    mod test_contracts {
        include!(concat!(env!("OUT_DIR"), "/test_contracts.rs"));
    }
    extern crate self as fixture_persistence_labels;
    test_contracts::persistence_labels!();
    use self::__nc_fixture_persistence_labels::__nc_persist_value_WeakOutcome;

    /// Weak references inside both standard enums use the same fixup as direct slots.
    #[com_object(persist = "nc.tests.StandardEnumWeakRoot")]
    struct StandardEnumWeakRoot {
        data: __nc_persist_value_WeakOutcome,
        owner: ComArc<IUnknown>,
    }

    impl ReadObject for StandardEnumWeakRoot {
        fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
            let (data, owner) = Self::read_fields(reader)?;
            Ok(Self { data, owner })
        }
    }

    #[test]
    fn generated_standard_enum_fields_restore_deferred_weak_references() {
        let runtime = neocogi_com_host::initialize_runtime();
        let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
        registry.register_arc::<Value>().unwrap();
        registry.register_arc::<StandardEnumWeakRoot>().unwrap();
        let graph = GraphLimits::default();
        for factory in [neocogi_com_serialization::ncb::factory(), neocogi_com_serialization::json::factory()] {
            let format = Format::new(factory, Limits::default());
            let owner = ComArc::<IUnknown>::new(Value { data: 41 });
            let weak = WeakSlot::try_new(Some(owner.try_downgrade().unwrap())).unwrap();
            for outcome in [ComResult::Ok(ComOption::Some(weak)), ComResult::Ok(ComOption::None), ComResult::Err(23)] {
                let data = __nc_persist_value_WeakOutcome { outcome };
                let original = ComArc::<IUnknown>::new(StandardEnumWeakRoot { data, owner: owner.clone() });
                let bytes = save_arc(&format, &registry, &original, graph).unwrap();
                let restored = restore_arc::<IUnknown>(&format, &registry, &bytes, graph).unwrap();
                assert_eq!(save_arc(&format, &registry, &restored, graph).unwrap(), bytes);
            }
        }
    }

    /// Exercises the generated record-field selector independently of enum cases.
    #[com_object(persist = "nc.tests.PersistenceLongField")]
    struct LongField {
        calibration_field_whose_name_is_longer_than_the_complete_binary_persistence_document_and_is_only_encoded_in_the_text_format: u16,
    }

    impl ReadObject for LongField {
        fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
            let (calibration_field_whose_name_is_longer_than_the_complete_binary_persistence_document_and_is_only_encoded_in_the_text_format,) =
                Self::read_fields(reader)?;
            Ok(Self {
                calibration_field_whose_name_is_longer_than_the_complete_binary_persistence_document_and_is_only_encoded_in_the_text_format,
            })
        }
    }

    /// Its short field name isolates the generated variant selector.
    #[com_object(persist = "nc.tests.PersistenceLongCase")]
    struct CaseValue {
        data: LongCase,
    }

    impl ReadObject for CaseValue {
        fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
            let (data,) = Self::read_fields(reader)?;
            Ok(Self { data })
        }
    }

    #[test]
    fn counted_binary_and_both_json_writers_admit_the_exact_encoded_size() {
        let runtime = neocogi_com_host::initialize_runtime();
        let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
        registry.register_arc::<LongField>().unwrap();
        registry.register_arc::<CaseValue>().unwrap();
        let field = ComArc::<IUnknown>::new(LongField {
            calibration_field_whose_name_is_longer_than_the_complete_binary_persistence_document_and_is_only_encoded_in_the_text_format: 42,
        });
        let case = ComArc::<IUnknown>::new(CaseValue {
            data: LongCase::ExtendedCalibrationVariantNameThatTheCountedBinaryFormatValidatesAsUtf8BeforeEncodingOnlyTheOrdinalAndIsLongerThanTheCompleteBinaryPersistenceDocumentForThisFixture(17),
        });
        let graph = GraphLimits::default();
        for (label, owner) in [
            (
                "calibration_field_whose_name_is_longer_than_the_complete_binary_persistence_document_and_is_only_encoded_in_the_text_format",
                &field,
            ),
            (
                "ExtendedCalibrationVariantNameThatTheCountedBinaryFormatValidatesAsUtf8BeforeEncodingOnlyTheOrdinalAndIsLongerThanTheCompleteBinaryPersistenceDocumentForThisFixture",
                &case,
            ),
        ] {
            for (writes_names, factory) in [
                (false, neocogi_com_serialization::ncb::factory()),
                (true, neocogi_com_serialization::json::factory()),
                (true, neocogi_com_serialization::json::graph_factory()),
            ] {
                let format = Format::new(factory.try_clone().unwrap(), Limits::default());
                let expected = save_arc(&format, &registry, owner, graph).unwrap();
                if writes_names {
                    assert!(expected.windows(label.len()).any(|bytes| bytes == label.as_bytes()), "{label}");
                } else {
                    assert!(label.len() > expected.len(), "{label}");
                }
                let exact = Limits { bytes: expected.len(), ..Limits::default() };
                let format = Format::new(factory.try_clone().unwrap(), exact);
                assert_eq!(save_arc(&format, &registry, owner, graph).unwrap(), expected);
                let restored = restore_arc::<IUnknown>(&format, &registry, &expected, graph).unwrap();
                assert_eq!(save_arc(&format, &registry, &restored, graph).unwrap(), expected);

                let format = Format::new(factory, Limits { bytes: exact.bytes - 1, ..exact });
                assert_eq!(save_arc(&format, &registry, owner, graph), Err(NC_E_OUT_OF_RANGE));
            }
        }
    }
}

#[test]
fn registries_keep_constructor_admission_local() {
    let runtime = neocogi_com_host::initialize_runtime();
    let mut first = ObjectFactoryRegistry::new(&runtime).unwrap();
    let mut second = ObjectFactoryRegistry::new(&runtime).unwrap();
    let format = neocogi_com_serialization::ncb::format(Limits::default());
    let value = ComArc::<IUnknown>::new(Value { data: 42 });
    let limits = GraphLimits::default();
    first.register_arc::<Value>().unwrap();
    assert_eq!(first.register_arc::<Value>(), Err(NC_E_INVALID_ARG));
    let bytes = save_arc(&format, &first, &value, limits).unwrap();
    assert_eq!(save_arc(&format, &second, &value, limits), Err(NC_E_NOT_FOUND));
    assert_eq!(restore_arc::<IUnknown>(&format, &second, &bytes, limits).unwrap_err(), NC_E_NOT_FOUND);
    drop(first);

    second.register_arc::<Value>().unwrap();
    let restored = restore_arc::<IUnknown>(&format, &second, &bytes, limits).unwrap();
    assert_eq!(save_arc(&format, &second, &restored, limits).unwrap(), bytes);
}

#[test]
fn graph_save_and_restore_can_retry_after_allocation_refusal() {
    let runtime = neocogi_com_host::initialize_runtime();
    let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
    registry.register_arc::<Value>().unwrap();
    let value = ComArc::<IUnknown>::new(Value { data: 73 });
    let limits = GraphLimits::default();
    for factory in [
        neocogi_com_serialization::ncb::factory(),
        neocogi_com_serialization::json::factory(),
        neocogi_com_serialization::json::graph_factory(),
    ] {
        let format = neocogi_com_sdk::serialization::Format::new(factory, Limits::default());
        let probe = allocation_probe::Probe::start(None);
        let saved = save_arc(&format, &registry, &value, limits);
        let writes = probe.finish().attempts;
        let expected = saved.unwrap();
        for ordinal in 1..=writes {
            let probe = allocation_probe::Probe::start(Some(ordinal));
            let failed = save_arc(&format, &registry, &value, limits);
            assert_eq!(probe.finish().denied, 1, "save request {ordinal}");
            assert_eq!(failed, Err(NC_E_OUT_OF_MEMORY), "save request {ordinal}");
        }

        let probe = allocation_probe::Probe::start(None);
        let restored = restore_arc::<IUnknown>(&format, &registry, &expected, limits);
        let reads = probe.finish().attempts;
        drop(restored.unwrap());
        for ordinal in 1..=reads {
            let probe = allocation_probe::Probe::start(Some(ordinal));
            let failed = restore_arc::<IUnknown>(&format, &registry, &expected, limits);
            assert_eq!(probe.finish().denied, 1, "restore request {ordinal}");
            assert_eq!(failed.unwrap_err(), NC_E_OUT_OF_MEMORY, "restore request {ordinal}");
        }

        let restored = restore_arc::<IUnknown>(&format, &registry, &expected, limits).unwrap();
        assert_eq!(save_arc(&format, &registry, &restored, limits).unwrap(), expected);
    }
}

#[test]
fn impossible_type_framing_is_rejected_before_the_first_reservation() {
    let runtime = neocogi_com_host::initialize_runtime();
    let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
    registry.register_arc::<Value>().unwrap();
    let owner = ComArc::<IUnknown>::new(Value { data: 41 });
    for limits in [
        Limits { elements: 15, ..Limits::default() },
        Limits { depth: 3, ..Limits::default() },
        Limits { values: 19, ..Limits::default() },
    ] {
        let format = neocogi_com_serialization::ncb::format(limits);
        let probe = allocation_probe::Probe::start(Some(0));
        let result = save_arc(&format, &registry, &owner, GraphLimits::default());
        let report = probe.finish();
        assert_eq!(result, Err(NC_E_OUT_OF_RANGE), "{limits:?}");
        assert_eq!(report.attempts, 0, "{limits:?}");
    }
}

#[test]
fn rust_save_allocates_one_caller_buffer_after_codec_finish() {
    let runtime = neocogi_com_host::initialize_runtime();
    let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
    registry.register_arc::<Value>().unwrap();
    let format = neocogi_com_serialization::ncb::format(Limits::default());
    let owner = ComArc::<IUnknown>::new(Value { data: 17 });
    let limits = GraphLimits::default();
    let expected = save_arc(&format, &registry, &owner, limits).unwrap();
    let layout = std::alloc::Layout::array::<u8>(expected.len()).unwrap();
    // The NCB encoder and graph storage use their own growth capacities.
    // Observe only the exact byte extent of the finished caller buffer.
    let probe = allocation_probe::Probe::matching(layout, None);
    let bytes = save_arc(&format, &registry, &owner, limits);
    let report = probe.finish();
    assert_eq!(bytes, Ok(expected.clone()));
    assert_eq!(report.attempts, 1);
    let probe = allocation_probe::Probe::matching(layout, Some(1));
    let refused = save_arc(&format, &registry, &owner, limits);
    let report = probe.finish();
    assert_eq!(refused, Err(NC_E_OUT_OF_MEMORY));
    assert_eq!(report.denied, 1);
    assert_eq!(save_arc(&format, &registry, &owner, limits), Ok(expected));
}

/// An independently enrolled older reader can construct the current allocation.
#[test]
fn historical_type_id_selects_only_its_registered_reader() {
    use core::sync::atomic::{AtomicUsize, Ordering};
    static OLD_READS: AtomicUsize = AtomicUsize::new(0);

    /// Uses the current field layout while recording selection of the alias.
    unsafe extern "C" fn read_old(reader: ComRaw<IObjectReaderAbi>, out: *mut NcRawSharedOwner<IUnknown>) -> NcStatus {
        OLD_READS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: the caller lends the exact scoped reader and writable owner result.
        unsafe { read_arc_for::<Value>(reader, out) }
    }

    let runtime = neocogi_com_host::initialize_runtime();
    let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
    registry.register_arc::<Value>().unwrap();
    let alias = guid_from_qualified_name("nc.tests.SharedValue.old");
    let row = NcArcReadEntry {
        type_info: __ComSharedInner::<Value>::type_info(),
        saved_alias: alias,
        read: Some(read_old),
    };
    let provider = NcPersistenceConstructors {
        size: core::mem::size_of::<NcPersistenceConstructors>(),
        plugin_id: guid_from_qualified_name("nc.tests.SharedValue.provider"),
        arcs: &row,
        arc_count: 1,
        boxes: core::ptr::null(),
        box_count: 0,
    };
    // SAFETY: the provider and row are live during import. Type info and code
    // are linked for the lifetime of the registry.
    unsafe { registry.import_static(&provider) }.unwrap();
    assert_eq!(unsafe { registry.import_static(&provider) }, Err(NC_E_INVALID_ARG));

    let format = neocogi_com_serialization::ncb::format(Limits::default());
    let limits = GraphLimits::default();
    let source = ComArc::<IUnknown>::new(Value { data: 41 });
    let current = save_arc(&format, &registry, &source, limits).unwrap();
    restore_arc::<IUnknown>(&format, &registry, &current, limits).unwrap();
    assert_eq!(OLD_READS.load(Ordering::Relaxed), 0);
    let mut historical = current.clone();
    // NCB starts with its marker and the document, type list and GUID array
    // counts. The first leaf in the type list is the only class GUID.
    assert_eq!(&historical[16..32], &source.com_typeid().guid.to_uuid_bytes());
    historical[16..32].copy_from_slice(&alias.to_uuid_bytes());
    let value = restore_arc::<IUnknown>(&format, &registry, &historical, limits).unwrap();
    assert_eq!(value.com_typeid(), source.com_typeid());
    assert_eq!(OLD_READS.load(Ordering::Relaxed), 1);
    assert_eq!(save_arc(&format, &registry, &value, limits).unwrap(), current);
}

/// A writer deliberately supplies its two stable allocations in a different order.
#[com_object(persist = "nc.tests.ChangedReferences")]
struct ChangedReferences {
    first: ComArc<IUnknown>,
    second: ComArc<IUnknown>,
    #[com_persist(skip)]
    calls: Rc<Cell<u32>>,
}

impl WriteFixture for ChangedReferences {
    fn write_fixture(&self, writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus> {
        let calls = self.calls.get();
        self.calls.set(calls + 1);
        if calls == 0 {
            return IPersistable::write(self, writer);
        }
        let mut writer = ObjectWriter::new(writer);
        // The scoped adapter must retain the first failure even if the
        // provider ignores it and returns success.
        let _ = writer.object(2, |writer| {
            writer.field("first", |writer| writer.write_arc(&self.second))?;
            writer.field("second", |writer| writer.write_arc(&self.first))
        });
        Ok(())
    }
}

impl ReadObject for ChangedReferences {
    fn read(_: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        unreachable!("the writer emits no document")
    }
}

#[test]
fn changed_owning_reference_order_fails_even_if_the_writer_returns_success() {
    let runtime = neocogi_com_host::initialize_runtime();
    let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
    registry.register_arc::<ChangedReferences>().unwrap();
    registry.register_arc::<Value>().unwrap();
    let calls = Rc::new(Cell::new(0));
    let root = ComArc::<IUnknown>::new(ManualWriter(ChangedReferences {
        first: ComArc::new(Value { data: 1 }),
        second: ComArc::new(Value { data: 2 }),
        calls: Rc::clone(&calls),
    }));
    let format = neocogi_com_serialization::ncb::format(Limits::default());
    assert_eq!(save_arc(&format, &registry, &root, GraphLimits::default()), Err(NC_E_INVALID_ARG));
    assert_eq!(calls.get(), 2);
}

/// One level of inline storage, optionally containing a further owned box.
#[com_object(ownership = exclusive, persist = "nc.tests.InlineChange")]
struct BoxedValue {
    nested: Option<ComBox<IUnknown>>,
}

impl ReadObject for BoxedValue {
    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        let (nested,) = Self::read_fields(reader)?;
        Ok(Self { nested })
    }
}

#[derive(Clone, Copy)]
enum WriterChange {
    MoreBoxes,
    MoreWeakReferences,
}

/// A test provider changes its values during the second traversal.
#[com_object(persist = "nc.tests.SecondPassChange")]
struct SecondPassChange {
    target: ComArc<IUnknown>,
    inline: ComBox<IUnknown>,
    weak: Vec<WeakSlot<IUnknown>>,
    #[com_persist(skip)]
    change: WriterChange,
    #[com_persist(skip)]
    replacement: ComBox<IUnknown>,
    #[com_persist(skip)]
    written: Cell<bool>,
}

impl WriteFixture for SecondPassChange {
    fn write_fixture(&self, writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus> {
        if !self.written.replace(true) {
            return IPersistable::write(self, writer);
        }

        let mut writer = ObjectWriter::new(writer);
        writer.object(3, |writer| {
            writer.field("target", |writer| writer.write_arc(&self.target))?;
            let inline = match self.change {
                WriterChange::MoreBoxes => &self.replacement,
                WriterChange::MoreWeakReferences => &self.inline,
            };
            writer.field("inline", |writer| writer.write_box(inline))?;
            writer.field("weak", |writer| match self.change {
                WriterChange::MoreBoxes => writer.sequence(0, |_| Ok(())),
                WriterChange::MoreWeakReferences => {
                    let weak = self.target.try_downgrade()?;
                    writer.sequence(2, |writer| {
                        writer.write_weak(&weak)?;
                        writer.write_weak(&weak)
                    })
                }
            })
        })
    }
}

impl ReadObject for SecondPassChange {
    fn read(_: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        unreachable!("the writer emits no document")
    }
}

#[test]
fn second_pass_enforces_box_counts_weak_counts_and_owning_paths() {
    use WriterChange::*;
    let runtime = neocogi_com_host::initialize_runtime();
    let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
    registry.register_arc::<SecondPassChange>().unwrap();
    registry.register_arc::<Value>().unwrap();
    registry.register_box::<BoxedValue>().unwrap();
    let defaults = GraphLimits::default();
    let format = neocogi_com_serialization::ncb::format(Limits::default());
    for (change, limits, expected) in [
        (MoreBoxes, GraphLimits { objects: 3, ..defaults }, NC_E_OUT_OF_RANGE),
        (MoreBoxes, defaults, NC_E_INVALID_ARG),
        // The first unexpected weak reference fails before the second could exceed the limit.
        (MoreWeakReferences, GraphLimits { pending_weaks: 1, ..defaults }, NC_E_INVALID_ARG),
    ] {
        let root = ComArc::<IUnknown>::new(ManualWriter(SecondPassChange {
            target: ComArc::new(Value { data: 42 }),
            inline: ComBox::new(BoxedValue { nested: None }),
            weak: Vec::new(),
            change,
            replacement: ComBox::new(BoxedValue {
                nested: Some(ComBox::new(BoxedValue { nested: None })),
            }),
            written: Cell::new(false),
        }));
        assert_eq!(save_arc(&format, &registry, &root, limits), Err(expected));
    }
}

mod graph_entry_limits {
    use super::*;
    use neocogi_com_sdk::{
        NcCopyFromBufferOffset, NC_E_CLOSED,
        persistence::{restore_box, save_box},
        serialization::{Format, IDeserializerAbi, ISerializationFormat, ISerializationFormatAbi, ISerializationFormatVtblFor, ISerializerAbi},
    };

    /// Records entry into the actual generated format methods without opening sessions.
    #[derive(Default)]
    struct Opens {
        writers: Cell<usize>,
        readers: Cell<usize>,
    }

    #[com_object(ISerializationFormat)]
    struct CountingFormat {
        #[com_persist(skip)]
        opens: Rc<Opens>,
    }

    impl ISerializationFormat for CountingFormat {
        fn create_serializer(&self, _: u64, _: u32, _: u32, _: u64) -> Result<ComBox<ISerializerAbi>, NcStatus> {
            self.opens.writers.set(self.opens.writers.get() + 1);
            Err(NC_E_CLOSED)
        }

        fn create_deserializer(&self, _: NcCopyFromBufferOffset<'_, u8>, _: u64, _: u32, _: u32, _: u64) -> Result<ComBox<IDeserializerAbi>, NcStatus> {
            self.opens.readers.set(self.opens.readers.get() + 1);
            Err(NC_E_CLOSED)
        }
    }

    /// An empty root exercises boxed admission independently of field limits.
    #[com_object(ownership = exclusive, persist = "nc.tests.GraphEntryBox")]
    struct InlineRoot {}

    impl ReadObject for InlineRoot {
        fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
            Self::read_fields(reader)?;
            Ok(Self {})
        }
    }

    #[test]
    fn each_zero_graph_entry_bound_refuses_before_opening_the_format() {
        let runtime = neocogi_com_host::initialize_runtime();
        let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
        registry.register_arc::<Value>().unwrap();
        registry.register_box::<InlineRoot>().unwrap();
        let shared = ComArc::<IUnknown>::new(Value { data: 11 });
        let boxed = ComBox::<IUnknown>::new(InlineRoot {});
        let opens = Rc::new(Opens::default());
        let graph = GraphLimits::default();
        let codec = Limits::default();
        let format = |limits| Format::new(ComArc::new(CountingFormat { opens: Rc::clone(&opens) }), limits);

        for (graph, codec) in [
            (GraphLimits { types: 0, ..graph }, codec),
            (GraphLimits { objects: 0, ..graph }, codec),
            (GraphLimits { object_depth: 0, ..graph }, codec),
            (graph, Limits { depth: 0, ..codec }),
        ] {
            let format = format(codec);
            assert_eq!(save_arc(&format, &registry, &shared, graph), Err(NC_E_OUT_OF_RANGE));
            assert_eq!(save_box(&format, &registry, &boxed, graph), Err(NC_E_OUT_OF_RANGE));
            assert_eq!(restore_arc::<IUnknown>(&format, &registry, &[0], graph).unwrap_err(), NC_E_OUT_OF_RANGE);
            assert_eq!(restore_box::<IUnknown>(&format, &registry, &[0], graph).unwrap_err(), NC_E_OUT_OF_RANGE);
            assert_eq!((opens.writers.get(), opens.readers.get()), (0, 0));
        }

        // Admission alone succeeds. Discovery of the root reference fails
        // before any call to an otherwise refusing format.
        let limits = GraphLimits { references: 0, ..graph };
        assert_eq!(save_arc(&format(codec), &registry, &shared, limits), Err(NC_E_OUT_OF_RANGE));
        assert_eq!(opens.writers.get(), 0);

        // Apply the same host caps before converting codec limits to u32.
        let permissive = format(Limits { depth: usize::MAX, elements: usize::MAX, ..codec });
        assert_eq!(save_arc(&permissive, &registry, &shared, graph), Err(NC_E_CLOSED));
        assert_eq!(opens.writers.get(), 1);

        // Positive bounds reach the format and propagate its independent refusal.
        let format = format(codec);
        assert_eq!(save_arc(&format, &registry, &shared, graph), Err(NC_E_CLOSED));
        assert_eq!(save_box(&format, &registry, &boxed, graph), Err(NC_E_CLOSED));
        assert_eq!(restore_arc::<IUnknown>(&format, &registry, &[0], graph).unwrap_err(), NC_E_CLOSED);
        assert_eq!(restore_box::<IUnknown>(&format, &registry, &[0], graph).unwrap_err(), NC_E_CLOSED);
        assert_eq!((opens.writers.get(), opens.readers.get()), (3, 2));
    }
}

mod shared_traversal {
    use super::*;
    use neocogi_com_sdk::{
        ComObject, NC_E_CLOSED,
        persistence::{PersistField, restore_box, save_box},
        serialization::Format,
    };
    use std::ptr::NonNull;

    thread_local! {
        /// Per-worker observations from real generated writer and reader calls.
        static WRITES: Cell<usize> = const { Cell::new(0) };
        static READS: Cell<usize> = const { Cell::new(0) };
        static DROPS: Cell<usize> = const { Cell::new(0) };
        /// Arms one refusal after a successful writer has recorded its references.
        static FAIL_AFTER_WRITE: Cell<bool> = const { Cell::new(false) };
        static PROBE: std::cell::RefCell<Option<allocation_probe::Probe>> = const { std::cell::RefCell::new(None) };
    }

    /// A direct owning reference adds one object hop and no aggregate.
    #[com_object(persist = "nc.tests.TraversalLink")]
    struct Link {
        child: ComArc<IUnknown>,
        /// A provider can refuse after successfully writing its own record.
        #[com_persist(skip)]
        refuse: Option<NcStatus>,
    }

    impl WriteFixture for Link {
        fn write_fixture(&self, writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus> {
            WRITES.set(WRITES.get() + 1);
            IPersistable::write(self, writer)?;
            if FAIL_AFTER_WRITE.replace(false) {
                PROBE.with(|probe| *probe.borrow_mut() = Some(allocation_probe::Probe::start(Some(1))));
            }
            self.refuse.map_or(Ok(()), Err)
        }
    }

    impl ReadObject for Link {
        fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
            let (child,) = Self::read_fields(reader)?;
            READS.set(READS.get() + 1);
            Ok(Self { child, refuse: None })
        }
    }

    impl Drop for Link {
        fn drop(&mut self) {
            DROPS.set(DROPS.get() + 1);
        }
    }

    /// The last provider has no further owning references.
    #[com_object(persist = "nc.tests.TraversalLeaf")]
    struct Leaf {}

    impl WriteFixture for Leaf {
        fn write_fixture(&self, writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus> {
            WRITES.set(WRITES.get() + 1);
            IPersistable::write(self, writer)
        }
    }

    impl ReadObject for Leaf {
        fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
            Self::read_fields(reader)?;
            READS.set(READS.get() + 1);
            Ok(Self {})
        }
    }

    impl Drop for Leaf {
        fn drop(&mut self) {
            DROPS.set(DROPS.get() + 1);
        }
    }

    /// An inline root owns its first shared definition through a direct field.
    #[com_object(ownership = exclusive, persist = "nc.tests.TraversalInlineRoot")]
    struct InlineRoot {
        child: ComArc<IUnknown>,
        #[com_persist(skip)]
        refuse: Option<NcStatus>,
    }

    impl WriteFixture for InlineRoot {
        fn write_fixture(&self, writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus> {
            WRITES.set(WRITES.get() + 1);
            IPersistable::write(self, writer)?;
            self.refuse.map_or(Ok(()), Err)
        }
    }

    impl ReadObject for InlineRoot {
        fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
            let (child,) = Self::read_fields(reader)?;
            READS.set(READS.get() + 1);
            Ok(Self { child, refuse: None })
        }
    }

    impl Drop for InlineRoot {
        fn drop(&mut self) {
            DROPS.set(DROPS.get() + 1);
        }
    }

    /// The same allocation is encountered first as weak, then on two owning paths.
    #[com_object(persist = "nc.tests.TraversalAlias")]
    struct AliasedRoot {
        weak: WeakSlot<IUnknown>,
        direct: ComArc<IUnknown>,
        inline: ComBox<IUnknown>,
    }

    impl WriteFixture for AliasedRoot {
        fn write_fixture(&self, writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus> {
            WRITES.set(WRITES.get() + 1);
            IPersistable::write(self, writer)
        }
    }

    impl ReadObject for AliasedRoot {
        fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
            let (weak, direct, inline) = Self::read_fields(reader)?;
            Ok(Self { weak, direct, inline })
        }
    }

    /// Local state lets the fixture add and then safely break a real strong cycle.
    #[com_object(persist = "nc.tests.TraversalCycle")]
    struct CyclicRoot {
        child: ComArc<IUnknown>,
        #[com_persist(skip)]
        link: Rc<std::cell::RefCell<Option<ComArc<IUnknown>>>>,
    }

    impl WriteFixture for CyclicRoot {
        fn write_fixture(&self, writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus> {
            let link = self.link.borrow();
            let child = link.as_ref().unwrap_or(&self.child);
            ObjectWriter::new(writer).object(1, |writer| writer.field("child", |writer| writer.write_arc(child)))
        }
    }

    impl ReadObject for CyclicRoot {
        fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
            let (child,) = Self::read_fields(reader)?;
            Ok(Self { child, link: Rc::default() })
        }
    }

    /// Both stock codecs run the same graph-level admission and callback cases.
    fn formats() -> [(&'static str, Format); 2] {
        let limits = Limits::default();
        [
            ("NCB", neocogi_com_serialization::ncb::format(limits)),
            ("JSON", Format::new(neocogi_com_serialization::json::factory(), limits)),
        ]
    }

    /// A chain has at least one shared object, which may be the leaf itself.
    fn chain(depth: usize) -> ComArc<IUnknown> {
        let mut owner = ComArc::new(ManualWriter(Leaf {}));
        for _ in 1..depth {
            owner = ComArc::new(ManualWriter(Link { child: owner, refuse: None }));
        }
        owner
    }

    /// Both root slots count toward the same owning depth.
    enum Root {
        Shared(ComArc<IUnknown>),
        Boxed(ComBox<IUnknown>),
    }

    #[test]
    fn shared_chains_reach_the_owning_depth_on_a_small_stack() {
        std::thread::Builder::new()
            .stack_size(1024 * 1024)
            .spawn(|| {
                let runtime = neocogi_com_host::initialize_runtime();
                let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
                registry.register_arc::<Link>().unwrap();
                registry.register_arc::<Leaf>().unwrap();
                registry.register_box::<InlineRoot>().unwrap();
                let limits = GraphLimits::default();

                for (codec, format) in formats() {
                    for depth in [48, 49] {
                        let boxed = ComBox::new(ManualWriter(InlineRoot { child: chain(depth - 1), refuse: None }));
                        for root in [Root::Shared(chain(depth)), Root::Boxed(boxed)] {
                            WRITES.set(0);
                            READS.set(0);
                            DROPS.set(0);
                            let saved = match &root {
                                Root::Shared(root) => save_arc(&format, &registry, root, limits),
                                Root::Boxed(root) => save_box(&format, &registry, root, limits),
                            };
                            if depth == 48 {
                                let bytes = saved.expect(codec);
                                assert_eq!(WRITES.get(), 2 * depth, "{codec} must call each provider once per pass");
                                // Restore requires every shared child definition to precede its referrers.
                                match &root {
                                    Root::Shared(_) => drop(restore_arc::<IUnknown>(&format, &registry, &bytes, limits).expect(codec)),
                                    Root::Boxed(_) => drop(restore_box::<IUnknown>(&format, &registry, &bytes, limits).expect(codec)),
                                }
                                assert_eq!(READS.get(), depth, "{codec}");
                                assert_eq!(DROPS.get(), depth, "{codec} restored owners");
                                DROPS.set(0);
                            } else {
                                assert_eq!(saved, Err(NC_E_OUT_OF_RANGE), "{codec}");
                                assert_eq!(WRITES.get(), 48, "{codec} must refuse before calling the 49th provider");
                            }
                            drop(root);
                            assert_eq!(DROPS.get(), depth, "{codec} source owners");
                        }
                    }
                }
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn parent_writer_refusal_precedes_queued_child_refusal() {
        let runtime = neocogi_com_host::initialize_runtime();
        let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
        registry.register_arc::<Link>().unwrap();
        registry.register_arc::<Leaf>().unwrap();
        registry.register_box::<InlineRoot>().unwrap();
        for (codec, format) in formats() {
            for (refuse, status, writes) in [(Some(NC_E_CLOSED), NC_E_CLOSED, 1), (None, NC_E_INVALID_ARG, 2)] {
                WRITES.set(0);
                DROPS.set(0);
                let child = ComArc::new(ManualWriter(Link {
                    child: chain(1),
                    refuse: Some(NC_E_INVALID_ARG),
                }));
                let root = ComArc::<IUnknown>::new(ManualWriter(Link { child, refuse }));
                assert_eq!(save_arc(&format, &registry, &root, GraphLimits::default()), Err(status), "{codec}");
                // A refusing provider leaves its independently owned children uncalled.
                assert_eq!(WRITES.get(), writes, "{codec}");
                drop(root);
                assert_eq!(DROPS.get(), 3, "{codec} must release all private strong credits");
            }
            WRITES.set(0);
            DROPS.set(0);
            let child = ComArc::new(ManualWriter(Link {
                child: chain(1),
                refuse: Some(NC_E_INVALID_ARG),
            }));
            let root = ComBox::<IUnknown>::new(ManualWriter(InlineRoot { child, refuse: Some(NC_E_CLOSED) }));
            assert_eq!(save_box(&format, &registry, &root, GraphLimits::default()), Err(NC_E_CLOSED), "{codec}");
            assert_eq!(WRITES.get(), 1, "{codec} skips the child queued by the inline writer");
            drop(root);
            assert_eq!(DROPS.get(), 3, "{codec} drops the boxed root and queued child");
        }
    }

    /// Its fixture writer deliberately catches a typed field failure and returns success.
    #[com_object(persist = "nc.tests.ScopedFieldRefusal")]
    struct ScopedFieldRefusal {
        first: u8,
        second: u8,
        #[com_persist(skip)]
        failures: Rc<Cell<[Option<NcStatus>; 4]>>,
    }

    impl ReadObject for ScopedFieldRefusal {
        fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
            let (first, second) = Self::read_fields(reader)?;
            Ok(Self { first, second, failures: Rc::default() })
        }
    }

    impl WriteFixture for ScopedFieldRefusal {
        fn write_fixture(&self, mut writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus> {
            use neocogi_com_sdk::{ComSerialize, NcCopyFromBufferOffset, serialization::Serializer};

            struct RefuseAfterWrite(u8);
            impl ComSerialize for RefuseAfterWrite {
                fn com_serialize(&self, writer: &mut Serializer<'_>) -> Result<(), NcStatus> {
                    writer.serialize_u8(self.0)?;
                    Err(NC_E_CLOSED)
                }
            }

            writer.write_record(2)?;
            writer.field(NcCopyFromBufferOffset::new(0, b"first"))?;
            let first = Serializer::for_object(writer.as_com_mut()).write(&RefuseAfterWrite(self.first));
            let later = Serializer::for_object(writer.as_com_mut()).error("a different failure");
            let field = writer.field(NcCopyFromBufferOffset::new(0, b"second"));
            let scalar = writer.serialize_u8(self.second);
            self.failures.set([first.err(), Some(later), field.err(), scalar.err()]);
            Ok(())
        }
    }

    #[test]
    fn scoped_writer_keeps_first_failure_across_borrows_and_rejects_save() {
        let runtime = neocogi_com_host::initialize_runtime();
        let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
        registry.register_arc::<ScopedFieldRefusal>().unwrap();
        let failures = Rc::new(Cell::new([None; 4]));
        let root = ComArc::<IUnknown>::new(ManualWriter(ScopedFieldRefusal {
            first: 7,
            second: 9,
            failures: failures.clone(),
        }));
        let assembly = Format::new(neocogi_com_serialization::json::graph_factory(), Limits::default());
        for (codec, format) in formats().into_iter().chain([("JSON graph", assembly)]) {
            failures.set([None; 4]);
            assert_eq!(save_arc(&format, &registry, &root, GraphLimits::default()), Err(NC_E_CLOSED), "{codec}");
            assert_eq!(failures.get(), [Some(NC_E_CLOSED); 4], "{codec}");
        }
    }

    /// Counts entry into a typed field before it attempts any writer call.
    struct ObservedField<'a> {
        value: u8,
        calls: &'a Cell<usize>,
    }

    impl PersistField for ObservedField<'_> {
        const TYPE: neocogi_com_sdk::idl_metadata::ValueType = u8::TYPE;

        fn write_field(&self, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
            self.calls.set(self.calls.get() + 1);
            self.value.write_field(writer)
        }

        fn read_field(_: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
            unreachable!("the writer emits no document")
        }
    }

    /// Tries a second typed field after the first element writes and then refuses.
    #[com_object(persist = "nc.tests.RefusedTypedField")]
    struct RefusedTypedField {
        values: [u8; 2],
        #[com_persist(skip)]
        calls: Rc<Cell<usize>>,
        #[com_persist(skip)]
        failures: Rc<Cell<[Option<NcStatus>; 5]>>,
    }

    impl ReadObject for RefusedTypedField {
        fn read(_: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
            unreachable!("the writer emits no document")
        }
    }

    impl WriteFixture for RefusedTypedField {
        fn write_fixture(&self, writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus> {
            let mut failures = [None; 5];
            let object = ObjectWriter::new(writer).object(1, |writer| {
                let field = writer.field("values", |writer| {
                    let sequence = writer.sequence(self.values.len(), |writer| {
                        let first = writer.element(|writer| {
                            self.values[0].write_field(writer)?;
                            Err(NC_E_CLOSED)
                        });
                        failures[0] = first.err();
                        let observed = ObservedField {
                            value: self.values[1],
                            calls: &self.calls,
                        };
                        failures[1] = writer.write_value(&observed).err();
                        Ok(())
                    });
                    failures[2] = sequence.err();
                    Err(NC_E_OUT_OF_RANGE)
                });
                failures[3] = field.err();
                Ok(())
            });
            failures[4] = object.err();
            self.failures.set(failures);
            Ok(())
        }
    }

    #[test]
    fn object_writer_skips_later_typed_fields_after_ignored_failure() {
        let runtime = neocogi_com_host::initialize_runtime();
        let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
        registry.register_arc::<RefusedTypedField>().unwrap();
        let calls = Rc::new(Cell::new(0));
        let failures = Rc::new(Cell::new([None; 5]));
        let root = ComArc::<IUnknown>::new(ManualWriter(RefusedTypedField {
            values: [7, 9],
            calls: calls.clone(),
            failures: failures.clone(),
        }));
        let assembly = Format::new(neocogi_com_serialization::json::graph_factory(), Limits::default());
        for (codec, format) in formats().into_iter().chain([("JSON graph", assembly)]) {
            calls.set(0);
            failures.set([None; 5]);
            assert_eq!(save_arc(&format, &registry, &root, GraphLimits::default()), Err(NC_E_CLOSED), "{codec}");
            assert_eq!(calls.get(), 0, "{codec} must skip the second field callback");
            assert_eq!(failures.get(), [Some(NC_E_CLOSED); 5], "{codec}");
        }
    }

    #[test]
    fn discovery_allocation_refusal_releases_queued_and_active_owners() {
        let runtime = neocogi_com_host::initialize_runtime();
        let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
        registry.register_arc::<Link>().unwrap();
        registry.register_arc::<Leaf>().unwrap();
        for (codec, format) in formats() {
            WRITES.set(0);
            DROPS.set(0);
            let root = chain(2);
            FAIL_AFTER_WRITE.set(true);
            let saved = save_arc(&format, &registry, &root, GraphLimits::default());
            let report = PROBE.with(|probe| probe.borrow_mut().take()).unwrap().finish();
            assert_eq!(report.denied, 1, "{codec}");
            assert_eq!(saved, Err(NC_E_OUT_OF_MEMORY), "{codec}");
            assert_eq!(WRITES.get(), 2, "{codec} reaches the child and refuses its postorder storage");
            assert!(save_arc(&format, &registry, &root, GraphLimits::default()).is_ok(), "{codec}");
            drop(root);
            assert_eq!(DROPS.get(), 2, "{codec} must release temporary owners from both attempts");
        }
    }

    #[test]
    fn weak_identity_survives_promotion_and_each_completed_alias_checks_its_path() {
        let runtime = neocogi_com_host::initialize_runtime();
        let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
        registry.register_arc::<Link>().unwrap();
        registry.register_arc::<Leaf>().unwrap();
        registry.register_arc::<AliasedRoot>().unwrap();
        registry.register_box::<InlineRoot>().unwrap();
        for (codec, format) in formats() {
            let target = chain(2);
            let root = ComArc::<IUnknown>::new(ManualWriter(AliasedRoot {
                weak: WeakSlot::try_new(Some(target.try_downgrade().unwrap())).unwrap(),
                direct: target.try_clone().unwrap(),
                inline: ComBox::new(ManualWriter(InlineRoot {
                    child: target.try_clone().unwrap(),
                    refuse: None,
                })),
            }));
            let limits = GraphLimits {
                object_depth: 3,
                ..GraphLimits::default()
            };
            WRITES.set(0);
            // The direct reference fits and visits the target. The reference
            // through an inline box needs one more level of owning depth.
            assert_eq!(save_arc(&format, &registry, &root, limits), Err(NC_E_OUT_OF_RANGE), "{codec}");
            assert_eq!(WRITES.get(), 4, "{codec} measured the shallow occurrence before rejecting the deeper alias");
            WRITES.set(0);
            let limits = GraphLimits { object_depth: 4, ..limits };
            let bytes = save_arc(&format, &registry, &root, limits).expect(codec);
            assert_eq!(WRITES.get(), 8, "{codec} visits every definition once per pass");
            assert_eq!(
                save_arc(&format, &registry, &root, limits).expect(codec),
                bytes,
                "{codec} assigns deterministic IDs"
            );
            let owner = restore_arc::<IUnknown>(&format, &registry, &bytes, limits).expect(codec);
            // SAFETY: These are the genuine allocations from the registered readers.
            let restored = unsafe { AliasedRoot::borrow_abi_ref(NonNull::new(owner.as_raw().object).unwrap()) }.unwrap();
            let inline = unsafe { InlineRoot::borrow_abi_ref(NonNull::new(restored.inline.as_raw().object).unwrap()) }.unwrap();
            let weak = restored.weak.get().unwrap().upgrade().unwrap().unwrap();
            assert_eq!(inline.child.as_raw(), restored.direct.as_raw());
            assert_eq!(weak.as_raw(), restored.direct.as_raw());

            let orphan = ComArc::<IUnknown>::new(ManualWriter(Leaf {}));
            let incomplete = ComArc::<IUnknown>::new(ManualWriter(AliasedRoot {
                weak: WeakSlot::try_new(Some(orphan.try_downgrade().unwrap())).unwrap(),
                direct: target.try_clone().unwrap(),
                inline: ComBox::new(ManualWriter(InlineRoot { child: target, refuse: None })),
            }));
            assert_eq!(save_arc(&format, &registry, &incomplete, limits), Err(NC_E_INVALID_ARG), "{codec} orphan weak");
        }
    }

    #[test]
    fn registered_but_unused_classes_do_not_change_graph_documents() {
        let runtime = neocogi_com_host::initialize_runtime();
        let registry = || {
            let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
            registry.register_arc::<Leaf>().unwrap();
            registry.register_box::<InlineRoot>().unwrap();
            registry.register_arc::<AliasedRoot>().unwrap();
            registry
        };
        let required = registry();
        let mut extended = registry();
        extended.register_arc::<super::Value>().unwrap();
        let leaf = ComArc::<IUnknown>::new(ManualWriter(Leaf {}));
        let root = ComArc::<IUnknown>::new(ManualWriter(AliasedRoot {
            weak: WeakSlot::try_new(Some(leaf.try_downgrade().unwrap())).unwrap(),
            direct: leaf.try_clone().unwrap(),
            inline: ComBox::new(ManualWriter(InlineRoot { child: leaf, refuse: None })),
        }));
        let limits = GraphLimits { types: 3, ..GraphLimits::default() };
        for factory in [
            neocogi_com_serialization::ncb::factory(),
            neocogi_com_serialization::json::factory(),
            neocogi_com_serialization::json::graph_factory(),
        ] {
            let format = Format::new(factory, Limits::default());
            let expected = save_arc(&format, &required, &root, limits).unwrap();
            assert_eq!(save_arc(&format, &extended, &root, limits).unwrap(), expected);
            restore_arc::<IUnknown>(&format, &required, &expected, limits).unwrap();
            restore_arc::<IUnknown>(&format, &extended, &expected, limits).unwrap();
            assert_eq!(
                save_arc(&format, &extended, &root, GraphLimits { types: 2, ..limits }),
                Err(NC_E_OUT_OF_RANGE)
            );
        }
    }

    /// A second boxed class lets a provider silently drop or swap a class
    /// while still writing two valid type indices and the same number of owners.
    #[com_object(ownership = exclusive, persist = "nc.tests.EmptyBox")]
    struct EmptyBox {}

    impl ReadObject for EmptyBox {
        fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
            Self::read_fields(reader)?;
            Ok(Self {})
        }
    }

    #[derive(Clone, Copy)]
    enum Replacement {
        Stable,
        RepeatRight,
        Swap,
        RedirectWeak,
    }

    #[com_object(persist = "nc.tests.References")]
    struct References {
        left: ComBox<IUnknown>,
        right: ComBox<IUnknown>,
        first: ComArc<IUnknown>,
        second: ComArc<IUnknown>,
        selected: WeakSlot<IUnknown>,
        #[com_persist(skip)]
        written: Cell<bool>,
        #[com_persist(skip)]
        change: Replacement,
    }

    impl ReadObject for References {
        fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
            let (left, right, first, second, selected) = Self::read_fields(reader)?;
            Ok(Self { left, right, first, second, selected, written: Cell::new(false), change: Replacement::Stable })
        }
    }

    impl WriteFixture for References {
        fn write_fixture(&self, writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus> {
            if !self.written.replace(true) {
                return IPersistable::write(self, writer);
            }
            let (left, right, target) = match self.change {
                Replacement::Stable => (&self.left, &self.right, &self.first),
                Replacement::RepeatRight => (&self.right, &self.right, &self.first),
                Replacement::Swap => (&self.right, &self.left, &self.first),
                Replacement::RedirectWeak => (&self.left, &self.right, &self.second),
            };
            ObjectWriter::new(writer).object(5, |w| {
                w.field("left", |w| w.write_box(left))?;
                w.field("right", |w| w.write_box(right))?;
                w.field("first", |w| w.write_arc(&self.first))?;
                w.field("second", |w| w.write_arc(&self.second))?;
                w.field("selected", |w| w.write_weak(&target.try_downgrade()?))
            })
        }
    }

    #[test]
    fn every_format_requires_the_discovered_boxes_and_weak_targets_in_order() {
        let runtime = neocogi_com_host::initialize_runtime();
        let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
        registry.register_arc::<References>().unwrap();
        registry.register_arc::<Value>().unwrap();
        registry.register_box::<BoxedValue>().unwrap();
        registry.register_box::<EmptyBox>().unwrap();
        let limits = GraphLimits::default();
        let assembly = Format::new(neocogi_com_serialization::json::graph_factory(), Limits::default());
        for (codec, format) in formats().into_iter().chain([("JSON graph", assembly)]) {
            for change in [Replacement::Stable, Replacement::RepeatRight, Replacement::Swap, Replacement::RedirectWeak] {
                let first = ComArc::<IUnknown>::new(Value { data: 1 });
                let root = ComArc::<IUnknown>::new(ManualWriter(References {
                    left: ComBox::new(BoxedValue { nested: None }),
                    right: ComBox::new(EmptyBox {}),
                    selected: WeakSlot::try_new(Some(first.try_downgrade().unwrap())).unwrap(),
                    first,
                    second: ComArc::new(Value { data: 2 }),
                    written: Cell::new(false),
                    change,
                }));
                let saved = save_arc(&format, &registry, &root, limits);
                if matches!(change, Replacement::Stable) {
                    let bytes = saved.unwrap();
                    let restored = restore_arc::<IUnknown>(&format, &registry, &bytes, limits).unwrap();
                    assert_eq!(save_arc(&format, &registry, &restored, limits).unwrap(), bytes, "{codec}");
                } else {
                    assert_eq!(saved, Err(NC_E_INVALID_ARG), "{codec}");
                }
            }
        }
    }

    #[test]
    fn graph_json_uses_both_passes_and_preserves_wire_order() {
        let runtime = neocogi_com_host::initialize_runtime();
        let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
        registry.register_arc::<Link>().unwrap();
        registry.register_arc::<Leaf>().unwrap();
        registry.register_box::<InlineRoot>().unwrap();
        registry.register_arc::<AliasedRoot>().unwrap();
        let counted = Format::new(neocogi_com_serialization::json::factory(), Limits::default());
        let assembly = Format::new(neocogi_com_serialization::json::graph_factory(), Limits::default());
        let limits = GraphLimits::default();

        let shared = chain(3);
        let root = ComArc::<IUnknown>::new(ManualWriter(AliasedRoot {
            weak: WeakSlot::try_new(Some(shared.try_downgrade().unwrap())).unwrap(),
            direct: shared.try_clone().unwrap(),
            inline: ComBox::new(ManualWriter(InlineRoot {
                child: shared.try_clone().unwrap(),
                refuse: None,
            })),
        }));
        let expected = save_arc(&counted, &registry, &root, limits).unwrap();
        WRITES.set(0);
        let bytes = save_arc(&assembly, &registry, &root, limits).unwrap();
        assert_eq!(WRITES.get(), 10);
        assert_eq!(bytes, expected);
        let restored = restore_arc::<IUnknown>(&counted, &registry, &bytes, limits).unwrap();
        assert_eq!(save_arc(&counted, &registry, &restored, limits).unwrap(), expected);

        let boxed = ComBox::<IUnknown>::new(ManualWriter(InlineRoot { child: shared, refuse: None }));
        let expected = save_box(&counted, &registry, &boxed, limits).unwrap();
        WRITES.set(0);
        let bytes = save_box(&assembly, &registry, &boxed, limits).unwrap();
        assert_eq!(WRITES.get(), 8);
        assert_eq!(bytes, expected);
        let restored = restore_box::<IUnknown>(&counted, &registry, &bytes, limits).unwrap();
        assert_eq!(save_box(&counted, &registry, &restored, limits).unwrap(), expected);

        // The same graph bounds apply even when the format offers sequence assembly.
        let deepest = chain(48);
        WRITES.set(0);
        let bytes = save_arc(&assembly, &registry, &deepest, limits).unwrap();
        assert_eq!(WRITES.get(), 96);
        restore_arc::<IUnknown>(&counted, &registry, &bytes, limits).unwrap();
        let beyond = chain(49);
        WRITES.set(0);
        assert_eq!(save_arc(&assembly, &registry, &beyond, limits), Err(NC_E_OUT_OF_RANGE));
        assert_eq!(WRITES.get(), 48);
    }

    #[test]
    fn strong_cycle_is_rejected_and_its_temporary_owner_is_released() {
        let runtime = neocogi_com_host::initialize_runtime();
        let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
        registry.register_arc::<CyclicRoot>().unwrap();
        registry.register_arc::<Leaf>().unwrap();
        for (codec, format) in formats() {
            let link = Rc::new(std::cell::RefCell::new(None));
            let root = ComArc::<IUnknown>::new(ManualWriter(CyclicRoot { child: chain(1), link: link.clone() }));
            let child = root.try_clone().unwrap();
            link.replace(Some(child));
            let life = root.try_downgrade().unwrap();
            assert_eq!(save_arc(&format, &registry, &root, GraphLimits::default()), Err(NC_E_INVALID_ARG), "{codec}");
            link.replace(None);
            drop(root);
            assert!(life.upgrade().unwrap().is_none(), "{codec} save must release its temporary strong credit");
        }
    }
}
