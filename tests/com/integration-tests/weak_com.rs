//! Weak COM lifetime is allocation-wide, independent of logical closure or queued payloads.
#[allow(unused_imports, unused_macros)]
mod test_contracts {
    include!(concat!(env!("OUT_DIR"), "/test_contracts.rs"));
}
use neocogi_com_sdk::testing;
use neocogi_com_sdk::{com_object, ComArc, IUnknown, NcStatus, ComWeak, NC_E_CLOSED};
use std::{
    cell::{Cell, OnceCell},
    rc::Rc,
};
use std::sync::{
    Arc,
    atomic::{AtomicU32, AtomicUsize, Ordering},
};

extern crate self as fixture_weak_com;
test_contracts::weak_com!();

#[com_object(IDerived)]
/// Stores a weak self reference to prove no self-retention cycle is introduced.
struct Value {
    /// Destruction observations remain valid independently of the COM value.
    #[com_persist(skip)]
    drops: Arc<AtomicUsize>,
    /// A closed object can still be successfully promoted while strongly retained.
    closed: Cell<bool>,
    /// Optional self origin connected after allocation, before the factory returns.
    #[com_persist(skip)]
    _origin: Rc<OnceCell<ComWeak<IDerivedAbi>>>,
}
impl IValue for Value {
    fn value(&self) -> Result<u32, NcStatus> {
        if self.closed.get() { Err(NC_E_CLOSED) } else { Ok(42) }
    }
    fn close(&self) -> Result<(), NcStatus> {
        self.closed.set(true);
        Ok(())
    }
}
impl IDerived for Value {}
impl Drop for Value {
    /// The weak self token is released by ordinary field destruction afterward.
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}

/// Last strong release drops the value exactly once, regardless of queued weak references.
#[test]
fn weak_tokens_do_not_retain_values_and_all_projections_share_identity() {
    let drops = Arc::new(AtomicUsize::new(0));
    let owner = ComArc::<IUnknown>::new(Value {
        drops: drops.clone(),
        closed: Cell::new(false),
        _origin: Rc::default(),
    });
    let derived = owner.query::<IDerivedAbi>().unwrap();
    let base = owner.query::<IValueAbi>().unwrap();
    assert!(derived.as_com_ref().same_object(base.as_com_ref()));
    let unrelated = ComArc::<IUnknown>::new(Value {
        drops: Arc::new(AtomicUsize::new(0)),
        closed: Cell::new(false),
        _origin: Rc::default(),
    });
    assert!(!derived.as_com_ref().same_object(unrelated.as_com_ref()));
    drop(unrelated);
    let weak_root = owner.downgrade();
    let weak_derived = derived.downgrade();
    let weak_base = base.downgrade();
    assert!(weak_root.same_object(&weak_derived));
    assert!(weak_base.same_object(&weak_derived));
    assert_eq!(weak_derived.upgrade().unwrap().unwrap().value().unwrap(), 42);
    drop((owner, derived, base));
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    assert!(weak_root.upgrade().unwrap().is_none());
    assert!(weak_derived.clone().upgrade().unwrap().is_none());
    assert!(weak_base.upgrade().unwrap().is_none());
    // A new object never resolves an old token, even if its allocator would reuse addresses.
    let replacement = ComArc::<IUnknown>::new(Value {
        drops: drops.clone(),
        closed: Cell::new(false),
        _origin: Rc::default(),
    });
    assert!(!weak_root.same_object(&replacement.downgrade()));
    assert!(weak_root.upgrade().unwrap().is_none());
    drop(replacement);
    assert_eq!(drops.load(Ordering::SeqCst), 2);
}

/// Logical closure is observable on a promoted live object and does not invalidate weak ownership.
#[test]
fn logical_close_does_not_expire_a_retained_object() {
    let drops = Arc::new(AtomicUsize::new(0));
    let owner: ComArc<IValueAbi> = ComArc::new(Value {
        drops: drops.clone(),
        closed: Cell::new(false),
        _origin: Rc::default(),
    });
    let weak = owner.downgrade();
    owner.close().unwrap();
    let promoted = weak.upgrade().unwrap().unwrap();
    assert_eq!(promoted.value(), Err(NC_E_CLOSED));
    drop(owner);
    assert_eq!(drops.load(Ordering::SeqCst), 0, "promotion owns one real strong reference");
    drop(promoted);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    assert!(weak.upgrade().unwrap().is_none());
}

