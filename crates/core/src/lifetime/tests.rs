//! Ownership regressions exercise the shared operations against real typed allocations.
use super::*;
use crate::{ComRaw, ComInterface, NcRawSharedOwner};
use core::mem::MaybeUninit;
use std::{
    boxed::Box,
    sync::{Arc, Barrier},
};

/// Converting a raw owner borrow checks presence and identity before any retain.
/// Decoding a typed shared borrow preserves its exact pair.
#[test]
fn shared_value_decodes_a_typed_shared_borrow() {
    use crate::{ComArc, ComValue, NcAbiDigest, NcRawSharedBorrow, ValueBudget, NC_E_ABI_VERSION, NC_E_NOINTERFACE, NC_E_POINTER};

    let (control, observed) = allocation();
    let original = ComRaw::<IUnknown> { object: control.cast(), vtable: ROOT };
    let raw_owner = NcRawSharedOwner { view: original };
    assert_eq!(raw_owner.as_raw_shared_borrow().view, original);
    // SAFETY: The fixture transfers its initial credit and exact root table.
    let owner = unsafe { ComArc::from_raw(raw_owner) };
    let raw_borrow = owner.as_raw_shared_borrow();
    assert_eq!(raw_borrow.view, original);
    for view in [
        ComRaw::null(),
        ComRaw {
            object: core::ptr::dangling_mut(),
            vtable: core::ptr::null(),
        },
        ComRaw {
            object: core::ptr::null_mut(),
            vtable: core::ptr::dangling(),
        },
    ] {
        // SAFETY: These incomplete records carry no borrow source and need no readable pointees.
        assert!(matches!(
            unsafe { crate::testing::shared_borrow_from_raw::<IUnknown>(NcRawSharedBorrow { view }) },
            Err(NC_E_POINTER)
        ));
    }
    // SAFETY: The original owner provides genuine shared backing. The expected IID differs.
    assert!(matches!(
        unsafe { crate::testing::shared_borrow_from_raw::<AlternateInterface>(raw_borrow.cast()) },
        Err(NC_E_NOINTERFACE)
    ));
    let stale = NcInterfaceId::new(IUnknown::IID, NcAbiDigest::from_static(&[0; NcAbiDigest::SHA256_LEN]));
    for (identity, expected) in [(core::ptr::null(), NC_E_POINTER), (core::ptr::from_ref(&stale), NC_E_ABI_VERSION)] {
        let table = IUnknownVTable { interface_id: identity };
        let wire = NcRawSharedBorrow {
            view: ComRaw { vtable: &table, ..original },
        };
        // SAFETY: The rejection table is readable. The owner supplies live backing.
        assert!(matches!(unsafe { crate::testing::shared_borrow_from_raw(wire) }, Err(status) if status == expected));
    }
    // SAFETY: The original shared owner remains live through conversion and decoding.
    let checked = unsafe { crate::testing::shared_borrow_from_raw(raw_borrow) }.unwrap();
    let (encoded, ()) = owner.encode_value(&mut ValueBudget::default()).unwrap();
    let header = unsafe { &*control };
    assert_eq!(header.strong_count.load(Ordering::Relaxed), 1);
    for borrow in [checked, encoded] {
        // SAFETY: owner protects the original pair through this acquisition.
        let decoded = unsafe { ComArc::decode_value(&borrow, &mut ValueBudget::default()) }.unwrap();
        assert_eq!(decoded.as_raw(), original);
        assert_eq!(header.strong_count.load(Ordering::Relaxed), 2);
        drop(decoded);
        assert_eq!(header.strong_count.load(Ordering::Relaxed), 1);
    }
    drop(owner);
    assert_eq!(observed.destroyed.load(Ordering::Relaxed), 1);
    assert_eq!(observed.freed.load(Ordering::Relaxed), 1);
}

/// Refusing a field's value/depth budget precedes even a saturated retain.
/// The weak observer distinguishes the original credit from a decoded credit.
#[test]
fn strong_field_preflight_precedes_retain_and_leaves_the_original_credit() {
    use crate::{ComArc, ComValue, ValueBudget, NC_E_OUT_OF_RANGE};

    for (values, depth) in [(0, 1), (1, 0), (1, 1)] {
        let (control, observed) = allocation();
        let view = ComRaw::<IUnknown> { object: control.cast(), vtable: ROOT };
        // SAFETY: this pair transfers the fixture's sole live strong owner.
        let owner = unsafe { ComArc::from_raw(shared_owner(view)) };
        let weak = owner.downgrade();
        let (wire, ()) = owner.encode_value(&mut ValueBudget::default()).unwrap();
        let refused = values == 0 || depth == 0;
        // This single-threaded fixture restores its real count before any drop.
        let header = unsafe { &*control };
        if refused {
            header.strong_count.store(isize::MAX as usize, Ordering::Relaxed);
        }
        // SAFETY: owner still provides the original live pair throughout decoding.
        let result = unsafe { ComArc::<IUnknown>::decode_value(&wire, &mut ValueBudget::new(0, values, depth)) };
        if refused {
            let count = header.strong_count.swap(1, Ordering::Relaxed);
            assert_eq!(count, isize::MAX as usize);
            assert!(matches!(result, Err(NC_E_OUT_OF_RANGE)));
        } else {
            assert_eq!(result.as_ref().unwrap().as_raw(), view);
        }
        drop(owner);
        assert_eq!(observed.destroyed.load(Ordering::Relaxed), usize::from(refused));
        assert_eq!(weak.upgrade().unwrap().is_none(), refused);
        drop(result);
        assert!(weak.upgrade().unwrap().is_none());
        drop(weak);
        assert_eq!(observed.freed.load(Ordering::Relaxed), 1);
    }
}

