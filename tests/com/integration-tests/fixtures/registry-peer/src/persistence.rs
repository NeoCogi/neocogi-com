//! A private persisted class owned by an independently compiled fixture plugin.

use neocogi_com_sdk::{ComArc, ComMut, IUnknown, NC_E_POINTER, NC_GUID_NIL, NC_OK, NcStatus, RuntimeHandle, __ComSharedInner, com_object};
use neocogi_com_sdk::persistence::{
    IObjectWriterAbi, IPersistable, NcArcReadEntry, NcPersistenceConstructors, ObjectReader, ObjectWriter, ReadObject, read_arc_for,
};

#[com_object(persist = "nc.tests.PrivatePeerValue")]
struct PrivateValue {
    value: u16,
}

impl IPersistable for PrivateValue {
    fn write(&self, writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus> {
        self.write_fields(&mut ObjectWriter::new(writer))
    }
}

impl ReadObject for PrivateValue {
    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        let (value,) = Self::read_fields(reader)?;
        Ok(Self { value })
    }
}

#[neocogi_com_sdk::plugin(name = "nc.tests.private-persistence-peer")]
fn acquire(_runtime: RuntimeHandle) -> Result<ComArc<IUnknown>, NcStatus> {
    ComArc::try_new(PrivateValue { value: 73 })
}

static ARCS: [NcArcReadEntry; 1] = [NcArcReadEntry {
    type_info: __ComSharedInner::<PrivateValue>::type_info(),
    saved_alias: NC_GUID_NIL,
    read: Some(read_arc_for::<PrivateValue>),
}];

static CONSTRUCTORS: NcPersistenceConstructors = NcPersistenceConstructors {
    size: core::mem::size_of::<NcPersistenceConstructors>(),
    plugin_id: plugin_descriptor().plugin_id,
    arcs: ARCS.as_ptr(),
    arc_count: ARCS.len(),
    boxes: core::ptr::null(),
    box_count: 0,
};

/// Supplies the fixture's constructor table from the same image as its descriptor.
///
/// # Safety
/// A present output must be aligned and writable for one table pointer.
#[cfg(feature = "dynamic-plugin")]
#[unsafe(no_mangle)]
unsafe extern "C" fn nc_get_persistence_constructors(out: *mut *const NcPersistenceConstructors) -> NcStatus {
    if out.is_null() || !out.is_aligned() {
        return NC_E_POINTER;
    }
    // SAFETY: the native caller provides the checked output slot for this call.
    unsafe { out.write(&CONSTRUCTORS) };
    NC_OK
}
