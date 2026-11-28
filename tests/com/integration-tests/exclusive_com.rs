//! Unique boxed owners and receiver-bound loans through generated ABI calls.
#[allow(unused_imports, unused_macros)]
mod test_contracts {
    include!(concat!(env!("OUT_DIR"), "/test_contracts.rs"));
}
use neocogi_com_sdk::{
    __ComBoxedInner, com_object, ComBox, ComExclusiveObject, ComInterface, ComMut, ComObject, ComRef, IUnknown, IUnknownVTable, LocalBox, NcStatus,
    ThreadLocal, ThreadSafe, ThreadSend, NC_E_BUSY, NC_E_INVALID_ARG,
};
use std::ffi::c_void;
use std::cell::{Cell, RefCell};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

extern crate self as fixture_exclusive_com;
test_contracts::exclusive_com!();
// Independent revisions deliberately share an IID and negotiate by signature.
extern crate self as fixture_exclusive_com_other_revision;
test_contracts::exclusive_com_other_revision!();

#[com_object(interfaces(IValue, ITransferCell), thread_safe, ownership = exclusive)]
/// Test value with external destruction observations.
struct Value {
    /// Plain state exposed through the owner's shared and exclusive borrows.
    value: u32,
    /// Counts concrete value destruction without owning the value.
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
    let mut bytes = unsafe { *IValueAbi::ABI_SIGNATURE.as_digest().unwrap() };
    bytes[31] ^= 1;
    bytes
};
/// Exact IID with an intentionally different expected contract revision.
static STALE_VALUE_ID: neocogi_com_sdk::NcInterfaceId =
    neocogi_com_sdk::NcInterfaceId::new(IValueAbi::IID, neocogi_com_sdk::NcAbiDigest::from_static(&STALE_VALUE_DIGEST));
/// Matching Value entry points with stale incoming identity for raw rejection tests.
static STALE_VALUE_TABLE: IValueVTable = IValueVTable {
    unknown: neocogi_com_sdk::IUnknownVTable {
        interface_id: &STALE_VALUE_ID,
        ..COPIED_VALUE_TABLE.unknown
    },
    ..COPIED_VALUE_TABLE
};

/// Transfers a genuine Value owner into its equivalent noncanonical table.
fn copied_value_owner(state: Value) -> ComBox<IValueAbi, neocogi_com_sdk::ThreadSafe> {
    let expected = state.value;
    let raw = Value::into_box(state).query::<IValueAbi>().unwrap().into_raw();
    assert_ne!(raw.vtable, &COPIED_VALUE_TABLE as *const _);
    // SAFETY: object, threading, identity and methods match this concrete Value.
    // Move its existing sole owner; the copied table and provider code are static.
    let owner: ComBox<IValueAbi, neocogi_com_sdk::ThreadSafe> = unsafe {
        ComBox::from_raw_owned(neocogi_com_sdk::ComRaw {
            object: raw.object,
            vtable: &COPIED_VALUE_TABLE,
        })
    }
    .unwrap();
    let calls = COPIED_VALUE_CALLS.get();
    assert_eq!(owner.value(), Ok(expected));
    assert_eq!(COPIED_VALUE_CALLS.get(), calls + 1);
    owner
}

/// Existing shared-ownership protocols must not bypass the exclusive owner.
#[test]
fn borrowed_arguments_and_raw_queries_cannot_create_shared_owners() {
    let owner = Value::into_box(value()).query::<IValueAbi>().unwrap();
    let borrow = owner.as_com_ref();
    let raw = borrow.as_raw();
    let mut out = neocogi_com_sdk::ComRaw::null();
    // SAFETY: exact live common prefix and distinct writable output; the call
    // attempts a prohibited ownership acquisition, never malformed storage.
    unsafe {
        let table = &*raw.vtable.cast::<neocogi_com_sdk::IUnknownVTable>();
        assert_eq!((table.add_ref)(raw.object), 0);
        assert_eq!((table.query_interface)(raw.object, &IValueAbi::INTERFACE_ID, &mut out), NC_E_INVALID_ARG);
        assert!(!out.is_present());
        let mut weak = neocogi_com_sdk::NcSharedWeakRaw::null();
        assert_eq!((table.downgrade.unwrap())(raw.object, &mut weak), NC_E_INVALID_ARG);
    }
    assert_eq!(borrow.value(), Ok(42));
}

