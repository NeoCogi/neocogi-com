//! Typed weak COM ownership over an allocator-independent C lifetime protocol.
//!
//! Weak references retain only lifetime bookkeeping. Promotion owns a strong
//! reference before exposing any object state, and never resurrects a destroyed
//! value. Logical domain closure is deliberately independent of this protocol.
use core::{marker::PhantomData, ptr::NonNull};
use crate::lifetime::NcSharedLifetimeState;
use crate::{__NcSupportedBy, ComInterface, ComArc, IUnknown, NcStatus};

/// A nullable pointer to a shared lifetime header.
///
/// The ABI slot or producer determines ownership. [`ComWeak::as_raw`] borrows
/// an existing weak reference while its owner keeps the header live.
/// [`ComWeak::into_raw`] transfers one weak reference which the receiver must
/// release. Copying this record leaves the weak count unchanged. A null pointer
/// represents absence.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NcSharedWeakRaw {
    /// Header at the allocation address, retained through
    /// shared weak operations even after the concrete value is destroyed.
    pub control: *mut NcSharedLifetimeState,
}
impl NcSharedWeakRaw {
    /// Empty output initialized before every fallible lifetime operation.
    pub const fn null() -> Self {
        Self { control: core::ptr::null_mut() }
    }
    /// Presence proves shape only; foreign validity remains an unsafe obligation.
    pub fn is_present(self) -> bool {
        !self.control.is_null()
    }
}

/// Call-scoped native borrow of a weak reference to interface `T`.
#[repr(transparent)]
pub struct NcSharedWeakBorrow<T: ComInterface + ?Sized> {
    /// Present shared bookkeeping retained by the caller's weak borrow.
    pub(crate) control: NonNull<NcSharedLifetimeState>,
    /// The source weak reference supplies this exact interface and its threading permissions.
    pub(crate) marker: PhantomData<fn(*const T) -> *const T>,
}
impl<T: ComInterface + ?Sized> Copy for NcSharedWeakBorrow<T> {}
impl<T: ComInterface + ?Sized> Clone for NcSharedWeakBorrow<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: ComInterface + ?Sized> NcSharedWeakBorrow<T> {
    /// Increments the weak count and returns an owner of that weak reference.
    ///
    /// # Safety
    /// The original weak reference keeps this header live and establishes the
    /// exact interface `T`. The target may already have expired.
    pub(crate) unsafe fn retain(self) -> ComWeak<T> {
        unsafe { self.control.as_ref().weak_retain() };
        unsafe { ComWeak::from_present_owned(self.control) }
    }
}

/// A typed non-owning reference to a COM object's lifetime.
///
/// Clone/drop retain/release bookkeeping only. `upgrade` returns a temporary
/// strong owner, or None after final strong release. Logical service closure and
/// application membership are separate from object lifetime. The threading
/// marker preserves the originating handle's permissions after object destruction.
///
/// Thread-local weak references cannot be sent or shared with another thread:
/// ```compile_fail
/// use neocogi_com::{ComWeak, IUnknown};
/// fn require_send<T: Send>() {}
/// require_send::<ComWeak<IUnknown>>();
/// ```
/// ```compile_fail
/// use neocogi_com::{ComWeak, IUnknown};
/// fn require_sync<T: Sync>() {}
/// require_sync::<ComWeak<IUnknown>>();
/// ```
#[repr(transparent)]
pub struct ComWeak<T: ComInterface + ?Sized> {
    /// Exactly one implementation-owned weak reference; safe construction requires presence.
    control: NonNull<NcSharedLifetimeState>,
    /// Keeps the requested interface and threading permissions in the static type.
    marker: PhantomData<fn(*const T) -> *const T>,
}
impl<T: ComInterface + ?Sized> ComWeak<T> {
    /// Takes ownership of one raw weak reference for `T` with its signed threading permissions.
    ///
    /// # Safety
    /// The non-null token must own one weak reference to NcSharedLifetimeState with
    /// metadata at the original allocation address. Its immutable interface tables
    /// must contain the exact signed interface `T` for the token’s entire lifetime.
    /// The allocation supports atomic promotion until strong zero. T's signed
    /// permissions govern promotion and its rollback, including destruction,
    /// and final weak deallocation. A selected projection uses its own signed
    /// permissions. All cleanup uses the originating implementation's operations.
    ///
    /// Shared and boxed raw states are distinct pointer types:
    /// ```compile_fail
    /// use neocogi_com::{NcSharedWeakRaw, lifetime::NcBoxedLifetimeState};
    /// let _ = NcSharedWeakRaw { control: core::ptr::null_mut::<NcBoxedLifetimeState>() };
    /// ```
    /// The retained header supplies [`crate::lifetime::NcObjectTypeInfo`] with
    /// the full owned class table at slot zero, including after destruction.
    pub unsafe fn from_raw(raw: NcSharedWeakRaw) -> Self {
        unsafe { Self::from_present_owned(NonNull::new_unchecked(raw.control)) }
    }

    /// Receives an already present retained weak reference.
    ///
    /// # Safety
    /// The original header supplies the exact contract and one owned weak credit.
    pub(crate) unsafe fn from_present_owned(control: NonNull<NcSharedLifetimeState>) -> Self {
        Self { control, marker: PhantomData }
    }

