//! Unique boxed owners and receiver-bound borrows through generated ABI calls.
#[allow(unused_imports, unused_macros)]
mod test_contracts {
    include!(concat!(env!("OUT_DIR"), "/test_contracts.rs"));
}
use neocogi_com_sdk::{
    __ComBoxedInner, com_object, BoxBorrow, ComBox, ComExclusiveObject, ComInterface, ComMut, ComObject, ComOption, ComArc, ComRef, IUnknown, IUnknownVTable, NcStatus,
    NC_E_BUSY, NC_E_INVALID_ARG,
};
use std::ffi::c_void;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};

extern crate self as fixture_exclusive_com;
test_contracts::exclusive_com!();
// Independent revisions deliberately share an IID and negotiate by signature.
extern crate self as fixture_exclusive_com_other_revision;
test_contracts::exclusive_com_other_revision!();

#[com_object(interfaces(IValue, ITransferCell), ownership = exclusive)]
/// Test value with external destruction observations.
struct Value {
    /// Plain state exposed through the owner's shared and exclusive borrows.
    value: u32,
    /// Counts concrete value destruction without owning the value.
    #[com_persist(skip)]
    drops: Arc<AtomicUsize>,
}
impl IValue for Value {
    fn value(&self) -> Result<u32, NcStatus> {
        Ok(self.value)
    }
    fn set(&mut self, value: u32) -> Result<(), NcStatus> {
        self.value = value;
        Ok(())
    }
}
impl ITransferCell for Value {
    fn value(&self) -> Result<u32, NcStatus> {
        IValue::value(self)
    }
    fn set(&mut self, value: u32) -> Result<(), NcStatus> {
        IValue::set(self, value)
    }
}
impl Drop for Value {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}

fn value() -> Value {
    Value {
        value: 42,
        drops: Arc::new(AtomicUsize::new(0)),
    }
}

thread_local! {
    /// Distinguishes copied dispatch from identical promoted constants on this thread.
    static COPIED_VALUE_CALLS: Cell<usize> = const { Cell::new(0) };
}
/// Forwards the exact generated checked call while observing use of copied dispatch.
unsafe extern "C" fn copied_value_call(object: *mut core::ffi::c_void, output: *mut u32) -> NcStatus {
    COPIED_VALUE_CALLS.set(COPIED_VALUE_CALLS.get() + 1);
    // SAFETY: this matching Value allocation/output satisfies the original thunk's contract.
    unsafe { (IValueVtblFor::<Value>::VTABLE.value)(object, output) }
}
/// An equivalent method table with observable forwarding, rather than pointer aliases.
static COPIED_VALUE_TABLE: IValueVTable = IValueVTable {
    value: copied_value_call,
    ..IValueVtblFor::<Value>::VTABLE
};
/// The supplied revision is stale only in its final byte; all method storage is valid.
static STALE_VALUE_DIGEST: [u8; 32] = {
    // SAFETY: generated interface identity has permanent initialized digest bytes.
    let mut bytes = unsafe { *IValueAbi::INTERFACE_ID.abi_signature.as_digest().unwrap() };
    bytes[31] ^= 1;
    bytes
};
/// Exact IID with an intentionally different expected contract revision.
static STALE_VALUE_ID: neocogi_com_sdk::NcInterfaceId =
    neocogi_com_sdk::NcInterfaceId::new(IValueAbi::INTERFACE_ID.iid, neocogi_com_sdk::NcAbiDigest::from_static(&STALE_VALUE_DIGEST));
/// Matching Value entry points with stale incoming identity for raw rejection tests.
static STALE_VALUE_TABLE: IValueVTable = IValueVTable {
    unknown: neocogi_com_sdk::IUnknownVTable { interface_id: &STALE_VALUE_ID },
    ..COPIED_VALUE_TABLE
};

/// Transfers a genuine Value owner into its equivalent noncanonical table.
fn copied_value_owner(state: Value) -> ComBox<IValueAbi> {
    let expected = state.value;
    let raw = ComBox::<IValueAbi>::new(state).into_raw();
    assert_ne!(raw.vtable, &COPIED_VALUE_TABLE as *const _);
    // SAFETY: object, threading, identity and methods match this concrete Value.
    // Move its existing sole owner; the copied table and implementation code are static.
    let owner: ComBox<IValueAbi> = unsafe {
        ComBox::from_raw(neocogi_com_sdk::ComRaw {
            object: raw.object,
            vtable: &COPIED_VALUE_TABLE,
        })
    };
    let calls = COPIED_VALUE_CALLS.get();
    assert_eq!(owner.value(), Ok(expected));
    assert_eq!(COPIED_VALUE_CALLS.get(), calls + 1);
    owner
}

/// Box borrows expose the pair required for method dispatch.
#[test]
fn borrowed_box_is_one_two_word_dispatch_view() {
    let owner = ComBox::<IValueAbi>::new(value());
    let borrow = owner.as_com_ref();
    assert_eq!(core::mem::size_of_val(&borrow.as_raw()), 2 * core::mem::size_of::<usize>());
    assert_eq!(borrow.value(), Ok(42));
}

/// A borrowed worker runs only inside the owner's scope; a later owning
/// handoff can move that same value independently and destroy it on the worker.
#[test]
fn thread_safe_owner_and_scoped_borrows_preserve_lifetime() {
    let state = value();
    let drops = state.drops.clone();
    let mut owner = ComBox::<IValueAbi>::new(state);
    std::thread::scope(|scope| {
        let borrow = owner.as_com_ref();
        let first = scope.spawn(move || borrow.value());
        let second = scope.spawn(move || borrow.value());
        assert_eq!(first.join().unwrap(), Ok(42));
        assert_eq!(second.join().unwrap(), Ok(42));
    });
    std::thread::scope(|scope| {
        let mut borrow = owner.as_com_mut();
        scope.spawn(move || borrow.set(53)).join().unwrap().unwrap();
    });
    assert_eq!(owner.value(), Ok(53));
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    std::thread::spawn(move || drop(owner)).join().unwrap();
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

/// Use the standard option combinators when checking a delivered value.
fn rust_option<T>(value: ComOption<T>) -> Option<T> {
    value.into()
}

#[test]
fn owner_and_borrowed_handles_are_two_words() {
    assert_eq!(size_of::<ComBox<IUnknown>>(), 2 * size_of::<usize>());
    assert_eq!(size_of::<Option<ComBox<IUnknown>>>(), 2 * size_of::<usize>());
    assert_eq!(size_of::<ComRef<'_, IUnknown>>(), 2 * size_of::<usize>());
    assert_eq!(size_of::<ComMut<'_, IUnknown>>(), 2 * size_of::<usize>());
}

#[com_object(IContainer, ownership = exclusive)]
/// The receiver's borrow governs its ordinary owned state.
struct Container {
    /// The only strong owner, transferred into this field by insert.
    #[com_persist(skip)]
    child: Option<ComBox<IValueAbi>>,
}
impl IContainer for Container {
    /// A rejected child drops from the implementation local.
    fn insert(&mut self, child: ComBox<IValueAbi>, reject: bool) -> Result<(), NcStatus> {
        // Inspect through the sender's selected table even on rejection.
        assert!(child.value().is_ok());
        if reject {
            return Err(NC_E_INVALID_ARG);
        }
        self.child = Some(child);
        Ok(())
    }
    fn store(&mut self, child: ComBox<IValueAbi>) -> Result<(), NcStatus> {
        self.child = Some(child);
        Ok(())
    }
    fn store_and_read(&mut self, child: ComBox<IValueAbi>) -> Result<ComOption<ComRef<'_, IValueAbi>>, NcStatus> {
        self.child = Some(child);
        Ok(self.child.as_ref().map(ComBox::as_com_ref).into())
    }
    fn visit_input<R>(&self, child: ComBox<IValueAbi>, callback: impl for<'borrow> FnOnce(Result<ComOption<ComRef<'borrow, IValueAbi>>, NcStatus>) -> R) -> R {
        callback(Ok(ComOption::Some(child.as_com_ref())))
    }
    /// The returned child keeps this receiver borrowed after native return.
    fn child(&self) -> Result<ComOption<ComRef<'_, IValueAbi>>, NcStatus> {
        Ok(self.child.as_ref().map(ComBox::as_com_ref).into())
    }
    /// The returned child keeps this receiver exclusively borrowed.
    fn child_mut(&mut self) -> Result<ComOption<ComMut<'_, IValueAbi>>, NcStatus> {
        Ok(self.child.as_mut().map(ComBox::as_com_mut).into())
    }
    fn child_read(&mut self) -> Result<ComOption<ComRef<'_, IValueAbi>>, NcStatus> {
        Ok(self.child.as_ref().map(ComBox::as_com_ref).into())
    }
    fn remove(&mut self) -> Result<(), NcStatus> {
        self.child = None;
        Ok(())
    }
}