std::thread_local! {
    /// Deterministic test-only interleaving: consume the original owner after
    /// promotion acquires another, so failed negotiation rolls back the last one.
    pub(super) static RELEASE_OWNER_AFTER_PROMOTION: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Independent observations survive both value destruction and allocation release.
#[derive(Default)]
struct Observations {
    /// Number of concrete value destructors invoked.
    destroyed: AtomicUsize,
    /// Number of allocator callbacks invoked.
    freed: AtomicUsize,
    /// Optional control of when the value destructor returns to the strong releaser.
    destruction_gate: Option<DestructionGate>,
}

/// Test-only rendezvous while the final strong release still holds its implicit weak credit.
struct DestructionGate {
    /// Signals that the strong releaser entered the value destructor.
    entered: Barrier,
    /// Lets the weak releaser finish its observations before destruction completes.
    resume: Barrier,
}
/// A payload with an observable destructor and an owned weak self reference.
struct Value<Weak> {
    /// External counters avoid reading memory after final release.
    observations: Arc<Observations>,
    /// Optional explicit weak owner released from inside value destruction.
    self_weak: Option<Weak>,
}
impl<Weak> Drop for Value<Weak> {
    /// Reentrant weak release must not free the header before this destructor returns.
    fn drop(&mut self) {
        if let Some(gate) = &self.observations.destruction_gate {
            gate.entered.wait();
            gate.resume.wait();
        }
        if let Some(control) = self.self_weak.take() {
            drop(control);
            assert_eq!(self.observations.freed.load(Ordering::SeqCst), 0);
        }
        self.observations.destroyed.fetch_add(1, Ordering::SeqCst);
    }
}
/// Header-first storage remains valid after value destruction until final weak release.
#[repr(C)]
struct Allocation<Lifetime = NcSharedLifetimeState, Weak = crate::ComWeak<IUnknown>> {
    /// Common prefix used without knowing this concrete storage type.
    control: Lifetime,
    /// Destroyed once on final strong release; never dropped by Box<Allocation>.
    value: MaybeUninit<Value<Weak>>,
    /// Allocation-only observer remains available after value destruction.
    observations: Arc<Observations>,
}
/// Converts the fixture's original live allocation pointer to its present form.
fn present<T>(pointer: *mut T) -> NonNull<T> {
    NonNull::new(pointer).expect("fixture allocation is present")
}

/// Calls the private promotion engine and exposes its output in native words.
///
/// # Safety
/// The fixture keeps a genuine weak token and the request live for the call.
unsafe fn upgrade(control: *mut NcSharedLifetimeState, expected: &NcInterfaceId) -> Result<Option<ComRaw<IUnknown>>, NcStatus> {
    unsafe { NcSharedLifetimeState::upgrade(present(control), |header| header.try_cast(expected)) }.map(|pair| pair.map(NonNullComRaw::as_raw))
}

/// Implementation-specific destruction knows the exact value layout.
unsafe extern "C" fn destroy<Lifetime, Weak>(control: *mut c_void) {
    unsafe {
        (*control.cast::<Allocation<Lifetime, Weak>>()).value.assume_init_drop();
    }
}
/// Implementation-specific freeing never runs the concrete value destructor twice.
unsafe extern "C" fn free<Lifetime, Weak>(control: *mut c_void) {
    let allocation = unsafe { Box::from_raw(control.cast::<Allocation<Lifetime, Weak>>()) };
    allocation.observations.freed.fetch_add(1, Ordering::SeqCst);
    drop(allocation);
}
static SHARED_CLASS_TABLE: crate::NcObjectUnknownVTable = crate::NcObjectUnknownVTable::ordinary(concat!(module_path!(), "::Shared"));
static ROOT: &IUnknownVTable = &SHARED_CLASS_TABLE.unknown;

fn shared_owner<T: ComInterface + ?Sized>(view: ComRaw<T>) -> NcRawSharedOwner<T> {
    NcRawSharedOwner { view }
}

/// A real zero-method contract gives erased promotions a distinct valid table identity.
struct AlternateInterface(core::convert::Infallible, core::marker::PhantomData<*mut ()>);
// SAFETY: its complete table is IUnknownVTable with this exact independent identity.
unsafe impl<S: ?Sized> crate::__NcSupportedBy<S> for AlternateInterface {}
unsafe impl crate::ComInterface for AlternateInterface {
    const INTERFACE_ID: NcInterfaceId = NcInterfaceId::new(crate::NcGuid::from_fields(42, 1, 2, [3; 8]), crate::NcAbiDigest::from_static(&[4; 32]));
    const THREADING: crate::NcAbiThreadingMode = crate::NcAbiThreadingMode::LocalOnly;
    type VTable = IUnknownVTable;
}
/// Shared callbacks with the alternate contract's complete immutable identity.
static ALTERNATE_ROOT: IUnknownVTable = IUnknownVTable {
    interface_id: &AlternateInterface::INTERFACE_ID,
};
/// Class data points to one valid root projection without retaining inspection graphs.
static CLASS: NcObjectTypeInfo = NcObjectTypeInfo {
    destroy_value: destroy::<NcSharedLifetimeState, crate::ComWeak<IUnknown>>,
    deallocate: free::<NcSharedLifetimeState, crate::ComWeak<IUnknown>>,
    interfaces: [SHARED_CLASS_TABLE.as_unknown_ptr(), &ALTERNATE_ROOT as *const IUnknownVTable].as_ptr(),
    interface_count: 2,
};
/// Allocates a fully initialized implementation object with one shared owner.
fn allocation() -> (*mut NcSharedLifetimeState, Arc<Observations>) {
    let observations = Arc::new(Observations::default());
    let storage: Box<Allocation> = Box::new(Allocation {
        control: NcSharedLifetimeState::new(&CLASS),
        value: MaybeUninit::new(Value {
            observations: observations.clone(),
            self_weak: None,
        }),
        observations: observations.clone(),
    });
    (Box::into_raw(storage).cast(), observations)
}

/// Downgrade adds one weak to the original allocation and leaves both strong
/// counts untouched. Expired metadata still supports weak facet selection.
#[test]
fn downgrade_uses_the_original_header_only() {
    let (source, source_counts) = allocation();
    let (other, other_counts) = allocation();
    // SAFETY: Both allocations supply one strong reference and matching root storage.
    let source_owner = unsafe { crate::ComArc::<IUnknown>::from_raw(shared_owner(ComRaw { object: source.cast(), vtable: ROOT })) };
    let other_owner = unsafe { crate::ComArc::<IUnknown>::from_raw(shared_owner(ComRaw { object: other.cast(), vtable: ROOT })) };
    let weak = source_owner.downgrade();
    assert_eq!(weak.as_raw().control, source);
    unsafe {
        assert_eq!((*source).strong_count.load(Ordering::Relaxed), 1);
        assert_eq!((*source).weak_count.load(Ordering::Relaxed), 2);
        assert_eq!((*other).strong_count.load(Ordering::Relaxed), 1);
        assert_eq!((*other).weak_count.load(Ordering::Relaxed), 1);
    }
    drop((source_owner, other_owner));
    assert_eq!(source_counts.destroyed.load(Ordering::SeqCst), 1);
    assert_eq!(source_counts.freed.load(Ordering::SeqCst), 0);
    assert_eq!(other_counts.destroyed.load(Ordering::SeqCst), 1);
    assert_eq!(other_counts.freed.load(Ordering::SeqCst), 1);
    let facet = weak.query::<AlternateInterface>().unwrap();
    assert!(weak.same_object(&facet));
    assert!(facet.upgrade().unwrap().is_none());
    drop((weak, facet));
    assert_eq!(source_counts.freed.load(Ordering::SeqCst), 1);
}

/// A shared facet with no callable methods beyond its atomic lifecycle.
enum WorkerShared {}

// SAFETY: the fixture's exact root uses only the common shared callbacks.
unsafe impl<S: ?Sized + Send + Sync> crate::__NcSupportedBy<S> for WorkerShared {}
unsafe impl ComInterface for WorkerShared {
    const INTERFACE_ID: NcInterfaceId = NcInterfaceId::new(
        crate::guid_from_qualified_name("nc.tests.worker_weak"),
        crate::NcAbiDigest::from_static(&[5; 32]),
    );
    const THREADING: crate::NcAbiThreadingMode = crate::NcAbiThreadingMode::Shared;
    type VTable = IUnknownVTable;
}

/// Constructs one real shared owner usable from either release thread.
fn worker_allocation(observed: &Arc<Observations>) -> crate::ComArc<WorkerShared> {
    static WORKER_TABLE: IUnknownVTable = IUnknownVTable {
        interface_id: &WorkerShared::INTERFACE_ID,
    };
    static WORKER_CLASS_TABLE: crate::NcObjectUnknownVTable = crate::NcObjectUnknownVTable::ordinary(concat!(module_path!(), "::WorkerShared"));
    static WORKER_CLASS: NcObjectTypeInfo = NcObjectTypeInfo {
        destroy_value: destroy::<NcSharedLifetimeState, ()>,
        deallocate: free::<NcSharedLifetimeState, ()>,
        interfaces: [WORKER_CLASS_TABLE.as_unknown_ptr(), &WORKER_TABLE as *const IUnknownVTable].as_ptr(),
        interface_count: 2,
    };
    let object = Box::into_raw(Box::new(Allocation::<NcSharedLifetimeState, ()> {
        control: NcSharedLifetimeState::new(&WORKER_CLASS),
        value: MaybeUninit::new(Value {
            observations: observed.clone(),
            self_weak: None,
        }),
        observations: observed.clone(),
    }));
    // SAFETY: the selected table, counter and allocator match this exact
    // initialized storage. The payload contains only worker-safe state.
    unsafe {
        crate::ComArc::<WorkerShared>::from_raw(shared_owner(ComRaw {
            object: object.cast(),
            vtable: &WORKER_TABLE,
        }))
    }
}

#[test]
fn final_shared_weak_frees_the_expired_allocation_on_another_thread() {
    let observed = Arc::new(Observations::default());
    let owner = worker_allocation(&observed);
    let weak = owner.downgrade();
    drop(owner);
    assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
    assert_eq!(observed.freed.load(Ordering::SeqCst), 0);
    std::thread::spawn(move || {
        assert!(weak.upgrade().unwrap().is_none());
        drop(weak);
    })
    .join()
    .unwrap();
    assert_eq!(observed.freed.load(Ordering::SeqCst), 1);
}

/// Expiration is terminal while the implicit weak still protects a running destructor.
#[test]
fn last_explicit_weak_drop_during_destruction_keeps_storage_live() {
    let observed = Arc::new(Observations {
        destruction_gate: Some(DestructionGate {
            entered: Barrier::new(2),
            resume: Barrier::new(2),
        }),
        ..Observations::default()
    });
    let gate = observed.destruction_gate.as_ref().unwrap();
    let owner = worker_allocation(&observed);
    let weak = owner.downgrade();
    let strong_releaser = std::thread::spawn(move || drop(owner));

    gate.entered.wait();
    let promotion = weak.upgrade();
    drop(weak);
    let destroyed_before_resume = observed.destroyed.load(Ordering::SeqCst);
    let freed_before_resume = observed.freed.load(Ordering::SeqCst);
    gate.resume.wait();
    strong_releaser.join().unwrap();

    assert!(matches!(promotion, Ok(None)));
    assert_eq!(destroyed_before_resume, 0);
    assert_eq!(freed_before_resume, 0);
    assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
    assert_eq!(observed.freed.load(Ordering::SeqCst), 1);
}

/// Two real explicit weak release paths contend without fixing which performs the final free.
#[test]
fn concurrent_explicit_weak_releases_free_once() {
    let observed = Arc::new(Observations::default());
    let owner = worker_allocation(&observed);
    let first = owner.downgrade();
    let second = first.clone();
    drop(owner);
    assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
    assert_eq!(observed.freed.load(Ordering::SeqCst), 0);

    let start = Barrier::new(2);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            start.wait();
            drop(first);
        });
        start.wait();
        drop(second);
    });

    assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
    assert_eq!(observed.freed.load(Ordering::SeqCst), 1);
}