    /// Borrows the shared header while this weak owner keeps it live.
    /// The resulting pointer grants no independent weak reference.
    pub fn as_raw(&self) -> NcSharedWeakRaw {
        NcSharedWeakRaw { control: self.control.as_ptr() }
    }
    /// Encodes a borrowed ABI view of this token without acquiring a credit.
    pub(crate) fn as_weak_borrow(&self) -> NcSharedWeakBorrow<T> {
        NcSharedWeakBorrow {
            control: self.control,
            marker: PhantomData,
        }
    }
    /// Transfers this handle's one weak reference to an ABI caller.
    pub fn into_raw(self) -> NcSharedWeakRaw {
        let raw = self.as_raw();
        core::mem::forget(self);
        raw
    }
    /// Acquires one strong owner of the same interface `T` if its value is live.
    /// Terminal strong zero returns `Ok(None)`. Each successful call on this weak
    /// handle selects the same `T` in the allocation's immutable interface tables.
    /// `successful_lookup_transfers_acquired_owner` in `proof/ComProof/Shared.lean`
    /// describes moving the acquired strong count into the returned `ComArc`.
    pub fn upgrade(&self) -> Result<Option<ComArc<T>>, NcStatus> {
        // SAFETY: self retains the implementation token and its original threading mode.
        let raw = unsafe {
            NcSharedLifetimeState::upgrade(self.control, |header| {
                if const { T::INTERFACE_ID.const_eq(IUnknown::INTERFACE_ID) } {
                    Ok(header.iunknown_vtable())
                } else {
                    header.try_cast(&T::INTERFACE_ID)
                }
            })
        }?;
        Ok(raw.map(|view| {
            // SAFETY: promotion validated T and acquired one credit on the original object.
            unsafe { ComArc::__nc_from_non_null_parts(view.object, view.vtable.cast()) }
        }))
    }
    /// Transfers this token to the universal COM identity without promotion.
    ///
    /// Every valid COM object supports IUnknown with Local threading.
    /// This consumes the existing weak owner without cloning it, querying the
    /// value, or extending its strong lifetime. It is useful for diagnostics and
    /// heterogeneous identity collections.
    pub fn into_unknown(self) -> ComWeak<IUnknown> {
        let control = self.control;
        core::mem::forget(self);
        ComWeak { control, marker: PhantomData }
    }

    /// Selects another exact interface without promoting or borrowing the value.
    /// Expired sources retain their immutable class metadata through this observer.
    /// `Step.retainWeak` in `proof/ComProof/Shared.lean` accounts for the new
    /// weak reference while the source keeps the header alive.
    pub fn query<U>(&self) -> Result<ComWeak<U>, NcStatus>
    where
        U: ComInterface + __NcSupportedBy<T>,
    {
        if !const { T::INTERFACE_ID.const_eq(U::INTERFACE_ID) || U::INTERFACE_ID.const_eq(IUnknown::INTERFACE_ID) } {
            // SAFETY: this observer retains the common shared header and class tables.
            unsafe { self.control.as_ref().try_cast(&U::INTERFACE_ID) }?;
        }
        // SAFETY: This token retains the control and establishes membership for
        // its own interface and IUnknown. Other identities were found above.
        unsafe { self.control.as_ref().weak_retain() };
        Ok(ComWeak {
            control: self.control,
            marker: PhantomData,
        })
    }

    /// Acquires a weak credit or returns `NC_E_OUT_OF_RANGE` on exhaustion.
    pub fn try_clone(&self) -> Result<Self, NcStatus> {
        // SAFETY: self retains the header and establishes the selected interface.
        unsafe { self.control.as_ref().try_weak_retain() }?;
        Ok(Self {
            control: self.control,
            marker: PhantomData,
        })
    }

    /// Compares allocation addresses without promoting either object.
    /// Retaining the control blocks prevents address reuse while comparison is possible.
    pub fn same_object<U: ComInterface + ?Sized>(&self, other: &ComWeak<U>) -> bool {
        self.control == other.control
    }
}
impl<T: ComInterface + ?Sized> Clone for ComWeak<T> {
    /// Retains the same weak control identity, without affecting the strong lifetime.
    fn clone(&self) -> Self {
        // SAFETY: this handle owns a live token while its implementation retains another.
        unsafe { self.control.as_ref().weak_retain() };
        Self {
            control: self.control,
            marker: PhantomData,
        }
    }
}
impl<T: ComInterface + ?Sized> Drop for ComWeak<T> {
    /// Releases exactly this weak reference through the allocating module.
    fn drop(&mut self) {
        // SAFETY: the owned token is consumed once and never accessed afterwards.
        unsafe { NcSharedLifetimeState::weak_release(self.control) };
    }
}
impl<T: ComInterface + ?Sized> core::fmt::Debug for ComWeak<T> {
    /// Reports identity only; formatting does not promote or access the object value.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("ComWeak").field(&self.control).finish()
    }
}
// SAFETY: the original Shared capability requires concurrent lifetime operations
// and permits final destruction on any thread. Local weak handles gain neither trait.
unsafe impl<T: ComInterface + ?Sized> Send for ComWeak<T> where T: Send + Sync {}
// SAFETY: as above; immutable sharing only invokes the implementation's atomic weak protocol.
unsafe impl<T: ComInterface + ?Sized> Sync for ComWeak<T> where T: Send + Sync {}