#[test]
fn abi_container_transfer_and_removal_preserve_exclusive_ownership() {
    let mut container = ComBox::<IContainerAbi>::new(Container { child: None });
    assert!(matches!(container.child().unwrap(), ComOption::None));
    let state = value();
    let drops = state.drops.clone();
    let child = ComBox::<IValueAbi>::new(state);
    let original = child.as_raw();
    container.insert(child, false).unwrap();

    let first = rust_option(container.child().unwrap());
    let second = rust_option(container.child().unwrap());
    assert_eq!(first.unwrap().as_raw(), original);
    assert!(first.unwrap().same_object(second.unwrap()));
    let mut child = rust_option(container.child_mut().unwrap()).unwrap();
    std::thread::scope(|scope| {
        let mut borrow = child.as_com_mut();
        scope.spawn(move || borrow.set(57)).join().unwrap().unwrap();
    });
    assert_eq!(child.value(), Ok(57));
    assert_eq!(rust_option(container.child_read().unwrap()).unwrap().value(), Ok(57));
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    container.remove().unwrap();
    assert!(matches!(container.child_mut().unwrap(), ComOption::None));
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

/// Copies of the same child borrow use one signed interface and retain its lifetime.
#[test]
fn copied_child_borrow_retains_identity() {
    let child = ComBox::<IValueAbi>::new(value());
    let mut owner = ComBox::<IContainerAbi>::new(Container { child: Some(child) });
    let first = rust_option(owner.child().unwrap());
    let second = rust_option(owner.child().unwrap());
    let copied = first;
    assert!(first.unwrap().same_object(copied.unwrap()));
    assert_eq!(first.unwrap().as_raw(), copied.unwrap().as_raw());

    std::thread::scope(|scope| {
        let worker = scope.spawn(move || first.unwrap().value());
        assert_eq!(copied.unwrap().value(), Ok(42));
        assert_eq!(worker.join().unwrap(), Ok(42));
        assert_eq!(second.unwrap().value(), Ok(42));
    });
    let writer = rust_option(owner.child_mut().unwrap());
    assert_eq!(writer.unwrap().set(57), Ok(()));
    let read = rust_option(owner.child_read().unwrap());
    assert_eq!(read.unwrap().value(), Ok(57));
    let mut moved = owner;
    assert_eq!(moved.remove(), Ok(()));
}

#[com_object(IDerivedExclusiveChild, ownership = exclusive)]
/// Stores one child reachable from either view of the same receiver.
struct DerivedExclusiveChild {
    /// The borrow source's sole owned child.
    #[com_persist(skip)]
    child: ComBox<IValueAbi>,
}

impl IExclusiveChild for DerivedExclusiveChild {
    fn child_read(&mut self) -> Result<ComOption<ComRef<'_, IValueAbi>>, NcStatus> {
        Ok(ComOption::Some(self.child.as_com_ref()))
    }

    fn child_visit<R>(&mut self, callback: impl for<'borrow> FnOnce(Result<ComOption<ComMut<'borrow, IValueAbi>>, NcStatus>) -> R) -> R {
        callback(Ok(ComOption::Some(self.child.as_com_mut())))
    }
}

impl IDerivedExclusiveChild for DerivedExclusiveChild {
    fn reset(&mut self) -> Result<(), NcStatus> {
        self.child.set(0)
    }
}

/// The declaring marker consumes a reborrow of the derived borrow through its base prefix.
#[test]
fn derived_mutable_borrow_uses_inherited_ordinary_and_scoped_results() {
    let child = ComBox::<IValueAbi>::new(value());
    let mut owner = ComBox::<IDerivedExclusiveChildAbi>::new(DerivedExclusiveChild { child });
    let mut derived = owner.as_com_mut();
    let read = rust_option(derived.child_read().unwrap());
    std::thread::scope(|scope| scope.spawn(move || assert_eq!(read.unwrap().value(), Ok(42))).join().unwrap());
    derived.reset().unwrap();
    assert_eq!(rust_option(derived.child_read().unwrap()).unwrap().value(), Ok(0));

    let written = IExclusiveChildAbi::with_child_visit(derived.as_com_mut(), |child| {
        let mut child = rust_option(child).unwrap();
        std::thread::scope(|scope| scope.spawn(move || child.set(73)).join().unwrap())
    });
    assert_eq!(written, Ok(Ok(())));
    assert_eq!(rust_option(derived.child_read().unwrap()).unwrap().value(), Ok(73));
    derived.reset().unwrap();
    assert_eq!(rust_option(derived.child_read().unwrap()).unwrap().value(), Ok(0));

    let expected = owner.query_ref::<IExclusiveChildAbi>().unwrap().as_raw();
    let mut base: ComBox<IExclusiveChildAbi> = owner.upcast();
    assert_eq!(base.as_raw(), expected);
    assert_eq!(rust_option(base.child_read().unwrap()).unwrap().value(), Ok(0));
}

/// A status-only move and ordinary or scoped borrows use the same transfer.
#[test]
fn moved_inputs_support_receiver_and_scoped_borrows() {
    let mut container = ComBox::<IContainerAbi>::new(Container { child: None });
    let first = value();
    let first_drops = first.drops.clone();
    let child = copied_value_owner(first);
    let identity = child.as_raw();
    assert_eq!(identity, child.query_ref::<IValueAbi>().unwrap().as_raw());
    container.store(child).unwrap();
    assert_eq!(rust_option(container.child().unwrap()).unwrap().as_raw(), identity);

    let next = value();
    let next_drops = next.drops.clone();
    let child = ComBox::<IValueAbi>::new(next);
    let identity = child.as_raw();
    let borrow = rust_option(container.store_and_read(child).unwrap());
    assert_eq!(borrow.unwrap().as_raw(), identity);
    assert_eq!(borrow.unwrap().value(), Ok(42));
    assert_eq!(first_drops.load(Ordering::SeqCst), 1);
    assert_eq!(next_drops.load(Ordering::SeqCst), 0);

    // The scoped visit borrows a local owner only until its continuation ends.
    // See implementation_local_borrow_ends_before_moved_input_drops in proof/ComProof/BorrowExamples.lean.
    let local = value();
    let local_drops = local.drops.clone();
    let child = ComBox::<IValueAbi>::new(local);
    assert_eq!(
        IContainerAbi::with_visit_input(container.as_com_ref(), child, |borrow| {
            let borrow = rust_option(borrow).unwrap();
            assert_eq!(local_drops.load(Ordering::SeqCst), 0);
            borrow.value().unwrap()
        }),
        Ok(42)
    );
    assert_eq!(local_drops.load(Ordering::SeqCst), 1);
    drop(container);
    assert_eq!(next_drops.load(Ordering::SeqCst), 1);
}

