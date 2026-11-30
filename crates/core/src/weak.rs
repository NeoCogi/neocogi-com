//! Typed weak COM ownership over an allocator-independent C lifetime protocol.
//!
//! Weak references retain only lifetime bookkeeping. Promotion owns a strong
//! reference before exposing any object state, and never resurrects a destroyed
//! value. Logical domain closure is deliberately independent of this protocol.
use core::{marker::PhantomData, ptr::NonNull};
use crate::lifetime::NcSharedLifetimeState;
use crate::{__NcSupportedBy, ComInterface, ComArc, IUnknown, NcStatus, NC_E_POINTER};

/// An ABI token for one nullable shared lifetime header.
///
/// A present token transfers one shared weak reference to the matching header.
/// A null pointer represents absence and owns nothing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NcSharedWeakRaw {
    /// Header at the allocation's canonical object address, retained through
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

/// Call-scoped native loan of an admitted exact weak token.
#[repr(transparent)]
pub struct NcSharedWeakLender<T: ComInterface + ?Sized> {
    /// Present shared bookkeeping retained by the caller's weak loan.
    control: NonNull<NcSharedLifetimeState>,
    /// Exact interface and signed access capability established at admission.
    marker: PhantomData<fn(*const T) -> *const T>,
}
impl<T: ComInterface + ?Sized> Copy for NcSharedWeakLender<T> {}
impl<T: ComInterface + ?Sized> Clone for NcSharedWeakLender<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: ComInterface + ?Sized> NcSharedWeakLender<T> {
    /// Checks the raw weak pointer and its exact signed interface without retaining.
    ///
    /// # Safety
    /// A present raw pointer lends genuine shared weak backing. The caller
    /// retains it through acquisition. The producer keeps the catalog and
    /// provider code live through all acquired tokens and their promotions.
    /// The exact match supplies T's signed permissions for retain, release,
    /// deallocation and promotion of every acquired token.
    pub unsafe fn from_raw(raw: NcSharedWeakRaw) -> Result<Self, NcStatus> {
        let control = NonNull::new(raw.control).ok_or(NC_E_POINTER)?;
        unsafe { control.as_ref().try_cast(&T::INTERFACE_ID) }?;
        Ok(Self { control, marker: PhantomData })
    }

    /// Acquires one weak credit from the already admitted loan.
    ///
    /// # Safety
    /// The original weak lender keeps this header and exact interface live.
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
    /// Exactly one provider-owned weak reference; safe construction requires presence.
    control: NonNull<NcSharedLifetimeState>,
    /// Keeps the requested interface and threading permissions in the static type.
    marker: PhantomData<fn(*const T) -> *const T>,
}
impl<T: ComInterface + ?Sized> ComWeak<T> {
    /// Adopts an owned weak token for this exact interface and threading capability.
    ///
    /// # Safety
    /// The non-null token must own one weak reference to NcSharedLifetimeState with
    /// matching provider metadata at the canonical allocation address.
    /// Its provider supports atomic promotion and keeps the immutable interface
    /// lookup valid until the last weak reference is released. T's signed
    /// permissions govern promotion and its rollback, including destruction,
    /// and final weak deallocation. A selected projection uses its own signed
    /// permissions. All cleanup uses the originating provider's operations.
    ///
    /// Shared and boxed raw states are distinct pointer types:
    /// ```compile_fail
    /// use neocogi_com::{NcSharedWeakRaw, lifetime::NcBoxedLifetimeState};
    /// let _ = NcSharedWeakRaw { control: core::ptr::null_mut::<NcBoxedLifetimeState>() };
    /// ```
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

    /// Converts a raw weak owner after checking its pointer and exact identity.
    /// Expired values remain transportable; this never promotes them.
    /// Rejection releases the transferred weak reference exactly once.
    ///
    /// # Safety
    /// A present token transfers one retained genuine shared state with matching
    /// provider metadata/code and the producer threading obligations of
    /// [`Self::from_raw`]. This validates presence and exact interface
    /// identity; supplying boxed backing violates the ABI producer contract.
    #[doc(hidden)]
    pub unsafe fn try_from_raw(raw: NcSharedWeakRaw) -> Result<Self, NcStatus> {
        let control = NonNull::new(raw.control).ok_or(NC_E_POINTER)?;
        // SAFETY: the producer establishes shared backing before this call;
        // exact interface rejection still consumes its one shared weak reference.
        if let Err(status) = unsafe { control.as_ref().try_cast(&T::INTERFACE_ID) } {
            unsafe { NcSharedLifetimeState::weak_release(control) };
            return Err(status);
        }
        // Only validated tokens acquire the typed shared-weak invariant.
        Ok(Self { control, marker: PhantomData })
    }
    /// Borrows the control identity without extending or transferring its lifetime.
    pub fn as_raw(&self) -> NcSharedWeakRaw {
        NcSharedWeakRaw { control: self.control.as_ptr() }
    }
    /// Encodes an admitted wire loan without acquiring a credit.
    pub(crate) fn as_lender(&self) -> NcSharedWeakLender<T> {
        NcSharedWeakLender {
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
    /// Acquires the original object if it still exists, validating its exact contract.
    /// Destruction returns None; interface/signature/provider errors remain errors.
    /// `successful_lookup_transfers_acquired_owner` in `proof/ComProof/Shared.lean`
    /// describes moving the acquired strong count into the returned `ComArc`.
    pub fn upgrade(&self) -> Result<Option<ComArc<T>>, NcStatus> {
        // SAFETY: self retains the provider token and its original threading mode.
        let raw = unsafe { NcSharedLifetimeState::upgrade(self.control, &T::INTERFACE_ID) }?;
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
        if !const { T::INTERFACE_ID.const_eq(U::INTERFACE_ID) } {
            // SAFETY: this observer retains the common shared header and class tables.
            unsafe { self.control.as_ref().try_cast(&U::INTERFACE_ID) }?;
        }
        // SAFETY: validation precedes acquisition and this token remains alive.
        unsafe { self.control.as_ref().weak_retain() };
        Ok(ComWeak {
            control: self.control,
            marker: PhantomData,
        })
    }

    /// Compares canonical lifetime identities without promoting either object.
    /// Retaining the control blocks prevents address reuse while comparison is possible.
    pub fn same_object<U: ComInterface + ?Sized>(&self, other: &ComWeak<U>) -> bool {
        self.control == other.control
    }
}
impl<T: ComInterface + ?Sized> Clone for ComWeak<T> {
    /// Retains the same weak control identity, without affecting the strong lifetime.
    fn clone(&self) -> Self {
        // SAFETY: this handle owns a live token while its provider retains another.
        unsafe { self.control.as_ref().weak_retain() };
        Self {
            control: self.control,
            marker: PhantomData,
        }
    }
}
impl<T: ComInterface + ?Sized> Drop for ComWeak<T> {
    /// Releases exactly this weak reference through the allocating provider.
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
// SAFETY: as above; immutable sharing only invokes the provider's atomic weak protocol.
unsafe impl<T: ComInterface + ?Sized> Sync for ComWeak<T> where T: Send + Sync {}
