//! Independent document producers exercise the typed host entry points in both codecs.

use super::*;
use core::sync::atomic::{AtomicUsize, Ordering};
use neocogi_com_sdk::{ComResult, ComObject, INcBytesAbi, NC_E_NOT_FOUND, NcBytes, NcOutputBuffer, __ComSharedInner, com_object, guid_from_qualified_name};
use neocogi_com_sdk::{NcPersistenceApi, NcPersistenceContext};
use neocogi_com_sdk::persistence::{
    GraphLimits, IObjectWriterAbi, IPersistable, NcArcReadEntry, NcPersistenceConstructors, ObjectFactoryRegistry, ObjectReader, ObjectWriter, Persisted,
    WeakSlot, read_arc_for, restore_arc, restore_arc_with_context, restore_box, save_arc, save_box,
    test_support::{ManualWriter, WriteFixture},
};
use neocogi_com_sdk::serialization::{ISerializationFormat, ISerializationOutputAbi, ISerializerAbi, Limits, Serializer};

static CONSTRUCTIONS: AtomicUsize = AtomicUsize::new(0);
static DROPS: AtomicUsize = AtomicUsize::new(0);
/// Observes weak assignment at destruction without exporting a private field.
static BOUND_WEAKS_AT_DROP: AtomicUsize = AtomicUsize::new(0);
static WRITES: AtomicUsize = AtomicUsize::new(0);
static WRITE_FAULT: AtomicUsize = AtomicUsize::new(0);
const LEAF_ID: NcGuid = NcGuid::from_fields(1, 0, 0, [0; 8]);
const ROOT_ID: NcGuid = NcGuid::from_fields(2, 0, 0, [0; 8]);
const WRONG_ID: NcGuid = NcGuid::from_fields(3, 0, 0, [0; 8]);
const LEAF_ALIAS: NcGuid = guid_from_qualified_name("proof.GraphLeaf.old");

#[com_object(persist = "proof.GraphLeaf")]
struct Leaf {
    parent: WeakSlot<IUnknown>,
    #[com_persist(skip)]
    context: Option<ComArc<INcBytesAbi>>,
}

#[com_object(persist = "proof.GraphRoot", after_deserialize = count_construction)]
struct Root {
    first: ComArc<IUnknown>,
    second: ComArc<IUnknown>,
    inline: ComBox<IUnknown>,
}

#[com_object(ownership = exclusive, persist = "proof.BoxedValue", after_deserialize = count_construction)]
struct Boxed {
    gain: u16,
}

#[com_object(persist = "proof.EmptyLeaf")]
struct EmptyLeaf {}

type Vec2<T> = Vec<Vec<T>>;
type Vec4<T> = Vec2<Vec2<T>>;
type Vec8<T> = Vec4<Vec4<T>>;
type Vec16<T> = Vec8<Vec8<T>>;
type Vec32<T> = Vec16<Vec16<T>>;
type NestedArc = Vec32<Vec16<Vec8<ComArc<IUnknown>>>>;

#[com_object(persist = "proof.NestedRoot")]
struct NestedRoot {
    first: ComArc<IUnknown>,
    nested: NestedArc,
    too_deep: Vec<NestedArc>,
}

/// Places one owner beneath 56 one-element collections.
fn nested_arc(owner: ComArc<IUnknown>) -> NestedArc {
    fn twice<T>(value: T) -> Vec2<T> {
        vec![vec![value]]
    }
    fn four<T>(value: T) -> Vec4<T> {
        twice(twice(value))
    }
    fn eight<T>(value: T) -> Vec8<T> {
        four(four(value))
    }
    fn sixteen<T>(value: T) -> Vec16<T> {
        eight(eight(value))
    }
    fn thirty_two<T>(value: T) -> Vec32<T> {
        sixteen(sixteen(value))
    }
    thirty_two(sixteen(eight(owner)))
}

/// Counts successful constructions in the independent graph fixture.
fn count_construction<T>(_: &mut T) -> Result<(), NcStatus> {
    CONSTRUCTIONS.fetch_add(1, Ordering::Relaxed);
    Ok(())
}

/// A local field error must reach the host even when the provider returns success.
struct RefusedField;

impl Persisted for RefusedField {
    const TYPE: neocogi_com_sdk::idl_metadata::ValueType = <()>::TYPE;

    fn write(&self, _: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
        Err(NC_E_OUT_OF_MEMORY)
    }

    fn read(_: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        unreachable!("save fails before producing a document")
    }
}

macro_rules! persistence_facet {
    ($($ty:ty $(=> $inspect_drop:expr, $read:expr)?),*) => {$(
        impl WriteFixture for $ty {
                $(fn read_fixture(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
                    ($read)(reader)
                })?
                fn write_fixture(&self, mut writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus> {
                    WRITES.fetch_add(1, Ordering::Relaxed);
                    match WRITE_FAULT.load(Ordering::Relaxed) {
                        1 => {
                            let mut writer = ObjectWriter::new(writer);
                            writer.write_record(1)?;
                            let _ = writer.write_field("failure", &RefusedField);
                            Ok(())
                        }
                        2 => {
                            writer.write_record(1).into_result()?;
                            writer.field(NcCopyFromBufferOffset::new(1, b"offset")).into_result()?;
                            unreachable!("an offset field must fail during discovery")
                        }
                        3 => {
                            writer.write_record(1).into_result()?;
                            writer.field(text("invalid_case")).into_result()?;
                            writer.write_variant(0, NcCopyFromBufferOffset::new(0, &[0xff]), false).into_result()?;
                            unreachable!("an invalid UTF-8 case must fail during discovery")
                        }
                        // Host checks must reject an incomplete or extra record
                        // even without a Rust counter in ObjectWriter.
                        4 => ObjectWriter::new(writer).write_record(1),
                        5 => {
                            let mut writer = ObjectWriter::new(writer);
                            writer.write_record(0)?;
                            let _ = writer.write_record(0);
                            Ok(())
                        }
                        _ => IPersistable::write(self, writer).into_result(),
                    }
                }
        }
        impl Drop for $ty {
            fn drop(&mut self) {
                DROPS.fetch_add(1, Ordering::Relaxed);
                $(($inspect_drop)(self);)?
            }
        }
    )*};
}
persistence_facet!(
    Leaf => |leaf: &Leaf| {
        if leaf.parent.get().is_some() {
            BOUND_WEAKS_AT_DROP.fetch_add(1, Ordering::Relaxed);
        }
    }, |reader: &mut ObjectReader<'_>| {
        let mut leaf = <Leaf as Persisted>::read(reader)?;
        leaf.context = reader.construction_context()?;
        count_construction(&mut leaf)?;
        Ok(leaf)
    },
    Root, Boxed, EmptyLeaf, NestedRoot
);

#[derive(Clone, Copy)]
enum Scenario {
    Live,
    UnknownType,
    UnusedType,
    Alias { list_current: bool },
    ForwardArc,
    EarlierRoot,
    MissingWeak,
    BoxedRootWithExtra,
}

/// An independently encoded graph, without calling the tested host providers.
struct Document {
    scenario: Scenario,
}

impl Document {
    fn encode(&self, format: &Format) -> Result<Vec<u8>, NcStatus> {
        encode_document(format, |out| self.write(out))
    }

