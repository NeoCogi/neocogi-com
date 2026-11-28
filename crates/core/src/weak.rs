//! Typed weak COM ownership over an allocator-independent C lifetime protocol.
//!
//! Weak references retain only lifetime bookkeeping. Promotion owns a strong
//! reference before exposing any object state, and never resurrects a destroyed
//! value. Logical domain closure is deliberately independent of this protocol.
use core::{marker::PhantomData, ptr::NonNull};
use crate::lifetime::NcSharedLifetimeState;
use crate::{CanWeakenThreading, ComInterface, ComPtr, ComRaw, IUnknown, NcStatus, ThreadLocal, ThreadSafe, ThreadingModel, NC_E_NOINTERFACE, NC_E_POINTER};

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

/// A typed non-owning reference to a COM object's lifetime.
///
/// Clone/drop retain/release bookkeeping only. `upgrade` returns a temporary
/// strong owner, or None after final strong release. Logical service closure and
/// application membership are separate from object lifetime. The threading
/// marker preserves the originating handle's permissions after object destruction.
///
/// Thread-local weak references cannot be sent or shared with another thread:
/// ```compile_fail
/// use neocogi_com::{WeakComPtr, IUnknown};
/// fn require_send<T: Send>() {}
/// require_send::<WeakComPtr<IUnknown>>();
/// ```
/// ```compile_fail
/// use neocogi_com::{WeakComPtr, IUnknown};
/// fn require_sync<T: Sync>() {}
/// require_sync::<WeakComPtr<IUnknown>>();
/// ```
#[repr(transparent)]
pub struct WeakComPtr<T: ComInterface + ?Sized, M: ThreadingModel = ThreadLocal> {
    /// Exactly one provider-owned weak reference; safe construction requires presence.
    control: NonNull<NcSharedLifetimeState>,
    /// Keeps the requested interface and threading permissions in the static type.
    marker: PhantomData<(*const T, M)>,
}
impl<T: ComInterface + ?Sized, M: ThreadingModel> WeakComPtr<T, M> {
    /// Adopts an owned weak token for this exact interface and threading capability.
    ///
    /// # Safety
    /// A present token must own one weak reference to NcSharedLifetimeState with
    /// matching provider metadata at the canonical allocation address.
    /// Its provider fulfills every advertised interface's signed minimum and
    /// supports promotion and access to the resulting projections under M.
    /// It also upholds atomic promotion, unique control identity, and
    /// allocator-local release through the last weak reference, with the same
    /// mode governing destruction on failed promotion and delayed deallocation.
    /// Null tokens transfer nothing and are rejected.
    ///
    /// Shared and boxed raw states are distinct pointer types:
    /// ```compile_fail
    /// use neocogi_com::{NcSharedWeakRaw, lifetime::NcBoxedLifetimeState};
    /// let _ = NcSharedWeakRaw { control: core::ptr::null_mut::<NcBoxedLifetimeState>() };
    /// ```
    pub unsafe fn from_raw_owned(raw: NcSharedWeakRaw) -> Option<Self> {
        NonNull::new(raw.control).map(|control| Self { control, marker: PhantomData })
    }