/// A factory can connect a weak identity through ordinary checked local access;
/// destroying the initialized value releases that field without a strong cycle.
#[test]
fn weak_self_connection_after_allocation_drops_without_a_cycle() {
    let drops = Arc::new(AtomicUsize::new(0));
    let origin = Rc::new(OnceCell::new());
    let owner = ComArc::<IDerivedAbi>::new(Value {
        drops: drops.clone(),
        closed: Cell::new(false),
        _origin: origin.clone(),
    });
    assert!(origin.set(owner.downgrade()).is_ok());
    let weak = origin.get().unwrap().clone();
    drop(origin);
    assert_eq!(weak.upgrade().unwrap().unwrap().value().unwrap(), 42);
    drop(owner);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    assert!(weak.upgrade().unwrap().is_none());
}

#[com_object(interfaces(IShared))]
/// Shared implementation contains only synchronized destruction observations.
struct SharedValue {
    /// Ordinary initialized data observed only after successful promotion.
    #[com_persist(skip)]
    published: AtomicU32,
    /// Incremented exactly once when the last successful promotion/owner disappears.
    #[com_persist(skip)]
    drops: Arc<AtomicUsize>,
}
impl IShared for SharedValue {
    fn value(&self) -> Result<u32, NcStatus> {
        Ok(self.published.load(Ordering::Acquire))
    }
}
impl Drop for SharedValue {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}

/// Concurrent upgrades either own the initialized value or report expiration, never resurrect it.
#[test]
fn shared_promotion_races_final_release_without_resurrection() {
    for _ in 0..64 {
        let drops = Arc::new(AtomicUsize::new(0));
        let owner = ComArc::<ISharedAbi>::new(SharedValue {
            published: AtomicU32::new(7),
            drops: drops.clone(),
        });
        let weak = owner.downgrade();
        let barrier = Arc::new(std::sync::Barrier::new(2));
        let peer_weak = weak.clone();
        let peer_barrier = barrier.clone();
        let peer = std::thread::spawn(move || {
            peer_barrier.wait();
            for _ in 0..32 {
                match peer_weak.upgrade().unwrap() {
                    Some(value) => assert_eq!(value.value().unwrap(), 7),
                    None => break,
                }
            }
        });
        barrier.wait();
        drop(owner);
        peer.join().unwrap();
        assert_eq!(drops.load(Ordering::SeqCst), 1);
        assert!(weak.upgrade().unwrap().is_none());
    }
}

/// Core smart pointers do not grow when weak lifetime support is added to allocations.
#[test]
fn strong_handles_keep_two_words_and_weak_handles_use_one() {
    assert_eq!(std::mem::size_of::<ComArc<IUnknown>>(), 2 * std::mem::size_of::<usize>());
    assert_eq!(std::mem::size_of::<ComWeak<IUnknown>>(), std::mem::size_of::<usize>());
    assert_eq!(std::mem::size_of::<Option<ComWeak<IUnknown>>>(), std::mem::size_of::<usize>());
    assert_eq!(std::mem::size_of::<neocogi_com_sdk::NcSharedWeakRaw>(), std::mem::size_of::<usize>());
    assert_eq!(std::mem::offset_of!(neocogi_com_sdk::NcSharedWeakRaw, control), 0);
    assert_eq!(
        std::mem::size_of::<neocogi_com_sdk::lifetime::NcSharedLifetimeState>(),
        3 * std::mem::size_of::<usize>()
    );
    assert_eq!(
        std::mem::size_of::<neocogi_com_sdk::lifetime::NcBoxedLifetimeState>(),
        std::mem::size_of::<usize>()
    );
    assert_eq!(
        std::mem::size_of::<neocogi_com_sdk::lifetime::NcObjectTypeInfo>(),
        4 * std::mem::size_of::<usize>()
    );
}

/// Built-in bytes participate in the same weak lifecycle as generated classes.
#[test]
fn handwritten_bytes_can_be_observed_until_expiration() {
    use neocogi_com_sdk::ComBytesExt;
    let bytes = neocogi_com_sdk::NcBytes::from_slice(b"data");
    let weak = bytes.downgrade();
    assert_eq!(weak.upgrade().unwrap().unwrap().to_vec().unwrap(), b"data");
    drop(bytes);
    assert!(weak.upgrade().unwrap().is_none());
}

