//! Caller-local class admission and retry after allocation refusal.

extern crate neocogi_com_host as _;

#[path = "support/allocation_probe.rs"]
mod allocation_probe;

use neocogi_com_sdk::{ComArc, ComMut, IUnknown, NC_E_INVALID_ARG, NC_E_NOT_FOUND, NC_E_OUT_OF_MEMORY, NcStatus, com_object};
use neocogi_com_sdk::persistence::{
    GraphLimits, IObjectWriterAbi, IPersistable, ObjectFactoryRegistry, ObjectReader, ObjectWriter, ReadObject, restore_arc, save_arc,
};
use neocogi_com_sdk::serialization::Limits;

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