/// A borrowed worker runs only inside the owner's scope; a later owning
/// handoff can move that same value independently and destroy it on the worker.
#[test]
fn thread_safe_owner_and_scoped_loans_preserve_lifetime() {
    let state = value();
    let drops = state.drops.clone();
    let mut owner = Value::into_box(state).query::<IValueAbi>().unwrap();
    std::thread::scope(|scope| {
        let loan = owner.as_com_ref();
        let first = scope.spawn(move || loan.value());
        let second = scope.spawn(move || loan.value());
        assert_eq!(first.join().unwrap(), Ok(42));
        assert_eq!(second.join().unwrap(), Ok(42));
    });
    std::thread::scope(|scope| {
        let mut loan = owner.as_com_mut();
        scope.spawn(move || loan.set(53)).join().unwrap().unwrap();
    });
    assert_eq!(owner.value(), Ok(53));
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    std::thread::spawn(move || drop(owner)).join().unwrap();
    assert_eq!(drops.load(Ordering::SeqCst), 1);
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
    child: Option<ComBox<IValueAbi, neocogi_com_sdk::ThreadSafe>>,
}
impl IContainer for Container {
    /// A rejected child drops from the provider local.
    fn insert(&mut self, child: ComBox<IValueAbi, ThreadSafe>, reject: bool) -> Result<(), NcStatus> {
        // Inspect through the selected canonical table even on rejection.
        assert!(child.value().is_ok());
        if reject {
            return Err(NC_E_INVALID_ARG);
        }
        self.child = Some(child);
        Ok(())
    }
    fn store(&mut self, child: ComBox<IValueAbi, ThreadSafe>) {
        self.child = Some(child);
    }
    fn store_and_read(&mut self, child: ComBox<IValueAbi, ThreadSafe>) -> Option<ComRef<'_, IValueAbi, ThreadSafe>> {
        self.child = Some(child);
        self.child.as_ref().map(ComBox::as_com_ref)
    }
    fn visit_input<R>(&self, child: ComBox<IValueAbi, ThreadSafe>, lend: impl for<'loan> FnOnce(Option<ComRef<'loan, IValueAbi, ThreadSafe>>) -> R) -> R {
        lend(Some(child.as_com_ref()))
    }
    /// The returned child keeps this receiver borrowed after native return.
    fn child(&self) -> Option<ComRef<'_, IValueAbi, ThreadSafe>> {
        self.child.as_ref().map(ComBox::as_com_ref)
    }
    /// The returned child keeps this receiver exclusively borrowed.
    fn child_mut(&mut self) -> Option<ComMut<'_, IValueAbi, ThreadSafe>> {
        self.child.as_mut().map(ComBox::as_com_mut)
    }
    fn child_read(&mut self) -> Option<ComRef<'_, IValueAbi, ThreadSafe>> {
        self.child.as_ref().map(ComBox::as_com_ref)
    }
    fn remove(&mut self) -> Result<(), NcStatus> {
        self.child = None;
        Ok(())
    }
}