/// Shape rejection never constructs a dropping owner for an empty token.
#[test]
fn absent_weak_tokens_are_rejected_without_accessing_their_pointers() {
    // SAFETY: absent records transfer no reference and require no readable allocation.
    assert_eq!(
        unsafe { testing::try_weak_from_raw::<IUnknown>(neocogi_com_sdk::NcSharedWeakRaw::null()) }.unwrap_err(),
        neocogi_com_sdk::NC_E_POINTER
    );
}

/// Both weak query paths keep the same signed selection after strong expiration.
#[test]
fn weak_queries_check_exact_interface_revision_after_expiration() {
    use neocogi_com_sdk::{NC_E_ABI_VERSION, NC_E_NOINTERFACE, WeakBorrow};

    let drops = Arc::new(AtomicUsize::new(0));
    let owner = ComArc::<IDerivedAbi>::new(Value {
        drops: drops.clone(),
        closed: Cell::new(false),
        _origin: Rc::default(),
    });
    let weak = owner.downgrade();
    drop(owner);
    assert_eq!(drops.load(Ordering::SeqCst), 1);

    let borrow = WeakBorrow::from_weak(&weak);
    assert!(weak.same_object(&weak.query::<IDerivedAbi>().unwrap()));
    assert!(weak.same_object(&borrow.try_query::<IDerivedAbi>().unwrap()));
    assert!(weak.same_object(&weak.query::<IUnknown>().unwrap()));
    assert!(weak.same_object(&borrow.try_query::<IUnknown>().unwrap()));
    let base = weak.query::<IValueAbi>().unwrap();
    assert!(base.same_object(&borrow.try_query::<IValueAbi>().unwrap()));
    assert!(base.upgrade().unwrap().is_none());
    assert_eq!(weak.query::<WrongRevision>().err(), Some(NC_E_ABI_VERSION));
    assert_eq!(borrow.try_query::<WrongRevision>().err(), Some(NC_E_ABI_VERSION));

    let unrelated = ComArc::<ISharedAbi>::new(SharedValue {
        published: AtomicU32::new(0),
        drops: drops.clone(),
    });
    let weak = unrelated.downgrade();
    drop(unrelated);
    let borrow = WeakBorrow::from_weak(&weak);
    assert_eq!(weak.query::<IValueAbi>().err(), Some(NC_E_NOINTERFACE));
    assert_eq!(borrow.try_query::<IValueAbi>().err(), Some(NC_E_NOINTERFACE));
}

/// A factory rejection after identity connection drops initialized state and
/// expires any retained bookkeeping, without a construction rollback protocol.
#[test]
fn failed_factory_after_connection_drops_the_value_and_expires_its_weak_identity() {
    let drops = Arc::new(AtomicUsize::new(0));
    let (result, escaped) = {
        let origin = Rc::new(OnceCell::new());
        let owner = ComArc::<IDerivedAbi>::new(Value {
            drops: drops.clone(),
            closed: Cell::new(false),
            _origin: origin.clone(),
        });
        let weak = owner.downgrade();
        assert!(origin.set(weak.clone()).is_ok());
        (Err::<ComArc<IValueAbi>, _>(neocogi_com_sdk::NC_E_INVALID_ARG), weak)
    };
    assert_eq!(result.unwrap_err(), neocogi_com_sdk::NC_E_INVALID_ARG);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    assert!(escaped.upgrade().unwrap().is_none());
}

struct AbsentLocal(core::convert::Infallible, core::marker::PhantomData<*mut ()>);
// SAFETY: this Local interface requires neither Rust worker trait.
unsafe impl<S: ?Sized> neocogi_com_sdk::__NcSupportedBy<S> for AbsentLocal {}

// SAFETY: This fixture identity is used only for a catalog lookup that cannot
// find it. It names the common table layout and declares Local permissions.
unsafe impl neocogi_com_sdk::ComInterface for AbsentLocal {
    const INTERFACE_ID: neocogi_com_sdk::NcInterfaceId = neocogi_com_sdk::NcInterfaceId::new(
        neocogi_com_sdk::guid_from_qualified_name("nc.tests.weak.AbsentLocal"),
        neocogi_com_sdk::NcAbiDigest::from_static(&[7; 32]),
    );
    type VTable = neocogi_com_sdk::IUnknownVTable;
    const THREADING: neocogi_com_sdk::NcAbiThreadingMode = neocogi_com_sdk::NcAbiThreadingMode::LocalOnly;
}

