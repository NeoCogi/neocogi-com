//! Generated method lookup preserves the borrow source's pair, lifetime and token kind.

#[allow(unused_imports, unused_macros)]
mod test_contracts {
    include!(concat!(env!("OUT_DIR"), "/test_contracts.rs"));
}
extern crate self as fixture_weak_com;
test_contracts::weak_com!();

use neocogi_com_sdk::{ComResult, com_object, ComBox, ComInterface, ComArc, NcStatus, NC_E_CLOSED};
use std::cell::Cell;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

/// Ordinary implementation state; only destruction observation is shared externally.
struct State {
    /// Explicit logical closure is independent of object ownership.
    closed: Cell<bool>,
    /// Survives final release so each ownership mode's destruction is observable.
    drops: Arc<AtomicUsize>,
}
impl Drop for State {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}

/// Shared ownership provides the same unsized wrapper as an ordinary call borrow.
#[com_object(IDerived, persist = false)]
struct SharedValue {
    state: State,
}

/// A unique box exposes the same shared receiver methods.
#[com_object(IDerived, ownership = exclusive, persist = false)]
struct ExclusiveValue {
    state: State,
}

/// Implements the same semantic operations for two intentionally different owners.
macro_rules! value_methods {
    ($implementation:ty) => {
        impl IValue for $implementation {
            fn value(&self) -> ComResult<u32, NcStatus> {
                if self.state.closed.get() {
                    ComResult::Err(NC_E_CLOSED)
                } else {
                    ComResult::Ok(42)
                }
            }
            fn close(&self) {
                self.state.closed.set(true);
            }
        }
        impl IDerived for $implementation {}
    };
}
value_methods!(SharedValue);
value_methods!(ExclusiveValue);

/// The generated interface's exact digest bytes for a second interface marker.
static EQUIVALENT_DERIVED_DIGEST: [u8; 32] = {
    // SAFETY: generated interface metadata owns a permanent complete digest.
    match unsafe { IDerivedAbi::INTERFACE_ID.abi_signature.as_digest() } {
        Some(bytes) => *bytes,
        None => panic!("generated interfaces have a complete digest"),
    }
};
/// A rejection-only revision differs in the final digest byte, not its IID.
static OTHER_DERIVED_DIGEST: [u8; 32] = {
    let mut bytes = EQUIVALENT_DERIVED_DIGEST;
    bytes[31] ^= 1;
    bytes
};
/// A second marker for the same physical contract and signed identity.
struct EquivalentDerived(core::convert::Infallible, core::marker::PhantomData<*mut ()>);
// SAFETY: this Local interface requires neither Rust worker trait.
unsafe impl<S: ?Sized> neocogi_com_sdk::__NcSupportedBy<S> for EquivalentDerived {}
// SAFETY: identity contents, physical table and threading exactly match IDerived.
unsafe impl neocogi_com_sdk::ComInterface for EquivalentDerived {
    const INTERFACE_ID: neocogi_com_sdk::NcInterfaceId = neocogi_com_sdk::NcInterfaceId::new(
        IDerivedAbi::INTERFACE_ID.iid,
        neocogi_com_sdk::NcAbiDigest::from_static(&EQUIVALENT_DERIVED_DIGEST),
    );
    type VTable = IDerivedVTable;
    const THREADING: neocogi_com_sdk::NcAbiThreadingMode = <IDerivedAbi as neocogi_com_sdk::ComInterface>::THREADING;
}
/// Hypothetical revision requested only for rejection; no implementation publishes it.
struct OtherDerivedRevision(core::convert::Infallible, core::marker::PhantomData<*mut ()>);
// SAFETY: this Local interface requires neither Rust worker trait.
unsafe impl<S: ?Sized> neocogi_com_sdk::__NcSupportedBy<S> for OtherDerivedRevision {}
// SAFETY: the hypothetical revision uses this physical table and threading;
// rejection tests never publish an implementation or call through this unsupported view.
unsafe impl neocogi_com_sdk::ComInterface for OtherDerivedRevision {
    const INTERFACE_ID: neocogi_com_sdk::NcInterfaceId =
        neocogi_com_sdk::NcInterfaceId::new(IDerivedAbi::INTERFACE_ID.iid, neocogi_com_sdk::NcAbiDigest::from_static(&OTHER_DERIVED_DIGEST));
    type VTable = IDerivedVTable;
    const THREADING: neocogi_com_sdk::NcAbiThreadingMode = <IDerivedAbi as neocogi_com_sdk::ComInterface>::THREADING;
}

