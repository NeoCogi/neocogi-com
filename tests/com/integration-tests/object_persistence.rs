//! Ordinary object persistence regressions own one embedded runtime.

// Only this final root retains the implementation; shared qualification imports it.
extern crate neocogi_com_host as _;
include!("support/object_persistence_cases.rs");

#[path = "support/allocation_probe.rs"]
mod allocation_probe;

// Private restore allocation shapes are checked in the defining modules.
type RestoreNode = neocogi_com_sdk::persistence::RestoreNode;
type RestoreRecord = (usize, RestoreNode);
type DecodeParent = (RestoreNode, Option<usize>, u32);
type BuildParent = (&'static RestoreNode, u32, Vec<ComArc<IUnknown>>);

fn initial_vec_layout<T>() -> std::alloc::Layout {
    let mut values = Vec::<std::mem::MaybeUninit<T>>::new();
    values.try_reserve(1).unwrap();
    std::alloc::Layout::array::<T>(values.capacity()).unwrap()
}

/// Refusing host storage must return a status without allocating diagnostics.
#[test]
fn save_reservations_fail_cleanly_and_allow_retry() {
    use std::alloc::Layout;
    use std::mem::MaybeUninit;
    use neocogi_com_sdk::NC_E_OUT_OF_MEMORY;

    let runtime = crate::host_runtime();
    let (registry, _) = registry();
    // Match a single-frame Vec growth layout without assuming std's capacities.
    // A frame has one typed owner followed by two u32 counters.
    type Frame = (ComArc<IPersistableAbi>, u32, u32);
    let mut probe_stack = Vec::<MaybeUninit<Frame>>::new();
    probe_stack.try_reserve(1).unwrap();
    let initial = probe_stack.capacity();
    probe_stack.resize_with(initial, MaybeUninit::uninit);
    probe_stack.try_reserve(1).unwrap();
    let later = probe_stack.capacity();
    let mut tree = record(&"x".repeat(111), vec![]);
    for _ in 0..initial {
        tree = record("parent", vec![tree]);
    }
    let expected = binary::to_vec(&tree).unwrap();
    let root = registry.restore_object_tree(&expected).unwrap();

    for layout in [
        Layout::array::<Frame>(initial).unwrap(),
        Layout::array::<Frame>(later).unwrap(),
        Layout::array::<u8>(expected.len()).unwrap(),
    ] {
        let probe = allocation_probe::Probe::matching(layout, Some(1));
        let result = save_object_tree(&runtime, &root);
        let report = probe.finish();
        assert_eq!(report.denied, 1, "{layout:?}");
        assert_eq!(result, Err(NC_E_OUT_OF_MEMORY), "{layout:?}");
    }
    assert_eq!(save_object_tree(&runtime, &root).unwrap(), expected);
}

/// Pending siblings count before their storage or any recipe callback.
#[test]
fn restore_checks_declared_child_slots_before_descending() {
    let first = record("first", vec![record("left", vec![]), record("right", vec![])]);
    let sibling = record("sibling", vec![]);
    let root = record("root", vec![first, sibling]);
    let bytes = binary::to_vec(&root).unwrap();
    let (registry, counts) = registry();
    // NCB has no close framing. Omit the two grandchildren and the pending
    // sibling, leaving the first child's admitted length as the final count.
    let header_size = binary::to_vec(&()).unwrap().len();
    let wire_len = |value: &SavedObject| binary::to_vec(value).unwrap().len() - header_size;
    let unread_bytes = root.children[0].children.iter().map(wire_len).sum::<usize>() + wire_len(&root.children[1]);
    let prefix = &bytes[..bytes.len() - unread_bytes];
    assert!(prefix.ends_with(&2u32.to_le_bytes()));

    let exact = Limits {
        objects: 5,
        depth: 3,
        ..Limits::default()
    };
    for limits in [Limits { objects: 4, ..exact }, Limits { depth: 2, ..exact }] {
        let probe = allocation_probe::Probe::matching(initial_vec_layout::<RestoreRecord>(), None);
        let outcome = registry.restore_object_tree_with_limits(prefix, limits);
        let report = probe.finish();
        assert_eq!(outcome.err(), Some(NC_E_OUT_OF_RANGE));
        assert_eq!(report.attempts, 0, "no completed child should request storage");
    }
    assert_eq!(registry.restore_object_tree_with_limits(prefix, exact).err(), Some(NC_E_INVALID_ARG));
    for limits in [Limits { objects: 0, ..exact }, Limits { depth: 0, ..exact }] {
        assert_eq!(registry.restore_object_tree_with_limits(&bytes, limits).err(), Some(NC_E_OUT_OF_RANGE));
        assert_eq!(registry.restore_object_tree_with_limits(b"NCB", limits).err(), Some(NC_E_INVALID_ARG));
    }
    assert_eq!(counts.validated.load(Ordering::Relaxed), 0);
    assert_eq!(counts.created.load(Ordering::Relaxed), 0);

    let restored = registry.restore_object_tree_with_limits(&bytes, exact).unwrap();
    assert_eq!(save_object_tree(&crate::host_runtime(), &restored).unwrap(), bytes);
    assert_eq!(counts.created.load(Ordering::Relaxed), 5);
    // SAFETY: The selected linked host publishes process-lived service tables.
    let api = unsafe { neocogi_com_host::initialize_process().persistence.as_ref() }.unwrap();
    let mut context = core::ptr::null_mut();
    // SAFETY: The writable local slot receives one thread-local context.
    assert_eq!(unsafe { (api.create_context)(&mut context) }, neocogi_com_sdk::NC_OK);
    let sentinel = restored.as_raw();
    let mut out = sentinel;
    // SAFETY: The context is live on its creating thread, the prefix is readable,
    // and the output can be written without touching the borrowed sentinel owner.
    let status = unsafe {
        (api.restore_object_tree)(
            context,
            prefix.as_ptr(),
            prefix.len(),
            Limits { objects: 4, ..exact }.into(),
            core::ptr::from_mut(&mut out).cast(),
        )
    };
    // SAFETY: This test still owns the created context and no call is active.
    unsafe { (api.destroy_context)(context) };
    assert_eq!(status, NC_E_OUT_OF_RANGE);
    assert_eq!(out, sentinel);
    drop(restored);
    assert_eq!(counts.live.load(Ordering::Relaxed), 0);
}

/// Binary admission can reject the same count before the object policy sees it.
#[test]
fn restore_preserves_binary_count_rejection() {
    let mut bytes = binary::to_vec(&SavedObject {
        type_id: KIND.to_uuid_bytes(),
        schema_version: 1,
        state: vec![],
        children: vec![],
    })
    .unwrap();
    let count_start = bytes.len() - 4;
    bytes[count_start..].copy_from_slice(&17u32.to_le_bytes());
    let (registry, counts) = registry();
    let mut limits = Limits { objects: 1, ..Limits::default() };
    assert_eq!(registry.restore_object_tree_with_limits(&bytes, limits).err(), Some(NC_E_OUT_OF_RANGE));
    limits.binary.elements = 16;
    assert_eq!(registry.restore_object_tree_with_limits(&bytes, limits).err(), Some(NC_E_INVALID_ARG));
    assert_eq!(counts.validated.load(Ordering::Relaxed), 0);
}

/// Every host-owned restore allocation can fail without publishing a partial root.
#[test]
fn restore_allocations_fail_cleanly_and_allow_same_context_retry() {
    use std::alloc::Layout;
    use neocogi_com_sdk::{ComRaw, NC_E_OUT_OF_MEMORY, NC_OK};

    let runtime = crate::host_runtime();
    // Measure the actual Vec growth request used for collected child owners.
    let mut capacity = Vec::<std::mem::MaybeUninit<ComArc<IUnknown>>>::new();
    capacity.try_reserve(1).unwrap();
    let first_capacity = capacity.capacity();
    capacity.resize_with(first_capacity, std::mem::MaybeUninit::uninit);
    capacity.try_reserve(1).unwrap();
    let next_capacity = capacity.capacity();
    let siblings = first_capacity + 1;
    assert!(siblings <= 8, "fixture recipe admits up to eight children");

    let small = record(&"s".repeat(733), vec![]);
    let large = record(&"l".repeat(6001), vec![]);
    let parent = record("parent", (0..siblings).map(|_| record("leaf", vec![])).collect());
    let nested = record("outer", vec![record("middle", vec![record("leaf", vec![])])]);
    // The host unit test checks the actual payload's layout against this
    // transparent vector mirror inside the same shared storage type.
    let list_layout = Layout::new::<neocogi_com_sdk::__ComSharedInner<Vec<ComArc<IUnknown>>>>();
    let list_ordinal = |node: &SavedObject, built| {
        let counts = Arc::new(Counts {
            stop_after_children: Some(built),
            ..Counts::default()
        });
        let factory = ComArc::new(Factory { counts: counts.clone() });
        let mut registry = FactoryRegistry::new(&runtime).unwrap();
        registry.register(KIND, factory).unwrap();
        let bytes = binary::to_vec(node).unwrap();

        // Many shared payloads now use the same allocation layout. Stop at
        // the target parent recipe before its work so the list is the last
        // matching request. The denial pass uses the normal recipe.
        let probe = allocation_probe::Probe::matching(list_layout, None);
        let result = registry.restore_object_tree(&bytes);
        let report = probe.finish();
        assert_eq!(result.err(), Some(NC_E_INVALID_ARG));
        assert_eq!(counts.created.load(Ordering::Relaxed), built);
        assert_eq!(counts.live.load(Ordering::Relaxed), 0);
        assert!(report.attempts > 0);
        report.attempts
    };
    let parent_list = list_ordinal(&parent, siblings);
    let nested_list = list_ordinal(&nested, 2);
    for (record, layout, ordinal, expected_created, expected_status) in [
        (&small, Layout::array::<u8>(small.state.len()).unwrap(), 1, 0, NC_E_OUT_OF_MEMORY),
        (&large, Layout::array::<u8>(4096).unwrap(), 1, 0, NC_E_OUT_OF_MEMORY),
        (&large, Layout::array::<u8>(8192).unwrap(), 1, 0, NC_E_OUT_OF_MEMORY),
        (&parent, initial_vec_layout::<DecodeParent>(), 1, 0, NC_E_OUT_OF_MEMORY),
        (&parent, initial_vec_layout::<RestoreRecord>(), 1, 0, NC_E_OUT_OF_MEMORY),
        (&parent, initial_vec_layout::<BuildParent>(), 1, 0, NC_E_OUT_OF_MEMORY),
        (
            &parent,
            Layout::array::<ComArc<IUnknown>>(next_capacity).unwrap(),
            1,
            siblings,
            NC_E_OUT_OF_MEMORY,
        ),
        (&parent, list_layout, parent_list, siblings, NC_E_OUT_OF_MEMORY),
        (&nested, list_layout, nested_list, 2, NC_E_OUT_OF_MEMORY),
        // The format's own input copy refusal keeps its codec-error translation.
        (
            &small,
            Layout::array::<u8>(binary::to_vec(&small).unwrap().len()).unwrap(),
            1,
            0,
            NC_E_INVALID_ARG,
        ),
    ] {
        let bytes = binary::to_vec(record).unwrap();
        let counts = Arc::new(Counts::default());
        let factory = ::neocogi_com_sdk::ComArc::<IPersistenceFactoryAbi>::new(Factory { counts: counts.clone() });
        // SAFETY: The linked host owns a process-lived table.
        let api = unsafe { &*neocogi_com_host::initialize_process().persistence };
        let mut context = core::ptr::null_mut();
        // SAFETY: The local context slot accepts the new exclusive context owner.
        assert_eq!(unsafe { (api.create_context)(&mut context) }, NC_OK);
        // SAFETY: This exact factory is shared-borrowed for registration.
        assert_eq!(unsafe { (api.register_factory)(context, KIND, &factory) }, NC_OK);
        let sentinel = ComRaw::<IUnknown> {
            object: core::ptr::dangling_mut(),
            vtable: core::ptr::dangling(),
        };
        let mut rejected = sentinel;
        let probe = allocation_probe::Probe::matching(layout, Some(ordinal));
        // SAFETY: Context, input and exclusive output live for this synchronous call.
        let status = unsafe {
            (api.restore_object_tree)(
                context,
                bytes.as_ptr(),
                bytes.len(),
                Limits::default().into(),
                core::ptr::from_mut(&mut rejected).cast(),
            )
        };
        let report = probe.finish();
        assert_eq!(report.denied, 1, "{layout:?}, request {ordinal}");
        assert_eq!(status, expected_status, "{layout:?}, request {ordinal}");
        assert_eq!(rejected, sentinel);
        assert_eq!(counts.created.load(Ordering::Relaxed), expected_created, "{layout:?}, request {ordinal}");
        assert_eq!(counts.live.load(Ordering::Relaxed), 0);
        if layout == initial_vec_layout::<BuildParent>() {
            assert_eq!(counts.validated.load(Ordering::Relaxed), siblings + 1);
        } else if expected_created == 0 {
            assert_eq!(counts.validated.load(Ordering::Relaxed), 0);
        }
        // SAFETY: Retry uses the same live context after restoring allocation.
        let mut out = core::mem::MaybeUninit::uninit();
        assert_eq!(
            unsafe { (api.restore_object_tree)(context, bytes.as_ptr(), bytes.len(), Limits::default().into(), out.as_mut_ptr()) },
            NC_OK
        );
        // SAFETY: Successful restoration transfers exactly this root owner.
        let root = unsafe { out.assume_init() };
        assert_eq!(save_object_tree(&runtime, &root).unwrap(), bytes);
        drop(root);
        assert_eq!(counts.live.load(Ordering::Relaxed), 0);
        // SAFETY: Return the unique context after all calls have completed.
        unsafe { (api.destroy_context)(context) };
    }
}