/// Two upgrades borrowing the same typed weak handle return the identical signed
/// view and each own one independent reference until dropped.
#[test]
fn typed_promotion_balances_owners_and_expiration() {
    use neocogi_com_sdk::NC_E_NOINTERFACE;
    let drops = Arc::new(AtomicUsize::new(0));
    let owner = ComArc::<IUnknown>::new(Value {
        drops: drops.clone(),
        closed: Cell::new(false),
        _origin: Rc::default(),
    });
    let weak = owner.query::<IValueAbi>().unwrap().downgrade();
    assert_eq!(weak.query::<AbsentLocal>().unwrap_err(), NC_E_NOINTERFACE);
    let first = weak.upgrade().unwrap().unwrap();
    let second = weak.upgrade().unwrap().unwrap();
    assert_eq!(first.as_raw(), second.as_raw());
    // SAFETY: the stack owns the original and both upgrades. The probe acquires
    // and releases one additional reference on the same allocation.
    unsafe {
        assert_eq!(testing::validate_interface(first.as_raw()), Ok(()));
        assert_eq!(testing::retain_shared(owner.as_raw_shared_borrow()), 4);
        assert_eq!(testing::release_shared(neocogi_com_sdk::NcRawSharedOwner { view: owner.as_raw() }), 3);
    }
    drop(owner);
    drop(first);
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    assert_eq!(second.value(), Ok(42));
    drop(second);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    assert!(weak.upgrade().unwrap().is_none());
}

#[com_object(IValue)]
#[repr(align(128))]
/// Overaligned payload ensures shared lifetime helpers respect the concrete allocation layout.
struct AlignedValue {
    /// Domain behavior and destruction observations owned by this allocation.
    #[com_persist(skip)]
    value: Value,
}
impl IValue for AlignedValue {
    /// Reads through the generated shared receiver on over-aligned storage.
    fn value(&self) -> Result<u32, NcStatus> {
        self.value.value()
    }
    /// Domain closure remains independent of the allocation's alignment and lifetime.
    fn close(&self) -> Result<(), NcStatus> {
        self.value.close()
    }
}

/// Header-first storage must preserve nondefault value alignment through promotion and final freeing.
#[test]
fn aligned_objects_keep_typed_weak_lifetimes() {
    let drops = Arc::new(AtomicUsize::new(0));
    let owner = ComArc::<IUnknown>::new(AlignedValue {
        value: Value {
            drops: drops.clone(),
            closed: Cell::new(false),
            _origin: Rc::default(),
        },
    });
    let weak = owner.query::<IValueAbi>().unwrap().downgrade();
    let promoted = weak.upgrade().unwrap().unwrap();
    drop(owner);
    assert_eq!(promoted.value().unwrap(), 42);
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(promoted);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    assert!(weak.upgrade().unwrap().is_none());
}

/// Universal identity conversion transfers the weak token without touching a value,
/// and preserves both live promotion and the expired control identity.
#[test]
fn weak_unknown_conversion_preserves_identity_without_retaining_the_value() {
    let drops = Arc::new(AtomicUsize::new(0));
    let owner = ComArc::<IUnknown>::new(Value {
        drops: drops.clone(),
        closed: Cell::new(false),
        _origin: Rc::default(),
    });
    let derived = owner.query::<IDerivedAbi>().unwrap().downgrade();
    let identity = derived.clone().into_unknown();
    assert!(identity.same_object(&derived));
    let promoted = identity.upgrade().unwrap().unwrap();
    assert!(promoted.as_com_ref().same_object(owner.as_com_ref()));
    drop((owner, promoted));
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    let expired = derived.into_unknown();
    assert!(expired.same_object(&identity));
    assert!(expired.upgrade().unwrap().is_none());
}

/// Independently generated storage classes use the same shared prefix, even
/// when alignment changes the concrete payload's position.
#[test]
fn unrelated_classes_use_the_original_address_as_weak_control() {
    let drops = Arc::new(AtomicUsize::new(0));
    let make = || Value {
        drops: drops.clone(),
        closed: Cell::new(false),
        _origin: Rc::default(),
    };
    let first = ComArc::<IUnknown>::new(make());
    let second = ComArc::<IUnknown>::new(AlignedValue { value: make() });
    let facet = first.query::<IValueAbi>().unwrap();
    assert_eq!(first.downgrade().as_raw().control.cast(), first.as_raw().object);
    assert_eq!(second.downgrade().as_raw().control.cast(), second.as_raw().object);
    assert!(first.downgrade().same_object(&facet.downgrade()));
    assert!(!first.downgrade().same_object(&second.downgrade()));
    drop((facet, first, second));
    assert_eq!(drops.load(Ordering::SeqCst), 2);
}