/// Construction publishes the selected table and preserves the initialized value.
#[test]
fn boxed_construction_publishes_the_canonical_table() {
    let mut state = value();
    let drops = state.drops.clone();
    state.value = 17;
    let mut owner: ComBox<IValueAbi> = ComBox::new(state);
    let selected = owner.query_ref::<IValueAbi>().unwrap();
    assert_eq!(selected.as_raw(), owner.as_raw());
    assert_eq!(selected.value(), Ok(17));
    owner.as_com_mut().set(19).unwrap();
    assert_eq!(owner.value(), Ok(19));
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(owner);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

/// Ordinary fields retain moved values even on implementation failure.
struct Pair {
    values: Option<[ComBox<IValueAbi>; 2]>,
    calls: Rc<Cell<usize>>,
    /// Makes the mutable borrow of a valid receiver return NC_E_BUSY.
    reject_mutable_borrow: bool,
}

impl Pair {
    fn owner(reject_mutable_borrow: bool) -> (ComBox<IPairAbi>, Rc<Cell<usize>>) {
        let calls = Rc::new(Cell::new(0));
        // SAFETY: the concrete layout and table are declared by the impls below.
        let owner = unsafe {
            __ComBoxedInner::into_exclusive(Self {
                values: None,
                calls: calls.clone(),
                reject_mutable_borrow,
            })
        };
        (owner, calls)
    }
}

// SAFETY: this fixture uses typed boxed storage, one local owner and the
// matching generated IPair table.
unsafe impl ComObject for Pair {
    const UNKNOWN_VTABLE: &'static neocogi_com_sdk::NcObjectUnknownVTable =
        &neocogi_com_sdk::NcObjectUnknownVTable::ordinary(concat!(module_path!(), "::Pair"));
    const VTABLES: &'static [*const IUnknownVTable] = &[Self::UNKNOWN_VTABLE.as_unknown_ptr(), &IPairVtblFor::<Self>::VTABLE.unknown];

    unsafe fn borrow_abi_ref<'a>(object: core::ptr::NonNull<c_void>) -> Result<&'a Self, NcStatus> {
        // SAFETY: the receiver points to this boxed implementation's exact storage.
        unsafe { __ComBoxedInner::<Self>::borrow_ref(object) }
    }
}

// SAFETY: only the fixture's sole owner provides access to its initialized value.
unsafe impl ComExclusiveObject for Pair {
    unsafe fn borrow_abi_mut<'a>(object: core::ptr::NonNull<c_void>) -> Result<&'a mut Self, NcStatus> {
        // SAFETY: the receiver grants exclusive access to this boxed layout.
        let target = unsafe { __ComBoxedInner::<Self>::borrow_mut(object) }?;
        if target.reject_mutable_borrow {
            return Err(NC_E_BUSY);
        }
        Ok(target)
    }
}

impl IPair for Pair {
    fn offer(&mut self, left: ComBox<IValueAbi>, retain: bool, right: ComBox<IValueAbi>) -> Result<u32, NcStatus> {
        self.calls.set(self.calls.get() + 1);
        assert_eq!(left.value(), Ok(17));
        assert_eq!(right.value(), Ok(33));
        if retain {
            self.values = Some([left, right]);
        }
        Err(neocogi_com_sdk::NC_OK)
    }
}

#[com_object(IPair, ownership = exclusive)]
/// Forwards ordinary owners in the authored argument order.
struct ForwardPair {
    inner: ComBox<IPairAbi>,
}

impl IPair for ForwardPair {
    fn offer(&mut self, left: ComBox<IValueAbi>, retain: bool, right: ComBox<IValueAbi>) -> Result<u32, NcStatus> {
        self.inner.offer(left, retain, right)
    }
}

/// Both thunks preserve the supplied callable table. After an error,
/// each owner drops in the call or stays in the implementation until it drops.
/// Boxed.owner_action_requires_idle in proof/ComProof/Boxed.lean covers the move's precondition.
#[test]
fn forwarded_owners_drop_or_remain_stored_after_error() {
    for retain in [false, true] {
        let (inner, _) = Pair::owner(false);
        let mut pair = ComBox::<IPairAbi>::new(ForwardPair { inner });
        let mut left = value();
        left.value = 17;
        let left_drops = left.drops.clone();
        let mut right = value();
        right.value = 33;
        let right_drops = right.drops.clone();
        let left = copied_value_owner(left);
        let right = ComBox::<IValueAbi>::new(right);
        let copied_calls = COPIED_VALUE_CALLS.get();
        assert_eq!(pair.offer(left, retain, right), Err(NC_E_INVALID_ARG));
        assert_eq!(COPIED_VALUE_CALLS.get(), copied_calls + 1);
        assert_eq!(left_drops.load(Ordering::SeqCst), usize::from(!retain));
        assert_eq!(right_drops.load(Ordering::SeqCst), usize::from(!retain));
        drop(pair);
        assert_eq!(left_drops.load(Ordering::SeqCst), 1);
        assert_eq!(right_drops.load(Ordering::SeqCst), 1);
    }
}

/// Typed boxed parameters drop on any failure before method entry, including
/// a scalar decode error and a real refusal to borrow the receiver.
#[test]
fn boxed_inputs_drop_on_early_rejection() {
    for (copied, busy, expected) in [(2, false, NC_E_INVALID_ARG), (0, true, NC_E_BUSY)] {
        let (mut pair, calls) = Pair::owner(busy);
        let raw = pair.as_com_mut().as_raw();
        let left = value();
        let left_drops = left.drops.clone();
        let right = value();
        let right_drops = right.drops.clone();
        let mut output = 17;
        // SAFETY: the receiver and output are live and each box is a genuine
        // independent owner. The thunk checks the copied boolean's raw byte.
        let status = unsafe { ((*raw.vtable).offer)(raw.object, copied_value_owner(left), copied, copied_value_owner(right), &mut output) };
        assert_eq!(status, expected);
        assert_eq!(output, 17);
        assert_eq!(left_drops.load(Ordering::SeqCst), 1);
        assert_eq!(right_drops.load(Ordering::SeqCst), 1);
        assert_eq!(calls.get(), 0);
    }
}

/// The checked import reads the incoming table during the call and dispatches
/// through the implementation's table after the local copy is gone.
#[test]
fn checked_box_import_dispatches_after_the_incoming_table_expires() {
    let state = value();
    let drops = state.drops.clone();
    let owner = ComBox::<IValueAbi>::new(state);
    let original = owner.as_raw();
    let calls = COPIED_VALUE_CALLS.get();
    let owner = {
        let table = IValueVTable {
            unknown: IUnknownVTable { interface_id: &IValueAbi::INTERFACE_ID },
            ..COPIED_VALUE_TABLE
        };
        let mut proposal = owner.into_raw();
        proposal.vtable = &table;
        // SAFETY: This moves the sole initialized owner of Value. The stack
        // table has the exact identity and stays readable during import. The
        // allocation supplies the permanent table and its signed permissions.
        unsafe { ComBox::<IValueAbi>::try_from_raw(proposal) }.unwrap()
    };

    assert_eq!(owner.as_raw(), original);
    assert_eq!(owner.value(), Ok(42));
    assert_eq!(COPIED_VALUE_CALLS.get(), calls);
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(owner);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

/// A raw producer checks its proposed input before entering a typed method.
#[test]
fn checked_box_import_rejects_incomplete_and_stale_pairs() {
    use neocogi_com_sdk::{ComRaw, NC_E_ABI_VERSION, NC_E_POINTER};
    for half in [
        ComRaw {
            object: std::ptr::dangling_mut(),
            vtable: std::ptr::null(),
        },
        ComRaw {
            object: std::ptr::null_mut(),
            vtable: std::ptr::dangling(),
        },
    ] {
        // SAFETY: an incomplete pair transfers nothing and neither address is dereferenced.
        assert_eq!(unsafe { ComBox::<IValueAbi>::try_from_raw(half) }.unwrap_err(), NC_E_POINTER);
    }
    let state = value();
    let drops = state.drops.clone();
    let mut raw = ComBox::<IValueAbi>::new(state).into_raw();
    raw.vtable = &STALE_VALUE_TABLE;
    // SAFETY: the original allocation transfers one sole owner; the stale table is readable.
    assert_eq!(unsafe { ComBox::<IValueAbi>::try_from_raw(raw) }.unwrap_err(), NC_E_ABI_VERSION);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

/// Failed consuming interface selection also returns the original allocation,
/// so a convenience wrapper cannot accidentally discard a rejected ancestor.
#[test]
fn rejected_owner_query_returns_the_same_live_owner() {
    let state = value();
    let drops = state.drops.clone();
    let owner = copied_value_owner(state);
    let original = owner.as_raw();
    let (status, owner) = owner.query::<IContainerAbi>().unwrap_err();
    assert_eq!(status, neocogi_com_sdk::NC_E_NOINTERFACE);
    assert_eq!(owner.as_raw(), original);
    assert_eq!(owner.value(), Ok(42));
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    std::thread::spawn(move || drop(owner)).join().unwrap();
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

/// Each exact projection uses the selected alternate table and the sole owner
/// still destroys the allocation exactly once.
#[test]
fn identity_projections_preserve_cached_table_and_destroy_once() {
    let state = value();
    let drops = state.drops.clone();
    let mut owner = copied_value_owner(state);
    let original = owner.as_raw();
    let copied_calls = COPIED_VALUE_CALLS.get();
    let shared = owner.query_ref::<IValueAbi>().unwrap();
    assert_eq!(shared.as_raw(), original);
    assert_eq!(shared.value(), Ok(42));
    let borrow = BoxBorrow::from_box(&owner);
    assert_eq!(borrow.project::<IValueAbi>().unwrap().as_com_ref().value(), Ok(42));
    let mut exclusive = owner.query_mut::<IValueAbi>().unwrap();
    assert_eq!(exclusive.as_raw(), original);
    exclusive.set(57).unwrap();
    assert_eq!(exclusive.as_com_ref().value(), Ok(57));
    assert_eq!(COPIED_VALUE_CALLS.get(), copied_calls + 3);

    let mut owner = owner.query::<IValueAbi>().unwrap();
    assert_eq!(owner.as_raw(), original);
    owner.set(59).unwrap();
    assert_eq!(owner.value(), Ok(59));
    assert_eq!(COPIED_VALUE_CALLS.get(), copied_calls + 4);
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(owner);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

/// Comparing only GUIDs would incorrectly allow this revision to bypass lookup.
#[test]
fn owner_projection_checks_the_complete_revision_before_reusing_a_table() {
    let owner = copied_value_owner(value());
    let original = owner.as_raw();
    assert_eq!(IValueAbi::INTERFACE_ID.iid, IValueOtherRevisionAbi::INTERFACE_ID.iid);
    let (status, owner) = owner.query::<IValueOtherRevisionAbi>().unwrap_err();
    assert_eq!(status, neocogi_com_sdk::NC_E_ABI_VERSION);
    assert_eq!(owner.as_raw(), original);
    assert_eq!(owner.value(), Ok(42));
}

#[com_object(interfaces(), ownership = exclusive)]
#[repr(align(128))]
/// Generic over-aligned state exercises typed exclusive allocation.
struct AlignedBox<T: 'static> {
    /// The implementation takes the concrete payload out during destruction.
    marker: Option<T>,
    /// Observes the payload after the implementation's destructor runs.
    dropped: Arc<std::sync::Mutex<Option<(usize, T)>>>,
}
impl<T> Drop for AlignedBox<T> {
    fn drop(&mut self) {
        let misalignment = self as *const _ as usize % 128;
        *self.dropped.lock().unwrap() = self.marker.take().map(|marker| (misalignment, marker));
    }
}

/// Implementation-local storage preserves alignment and drops the exact payload.
#[test]
fn generic_exclusive_storage_preserves_alignment() {
    let dropped = Arc::new(std::sync::Mutex::new(None));
    let owner: ComBox<IUnknown> = ComBox::new(AlignedBox {
        marker: Some(29u32),
        dropped: dropped.clone(),
    });
    assert_eq!(owner.as_raw().object as usize % 128, 0);
    assert_eq!(*dropped.lock().unwrap(), None);
    drop(owner);
    assert_eq!(*dropped.lock().unwrap(), Some((0, 29)));
}

/// Borrowed projections preserve identity and reject an unrelated table or revision.
#[test]
fn borrowed_interface_queries_preserve_identity_and_errors() {
    let mut owner = ComBox::<IValueAbi>::new(value());
    let projection = owner.query_ref::<IValueAbi>().unwrap();
    assert_eq!(projection.as_raw(), owner.as_raw());
    assert_eq!(projection.value(), Ok(42));
    let mut edit = owner.as_com_mut();
    assert_eq!(edit.set(53), Ok(()));
    let projection = edit.as_com_ref();
    std::thread::scope(|scope| {
        scope.spawn(move || assert_eq!(projection.value(), Ok(53))).join().unwrap();
    });
    assert!(matches!(owner.query_ref::<IContainerAbi>(), Err(neocogi_com_sdk::NC_E_NOINTERFACE)));
    assert!(matches!(owner.query_ref::<IValueOtherRevisionAbi>(), Err(neocogi_com_sdk::NC_E_ABI_VERSION)));
    assert!(matches!(owner.query_mut::<IContainerAbi>(), Err(neocogi_com_sdk::NC_E_NOINTERFACE)));
    assert!(matches!(owner.query_mut::<IValueOtherRevisionAbi>(), Err(neocogi_com_sdk::NC_E_ABI_VERSION)));
    assert_eq!(owner.value(), Ok(53));
}

/// Boxed projections use the selected identities while keeping one unique owner.
#[test]
fn generated_exclusive_projections_use_identity_prefix() {
    let state = value();
    let drops = state.drops.clone();
    let interface = ComBox::<IValueAbi>::new(state);
    let root = interface.query_ref::<IUnknown>().unwrap();
    assert!(root.same_object(interface.as_com_ref()));
    // SAFETY: the box keeps both table identities readable.
    unsafe {
        assert_eq!(*(*root.as_raw().vtable).interface_id, IUnknown::INTERFACE_ID);
        assert_eq!(*(*interface.as_raw().vtable).unknown.interface_id, IValueAbi::INTERFACE_ID);
    }
    drop(interface);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

#[com_object(ITransferCell, ownership = exclusive)]
/// A Cell proves transfer support does not require shared access.
struct TransferCell(std::cell::Cell<u32>);

impl ITransferCell for TransferCell {
    fn value(&self) -> Result<u32, NcStatus> {
        Ok(self.0.get())
    }

    fn set(&mut self, value: u32) -> Result<(), NcStatus> {
        self.0.set(value);
        Ok(())
    }
}

#[com_object(ISharedParent, ownership = exclusive)]
/// The parent keeps the signed Shared owner while providing a Send-only view.
struct SharedParent {
    #[com_persist(skip)]
    child: ComBox<IValueAbi>,
}

impl ISharedParent for SharedParent {
    fn exchange(&mut self, child: ComBox<IValueAbi>) -> Result<ComBox<IValueAbi>, NcStatus> {
        Ok(std::mem::replace(&mut self.child, child))
    }

    fn child(&self) -> Result<ComRef<'_, ITransferCellAbi>, NcStatus> {
        self.child.query_ref::<ITransferCellAbi>()
    }
}

/// Input, result and borrowed-child slots preserve their declared permissions.
#[test]
fn shared_boxed_slots_keep_exact_owners_and_signed_threading() {
    use neocogi_com_sdk::idl_metadata::MethodType;
    use neocogi_com_sdk::{NC_ABI_PASSING_COM_BOX_IN, NC_ABI_PASSING_COM_BOX_OUT, NC_ABI_THREADING_THREAD_SAFE};

    let method = ISharedParentAbi::METHOD_DESCRIPTORS[0];
    assert_eq!(method.param_count, 1);
    // SAFETY: this generated descriptor supplies its exact static parameter.
    let input = unsafe { &*method.params };
    assert_eq!(input.passing.tag, NC_ABI_PASSING_COM_BOX_IN);
    assert_eq!(input.passing.threading, NC_ABI_THREADING_THREAD_SAFE);
    assert_eq!(method.returns.passing.tag, NC_ABI_PASSING_COM_BOX_OUT);
    assert_eq!(method.returns.passing.threading, NC_ABI_THREADING_THREAD_SAFE);
    assert_eq!(input.ty.interface, IValueAbi::INTERFACE_ID);
    assert_eq!(method.returns.ty.interface, IValueAbi::INTERFACE_ID);
    let metadata = ISharedParentAbi::IDL_INTERFACE;
    assert_eq!(metadata.methods[0].parameters[0].ty, MethodType::ExclusiveObject(IValueAbi::INTERFACE_ID.iid));
    assert_eq!(metadata.methods[0].returns, MethodType::ExclusiveObject(IValueAbi::INTERFACE_ID.iid));
    assert_eq!(metadata.names.interface(IValueAbi::INTERFACE_ID.iid).unwrap().0, IValueAbi::IDL_INTERFACE.identity);

    let old_state = value();
    let old_drops = old_state.drops.clone();
    let old: ComBox<IValueAbi> = ComBox::new(old_state);
    let raw = old.as_raw();
    let mut parent: ComBox<ISharedParentAbi> = ComBox::new(SharedParent { child: old });
    assert_eq!(parent.child().unwrap().value(), Ok(42));
    let mut next_state = value();
    next_state.value = 73;
    let next_drops = next_state.drops.clone();
    let old = parent.exchange(ComBox::new(next_state)).unwrap();
    assert_eq!(old.as_raw(), raw);
    assert_eq!(parent.child().unwrap().value(), Ok(73));
    std::thread::spawn(move || assert_eq!(old.value(), Ok(42))).join().unwrap();
    assert_eq!(old_drops.load(Ordering::SeqCst), 1);
    assert_eq!(next_drops.load(Ordering::SeqCst), 0);
    drop(parent);
    assert_eq!(next_drops.load(Ordering::SeqCst), 1);
}

#[com_object(ILocalLock, ownership = exclusive)]
/// The owner keeps a non-Send lock guard on its acquiring thread.
struct LocalLock(#[com_persist(skip)] std::sync::MutexGuard<'static, u32>);

impl ILocalLock for LocalLock {
    fn value(&self) -> Result<u32, NcStatus> {
        Ok(*self.0)
    }
}

#[test]
fn boxed_transfer_and_sharing_follow_independent_implementation_evidence() {
    let mut owner = ComBox::<ITransferCellAbi>::new(TransferCell(std::cell::Cell::new(7)));
    std::thread::scope(|scope| {
        let mut borrow = owner.as_com_mut();
        scope.spawn(move || borrow.set(42)).join().unwrap().unwrap();
    });
    assert_eq!(std::thread::spawn(move || owner.value()).join().unwrap(), Ok(42));

    static LOCK: std::sync::Mutex<u32> = std::sync::Mutex::new(19);
    let owner = ComBox::<ILocalLockAbi>::new(LocalLock(LOCK.lock().unwrap()));
    std::thread::scope(|scope| {
        let read = owner.as_com_ref();
        assert_eq!(scope.spawn(move || read.value()).join().unwrap(), Ok(19));
    });
    drop(owner);
    assert_eq!(*LOCK.try_lock().unwrap(), 19);
}

#[com_object(IGuardedCell)]
/// The local implementation borrows the state that owns its replaceable child.
struct GuardedCell {
    #[com_persist(skip)]
    state: RefCell<GuardedState>,
}

/// The guarded parent state and the separately allocated child it owns.
struct GuardedState {
    child: Option<ComBox<ITransferCellAbi>>,
}

impl IGuardedCell for GuardedCell {
    fn replace(&self, child: ComBox<ITransferCellAbi>) -> Result<(), NcStatus> {
        let Ok(mut field) = self.state.try_borrow_mut() else {
            return Err(NC_E_BUSY);
        };
        let old = field.child.replace(child);
        drop(field);
        drop(old);
        Ok(())
    }

    fn child_mut<R>(&self, callback: impl for<'borrow> FnOnce(Result<ComOption<ComMut<'borrow, ITransferCellAbi>>, NcStatus>) -> R) -> R {
        match self.state.try_borrow_mut() {
            Ok(mut field) => {
                let mut child = field.child.as_mut().map(ComBox::as_com_mut);
                callback(Ok(child.as_mut().map(ComMut::as_com_mut).into()))
            }
            Err(_) => callback(Err(NC_E_BUSY)),
        }
    }
}

/// The callback reborrows the guarded child. Its worker joins before the parent
/// guard ends, and a reentrant replacement drops the incoming owner.
#[test]
fn scoped_mutable_result_holds_field_guard_through_joined_worker() {
    let implementation = ::neocogi_com_sdk::ComArc::<IGuardedCellAbi>::new(GuardedCell {
        state: RefCell::new(GuardedState { child: None }),
    });
    assert_eq!(IGuardedCellAbi::with_child_mut(implementation.as_com_ref(), |borrow| assert!(matches!(borrow, ComOption::None))), Ok(()));

    let first = value();
    let drops = first.drops.clone();
    let mut child = ComBox::<IValueAbi>::new(first);
    let initiator = std::thread::current().id();
    std::thread::scope(|scope| {
        let mut borrow = child.query_mut::<ITransferCellAbi>().unwrap();
        scope.spawn(move || borrow.set(43)).join().unwrap().unwrap();
    });
    let child = child.query::<ITransferCellAbi>().unwrap();
    let first = child.as_raw();
    implementation.replace(child).unwrap();

    let second = value();
    let rejected_drops = second.drops.clone();
    let second = ComBox::<ITransferCellAbi>::new(second);
    IGuardedCellAbi::with_child_mut(implementation.as_com_ref(), |borrow| {
        let mut borrow = rust_option(borrow).unwrap();
        assert_eq!(std::thread::current().id(), initiator);
        assert_eq!(borrow.as_raw(), first);
        assert_eq!(borrow.value(), Ok(43));
        assert_eq!(implementation.replace(second), Err(NC_E_BUSY));
        assert_eq!(rejected_drops.load(Ordering::SeqCst), 1);
        assert!(matches!(IGuardedCellAbi::with_child_mut(implementation.as_com_ref(), |_| ()), Err(NC_E_BUSY)));
        std::thread::scope(|scope| {
            let mut borrow = borrow.as_com_mut();
            scope.spawn(move || borrow.set(84)).join().unwrap().unwrap();
        });
        assert_eq!(borrow.value(), Ok(84));
    })
    .unwrap();
    assert_eq!(
        IGuardedCellAbi::with_child_mut(implementation.as_com_ref(), |borrow| rust_option(borrow).unwrap().value()),
        Ok(Ok(84))
    );
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    let replacement = value();
    let replacement_drops = replacement.drops.clone();
    implementation.replace(ComBox::new(replacement)).unwrap();
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    assert_eq!(replacement_drops.load(Ordering::SeqCst), 0);
    drop(implementation);
    assert_eq!(replacement_drops.load(Ordering::SeqCst), 1);
}

#[com_object(interfaces(ISameAllocationBorrow, ISharedRead))]
struct SameAllocation {
    #[com_persist(skip)]
    owner: Arc<Mutex<Option<ComArc<ISharedReadAbi>>>>,
    value: u32,
}
impl ISharedRead for SameAllocation {
    fn value(&self) -> Result<u32, NcStatus> {
        Ok(self.value)
    }
}
impl ISameAllocationBorrow for SameAllocation {
    fn shared_view<R>(&self, visit: impl for<'borrow> FnOnce(Result<ComOption<ComRef<'borrow, ISharedReadAbi>>, NcStatus>) -> R) -> R {
        let owner = self.owner.lock().unwrap();
        visit(Ok(owner.as_ref().map(ComArc::as_com_ref).into()))
    }
}

#[test]
fn local_receiver_returns_a_borrow_of_an_independently_owned_facet() {
    let owner_slot = Arc::new(Mutex::new(None));
    let shared = ComArc::<ISharedReadAbi>::new(SameAllocation { owner: owner_slot.clone(), value: 42 });
    let local = shared.query::<ISameAllocationBorrowAbi>().unwrap();
    let weak = shared.downgrade();
    let exact_shared = shared.as_raw();
    *owner_slot.lock().unwrap() = Some(shared);

    let invoking_thread = std::thread::current().id();
    let raw_local = local.as_raw();
    assert_eq!(
        ISameAllocationBorrowAbi::with_shared_view(local.as_com_ref(), |borrow| {
            let borrow = rust_option(borrow).unwrap();
            assert_eq!(std::thread::current().id(), invoking_thread);
            let raw_borrow = borrow.as_raw();
            assert_eq!(raw_borrow, exact_shared);
            assert_eq!(raw_borrow.object, raw_local.object);
            assert_ne!(raw_borrow.vtable.cast::<c_void>(), raw_local.vtable.cast::<c_void>());
            std::thread::scope(|scope| {
                scope
                    .spawn(move || {
                        assert_ne!(std::thread::current().id(), invoking_thread);
                        borrow.value().unwrap()
                    })
                    .join()
                    .unwrap()
            })
        }),
        Ok(42),
    );

    let retained_owner = owner_slot.lock().unwrap().take().unwrap();
    drop(retained_owner);
    assert!(weak.upgrade().unwrap().is_some());
    drop(local);
    assert!(weak.upgrade().unwrap().is_none());
}

#[com_object(IChildFacets)]
struct ChildFacets(#[com_persist(skip)] ComBox<IValueAbi>);
impl IChildFacets for ChildFacets {
    fn shared_child(&self) -> Result<ComRef<'_, IValueAbi>, NcStatus> {
        Ok(self.0.as_com_ref())
    }

    fn transfer_child(&self) -> Result<ComRef<'_, ITransferCellAbi>, NcStatus> {
        self.0.query_ref()
    }
}

#[test]
fn local_shared_owner_borrows_two_interfaces_from_one_boxed_child() {
    let child = ComBox::<IValueAbi>::new(value());
    let original = child.as_raw();
    let receiver = ComArc::<IChildFacetsAbi>::new(ChildFacets(child));
    let shared = receiver.shared_child();
    let transfer = receiver.transfer_child();

    assert_eq!(shared.unwrap().as_raw(), original);
    assert_eq!(shared.unwrap().as_raw().object, transfer.unwrap().as_raw().object);
    assert_ne!(shared.unwrap().as_raw().object, receiver.as_raw().object);
    assert_ne!(shared.unwrap().as_raw().vtable.cast::<c_void>(), transfer.unwrap().as_raw().vtable.cast::<c_void>());
    assert_eq!(transfer.unwrap().value(), Ok(42));
    std::thread::scope(|scope| {
        assert_eq!(scope.spawn(move || shared.unwrap().value()).join().unwrap(), Ok(42));
    });
    assert_eq!(transfer.unwrap().value(), Ok(42));
}

#[com_object(interfaces(IMutableRelay, ISharedRelay))]
#[derive(Default)]
struct Relay {
    /// Borrowed throughout each shared delivery so its caller can observe the callback's extent.
    #[com_persist(skip)]
    delivery: Rc<RefCell<()>>,
}

impl IMutableRelay for Relay {
    fn relay_mut<R>(&self, input: ComMut<'_, IValueAbi>, deliver: impl for<'borrow> FnOnce(Result<ComOption<ComMut<'borrow, IValueAbi>>, NcStatus>) -> R) -> R {
        deliver(Ok(ComOption::Some(input)))
    }
}

impl ISharedRelay for Relay {
    fn relay_read<R>(&self, input: ComRef<'_, IValueAbi>, deliver: impl for<'borrow> FnOnce(Result<ComOption<ComRef<'borrow, IValueAbi>>, NcStatus>) -> R) -> R {
        let _active = self.delivery.borrow();
        deliver(Ok(ComOption::Some(input)))
    }
}

/// An implementation can provide its incoming argument to another generated scoped call.
#[com_object(ISharedRelay)]
struct ForwardingRelay(ComArc<ISharedRelayAbi>);

impl ISharedRelay for ForwardingRelay {
    fn relay_read<R>(&self, input: ComRef<'_, IValueAbi>, deliver: impl for<'b> FnOnce(Result<ComOption<ComRef<'b, IValueAbi>>, NcStatus>) -> R) -> R {
        // An inner success delivers its optional borrow while the source is live.
        // A failure leaves the outer continuation available to report status.
        let mut deliver = Some(deliver);
        let result = ISharedRelayAbi::with_relay_read(self.0.as_com_ref(), input, |view| deliver.take().unwrap()(Ok(view)));
        match result {
            Ok(receipt) => receipt,
            Err(status) => deliver.unwrap()(Err(status)),
        }
    }
}

#[test]
fn implementation_forwards_its_argument_and_delivers_while_the_inner_callback_is_live() {
    let delivery = Rc::new(RefCell::new(()));
    let inner = ComArc::new(Relay { delivery: delivery.clone() });
    let outer = ComArc::<ISharedRelayAbi>::new(ForwardingRelay(inner));
    let input = copied_value_owner(value());
    let result = ISharedRelayAbi::with_relay_read(outer.as_com_ref(), input.as_com_ref(), |view| {
        let view = rust_option(view).unwrap();
        assert!(delivery.try_borrow_mut().is_err());
        assert_eq!(view.as_raw(), input.as_raw());
        view.value().unwrap()
    });
    assert_eq!(result, Ok(42));
    assert!(delivery.try_borrow_mut().is_ok());
}

/// Refuses after reading the argument directly or through another scoped method.
#[com_object(ISharedRelay)]
struct RefusingRelay {
    /// Optional inner relay whose continuation reads the view before refusal.
    inner: Option<ComArc<ISharedRelayAbi>>,
    /// The input read performed before the implementation reports its error.
    #[com_persist(skip)]
    observed: Rc<Cell<Option<u32>>>,
}

impl ISharedRelay for RefusingRelay {
    fn relay_read<R>(&self, input: ComRef<'_, IValueAbi>, deliver: impl for<'b> FnOnce(Result<ComOption<ComRef<'b, IValueAbi>>, NcStatus>) -> R) -> R {
        if let Some(inner) = &self.inner {
            let _ = ISharedRelayAbi::with_relay_read(inner.as_com_ref(), input, |view| self.observed.set(rust_option(view).and_then(|view| view.value().ok())));
        } else {
            self.observed.set(input.value().ok());
        }
        deliver(Err(NC_E_BUSY))
    }
}

#[test]
fn scoped_refusal_keeps_inner_execution_and_releases_the_argument() {
    /// Counts native deliveries, including absence.
    unsafe extern "C" fn count_delivery<W>(context: *mut c_void, _: W) {
        // SAFETY: Both calls supply exclusive access to the counter for this callback.
        unsafe { *context.cast::<usize>() += 1 };
    }

    for inner_success in [false, true] {
        let observed = Rc::new(Cell::new(None));
        let inner = inner_success.then(|| ComArc::<ISharedRelayAbi>::new(Relay::default()));
        let refusing = ComArc::<ISharedRelayAbi>::new(RefusingRelay { inner, observed: observed.clone() });
        let relay = if inner_success { refusing } else { ComArc::new(ForwardingRelay(refusing)) };

        let mut input = copied_value_owner(value());
        let outer_callback_ran = Cell::new(false);
        assert_eq!(
            ISharedRelayAbi::with_relay_read(relay.as_com_ref(), input.as_com_ref(), |_| outer_callback_ran.set(true)),
            Err(NC_E_BUSY)
        );
        assert_eq!(observed.replace(None), Some(42));
        assert!(!outer_callback_ran.get());

        let receiver = relay.as_com_ref();
        let argument = input.as_com_ref();
        let raw = receiver.as_raw();
        let mut deliveries = 0usize;
        // SAFETY: Both handles supply the live signed borrows for the generated slot.
        // The counter remains exclusively available throughout its synchronous call.
        let status = unsafe { ((*raw.vtable).relay_read)(raw.object, argument.as_raw(), core::ptr::from_mut(&mut deliveries).cast(), count_delivery) };
        assert_eq!(status, NC_E_BUSY);
        assert_eq!(deliveries, 0);
        assert_eq!(observed.get(), Some(42));
        assert_eq!(input.set(57), Ok(()));
        assert_eq!(input.value(), Ok(57));
    }
}

/// Obtains the scoped result through an ordinary getter on an owned receiver.
#[com_object(ISharedRelay)]
struct OrdinaryGetterRelay(ComBox<IContainerAbi>);

impl ISharedRelay for OrdinaryGetterRelay {
    fn relay_read<R>(&self, _input: ComRef<'_, IValueAbi>, deliver: impl for<'b> FnOnce(Result<ComOption<ComRef<'b, IValueAbi>>, NcStatus>) -> R) -> R {
        let child = self.0.child();
        deliver(child)
    }
}

#[test]
fn scoped_implementation_delivers_an_ordinary_getter_result() {
    let input = copied_value_owner(value());
    let child = copied_value_owner(value());
    let expected = child.as_raw();
    let relay = ComArc::<ISharedRelayAbi>::new(OrdinaryGetterRelay(ComBox::new(Container { child: Some(child) })));
    for _ in 0..2 {
        let result = ISharedRelayAbi::with_relay_read(relay.as_com_ref(), input.as_com_ref(), |view| {
            let view = rust_option(view).unwrap();
            assert_eq!(view.as_raw(), expected);
            view.value()
        });
        assert_eq!(result, Ok(Ok(42)));
    }
}

#[test]
fn relay_preserves_live_ordinary_scoped_and_worker_ancestry() {
    let relay = ComArc::<IMutableRelayAbi>::new(Relay::default());
    let mut parent = ComBox::<IContainerAbi>::new(Container { child: Some(ComBox::new(value())) });
    let mut child = rust_option(parent.child_mut().unwrap()).unwrap();
    let object = child.as_raw().object;
    assert_eq!(
        IMutableRelayAbi::with_relay_mut(relay.as_com_ref(), child.as_com_mut(), |inner| {
            let mut inner = rust_option(inner).unwrap();
            assert_eq!(inner.as_raw().object, object);
            inner.set(55).unwrap();
        }),
        Ok(())
    );
    assert_eq!(child.value(), Ok(55));

    let mut parent = ComBox::<IDerivedExclusiveChildAbi>::new(DerivedExclusiveChild { child: ComBox::new(value()) });
    let origin = std::thread::current().id();
    let result = IExclusiveChildAbi::with_child_visit(parent.as_com_mut(), |outer| {
        let mut outer = rust_option(outer).unwrap();
        assert_eq!(
            IMutableRelayAbi::with_relay_mut(relay.as_com_ref(), outer.as_com_mut(), |inner| {
                let mut inner = rust_option(inner).unwrap();
                inner.set(61).unwrap();
            }),
            Ok(())
        );
        assert_eq!(outer.value(), Ok(61));

        std::thread::scope(|scope| {
            let worker = outer.as_com_mut();
            scope
                .spawn(move || {
                    let worker_id = std::thread::current().id();
                    assert_ne!(worker_id, origin);
                    let worker_relay = ComArc::<IMutableRelayAbi>::new(Relay::default());
                    assert_eq!(
                        IMutableRelayAbi::with_relay_mut(worker_relay.as_com_ref(), worker, |inner| {
                            let mut inner = rust_option(inner).unwrap();
                            assert_eq!(std::thread::current().id(), worker_id);
                            inner.set(73).unwrap();
                        }),
                        Ok(())
                    );
                })
                .join()
                .unwrap();
        });
        assert_eq!(outer.value(), Ok(73));
    });
    assert_eq!(result, Ok(()));
    assert_eq!(rust_option(parent.child_read().unwrap()).unwrap().value(), Ok(73));
}

#[com_object(ISiblings, ownership = exclusive)]
struct Siblings {
    relay: ComArc<ISharedRelayAbi>,
    #[com_persist(skip)]
    value: ComBox<IValueAbi>,
}

impl ISiblings for Siblings {
    fn relay_child(&self) -> Result<ComRef<'_, ISharedRelayAbi>, NcStatus> {
        Ok(self.relay.as_com_ref())
    }
    fn value_child(&self) -> Result<ComRef<'_, IValueAbi>, NcStatus> {
        Ok(self.value.as_com_ref())
    }
}

#[test]
fn scoped_borrow_from_receiver_sibling() {
    let parent = ComBox::<ISiblingsAbi>::new(Siblings {
        relay: ComArc::new(Relay::default()),
        value: ComBox::new(value()),
    });
    let receiver = parent.relay_child();
    let child = parent.value_child();
    assert_ne!(receiver.unwrap().as_raw().object, child.unwrap().as_raw().object);
    assert_eq!(
        ISharedRelayAbi::with_relay_read(receiver.unwrap(), child.unwrap(), |inner| {
            let inner = rust_option(inner).unwrap();
            assert_eq!(inner.as_raw(), child.unwrap().as_raw());
            inner.value().unwrap()
        }),
        Ok(42)
    );
}

#[com_object(ISharedRead)]
struct ExternalRead(u32);

impl ISharedRead for ExternalRead {
    fn value(&self) -> Result<u32, NcStatus> {
        Ok(self.0)
    }
}

static EXTERNAL_OWNER: std::sync::OnceLock<ComArc<ISharedReadAbi>> = std::sync::OnceLock::new();

#[com_object(IIndependentOrdinary, ownership = exclusive)]
struct IndependentOrdinary;

impl IIndependentOrdinary for IndependentOrdinary {
    fn outside_read(&mut self) -> Result<ComRef<'_, ISharedReadAbi>, NcStatus> {
        Ok(EXTERNAL_OWNER.get_or_init(|| ComArc::new(ExternalRead(123))).as_com_ref())
    }
}

#[test]
fn ordinary_result_borrows_static_owner() {
    let mut receiver = ComBox::<IIndependentOrdinaryAbi>::new(IndependentOrdinary);
    let receiver_object = receiver.as_raw().object;
    let borrowed = receiver.outside_read();
    assert_ne!(borrowed.unwrap().as_raw().object, receiver_object);
    assert_eq!(borrowed.unwrap().as_raw(), EXTERNAL_OWNER.get().unwrap().as_raw());
    std::thread::scope(|scope| {
        assert_eq!(scope.spawn(move || borrowed.unwrap().value()).join().unwrap(), Ok(123));
    });
    drop(receiver);
    assert_eq!(EXTERNAL_OWNER.get().unwrap().value(), Ok(123));
}

struct GuardState {
    child: ComArc<ISharedReadAbi>,
}

// The helper takes the whole guarded state on each read.
fn read_whole_guard(state: &GuardState) -> u32 {
    state.child.value().unwrap()
}

#[com_object(ISameAllocationBorrow)]
struct SharedProjection {
    #[com_persist(skip)]
    state: RefCell<GuardState>,
    #[com_persist(skip)]
    signal: Arc<std::sync::Barrier>,
}

impl ISameAllocationBorrow for SharedProjection {
    fn shared_view<R>(&self, callback: impl for<'b> FnOnce(Result<ComOption<ComRef<'b, ISharedReadAbi>>, NcStatus>) -> R) -> R {
        let mut owner_guard = self.state.borrow_mut();
        let guard: &mut GuardState = &mut owner_guard;
        std::thread::scope(|scope| {
            let existing: &GuardState = &*guard;
            let gate = self.signal.clone();
            let reader = scope.spawn(move || {
                gate.wait();
                let n = read_whole_guard(existing);
                gate.wait();
                n
            });
            let result = callback(Ok(ComOption::Some(guard.child.as_com_ref())));
            assert_eq!(reader.join().unwrap(), 42);
            result
        })
    }
}

#[test]
fn shared_guard_projection_overlaps_whole_guard_reader() {
    let signal = Arc::new(std::sync::Barrier::new(2));
    let receiver = ComArc::<ISameAllocationBorrowAbi>::new(SharedProjection {
        state: RefCell::new(GuardState { child: ComArc::new(ExternalRead(42)) }),
        signal: signal.clone(),
    });
    let result = ISameAllocationBorrowAbi::with_shared_view(receiver.as_com_ref(), |child| {
        let child = rust_option(child).unwrap();
        signal.wait();
        let actual = child.value().unwrap();
        signal.wait();
        actual
    });
    assert_eq!(result, Ok(42));
}

/// Keeps the container independent of the mutable argument supplied by its caller.
#[com_object(IContainerInspector)]
struct ContainerInspector(ComBox<IContainerAbi>);

impl IContainerInspector for ContainerInspector {
    fn inspect_container<R>(&self, input: ComMut<'_, IValueAbi>, deliver: impl for<'a> FnOnce(Result<ComOption<ComRef<'a, IContainerAbi>>, NcStatus>) -> R) -> R {
        assert_eq!(input.value(), Ok(42));
        deliver(Ok(ComOption::Some(self.0.as_com_ref())))
    }

    fn inspect_input<R>(&self, input: ComOption<ComMut<'_, IValueAbi>>, deliver: impl for<'a> FnOnce(Result<ComOption<ComRef<'a, IValueAbi>>, NcStatus>) -> R) -> R {
        let ComOption::Some(input) = input else { return deliver(Ok(ComOption::None)) };
        std::thread::scope(|scope| {
            let sibling = input.as_com_ref();
            let worker = scope.spawn(move || sibling.value());
            let answer = deliver(Ok(ComOption::Some(input.as_com_ref())));
            assert_eq!(worker.join().unwrap(), Ok(42));
            answer
        })
    }
}

#[test]
fn scoped_argument_and_nested_ordinary_getter_use_their_actual_borrows() {
    let mut input = ComBox::<IValueAbi>::new(value());
    let child = ComBox::<IValueAbi>::new(value());
    let child_address = child.as_raw().object;
    let container = ComBox::<IContainerAbi>::new(Container { child: Some(child) });
    let container_address = container.as_raw().object;
    let inspector = ComArc::<IContainerInspectorAbi>::new(ContainerInspector(container));
    let answer = IContainerInspectorAbi::with_inspect_container(inspector.as_com_ref(), input.as_com_mut(), |view| {
        let view = rust_option(view).unwrap();
        assert_eq!(view.as_raw().object, container_address);
        let child = rust_option(view.child().unwrap());
        assert_ne!(child.unwrap().as_raw().object, container_address);
        assert_eq!(child.unwrap().as_raw().object, child_address);
        child.unwrap().value()
    });
    assert_eq!(answer, Ok(Ok(42)));
    assert_eq!(
        IContainerInspectorAbi::with_inspect_input(inspector.as_com_ref(), ComOption::Some(input.as_com_mut()), |view| rust_option(view).unwrap().value()),
        Ok(Ok(42))
    );

    assert_eq!(
        IContainerInspectorAbi::with_inspect_input(inspector.as_com_ref(), ComOption::None, |view| assert!(matches!(view, ComOption::None))),
        Ok(())
    );
    let empty = ComArc::<IContainerInspectorAbi>::new(ContainerInspector(ComBox::new(Container { child: None })));
    assert_eq!(
        IContainerInspectorAbi::with_inspect_container(empty.as_com_ref(), input.as_com_mut(), |view| {
            matches!(rust_option(view).unwrap().child().unwrap(), ComOption::None)
        }),
        Ok(true)
    );
    assert_eq!(input.set(73), Ok(()));
}