#[test]
fn abi_container_transfer_and_removal_preserve_exclusive_ownership() {
    let mut container = Container::into_box(Container { child: None }).query::<IContainerAbi>().unwrap();
    assert!(container.child().is_none());
    let state = value();
    let drops = state.drops.clone();
    let child = Value::into_box(state).query::<IValueAbi>().unwrap();
    let original = child.as_raw();
    container.insert(child, false).unwrap();

    let first = container.child().unwrap();
    let second = container.child().unwrap();
    assert_eq!(first.as_raw(), original);
    assert!(first.same_object(second));
    let mut child = container.child_mut().unwrap();
    std::thread::scope(|scope| {
        let mut loan = child.as_com_mut();
        scope.spawn(move || loan.set(57)).join().unwrap().unwrap();
    });
    assert_eq!(child.value(), Ok(57));
    assert_eq!(container.child_read().unwrap().value(), Ok(57));
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    container.remove().unwrap();
    assert!(container.child_mut().is_none());
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

/// The child loan's mode can change without changing its two ABI words.
#[test]
fn copied_child_loan_can_weaken_without_changing_identity() {
    let child = Value::into_box(value()).query::<IValueAbi>().unwrap();
    let mut owner = Container::into_box(Container { child: Some(child) }).query::<IContainerAbi>().unwrap();
    let first = owner.child().unwrap();
    let second = owner.child().unwrap();
    let local = first.into_thread_local();
    assert!(first.same_object(local));
    assert_eq!(first.as_raw(), local.as_raw());

    std::thread::scope(|scope| {
        let worker = scope.spawn(move || first.value());
        assert_eq!(local.value(), Ok(42));
        assert_eq!(worker.join().unwrap(), Ok(42));
        assert_eq!(second.value(), Ok(42));
    });
    let mut writer = owner.child_mut().unwrap();
    assert_eq!(writer.set(57), Ok(()));
    let read = owner.child_read().unwrap();
    assert_eq!(read.value(), Ok(57));
    let mut moved = owner;
    assert_eq!(moved.remove(), Ok(()));
}

#[com_object(IDerivedExclusiveLender, ownership = exclusive)]
/// Stores one child reachable from either view of the same receiver.
struct DerivedLender {
    /// The lender's sole owned child.
    child: ComBox<IValueAbi, ThreadSafe>,
}

impl IExclusiveLender for DerivedLender {
    fn child_read(&mut self) -> Option<ComRef<'_, IValueAbi, ThreadSafe>> {
        Some(self.child.as_com_ref())
    }

    fn child_visit<R>(&mut self, lend: impl for<'loan> FnOnce(Result<Option<ComMut<'loan, IValueAbi, ThreadSafe>>, NcStatus>) -> R) -> R {
        lend(Ok(Some(self.child.as_com_mut())))
    }
}

impl IDerivedExclusiveLender for DerivedLender {
    fn reset(&mut self) -> Result<(), NcStatus> {
        self.child.set(0)
    }
}

/// The declaring marker consumes a reborrow of the derived loan through its base prefix.
#[test]
fn derived_mutable_loan_uses_inherited_ordinary_and_scoped_lenders() {
    let child = Value::into_box(value()).query::<IValueAbi>().unwrap();
    let mut owner = DerivedLender::into_box(DerivedLender { child }).query::<IDerivedExclusiveLenderAbi>().unwrap();
    let mut derived = owner.as_com_mut();
    let read = derived.child_read().unwrap();
    assert_eq!(read.value(), Ok(42));
    derived.reset().unwrap();
    assert_eq!(derived.child_read().unwrap().value(), Ok(0));

    let written = IExclusiveLenderAbi::with_child_visit(derived.as_com_mut(), |mut child| child.set(73));
    assert_eq!(written, Ok(Some(Ok(()))));
    assert_eq!(derived.child_read().unwrap().value(), Ok(73));
    derived.reset().unwrap();
    assert_eq!(derived.child_read().unwrap().value(), Ok(0));
}

/// A status-only move and ordinary or scoped loans use the same transfer.
#[test]
fn moved_inputs_support_receiver_and_scoped_loans() {
    let mut container = Container::into_box(Container { child: None }).query::<IContainerAbi>().unwrap();
    let first = value();
    let first_drops = first.drops.clone();
    let child = copied_value_owner(first);
    let canonical = child.query_ref::<IValueAbi>().unwrap().as_raw().vtable;
    container.store(child);
    assert_eq!(container.child().unwrap().as_raw().vtable, canonical);

    let next = value();
    let next_drops = next.drops.clone();
    let child = Value::into_box(next).query::<IValueAbi>().unwrap();
    let identity = child.as_raw();
    let loan = container.store_and_read(child).unwrap();
    assert_eq!(loan.as_raw(), identity);
    assert_eq!(loan.value(), Ok(42));
    assert_eq!(first_drops.load(Ordering::SeqCst), 1);
    assert_eq!(next_drops.load(Ordering::SeqCst), 0);

    // The scoped visit borrows a local owner only until its continuation ends.
    // See localLoan in proof/ComProof/BorrowExamples.lean and visitor_success_iff_one_checked_delivery in proof/ComProof/Wire.lean.
    let local = value();
    let local_drops = local.drops.clone();
    let child = Value::into_box(local).query::<IValueAbi>().unwrap();
    assert_eq!(
        IContainerAbi::with_visit_input(container.as_com_ref(), child, |loan| {
            assert_eq!(local_drops.load(Ordering::SeqCst), 0);
            loan.value().unwrap()
        }),
        Some(42)
    );
    assert_eq!(local_drops.load(Ordering::SeqCst), 1);
    drop(container);
    assert_eq!(next_drops.load(Ordering::SeqCst), 1);
}