static BOX_CLASS_TABLE: crate::NcObjectUnknownVTable = crate::NcObjectUnknownVTable::ordinary(concat!(module_path!(), "::Boxed"));
static BOX_ROOT: &IUnknownVTable = &BOX_CLASS_TABLE.unknown;

/// A distinct boxed projection with the same owner and backing.
static BOX_ALTERNATE_ROOT: IUnknownVTable = IUnknownVTable {
    interface_id: &AlternateInterface::INTERFACE_ID,
};

/// Canonical metadata for the single-interface boxed fixture.
static BOX_CLASS: NcObjectTypeInfo = NcObjectTypeInfo {
    destroy_value: destroy::<NcBoxedLifetimeState, ()>,
    deallocate: free::<NcBoxedLifetimeState, ()>,
    interfaces: [BOX_CLASS_TABLE.as_unknown_ptr()].as_ptr(),
    interface_count: 1,
};

/// The projection fixture also exposes an alternate exact interface.
static BOX_PROJECTION_CLASS: NcObjectTypeInfo = NcObjectTypeInfo {
    interfaces: [BOX_CLASS_TABLE.as_unknown_ptr(), &BOX_ALTERNATE_ROOT as *const IUnknownVTable].as_ptr(),
    interface_count: 2,
    ..BOX_CLASS
};