/// Passing a weak capability to another thread after factory configuration
/// observes the complete initialized state without a separate publication API.
#[test]
fn weak_identity_sent_after_configuration_observes_the_complete_value() {
    let drops = Arc::new(AtomicUsize::new(0));
    let owner = ComArc::<ISharedAbi>::new(SharedValue {
        published: AtomicU32::new(0x12345678),
        drops: drops.clone(),
    });
    let origin = owner.downgrade();
    let peer = std::thread::spawn(move || origin.upgrade().unwrap().unwrap().value().unwrap());
    assert_eq!(peer.join().unwrap(), 0x12345678);
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(owner);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

/// A different revision of an existing IID is deliberately never implemented.
struct WrongRevision(core::convert::Infallible, core::marker::PhantomData<*mut ()>);
// SAFETY: this Local interface requires neither Rust worker trait.
unsafe impl<S: ?Sized> neocogi_com_sdk::__NcSupportedBy<S> for WrongRevision {}
// SAFETY: this marker describes IValue's physical table with a different revision;
// only rejection tests use it, and no implementation publishes that revision.
unsafe impl neocogi_com_sdk::ComInterface for WrongRevision {
    const INTERFACE_ID: neocogi_com_sdk::NcInterfaceId =
        neocogi_com_sdk::NcInterfaceId::new(IValueAbi::INTERFACE_ID.iid, neocogi_com_sdk::NcAbiDigest::from_static(&[0; 32]));
    type VTable = IValueVTable;
    const THREADING: neocogi_com_sdk::NcAbiThreadingMode = neocogi_com_sdk::NcAbiThreadingMode::LocalOnly;
}

/// Wire checking validates immutable metadata even when promotion is impossible.
#[test]
fn checked_weak_wire_preserves_expiration_and_rejects_wrong_contracts() {
    use neocogi_com_sdk::{ComValue, NcSharedWeakRaw, ValueBudget, NC_E_ABI_VERSION, NC_E_NOINTERFACE, NC_E_POINTER};
    let drops = Arc::new(AtomicUsize::new(0));
    let owner = ComArc::<IUnknown>::new(Value {
        drops: drops.clone(),
        closed: Cell::new(false),
        _origin: Rc::default(),
    });
    let weak = owner.query::<IValueAbi>().unwrap().downgrade();
    let mut owner = Some(owner);
    for expired in [false, true] {
        // SAFETY: each clone transfers one weak owner with valid common metadata.
        let checked = unsafe { testing::try_weak_from_raw::<IValueAbi>(weak.clone().into_raw()) }.unwrap();
        assert!(weak.same_object(&checked));
        assert_eq!(checked.upgrade().unwrap().is_none(), expired);
        let (wire, _) = weak.encode_value(&mut ValueBudget::default()).unwrap();
        // SAFETY: weak retains the borrowed wire's header through decoding.
        let acquired = unsafe { ComWeak::<IValueAbi>::decode_value(&wire, &mut ValueBudget::default()) }.unwrap();
        assert!(weak.same_object(&acquired));
        // SAFETY: wrong interface/revision tokens still transfer valid weak storage.
        assert_eq!(
            unsafe { testing::try_weak_from_raw::<ISharedAbi>(weak.clone().into_raw()) }.unwrap_err(),
            NC_E_NOINTERFACE
        );
        assert_eq!(
            unsafe { testing::try_weak_from_raw::<WrongRevision>(weak.clone().into_raw()) }.unwrap_err(),
            NC_E_ABI_VERSION
        );
        // SAFETY: null is valid malformed wire storage, never a valid pointer.
        assert_eq!(
            unsafe { testing::try_weak_from_raw::<IValueAbi>(NcSharedWeakRaw::null()) }.unwrap_err(),
            NC_E_POINTER
        );
        assert_eq!(
            unsafe { testing::weak_borrow_from_raw::<IValueAbi>(NcSharedWeakRaw::null()) }.err().unwrap(),
            NC_E_POINTER
        );
        drop((checked, acquired));
        if !expired {
            drop(owner.take());
        }
    }
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}
