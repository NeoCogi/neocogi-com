//! Independent document producers exercise the typed host entry points in both codecs.

use super::*;
use core::sync::atomic::{AtomicUsize, Ordering};
use neocogi_com_sdk::{ComObject, ComSerialize, INcBytesAbi, NC_E_NOT_FOUND, NcBytes, com_object};
use neocogi_com_sdk::persistence::{
    GraphLimits, IPersistable, ObjectFactoryRegistry, ObjectReader, ReadObject, WeakSlot, restore_arc, restore_arc_with_context, restore_box,
};
use neocogi_com_sdk::serialization::{ISerializationFormat, ISerializerAbi, Limits, Serializer};

static CONSTRUCTIONS: AtomicUsize = AtomicUsize::new(0);
static DROPS: AtomicUsize = AtomicUsize::new(0);
const LEAF_ID: NcGuid = NcGuid::from_fields(1, 0, 0, [0; 8]);
const ROOT_ID: NcGuid = NcGuid::from_fields(2, 0, 0, [0; 8]);
const WRONG_ID: NcGuid = NcGuid::from_fields(3, 0, 0, [0; 8]);

#[com_object(neocogi_com_sdk::persistence::IPersistable, persist = "proof.GraphLeaf")]
struct Leaf {
    parent: WeakSlot<IUnknown>,
    #[com_persist(skip)]
    context: Option<ComArc<INcBytesAbi>>,
}

#[com_object(neocogi_com_sdk::persistence::IPersistable, persist = "proof.GraphRoot")]
struct Root {
    first: ComArc<IUnknown>,
    second: ComArc<IUnknown>,
    inline: ComBox<IUnknown>,
}

#[com_object(neocogi_com_sdk::persistence::IPersistable, ownership = exclusive, persist = "proof.BoxedValue")]
struct Boxed {
    gain: u16,
}

macro_rules! persistence_facet {
    ($($ty:ty),*) => {$(
        impl IPersistable for $ty {
            fn type_id(&self) -> Result<NcGuid, NcStatus> { unreachable!("graph code uses class metadata") }
            fn schema_version(&self) -> Result<u32, NcStatus> { unreachable!("graph code uses class metadata") }
            fn save_state(&self) -> Result<ComArc<INcBytesAbi>, NcStatus> { unreachable!("fixture writes bytes directly") }
            fn child_count(&self) -> Result<u32, NcStatus> { unreachable!("fixture writes bytes directly") }
            fn child(&self, _: u32) -> Result<ComArc<IUnknown>, NcStatus> { unreachable!("fixture writes bytes directly") }
        }
        impl Drop for $ty {
            fn drop(&mut self) { DROPS.fetch_add(1, Ordering::Relaxed); }
        }
    )*};
}
persistence_facet!(Leaf, Root, Boxed);

impl ReadObject for Leaf {
    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        let (parent,) = Self::read_fields(reader)?;
        let context = reader.construction_context()?;
        CONSTRUCTIONS.fetch_add(1, Ordering::Relaxed);
        Ok(Self { parent, context })
    }
}
impl ReadObject for Root {
    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        let (first, second, inline) = Self::read_fields(reader)?;
        CONSTRUCTIONS.fetch_add(1, Ordering::Relaxed);
        Ok(Self { first, second, inline })
    }
}
impl ReadObject for Boxed {
    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        let (gain,) = Self::read_fields(reader)?;
        CONSTRUCTIONS.fetch_add(1, Ordering::Relaxed);
        Ok(Self { gain })
    }
}

#[derive(Clone, Copy)]
enum Scenario {
    Live,
    UnknownType,
    ForwardArc,
    MissingWeak,
    BoxedRootWithExtra,
}

/// An independently encoded graph, without calling the tested host providers.
struct Document {
    scenario: Scenario,
}