/// Allocates a boxed value without reinterpreting or mutating shared ownership.
fn boxed_allocation() -> (*mut NcBoxedLifetimeState, Arc<Observations>) {
    boxed_allocation_with_type_info(&BOX_CLASS)
}

/// Allocates the same concrete payload with its matching implementation metadata.
fn boxed_allocation_with_type_info(type_info: &'static NcObjectTypeInfo) -> (*mut NcBoxedLifetimeState, Arc<Observations>) {
    let observations = Arc::new(Observations::default());
    let storage: Box<Allocation<NcBoxedLifetimeState, ()>> = Box::new(Allocation {
        control: NcBoxedLifetimeState::new(type_info),
        value: MaybeUninit::new(Value {
            observations: observations.clone(),
            self_weak: None,
        }),
        observations: observations.clone(),
    });
    (Box::into_raw(storage).cast(), observations)
}

/// Value lifetime ends independently of weak storage, including destructor-owned weak tokens.
#[test]
fn final_strong_drops_value_before_final_weak_frees_storage() {
    let (control, observations) = allocation();
    unsafe {
        (*control).weak_retain();
        (*control.cast::<Allocation>()).value.assume_init_mut().self_weak = Some(crate::ComWeak::from_raw(crate::NcSharedWeakRaw { control }));
        (*control).weak_retain(); // External weak reference survives destruction.
        assert_eq!((*control).retain(), 2);
        assert_eq!(NcSharedLifetimeState::release(present(control)), 1);
        assert_eq!(NcSharedLifetimeState::release(present(control)), 0);
        assert_eq!(observations.destroyed.load(Ordering::SeqCst), 1);
        assert_eq!(observations.freed.load(Ordering::SeqCst), 0);
        assert_eq!(upgrade(control, &crate::IUNKNOWN_INTERFACE_ID).unwrap(), None);
        (*control).weak_retain(); // Expired weak references can still be cloned.
        NcSharedLifetimeState::weak_release(present(control));
        NcSharedLifetimeState::weak_release(present(control));
    }
    assert_eq!(observations.freed.load(Ordering::SeqCst), 1);
}

/// Dropping the only explicit weak in the destructor leaves the implicit weak
/// to free storage after the destructor completes.
#[test]
fn final_strong_frees_after_destructor_releases_its_sole_weak() {
    let (control, observed) = allocation();
    // SAFETY: the sole strong owner keeps the initialized value live. Move
    // exactly one newly retained weak into it before consuming the strong owner.
    unsafe {
        (*control).weak_retain();
        (*control.cast::<Allocation>()).value.assume_init_mut().self_weak = Some(crate::ComWeak::from_raw(crate::NcSharedWeakRaw { control }));
        assert_eq!((*control).weak_count.load(Ordering::Relaxed), 2);
        assert_eq!(NcSharedLifetimeState::release(present(control)), 0);
    }
    // The independent observers survive the allocation. Value::drop checked
    // that dropping the only explicit weak did not free the header early.
    assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
    assert_eq!(observed.freed.load(Ordering::SeqCst), 1);
}

/// An expired query returns its own count while leaving strong count zero.
#[test]
fn expired_query_retains_a_second_weak_owner() {
    let (control, observed) = allocation();
    // SAFETY: the shared fixture has one strong owner. Retain one weak reference
    // and move it into ComWeak before releasing that strong owner.
    let source = unsafe {
        (*control).weak_retain();
        let source = crate::ComWeak::<IUnknown>::from_raw(crate::NcSharedWeakRaw { control });
        NcSharedLifetimeState::release(present(control));
        source
    };
    assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
    assert_eq!(observed.freed.load(Ordering::SeqCst), 0);
    // SAFETY: source retains the genuine shared header through both loads.
    assert_eq!(unsafe { (*control).strong_count.load(Ordering::Relaxed) }, 0);
    assert_eq!(unsafe { (*control).weak_count.load(Ordering::Relaxed) }, 1);

    let same = core::mem::ManuallyDrop::new(source.query::<IUnknown>().unwrap());
    assert!(source.same_object(&*same));
    // SAFETY: source anchors the header and the same-exact view owns one extra credit.
    assert_eq!(unsafe { (*control).strong_count.load(Ordering::Relaxed) }, 0);
    assert_eq!(unsafe { (*control).weak_count.load(Ordering::Relaxed) }, 2);
    drop(core::mem::ManuallyDrop::into_inner(same));

    // Delay automatic drop until the additional count is confirmed. If query
    // omitted its retain, a failed check can unwind with only source releasing.
    let selected = core::mem::ManuallyDrop::new(source.query::<AlternateInterface>().unwrap());
    assert!(source.same_object(&*selected));
    // SAFETY: source still anchors the header.
    assert_eq!(unsafe { (*control).strong_count.load(Ordering::Relaxed) }, 0);
    assert_eq!(unsafe { (*control).weak_count.load(Ordering::Relaxed) }, 2);
    // The exact root is always available through the same control after expiration.
    let root = selected.query::<IUnknown>().unwrap();
    assert!(root.same_object(&source));
    assert_eq!(unsafe { (*control).weak_count.load(Ordering::Relaxed) }, 3);
    drop(root);
    // A different revision of the original IID still uses general exact lookup.
    struct StaleAlternate(AlternateInterface);
    // SAFETY: This distinct revision declares local access from every source.
    unsafe impl<S: ?Sized> crate::__NcSupportedBy<S> for StaleAlternate {}
    unsafe impl ComInterface for StaleAlternate {
        const INTERFACE_ID: NcInterfaceId = NcInterfaceId::new(AlternateInterface::IID, crate::NcAbiDigest::from_static(&[5; 32]));
        const THREADING: crate::NcAbiThreadingMode = crate::NcAbiThreadingMode::LocalOnly;
        type VTable = IUnknownVTable;
    }
    assert!(matches!(selected.query::<StaleAlternate>(), Err(status) if status == crate::NC_E_ABI_VERSION));
    assert_eq!(unsafe { (*control).weak_count.load(Ordering::Relaxed) }, 2);
    drop(source);
    assert_eq!(observed.freed.load(Ordering::SeqCst), 0);
    // SAFETY: selected now holds the confirmed last explicit weak count.
    assert_eq!(unsafe { (*control).weak_count.load(Ordering::Relaxed) }, 1);
    assert!(selected.upgrade().unwrap().is_none());
    drop(core::mem::ManuallyDrop::into_inner(selected));
    assert_eq!(observed.freed.load(Ordering::SeqCst), 1);
}

