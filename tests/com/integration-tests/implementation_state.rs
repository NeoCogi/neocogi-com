//! Checks shared ownership and implementation field access through local and COM views.

#[allow(unused_imports, unused_macros)]
mod test_contracts {
    include!(concat!(env!("OUT_DIR"), "/test_contracts.rs"));
}
use neocogi_com_sdk::{ComResult, com_object, ComArc, NcStatus, NC_E_BUSY};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
};

extern crate self as fixture_implementation_state;
test_contracts::implementation_state!();

/// Class identity is available before construction, including for classes without a writer.
fn class_id<T: neocogi_com_sdk::ComObject>() -> neocogi_com_sdk::TypeId {
    <T as neocogi_com_sdk::ComObject>::com_typeid()
}

/// Changing the selected view preserves the GUID of each independently declared class.
#[test]
fn class_identity_matches_shared_and_boxed_views() {
    use neocogi_com_sdk::{ComBox, ComObject, IUnknown, persistence::IPersistableAbi};

    #[com_object(persist = "test.SharedIdentity")]
    struct Shared;
    #[com_object(ownership = exclusive, persist = "test.BoxedIdentity")]
    struct Boxed;

    let shared_id = class_id::<Shared>();
    let boxed_id = class_id::<Boxed>();
    assert_ne!(shared_id, boxed_id);
    assert_eq!(shared_id.guid, Shared::UNKNOWN_VTABLE.type_id);
    assert_eq!(boxed_id.guid, Boxed::UNKNOWN_VTABLE.type_id);

    let shared = ComArc::<IUnknown>::new(Shared);
    let boxed = ComBox::<IUnknown>::new(Boxed);
    assert_eq!(shared.com_typeid(), shared_id);
    assert_eq!(boxed.com_typeid(), boxed_id);
    assert_eq!(shared.query::<IPersistableAbi>().unwrap().com_typeid(), shared_id);
    assert_eq!(boxed.query::<IPersistableAbi>().unwrap().com_typeid(), boxed_id);
}

/// Generated identities for unit classes use module and struct names even for
/// distinct lexical declarations.
#[test]
fn unit_class_identity_uses_module_and_struct_name() {
    use neocogi_com_sdk::{ComBox, IUnknown};

    fn first() -> ComArc<IUnknown> {
        #[com_object]
        struct Token;
        ComArc::new(Token)
    }

    fn second() -> ComArc<IUnknown> {
        #[com_object]
        struct Token;
        ComArc::new(Token)
    }

    #[com_object(ownership = exclusive)]
    struct Token;
    #[com_object]
    struct DistinctToken;

    let id = first().com_typeid();
    assert_eq!(second().com_typeid(), id);
    assert_eq!(ComBox::<IUnknown>::new(Token).com_typeid(), id);
    assert_ne!(ComArc::<IUnknown>::new(DistinctToken).com_typeid(), id);
}

/// A live channel has neither a saved schema nor a persistence interface.
/// An empty record remains a real persisted value even though it has no fields.
#[test]
fn live_objects_keep_their_interfaces_without_advertising_persistence() {
    use neocogi_com_sdk::{ComObject, IUnknown, NC_E_NOINTERFACE, NcObjectUnknownVTable, persistence::IPersistableAbi};

    #[com_object(ICounter, persist = false)]
    struct Channel(std::sync::mpsc::Sender<u32>);
    impl ICounter for Channel {
        fn value(&self) -> ComResult<u32, NcStatus> {
            ComResult::Ok(0)
        }

        fn set_value(&self, value: u32) -> ComResult<(), NcStatus> {
            self.0.send(value).unwrap();
            ComResult::Ok(())
        }
    }

    #[com_object]
    struct Empty;

    let (tx, rx) = std::sync::mpsc::channel();
    let channel = ComArc::<ICounterAbi>::new(Channel(tx));
    channel.set_value(42).into_result().unwrap();
    assert_eq!(rx.recv().unwrap(), 42);
    let ordinary = NcObjectUnknownVTable::ordinary(concat!(module_path!(), "::Channel"));
    assert_eq!(class_id::<Channel>().guid, ordinary.type_id);
    assert_eq!(channel.com_typeid(), class_id::<Channel>());
    assert!(Channel::UNKNOWN_VTABLE.schema.is_null());
    assert_eq!(Channel::UNKNOWN_VTABLE.schema_len, 0);
    assert_eq!(channel.query::<IUnknown>().unwrap().query::<IPersistableAbi>().unwrap_err(), NC_E_NOINTERFACE);

    assert_ne!(Empty::UNKNOWN_VTABLE.schema_len, 0);
    assert!(ComArc::<IUnknown>::new(Empty).query::<IPersistableAbi>().is_ok());
}

