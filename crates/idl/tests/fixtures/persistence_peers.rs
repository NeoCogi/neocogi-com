//! Fresh and checked-in peers invoke the exact same native persistence slot.
#[allow(dead_code)]
mod peer;

use neocogi_com_sdk::{
    BoxBorrow, ComArc, ComInterface, ComMut, ComRaw, IUnknown, NC_E_INVALID_ARG, NcCopyFromBufferOffset, NcStatus,
    SharedBorrow, WeakBorrow, com_object,
    persistence as builtin,
    serialization::{ISerializer, scope::ScopedComObject},
};

/// Checks the object/body calls and captures one scalar through the codec prefix.
#[derive(Default)]
struct Writer {
    open: bool,
    value: Option<u16>,
}

macro_rules! unsupported {
    ($(fn $name:ident($(_: $ty:ty),*);)*) => {$(
        fn $name(&mut self $(, _: $ty)*) -> Result<(), NcStatus> { Err(NC_E_INVALID_ARG) }
    )*};
}

impl ISerializer for Writer {
    fn serialize_u16(&mut self, value: u16) -> Result<(), NcStatus> {
        if !self.open || self.value.is_some() {
            return Err(NC_E_INVALID_ARG);
        }
        self.value = Some(value);
        Ok(())
    }

    fn field(&mut self, name: NcCopyFromBufferOffset<'_, u8>) -> Result<(), NcStatus> {
        if self.open && name.as_slice() == b"value" { Ok(()) } else { Err(NC_E_INVALID_ARG) }
    }

    unsupported! {
        fn serialize_unit();
        fn serialize_bool(_: bool);
        fn serialize_u8(_: u8);
        fn serialize_u32(_: u32);
        fn serialize_u64(_: u64);
        fn serialize_i8(_: i8);
        fn serialize_i16(_: i16);
        fn serialize_i32(_: i32);
        fn serialize_i64(_: i64);
        fn serialize_f32(_: f32);
        fn serialize_f64(_: f64);
        fn serialize_string(_: NcCopyFromBufferOffset<'_, u8>);
        fn begin_record(_: u32);
        fn end_record();
        fn begin_sequence(_: u32);
        fn end_sequence();
        fn begin_map(_: u32);
        fn end_map();
        fn begin_option(_: bool);
        fn end_option();
        fn begin_variant(_: u32, _: NcCopyFromBufferOffset<'_, u8>);
        fn end_variant();
        fn fail(_: NcStatus, _: NcCopyFromBufferOffset<'_, u8>);
        fn finish();
    }
}

impl builtin::IObjectWriter for Writer {
    fn begin_object(&mut self, fields: u32) -> Result<(), NcStatus> {
        if self.open || fields != 1 {
            return Err(NC_E_INVALID_ARG);
        }
        self.open = true;
        Ok(())
    }

    fn end_object(&mut self) -> Result<(), NcStatus> {
        if !self.open || self.value.is_none() {
            return Err(NC_E_INVALID_ARG);
        }
        self.open = false;
        Ok(())
    }

    unsupported! {
        fn write_arc(_: SharedBorrow<'_, IUnknown>);
        fn write_weak(_: WeakBorrow<'_, IUnknown>);
        fn write_box(_: BoxBorrow<'_, builtin::IPersistableAbi>);
    }
}

macro_rules! implementation {
    ($name:ident, $api:ident) => {
        #[com_object($api::IPersistable)]
        struct $name(u16);

        impl $api::IPersistable for $name {
            fn write(&self, mut writer: ComMut<'_, $api::IObjectWriterAbi>) -> Result<(), NcStatus> {
                writer.begin_object(1)?;
                writer.field(NcCopyFromBufferOffset::new(0, b"value"))?;
                writer.serialize_u16(self.0)?;
                writer.end_object()
            }
        }
    };
}
implementation!(Builtin, builtin);
implementation!(Fresh, peer);

macro_rules! exercise {
    ($implementation:ident, $api:ident) => {{
        assert_eq!(builtin::IObjectWriterAbi::INTERFACE_ID, $api::IObjectWriterAbi::INTERFACE_ID);
        assert_eq!(builtin::IObjectReaderAbi::INTERFACE_ID, $api::IObjectReaderAbi::INTERFACE_ID);
        assert_eq!(builtin::IWeakAssignmentAbi::INTERFACE_ID, $api::IWeakAssignmentAbi::INTERFACE_ID);
        let root = ComArc::<IUnknown>::new($implementation(42));
        let persistable = root.query::<$api::IPersistableAbi>().unwrap();
        let mut scope = ScopedComObject::new(Writer::default());
        let raw = builtin::ScopedObjectWriter::borrow_mut(&mut scope).as_raw();
        // SAFETY: Both peers publish the exact signed writer identity, and the
        // scoped implementation remains live and exclusively borrowed for this call.
        let writer = unsafe { ComMut::try_from_raw(ComRaw { object: raw.object, vtable: raw.vtable.cast() }) }.unwrap();
        persistable.write(writer).unwrap();
        let written = scope.into_inner();
        assert!(!written.open);
        assert_eq!(written.value, Some(42));
    }};
}

#[test]
fn fresh_wrappers_call_builtin_implementations() {
    exercise!(Builtin, peer);
}

#[test]
fn builtin_wrappers_call_fresh_implementations() {
    exercise!(Fresh, builtin);
}
