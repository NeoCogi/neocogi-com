//! Exercise inherited scalar dispatch on one stack-owned object writer.

use core::cell::Cell;

use super::{IObjectWriter, IObjectWriterAbi, ScopedObjectWriter};
use crate::{
    BoxBorrow, ComInterface, ComRaw, IUnknown, NC_E_BUSY, NC_E_INVALID_ARG, NcCopyFromBufferOffset, NcStatus, SharedBorrow, WeakBorrow,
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
        $(fn $method(&mut self $(, _: $ty)*) -> crate::ComResult<(), NcStatus> {
            crate::ComResult::Err(NC_E_INVALID_ARG)
        })*
    };
}

impl ISerializer for Writer<'_> {
    fn serialize_u8(&mut self, value: u8) -> crate::ComResult<(), NcStatus> {
        self.value.set(value);
        crate::ComResult::Ok(())
    }

    fn write_record(&mut self, _: u32) -> crate::ComResult<(), NcStatus> {
        let native = self.native.get();
        // SAFETY: the test's raw view is this exact live scope. The inherited
        // scalar entry must attempt the same exclusive gate before accessing state.
        let mut ret = core::mem::MaybeUninit::uninit();
        unsafe {
            ((*native.vtable).base.serialize_u8)(native.object, 99, ret.as_mut_ptr());
            assert_eq!(ret.assume_init().take(), Err(NC_E_BUSY));
        }
        crate::ComResult::Ok(())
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
        fn write_option(_: bool);
        fn field(_: NcCopyFromBufferOffset<'_, u8>);
        fn write_sequence(_: u32);
        fn write_map(_: u32);
        fn write_variant(_: u32, _: NcCopyFromBufferOffset<'_, u8>, _: bool);
        fn fail(_: NcStatus, _: NcCopyFromBufferOffset<'_, u8>);
        fn finish();
    }
}

impl IObjectWriter for Writer<'_> {
    unused_slots! {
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
    assert_eq!(writer.serialize_u8(7), crate::ComResult::Ok(()));
    assert_eq!(writer.write_record(1), crate::ComResult::Ok(()));
    assert_eq!(value.get(), 7);
    let mut unit = core::mem::MaybeUninit::uninit();
    // SAFETY: the outer call returned and released the same exclusive gate.
    unsafe { ((*view.vtable).base.serialize_u8)(view.object, 11, unit.as_mut_ptr()) };
    // SAFETY: the call initialized the tagged unit result.
    assert_eq!(unsafe { unit.assume_init().take() }, Ok(0));
    assert_eq!(value.get(), 11);
}
