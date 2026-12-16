//! A valid graph exercises real constructors. Even the last malformed field
//! must fail validation before the first application constructor runs.

use neocogi_com_sdk::{
    ComArc, ComBox, IUnknown, NC_E_INVALID_ARG, NC_E_NOINTERFACE, NC_E_OUT_OF_RANGE, NcGuid, NcStatus, Persisted, SharedBorrow, com_object,
    guid_from_qualified_name, ComRaw, NcRawSharedOwner, NC_GUID_NIL, __ComBoxedInner, __ComSharedInner,
    persistence::{
        GraphLimits, IWeakAssignment, IWeakAssignmentAbi, IWeakAssignmentVtblFor, ObjectFactoryRegistry, IObjectReaderAbi, NcArcReadEntry, NcBoxReadEntry,
        NcPersistenceConstructors, read_arc_for, read_box_for, WeakSlot, restore_arc, restore_box, save_arc,
    },
    serialization::{Format, Limits},
};
use neocogi_com_serialization::{json, ncb};
use serde_json::{Value, json};
use std::cell::Cell;

thread_local! {
    /// Count entry before the first read so failed constructors are visible too.
    static READS: Cell<usize> = const { Cell::new(0) };
}

/// Two pairs of identical field shapes differ only in their advertised interfaces.
#[com_object(IWeakAssignment, persist = "validate.Target")]
struct Target {
    label: String,
}

#[com_object(persist = "validate.Other")]
struct Other {
    label: String,
}

#[com_object(IWeakAssignment, ownership = exclusive, persist = "validate.Inline")]
struct Inline {
    label: String,
}

#[com_object(ownership = exclusive, persist = "validate.Spare")]
struct Spare {
    label: String,
}

// This existing Local interface distinguishes the target classes. The actual
// weak assignment is an independent capability owned by WeakSlot.
impl IWeakAssignment for Target {
    fn assign(&self, _: SharedBorrow<'_, IUnknown>) -> neocogi_com_sdk::ComResult<(), NcStatus> {
        panic!("an interface check must not call the target")
    }
}

impl IWeakAssignment for Inline {
    fn assign(&self, _: SharedBorrow<'_, IUnknown>) -> neocogi_com_sdk::ComResult<(), NcStatus> {
        panic!("an interface check must not call the box")
    }
}

/// Different payload shapes exercise the cursor within a counted sequence.
#[derive(Persisted)]
enum Item {
    Empty,
    Id(NcGuid),
    Pair(i64, f64),
    Named { status: NcStatus, outcome: Result<Option<u16>, bool> },
}

#[com_object(persist = "validate.Root")]
struct Root {
    target: ComArc<IWeakAssignmentAbi>,
    other: Option<ComArc<IUnknown>>,
    selected: WeakSlot<IWeakAssignmentAbi>,
    inline: ComBox<IWeakAssignmentAbi>,
    spare: ComBox<IUnknown>,
    items: Vec<Item>,
    tail: [u8; 2],
}

/// Count the native entry itself, including attempts that fail on the very
/// first field. A successful rebuild hook would miss those attempts.
macro_rules! counted_entry {
    ($ty:ty, $row:ident, $storage:ident, $read:ident, $owner:ty) => {{
        // SAFETY: the host supplies the reader and the writable result slot
        // corresponding to this registered class and ownership policy.
        unsafe extern "C" fn counted(source: ComRaw<IObjectReaderAbi>, out: *mut $owner) -> NcStatus {
            READS.set(READS.get() + 1);
            unsafe { $read::<$ty>(source, out) }
        }
        $row {
            type_info: $storage::<$ty>::type_info(),
            saved_alias: NC_GUID_NIL,
            input_schema: core::ptr::null(),
            input_schema_len: 0,
            read: Some(counted),
        }
    }};
}

/// The four strings total six UTF-8 bytes. No individual string reaches five.
const TEXT_BYTES: usize = "é".len() + "x".len() + "中".len();