    /// Adopts a shared weak output after validating its exact interface identity.
    /// Expired values remain transportable; this never promotes them.
    /// Rejection releases the transferred weak reference exactly once.
    ///
    /// # Safety
    /// A present token transfers one retained genuine shared state with matching
    /// provider metadata/code and the producer threading obligations of
    /// [`Self::from_raw_owned`]. This validates presence and exact interface
    /// identity; supplying boxed backing violates the ABI producer contract.
    #[doc(hidden)]
    pub unsafe fn __nc_from_raw_owned_checked(raw: NcSharedWeakRaw) -> Result<Self, NcStatus> {
        let control = NonNull::new(raw.control).ok_or(NC_E_POINTER)?;
        // SAFETY: the producer establishes shared backing before this call;
        // exact interface rejection still consumes its one shared weak reference.
        if let Err(status) = unsafe { control.as_ref().try_cast(&T::INTERFACE_ID) } {
            unsafe { NcSharedLifetimeState::weak_release(raw.control) };
            return Err(status);
        }
        // Only validated tokens acquire the typed shared-weak invariant.
        Ok(Self { control, marker: PhantomData })
    }
    /// Borrows the control identity without extending or transferring its lifetime.
    pub fn as_raw(&self) -> NcSharedWeakRaw {
        NcSharedWeakRaw { control: self.control.as_ptr() }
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
    /// describes moving the acquired strong count into the returned `ComPtr`.
    pub fn upgrade(&self) -> Result<Option<ComPtr<T, M>>, NcStatus> {
        // SAFETY: self retains the provider token and its original threading mode.
        let raw = unsafe { NcSharedLifetimeState::upgrade(self.control.as_ptr(), &T::INTERFACE_ID) }?;
        match raw {
            Some(raw) => {
                // SAFETY: the shared helper validated T and transfers one strong owner.
                Ok(unsafe {
                    ComPtr::from_raw_owned(ComRaw::<T> {
                        object: raw.object,
                        vtable: raw.vtable.cast(),
                    })
                })
            }
            None => Ok(None),
        }
    }
    /// Transfers this token to the universal COM identity without promotion.
    ///
    /// Every valid COM object supports IUnknown with the same threading capability.
    /// This consumes the existing weak owner without cloning it, querying the
    /// value, or extending its strong lifetime. It is useful for diagnostics and
    /// heterogeneous identity collections without changing the threading mode.
    pub fn into_unknown(self) -> WeakComPtr<IUnknown, M> {
        let control = self.control;
        core::mem::forget(self);
        WeakComPtr { control, marker: PhantomData }
    }

    /// Selects another exact interface without promoting or borrowing the value.
    /// Expired sources retain their immutable class metadata through this observer.
    /// `Step.retainWeak` in `proof/ComProof/Shared.lean` accounts for the new
    /// weak reference while the source keeps the header alive.
    pub fn query<U: ComInterface>(&self) -> Result<WeakComPtr<U, M>, NcStatus> {
        // SAFETY: this observer retains the common shared header and class tables.
        unsafe { self.control.as_ref().try_cast(&U::INTERFACE_ID) }?;
        // SAFETY: validation precedes acquisition and this token remains alive.
        unsafe { self.control.as_ref().weak_retain() };
        Ok(WeakComPtr {
            control: self.control,
            marker: PhantomData,
        })
    }

    /// Transfers this weak token with weaker threading evidence and no count change.
    pub fn into_threading<N: ThreadingModel>(self) -> WeakComPtr<T, N>
    where
        M: CanWeakenThreading<N>,
    {
        WeakComPtr {
            control: core::mem::ManuallyDrop::new(self).control,
            marker: PhantomData,
        }
    }

    /// Restricts cross-thread permission without changing weak ownership or identity.
    pub fn into_thread_local(self) -> WeakComPtr<T, ThreadLocal> {
        self.into_threading()
    }

    /// Compares canonical lifetime identities without promoting either object.
    /// Retaining the control blocks prevents address reuse while comparison is possible.
    pub fn same_object<U: ComInterface + ?Sized, N: ThreadingModel>(&self, other: &WeakComPtr<U, N>) -> bool {
        self.control == other.control
    }
}
impl<T: ComInterface + ?Sized, M: ThreadingModel> Clone for WeakComPtr<T, M> {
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
impl<T: ComInterface + ?Sized, M: ThreadingModel> Drop for WeakComPtr<T, M> {
    /// Releases exactly this weak reference through the allocating provider.
    fn drop(&mut self) {
        // SAFETY: the owned token is consumed once and never accessed afterwards.
        unsafe { NcSharedLifetimeState::weak_release(self.control.as_ptr()) };
    }
}
impl<T: ComInterface + ?Sized, M: ThreadingModel> core::fmt::Debug for WeakComPtr<T, M> {
    /// Reports identity only; formatting does not promote or access the object value.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("WeakComPtr").field(&self.control).finish()
    }
}
// SAFETY: the original ThreadSafe capability requires concurrent lifetime operations
// and permits final destruction on any thread. Local weak handles gain neither trait.
unsafe impl<T: ComInterface + ?Sized> Send for WeakComPtr<T, ThreadSafe> {}
// SAFETY: as above; immutable sharing only invokes the provider's atomic weak protocol.
unsafe impl<T: ComInterface + ?Sized> Sync for WeakComPtr<T, ThreadSafe> {}

/// Obtains a provider weak token while a strong reference keeps its source alive.
///
/// # Safety
/// Source is a matching live object/table pair with the caller's threading capability.
#[inline(never)]
pub(crate) unsafe fn downgrade(source: ComRaw<IUnknown>) -> Result<NcSharedWeakRaw, NcStatus> {
    // SAFETY: caller grants access to the current native ABI's common table prefix.
    let operation = unsafe { (*source.vtable).downgrade }.ok_or(NC_E_NOINTERFACE)?;
    let mut out = NcSharedWeakRaw::null();
    // SAFETY: source remains strong-owned for this synchronous operation.
    let status = unsafe { operation(source.object, &mut out) };
    if status.is_err() {
        return Err(status);
    }
    if !out.is_present() {
        return Err(NC_E_POINTER);
    }
    Ok(out)
}
