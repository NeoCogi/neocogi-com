//! Call-scoped exclusive format objects for borrowed or fixed-capacity storage.
//!
//! These adapters provide the interface for ordinary COM calls for the lifetime of the borrow.
//! Owned format objects use the facade's ordinary COM allocation/lifetime path.

use core::{
    cell::{Cell, UnsafeCell},
    ffi::c_void,
    ops::{Deref, DerefMut},
    ptr::NonNull,
};
use crate::{ComInterface, ComMut, IUnknown, NcStatus, NC_E_BUSY, __NcSupportedBy, arc::NonNullComRaw};

/// Owns one scoped implementation while providing nonretainable COM references.
/// Implementation storage stays local; every borrowed capability is bounded by this
/// owner's lifetime and every mutable ABI entry holds a ScopedComWriteGuard.
/// UnsafeCell is required by foreign aliasing; the busy gate excludes reentrant
/// mutable calls before any Rust reference to the implementation is constructed.
pub struct ScopedComObject<T> {
    /// Implementation storage accessed only under the call gate.
    value: UnsafeCell<T>,
    /// Whether an ABI method currently has exclusive access to the implementation.
    busy: Cell<bool>,
}
impl<T> ScopedComObject<T> {
    /// Starts an idle scope, retaining all borrowed data inside T's own lifetime.
    pub fn new(value: T) -> Self {
        Self {
            value: UnsafeCell::new(value),
            busy: Cell::new(false),
        }
    }
    /// Recovers the implementation after every borrowed capability and call has ended.
    pub fn into_inner(self) -> T {
        self.value.into_inner()
    }
    /// Provides mutable method access to this scope's signed local interface.
    ///
    /// # Safety
    /// The table's thunks must use this exact ScopedComObject<T> storage, reject retained
    /// ownership, and guard all implementation access with borrow_mut. I's metadata must
    /// describe that table. The Rust borrow keeps both the scope and T alive.
    pub(crate) unsafe fn interface<I: ComInterface + __NcSupportedBy<IUnknown>>(&mut self, table: &'static I::VTable) -> ComMut<'_, I> {
        // SAFETY: the caller proves the typed table; this borrow retains storage.
        unsafe {
            ComMut::from_present_borrowed(NonNullComRaw {
                object: NonNull::from(self).cast(),
                vtable: NonNull::from(table),
            })
        }
    }
    /// Acquires one typed write guard before touching foreign-addressed implementation state.
    ///
    /// # Safety
    /// this must identify a live ScopedComObject<T>, retained for the complete guard. All
    /// other accesses must use the same gate. Calls stay on the thread that created the scope.
    pub unsafe fn borrow_mut<'a>(this: NonNull<c_void>) -> Result<ScopedComWriteGuard<'a, T>, NcStatus>
    where
        T: 'a,
    {
        // SAFETY: the caller supplies this scope's exact live allocation.
        let scope = unsafe { this.cast::<Self>().as_ref() };
        if scope.busy.replace(true) {
            return Err(NC_E_BUSY);
        }
        Ok(ScopedComWriteGuard { scope })
    }
}
/// Exclusive write access to a ScopedComObject while its busy gate is held.
/// Deref reborrows implementation state; no T reference survives releasing the gate.
pub struct ScopedComWriteGuard<'a, T> {
    /// Retained scope, including its shared reentrancy gate and mutable slot.
    scope: &'a ScopedComObject<T>,
}
impl<T> Deref for ScopedComWriteGuard<'_, T> {
    type Target = T;
    /// Reborrows initialized state only while this guard holds the gate.
    fn deref(&self) -> &T {
        // SAFETY: this guard holds exclusive access to the implementation.
        unsafe { &*self.scope.value.get() }
    }
}
impl<T> DerefMut for ScopedComWriteGuard<'_, T> {
    /// The gate proves exclusive access for this reborrow.
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: the gate excludes every other implementation reference.
        unsafe { &mut *self.scope.value.get() }
    }
}
impl<T> Drop for ScopedComWriteGuard<'_, T> {
    /// Allows another mutable borrow once this guard's reborrows have ended.
    fn drop(&mut self) {
        self.scope.busy.set(false);
    }
}