/// Returns an independent graph and a registry for the current test thread.
fn fixture() -> (ObjectFactoryRegistry, ComArc<IUnknown>) {
    let runtime = neocogi_com_host::initialize_runtime();
    let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
    let arcs = [
        counted_entry!(Target, NcArcReadEntry, __ComSharedInner, read_arc_for, NcRawSharedOwner<IUnknown>),
        counted_entry!(Other, NcArcReadEntry, __ComSharedInner, read_arc_for, NcRawSharedOwner<IUnknown>),
        counted_entry!(Root, NcArcReadEntry, __ComSharedInner, read_arc_for, NcRawSharedOwner<IUnknown>),
    ];
    let boxes = [
        counted_entry!(Inline, NcBoxReadEntry, __ComBoxedInner, read_box_for, ComRaw<IUnknown>),
        counted_entry!(Spare, NcBoxReadEntry, __ComBoxedInner, read_box_for, ComRaw<IUnknown>),
    ];
    let provider = NcPersistenceConstructors {
        size: size_of::<NcPersistenceConstructors>(),
        plugin_id: guid_from_qualified_name("validate.Provider"),
        arcs: arcs.as_ptr(),
        arc_count: arcs.len(),
        boxes: boxes.as_ptr(),
        box_count: boxes.len(),
    };
    // SAFETY: import copies the rows. All callbacks and class tables are static.
    unsafe { registry.import_static(&provider) }.unwrap();
    let target = ComArc::<IWeakAssignmentAbi>::new(Target { label: "é".into() });
    let root = Root {
        selected: WeakSlot::try_new(Some(target.try_downgrade().unwrap())).unwrap(),
        target,
        other: Some(ComArc::new(Other { label: "x".into() })),
        inline: ComBox::new(Inline { label: "中".into() }),
        spare: ComBox::new(Spare { label: String::new() }),
        items: vec![
            Item::Empty,
            Item::Id(guid_from_qualified_name("validate.Example")),
            Item::Pair(-12, 2.5),
            Item::Named {
                status: NC_E_INVALID_ARG,
                outcome: Ok(Some(41)),
            },
            Item::Named {
                status: NC_E_OUT_OF_RANGE,
                outcome: Ok(None),
            },
            Item::Named {
                status: NC_E_NOINTERFACE,
                outcome: Err(false),
            },
        ],
        tail: [7, 9],
    };
    (registry, ComArc::new(root))
}

/// Failed validation must leave no opportunity even for a reader side effect.
fn rejected(format: &Format, registry: &ObjectFactoryRegistry, bytes: &[u8], limits: GraphLimits) -> NcStatus {
    READS.set(0);
    let status = restore_arc::<IUnknown>(format, registry, bytes, limits).unwrap_err();
    assert_eq!(READS.get(), 0, "constructor ran before validation returned {status:?}");
    status
}

#[test]
fn mixed_values_round_trip_at_the_exact_decoded_text_limit() {
    let (registry, root) = fixture();
    let exact = GraphLimits {
        decoded_text_bytes: TEXT_BYTES,
        ..GraphLimits::default()
    };
    let short = GraphLimits {
        decoded_text_bytes: TEXT_BYTES - 1,
        ..exact
    };
    for factory in [ncb::factory(), json::factory(), json::graph_factory()] {
        let format = Format::new(factory, Limits::default());
        let bytes = save_arc(&format, &registry, &root, exact).unwrap();
        assert_eq!(save_arc(&format, &registry, &root, short), Err(NC_E_OUT_OF_RANGE));
        assert_eq!(rejected(&format, &registry, &bytes, short), NC_E_OUT_OF_RANGE);
        let restored = restore_arc::<IUnknown>(&format, &registry, &bytes, exact).unwrap();
        assert_eq!(READS.get(), 5);
        // Saving the rebuilt graph also requires a bound, live weak slot.
        assert_eq!(save_arc(&format, &registry, &restored, exact).unwrap(), bytes);
    }
}

#[test]
fn trailing_bytes_and_wrong_root_policy_fail_before_construction() {
    let (registry, root) = fixture();
    let limits = GraphLimits::default();
    let format = Format::new(ncb::factory(), Limits::default());
    let mut bytes = save_arc(&format, &registry, &root, limits).unwrap();
    READS.set(0);
    assert!(restore_box::<IUnknown>(&format, &registry, &bytes, limits).is_err());
    assert_eq!(READS.get(), 0);
    // All values are valid. Only the source's finish operation can reject this.
    bytes.push(0);
    rejected(&format, &registry, &bytes, limits);
}