/// Promotion/query failures do not leak counts, and successes each transfer one owner.
#[test]
fn checked_projection_balances_all_ownership_paths() {
    let (control, observations) = allocation();
    let wrong = NcInterfaceId::new(crate::IID_IUNKNOWN, crate::NcAbiDigest::from_static(&[0; 32]));
    unsafe {
        (*control).weak_retain();
        assert_eq!(upgrade(control, &wrong).unwrap_err(), crate::NC_E_ABI_VERSION);
        assert_eq!((*control).retain(), 2);
        assert_eq!(NcSharedLifetimeState::release(present(control)), 1);
        let promoted = upgrade(control, &crate::IUNKNOWN_INTERFACE_ID).unwrap().unwrap();
        assert_eq!(NcSharedLifetimeState::release(present(promoted.object.cast())), 1);
        assert_eq!((*control).try_cast(&crate::IUNKNOWN_INTERFACE_ID).unwrap(), NonNull::from(ROOT));
        assert_eq!((*control).strong_count.load(Ordering::Relaxed), 1);
        assert_eq!(NcSharedLifetimeState::release(present(control)), 0);
        assert_eq!(upgrade(control, &wrong).unwrap(), None);
        NcSharedLifetimeState::weak_release(present(control));
    }
    assert_eq!(observations.destroyed.load(Ordering::SeqCst), 1);
    assert_eq!(observations.freed.load(Ordering::SeqCst), 1);
}

/// Erasure moves the incoming credit to the original allocation's `IUnknown` vtable,
/// even when the incoming view is a different interface and no retain is possible.
#[test]
fn erased_factory_uses_slot_zero_without_retaining() {
    let (control, observed) = allocation();
    unsafe {
        let header = &*control;
        header.strong_count.store(isize::MAX as usize, Ordering::Relaxed);
        let input = crate::NcRawSharedOwner {
            view: ComRaw {
                object: control.cast(),
                vtable: &ALTERNATE_ROOT,
            },
        };
        let result = crate::NcFactoryResult::__nc_from_validated_raw(input);
        let owner = result.__nc_complete_erased().unwrap();
        assert_eq!(owner.as_raw().object, control.cast());
        assert_eq!(owner.as_raw().vtable, ROOT as *const _);
        assert_eq!(header.strong_count.load(Ordering::Relaxed), isize::MAX as usize);
        header.strong_count.store(1, Ordering::Relaxed);
        drop(owner);
    }
    assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
    assert_eq!(observed.freed.load(Ordering::SeqCst), 1);
}

/// Output rejection and borrowed acquisition balance weak counts without promotion.
#[test]
fn checked_weak_transport_balances_tokens_before_and_after_destruction() {
    use crate::{ComValue, NcSharedWeakRaw, ValueBudget, ComWeak};
    let (control, observed) = allocation();
    // SAFETY: this fixture owns the initial strong reference and retains one
    // explicit weak owner across both iterations and final value destruction.
    unsafe {
        (*control).weak_retain();
    }
    for expired in [false, true] {
        // SAFETY: the explicit weak owner keeps this header readable throughout.
        let before = unsafe { (*control).weak_count.load(Ordering::Relaxed) };
        unsafe {
            (*control).weak_retain();
        }
        // SAFETY: transfer the additional weak token with intentionally wrong T.
        assert_eq!(
            unsafe { crate::testing::try_weak_from_raw::<crate::INcBytesAbi>(NcSharedWeakRaw { control: control.cast() }) }.unwrap_err(),
            crate::NC_E_NOINTERFACE
        );
        assert_eq!(unsafe { (*control).weak_count.load(Ordering::Relaxed) }, before);
        // SAFETY: the source provides a live header; acquisition adds only one weak owner.
        let weak_borrow = unsafe { crate::testing::weak_borrow_from_raw::<IUnknown>(NcSharedWeakRaw { control }) }.unwrap();
        let acquired = unsafe { ComWeak::<IUnknown>::decode_value(&weak_borrow, &mut ValueBudget::default()) }.unwrap();
        assert_eq!(unsafe { (*control).weak_count.load(Ordering::Relaxed) }, before + 1);
        assert_eq!(unsafe { (*control).strong_count.load(Ordering::Relaxed) }, if expired { 0 } else { 1 });
        drop(acquired);
        assert_eq!(unsafe { (*control).weak_count.load(Ordering::Relaxed) }, before);
        // A rejected conversion neither acquires nor releases the caller's token.
        assert_eq!(
            unsafe { ComWeak::<IUnknown>::decode_value(&weak_borrow, &mut ValueBudget::new(0, 0, 0)) }.unwrap_err(),
            crate::NC_E_OUT_OF_RANGE
        );
        assert_eq!(unsafe { (*control).weak_count.load(Ordering::Relaxed) }, before);
        if !expired {
            unsafe {
                NcSharedLifetimeState::release(present(control));
            }
        }
    }
    // SAFETY: release the final explicit weak owner; no header reads follow.
    unsafe {
        NcSharedLifetimeState::weak_release(present(control));
    }
    assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
    assert_eq!(observed.freed.load(Ordering::SeqCst), 1);
}