/// Alternate call behavior for an otherwise exact signed adapter table.
unsafe extern "C" fn alternate_value(_: *mut core::ffi::c_void, out: *mut neocogi_com_sdk::NcMethodResult<u32>) -> NcStatus {
    // SAFETY: The checked wrapper provides one writable result slot.
    unsafe { out.write(neocogi_com_sdk::NcMethodResult::ok(97)) };
    neocogi_com_sdk::NC_OK
}

static ALTERNATE_DERIVED: IDerivedVTable = IDerivedVTable {
    base: IValueVTable {
        value: alternate_value,
        ..IDerivedVtblFor::<SharedValue>::VTABLE.base
    },
};

/// A shared owner constructed from a raw pair keeps its supplied table through
/// clone and identity query. Discovery and weak promotion use the canonical table.
#[test]
fn shared_identity_queries_preserve_the_exact_adapter_view() {
    use neocogi_com_sdk::IUnknown;
    let drops = Arc::new(AtomicUsize::new(0));
    let canonical = ComArc::<IDerivedAbi>::new(SharedValue {
        state: State {
            closed: Cell::new(false),
            drops: drops.clone(),
        },
    });
    let canonical_view = canonical.as_raw();
    let mut transfer = canonical.into_raw();
    transfer.view.vtable = &ALTERNATE_DERIVED;
    // SAFETY: The exact static adapter calls this live shared allocation and
    // carries its original strong credit. Its exact identity is in the catalog.
    let owner = unsafe { neocogi_com_sdk::testing::try_shared_from_raw::<IDerivedAbi>(transfer) }.unwrap();
    let original = owner.as_raw();
    assert_ne!(original.vtable, canonical_view.vtable);
    assert_eq!(owner.value(), ComResult::Ok(97));
    assert_eq!(owner.query::<OtherDerivedRevision>().unwrap_err(), neocogi_com_sdk::NC_E_ABI_VERSION);

    let cloned = owner.clone();
    assert_eq!(cloned.as_raw(), original);
    assert_eq!(cloned.value(), ComResult::Ok(97));
    let equivalent = owner.query::<EquivalentDerived>().unwrap();
    assert_eq!(equivalent.as_raw().cast::<IDerivedAbi>(), original);
    let projected = equivalent.query::<IDerivedAbi>().unwrap();
    assert_eq!(projected.value(), ComResult::Ok(97));
    let root = owner.query::<IUnknown>().unwrap();
    let discovered = root.query::<IDerivedAbi>().unwrap();
    assert_eq!(discovered.as_raw(), canonical_view);
    assert_eq!(discovered.value(), ComResult::Ok(42));
    let weak = owner.downgrade();
    let promoted = weak.upgrade().unwrap().unwrap();
    assert_eq!(promoted.as_raw(), canonical_view);
    assert_eq!(promoted.value(), ComResult::Ok(42));
    drop((cloned, equivalent, projected, root, discovered, promoted));
    // SAFETY: This exact transfer consumes the sole remaining strong credit.
    assert_eq!(unsafe { neocogi_com_sdk::testing::release_shared(owner.into_raw()) }, 0);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    assert!(weak.upgrade().unwrap().is_none());
}