#[com_object(interfaces(ICounter))]
/// One shared owner may mutate the value through the same field used by COM.
struct Counter {
    #[com_persist(skip)]
    value: Rc<RefCell<u32>>,
    #[com_persist(skip)]
    drops: Rc<AtomicUsize>,
}

impl ICounter for Counter {
    fn value(&self) -> ComResult<u32, NcStatus> {
        self.value.try_borrow().map(|value| *value).map_err(|_| NC_E_BUSY).into()
    }
    fn set_value(&self, value: u32) -> ComResult<(), NcStatus> {
        ComResult::from_fn(|| {
            *self.value.try_borrow_mut().map_err(|_| NC_E_BUSY)? = value;
            Ok(())
        })
    }
}

impl Drop for Counter {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::Relaxed);
    }
}

#[test]
fn local_and_foreign_calls_share_one_field() {
    let drops = Rc::new(AtomicUsize::new(0));
    let value = Rc::new(RefCell::new(1));
    let owner = ComArc::<ICounterAbi>::new(Counter {
        value: value.clone(),
        drops: drops.clone(),
    });
    let alias = owner.clone();
    {
        let mut field = value.borrow_mut();
        *field = 2;
        assert_eq!(owner.value(), ComResult::Err(NC_E_BUSY));
        assert_eq!(alias.set_value(3), ComResult::Err(NC_E_BUSY));
    }
    let field = value.borrow();
    assert_eq!(owner.value(), ComResult::Ok(*field));
    assert_eq!(alias.set_value(3), ComResult::Err(NC_E_BUSY));
    drop(field);
    owner.set_value(4).into_result().unwrap();
    assert_eq!(*value.borrow(), 4);
    drop((value, alias));
    assert_eq!(drops.load(Ordering::Relaxed), 0);
    assert_eq!(owner.value(), ComResult::Ok(4));
    drop(owner);
    assert_eq!(drops.load(Ordering::Relaxed), 1);
}

/// An implementation's field guard is released during ordinary Rust unwinding.
#[test]
fn field_guard_releases_on_unwind() {
    let drops = Rc::new(AtomicUsize::new(0));
    let value = Rc::new(RefCell::new(1));
    let owner = ComArc::<ICounterAbi>::new(Counter {
        value: value.clone(),
        drops: drops.clone(),
    });
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut field = value.borrow_mut();
        *field = 7;
        panic!("release the field guard");
    }));
    assert!(failure.is_err());
    assert_eq!(owner.value(), ComResult::Ok(7));
    drop(owner);
    assert_eq!(drops.load(Ordering::Relaxed), 1);
}

#[com_object(IShared)]
/// Plain state can be borrowed through a promoted Shared owner on another thread.
struct Shared {
    /// Published atomically across concurrent owners.
    #[com_persist(skip)]
    value: std::sync::atomic::AtomicU32,
    /// Observes final release without participating in object ownership.
    #[com_persist(skip)]
    drops: std::sync::Arc<AtomicUsize>,
}
impl IShared for Shared {
    fn value(&self) -> u32 {
        self.value.load(Ordering::Acquire)
    }
}
impl Drop for Shared {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}

