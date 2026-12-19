//! Typed storage hooks used by generated classes.

#[cfg(feature = "alloc")]
mod storage;
#[cfg(feature = "alloc")]
pub use storage::{__ComBoxedInner, __ComSharedInner};

use core::{ffi::c_void, ptr::NonNull};
use neocogi_com::{ComObject, NcStatus};

/// Construction proof for the exclusive access of a uniquely owned COM value.
///
/// # Safety
/// The class must use boxed storage. Every mutable access derives from the
/// sole owner or an already authorized exclusive reborrow.
pub unsafe trait ComExclusiveObject: ComObject {
    /// Admits an exclusive call and reborrows its live target. Generated
    /// boxes always grant this reborrow. A custom implementation must grant
    /// every valid plain ordinary call, including inherited calls. Refusal
    /// requires a declared error arm or the scoped callback protocol.
    ///
    /// # Safety
    /// The receiver must address the exact matching initialized storage.
    /// The caller must retain the implementation and grant exclusive target access
    /// for the requested lifetime.
    unsafe fn borrow_abi_mut<'a>(object: NonNull<c_void>) -> Result<&'a mut Self, NcStatus>;
}