    fn write(&self, out: &mut ComMut<'_, ISerializerAbi>) -> Result<(), NcStatus> {
        let current_leaf = Leaf::com_typeid().guid;
        let leaf = if matches!(self.scenario, Scenario::Alias { .. }) {
            LEAF_ALIAS
        } else {
            current_leaf
        };
        let root = Root::com_typeid().guid;
        let boxed = Boxed::com_typeid().guid;
        let mut types = vec![leaf, root, boxed];
        match self.scenario {
            Scenario::UnknownType => types[2] = WRONG_ID,
            Scenario::UnusedType => types.push(EmptyLeaf::com_typeid().guid),
            Scenario::Alias { list_current: true } => types.push(current_leaf),
            _ => {}
        }
        types.sort_unstable_by_key(|id| id.to_uuid_bytes());
        let index = |guid: NcGuid| types.iter().position(|&candidate| candidate == guid).unwrap() as u32;
        out.write_sequence(3).into_result()?;
        Serializer::new(out.as_com_mut()).write(types.as_slice())?;
        if matches!(self.scenario, Scenario::UnknownType) {
            out.write_sequence(0).into_result()?;
            return reference(out, 0, "ArcRef", ROOT_ID);
        }
        out.write_sequence(2).into_result()?;
        let mut definitions: [(NcGuid, NcGuid); 2] = [(LEAF_ID, leaf), (ROOT_ID, root)];
        if matches!(self.scenario, Scenario::ForwardArc) {
            definitions.swap(0, 1);
        }
        for (id, class) in definitions {
            out.write_record(3).into_result()?;
            out.field(text("id")).into_result()?;
            Serializer::new(out.as_com_mut()).write(&id)?;
            out.field(text("type_index")).into_result()?;
            out.serialize_u32(index(class)).into_result()?;
            out.field(text("fields")).into_result()?;
            if id == LEAF_ID {
                out.write_record(1).into_result()?;
                out.field(text("parent")).into_result()?;
                let id = if matches!(self.scenario, Scenario::MissingWeak) { WRONG_ID } else { ROOT_ID };
                reference(out, 1, "WeakRef", id)?;
            } else {
                out.write_record(3).into_result()?;
                out.field(text("first")).into_result()?;
                reference(out, 0, "ArcRef", LEAF_ID)?;
                out.field(text("second")).into_result()?;
                reference(out, 0, "ArcRef", LEAF_ID)?;
                out.field(text("inline")).into_result()?;
                inline_box(out, index(boxed), 37)?;
            }
        }
        if matches!(self.scenario, Scenario::BoxedRootWithExtra) {
            inline_box(out, index(boxed), 42)
        } else if matches!(self.scenario, Scenario::EarlierRoot) {
            reference(out, 0, "ArcRef", LEAF_ID)
        } else {
            reference(out, 0, "ArcRef", ROOT_ID)
        }
    }
}

fn reference(out: &mut ComMut<'_, ISerializerAbi>, tag: u32, name: &str, target: NcGuid) -> Result<(), NcStatus> {
    out.write_variant(tag, text(name), true).into_result()?;
    Serializer::new(out.as_com_mut()).write(&target)
}

fn inline_box(out: &mut ComMut<'_, ISerializerAbi>, type_index: u32, gain: u16) -> Result<(), NcStatus> {
    out.write_variant(2, text("InlineBox"), true).into_result()?;
    out.write_record(2).into_result()?;
    out.field(text("type_index")).into_result()?;
    out.serialize_u32(type_index).into_result()?;
    out.field(text("fields")).into_result()?;
    out.write_record(1).into_result()?;
    out.field(text("gain")).into_result()?;
    out.serialize_u16(gain).into_result()
}

/// A foreign format can accept the caller's limits and open a more permissive session.
#[com_object(neocogi_com_sdk::serialization::ISerializationFormat, persist = false)]
struct UnboundedFormat(ComArc<ISerializationFormatAbi>);

impl ISerializationFormat for UnboundedFormat {
    fn create_serializer(&self, _: u64, _: u32, _: u32, _: u64) -> ComResult<ComBox<ISerializerAbi>, NcStatus> {
        self.0.create_serializer(1_000_000, 1000, 64, 10000)
    }

    fn create_deserializer(&self, input: NcCopyFromBufferOffset<'_, u8>, _: u64, _: u32, _: u32, _: u64) -> ComResult<ComBox<IDeserializerAbi>, NcStatus> {
        self.0.create_deserializer(input, 1_000_000, 1000, 64, 10000)
    }
}

/// An inline boxed root needs no shared definitions.
fn boxed_document(format: &Format) -> Result<Vec<u8>, NcStatus> {
    encode_document(format, |out| {
        out.write_sequence(3).into_result()?;
        Serializer::new(out.as_com_mut()).write(&[Boxed::com_typeid().guid])?;
        out.write_sequence(0).into_result()?;
        inline_box(out, 0, 42)
    })
}