/// The arithmetic helper fails before mutation; the external non-unwinding entry aborts.
#[test]
fn count_exhaustion_never_wraps_or_changes_the_counter() {
    let count = AtomicUsize::new(isize::MAX as usize);
    assert_eq!(retain(&count), None);
    assert_eq!(retain(&AtomicUsize::new(0)), None);
    assert_eq!(count.load(Ordering::Relaxed), isize::MAX as usize);
}

/// Exact projection keeps the sole owner and its allocation live.
#[test]
fn borrowed_box_queries_share_identity_and_preserve_the_owner() {
    let (control, observed) = boxed_allocation_with_type_info(&BOX_PROJECTION_CLASS);
    // SAFETY: this fixture transfers the initialized sole owner with its exact root table.
    let mut owner = unsafe { crate::ComBox::<IUnknown>::from_raw(ComRaw { object: control.cast(), vtable: BOX_ROOT }) };
    let raw = owner.as_raw();
    {
        let projection = owner.query_ref::<AlternateInterface>().unwrap();
        assert!(projection.same_object(owner.as_com_ref()));
        assert_eq!(projection.as_raw().vtable, &BOX_ALTERNATE_ROOT as *const _);
        assert!(matches!(owner.query_ref::<crate::INcBytesAbi>(), Err(crate::NC_E_NOINTERFACE)));
    }
    {
        let mut mutable = owner.query_mut::<AlternateInterface>().unwrap();
        assert_eq!(mutable.as_com_mut().as_raw().object, raw.object);
        assert_eq!(mutable.as_raw().vtable, &BOX_ALTERNATE_ROOT as *const _);
    }
    assert_eq!(owner.as_raw(), raw);
    assert_eq!(observed.destroyed.load(Ordering::SeqCst), 0);
    drop(owner);
    assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
    assert_eq!(observed.freed.load(Ordering::SeqCst), 1);
}

/// Both policies keep their typed prefixes and common four-word metadata.
#[test]
fn policy_headers_keep_metadata_first_and_have_expected_sizes() {
    use core::mem::{align_of, offset_of, size_of};
    let word = size_of::<usize>();
    assert_eq!(size_of::<NcSharedLifetimeState>(), 3 * word);
    assert_eq!(size_of::<NcBoxedLifetimeState>(), word);
    assert_eq!(align_of::<NcSharedLifetimeState>(), align_of::<usize>());
    assert_eq!(align_of::<NcBoxedLifetimeState>(), align_of::<usize>());
    assert_eq!(size_of::<IUnknownVTable>(), word);
    let guid = size_of::<crate::NcGuid>();
    assert_eq!(size_of::<crate::NcObjectUnknownVTable>(), 3 * word + guid);
    assert_eq!(offset_of!(crate::NcObjectUnknownVTable, unknown), 0);
    assert_eq!(offset_of!(crate::NcObjectUnknownVTable, type_id), word);
    assert_eq!(offset_of!(crate::NcObjectUnknownVTable, schema), word + guid);
    assert_eq!(offset_of!(crate::NcObjectUnknownVTable, schema_len), 2 * word + guid);
    assert_eq!(size_of::<NcObjectTypeInfo>(), 4 * word);
    assert_eq!(offset_of!(NcObjectTypeInfo, destroy_value), 0);
    assert_eq!(offset_of!(NcObjectTypeInfo, deallocate), word);
    assert_eq!(offset_of!(NcObjectTypeInfo, interfaces), 2 * word);
    assert_eq!(offset_of!(NcObjectTypeInfo, interface_count), 3 * word);
    assert_eq!(offset_of!(NcSharedLifetimeState, type_info), 0);
    assert_eq!(offset_of!(NcSharedLifetimeState, strong_count), word);
    assert_eq!(offset_of!(NcSharedLifetimeState, weak_count), 2 * word);
    assert_eq!(offset_of!(NcBoxedLifetimeState, type_info), 0);
}

/// Deallocation is immediate after destruction when no observer survives.
#[test]
fn either_policy_frees_without_an_extra_weak_only_phase() {
    let (shared, shared_observed) = allocation();
    let (boxed, boxed_observed) = boxed_allocation();
    // SAFETY: each fixture transfers its one matching owner exactly once.
    unsafe {
        assert_eq!(NcSharedLifetimeState::release(present(shared)), 0);
        NcBoxedLifetimeState::release(present(boxed));
    }
    for observed in [shared_observed, boxed_observed] {
        assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
        assert_eq!(observed.freed.load(Ordering::SeqCst), 1);
    }
}

/// One identity table works with both ownership contracts.
#[test]
fn root_identity_is_independent_of_ownership() {
    let (shared, shared_observed) = allocation();
    let (boxed, boxed_observed) = boxed_allocation();
    let pair = ComRaw { object: shared.cast(), vtable: ROOT };
    let owner = unsafe { crate::ComArc::<IUnknown>::from_raw(shared_owner(pair)) };
    let boxed = unsafe { crate::ComBox::<IUnknown>::from_raw(ComRaw { object: boxed.cast(), vtable: BOX_ROOT }) };
    // The callable signatures agree, while the fixture classes retain their own identities.
    assert_eq!(unsafe { *(*owner.as_raw().vtable).interface_id }, IUnknown::INTERFACE_ID);
    assert_eq!(unsafe { *(*boxed.as_raw().vtable).interface_id }, IUnknown::INTERFACE_ID);
    assert_ne!(owner.com_typeid(), boxed.com_typeid());
    drop((owner, boxed));
    for observed in [shared_observed, boxed_observed] {
        assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
        assert_eq!(observed.freed.load(Ordering::SeqCst), 1);
    }
}

