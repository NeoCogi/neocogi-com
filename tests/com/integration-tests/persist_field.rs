//! Exercises generated field operations through real graph writers and readers.

use neocogi_com_sdk::{
    ComArc, IUnknown, NC_E_INVALID_ARG, NcStatus, PersistField, com_object,
    persistence::{GraphLimits, ObjectFactoryRegistry, restore_arc, save_arc},
    serialization::{Format, Limits},
};
use core::cell::Cell;

#[derive(Default)]
struct Cache(u32);

#[derive(PersistField)]
#[com_persist(name = "tests.Department")]
struct Department {
    id: u32,
    children: Vec<Self>,
}

#[derive(PersistField)]
struct Empty;

#[derive(PersistField)]
struct Positions(#[com_persist(skip)] Cache, u16);

#[derive(PersistField)]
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

#[com_object(restore, after_deserialize = Self::rebuild)]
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

#[derive(PersistField)]
struct A(Vec<B>);

#[derive(PersistField)]
struct B(Vec<A>);

#[com_object(restore)]
struct Unit;

#[com_object(ownership = exclusive, restore, after_deserialize = Self::check_defaults)]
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

#[derive(PersistField)]
enum Link {
    Weak(neocogi_com_sdk::persistence::WeakSlot<IUnknown>),
    Shared(ComArc<IUnknown>),
    Boxed(neocogi_com_sdk::ComBox<IUnknown>),
}

type Rows = Vec<Option<Link>>;

#[com_object(restore)]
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
        assert_eq!(save_arc(&format, &registry, &restored, limits).unwrap(), saved);
    }
}

// Equal immediate shapes must not hide inconsistent grandchild declarations.
#[derive(PersistField)]
#[com_persist(name = "test.Number")]
struct Small(u16);
#[derive(PersistField)]
#[com_persist(name = "test.Number")]
struct Large(u32);
#[derive(PersistField)]
#[com_persist(name = "test.Parent")]
struct First(Small);
#[derive(PersistField)]
#[com_persist(name = "test.Parent")]
struct Second(Large);

#[com_object(restore)]
struct Conflicting(First, Second);

#[test]
fn equal_parents_with_different_descendants_fail_before_writing() {
    let runtime = neocogi_com_host::initialize_runtime();
    let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
    registry.register_arc::<Conflicting>().unwrap();
    let format = neocogi_com_serialization::ncb::format(Limits::default());
    let root = ComArc::<IUnknown>::new(Conflicting(First(Small(3)), Second(Large(4))));
    assert_eq!(save_arc(&format, &registry, &root, GraphLimits::default()), Err(NC_E_INVALID_ARG));
}

#[test]
fn rejected_hook_drops_the_complete_private_value() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DROPS: AtomicUsize = AtomicUsize::new(0);

    #[com_object(restore, after_deserialize = Self::reject)]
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
