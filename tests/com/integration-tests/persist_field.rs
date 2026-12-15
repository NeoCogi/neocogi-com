//! Exercises generated field operations through real graph writers and readers.

use neocogi_com_sdk::{
    ComArc, ComObject, IUnknown, NC_E_INVALID_ARG, NcStatus, Persisted, com_object,
    persistence::{GraphLimits, ObjectFactoryRegistry, restore_arc, save_arc},
    serialization::{Format, Limits},
};
use core::{cell::Cell, ptr::NonNull};

#[derive(Default)]
struct Cache(u32);

#[derive(Persisted)]
#[com_persist(name = "tests.Department")]
struct Department {
    id: u32,
    children: Vec<Self>,
}

#[derive(Persisted)]
struct Empty;

#[derive(Persisted)]
struct Positions(#[com_persist(skip)] Cache, u16);

#[derive(Persisted)]
enum Row {
    Spacer,
    EmptyTuple(),
    EmptyRecord {},
    One(#[com_persist(skip)] Cache, Department),
    Pair(u8, bool),
    Named {
        r#type: String,
        #[com_persist(skip)]
        cache: Cache,
    },
}

#[com_object(after_deserialize = Self::rebuild)]
struct Panel {
    name: String,
    rows: Vec<Option<Row>>,
    empty: Empty,
    positions: Positions,
    #[com_persist(skip)]
    cache: Cache,
}

impl Panel {
    fn rebuild(&mut self) -> Result<(), NcStatus> {
        if self.name.is_empty() {
            return Err(NC_E_INVALID_ARG);
        }
        for row in self.rows.iter().flatten() {
            if let Row::One(cache, _) | Row::Named { cache, .. } = row {
                assert_eq!(cache.0, 0);
            }
        }
        assert_eq!(self.cache.0, 0);
        assert_eq!(self.positions.0.0, 0);
        self.cache.0 = self.rows.len() as u32;
        Ok(())
    }
}

#[test]
fn derived_fields_and_hooks_round_trip() {
    let runtime = neocogi_com_host::initialize_runtime();
    let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
    registry.register_arc::<Panel>().unwrap();
    let limits = GraphLimits::default();
    for factory in [neocogi_com_serialization::ncb::factory(), neocogi_com_serialization::json::factory()] {
        let format = Format::new(factory, Limits::default());
        let root = ComArc::<IUnknown>::new(Panel {
            name: "P".into(),
            rows: vec![
                None,
                Some(Row::Spacer),
                Some(Row::EmptyRecord {}),
                Some(Row::EmptyTuple()),
                Some(Row::One(
                    Cache(4),
                    Department {
                        id: 3,
                        children: vec![Department { id: 5, children: vec![] }],
                    },
                )),
                Some(Row::Pair(11, false)),
                Some(Row::Named { r#type: "input".into(), cache: Cache(3) }),
            ],
            positions: Positions(Cache(5), 8),
            empty: Empty,
            cache: Cache(1),
        });
        let saved = save_arc(&format, &registry, &root, limits).unwrap();
        let restored = restore_arc::<IUnknown>(&format, &registry, &saved, limits).unwrap();
        assert_eq!(save_arc(&format, &registry, &restored, limits).unwrap(), saved);
    }
}

#[derive(Persisted)]
struct A(Vec<B>);

#[derive(Persisted)]
struct B(Vec<A>);

#[com_object]
struct Unit;

#[com_object(ownership = exclusive, after_deserialize = Self::check_defaults)]
struct Item(
    Cell<u16>,
    #[com_persist(skip)]
    #[cfg_attr(all(), cfg(any()))]
    Missing,
    #[com_persist(skip)] Cache,
);

impl Item {
    fn check_defaults(&mut self) -> Result<(), NcStatus> {
        assert_eq!(self.1.0, 0);
        Ok(())
    }
}

#[derive(Persisted)]
enum Link {
    Weak(neocogi_com_sdk::persistence::WeakSlot<IUnknown>),
    Shared(ComArc<IUnknown>),
    Boxed(neocogi_com_sdk::ComBox<IUnknown>),
}

type Rows = Vec<Option<Link>>;

#[com_object]
struct Container(A, Rows);

#[test]
fn nested_links_and_mutual_recursion_use_the_original_graph() {
    use neocogi_com_sdk::{ComBox, persistence::WeakSlot};
    let runtime = neocogi_com_host::initialize_runtime();
    let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
    registry.register_arc::<Unit>().unwrap();
    registry.register_box::<Item>().unwrap();
    registry.register_arc::<Container>().unwrap();
    let shared = ComArc::<IUnknown>::new(Unit);
    let weak = WeakSlot::try_new(Some(shared.try_downgrade().unwrap())).unwrap();
    let links = vec![
        None,
        Some(Link::Weak(weak)),
        Some(Link::Boxed(ComBox::new(Item(Cell::new(4), Cache(7))))),
        Some(Link::Shared(shared.try_clone().unwrap())),
        Some(Link::Shared(shared)),
    ];
    let root = ComArc::<IUnknown>::new(Container(A(vec![B(vec![A(vec![])])]), links));
    let limits = GraphLimits::default();
    for factory in [neocogi_com_serialization::ncb::factory(), neocogi_com_serialization::json::factory()] {
        let format = Format::new(factory, Limits::default());
        let saved = save_arc(&format, &registry, &root, limits).unwrap();
        let restored = restore_arc::<IUnknown>(&format, &registry, &saved, limits).unwrap();
        // SAFETY: the registry constructs Container for this class and
        // the restored owner keeps its private allocation alive here.
        let value = unsafe { Container::borrow_abi_ref(NonNull::new(restored.as_raw().object).unwrap()) }.unwrap();
        let [
            None,
            Some(Link::Weak(weak)),
            Some(Link::Boxed(item)),
            Some(Link::Shared(a)),
            Some(Link::Shared(b)),
        ] = value.1.as_slice()
        else {
            panic!("restored variants differ from the original rows")
        };
        let upgraded = weak.get().unwrap().upgrade().unwrap().unwrap();
        assert_eq!(upgraded.as_raw().object, a.as_raw().object);
        assert_eq!(a.as_raw().object, b.as_raw().object);
        assert_ne!(item.as_raw().object, a.as_raw().object);
        // SAFETY: this registry has exactly one boxed class and its owner
        // remains borrowed through the containing record.
        let item = unsafe { Item::borrow_abi_ref(NonNull::new(item.as_raw().object).unwrap()) }.unwrap();
        assert_eq!(item.0.get(), 4);
        assert_eq!(item.1.0, 0);
        assert_eq!(save_arc(&format, &registry, &restored, limits).unwrap(), saved);
    }
}

#[test]
fn expired_weak_fields_cannot_create_an_object_definition() {
    let runtime = neocogi_com_host::initialize_runtime();
    let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
    registry.register_arc::<Container>().unwrap();
    let target = ComArc::<IUnknown>::new(Unit);
    let weak = neocogi_com_sdk::persistence::WeakSlot::try_new(Some(target.try_downgrade().unwrap())).unwrap();
    drop(target);
    let root = ComArc::<IUnknown>::new(Container(A(vec![]), vec![Some(Link::Weak(weak))]));
    let format = neocogi_com_serialization::ncb::format(Limits::default());
    assert_eq!(save_arc(&format, &registry, &root, GraphLimits::default()), Err(NC_E_INVALID_ARG));
}

#[test]
fn the_same_class_works_as_an_inline_recursive_value_and_as_a_shared_owner() {
    use neocogi_com_sdk::persistence::IPersistable;

    #[com_object(persist = "test.Branch")]
    struct Branch {
        id: u16,
        children: Vec<Self>,
    }
    #[com_object]
    struct Tree {
        inline: Branch,
        owner: Option<ComArc<IUnknown>>,
    }

    fn branch(id: u16) -> Branch {
        Branch { id, children: vec![] }
    }

    let runtime = neocogi_com_host::initialize_runtime();
    let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
    registry.register_arc::<Tree>().unwrap();
    for shared in [false, true] {
        if shared {
            registry.register_arc::<Branch>().unwrap();
        }
        let root = ComArc::<IUnknown>::new(Tree {
            inline: Branch { id: 1, children: vec![branch(2)] },
            owner: shared.then(|| ComArc::new(branch(3))),
        });
        let limits = GraphLimits {
            types: if shared { 2 } else { 1 },
            ..GraphLimits::default()
        };
        for factory in [neocogi_com_serialization::ncb::factory(), neocogi_com_serialization::json::factory()] {
            let format = Format::new(factory, Limits::default());
            let saved = save_arc(&format, &registry, &root, limits).unwrap();
            let restored = restore_arc::<IUnknown>(&format, &registry, &saved, limits).unwrap();
            // SAFETY: Tree is the registered root and the owner remains live for these reads.
            let tree = unsafe { Tree::borrow_abi_ref(NonNull::new(restored.as_raw().object).unwrap()) }.unwrap();
            assert_eq!(tree.inline.id, 1);
            assert_eq!(tree.inline.children[0].id, 2);
            assert_eq!(tree.owner.as_ref().map(ComArc::com_typeid), shared.then(Branch::com_typeid));
            assert_eq!(save_arc(&format, &registry, &restored, limits).unwrap(), saved);
        }
    }
}

// Equal immediate shapes must not hide inconsistent grandchild declarations.
#[derive(Persisted)]
#[com_persist(name = "test.Number")]
struct Small(u16);
#[derive(Persisted)]
#[com_persist(name = "test.Number")]
struct Large(u32);
#[derive(Persisted)]
#[com_persist(name = "test.Parent")]
struct First(Small);
#[derive(Persisted)]
#[com_persist(name = "test.Parent")]
struct Second(Large);

#[com_object(persist = "test.Conflict")]
struct Conflicting(First, Second);

#[test]
fn equal_parents_with_different_descendants_fail_on_save_and_restore() {
    let runtime = neocogi_com_host::initialize_runtime();
    let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
    registry.register_arc::<Conflicting>().unwrap();
    let format = neocogi_com_serialization::ncb::format(Limits::default());
    let root = ComArc::<IUnknown>::new(Conflicting(First(Small(3)), Second(Large(4))));
    assert_eq!(save_arc(&format, &registry, &root, GraphLimits::default()), Err(NC_E_INVALID_ARG));

    // The first declaration supplies the canonical bytes. A second local
    // definition with the same names must still be checked when decoding.
    #[com_object(persist = "test.Conflict")]
    struct Matching(First, First);

    let mut source = ObjectFactoryRegistry::new(&runtime).unwrap();
    source.register_arc::<Matching>().unwrap();
    let valid = ComArc::<IUnknown>::new(Matching(First(Small(3)), First(Small(4))));
    assert_eq!(root.com_typeid(), valid.com_typeid());
    let bytes = save_arc(&format, &source, &valid, GraphLimits::default()).unwrap();
    assert_eq!(
        restore_arc::<IUnknown>(&format, &registry, &bytes, GraphLimits::default()).unwrap_err(),
        NC_E_INVALID_ARG
    );
}

#[test]
fn rejected_hook_drops_the_complete_private_value() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DROPS: AtomicUsize = AtomicUsize::new(0);

    #[com_object(after_deserialize = Self::reject)]
    struct Rejected(Positions);
    impl Rejected {
        fn reject(&mut self) -> Result<(), NcStatus> {
            Err(NC_E_INVALID_ARG)
        }
    }
    impl Drop for Rejected {
        fn drop(&mut self) {
            DROPS.fetch_add(1, Ordering::Relaxed);
        }
    }
    let runtime = neocogi_com_host::initialize_runtime();
    let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
    registry.register_arc::<Rejected>().unwrap();
    let format = neocogi_com_serialization::ncb::format(Limits::default());
    let root = ComArc::<IUnknown>::new(Rejected(Positions(Cache(3), 1)));
    let limits = GraphLimits::default();
    let saved = save_arc(&format, &registry, &root, limits).unwrap();
    assert_eq!(restore_arc::<IUnknown>(&format, &registry, &saved, limits).unwrap_err(), NC_E_INVALID_ARG);
    assert_eq!(DROPS.load(Ordering::Relaxed), 1);
    drop(root);
    assert_eq!(DROPS.load(Ordering::Relaxed), 2);
}