impl ComSerialize for Document {
    fn com_serialize(&self, out: &mut Serializer<'_>) -> Result<(), NcStatus> {
        let leaf = Leaf::com_typeid().guid;
        let root = Root::com_typeid().guid;
        let boxed = Boxed::com_typeid().guid;
        let mut types = if matches!(self.scenario, Scenario::UnknownType) {
            [leaf, root, WRONG_ID]
        } else {
            [leaf, root, boxed]
        };
        types.sort_unstable_by_key(|id| id.to_uuid_bytes());
        let index = |guid: NcGuid| types.iter().position(|&candidate| candidate == guid).unwrap() as u32;
        out.begin_sequence(3)?;
        types.com_serialize(out)?;
        if matches!(self.scenario, Scenario::UnknownType) {
            out.begin_sequence(0)?;
            out.end_sequence()?;
            reference(out, 0, "ArcRef", ROOT_ID)?;
            return out.end_sequence();
        }
        out.begin_sequence(2)?;
        let mut definitions: [(NcGuid, NcGuid); 2] = [(LEAF_ID, leaf), (ROOT_ID, root)];
        if matches!(self.scenario, Scenario::ForwardArc) {
            definitions.swap(0, 1);
        }
        for (id, class) in definitions {
            out.begin_record(3)?;
            out.field("id")?;
            id.com_serialize(out)?;
            out.field("type_index")?;
            index(class).com_serialize(out)?;
            out.field("fields")?;
            if id == LEAF_ID {
                out.begin_record(1)?;
                out.field("parent")?;
                let id = if matches!(self.scenario, Scenario::MissingWeak) { WRONG_ID } else { ROOT_ID };
                reference(out, 1, "WeakRef", id)?;
            } else {
                out.begin_record(3)?;
                out.field("first")?;
                reference(out, 0, "ArcRef", LEAF_ID)?;
                out.field("second")?;
                reference(out, 0, "ArcRef", LEAF_ID)?;
                out.field("inline")?;
                inline_box(out, index(boxed), 37)?;
            }
            out.end_record()?;
            out.end_record()?;
        }
        out.end_sequence()?;
        if matches!(self.scenario, Scenario::BoxedRootWithExtra) {
            inline_box(out, index(boxed), 42)?;
        } else {
            reference(out, 0, "ArcRef", ROOT_ID)?;
        }
        out.end_sequence()
    }
}

fn reference(out: &mut Serializer<'_>, tag: u32, name: &str, target: NcGuid) -> Result<(), NcStatus> {
    out.begin_variant(tag, name)?;
    target.com_serialize(out)?;
    out.end_variant()
}

fn inline_box(out: &mut Serializer<'_>, type_index: u32, gain: u16) -> Result<(), NcStatus> {
    out.begin_variant(2, "InlineBox")?;
    out.begin_record(2)?;
    out.field("type_index")?;
    type_index.com_serialize(out)?;
    out.field("fields")?;
    out.begin_record(1)?;
    out.field("gain")?;
    gain.com_serialize(out)?;
    out.end_record()?;
    out.end_record()?;
    out.end_variant()
}

/// A foreign format can accept the caller's limits and open a more permissive session.
#[com_object(neocogi_com_sdk::serialization::ISerializationFormat)]
struct UnboundedFormat(ComArc<ISerializationFormatAbi>);

impl ISerializationFormat for UnboundedFormat {
    fn create_serializer(&self, _: u64, _: u32, _: u32, _: u64) -> Result<ComBox<ISerializerAbi>, NcStatus> {
        self.0.create_serializer(1_000_000, 1000, 64, 10000)
    }

    fn create_deserializer(&self, input: NcCopyFromBufferOffset<'_, u8>, _: u64, _: u32, _: u32, _: u64) -> Result<ComBox<IDeserializerAbi>, NcStatus> {
        self.0.create_deserializer(input, 1_000_000, 1000, 64, 10000)
    }
}

/// An inline boxed root needs no shared definitions.
struct BoxedDocument;

impl ComSerialize for BoxedDocument {
    fn com_serialize(&self, out: &mut Serializer<'_>) -> Result<(), NcStatus> {
        out.begin_sequence(3)?;
        [Boxed::com_typeid().guid].com_serialize(out)?;
        out.begin_sequence(0)?;
        out.end_sequence()?;
        out.begin_variant(2, "InlineBox")?;
        out.begin_record(2)?;
        out.field("type_index")?;
        0u32.com_serialize(out)?;
        out.field("fields")?;
        out.begin_record(1)?;
        out.field("gain")?;
        42u16.com_serialize(out)?;
        out.end_record()?;
        out.end_record()?;
        out.end_variant()?;
        out.end_sequence()
    }
}