/// Finishes the independent raw format stream and reads its published bytes.
fn encode_document(format: &Format, write: impl FnOnce(&mut ComMut<'_, ISerializerAbi>) -> Result<(), NcStatus>) -> Result<Vec<u8>, NcStatus> {
    let mut codec = format.serializer()?;
    write(&mut codec.as_com_mut())?;
    codec.as_com_mut().finish().into_result()?;
    let output = codec.query_ref::<ISerializationOutputAbi>()?;
    let len = output.byte_len().into_result()? as usize;
    let mut bytes = NcOutputBuffer::<u8>::new();
    if output.copy_to(bytes.output(0, len)).into_result()? as usize != len || bytes.len() != len {
        return Err(NC_E_INVALID_ARG);
    }
    Ok(bytes.into_vec())
}

#[test]
fn restores_postorder_aliases_inline_boxes_and_deferred_weaks_in_both_formats() {
    let create_registry = || {
        let mut registry = ObjectFactoryRegistry::new(&crate::initialize_runtime()).unwrap();
        registry.register_arc::<ManualWriter<Root, false>>().unwrap();
        registry.register_arc::<ManualWriter<Leaf, false>>().unwrap();
        registry.register_box::<ManualWriter<Boxed, true>>().unwrap();
        registry
    };
    let registry = create_registry();
    let mut extended = create_registry();
    extended.register_arc::<EmptyLeaf>().unwrap();
    let alias = NcArcReadEntry {
        type_info: __ComSharedInner::<ManualWriter<Leaf, false>>::type_info(),
        saved_alias: LEAF_ALIAS,
        input_schema: core::ptr::null(),
        input_schema_len: 0,
        read: Some(read_arc_for::<ManualWriter<Leaf, false>>),
    };
    let provider = NcPersistenceConstructors {
        size: core::mem::size_of::<NcPersistenceConstructors>(),
        plugin_id: guid_from_qualified_name("proof.GraphLeaf.provider"),
        arcs: &alias,
        arc_count: 1,
        boxes: core::ptr::null(),
        box_count: 0,
    };
    // SAFETY: the alias row is live through import. It names the same linked
    // reader and the exact same class type information as the current row.
    unsafe { extended.import_static(&provider) }.unwrap();
    let context = NcBytes::from_slice(b"reader service").into_interface::<IUnknown>().unwrap();
    for codec in [
        neocogi_com_serialization::ncb::format(Limits::default()),
        Format::new(neocogi_com_serialization::json::factory(), Limits::default()),
    ] {
        CONSTRUCTIONS.store(0, Ordering::Relaxed);
        DROPS.store(0, Ordering::Relaxed);
        BOUND_WEAKS_AT_DROP.store(0, Ordering::Relaxed);
        let good = Document { scenario: Scenario::Live }.encode(&codec).unwrap();
        let owner = restore_arc_with_context::<IUnknown>(&codec, &registry, &good, Some(&context), GraphLimits::default()).unwrap();
        let allocation = |object: *mut core::ffi::c_void| core::ptr::NonNull::new(object).unwrap();
        // SAFETY: these owners were privately constructed by the exact registered class readers.
        let root = unsafe { ManualWriter::<Root, false>::borrow_value(allocation(owner.as_raw().object)) }.unwrap();
        assert_eq!(root.first.as_raw().object, root.second.as_raw().object);
        let leaf = unsafe { ManualWriter::<Leaf, false>::borrow_value(allocation(root.first.as_raw().object)) }.unwrap();
        let boxed = unsafe { ManualWriter::<Boxed, true>::borrow_value(allocation(root.inline.as_raw().object)) }.unwrap();
        assert_eq!(leaf.context.as_ref().unwrap().as_raw().object, context.as_raw().object);
        assert_eq!(leaf.parent.get().unwrap().upgrade().unwrap().unwrap().as_raw().object, owner.as_raw().object);
        assert_eq!(boxed.gain, 37);
        WRITES.store(0, Ordering::Relaxed);
        let saved = save_arc(&codec, &registry, &owner, GraphLimits::default()).unwrap();
        assert_eq!(WRITES.load(Ordering::Relaxed), 6);
        let copy = restore_arc::<IUnknown>(&codec, &registry, &saved, GraphLimits::default()).unwrap();
        // SAFETY: The root was constructed by the registered Root constructor.
        let copied = unsafe { ManualWriter::<Root, false>::borrow_value(allocation(copy.as_raw().object)) }.unwrap();
        assert_eq!(copied.first.as_raw().object, copied.second.as_raw().object);
        assert_ne!(copied.first.as_raw().object, root.first.as_raw().object);
        drop(copy);
        WRITES.store(0, Ordering::Relaxed);
        WRITE_FAULT.store(1, Ordering::Relaxed);
        let refused = save_arc(&codec, &registry, &owner, GraphLimits::default());
        WRITE_FAULT.store(0, Ordering::Relaxed);
        assert_eq!(refused, Err(NC_E_OUT_OF_MEMORY));
        assert_eq!(WRITES.load(Ordering::Relaxed), 1);
        for malformed_body in [2, 3, 4, 5] {
            WRITES.store(0, Ordering::Relaxed);
            WRITE_FAULT.store(malformed_body, Ordering::Relaxed);
            let refused = save_arc(&codec, &registry, &owner, GraphLimits::default());
            WRITE_FAULT.store(0, Ordering::Relaxed);
            assert_eq!(refused, Err(NC_E_INVALID_ARG));
            assert_eq!(WRITES.load(Ordering::Relaxed), 1);
        }
        drop(owner);
        assert_eq!(CONSTRUCTIONS.load(Ordering::Relaxed), 6);
        assert_eq!(DROPS.load(Ordering::Relaxed), 6);
        assert_eq!(BOUND_WEAKS_AT_DROP.load(Ordering::Relaxed), 2);

        let bytes = boxed_document(&codec).unwrap();
        let boxed = restore_box::<IUnknown>(&codec, &registry, &bytes, GraphLimits::default()).unwrap();
        assert_eq!(boxed.com_typeid(), Boxed::com_typeid());
        // SAFETY: The registered boxed constructor is the sole producer of this fixture.
        let value = unsafe { ManualWriter::<Boxed, true>::borrow_value(allocation(boxed.as_raw().object)) }.unwrap();
        assert_eq!(value.gain, 42);
        WRITES.store(0, Ordering::Relaxed);
        let saved_box = save_box(&codec, &registry, &boxed, GraphLimits::default()).unwrap();
        assert_eq!(WRITES.load(Ordering::Relaxed), 2);
        let copied_box = restore_box::<IUnknown>(&codec, &registry, &saved_box, GraphLimits::default()).unwrap();
        assert_eq!(copied_box.com_typeid(), Boxed::com_typeid());
        drop(copied_box);
        drop(boxed);

        CONSTRUCTIONS.store(0, Ordering::Relaxed);
        DROPS.store(0, Ordering::Relaxed);
        let shallow = GraphLimits {
            object_depth: 1,
            ..GraphLimits::default()
        };
        assert_eq!(restore_arc::<IUnknown>(&codec, &registry, &good, shallow).err(), Some(NC_E_OUT_OF_RANGE));
        assert_eq!(CONSTRUCTIONS.load(Ordering::Relaxed), 0);
        assert_eq!(DROPS.load(Ordering::Relaxed), 0);

        CONSTRUCTIONS.store(0, Ordering::Relaxed);
        DROPS.store(0, Ordering::Relaxed);
        let queued_root = Document { scenario: Scenario::BoxedRootWithExtra }.encode(&codec).unwrap();
        let limit = GraphLimits { objects: 3, ..GraphLimits::default() };
        assert_eq!(restore_box::<IUnknown>(&codec, &registry, &queued_root, limit).err(), Some(NC_E_OUT_OF_RANGE));
        assert_eq!(CONSTRUCTIONS.load(Ordering::Relaxed), 0);
        assert_eq!(DROPS.load(Ordering::Relaxed), 0);

        for (scenario, status, created) in [
            (Scenario::UnknownType, NC_E_NOT_FOUND, 0),
            (Scenario::ForwardArc, NC_E_INVALID_ARG, 0),
            (Scenario::EarlierRoot, NC_E_INVALID_ARG, 0),
            (Scenario::MissingWeak, NC_E_INVALID_ARG, 0),
        ] {
            CONSTRUCTIONS.store(0, Ordering::Relaxed);
            DROPS.store(0, Ordering::Relaxed);
            let bytes = Document { scenario }.encode(&codec).unwrap();
            assert_eq!(restore_arc::<IUnknown>(&codec, &registry, &bytes, GraphLimits::default()).err(), Some(status));
            assert_eq!(CONSTRUCTIONS.load(Ordering::Relaxed), created);
            assert_eq!(DROPS.load(Ordering::Relaxed), created);
        }

        let unused = Document { scenario: Scenario::UnusedType }.encode(&codec).unwrap();
        CONSTRUCTIONS.store(0, Ordering::Relaxed);
        DROPS.store(0, Ordering::Relaxed);
        BOUND_WEAKS_AT_DROP.store(0, Ordering::Relaxed);
        assert_eq!(
            restore_arc::<IUnknown>(&codec, &registry, &unused, GraphLimits::default()).err(),
            Some(NC_E_NOT_FOUND)
        );
        assert_eq!(
            CONSTRUCTIONS.load(Ordering::Relaxed),
            0,
            "the entire table must be admitted before construction"
        );
        assert_eq!(DROPS.load(Ordering::Relaxed), 0);

        assert_eq!(
            restore_arc::<IUnknown>(&codec, &extended, &unused, GraphLimits::default()).err(),
            Some(NC_E_INVALID_ARG)
        );
        assert_eq!(CONSTRUCTIONS.load(Ordering::Relaxed), 0, "unused rows are detected before construction");
        assert_eq!(DROPS.load(Ordering::Relaxed), 0, "no application owner was built");
        assert_eq!(BOUND_WEAKS_AT_DROP.load(Ordering::Relaxed), 0, "rejection precedes weak assignment");

        let alias = Document {
            scenario: Scenario::Alias { list_current: false },
        }
        .encode(&codec)
        .unwrap();
        restore_arc::<IUnknown>(&codec, &extended, &alias, GraphLimits::default()).unwrap();
        let surplus = Document {
            scenario: Scenario::Alias { list_current: true },
        }
        .encode(&codec)
        .unwrap();
        assert_eq!(
            restore_arc::<IUnknown>(&codec, &extended, &surplus, GraphLimits::default()).err(),
            Some(NC_E_INVALID_ARG),
            "using an alias does not mark the current GUID's row"
        );
    }

    // Previsit the shared owner shallowly. A deep reference still needs a
    // variant, GUID array and byte beneath its active provider scope.
    let mut nested_registry = ObjectFactoryRegistry::new(&crate::initialize_runtime()).unwrap();
    nested_registry.register_arc::<EmptyLeaf>().unwrap();
    nested_registry.register_arc::<NestedRoot>().unwrap();
    for factory in [neocogi_com_serialization::ncb::factory(), neocogi_com_serialization::json::factory()] {
        let codec = Format::new(factory.try_clone().unwrap(), Limits { depth: 64, ..Limits::default() });
        let first = ComArc::<IUnknown>::new(ManualWriter(EmptyLeaf {}));
        let legal = ComArc::<IUnknown>::new(ManualWriter(NestedRoot {
            first: first.try_clone().unwrap(),
            nested: nested_arc(first.try_clone().unwrap()),
            too_deep: Vec::new(),
        }));
        let bytes = save_arc(&codec, &nested_registry, &legal, GraphLimits::default()).unwrap();
        restore_arc::<IUnknown>(&codec, &nested_registry, &bytes, GraphLimits::default()).unwrap();
        // Discovery charges the root's class before opening its body. Its
        // child's class is charged only when the root writer supplies the
        // child. The budgets exercise refusal before the root or the child.
        for (values, writers) in [(57, 0), (74, 1), (112, 1)] {
            let bounded = Format::new(factory.try_clone().unwrap(), Limits { values, ..Limits::default() });
            WRITES.store(0, Ordering::Relaxed);
            assert_eq!(save_arc(&bounded, &nested_registry, &legal, GraphLimits::default()), Err(NC_E_OUT_OF_RANGE));
            assert_eq!(WRITES.load(Ordering::Relaxed), writers);
        }
        let illegal = ComArc::<IUnknown>::new(ManualWriter(NestedRoot {
            first: first.try_clone().unwrap(),
            nested: Vec::new(),
            too_deep: vec![nested_arc(first)],
        }));
        assert_eq!(save_arc(&codec, &nested_registry, &illegal, GraphLimits::default()), Err(NC_E_OUT_OF_RANGE));
    }

    let good = Document { scenario: Scenario::Live }
        .encode(&neocogi_com_serialization::ncb::format(Limits::default()))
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

/// The format accepts more elements than the host does. An excessive
/// count must fail before the array's declared arity is examined.
#[test]
fn fixed_array_checks_host_limit_before_typed_length() {
    #[com_object(ownership = exclusive, persist = "proof.FixedArray")]
    struct FixedArray {
        bytes: [u8; 2],
    }
    let mut registry = ObjectFactoryRegistry::new(&crate::initialize_runtime()).unwrap();
    registry.register_box::<FixedArray>().unwrap();
    for factory in [neocogi_com_serialization::ncb::factory(), neocogi_com_serialization::json::factory()] {
        let codec = Format::new(ComArc::new(UnboundedFormat(factory)), Limits { elements: 16, ..Limits::default() });
        for (count, error) in [(2, None), (16, Some(NC_E_INVALID_ARG)), (17, Some(NC_E_OUT_OF_RANGE))] {
            let bytes = encode_document(&codec, |out| {
                out.write_sequence(3).into_result()?;
                Serializer::new(out.as_com_mut()).write(&[FixedArray::com_typeid().guid])?;
                out.write_sequence(0).into_result()?;
                out.write_variant(2, text("InlineBox"), true).into_result()?;
                out.write_record(2).into_result()?;
                out.field(text("type_index")).into_result()?;
                out.serialize_u32(0).into_result()?;
                out.field(text("fields")).into_result()?;
                out.write_record(1).into_result()?;
                out.field(text("bytes")).into_result()?;
                out.write_sequence(count).into_result()?;
                for _ in 0..count {
                    out.serialize_u8(0).into_result()?;
                }
                Ok(())
            })
            .unwrap();
            assert_eq!(restore_box::<IUnknown>(&codec, &registry, &bytes, GraphLimits::default()).err(), error);
        }
    }
}

mod string_scratch {
    use super::*;
    use core::mem::MaybeUninit;
    use neocogi_com_sdk::{NC_OK, NcOutput, __ComSharedInner};

    static EARLY_OWNER_DROPS: AtomicUsize = AtomicUsize::new(0);

    /// A saved class whose native reader uses fixed scratch for its string field.
    #[com_object(persist = "proof.ScratchString")]
    struct ScratchString {
        value: String,
    }

    impl Drop for ScratchString {
        fn drop(&mut self) {
            if self.value.is_empty() {
                EARLY_OWNER_DROPS.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    /// Constructs the class through its real native reader vtable with fixed storage.
    /// The host provides a live reader of the exact type and valid output storage for one shared credit.
    unsafe extern "C" fn read<const CAPACITY: usize>(source: ComRaw<IObjectReaderAbi>, out: *mut NcRawSharedOwner<IUnknown>) -> NcStatus {
        let result = (|| {
            // SAFETY: The registered constructor borrows the host's live reader for this call.
            let mut reader = unsafe { ComMut::try_from_raw(source) }?;
            if reader.read_record(1).into_result()? != 1 {
                return Err(NC_E_INVALID_ARG);
            }
            if CAPACITY == 0 {
                // Exercise a constructor that returns an owner before reading
                // the record's only field. The host has yet to leave the body.
                return ComArc::<IUnknown>::try_new(ScratchString { value: String::new() });
            }
            if !reader.field(text("value")).into_result()? {
                return Err(NC_E_INVALID_ARG);
            }
            reader.enter_value().into_result()?;
            let len = reader.string_len().into_result()? as usize;
            let mut scratch = [MaybeUninit::uninit(); CAPACITY];
            let mut published = 0;
            let copied = reader.copy_string(NcOutput::from_slots(0, &mut scratch, &mut published)?).into_result()? as usize;
            if copied != len || published != len {
                return Err(NC_E_INVALID_ARG);
            }
            // SAFETY: Successful publication identifies the initialized byte prefix.
            let bytes = unsafe { core::slice::from_raw_parts(scratch.as_ptr().cast::<u8>(), published) };
            let value = core::str::from_utf8(bytes).map_err(|_| NC_E_INVALID_ARG)?.to_owned();
            reader.leave_value().into_result()?;
            ComArc::<IUnknown>::try_new(ScratchString { value })
        })();
        match result {
            Ok(owner) => {
                // SAFETY: Success transfers this one credit into the host's writable output slot.
                unsafe { out.write(owner.into_raw()) };
                NC_OK
            }
            Err(status) => status,
        }
    }

    #[test]
    fn copies_a_short_string_into_scratch_larger_than_the_document_limit() {
        const SCRATCH: usize = 512;
        let graph = GraphLimits::default();
        let mut source = ObjectFactoryRegistry::new(&crate::initialize_runtime()).unwrap();
        source.register_arc::<ScratchString>().unwrap();
        let original = ComArc::<IUnknown>::new(ScratchString { value: "ok".into() });
        let registry = |constructor| {
            let mut registry = ConstructorRegistry::default();
            // SAFETY: The class type information and native constructor code remain live and immutable.
            unsafe {
                registry.register_arc(&NcArcReadEntry {
                    type_info: __ComSharedInner::<ScratchString>::type_info(),
                    saved_alias: NcGuid::nil(),
                    input_schema: core::ptr::null(),
                    input_schema_len: 0,
                    read: Some(constructor),
                })
            }
            .unwrap();
            registry
        };
        let enough = registry(read::<SCRATCH>);
        let too_small = registry(read::<1>);
        let incomplete = registry(read::<0>);
        for factory in [neocogi_com_serialization::ncb::factory(), neocogi_com_serialization::json::factory()] {
            let codec = Format::new(factory.try_clone().unwrap(), Limits::default());
            let bytes = save_arc(&codec, &source, &original, graph).unwrap();
            assert!(bytes.len() < SCRATCH);
            let restore_with = |registry, bytes_limit| {
                let codec = Limits { bytes: bytes_limit, ..Limits::default() };
                restore(registry, factory.as_com_ref(), &bytes, None, GraphBudget::new(codec, graph), false)
            };
            let RestoredRoot::Arc(owner) = restore_with(&enough, bytes.len()).unwrap() else {
                panic!("shared class must restore as a shared owner");
            };
            // SAFETY: The registered native reader created a ScratchString in this live allocation.
            let restored = unsafe { ScratchString::borrow_abi_ref(core::ptr::NonNull::new(owner.as_raw().object).unwrap()) }.unwrap();
            assert_eq!(restored.value, "ok");
            assert_eq!(restore_with(&too_small, bytes.len()).err(), Some(NC_E_OUT_OF_RANGE));
            assert_eq!(restore_with(&enough, bytes.len() - 1).err(), Some(NC_E_OUT_OF_RANGE));
            EARLY_OWNER_DROPS.store(0, Ordering::Relaxed);
            assert_eq!(restore_with(&incomplete, bytes.len()).err(), Some(NC_E_INVALID_ARG));
            assert_eq!(
                EARLY_OWNER_DROPS.load(Ordering::Relaxed),
                1,
                "the unread body must release the unpublished owner"
            );
        }
    }
}

/// Keeps the raw native test context scoped even if an assertion fails.
struct NativeContext<'a>(&'a NcPersistenceApi, *mut NcPersistenceContext);

impl Drop for NativeContext<'_> {
    fn drop(&mut self) {
        // SAFETY: This context owns the live registry and has no active calls.
        unsafe { (self.0.destroy_context)(self.1) };
    }
}

mod failure_reports {
    use super::*;
    use std::{cell::Cell, ptr};
    use neocogi_com_sdk::{NC_E_CLOSED, NC_OK, NcPersistenceLimits, NcRawSharedBorrow};

    // The native constructor has no fixture instance. Its synchronous call and
    // the writer on this test thread share the input and record the actual
    // method replies so assertions run outside both native callbacks.
    thread_local! {
        static REPORT: Cell<(NcStatus, NcCopyFromBufferOffset<'static, u8>)> =
            const { Cell::new((NC_OK, NcCopyFromBufferOffset::new(0, b""))) };
        static REPLIES: Cell<Option<[Result<(), NcStatus>; 3]>> = const { Cell::new(None) };
    }

    /// The ordinary writer produces a valid empty record for the restore test.
    #[com_object(persist = "proof.FailureReport")]
    struct Reporting;

    /// Follow the first report with malformed and valid text to check error precedence.
    fn report(mut fail: impl FnMut(NcStatus, NcCopyFromBufferOffset<'static, u8>) -> ComResult<(), NcStatus>) {
        let (status, message) = REPORT.get();
        REPLIES.set(Some([
            fail(status, message).into_result(),
            fail(NC_E_OUT_OF_RANGE, NcCopyFromBufferOffset::new(0, b"\xff")).into_result(),
            fail(NC_E_NOT_FOUND, text("later")).into_result(),
        ]));
    }

    impl WriteFixture for Reporting {
        fn write_fixture(&self, mut writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus> {
            report(|status, message| writer.fail(status, message));
            // The host must prefer the recorded failure over this provider result.
            Err(NC_E_NOT_FOUND)
        }
    }

    /// Reject construction with a different status after reporting through the reader.
    ///
    /// # Safety
    /// The host lends a live exclusive object reader. Failure transfers no owner.
    unsafe extern "C" fn read(source: ComRaw<IObjectReaderAbi>, _: *mut NcRawSharedOwner<IUnknown>) -> NcStatus {
        // SAFETY: The registered callback borrows the exact reader for this call only.
        let mut reader = match unsafe { ComMut::try_from_raw(source) } {
            Ok(reader) => reader,
            Err(status) => return status,
        };
        report(|status, message| reader.fail(status, message));
        NC_E_NOT_FOUND
    }

    #[test]
    fn scoped_failure_reports_validate_text_and_keep_the_first_status() {
        let runtime = crate::initialize_runtime();
        let mut source = ObjectFactoryRegistry::new(&runtime).unwrap();
        source.register_arc::<Reporting>().unwrap();
        let original = ComArc::<IUnknown>::new(Reporting);
        let reporting = ComArc::<IUnknown>::new(ManualWriter(Reporting));

        // SAFETY: The linked host retains its immutable service table for process life.
        let api = unsafe { &*crate::initialize_process().persistence };
        let mut context = NativeContext(api, ptr::null_mut());
        let entry = NcArcReadEntry {
            type_info: __ComSharedInner::<Reporting>::type_info(),
            saved_alias: NcGuid::nil(),
            input_schema: ptr::null(),
            input_schema_len: 0,
            read: Some(read),
        };
        // SAFETY: The context has a unique writable slot and the linked class
        // and its reader live for the complete registration.
        unsafe {
            assert_eq!((api.create_context)(&mut context.1), NC_OK);
            assert_eq!((api.register_arc)(context.1, &entry), NC_OK);
        }
        // The string payload budget excludes diagnostics.
        let graph = GraphLimits {
            decoded_text_bytes: 0,
            ..GraphLimits::default()
        };
        let limits = NcPersistenceLimits::for_graph(Limits::default(), graph);
        for factory in [neocogi_com_serialization::ncb::factory(), neocogi_com_serialization::json::factory()] {
            let format = Format::new(factory.try_clone().unwrap(), Limits::default());
            let bytes = save_arc(&format, &source, &original, graph).unwrap();
            let writer = format.serializer().unwrap();
            let sentinel = writer.query_ref::<ISerializationOutputAbi>().unwrap().as_raw();
            for (status, offset, data, expected) in [
                (NC_E_CLOSED, 0, b"text".as_slice(), NC_E_CLOSED),
                (NC_E_CLOSED, 0, "fermé".as_bytes(), NC_E_CLOSED),
                (NC_E_CLOSED, 0, b"", NC_E_CLOSED),
                (NC_E_CLOSED, 0, b"\xff", NC_E_INVALID_ARG),
                (NC_E_CLOSED, 1, b"text", NC_E_INVALID_ARG),
                (NC_E_CLOSED, 1, b"", NC_E_INVALID_ARG),
                (NC_OK, 0, b"text", NC_E_INVALID_ARG),
                (NcStatus::from_code(1), 0, b"text", NC_E_INVALID_ARG),
            ] {
                REPORT.set((status, NcCopyFromBufferOffset::new(offset, data)));
                let mut output = sentinel;
                let mut owner = NcRawSharedOwner { view: original.as_raw() };
                // SAFETY: The registry, format and shared root live through save.
                // Both output slots contain borrowed sentinels and transfer no credit.
                let saved = unsafe { (api.save_arc)(context.1, factory.as_raw_shared_borrow(), reporting.as_raw_shared_borrow(), limits, &mut output) };
                let writer_replies = REPLIES.take();
                // SAFETY: The registry, format and complete input outlive restore.
                // The optional construction context is absent.
                let restored = unsafe {
                    (api.restore_arc)(
                        context.1,
                        factory.as_raw_shared_borrow(),
                        NcRawSharedBorrow::null(),
                        bytes.as_ptr(),
                        bytes.len(),
                        limits,
                        &mut owner,
                    )
                };
                let reader_replies = REPLIES.take();
                assert_eq!(output, sentinel);
                assert_eq!(owner.view, original.as_raw());
                assert_eq!((saved, restored), (expected, expected), "{status:?}, offset {offset}, bytes {data:?}");
                assert_eq!(writer_replies, Some([Err(expected); 3]));
                assert_eq!(reader_replies, Some([Err(expected); 3]));
            }
        }
    }
}

mod class_catalog {
    use super::*;
    use std::{cell::Cell, ptr};
    use neocogi_com_sdk::{NC_E_CLOSED, NC_E_NOINTERFACE, NC_OK, NcPersistenceLimits, NcRawSharedBorrow, __ComBoxedInner, __ComSharedInner};
    use neocogi_com_sdk::persistence::{IWeakAssignment, IWeakAssignmentVtblFor};

    /// Native result offered by a reader with either a complete or failed body.
    #[derive(Clone, Copy)]
    enum ReadMode {
        MissingFacet,
        FailedBodyWithMissingFacet,
        FailedBodyWithMatchingClass,
    }

    thread_local! {
        /// Selects a sticky failure and an equivalent or different returned catalog.
        static READ_MODE: Cell<ReadMode> = const { Cell::new(ReadMode::MissingFacet) };
        /// Counts only fixture classes and runs independently on each test worker.
        static VALUE_DROPS: Cell<usize> = const { Cell::new(0) };
    }

    #[com_object(IWeakAssignment, persist = "proof.CatalogArc")]
    struct ArcWithFacet {}

    #[com_object(persist = "proof.CatalogArc")]
    struct ArcWithoutFacet {}

    #[com_object(IWeakAssignment, ownership = exclusive, persist = "proof.CatalogBox")]
    struct BoxWithFacet {}

    #[com_object(ownership = exclusive, persist = "proof.CatalogBox")]
    struct BoxWithoutFacet {}

    macro_rules! empty_classes {
        ($($class:ty),+) => {$ (
            impl Drop for $class {
                fn drop(&mut self) {
                    VALUE_DROPS.set(VALUE_DROPS.get() + 1);
                }
            }
        )+};
    }
    empty_classes!(ArcWithFacet, ArcWithoutFacet, BoxWithFacet, BoxWithoutFacet);

    impl IWeakAssignment for ArcWithFacet {
        fn assign(&self, _: SharedBorrow<'_, IUnknown>) -> ComResult<(), NcStatus> {
            ComResult::Ok(())
        }
    }

    impl IWeakAssignment for BoxWithFacet {
        fn assign(&self, _: SharedBorrow<'_, IUnknown>) -> ComResult<(), NcStatus> {
            ComResult::Ok(())
        }
    }

    #[com_object(persist = "proof.CatalogAliasRoot")]
    struct AliasRoot {
        erased: ComArc<IUnknown>,
        typed: ComArc<IWeakAssignmentAbi>,
    }

    /// Registration fixtures describe alternate providers for the same saved
    /// class. A save must compare with live metadata before trying to retain.
    #[test]
    fn reordered_and_stale_catalogs_precede_retain_exhaustion() {
        use neocogi_com::{
            ComInterface, IUnknownVTable, NC_E_ABI_VERSION, NcAbiDigest, NcInterfaceId,
            lifetime::{NcObjectTypeInfo, NcSharedLifetimeState},
        };
        use neocogi_com_sdk::persistence::IPersistableVtblFor;

        const ORIGINAL: &NcObjectTypeInfo = __ComSharedInner::<ArcWithFacet>::type_info();
        // SAFETY: The generated permanent catalog contains the standalone
        // class, IWeakAssignment and IPersistable. Preserve the complete root.
        const TABLES: &[*const IUnknownVTable] = unsafe { core::slice::from_raw_parts(ORIGINAL.interfaces, ORIGINAL.interface_count) };
        /// Keep the original class and cleanup functions, replacing only its signed catalog.
        const fn proposal(tables: &'static [*const IUnknownVTable; 3]) -> NcObjectTypeInfo {
            NcObjectTypeInfo {
                destroy_value: ORIGINAL.destroy_value,
                deallocate: ORIGINAL.deallocate,
                interfaces: tables.as_ptr(),
                interface_count: tables.len(),
            }
        }
        const REVERSED: &[*const IUnknownVTable; 3] = &[TABLES[0], TABLES[2], TABLES[1]];
        static REORDERED: NcObjectTypeInfo = proposal(REVERSED);
        static OLD: NcInterfaceId = NcInterfaceId::new(IWeakAssignmentAbi::INTERFACE_ID.iid, NcAbiDigest::from_static(&[0; 32]));
        const STALE_TABLE: &neocogi_com_sdk::persistence::IWeakAssignmentVTable = &IWeakAssignmentVtblFor::<ArcWithFacet>::with_identity(&OLD);
        const OLD_TABLES: &[*const IUnknownVTable; 3] = &[
            TABLES[0],
            ptr::from_ref(&IPersistableVtblFor::<ArcWithFacet>::VTABLE).cast(),
            ptr::from_ref(STALE_TABLE).cast(),
        ];
        static STALE: NcObjectTypeInfo = proposal(OLD_TABLES);

        // A historical provider that cannot construct the requested class
        // never transfers an incompatible owner. Saving may not invoke it.
        unsafe extern "C" fn reject(_: ComRaw<IObjectReaderAbi>, _: *mut NcRawSharedOwner<IUnknown>) -> NcStatus {
            NC_E_CLOSED
        }
        let runtime = crate::initialize_runtime();
        let register = |info: &'static NcObjectTypeInfo| {
            let row = NcArcReadEntry {
                type_info: info,
                saved_alias: NcGuid::nil(),
                input_schema: ptr::null(),
                input_schema_len: 0,
                read: Some(reject),
            };
            let provider = NcPersistenceConstructors {
                size: size_of::<NcPersistenceConstructors>(),
                plugin_id: guid_from_qualified_name("proof.CatalogOrder"),
                arcs: &row,
                arc_count: 1,
                boxes: ptr::null(),
                box_count: 0,
            };
            let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
            // SAFETY: Only the row is borrowed until import returns. The
            // callback and all referenced tables and identities are static.
            unsafe { registry.import_static(&provider) }.unwrap();
            registry
        };
        let reordered = register(&REORDERED);
        let stale = register(&STALE);
        let format = neocogi_com_serialization::ncb::format(Limits::default());
        let owner = ComArc::<IUnknown>::new(ArcWithFacet {});
        let save = |registry| save_arc(&format, registry, &owner, GraphLimits::default());
        let bytes = save(&reordered).unwrap();
        assert_eq!(save(&stale), Err(NC_E_ABI_VERSION));
        // Basic root limits precede even a stale catalog. The live catalog in
        // turn precedes the capacity calculation for the class sequence.
        for limits in [
            GraphLimits { types: 0, ..GraphLimits::default() },
            GraphLimits { objects: 0, ..GraphLimits::default() },
        ] {
            assert_eq!(save_arc(&format, &stale, &owner, limits), Err(NC_E_OUT_OF_RANGE));
        }
        let shallow = neocogi_com_serialization::ncb::format(Limits { depth: 3, ..Limits::default() });
        assert_eq!(save_arc(&shallow, &stale, &owner, GraphLimits::default()), Err(NC_E_ABI_VERSION));
        assert_eq!(save_arc(&shallow, &reordered, &owner, GraphLimits::default()), Err(NC_E_OUT_OF_RANGE));
        // SAFETY: This thread holds the sole owner. The same checked save
        // borrow cannot run a writer or acquire a credit at the count limit.
        unsafe {
            let header = &*owner.as_raw().object.cast::<NcSharedLifetimeState>();
            header.with_exhausted_strong_count(|| {
                assert_eq!(save(&reordered), Err(NC_E_OUT_OF_RANGE));
                assert_eq!(save(&stale), Err(NC_E_ABI_VERSION));
            });
        }
        assert_eq!(save(&reordered).unwrap(), bytes);
    }

    /// A live IPersistable view alone cannot justify a retain. The same
    /// registration errors win both below and at the strong count limit.
    #[test]
    fn complete_catalog_admission_precedes_retain_exhaustion() {
        use neocogi_com::lifetime::NcSharedLifetimeState;
        let runtime = crate::initialize_runtime();
        let mut full = ObjectFactoryRegistry::new(&runtime).unwrap();
        full.register_arc::<ArcWithFacet>().unwrap();
        let mut small = ObjectFactoryRegistry::new(&runtime).unwrap();
        small.register_arc::<ArcWithoutFacet>().unwrap();
        let format = neocogi_com_serialization::ncb::format(Limits::default());
        for (owner, matched, different, error) in [
            (ComArc::<IUnknown>::new(ArcWithFacet {}), &full, &small, NC_E_INVALID_ARG),
            (ComArc::<IUnknown>::new(ArcWithoutFacet {}), &small, &full, NC_E_NOINTERFACE),
        ] {
            let save = |registry| save_arc(&format, registry, &owner, GraphLimits::default());
            assert_eq!(save(different), Err(error));
            let bytes = save(matched).unwrap();
            // SAFETY: These fresh, thread-local shared allocations have one
            // owner and no observers. Save borrows the root and checks retain
            // before calling any writer. The real count is restored on return.
            unsafe {
                let header = &*owner.as_raw().object.cast::<NcSharedLifetimeState>();
                header.with_exhausted_strong_count(|| {
                    assert_eq!(save(different), Err(error));
                    assert_eq!(save(matched), Err(NC_E_OUT_OF_RANGE));
                });
            }
            assert_eq!(save(matched).unwrap(), bytes);
        }
    }

    #[test]
    fn save_requires_the_same_catalog_for_typed_and_erased_references() {
        let runtime = crate::initialize_runtime();
        let mut missing = ObjectFactoryRegistry::new(&runtime).unwrap();
        missing.register_arc::<AliasRoot>().unwrap();
        missing.register_arc::<ArcWithoutFacet>().unwrap();
        let mut matching = ObjectFactoryRegistry::new(&runtime).unwrap();
        matching.register_arc::<AliasRoot>().unwrap();
        matching.register_arc::<ArcWithFacet>().unwrap();
        let typed = ComArc::<IWeakAssignmentAbi>::new(ArcWithFacet {});
        let erased = typed.query::<IUnknown>().unwrap();
        let root = ComArc::<IUnknown>::new(AliasRoot { erased, typed });
        let graph = GraphLimits::default();
        for factory in [neocogi_com_serialization::ncb::factory(), neocogi_com_serialization::json::factory()] {
            let format = Format::new(factory, Limits::default());
            assert_eq!(save_arc(&format, &missing, &root, graph), Err(NC_E_INVALID_ARG));
            let bytes = save_arc(&format, &matching, &root, graph).unwrap();
            let owner = restore_arc::<IUnknown>(&format, &matching, &bytes, graph).unwrap();
            // SAFETY: The registered AliasRoot reader created this still-owned allocation.
            let restored = unsafe { AliasRoot::borrow_abi_ref(core::ptr::NonNull::new(owner.as_raw().object).unwrap()) }.unwrap();
            assert_eq!(restored.erased.as_raw().object, restored.typed.as_raw().object);
        }
    }

    /// Save the same typed and erased views either as aliases or as two
    /// distinct allocations of the same class. Only the former can share a check.
    #[test]
    fn shared_class_admission_follows_allocation_identity() {
        use crate::persistence::graph_save::count_shared_validations;
        let runtime = crate::initialize_runtime();
        let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
        registry.register_arc::<AliasRoot>().unwrap();
        registry.register_arc::<ArcWithFacet>().unwrap();
        for factory in [neocogi_com_serialization::ncb::factory(), neocogi_com_serialization::json::factory()] {
            let format = Format::new(factory, Limits::default());
            for distinct in [false, true] {
                let typed = ComArc::<IWeakAssignmentAbi>::new(ArcWithFacet {});
                let erased = if distinct {
                    ComArc::new(ArcWithFacet {})
                } else {
                    typed.query::<IUnknown>().unwrap()
                };
                let root = ComArc::<IUnknown>::new(AliasRoot { erased, typed });
                let save = || save_arc(&format, &registry, &root, GraphLimits::default()).unwrap();
                let (bytes, checks) = count_shared_validations(save);
                assert_eq!(checks, if distinct { 3 } else { 2 });
                assert_eq!(save(), bytes);
            }
        }
    }

    /// An earlier provider of the same empty boxed schema. Its assignment
    /// interface has the current IID but an incompatible signature.
    struct PreviousBox;

    impl IPersistable for PreviousBox {
        fn write(&self, _: ComMut<'_, IObjectWriterAbi>) -> ComResult<(), NcStatus> {
            // Reaching the substituted writer would hide the catalog error.
            ComResult::Err(NC_E_CLOSED)
        }
    }

    impl IWeakAssignment for PreviousBox {
        fn assign(&self, _: SharedBorrow<'_, IUnknown>) -> ComResult<(), NcStatus> {
            ComResult::Err(NC_E_CLOSED)
        }
    }

    // SAFETY: The permanent class table describes the same empty schema.
    // Both callable tables dispatch to this exact boxed allocation. Only
    // the assignment identity differs from the registered provider's.
    unsafe impl ComObject for PreviousBox {
        const UNKNOWN_VTABLE: &'static neocogi_com::NcObjectUnknownVTable = BoxWithFacet::UNKNOWN_VTABLE;
        const VTABLES: &'static [*const neocogi_com::IUnknownVTable] = {
            use neocogi_com::{ComInterface, NcAbiDigest, NcInterfaceId};
            use neocogi_com_sdk::persistence::{IPersistableVtblFor, IWeakAssignmentVTable};
            static OLD: NcInterfaceId = NcInterfaceId::new(IWeakAssignmentAbi::INTERFACE_ID.iid, NcAbiDigest::from_static(&[0; 32]));
            const TABLE: &IWeakAssignmentVTable = &IWeakAssignmentVtblFor::<PreviousBox>::with_identity(&OLD);
            &[
                Self::UNKNOWN_VTABLE.as_unknown_ptr(),
                ptr::from_ref(TABLE).cast(),
                ptr::from_ref(&IPersistableVtblFor::<Self>::VTABLE).cast(),
            ]
        };

        unsafe fn borrow_abi_ref<'a>(object: ptr::NonNull<core::ffi::c_void>) -> Result<&'a Self, NcStatus> {
            // SAFETY: The caller holds a shared borrow of this exact box.
            Ok(unsafe { __ComBoxedInner::<Self>::borrow_ref(object) })
        }
    }

    // SAFETY: Only the sole owner can grant exclusive access to this box.
    unsafe impl neocogi_com_sdk::ComExclusiveObject for PreviousBox {
        unsafe fn borrow_abi_mut<'a>(object: ptr::NonNull<core::ffi::c_void>) -> Result<&'a mut Self, NcStatus> {
            // SAFETY: The caller supplies exclusive access to this exact box.
            Ok(unsafe { __ComBoxedInner::<Self>::borrow_mut(object) })
        }
    }

    /// Switches the inline provider only after discovery has accepted it.
    #[com_object(persist = "proof.BoxSubstitution")]
    struct BoxSubstitution {
        child: ComBox<IUnknown>,
        #[com_persist(skip)]
        emitted: Cell<bool>,
    }

    impl WriteFixture for BoxSubstitution {
        fn write_fixture(&self, writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus> {
            if !self.emitted.replace(true) {
                return IPersistable::write(self, writer).into_result();
            }
            // SAFETY: PreviousBox supplies only tables for this exclusive storage.
            let replacement = unsafe { __ComBoxedInner::into_exclusive::<IUnknown>(PreviousBox) };
            let mut writer = ObjectWriter::new(writer);
            writer.write_record(1)?;
            writer.write_field("child", &replacement)
        }
    }

    #[test]
    fn emission_rejects_a_substituted_inline_box_with_a_stale_signature() {
        let runtime = crate::initialize_runtime();
        let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
        registry.register_arc::<ManualWriter<BoxSubstitution, false>>().unwrap();
        registry.register_box::<BoxWithFacet>().unwrap();
        assert_eq!(PreviousBox::com_typeid(), BoxWithFacet::com_typeid());
        for factory in [neocogi_com_serialization::ncb::factory(), neocogi_com_serialization::json::factory()] {
            let format = Format::new(factory, Limits::default());
            let root = ComArc::<IUnknown>::new(ManualWriter::<_, false>(BoxSubstitution {
                child: ComBox::new(BoxWithFacet {}),
                emitted: Cell::new(false),
            }));
            assert_eq!(save_arc(&format, &registry, &root, GraphLimits::default()), Err(neocogi_com::NC_E_ABI_VERSION));
        }
    }

    /// Reads the empty body, or intentionally leaves a sticky error in the reader.
    unsafe fn read_body(source: ComRaw<IObjectReaderAbi>) -> Result<(), NcStatus> {
        // SAFETY: The native host supplies a live exact scoped reader.
        let mut reader = unsafe { ComMut::try_from_raw(source) }?;
        if !matches!(READ_MODE.get(), ReadMode::MissingFacet) {
            // Retain the failure in the reader and deliberately continue as a
            // native callback that reports success despite that refusal.
            let refusal = reader.fail(NC_E_CLOSED, text("fixture refusal"));
            if refusal != ComResult::Err(NC_E_CLOSED) {
                return Err(NC_E_INVALID_ARG);
            }
            Ok(())
        } else {
            ObjectReader::new(reader).read_record(0)
        }
    }

    /// Transfers a genuine shared credit from one of the two class catalogs.
    unsafe extern "C" fn read_arc_fixture(source: ComRaw<IObjectReaderAbi>, out: *mut NcRawSharedOwner<IUnknown>) -> NcStatus {
        let owner = unsafe { read_body(source) }.and_then(|()| match READ_MODE.get() {
            ReadMode::MissingFacet | ReadMode::FailedBodyWithMissingFacet => ComArc::<IUnknown>::try_new(ArcWithoutFacet {}),
            ReadMode::FailedBodyWithMatchingClass => ComArc::<IUnknown>::try_new(ArcWithFacet {}),
        });
        match owner {
            Ok(owner) => {
                // SAFETY: The native host supplies writable storage for the declared shared owner.
                unsafe { out.write(owner.into_raw()) };
                NC_OK
            }
            Err(status) => status,
        }
    }

    /// Transfers a genuine boxed owner from one of the two class catalogs.
    unsafe extern "C" fn read_box_fixture(source: ComRaw<IObjectReaderAbi>, out: *mut ComRaw<IUnknown>) -> NcStatus {
        let owner = unsafe { read_body(source) }.and_then(|()| match READ_MODE.get() {
            ReadMode::MissingFacet | ReadMode::FailedBodyWithMissingFacet => ComBox::<IUnknown>::try_new(BoxWithoutFacet {}),
            ReadMode::FailedBodyWithMatchingClass => ComBox::<IUnknown>::try_new(BoxWithFacet {}),
        });
        match owner {
            Ok(owner) => {
                // SAFETY: The native host supplies writable storage for the declared unique owner.
                unsafe { out.write(owner.into_raw()) };
                NC_OK
            }
            Err(status) => status,
        }
    }

    /// Both assignments target the last and only definition.
    #[com_object(persist = "proof.SelfLinks")]
    struct SelfLinks {
        first: WeakSlot<IUnknown>,
        last: WeakSlot<IUnknown>,
    }

    thread_local! {
        /// Test-local outcome of the final assignment and its balanced retain probe.
        static REFUSE_LAST: Cell<bool> = const { Cell::new(false) };
        static REMAINING: Cell<u32> = const { Cell::new(0) };
        /// Number of bound fields at destruction, including on private rollback.
        static DROPPED_LINKS: Cell<Option<usize>> = const { Cell::new(None) };
    }

    impl Drop for SelfLinks {
        fn drop(&mut self) {
            DROPPED_LINKS.set(Some(usize::from(self.first.get().is_some()) + usize::from(self.last.get().is_some())));
        }
    }

    /// Shares the final field with its constructor until weak binding finishes.
    #[com_object(IWeakAssignment)]
    struct LastAssignment {
        slot: WeakSlot<IUnknown>,
    }

    impl IWeakAssignment for LastAssignment {
        fn assign(&self, target: SharedBorrow<'_, IUnknown>) -> ComResult<(), NcStatus> {
            ComResult::from_fn(|| {
                let probe = target.try_retain()?;
                // SAFETY: Release only the independent credit just acquired.
                REMAINING.set(unsafe { neocogi_com_sdk::testing::release_shared(probe.into_raw()) });
                if REFUSE_LAST.get() {
                    return Err(NC_E_CLOSED);
                }
                self.slot.set_once(target.try_downgrade()?)
            })
        }
    }

    /// Installs an observable final assignment using the native reader contract.
    unsafe extern "C" fn read_self_links(source: ComRaw<IObjectReaderAbi>, out: *mut NcRawSharedOwner<IUnknown>) -> NcStatus {
        let read = || -> Result<ComArc<IUnknown>, NcStatus> {
            // SAFETY: The host supplies an exclusive reader for this constructor call.
            let mut reader = unsafe { ComMut::try_from_raw(source) }?;
            let first = {
                let mut fields = ObjectReader::new(reader.as_com_mut());
                fields.read_record(2)?;
                fields.read_field("first")?
            };
            if !reader.field(text("last")).into_result()? {
                return Err(NC_E_INVALID_ARG);
            }
            let last = WeakSlot::try_new(None)?;
            let assignment = ComArc::<IWeakAssignmentAbi>::try_new(LastAssignment { slot: last.try_clone()? })?;
            reader.enter_value().into_result()?;
            reader.read_weak_into(SharedBorrow::from_arc(&assignment)).into_result()?;
            reader.leave_value().into_result()?;
            ComArc::try_new(SelfLinks { first, last })
        };
        match read() {
            Ok(owner) => {
                // SAFETY: The host provides one writable result for the transferred owner.
                unsafe { out.write(owner.into_raw()) };
                NC_OK
            }
            Err(status) => status,
        }
    }

    /// An isolated shared root has only its definition credit through the final
    /// assignment. Publication waits for success, including for self-references.
    #[test]
    fn shared_root_moves_only_after_the_final_weak_assignment() {
        let runtime = crate::initialize_runtime();
        let mut source = ObjectFactoryRegistry::new(&runtime).unwrap();
        source.register_arc::<SelfLinks>().unwrap();
        let first = WeakSlot::try_new(None).unwrap();
        let owner = ComArc::<IUnknown>::new(SelfLinks {
            first: first.try_clone().unwrap(),
            last: first.try_clone().unwrap(),
        });
        first.set_once(owner.try_downgrade().unwrap()).unwrap();
        // SAFETY: The linked service table and its callbacks have process lifetime.
        let api = unsafe { &*crate::initialize_process().persistence };
        let mut context = NativeContext(api, ptr::null_mut());
        let entry = NcArcReadEntry {
            type_info: __ComSharedInner::<SelfLinks>::type_info(),
            saved_alias: NcGuid::nil(),
            input_schema: ptr::null(),
            input_schema_len: 0,
            read: Some(read_self_links),
        };
        // SAFETY: The context receives the exact reader for this permanent class.
        unsafe {
            assert_eq!((api.create_context)(&mut context.1), NC_OK);
            assert_eq!((api.register_arc)(context.1, &entry), NC_OK);
        }
        let limits = NcPersistenceLimits::for_graph(Limits::default(), GraphLimits::default());
        for factory in [neocogi_com_serialization::ncb::factory(), neocogi_com_serialization::json::factory()] {
            let format = Format::new(factory.try_clone().unwrap(), Limits::default());
            let bytes = save_arc(&format, &source, &owner, GraphLimits::default()).unwrap();
            for refuse in [false, true] {
                REFUSE_LAST.set(refuse);
                REMAINING.set(0);
                DROPPED_LINKS.set(None);
                let mut out = NcRawSharedOwner { view: owner.as_raw() };
                // SAFETY: All inputs live through restore. The sentinel is a borrowed
                // copy of a different live object and transfers no credit to the host.
                let status = unsafe {
                    (api.restore_arc)(
                        context.1,
                        factory.as_raw_shared_borrow(),
                        NcRawSharedBorrow { view: ComRaw::null() },
                        bytes.as_ptr(),
                        bytes.len(),
                        limits,
                        &mut out,
                    )
                };
                if refuse {
                    assert_eq!(status, NC_E_CLOSED);
                    assert_eq!(out.view, owner.as_raw());
                    assert_eq!(DROPPED_LINKS.get(), Some(1));
                } else {
                    assert_eq!(status, NC_OK);
                    // SAFETY: Success transferred one root constructed by read_self_links.
                    let restored = unsafe { neocogi_com_sdk::testing::try_shared_from_raw(out) }.unwrap();
                    assert_eq!(DROPPED_LINKS.get(), None);
                    // SAFETY: The exact restored allocation stays live through both reads.
                    let links = unsafe { SelfLinks::borrow_abi_ref(ptr::NonNull::new(restored.as_raw().object).unwrap()) }.unwrap();
                    for slot in [&links.first, &links.last] {
                        assert_eq!(slot.get().unwrap().upgrade().unwrap().unwrap().as_raw(), restored.as_raw());
                    }
                    drop(restored);
                    assert_eq!(DROPPED_LINKS.get(), Some(2));
                }
                assert_eq!(REMAINING.get(), 1);
            }
        }
    }

    #[test]
    fn declined_native_catalogs_and_sticky_reader_failures_drop_the_transferred_owner() {
        let runtime = crate::initialize_runtime();
        let mut source = ObjectFactoryRegistry::new(&runtime).unwrap();
        source.register_arc::<ArcWithFacet>().unwrap();
        source.register_box::<BoxWithFacet>().unwrap();
        let arc = ComArc::<IUnknown>::new(ArcWithFacet {});
        let boxed = ComBox::<IUnknown>::new(BoxWithFacet {});
        assert_eq!(arc.com_typeid(), ArcWithoutFacet::com_typeid());
        assert_eq!(boxed.com_typeid(), BoxWithoutFacet::com_typeid());

        // SAFETY: This host owns the complete service table for process life.
        let api = unsafe { &*crate::initialize_process().persistence };
        let mut context = NativeContext(api, ptr::null_mut());
        assert_eq!(unsafe { (api.create_context)(&mut context.1) }, NC_OK);
        // SAFETY: These callbacks and descriptors are linked for the context's lifetime.
        unsafe {
            assert_eq!(
                (api.register_arc)(
                    context.1,
                    &neocogi_com_sdk::persistence::NcArcReadEntry {
                        type_info: __ComSharedInner::<ArcWithFacet>::type_info(),
                        saved_alias: NcGuid::nil(),
                        input_schema: ptr::null(),
                        input_schema_len: 0,
                        read: Some(read_arc_fixture),
                    }
                ),
                NC_OK
            );
            assert_eq!(
                (api.register_box)(
                    context.1,
                    &neocogi_com_sdk::persistence::NcBoxReadEntry {
                        type_info: __ComBoxedInner::<BoxWithFacet>::type_info(),
                        saved_alias: NcGuid::nil(),
                        input_schema: ptr::null(),
                        input_schema_len: 0,
                        read: Some(read_box_fixture),
                    }
                ),
                NC_OK
            );
        }
        let graph = GraphLimits::default();
        let codec = Limits::default();
        let limits = NcPersistenceLimits::for_graph(codec, graph);
        let absent = NcRawSharedBorrow { view: ComRaw::null() };
        for factory in [neocogi_com_serialization::ncb::factory(), neocogi_com_serialization::json::factory()] {
            let format = Format::new(factory.try_clone().unwrap(), codec);
            let arc_bytes = save_arc(&format, &source, &arc, graph).unwrap();
            let box_bytes = save_box(&format, &source, &boxed, graph).unwrap();
            for (mode, expected) in [
                (ReadMode::MissingFacet, NC_E_NOINTERFACE),
                (ReadMode::FailedBodyWithMissingFacet, NC_E_CLOSED),
                (ReadMode::FailedBodyWithMatchingClass, NC_E_CLOSED),
            ] {
                READ_MODE.set(mode);
                VALUE_DROPS.set(0);
                let mut arc_out = NcRawSharedOwner { view: arc.as_raw() };
                let mut box_out = boxed.as_raw();
                // SAFETY: All inputs are live for the synchronous calls. The
                // prefilled records are sentinels, with no ownership transferred in them.
                unsafe {
                    assert_eq!(
                        (api.restore_arc)(
                            context.1,
                            factory.as_raw_shared_borrow(),
                            absent,
                            arc_bytes.as_ptr(),
                            arc_bytes.len(),
                            limits,
                            &mut arc_out
                        ),
                        expected
                    );
                }
                assert_eq!(arc_out.view, arc.as_raw());
                assert_eq!(VALUE_DROPS.get(), 1);
                // SAFETY: The same live context and format now restore the boxed document.
                unsafe {
                    assert_eq!(
                        (api.restore_box)(
                            context.1,
                            factory.as_raw_shared_borrow(),
                            absent,
                            box_bytes.as_ptr(),
                            box_bytes.len(),
                            limits,
                            &mut box_out
                        ),
                        expected
                    );
                }
                assert_eq!(box_out, boxed.as_raw());
                assert_eq!(VALUE_DROPS.get(), 2);
            }
        }
    }
}
