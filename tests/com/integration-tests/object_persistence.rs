//! Caller-local class admission and retry after allocation refusal.

extern crate neocogi_com_host as _;

#[path = "support/allocation_probe.rs"]
mod allocation_probe;

use neocogi_com_sdk::{
    ComArc, ComBox, ComMut, ComRaw, IUnknown, NC_E_INVALID_ARG, NC_E_NOT_FOUND, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE, NcRawSharedOwner, NcStatus,
    __ComSharedInner, com_object, guid_from_qualified_name,
};
use neocogi_com_sdk::persistence::{
    GraphLimits, IObjectReaderAbi, IObjectWriterAbi, IPersistable, NcArcReadEntry, NcPersistenceConstructors, ObjectFactoryRegistry, ObjectReader,
    ObjectWriter, ReadObject, WeakSlot, read_arc_for, restore_arc, save_arc,
};
use neocogi_com_sdk::serialization::Limits;
use std::{cell::Cell, rc::Rc};

#[com_object(persist = "nc.tests.SharedValue")]
struct Value {
    data: u32,
}

impl IPersistable for Value {
    fn write(&self, writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus> {
        self.write_fields(&mut ObjectWriter::new(writer))
    }
}

impl ReadObject for Value {
    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        let (data,) = Self::read_fields(reader)?;
        Ok(Self { data })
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
    let format = neocogi_com_serialization::ncb::format(Limits::default());
    let value = ComArc::<IUnknown>::new(Value { data: 73 });
    let limits = GraphLimits::default();
    let expected = save_arc(&format, &registry, &value, limits).unwrap();

    let probe = allocation_probe::Probe::start(Some(0));
    let failed = save_arc(&format, &registry, &value, limits);
    let counts = probe.finish();
    assert_eq!((counts.attempts, counts.denied), (1, 1));
    assert_eq!(failed, Err(NC_E_OUT_OF_MEMORY));

    let probe = allocation_probe::Probe::start(Some(0));
    let failed = restore_arc::<IUnknown>(&format, &registry, &expected, limits);
    let counts = probe.finish();
    assert_eq!((counts.attempts, counts.denied), (1, 1));
    assert_eq!(failed.unwrap_err(), NC_E_OUT_OF_MEMORY);

    let restored = restore_arc::<IUnknown>(&format, &registry, &expected, limits).unwrap();
    assert_eq!(save_arc(&format, &registry, &restored, limits).unwrap(), expected);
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

impl IPersistable for ChangedReferences {
    fn write(&self, writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus> {
        let calls = self.calls.get();
        self.calls.set(calls + 1);
        let mut writer = ObjectWriter::new(writer);
        if calls == 0 {
            return self.write_fields(&mut writer);
        }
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
    let root = ComArc::<IUnknown>::new(ChangedReferences {
        first: ComArc::new(Value { data: 1 }),
        second: ComArc::new(Value { data: 2 }),
        calls: Rc::clone(&calls),
    });
    let format = neocogi_com_serialization::ncb::format(Limits::default());
    assert_eq!(save_arc(&format, &registry, &root, GraphLimits::default()), Err(NC_E_INVALID_ARG));
    assert_eq!(calls.get(), 2);
}

/// One level of inline storage, optionally containing a further owned box.
#[com_object(ownership = exclusive, persist = "nc.tests.InlineChange")]
struct BoxedValue {
    nested: Option<ComBox<IUnknown>>,
}

impl IPersistable for BoxedValue {
    fn write(&self, writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus> {
        self.write_fields(&mut ObjectWriter::new(writer))
    }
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

impl IPersistable for SecondPassChange {
    fn write(&self, writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus> {
        let mut writer = ObjectWriter::new(writer);
        if !self.written.replace(true) {
            return self.write_fields(&mut writer);
        }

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
        (MoreWeakReferences, GraphLimits { pending_weaks: 1, ..defaults }, NC_E_OUT_OF_RANGE),
    ] {
        let root = ComArc::<IUnknown>::new(SecondPassChange {
            target: ComArc::new(Value { data: 42 }),
            inline: ComBox::new(BoxedValue { nested: None }),
            weak: Vec::new(),
            change,
            replacement: ComBox::new(BoxedValue {
                nested: Some(ComBox::new(BoxedValue { nested: None })),
            }),
            written: Cell::new(false),
        });
        assert_eq!(save_arc(&format, &registry, &root, limits), Err(expected));
    }
}