/// Concrete access and interface projections borrow the same unique owner.
#[test]
fn local_box_access_and_borrowed_projection_follow_the_owner() {
    let state = value();
    let drops = state.drops.clone();
    let mut local = Value::into_local_box(state);
    local.get_mut().value = 17;
    assert_eq!(local.get().value, 17);
    assert_eq!(local.query_ref::<IValueAbi>().unwrap().value(), Ok(17));
    let mut owner = local.into_interface::<IValueAbi>().unwrap();
    owner.as_com_mut().set(19).unwrap();
    assert_eq!(owner.value(), Ok(19));
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(owner);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

/// Ordinary fields retain moved values even on provider failure.
struct Pair {
    values: Option<[ComBox<IValueAbi, ThreadSafe>; 2]>,
    calls: usize,
    /// Injects a receiver admission error independently of raw pointer shape.
    reject_admission: bool,
}

impl Pair {
    fn owner(reject_admission: bool) -> LocalBox<Self> {
        // SAFETY: the concrete layout and table are declared by the impls below.
        unsafe { LocalBox::__from_owned(__ComBoxedInner::into_exclusive(Self { values: None, calls: 0, reject_admission })) }
    }
}

// SAFETY: this fixture uses typed boxed storage, one local owner and the
// matching generated IPair table.
unsafe impl ComObject for Pair {
    type Threading = ThreadLocal;
    const UNKNOWN_VTABLE: &'static IUnknownVTable = &neocogi_com_sdk::lifetime::EXCLUSIVE_UNKNOWN_VTABLE;
    const VTABLES: &'static [*const IUnknownVTable] = &[Self::UNKNOWN_VTABLE, &IPairVtblFor::<Self>::VTABLE.unknown];

    unsafe fn borrow_abi_ref<'a>(object: *mut c_void) -> Result<&'a Self, NcStatus> {
        // SAFETY: the receiver points to this boxed provider's exact storage.
        unsafe { __ComBoxedInner::<Self>::borrow_ref(object) }
    }
}

// SAFETY: only the fixture's sole owner lends access to its initialized value.
unsafe impl ComExclusiveObject for Pair {
    unsafe fn borrow_abi_mut<'a>(object: *mut c_void) -> Result<&'a mut Self, NcStatus> {
        // SAFETY: the receiver grants exclusive access to this boxed layout.
        let target = unsafe { __ComBoxedInner::<Self>::borrow_mut(object) }?;
        if target.reject_admission {
            return Err(NC_E_BUSY);
        }
        Ok(target)
    }
}

impl IPair for Pair {
    fn offer(&mut self, left: ComBox<IValueAbi, ThreadSafe>, retain: bool, right: ComBox<IValueAbi, ThreadSafe>) -> Result<u32, NcStatus> {
        self.calls += 1;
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
    fn offer(&mut self, left: ComBox<IValueAbi, ThreadSafe>, retain: bool, right: ComBox<IValueAbi, ThreadSafe>) -> Result<u32, NcStatus> {
        self.inner.offer(left, retain, right)
    }
}

/// Forwarding adopts the canonical table and preserves ownership selected by the provider.
/// See Boxed.Step.transfer in proof/ComProof/Boxed.lean.
#[test]
fn forwarded_owners_drop_or_remain_stored_after_error() {
    for retain in [false, true] {
        let inner = Pair::owner(false).into_interface::<IPairAbi>().unwrap();
        let mut pair = ForwardPair::into_box(ForwardPair { inner }).query::<IPairAbi>().unwrap();
        let mut left = value();
        left.value = 17;
        let left_drops = left.drops.clone();
        let mut right = value();
        right.value = 33;
        let right_drops = right.drops.clone();
        let left = copied_value_owner(left);
        let right = Value::into_box(right).query::<IValueAbi>().unwrap();
        let copied_calls = COPIED_VALUE_CALLS.get();
        assert_eq!(pair.offer(left, retain, right), Err(NC_E_INVALID_ARG));
        assert_eq!(COPIED_VALUE_CALLS.get(), copied_calls);
        assert_eq!(left_drops.load(Ordering::SeqCst), usize::from(!retain));
        assert_eq!(right_drops.load(Ordering::SeqCst), usize::from(!retain));
        drop(pair);
        assert_eq!(left_drops.load(Ordering::SeqCst), 1);
        assert_eq!(right_drops.load(Ordering::SeqCst), 1);
    }
}

/// Every input settles even when an earlier argument rejects. See
/// boxed_adoption_uses_canonical_table and owned_identity_rejection_keeps_declared_policy
/// in proof/ComProof/Wire.lean.
#[test]
fn boxed_inputs_drop_on_early_rejection() {
    use neocogi_com_sdk::{NC_E_ABI_VERSION, NC_E_POINTER};
    for (stale_left, copied, stale_right, null_receiver, null_output, expected) in [
        (true, 0, false, false, false, NC_E_ABI_VERSION),
        (false, 0, true, false, false, NC_E_ABI_VERSION),
        (false, 2, true, false, false, NC_E_INVALID_ARG),
        (true, 2, false, true, false, NC_E_POINTER),
        (true, 2, false, false, true, NC_E_POINTER),
        (false, 0, false, false, false, NC_E_BUSY),
    ] {
        let mut pair = Pair::owner(expected == NC_E_BUSY);
        let target = pair.query_mut::<IPairAbi>().unwrap();
        let target = target.as_raw();
        let left = value();
        let left_drops = left.drops.clone();
        let right = value();
        let right_drops = right.drops.clone();
        let mut left = copied_value_owner(left).into_raw();
        let mut right = copied_value_owner(right).into_raw();
        if stale_left {
            left.vtable = &STALE_VALUE_TABLE;
        }
        if stale_right {
            right.vtable = &STALE_VALUE_TABLE;
        }
        let mut output = 17;
        // SAFETY: distinct genuine transfers, initialized exact or stale table
        // metadata, and the receiver and output use live storage or a null shape.
        let status = unsafe {
            ((*target.vtable).offer)(
                if null_receiver { std::ptr::null_mut() } else { target.object },
                left,
                copied,
                right,
                if null_output { std::ptr::null_mut() } else { &mut output },
            )
        };
        assert_eq!(status, expected);
        assert_eq!(output, 17);
        assert_eq!(left_drops.load(Ordering::SeqCst), 1);
        assert_eq!(right_drops.load(Ordering::SeqCst), 1);
        assert_eq!(pair.get().calls, 0);
    }

    let mut pair = Pair::owner(false);
    let target = pair.query_mut::<IPairAbi>().unwrap();
    let raw = target.as_raw();
    let left = Value::into_box(value()).query::<IValueAbi>().unwrap();
    let half = neocogi_com_sdk::ComRaw {
        vtable: std::ptr::null(),
        ..left.as_raw()
    };
    let right = value();
    let drops = right.drops.clone();
    let right = Value::into_box(right).query::<IValueAbi>().unwrap();
    let mut output = 17;
    // SAFETY: the half pair grants no ownership. The other argument is one
    // independent boxed owner and the receiver/output are valid and exclusive.
    assert_eq!(
        unsafe { ((*raw.vtable).offer)(raw.object, half, 0, right.into_raw(), &mut output) },
        NC_E_POINTER,
    );
    assert_eq!(left.value(), Ok(42));
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    assert_eq!(output, 17);
}

/// Failed consuming interface selection also returns the original allocation,
/// so a convenience wrapper cannot accidentally discard a rejected ancestor.
#[test]
fn rejected_owner_query_returns_the_same_live_owner() {
    let owner = Value::into_box(value()).query::<IValueAbi>().unwrap();
    let (status, owner) = owner.query::<IContainerAbi>().unwrap_err();
    assert_eq!(status, neocogi_com_sdk::NC_E_NOINTERFACE);
    assert_eq!(owner.value(), Ok(42));
    drop(owner);
}

/// An identity projection moves the sole token without changing its table or
/// adding ownership; destruction still runs exactly once.
#[test]
fn owner_identity_projection_preserves_cached_table_and_destroys_once() {
    let state = value();
    let drops = state.drops.clone();
    let owner = Value::into_box(state).query::<IValueAbi>().unwrap();
    let original = owner.as_raw();
    let mut owner = owner.query::<IValueAbi>().unwrap();
    assert_eq!(owner.as_raw(), original);
    owner.set(57).unwrap();
    assert_eq!(owner.value(), Ok(57));
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(owner);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

/// Comparing only GUIDs would incorrectly allow this revision to bypass lookup.
#[test]
fn owner_projection_checks_the_complete_revision_before_reusing_a_table() {
    let owner = Value::into_box(value()).query::<IValueAbi>().unwrap();
    let original = owner.as_raw();
    assert_eq!(IValueAbi::IID, IValueOtherRevisionAbi::IID);
    let (status, owner) = owner.query::<IValueOtherRevisionAbi>().unwrap_err();
    assert_eq!(status, neocogi_com_sdk::NC_E_ABI_VERSION);
    assert_eq!(owner.as_raw(), original);
    assert_eq!(owner.value(), Ok(42));
}

#[com_object(interfaces(), ownership = exclusive)]
#[repr(align(128))]
/// Generic over-aligned state exercises typed exclusive allocation.
struct AlignedBox<T: 'static> {
    /// Concrete payload survives local/interface projection changes.
    marker: T,
    /// Counts destruction independently of the owner.
    drops: Arc<AtomicUsize>,
}
impl<T> Drop for AlignedBox<T> {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}

/// Provider-local storage preserves alignment and drops the exact payload.
#[test]
fn generic_exclusive_storage_preserves_alignment() {
    let drops = Arc::new(AtomicUsize::new(0));
    let local = AlignedBox::into_local_box(AlignedBox { marker: 29u32, drops: drops.clone() });
    let unknown = local.query_ref::<IUnknown>().unwrap();
    assert_eq!(unknown.as_raw().object as usize % 128, 0);
    let state = local.get();
    assert_eq!(state.marker, 29);
    assert_eq!(state as *const _ as usize % 128, 0);
    drop(local.into_interface::<IUnknown>().unwrap());
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

/// Borrowed projections preserve identity and reject an unrelated table or revision.
#[test]
fn borrowed_interface_queries_preserve_identity_and_errors() {
    let mut owner = Value::into_box(value()).query::<IValueAbi>().unwrap();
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
    assert_eq!(owner.value(), Ok(53));
}

/// Root and generated projections reuse only the exclusive callback family.
#[test]
fn generated_exclusive_projections_select_their_policy_prefix() {
    use neocogi_com_sdk::lifetime::{SHARED_UNKNOWN_VTABLE, EXCLUSIVE_UNKNOWN_VTABLE};
    let state = value();
    let drops = state.drops.clone();
    let owner = Value::into_box(state);
    let root = owner.as_raw();
    let interface = owner.query::<IValueAbi>().unwrap();
    for raw in [root, interface.as_raw().cast()] {
        // SAFETY: interface retains the allocation and immutable tables for both views.
        let table = unsafe { &*raw.vtable };
        assert!(std::ptr::fn_addr_eq(table.release, EXCLUSIVE_UNKNOWN_VTABLE.release));
        assert!(std::ptr::fn_addr_eq(table.add_ref, EXCLUSIVE_UNKNOWN_VTABLE.add_ref));
        assert!(std::ptr::fn_addr_eq(table.query_interface, EXCLUSIVE_UNKNOWN_VTABLE.query_interface));
        assert!(std::ptr::fn_addr_eq(table.downgrade.unwrap(), EXCLUSIVE_UNKNOWN_VTABLE.downgrade.unwrap()));
        assert!(!std::ptr::fn_addr_eq(table.release, SHARED_UNKNOWN_VTABLE.release));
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

#[com_object(ILocalLock, ownership = exclusive)]
/// The owner keeps a non-Send lock guard on its acquiring thread.
struct LocalLock(std::sync::MutexGuard<'static, u32>);

impl ILocalLock for LocalLock {
    fn value(&self) -> Result<u32, NcStatus> {
        Ok(*self.0)
    }
}

#[test]
fn boxed_transfer_and_sharing_follow_independent_provider_evidence() {
    let mut owner = TransferCell::into_box(TransferCell(std::cell::Cell::new(7)))
        .query::<ITransferCellAbi>()
        .unwrap();
    std::thread::scope(|scope| {
        let mut loan = owner.as_com_mut();
        scope.spawn(move || loan.set(42)).join().unwrap().unwrap();
    });
    assert_eq!(std::thread::spawn(move || owner.value()).join().unwrap(), Ok(42));

    static LOCK: std::sync::Mutex<u32> = std::sync::Mutex::new(19);
    let owner = LocalLock::into_box(LocalLock(LOCK.lock().unwrap())).query::<ILocalLockAbi>().unwrap();
    std::thread::scope(|scope| {
        let read = owner.as_com_ref();
        assert_eq!(scope.spawn(move || read.value()).join().unwrap(), Ok(19));
    });
    drop(owner);
    assert_eq!(*LOCK.try_lock().unwrap(), 19);
}

#[com_object(IGuardedCell)]
/// The local provider protects its replaceable child with a field-level borrow.
struct GuardedCell {
    child: RefCell<Option<ComBox<ITransferCellAbi, ThreadSend>>>,
}

impl IGuardedCell for GuardedCell {
    fn replace(&self, child: ComBox<ITransferCellAbi, ThreadSend>) -> Result<(), NcStatus> {
        let Ok(mut field) = self.child.try_borrow_mut() else {
            return Err(NC_E_BUSY);
        };
        let old = field.replace(child);
        drop(field);
        drop(old);
        Ok(())
    }

    fn child_mut<R>(&self, lend: impl for<'loan> FnOnce(Result<Option<ComMut<'loan, ITransferCellAbi, ThreadSend>>, NcStatus>) -> R) -> R {
        match self.child.try_borrow_mut() {
            Ok(mut field) => lend(Ok(field.as_mut().map(ComBox::as_com_mut))),
            Err(_) => lend(Err(NC_E_BUSY)),
        }
    }
}

/// Only the visitor has the mutable loan. Its worker joins before the guard
/// ends, and a reentrant replacement drops the incoming owner.
#[test]
fn scoped_mutable_result_holds_field_guard_through_joined_worker() {
    let provider = GuardedCell::from_value(GuardedCell { child: RefCell::new(None) })
        .query::<IGuardedCellAbi>()
        .unwrap();
    assert_eq!(IGuardedCellAbi::with_child_mut(provider.as_com_ref(), |_| ()), Ok(None));

    let first = value();
    let drops = first.drops.clone();
    let mut child = Value::into_box(first).query::<ITransferCellAbi>().unwrap();
    let initiator = std::thread::current().id();
    std::thread::scope(|scope| {
        let mut loan = child.as_com_mut().into_threading::<ThreadSend>();
        scope.spawn(move || loan.set(43)).join().unwrap().unwrap();
    });
    let first = child.as_raw();
    provider.replace(child.into_threading::<ThreadSend>()).unwrap();

    let second = value();
    let rejected_drops = second.drops.clone();
    let second = Value::into_box(second).query::<ITransferCellAbi>().unwrap().into_threading::<ThreadSend>();
    IGuardedCellAbi::with_child_mut(provider.as_com_ref(), |mut loan| {
        assert_eq!(std::thread::current().id(), initiator);
        assert_eq!(loan.as_raw(), first);
        assert_eq!(loan.value(), Ok(43));
        assert_eq!(provider.replace(second), Err(NC_E_BUSY));
        assert_eq!(rejected_drops.load(Ordering::SeqCst), 1);
        assert!(matches!(IGuardedCellAbi::with_child_mut(provider.as_com_ref(), |_| ()), Err(NC_E_BUSY)));
        std::thread::scope(|scope| {
            let mut loan = loan.as_com_mut();
            scope.spawn(move || loan.set(84)).join().unwrap().unwrap();
        });
        assert_eq!(loan.value(), Ok(84));
    })
    .unwrap()
    .unwrap();
    assert_eq!(IGuardedCellAbi::with_child_mut(provider.as_com_ref(), |loan| loan.value()), Ok(Some(Ok(84))));
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(provider);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}