/// Box identity queries move the sole owner and return it unchanged on revision failure.
#[test]
fn boxed_identity_queries_transfer_once_and_reject_the_last_digest_byte() {
    let drops = Arc::new(AtomicUsize::new(0));
    let owner = ComBox::<IDerivedAbi>::new(ExclusiveValue {
        state: State {
            closed: Cell::new(false),
            drops: drops.clone(),
        },
    });
    let original = owner.as_raw();
    let (status, owner) = owner.query::<OtherDerivedRevision>().unwrap_err();
    assert_eq!(status, neocogi_com_sdk::NC_E_ABI_VERSION);
    assert_eq!(owner.as_raw(), original);
    assert_eq!(owner.value(), ComResult::Ok(42));
    let equivalent = owner.query::<EquivalentDerived>().unwrap();
    assert_eq!(equivalent.as_raw().cast::<IDerivedAbi>(), original);
    let owner = equivalent.query::<IDerivedAbi>().unwrap();
    assert_eq!(owner.as_raw(), original);
    assert_eq!(owner.value(), ComResult::Ok(42));
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(owner);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

/// Borrowing and inherited lookup never acquire another lifecycle token.
#[test]
fn method_view_reborrows_have_no_lifecycle_traffic() {
    let drops = Arc::new(AtomicUsize::new(0));
    let owner = ComArc::<IDerivedAbi>::new(SharedValue {
        state: State {
            closed: Cell::new(false),
            drops: drops.clone(),
        },
    });
    let pair = owner.as_raw();
    let wrapper: &<IDerivedAbi as neocogi_com_sdk::ComRustInterface>::Wrapper = &owner;
    let named: &IDerivedWrapper = wrapper;
    assert_eq!(named.value(), ComResult::Ok(42));
    {
        let borrowed = owner.as_com_ref();
        let base: &IValueWrapper = &borrowed;
        assert_eq!(base.value(), ComResult::Ok(42));
        base.close();
        assert_eq!(borrowed.as_raw(), pair);
    }
    assert_eq!(owner.value(), ComResult::Err(NC_E_CLOSED));
    assert_eq!(owner.as_raw(), pair);
    // SAFETY: The transferred credit is the only owner of this allocation.
    assert_eq!(unsafe { neocogi_com_sdk::testing::release_shared(owner.into_raw()) }, 0);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

/// Positive cross-thread marker proof for direct unsized wrapper references.
#[com_object(IShared)]
struct SharedCapability;
impl IShared for SharedCapability {
    fn value(&self) -> u32 {
        7
    }
}

/// Shared receivers can change the same interior state behind either owner.
#[test]
fn shared_inherited_views_preserve_identity_and_lifecycle() {
    let drops = Arc::new(AtomicUsize::new(0));
    let owner = ComArc::<IDerivedAbi>::new(SharedValue {
        state: State {
            closed: Cell::new(false),
            drops: drops.clone(),
        },
    });
    let alias = owner.clone();
    let original = owner.as_raw();
    let borrowed = owner.as_com_ref();
    assert_eq!(borrowed.as_raw(), original);
    borrowed.close();
    assert_eq!(alias.value(), ComResult::Err(NC_E_CLOSED));
    assert_eq!(std::mem::size_of_val(&borrowed), 2 * std::mem::size_of::<usize>());
    assert_eq!(std::mem::size_of_val(&*owner), 2 * std::mem::size_of::<usize>());
    assert_eq!(std::mem::align_of_val(&*owner), std::mem::align_of::<usize>());
    assert_eq!(std::mem::size_of::<Option<ComArc<IDerivedAbi>>>(), std::mem::size_of_val(&owner));
    drop(owner);
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(alias);
    assert_eq!(drops.load(Ordering::SeqCst), 1);

    let exclusive_drops = Arc::new(AtomicUsize::new(0));
    let mut exclusive = ComBox::<IDerivedAbi>::new(ExclusiveValue {
        state: State {
            closed: Cell::new(false),
            drops: exclusive_drops.clone(),
        },
    });
    let original = exclusive.as_raw();
    let borrowed = exclusive.as_com_mut();
    assert_eq!(borrowed.value(), ComResult::Ok(42));
    borrowed.close();
    assert_eq!(borrowed.as_raw(), original);
    assert_eq!(exclusive.value(), ComResult::Err(NC_E_CLOSED));
    drop(exclusive);
    assert_eq!(exclusive_drops.load(Ordering::SeqCst), 1);
}

/// Swapping complete owners is still ordinary valid ownership transfer.
#[test]
fn whole_owner_swaps_and_thread_safe_wrapper_references_remain_valid() {
    fn shared<T: ?Sized + Send + Sync>() {}
    shared::<ISharedWrapper>();
    let shared_owner = ComArc::<ISharedAbi>::new(SharedCapability);
    assert_eq!(shared_owner.value(), 7);

    let drops = Arc::new(AtomicUsize::new(0));
    let new = || {
        ComArc::<IDerivedAbi>::new(SharedValue {
            state: State {
                closed: Cell::new(false),
                drops: drops.clone(),
            },
        })
    };
    let mut first = new();
    let mut second = new();
    let (a, b) = (first.as_raw(), second.as_raw());
    std::mem::swap(&mut first, &mut second);
    assert_eq!((first.as_raw(), second.as_raw()), (b, a));
    first.close();
    assert_eq!(second.value(), ComResult::Ok(42));
    drop((first, second));
    assert_eq!(drops.load(Ordering::SeqCst), 2);
}