/// Both shared acquisition paths can take the final count and release it.
#[test]
fn shared_retain_and_promotion_can_take_the_last_count() {
    let limit = isize::MAX as usize;
    for operation in ["retain", "promotion"] {
        let (control, observed) = allocation();
        // SAFETY: this fixture owns the live shared allocation. A real explicit
        // weak anchors promotion. The synthetic counts stay inside this test.
        let (acquired, full, after_release) = unsafe {
            let header = &*control;
            header.weak_retain();
            header.strong_count.store(limit - 1, Ordering::Relaxed);

            let acquired = match operation {
                "retain" => (*control).retain() != 0,
                _ => matches!(
                    upgrade(control, &IUnknown::INTERFACE_ID),
                    Ok(Some(pair)) if pair.is_present() && pair.object == control.cast()
                ),
            };
            let full = header.strong_count.load(Ordering::Relaxed);
            let after_release = if acquired && full == limit {
                NcSharedLifetimeState::release(present(control));
                Some(header.strong_count.load(Ordering::Relaxed))
            } else {
                None
            };

            // Restore the real strong count before teardown or any assertion.
            header.strong_count.store(1, Ordering::Relaxed);
            NcSharedLifetimeState::release(present(control));
            NcSharedLifetimeState::weak_release(present(control));
            (acquired, full, after_release)
        };
        assert!(acquired, "{operation}");
        assert_eq!(full, limit, "{operation}");
        assert_eq!(after_release, Some(limit - 1), "{operation}");
        assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1, "{operation}");
        assert_eq!(observed.freed.load(Ordering::SeqCst), 1, "{operation}");
    }
}

/// Two concurrent acquisitions cannot both claim the final available credit.
#[test]
fn shared_counter_contenders_claim_the_last_credit_once() {
    let limit = isize::MAX as usize;
    let count = AtomicUsize::new(limit - 1);
    let start = std::sync::Barrier::new(2);
    let outcomes = std::thread::scope(|scope| {
        let take = || {
            start.wait();
            retain(&count)
        };
        let first = scope.spawn(take);
        let second = scope.spawn(take);
        [first.join().unwrap(), second.join().unwrap()]
    });
    assert_eq!(outcomes.iter().filter(|result| **result == Some(limit)).count(), 1);
    assert_eq!(outcomes.iter().filter(|result| result.is_none()).count(), 1);
    assert_eq!(count.load(Ordering::Relaxed), limit);
}

/// The public u32 diagnostic stays nonzero when the private count can grow
/// past u32::MAX. Both the acquisition decision and release report use the
/// actual prefix callbacks on one initialized implementation allocation.
#[test]
#[cfg(target_pointer_width = "64")]
fn shared_diagnostics_cap_without_losing_owners() {
    let cap = u32::MAX as usize;
    let (control, observed) = allocation();
    let raw = crate::ComRaw::<IUnknown> { object: control.cast(), vtable: ROOT };
    // SAFETY: one real strong owner keeps this fixture live. The synthetic
    // counts are private to this test and are restored before final teardown.
    let (first, second, full, remaining) = unsafe {
        let header = &*control;
        header.strong_count.store(cap, Ordering::Relaxed);
        let first = crate::testing::clone_shared_from_raw::<IUnknown>(shared_owner(raw).as_raw_shared_borrow())
            .into_raw()
            .view;
        let second = crate::testing::clone_shared_from_raw::<IUnknown>(shared_owner(raw).as_raw_shared_borrow())
            .into_raw()
            .view;
        let full = header.strong_count.load(Ordering::Relaxed);
        let remaining = NcSharedLifetimeState::release(present(control));
        // All synthetic references are raw. Restore the sole real owner's
        // count, which also discards any acquisitions the test could not use.
        header.strong_count.store(1, Ordering::Relaxed);
        NcSharedLifetimeState::release(present(control));
        (first, second, full, remaining)
    };
    assert_eq!(first, raw);
    assert_eq!(second, raw);
    assert_eq!(full, cap + 2);
    assert_eq!(remaining, u32::MAX);
    assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
    assert_eq!(observed.freed.load(Ordering::SeqCst), 1);
}

/// The shared prefix acquires the last available strong owner and reports it.
#[test]
fn shared_prefix_retain_at_last_available_count() {
    let (control, observed) = allocation();
    let limit = isize::MAX as usize;
    // SAFETY: one real owner keeps the fresh allocation live. This thread
    // restores the private synthetic count before the real owner releases it.
    let (diagnostic, full, remaining, balanced) = unsafe {
        let header = &*control;
        header.strong_count.store(limit - 1, Ordering::Relaxed);
        let diagnostic = (*control).retain();
        let full = header.strong_count.load(Ordering::Relaxed);
        let remaining = NcSharedLifetimeState::release(present(control));
        let balanced = header.strong_count.load(Ordering::Relaxed);
        header.strong_count.store(1, Ordering::Relaxed);
        NcSharedLifetimeState::release(present(control));
        (diagnostic, full, remaining, balanced)
    };
    assert_eq!(diagnostic, limit.min(u32::MAX as usize) as u32);
    assert_eq!(full, limit);
    assert_eq!(remaining, (limit - 1).min(u32::MAX as usize) as u32);
    assert_eq!(balanced, limit - 1);
    assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
    assert_eq!(observed.freed.load(Ordering::SeqCst), 1);
}

/// Checked owner operations can take the final credit without wrapping or aborting.
#[test]
fn checked_owner_operations_consume_only_their_declared_credits() {
    use crate::{ComArc, NC_E_OUT_OF_RANGE};

    let (control, observed) = allocation();
    // SAFETY: the fixture transfers its first owner with the exact class table.
    let owner = unsafe { ComArc::<IUnknown>::from_raw(shared_owner(ComRaw { object: control.cast(), vtable: ROOT })) };
    // SAFETY: this test is the only observer of its private synthetic counts.
    // Restore the real counts before allowing normal cleanup.
    let header = unsafe { &*control };
    let limit = isize::MAX as usize;
    header.strong_count.store(limit - 1, Ordering::Relaxed);
    let last = owner.try_clone().unwrap();
    assert_eq!(owner.try_clone().unwrap_err(), NC_E_OUT_OF_RANGE);
    let last = last.into_interface::<AlternateInterface>().unwrap();
    assert_eq!(last.as_raw().vtable, &ALTERNATE_ROOT as *const _);
    assert_eq!(header.strong_count.load(Ordering::Relaxed), limit);
    header.strong_count.store(2, Ordering::Relaxed);
    drop(last);

    header.weak_count.store(limit - 1, Ordering::Relaxed);
    let weak = owner.try_downgrade().unwrap();
    assert_eq!(owner.try_downgrade().unwrap_err(), NC_E_OUT_OF_RANGE);
    assert_eq!(weak.try_clone().unwrap_err(), NC_E_OUT_OF_RANGE);
    assert_eq!(header.weak_count.load(Ordering::Relaxed), limit);
    header.weak_count.store(limit - 1, Ordering::Relaxed);
    let other = weak.try_clone().unwrap();
    assert_eq!(header.weak_count.load(Ordering::Relaxed), limit);
    header.weak_count.store(3, Ordering::Relaxed);
    drop((weak, other, owner));
    assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
    assert_eq!(observed.freed.load(Ordering::SeqCst), 1);
}

