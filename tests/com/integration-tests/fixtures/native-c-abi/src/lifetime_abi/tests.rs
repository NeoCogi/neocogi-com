//! Count limits use shared storage initialized and reclaimed by the C fixture.

use super::*;
use core::{
    ffi::c_uint,
    mem::{align_of, size_of},
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};
use neocogi_com_sdk::{ComInterface, NcAbiDigest, NC_E_ABI_VERSION, NC_E_NOINTERFACE};

/// Largest usable count in the shared lifetime contract.
const COUNT_LIMIT: usize = isize::MAX as usize;

/// Cleanup observations in the independently allocated C implementation's payload.
#[repr(C)]
#[derive(Default)]
struct NcLifecycleCounters {
    /// Calls to destroy the C payload.
    destroyed: c_uint,
    /// Calls to free the C allocation.
    freed: c_uint,
}

unsafe extern "C" {
    /// Allocates one real owner whose callbacks report to `counters` until final free.
    fn nc_c_new_shared(counters: *mut NcLifecycleCounters) -> NcRawSharedOwner<IUnknown>;
}

/// Scoped access to the two numeric counts in the ABI v4 header.
struct HeaderCounts<'a> {
    /// Live strong credits. Zero indicates terminal expiration.
    strong: &'a AtomicUsize,
    /// Explicit weak credits plus the implicit credit for the live value.
    weak: &'a AtomicUsize,
}

/// The shared header contains the metadata pointer and the two pointer-width atomics
/// at the offsets checked by the core's lifetime-layout test.
///
/// # Safety
/// The allocation is anchored throughout all uses of the count references. No other
/// caller may see the synthetic counts, and the test restores the real count before
/// releasing any owner of the seeded kind.
unsafe fn header_counts<'a>(control: *mut NcSharedLifetimeState) -> HeaderCounts<'a> {
    assert_eq!(size_of::<NcSharedLifetimeState>(), 3 * size_of::<AtomicUsize>());
    assert_eq!(align_of::<NcSharedLifetimeState>(), align_of::<AtomicUsize>());
    let words = control.cast::<AtomicUsize>();
    unsafe {
        HeaderCounts {
            strong: &*words.add(1),
            weak: &*words.add(2),
        }
    }
}

/// A strong borrow can acquire a weak token even when the strong counter is full.
#[test]
fn borrowed_downgrade_at_strong_limit() {
    let mut lifecycle = NcLifecycleCounters::default();
    // SAFETY: `lifecycle` lives at this address through final free.
    let owner = unsafe { nc_c_new_shared(&raw mut lifecycle) };
    assert!(owner.view.is_present());
    let control = owner.view.object.cast();
    // SAFETY: The original C owner anchors unaliased fixture counts until teardown.
    let counts = unsafe { header_counts(control) };
    let mut token = NcSharedWeakRaw::null();
    let original_strong = counts.strong.swap(COUNT_LIMIT, Relaxed);
    // SAFETY: The C owner still provides genuine backing and the output is writable.
    let status = unsafe { nc_test_shared_downgrade(owner.as_raw_shared_borrow(), &mut token) };
    let seeded_strong = counts.strong.swap(original_strong, Relaxed);

    assert_eq!(status, NC_OK);
    assert_eq!(token.control, control);
    assert_eq!(original_strong, 1);
    assert_eq!(seeded_strong, COUNT_LIMIT);
    assert_eq!(counts.weak.load(Relaxed), 2);
    let mut cloned = NcSharedWeakRaw::null();
    // SAFETY: The token provides its backing for weak clone and the output is writable.
    assert_eq!(unsafe { nc_test_weak_clone(token, &mut cloned) }, NC_OK);
    assert_eq!(cloned.control, control);
    assert_eq!(counts.strong.load(Relaxed), 1);
    assert_eq!(counts.weak.load(Relaxed), 3);
    // SAFETY: Each release consumes one credit. No count reference is used afterwards.
    unsafe {
        nc_test_weak_release(cloned);
        nc_test_weak_release(token);
        assert_eq!(nc_test_shared_release(owner), 0);
    }
    assert_eq!((lifecycle.destroyed, lifecycle.freed), (1, 1));
}

