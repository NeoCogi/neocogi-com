//! Fresh and checked-in peers invoke the exact same native persistence slot.
#[allow(dead_code)]
mod peer;

use core::{ffi::c_void, ptr::NonNull};
use neocogi_com_sdk::{
    ComResult, BoxBorrow, ComArc, ComInterface, ComMut, ComObject, ComRaw, IUnknown, IUnknownVTable, NC_E_INVALID_ARG,
    NcCopyFromBufferOffset, NcObjectUnknownVTable, NcStatus, SharedBorrow, WeakBorrow, __ComSharedInner, com_object,
    persistence as builtin,
    serialization::{ISerializer, scope::ScopedComObject},
};

/// Checks a complete object record through the exact inherited codec prefix.
struct Writer {
    expected: &'static [(&'static [u8], u16)],
    record_started: bool,
    field_ready: bool,
    written: usize,
}

impl Writer {
    /// Creates a fresh scoped writer that admits this sequence of fields.
    fn new(expected: &'static [(&'static [u8], u16)]) -> Self {
        Self { expected, record_started: false, field_ready: false, written: 0 }
    }

    /// Verifies the announced record and all of its field writes completed.
    fn assert_complete(self) {
        assert!(self.record_started);
        assert!(!self.field_ready);
        assert_eq!(self.written, self.expected.len());
    }
}

macro_rules! unsupported {
    ($(fn $name:ident($(_: $ty:ty),*);)*) => {$(
        fn $name(&mut self $(, _: $ty)*) -> ComResult<(), NcStatus> { ComResult::Err(NC_E_INVALID_ARG) }
    )*};
}

impl ISerializer for Writer {
    fn serialize_u16(&mut self, value: u16) -> ComResult<(), NcStatus> {
        if !self.field_ready || self.expected.get(self.written).is_none_or(|&(_, expected)| value != expected) {
            return ComResult::Err(NC_E_INVALID_ARG);
        }
        self.field_ready = false;
        self.written += 1;
        ComResult::Ok(())
    }

    fn field(&mut self, name: NcCopyFromBufferOffset<'_, u8>) -> ComResult<(), NcStatus> {
        if !self.record_started || self.field_ready || self.expected.get(self.written).is_none_or(|&(expected, _)| name.as_slice() != expected) {
            return ComResult::Err(NC_E_INVALID_ARG);
        }
        self.field_ready = true;
        ComResult::Ok(())
    }