/// Shared retain, weak clone and promotion terminate at capacity.
#[test]
#[cfg(not(miri))]
fn shared_counter_exhaustion_cannot_unwind_to_its_caller() {
    const CHILD: &str = "NC_TEST_SHARED_COUNTER_EXHAUSTION";
    if let Ok(operation) = std::env::var(CHILD) {
        let (control, _) = allocation();
        if operation == "strong-retain" {
            // SAFETY: The child owns this allocation and only the selected
            // callback sees its stand-in count. The process exits on this path.
            unsafe {
                (*control).strong_count.store(isize::MAX as usize, Ordering::Relaxed);
                (*control).retain();
            }
            std::process::exit(97);
        }
        let promotion = operation == "promotion";
        assert!(promotion || operation == "weak-clone");
        // SAFETY: this fresh allocation has one strong owner. The child keeps
        // it and one genuine weak until process exit. Nothing sees the stand-ins
        // except the selected acquisition operation.
        let weak = unsafe {
            let header = &*control;
            header.weak_retain();
            let count = if promotion { &header.strong_count } else { &header.weak_count };
            count.store(isize::MAX as usize, Ordering::Relaxed);
            crate::ComWeak::<IUnknown>::from_raw(crate::NcSharedWeakRaw { control })
        };
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if promotion {
                drop(weak.upgrade());
            } else {
                drop(weak.clone());
            }
        }));
        std::process::exit(97);
    }
    for operation in ["strong-retain", "weak-clone", "promotion"] {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "lifetime::tests::shared_counter_exhaustion_cannot_unwind_to_its_caller",
                "--nocapture",
            ])
            .env(CHILD, operation)
            .output()
            .unwrap();
        assert!(!output.status.success(), "{operation}");
        assert_ne!(output.status.code(), Some(97), "{operation}: exhaustion unwound or returned");
        assert!(
            std::string::String::from_utf8_lossy(&output.stderr).contains("COM lifetime counter exhausted"),
            "{operation}"
        );
        #[cfg(unix)]
        {
            use std::os::unix::process::ExitStatusExt;
            assert_eq!(output.status.signal(), Some(6), "{operation}");
        }
    }
}

/// The internal selector accepts an independent interface request and must
/// balance the acquired strong reference on either lookup outcome.
#[test]
fn raw_promotion_balances_success_and_negotiation_errors() {
    use crate::NC_E_NOINTERFACE;
    let (control, observed) = allocation();
    let missing = crate::INcBytesAbi::INTERFACE_ID;
    unsafe {
        (*control).weak_retain();
        assert_eq!(upgrade(control, &missing).unwrap_err(), NC_E_NOINTERFACE);
        assert_eq!((*control).retain(), 2);
        assert_eq!(NcSharedLifetimeState::release(present(control)), 1);
        let out = upgrade(control, &AlternateInterface::INTERFACE_ID).unwrap().unwrap();
        assert_eq!((*control).retain(), 3);
        assert_eq!(NcSharedLifetimeState::release(present(control)), 2);
        assert_eq!(crate::testing::validate_interface(out), Err(NC_E_NOINTERFACE));
        assert_eq!(crate::testing::validate_interface(out.cast::<AlternateInterface>()), Ok(()));
        assert_eq!(crate::testing::release_shared(shared_owner(out)), 1);
        assert_eq!(NcSharedLifetimeState::release(present(control)), 0);
        assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
        assert_eq!(upgrade(control, &missing).unwrap(), None);
        NcSharedLifetimeState::weak_release(present(control));
    }
    assert_eq!(observed.freed.load(Ordering::SeqCst), 1);
}

/// A permitted owner-release schedule makes failed promotion's rollback the
/// final strong release. Weak-to-self cleanup cannot free its retained shell.
#[test]
fn failed_promotion_rollback_destroys_the_final_owner() {
    for requested in [
        crate::INcBytesAbi::INTERFACE_ID,
        NcInterfaceId::new(crate::IID_IUNKNOWN, crate::NcAbiDigest::from_static(&[0; 32])),
    ] {
        let (control, observed) = allocation();
        unsafe {
            (*control).weak_retain();
            (*control.cast::<Allocation>()).value.assume_init_mut().self_weak = Some(crate::ComWeak::from_raw(crate::NcSharedWeakRaw { control }));
            (*control).weak_retain();
            RELEASE_OWNER_AFTER_PROMOTION.with(|release| release.set(true));
            let expected = if requested.iid == crate::IID_IUNKNOWN {
                crate::NC_E_ABI_VERSION
            } else {
                crate::NC_E_NOINTERFACE
            };
            assert_eq!(upgrade(control, &requested).unwrap_err(), expected);
            assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
            assert_eq!(observed.freed.load(Ordering::SeqCst), 0);
            assert_eq!((*control).strong_count.load(Ordering::Relaxed), 0);
            assert_eq!((*control).weak_count.load(Ordering::Relaxed), 1);
            assert_eq!(upgrade(control, &requested).unwrap(), None);
            NcSharedLifetimeState::weak_release(present(control));
        }
        assert_eq!(observed.freed.load(Ordering::SeqCst), 1);
    }
}

mod from_raw;

// These tests isolate Acquire fences. Miri models them, while ThreadSanitizer
// can report races on accesses ordered solely by a fence.
#[cfg(miri)]
mod ordering;
