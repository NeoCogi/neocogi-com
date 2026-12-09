//! Visibility checks for the two refcount-to-cleanup synchronization edges.

use super::{WorkerShared, shared_owner};
use crate::{
    ComArc, ComInterface, ComRaw, IUnknownVTable,
    lifetime::{NcObjectTypeInfo, NcSharedLifetimeState},
};
use core::{
    ffi::c_void,
    mem::MaybeUninit,
    ptr,
    sync::atomic::{AtomicUsize, Ordering},
};
use std::{boxed::Box, sync::Mutex, thread};

/// Header-first fixture with separate payload and allocation lifetimes.
#[repr(C)]
struct Storage {
    control: NcSharedLifetimeState,
    /// Destroyed at final strong release. The peer mutates it under its mutex.
    payload: MaybeUninit<Mutex<u32>>,
    /// Written by the destructor and read only by the final deallocator.
    destroyed: bool,
}

static TABLE: IUnknownVTable = IUnknownVTable {
    interface_id: &WorkerShared::INTERFACE_ID,
};
static CLASS_TABLE: crate::NcObjectUnknownVTable = crate::NcObjectUnknownVTable::ordinary(concat!(module_path!(), "::Ordering"));
static CLASS: NcObjectTypeInfo = NcObjectTypeInfo {
    destroy_value,
    deallocate,
    interfaces: [CLASS_TABLE.as_unknown_ptr(), &TABLE as *const IUnknownVTable].as_ptr(),
    interface_count: 2,
};

/// Observe prior payload use, then publish an allocation-only marker.
unsafe extern "C" fn destroy_value(object: *mut c_void) {
    let storage = object.cast::<Storage>();
    // SAFETY: Final strong release grants sole access to the initialized
    // payload. get_mut reads it without acquiring the mutex.
    let payload = unsafe { &mut (*storage).payload };
    assert_eq!(*unsafe { payload.assume_init_mut() }.get_mut().unwrap(), 1);
    // SAFETY: This callback destroys the value once under the implicit weak.
    unsafe {
        payload.assume_init_drop();
        ptr::addr_of_mut!((*storage).destroyed).write(true);
    }
}

/// Observe final strong cleanup before returning storage to its allocator.
unsafe extern "C" fn deallocate(object: *mut c_void) {
    let storage = object.cast::<Storage>();
    // SAFETY: Final weak release follows destruction and owns the allocation.
    // MaybeUninit leaves the already destroyed payload alone.
    unsafe {
        assert!(ptr::addr_of!((*storage).destroyed).read());
        drop(Box::from_raw(storage));
    }
}

/// Construct one exact owner of initialized fixture storage.
fn new_owner(payload: u32) -> ComArc<WorkerShared> {
    let storage = Box::into_raw(Box::new(Storage {
        control: NcSharedLifetimeState::new(&CLASS),
        payload: MaybeUninit::new(Mutex::new(payload)),
        destroyed: false,
    }));
    // SAFETY: The exact catalog and common header match and the initialized
    // allocation transfers its first strong credit.
    unsafe { ComArc::from_raw(shared_owner(ComRaw { object: storage.cast(), vtable: &TABLE })) }
}

/// Observe the earlier decrement on its own counter. Coherence orders our
/// final decrement after that observation. A Relaxed load does not publish
/// the accesses that the final release must see.
fn wait_for_final_credit(count: &AtomicUsize) {
    while count.load(Ordering::Relaxed) != 1 {
        thread::yield_now();
    }
}

/// The final strong releaser's destructor observes a different owner's write.
#[test]
fn final_strong_release_observes_peer_write() {
    let owner = new_owner(0);
    let peer = owner.clone();
    thread::scope(|scope| {
        scope.spawn(move || {
            let storage = peer.as_raw().object.cast::<Storage>();
            // SAFETY: This owner protects the initialized payload through the
            // mutex guard's lifetime. The guard ends before retiring the owner.
            *unsafe { (*storage).payload.assume_init_ref() }.lock().unwrap() = 1;
            drop(peer);
        });
        let control = owner.as_raw().object.cast::<NcSharedLifetimeState>();
        // SAFETY: This owner keeps the header live through the final-credit poll.
        wait_for_final_credit(unsafe { &(*control).strong_count });
        drop(owner);
    });
}

/// The final weak releaser sees the destructor's write before freeing storage.
#[test]
fn final_weak_release_observes_destructor_write() {
    let owner = new_owner(1);
    let weak = owner.downgrade();
    thread::scope(|scope| {
        scope.spawn(move || {
            let control = weak.as_raw().control;
            // SAFETY: The weak token keeps the header live through the poll.
            wait_for_final_credit(unsafe { &(*control).weak_count });
            drop(weak);
        });
        drop(owner);
    });
}