/// Live promotion works at weak capacity and releases the strong credit on lookup errors.
#[test]
fn borrowed_live_upgrade_at_weak_limit() {
    let mut lifecycle = NcLifecycleCounters::default();
    // SAFETY: `lifecycle` lives at this address through final free.
    let owner = unsafe { nc_c_new_shared(&raw mut lifecycle) };
    assert!(owner.view.is_present());
    // SAFETY: The original C owner anchors unaliased fixture counts until teardown.
    let counts = unsafe { header_counts(owner.view.object.cast()) };
    let mut token = NcSharedWeakRaw::null();
    // SAFETY: The C owner provides its backing for downgrade and the output is writable.
    assert_eq!(unsafe { nc_test_shared_downgrade(owner.as_raw_shared_borrow(), &mut token) }, NC_OK);
    assert_eq!(token.control, owner.view.object.cast());
    assert_eq!(counts.weak.load(Relaxed), 2);

    let stale = NcInterfaceId::new(IUnknown::INTERFACE_ID.iid, NcAbiDigest::EMPTY);
    let missing = crate::INativeValueAbi::INTERFACE_ID;
    for (requested, expected) in [(stale, NC_E_ABI_VERSION), (missing, NC_E_NOINTERFACE)] {
        // Preload the output's bytes with a nonempty view to observe clearing.
        let mut output = NcRawSharedOwner { view: owner.view };
        counts.weak.store(COUNT_LIMIT, Relaxed);
        // SAFETY: The token provides its backing and the request and output are valid.
        let status = unsafe { nc_test_weak_upgrade(token, &requested, &mut output) };
        let seeded_weak = counts.weak.swap(2, Relaxed);
        assert_eq!(status, expected);
        assert!(output.is_null());
        assert_eq!(seeded_weak, COUNT_LIMIT);
        assert_eq!(counts.strong.load(Relaxed), 1);
    }

    let mut output = NcRawSharedOwner::null();
    counts.weak.store(COUNT_LIMIT, Relaxed);
    // SAFETY: The token provides its backing and the request and output are valid.
    let status = unsafe { nc_test_weak_upgrade(token, &IUnknown::INTERFACE_ID, &mut output) };
    let seeded_weak = counts.weak.swap(2, Relaxed);
    assert_eq!(status, NC_OK);
    assert_eq!(output.view, owner.view);
    assert_eq!(seeded_weak, COUNT_LIMIT);
    assert_eq!(counts.strong.load(Relaxed), 2);
    // SAFETY: Each release consumes one credit. No count reference is used afterwards.
    unsafe {
        assert_eq!(nc_test_shared_release(output), 1);
        nc_test_weak_release(token);
        assert_eq!(nc_test_shared_release(owner), 0);
    }
    assert_eq!((lifecycle.destroyed, lifecycle.freed), (1, 1));
}

/// Expiration takes precedence over a stale request even at weak capacity.
#[test]
fn borrowed_expired_upgrade_at_weak_limit() {
    let mut lifecycle = NcLifecycleCounters::default();
    // SAFETY: `lifecycle` lives at this address through final free.
    let owner = unsafe { nc_c_new_shared(&raw mut lifecycle) };
    assert!(owner.view.is_present());
    // SAFETY: The C owner and then the weak token anchor the counts before teardown.
    let counts = unsafe { header_counts(owner.view.object.cast()) };
    let mut token = NcSharedWeakRaw::null();
    // SAFETY: The C owner provides its backing for downgrade and the output is writable.
    assert_eq!(unsafe { nc_test_shared_downgrade(owner.as_raw_shared_borrow(), &mut token) }, NC_OK);
    assert_eq!(token.control, owner.view.object.cast());
    assert_eq!(counts.weak.load(Relaxed), 2);
    // Preload the output's bytes to check that expiration clears both words.
    let mut output = NcRawSharedOwner { view: owner.view };
    // SAFETY: The explicit weak token retains the allocation through value destruction.
    assert_eq!(unsafe { nc_test_shared_release(owner) }, 0);
    assert_eq!(counts.weak.load(Relaxed), 1);

    let stale = NcInterfaceId::new(IUnknown::INTERFACE_ID.iid, NcAbiDigest::EMPTY);
    counts.weak.store(COUNT_LIMIT, Relaxed);
    // SAFETY: The expired token still provides genuine backing and the request and output are valid.
    let status = unsafe { nc_test_weak_upgrade(token, &stale, &mut output) };
    let seeded_weak = counts.weak.swap(1, Relaxed);
    assert_eq!(status, NC_E_DROPPED);
    assert!(output.is_null());
    assert_eq!(seeded_weak, COUNT_LIMIT);
    assert_eq!(counts.strong.load(Relaxed), 0);
    // SAFETY: This is the final weak credit. No count reference is used afterwards.
    unsafe { nc_test_weak_release(token) };
    assert_eq!((lifecycle.destroyed, lifecycle.freed), (1, 1));
}