/// A successful promotion keeps the concrete value alive through the other owner's release.
#[test]
fn signed_weak_promotion_keeps_the_last_strong_owner_on_the_worker() {
    let drops = std::sync::Arc::new(AtomicUsize::new(0));
    let owner = ComArc::<ISharedAbi>::new(Shared {
        value: std::sync::atomic::AtomicU32::new(42),
        drops: drops.clone(),
    });
    let weak = owner.downgrade();
    fn assert_shared<T: Send + Sync>(_: &T) {}
    assert_shared(&weak);
    let (ready, admitted) = std::sync::mpsc::channel();
    let (release, finish) = std::sync::mpsc::channel();
    let worker_weak = weak.clone();
    let worker = std::thread::spawn(move || {
        let promoted = worker_weak.upgrade().unwrap().unwrap();
        ready.send(()).unwrap();
        finish.recv().unwrap();
        assert_eq!(promoted.value(), 42);
    });
    admitted.recv().unwrap();
    drop(owner);
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    release.send(()).unwrap();
    worker.join().unwrap();
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    assert!(weak.upgrade().unwrap().is_none());
    let local = weak.query::<neocogi_com_sdk::IUnknown>().unwrap();
    assert!(weak.same_object(&local));
    assert!(local.upgrade().unwrap().is_none());
}

/// Constructor helpers must not reserve any legal implementation generic name.
/// The const spelling deliberately resembles a private type binder.
#[allow(non_upper_case_globals)]
mod generic_constructor_names {
    use super::{Cell, ICounter, ICounterAbi, ICounterVtblFor, NcStatus};
    use neocogi_com_sdk::{com_object, ComBox, ComArc, ComResult};
    use core::marker::PhantomData;

    /// The const argument affects behavior even when the stored value is identical.
    fn with_offset<const OFFSET: u32>(value: u32) -> u32 {
        value + OFFSET
    }

    #[com_object(interfaces(ICounter))]
    /// Shared storage accepts private-looking names and an ordinary interface-like `I`.
    struct __NcInterface2<I, r#__NcInterface0 = (), const __NcInterface1: u32 = 7>
    where
        I: Copy + From<u32> + Into<u32>,
    {
        /// Concrete application state is independent of the chosen COM interface.
        value: Cell<I>,
        /// Keeps the authored type parameter in the implementation's type.
        marker: PhantomData<__NcInterface0>,
    }
    impl<I, P, const SCALE: u32> ICounter for __NcInterface2<I, P, SCALE>
    where
        I: Copy + From<u32> + Into<u32>,
    {
        fn value(&self) -> ComResult<u32, NcStatus> {
            ComResult::Ok(with_offset::<SCALE>(self.value.get().into()))
        }
        fn set_value(&self, value: u32) -> ComResult<(), NcStatus> {
            self.value.set(value.into());
            ComResult::Ok(())
        }
    }

    #[com_object(interfaces(ICounter), ownership = exclusive)]
    /// Exclusive storage exercises both ordinary constructors with the same names.
    struct Exclusive<I, r#__NcInterface0 = (), const __NcInterface1: u32 = 7>
    where
        I: Copy + From<u32> + Into<u32>,
    {
        /// Owned state can be changed under a shared receiver.
        value: Cell<I>,
        /// Preserves the authored type parameter without introducing allocation.
        marker: PhantomData<__NcInterface0>,
    }
    impl<I, P, const SCALE: u32> ICounter for Exclusive<I, P, SCALE>
    where
        I: Copy + From<u32> + Into<u32>,
    {
        fn value(&self) -> ComResult<u32, NcStatus> {
            ComResult::Ok(with_offset::<SCALE>(self.value.get().into()))
        }
        fn set_value(&self, value: u32) -> ComResult<(), NcStatus> {
            self.value.set(value.into());
            ComResult::Ok(())
        }
    }

    /// Direct shared construction executes real ABI calls with legal generic names.
    #[test]
    fn shared_generic_binders_preserve_calls_and_weak_lifetimes() {
        type Model = __NcInterface2<u32>;
        let pointer = ComArc::<ICounterAbi>::new(Model {
            value: Cell::new(35),
            marker: PhantomData,
        });
        let weak = pointer.downgrade();
        let other = ComArc::<ICounterAbi>::new(__NcInterface2::<u32, u8, 9> {
            value: Cell::new(35),
            marker: PhantomData,
        });
        let unknown = pointer.query::<neocogi_com_sdk::IUnknown>().unwrap();
        assert_eq!(pointer.com_typeid(), other.com_typeid());
        assert_eq!(pointer.com_typeid(), unknown.com_typeid());
        assert_eq!(pointer.com_typeid().guid, <Model as neocogi_com_sdk::ComObject>::UNKNOWN_VTABLE.type_id);
        drop(unknown);
        assert_eq!(pointer.value(), ComResult::Ok(42));
        pointer.set_value(36).into_result().unwrap();
        assert_eq!(weak.upgrade().unwrap().unwrap().value(), ComResult::Ok(43));
        drop(pointer);
        assert!(weak.upgrade().unwrap().is_none());
    }

