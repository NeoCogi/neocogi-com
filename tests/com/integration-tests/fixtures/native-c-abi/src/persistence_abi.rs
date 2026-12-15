//! Plain C calls the linked host's typed persistence service table.

use core::{mem::MaybeUninit, ptr::NonNull};
use neocogi_com_sdk::{
    ComArc, ComMut, ComObject, ComRaw, IUnknown, NC_OK, NcHostApi, NcObjectUnknownVTable, NcRawSharedBorrow, NcRawSharedOwner, NcStatus, SharedBorrow,
    __ComSharedInner, com_object,
    lifetime::NcObjectTypeInfo,
    persistence::{GraphLimits, IObjectReaderAbi, NcReadArc, ObjectFactoryRegistry, ObjectReader, ReadObject, read_arc_for, save_arc},
    serialization::ISerializationFormatAbi,
};

/// One shared class whose optional field exercises native graph traversal.
#[com_object(persist = "nc.tests.native_c_persistence.Node")]
struct Node {
    value: u8,
    child: Option<ComArc<IUnknown>>,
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

impl ReadObject for Gain {
    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        let (gain,) = Self::read_fields(reader)?;
        Ok(Self { gain })
    }
}

/// Converts the historical one-field record into the current two-field class.
///
/// # Safety
/// The host lends one live reader and a writable output slot for this call.
unsafe extern "C" fn migrate_gain(source: ComRaw<IObjectReaderAbi>, out: *mut NcRawSharedOwner<IUnknown>) -> NcStatus {
    let migrate = || {
        // SAFETY: The host supplies an exclusive reader for the historical shape.
        let source = unsafe { ComMut::try_from_raw(source) }?;
        let old = Gain::read(&mut ObjectReader::new(source))?;
        let value = u8::try_from(old.gain).map_err(|_| neocogi_com_sdk::NC_E_OUT_OF_RANGE)?;
        ComArc::<IUnknown>::try_new(Node { value, child: None })
    };
    match migrate() {
        Ok(owner) => {
            // SAFETY: Only success moves one shared credit to the host's output.
            unsafe { out.write(owner.into_raw()) };
            NC_OK
        }
        Err(status) => status.normalize_error(),
    }
}

unsafe extern "C" {
    /// Imports two independently declared C rows and restores through the alias.
    fn nc_c_migrate_gain(
        host: *const NcHostApi,
        info: *const NcObjectTypeInfo,
        old: *const NcObjectUnknownVTable,
        read: NcReadArc,
        migrate: NcReadArc,
        format: NcRawSharedBorrow<ISerializationFormatAbi>,
        document: *const u8,
        length: usize,
        output: *mut NcRawSharedOwner<IUnknown>,
    ) -> NcStatus;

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

#[test]
fn c_imports_historical_schema_and_restores_the_current_class() {
    let runtime = neocogi_com_host::initialize_runtime();
    let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
    registry.register_arc::<Gain>().unwrap();
    let gain = ComArc::<IUnknown>::new(Gain { gain: 73 });
    let codec = neocogi_com_serialization::ncb::format(Default::default());
    let bytes = save_arc(&codec, &registry, &gain, GraphLimits::default()).unwrap();
    let factory = neocogi_com_serialization::ncb::factory();
    let mut result = MaybeUninit::uninit();
    // SAFETY: Generated tables and readers have static lifetime. The host
    // borrows the document and codec only during the synchronous C call.
    let status = unsafe {
        nc_c_migrate_gain(
            neocogi_com_host::initialize_process(),
            __ComSharedInner::<Node>::type_info(),
            Gain::UNKNOWN_VTABLE,
            read_arc_for::<Node>,
            migrate_gain,
            SharedBorrow::from_arc(&factory).as_raw(),
            bytes.as_ptr(),
            bytes.len(),
            result.as_mut_ptr(),
        )
    };
    assert_eq!(status, NC_OK);
    // SAFETY: Success returns a genuine shared Node from the migration reader.
    let node = unsafe { ComArc::try_from_raw(result.assume_init()) }.unwrap();
    let allocation = NonNull::new(node.as_raw().object).unwrap();
    // SAFETY: The only successful migration above constructs this exact class.
    let value = unsafe { Node::borrow_abi_ref(allocation) }.unwrap();
    assert_eq!(value.value, 73);
    assert!(value.child.is_none());
}
