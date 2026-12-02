//! Typed storage hooks used by generated classes.

#[cfg(feature = "alloc")]
mod storage;
#[cfg(feature = "alloc")]
pub use storage::{__ComBoxedInner, __ComSharedInner};

use core::{ffi::c_void, ptr::NonNull};
use neocogi_com::NcStatus;

/// Construction proof connecting generated projections to a concrete Rust value.
///
/// # Safety
///
/// An implementation recovers the exact initialized value from its class's
/// shared or boxed storage. The interface tables and the lifetime header must
/// agree for every instance. Shared storage permits only shared value access.
/// Every advertised interface fulfills its own signed threading minimum.
/// Shared and boxed owners carry the mode of their selected interface. The supplied mode covers inherited and
/// same-object dispatch, retain, release, promotion and implementation cleanup where
/// applicable. A transferable handle can put destruction or deallocation on a
/// different thread, including deallocation after the final weak release.
pub unsafe trait ComObject: Sized + 'static {
    /// The allocating module's `IUnknown` vtable, also stored in `VTABLES[0]`.
    const UNKNOWN_VTABLE: &'static crate::IUnknownVTable;
    /// Immutable exact tables for this storage. Slot zero holds IUnknown.
    const VTABLES: &'static [*const crate::IUnknownVTable];

    /// Recovers the live target for a shared borrow.
    ///
    /// # Safety
    /// The receiver must address the exact matching initialized storage.
    /// The caller must retain the implementation and grant shared target access for
    /// the requested lifetime.
    unsafe fn borrow_abi_ref<'a>(object: NonNull<c_void>) -> Result<&'a Self, NcStatus>;
}

/// Construction proof for the exclusive access of a uniquely owned COM value.
///
/// # Safety
/// The class must use boxed storage. Every mutable access derives from the
/// sole owner or an already authorized exclusive reborrow.
pub unsafe trait ComExclusiveObject: ComObject {
    /// Recovers an exclusive reborrow of the live target.
    ///
    /// # Safety
    /// The receiver must address the exact matching initialized storage.
    /// The caller must retain the implementation and grant exclusive target access
    /// for the requested lifetime.
    unsafe fn borrow_abi_mut<'a>(object: NonNull<c_void>) -> Result<&'a mut Self, NcStatus>;
}