    /// A generic implementation can be constructed directly as its selected interface.
    #[test]
    fn exclusive_generic_binders_preserve_calls_and_owner_projection() {
        type Model = Exclusive<u32>;
        let owner: ComBox<ICounterAbi> = ComBox::new(Model {
            value: Cell::new(35),
            marker: PhantomData,
        });
        assert_eq!(owner.as_com_ref().value(), ComResult::Ok(42));
        owner.set_value(36).into_result().unwrap();
        assert_eq!(owner.value(), ComResult::Ok(43));
    }

    /// Each concrete specialization retains its behavior through the saved class registry.
    #[cfg(feature = "runtime")]
    #[test]
    fn named_concrete_specializations_restore_their_own_behavior() {
        use neocogi_com_sdk::persistence::{GraphLimits, ObjectFactoryRegistry, restore_arc, save_arc};
        use neocogi_com_sdk::serialization::Limits;

        macro_rules! saved_counter {
            ($class:ident, $name:literal, $offset:literal) => {
                #[com_object(ICounter, persist = $name)]
                struct $class {
                    value: Cell<u32>,
                }

                impl ICounter for $class {
                    fn value(&self) -> ComResult<u32, NcStatus> {
                        ComResult::Ok(with_offset::<$offset>(self.value.get()))
                    }

                    fn set_value(&self, value: u32) -> ComResult<(), NcStatus> {
                        self.value.set(value);
                        ComResult::Ok(())
                    }
                }
            };
        }
        saved_counter!(CounterSeven, "nc.tests.specialization.CounterSeven", 7);
        saved_counter!(CounterNine, "nc.tests.specialization.CounterNine", 9);

        let runtime = neocogi_com_host::initialize_runtime();
        let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
        registry.register_arc::<CounterSeven>().unwrap();
        registry.register_arc::<CounterNine>().unwrap();
        let format = neocogi_com_serialization::ncb::format(Limits::default());
        let limits = GraphLimits::default();
        let seven = ComArc::<ICounterAbi>::new(CounterSeven { value: Cell::new(0) });
        let nine = ComArc::<ICounterAbi>::new(CounterNine { value: Cell::new(0) });
        assert_ne!(seven.com_typeid(), nine.com_typeid());

        for (original, expected) in [(seven, 7), (nine, 9)] {
            let bytes = save_arc(&format, &registry, &original, limits).unwrap();
            let restored = restore_arc::<ICounterAbi>(&format, &registry, &bytes, limits).unwrap();
            assert_eq!(restored.com_typeid(), original.com_typeid());
            assert_eq!(restored.value(), ComResult::Ok(expected));
        }
    }
}

/// Storage no longer reserves a synthesized companion name or captures prelude names.
mod storage_names {
    use super::*;

    /// This name previously collided with generated private storage.
    #[allow(dead_code)]
    struct GenericComObject;

    #[com_object(interfaces(ICounter))]
    /// Generic state may use an authored name that shadows the Result constructor.
    struct Generic<Result> {
        /// Concrete owned state remains local to this implementation.
        value: Cell<u32>,
        /// Owned generic data exercises specialization without changing the interface.
        _state: Result,
    }

    impl<Result> ICounter for Generic<Result> {
        fn value(&self) -> ComResult<u32, NcStatus> {
            ComResult::Ok(self.value.get())
        }
        fn set_value(&self, value: u32) -> ComResult<(), NcStatus> {
            self.value.set(value);
            ComResult::Ok(())
        }
    }

    /// Real COM calls share one allocation and the same field as local generic access.
    #[test]
    fn generic_names_and_former_storage_companion_are_ordinary_user_names() {
        let foreign = ComArc::<ICounterAbi>::new(Generic { value: Cell::new(3u32), _state: () });
        foreign.set_value(17).into_result().unwrap();
        assert_eq!(foreign.value(), ComResult::Ok(17));
    }
}