/// Re-encoding with serde_json can reorder record members. Establish that
/// this transformation alone preserves the graph before mutating its values.
fn json_document(format: &Format, registry: &ObjectFactoryRegistry, root: &ComArc<IUnknown>) -> Value {
    let limits = GraphLimits::default();
    let bytes = save_arc(format, registry, root, limits).unwrap();
    let document: Value = serde_json::from_slice(&bytes).unwrap();
    let rebuilt = restore_arc::<IUnknown>(format, registry, &serde_json::to_vec(&document).unwrap(), limits).unwrap();
    assert_eq!(save_arc(format, registry, &rebuilt, limits).unwrap(), bytes);
    document
}

#[test]
fn invalid_graphs_never_construct_their_valid_prefix() {
    let (registry, root) = fixture();
    let limits = GraphLimits::default();
    let format = Format::new(json::factory(), Limits::default());
    let document = json_document(&format, &registry, &root);
    // The two child definitions occur in field order followed by Root.
    let target = &document[1][0];
    let other = &document[1][1];
    let parent = &document[1][2];
    assert_eq!(target["fields"]["label"], "é");
    assert_eq!(other["fields"]["label"], "x");
    assert_eq!(parent["id"], document[2]["$value"]);
    let reject = |doc: &Value| rejected(&format, &registry, &serde_json::to_vec(doc).unwrap(), limits);

    // Disconnect Other while retaining its definition. Removing the definition
    // as well leaves only an unused registered row in the file table.
    let mut bad = document.clone();
    bad[1][2]["fields"]["other"] = json!({"$case": "None"});
    assert_eq!(reject(&bad), NC_E_INVALID_ARG);
    bad[1].as_array_mut().unwrap().remove(1);
    assert_eq!(reject(&bad), NC_E_INVALID_ARG);

    let mut bad = document.clone();
    bad[1][2]["fields"]["selected"]["$value"] = serde_json::to_value([255_u8; 16]).unwrap();
    assert_eq!(reject(&bad), NC_E_INVALID_ARG);

    let mut bad = document.clone();
    bad[1][2]["fields"]["target"]["$value"] = parent["id"].clone();
    assert_eq!(reject(&bad), NC_E_INVALID_ARG);

    let mut bad = document.clone();
    bad[1][2]["fields"]["inline"]["$value"]["type_index"] = target["type_index"].clone();
    assert_eq!(reject(&bad), NC_E_INVALID_ARG);

    let mut bad = document.clone();
    bad[1][2]["id"] = target["id"].clone();
    assert_eq!(reject(&bad), NC_E_INVALID_ARG);

    let mut bad = document.clone();
    bad[1][2]["fields"]["tail"] = json!([7]);
    reject(&bad);
    let mut bad = document.clone();
    bad[1][2]["fields"]["items"][5]["$value"]["outcome"]["$case"] = json!("Missing");
    reject(&bad);
}

#[test]
fn signed_target_interfaces_are_checked_before_constructing_any_owner() {
    let (registry, root) = fixture();
    let limits = GraphLimits::default();
    let format = Format::new(json::factory(), Limits::default());
    let document = json_document(&format, &registry, &root);
    let reject = |doc: &Value| {
        let status = rejected(&format, &registry, &serde_json::to_vec(doc).unwrap(), limits);
        assert_eq!(status, NC_E_NOINTERFACE);
    };

    // Exchange targets so every definition is still reachable and every
    // registered class still appears. Only the required interface is wrong.
    let mut bad = document.clone();
    bad[1][2]["fields"]["target"]["$value"] = document[1][1]["id"].clone();
    bad[1][2]["fields"]["other"]["$value"]["$value"] = document[1][0]["id"].clone();
    reject(&bad);

    let mut bad = document.clone();
    bad[1][2]["fields"]["selected"]["$value"] = document[1][1]["id"].clone();
    reject(&bad);

    let mut bad = document.clone();
    let fields = &document[1][2]["fields"];
    bad[1][2]["fields"]["inline"] = fields["spare"].clone();
    bad[1][2]["fields"]["spare"] = fields["inline"].clone();
    reject(&bad);
}
