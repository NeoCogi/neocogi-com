//! Exercise inherited scalar dispatch on one stack-owned object writer.

use core::cell::Cell;

use super::{IObjectWriter, IObjectWriterAbi, ScopedObjectWriter};
use crate::{
    BoxBorrow, ComInterface, ComRaw, IUnknown, NC_E_BUSY, NC_E_INVALID_ARG, NC_OK, NcCopyFromBufferOffset, NcStatus, SharedBorrow, WeakBorrow,
    persistence::IPersistableAbi,
    serialization::{ISerializer, scope::ScopedComObject},
};

/// A native reentrant caller keeps a copy of the live scope's raw pair.
struct Writer<'a> {
    native: &'a Cell<ComRaw<IObjectWriterAbi>>,
    value: &'a Cell<u8>,
}

macro_rules! unused_slots {
    ($(fn $method:ident($(_: $ty:ty),*);)*) => {
        $(fn $method(&mut self $(, _: $ty)*) -> Result<(), NcStatus> {
            Err(NC_E_INVALID_ARG)
        })*
    };
}

impl ISerializer for Writer<'_> {
    fn serialize_u8(&mut self, value: u8) -> Result<(), NcStatus> {
        self.value.set(value);
        Ok(())
    }

    unused_slots! {
        fn serialize_unit();
        fn serialize_bool(_: bool);
        fn serialize_u16(_: u16);
        fn serialize_u32(_: u32);
        fn serialize_u64(_: u64);
        fn serialize_i8(_: i8);
        fn serialize_i16(_: i16);
        fn serialize_i32(_: i32);
        fn serialize_i64(_: i64);
        fn serialize_f32(_: f32);
        fn serialize_f64(_: f64);
        fn serialize_string(_: NcCopyFromBufferOffset<'_, u8>);
        fn begin_option(_: bool);
        fn end_option();
        fn begin_record(_: u32);
        fn field(_: NcCopyFromBufferOffset<'_, u8>);
        fn end_record();
        fn begin_sequence(_: u32);
        fn end_sequence();
        fn begin_map(_: u32);
        fn end_map();
        fn begin_variant(_: u32, _: NcCopyFromBufferOffset<'_, u8>);
        fn end_variant();
        fn fail(_: NcStatus, _: NcCopyFromBufferOffset<'_, u8>);
        fn finish();
    }
}

impl IObjectWriter for Writer<'_> {
    fn begin_object(&mut self, _: u32) -> Result<(), NcStatus> {
        let native = self.native.get();
        // SAFETY: the test's raw view is this exact live scope. The inherited
        // entry must attempt the same exclusive gate before accessing state.
        let status = unsafe { ((*native.vtable).base.serialize_u8)(native.object, 99) };
        assert_eq!(status, NC_E_BUSY);
        Ok(())
    }

    unused_slots! {
        fn end_object();
        fn write_arc(_: SharedBorrow<'_, IUnknown>);
        fn write_weak(_: WeakBorrow<'_, IUnknown>);
        fn write_box(_: BoxBorrow<'_, IPersistableAbi>);
    }
}

#[test]
fn object_scope_base_slots_use_the_outer_identity_and_same_gate() {
    let native = Cell::new(ComRaw::null());
    let value = Cell::new(0);
    let mut scope = ScopedComObject::new(Writer { native: &native, value: &value });
    let mut writer = ScopedObjectWriter::borrow_mut(&mut scope);
    let view = writer.as_raw();
    native.set(view);

    // SAFETY: this scope and its entire immutable table remain live.
    let id = unsafe { *(*view.vtable).base.unknown.interface_id };
    assert_eq!(id, IObjectWriterAbi::INTERFACE_ID);
    assert_eq!(writer.serialize_u8(7), Ok(()));
    assert_eq!(writer.begin_object(1), Ok(()));
    assert_eq!(value.get(), 7);
    // SAFETY: the outer call returned and released the same exclusive gate.
    assert_eq!(unsafe { ((*view.vtable).base.serialize_u8)(view.object, 11) }, NC_OK);
    assert_eq!(value.get(), 11);
}