#[test]
fn restores_postorder_aliases_inline_boxes_and_deferred_weaks_in_both_formats() {
    let mut registry = ObjectFactoryRegistry::new(&crate::initialize_runtime()).unwrap();
    registry.register_arc::<Root>().unwrap();
    registry.register_arc::<Leaf>().unwrap();
    registry.register_box::<Boxed>().unwrap();
    let context = NcBytes::from_slice(b"reader service").into_interface::<IUnknown>().unwrap();
    for codec in [
        neocogi_com_serialization::ncb::format(Limits::default()),
        Format::new(neocogi_com_serialization::json::factory(), Limits::default()),
    ] {
        CONSTRUCTIONS.store(0, Ordering::Relaxed);
        DROPS.store(0, Ordering::Relaxed);
        let good = codec.serialize_status(&Document { scenario: Scenario::Live }).unwrap();
        let owner = restore_arc_with_context::<IUnknown>(&codec, &registry, &good, Some(&context), GraphLimits::default()).unwrap();
        let allocation = |object: *mut core::ffi::c_void| core::ptr::NonNull::new(object).unwrap();
        // SAFETY: these owners were privately constructed by the exact registered class readers.
        let root = unsafe { Root::borrow_abi_ref(allocation(owner.as_raw().object)) }.unwrap();
        assert_eq!(root.first.as_raw().object, root.second.as_raw().object);
        let leaf = unsafe { Leaf::borrow_abi_ref(allocation(root.first.as_raw().object)) }.unwrap();
        let boxed = unsafe { Boxed::borrow_abi_ref(allocation(root.inline.as_raw().object)) }.unwrap();
        assert_eq!(leaf.context.as_ref().unwrap().as_raw().object, context.as_raw().object);
        assert_eq!(leaf.parent.get().unwrap().upgrade().unwrap().unwrap().as_raw().object, owner.as_raw().object);
        assert_eq!(boxed.gain, 37);
        drop(owner);
        assert_eq!(CONSTRUCTIONS.load(Ordering::Relaxed), 3);
        assert_eq!(DROPS.load(Ordering::Relaxed), 3);

        let bytes = codec.serialize_status(&BoxedDocument).unwrap();
        let boxed = restore_box::<IUnknown>(&codec, &registry, &bytes, GraphLimits::default()).unwrap();
        assert_eq!(boxed.com_typeid(), Boxed::com_typeid());
        // SAFETY: The registered boxed constructor is the sole producer of this fixture.
        let value = unsafe { Boxed::borrow_abi_ref(allocation(boxed.as_raw().object)) }.unwrap();
        assert_eq!(value.gain, 42);
        drop(boxed);

        CONSTRUCTIONS.store(0, Ordering::Relaxed);
        DROPS.store(0, Ordering::Relaxed);
        let shallow = GraphLimits {
            object_depth: 1,
            ..GraphLimits::default()
        };
        assert_eq!(restore_arc::<IUnknown>(&codec, &registry, &good, shallow).err(), Some(NC_E_OUT_OF_RANGE));
        assert_eq!(CONSTRUCTIONS.load(Ordering::Relaxed), 1);
        assert_eq!(DROPS.load(Ordering::Relaxed), 1);

        CONSTRUCTIONS.store(0, Ordering::Relaxed);
        DROPS.store(0, Ordering::Relaxed);
        let queued_root = codec.serialize_status(&Document { scenario: Scenario::BoxedRootWithExtra }).unwrap();
        let limit = GraphLimits { objects: 3, ..GraphLimits::default() };
        assert_eq!(restore_box::<IUnknown>(&codec, &registry, &queued_root, limit).err(), Some(NC_E_OUT_OF_RANGE));
        assert_eq!(CONSTRUCTIONS.load(Ordering::Relaxed), 1);
        assert_eq!(DROPS.load(Ordering::Relaxed), 1);

        for (scenario, status, created) in [
            (Scenario::UnknownType, NC_E_NOT_FOUND, 0),
            (Scenario::ForwardArc, NC_E_INVALID_ARG, 0),
            (Scenario::MissingWeak, NC_E_INVALID_ARG, 3),
        ] {
            CONSTRUCTIONS.store(0, Ordering::Relaxed);
            DROPS.store(0, Ordering::Relaxed);
            let bytes = codec.serialize_status(&Document { scenario }).unwrap();
            assert_eq!(restore_arc::<IUnknown>(&codec, &registry, &bytes, GraphLimits::default()).err(), Some(status));
            assert_eq!(CONSTRUCTIONS.load(Ordering::Relaxed), created);
            assert_eq!(DROPS.load(Ordering::Relaxed), created);
        }
    }

    let good = neocogi_com_serialization::ncb::format(Limits::default())
        .serialize_status(&Document { scenario: Scenario::Live })
        .unwrap();
    CONSTRUCTIONS.store(0, Ordering::Relaxed);
    for limits in [
        Limits { depth: 1, ..Limits::default() },
        Limits { depth: 3, ..Limits::default() },
        Limits { elements: 2, ..Limits::default() },
        Limits { values: 12, ..Limits::default() },
    ] {
        let factory = ComArc::new(UnboundedFormat(neocogi_com_serialization::ncb::factory()));
        let codec = Format::new(factory, limits);
        assert_eq!(
            restore_arc::<IUnknown>(&codec, &registry, &good, GraphLimits::default()).err(),
            Some(NC_E_OUT_OF_RANGE)
        );
        assert_eq!(CONSTRUCTIONS.load(Ordering::Relaxed), 0);
    }
}
