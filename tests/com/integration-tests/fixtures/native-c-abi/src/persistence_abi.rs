//! Plain C calls the linked host's typed persistence service table.

use core::{mem::MaybeUninit, ptr::NonNull};
use neocogi_com_sdk::{
    ComArc, ComMut, ComObject, IUnknown, NC_OK, NcHostApi, NcObjectUnknownVTable, NcRawSharedBorrow, NcRawSharedOwner, NcStatus, SharedBorrow,
    __ComSharedInner, com_object,
    lifetime::NcObjectTypeInfo,
    persistence::{IObjectWriterAbi, IPersistable, NcReadArc, ObjectReader, ObjectWriter, ReadObject, read_arc_for},
    serialization::ISerializationFormatAbi,
};

/// One shared class whose optional field exercises native graph traversal.
#[com_object(persist = "nc.tests.native_c_persistence.Node")]
struct Node {
    value: u8,
    child: Option<ComArc<IUnknown>>,
}

impl IPersistable for Node {
    fn write(&self, writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus> {
        self.write_fields(&mut ObjectWriter::new(writer))
    }
}

impl ReadObject for Node {
    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        let (value, child) = Self::read_fields(reader)?;
        Ok(Self { value, child })
    }
}

/// An ordinary class with a valid Arc credit and a different native class identity.
#[com_object]
struct Wrong;

/// Canonical class and field spelling shared with the independent C vector.
#[com_object(persist = "example.Gain")]
struct Gain {
    gain: u16,
}

impl IPersistable for Gain {
    fn write(&self, writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus> {
        self.write_fields(&mut ObjectWriter::new(writer))
    }
}

unsafe extern "C" {
    fn nc_c_matches_persisted_gain(table: *const NcObjectUnknownVTable) -> i32;

    /// Calls the native registry, boxed save output, result validation and restore slots.
    fn nc_c_exercise_persistence(
        host: *const NcHostApi,
        info: *const NcObjectTypeInfo,
        read: NcReadArc,
        format: NcRawSharedBorrow<ISerializationFormatAbi>,
        root: NcRawSharedOwner<IUnknown>,
        wrong: NcRawSharedOwner<IUnknown>,
        output: *mut NcRawSharedOwner<IUnknown>,
    ) -> NcStatus;
}

#[test]
fn c_checks_canonical_class_schema_and_guid() {
    // SAFETY: the C check borrows the generated immutable class table and schema.
    assert_eq!(unsafe { nc_c_matches_persisted_gain(Gain::UNKNOWN_VTABLE) }, 1);
}

#[test]
fn plain_c_saves_and_restores_through_the_linked_host() {
    let leaf = ComArc::<IUnknown>::new(Node { value: 42, child: None });
    let root = ComArc::<IUnknown>::new(Node { value: 23, child: Some(leaf) });
    let format = neocogi_com_serialization::ncb::factory();
    let mut restored = MaybeUninit::uninit();
    // SAFETY: The explicit format stays borrowed; C takes both owner credits
    // and uses the writable output and generated reader only for this call.
    let result = unsafe {
        nc_c_exercise_persistence(
            neocogi_com_host::initialize_process(),
            __ComSharedInner::<Node>::type_info(),
            read_arc_for::<Node>,
            SharedBorrow::from_arc(&format).as_raw(),
            root.into_raw(),
            ComArc::<IUnknown>::new(Wrong).into_raw(),
            restored.as_mut_ptr(),
        )
    };
    assert_eq!(result, NC_OK);
    // SAFETY: the successful native result transfers exactly one shared credit.
    let root = unsafe { ComArc::try_from_raw(restored.assume_init()) }.unwrap();
    let view = |owner: &ComArc<IUnknown>| {
        let allocation = NonNull::new(owner.as_raw().object).unwrap();
        // SAFETY: the admitted constructor above returns this exact Rust class.
        unsafe { Node::borrow_abi_ref(allocation) }.unwrap()
    };
    let root_value = view(&root);
    assert_eq!(root_value.value, 23);
    let leaf = view(root_value.child.as_ref().unwrap());
    assert_eq!(leaf.value, 42);
    assert!(leaf.child.is_none());
}