    fn write_record(&mut self, fields: u32) -> ComResult<(), NcStatus> {
        if self.record_started || fields as usize != self.expected.len() {
            return ComResult::Err(NC_E_INVALID_ARG);
        }
        self.record_started = true;
        ComResult::Ok(())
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
        fn write_sequence(_: u32);
        fn write_map(_: u32);
        fn write_option(_: bool);
        fn write_variant(_: u32, _: NcCopyFromBufferOffset<'_, u8>, _: bool);
        fn fail(_: NcStatus, _: NcCopyFromBufferOffset<'_, u8>);
        fn finish();
    }
}

impl builtin::IObjectWriter for Writer {
    unsupported! {
        fn write_arc(_: SharedBorrow<'_, IUnknown>);
        fn write_weak(_: WeakBorrow<'_, IUnknown>);
        fn write_box(_: BoxBorrow<'_, builtin::IPersistableAbi>);
    }
}

#[com_object(persist = "proof.PersistencePeer")]
struct Builtin {
    value: u16,
}

/// Supplies the same class and a signed persistence table from the fresh bindings.
struct Fresh(u16);

impl peer::IPersistable for Fresh {
    fn write(&self, mut writer: ComMut<'_, peer::IObjectWriterAbi>) -> ComResult<(), NcStatus> {
        ComResult::from_fn(|| {
            writer.write_record(1).into_result()?;
            writer.field(NcCopyFromBufferOffset::new(0, b"value")).into_result()?;
            writer.serialize_u16(self.0).into_result()
        })
    }
}

// SAFETY: the fresh vtable uses this exact concrete storage, and both entries
// expose local interfaces. The generated class and manual provider save the same field.
unsafe impl ComObject for Fresh {
    const UNKNOWN_VTABLE: &'static NcObjectUnknownVTable = Builtin::UNKNOWN_VTABLE;
    const VTABLES: &'static [*const IUnknownVTable] = &[
        Self::UNKNOWN_VTABLE.as_unknown_ptr(),
        (&peer::IPersistableVtblFor::<Self>::VTABLE as *const peer::IPersistableVTable).cast(),
    ];

    unsafe fn borrow_abi_ref<'a>(object: NonNull<c_void>) -> Result<&'a Self, NcStatus> {
        // SAFETY: the exact vtable is installed only in the shared storage below.
        Ok(unsafe { __ComSharedInner::<Self>::borrow_ref(object) })
    }
}

macro_rules! exercise {
    ($root:expr, $api:ident, $fields:expr) => {{
        assert_eq!(builtin::IObjectWriterAbi::INTERFACE_ID, $api::IObjectWriterAbi::INTERFACE_ID);
        assert_eq!(builtin::IObjectReaderAbi::INTERFACE_ID, $api::IObjectReaderAbi::INTERFACE_ID);
        assert_eq!(builtin::IWeakAssignmentAbi::INTERFACE_ID, $api::IWeakAssignmentAbi::INTERFACE_ID);
        let root = $root;
        let persistable = root.query::<$api::IPersistableAbi>().unwrap();
        let mut scope = ScopedComObject::new(Writer::new($fields));
        let raw = builtin::ScopedObjectWriter::borrow_mut(&mut scope).as_raw();
        // SAFETY: Both peers publish the exact signed writer identity, and the
        // scoped implementation remains live and exclusively borrowed for this call.
        let writer = unsafe { ComMut::try_from_raw(ComRaw { object: raw.object, vtable: raw.vtable.cast() }) }.unwrap();
        persistable.write(writer).into_result().unwrap();
        scope.into_inner().assert_complete();
    }};
}

/// Both generated tables must accept the same native writer call through their own marker types.
#[test]
fn persistable_has_one_native_write_slot() {
    let _: unsafe extern "C" fn(*mut c_void, ComRaw<builtin::IObjectWriterAbi>, *mut neocogi_com_sdk::ValueResult<u8, neocogi_com_sdk::NcStatus>) = builtin::IPersistableVtblFor::<Builtin>::VTABLE.write;
    let _: unsafe extern "C" fn(*mut c_void, ComRaw<peer::IObjectWriterAbi>, *mut neocogi_com_sdk::ValueResult<u8, neocogi_com_sdk::NcStatus>) = peer::IPersistableVtblFor::<Fresh>::VTABLE.write;
    assert_eq!(builtin::IPersistableAbi::INTERFACE_ID, peer::IPersistableAbi::INTERFACE_ID);
    let chain: [neocogi_com_sdk::NcInterfaceId; 1] = [builtin::IPersistableAbi::INTERFACE_ID];
    assert_eq!(builtin::IPersistableAbi::INTERFACE_CHAIN, chain);
    assert_eq!(peer::IPersistableAbi::INTERFACE_CHAIN, chain);
    let [method] = peer::IPersistableAbi::IDL_INTERFACE.methods else { panic!("one writer slot") };
    assert_eq!(method.name, "write");
}

#[test]
fn fresh_wrappers_call_builtin_implementations() {
    exercise!(ComArc::<IUnknown>::new(Builtin { value: 42 }), peer, &[(b"value", 42)]);
}

#[test]
fn builtin_wrappers_call_fresh_implementations() {
    // SAFETY: Fresh's type info and callback agree on this exact shared backing.
    let root = unsafe { __ComSharedInner::<Fresh>::into_shared::<IUnknown>(Fresh(42)) };
    assert_eq!(Fresh::com_typeid(), root.com_typeid());
    exercise!(root, builtin, &[(b"value", 42)]);
}

#[test]
fn generated_unit_and_tuple_writers_keep_their_record_shape() {
    #[com_object]
    struct Unit;

    #[com_object]
    struct Tuple(
        u16,
        #[com_persist(skip)] std::rc::Rc<u16>,
        u16,
        #[cfg(any())] #[com_persist(skip)] u8,
    );

    exercise!(ComArc::<IUnknown>::new(Unit), peer, &[]);
    let tuple = Tuple(7, std::rc::Rc::new(99), 11);
    assert_eq!(*tuple.1, 99);
    exercise!(ComArc::<IUnknown>::new(tuple), peer, &[(b"0", 7), (b"2", 11)]);
}
