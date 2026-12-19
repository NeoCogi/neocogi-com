//! Owning and borrowed smart pointers for reference-counted COM interfaces.
//!
//! [`ComArc`] models one owned reference and retains/releases the allocation on
//! clone/drop. [`ComRef`] provides shared method access and [`ComMut`] provides mutable method access.
//! The signed interface determines thread permissions. A borrow stays valid only within the source lifetime.
//! All of these views use the same C object/table pair.
//!
//! | Rust handle | Required for Send | Required for Sync |
//! |---|---|---|
//! | `ComArc`, `ComWeak` | Send and Sync | Send and Sync |
//! | `ComBox`, `ComMut` | Send | Sync |
//! | `ComRef` | Sync | Sync |
//!
//! `proof/ComProof/Borrow.lean` models the authority of the borrows.
//! `read_worker_requires_sync` and `writing_worker_checks_returned_permission`
//! describe the evidence behind the borrow thread bounds.
//!
//! [`ComArc::query`] acquires another reference of the exact selected interface.
//! The new handle may have weaker permissions and the original retains its type.
//! The caller checks the signed target bound before querying native metadata.
//! A lifetime counter protects ownership. The implementation also owes its signed
//! method, aliasing and lifecycle guarantees.

use core::{ffi::c_void, marker::PhantomData, ptr::NonNull};

use crate::{ComInterface, ComRaw, NC_E_POINTER, NcRawSharedBorrow, NcRawSharedOwner, NcStatus, __NcSupportedBy, lifetime::NcSharedLifetimeState};

/// Private non-null object/table pair shared by Rust owners and borrowed wrappers.
/// Non-null fields preserve the niche of the enclosing optional Rust handle.
/// These repr(C) fields match ComRaw for borrowed wrappers.
#[repr(C)]
pub(crate) struct NonNullComRaw<T: ComInterface + ?Sized> {
    /// Object storage retained or borrowed by the enclosing safe handle.
    pub(crate) object: NonNull<c_void>,
    /// Matching immutable selected method table.
    pub(crate) vtable: NonNull<T::VTable>,
}
impl<T: ComInterface + ?Sized> Copy for NonNullComRaw<T> {}
impl<T: ComInterface + ?Sized> Clone for NonNullComRaw<T> {
    /// Copies addresses without changing the enclosing handle's ownership policy.
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: ComInterface + ?Sized> NonNullComRaw<T> {
    /// Returns the object and table pointers when both are non-null.
    pub(crate) fn new(raw: ComRaw<T>) -> Option<Self> {
        Some(Self {
            object: NonNull::new(raw.object)?,
            vtable: NonNull::new(raw.vtable.cast_mut())?,
        })
    }

    /// Constructs the pair from two pointers the caller knows are non-null.
    ///
    /// # Safety
    /// Both raw words are non-null.
    pub(crate) unsafe fn from_present(raw: ComRaw<T>) -> Self {
        Self {
            object: unsafe { NonNull::new_unchecked(raw.object) },
            vtable: unsafe { NonNull::new_unchecked(raw.vtable.cast_mut()) },
        }
    }

    /// Returns the pair when the optional slot contains a non-null object.
    ///
    /// # Safety
    /// The two words are either both null or both non-null.
    unsafe fn from_optional(raw: ComRaw<T>) -> Option<Self> {
        let object = NonNull::new(raw.object)?;
        // SAFETY: By the caller's contract, a non-null object has a non-null table.
        let vtable = unsafe { NonNull::new_unchecked(raw.vtable.cast_mut()) };
        Some(Self { object, vtable })
    }

    /// Borrows a C record without transferring a reference.
    pub(crate) fn as_raw(self) -> ComRaw<T> {
        ComRaw {
            object: self.object.as_ptr(),
            vtable: self.vtable.as_ptr(),
        }
    }
}

/// Call-scoped borrow of a shared owner and its exact interface table.
/// A copy borrows the original owner and acquires no ownership credit.
#[repr(transparent)]
pub struct NcSharedBorrow<T: ComInterface + ?Sized> {
    /// Both addresses are non-null and stay live under the caller's borrow.
    pub(crate) raw: NonNullComRaw<T>,
}

impl<T: ComInterface + ?Sized> Copy for NcSharedBorrow<T> {}
impl<T: ComInterface + ?Sized> Clone for NcSharedBorrow<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: ComInterface + ?Sized> NcSharedBorrow<T> {
    /// Increments the strong count and returns an owner with the same pair.
    ///
    /// # Safety
    /// The borrowed owner keeps the common shared header and exact table live through retention.
    pub(crate) unsafe fn retain(self) -> ComArc<T> {
        unsafe { self.raw.object.cast::<NcSharedLifetimeState>().as_ref().retain() };
        ComArc { raw: self.raw }
    }
}

/// One shared ownership credit and a corresponding exact interface view.
///
/// All facets use the allocation's common shared header. Cloning retains once.
/// Releasing the final strong credit runs the implementation's concrete destructor
/// through that header, irrespective of the selected facet.
#[repr(transparent)]
pub struct ComArc<T: ComInterface + ?Sized> {
    /// Exact object and method table, also used as storage for borrowed views.
    raw: NonNullComRaw<T>,
}

/// Generated bridge from a concrete shared implementation to its SDK allocator.
#[doc(hidden)]
pub trait __NcSharedConstructor: Sized + 'static {
    /// Publishes the exact selected interface directly from the concrete value.
    fn __nc_construct_shared<I>(self) -> ComArc<I>
    where
        I: ComInterface + __NcSupportedBy<Self>;

    /// Fallibly publishes the exact selected interface from the concrete value.
    fn __nc_try_construct_shared<I>(self) -> Result<ComArc<I>, NcStatus>
    where
        I: ComInterface + __NcSupportedBy<Self>;
}

impl<I: ComInterface> ComArc<I> {
    /// Allocates one shared implementation and selects its exact signed interface.
    ///
    /// The concrete value must satisfy the selected interface's Rust bounds.
    /// Building the call requires that interface in the implementation's static table array.
    pub fn new<T: __NcSharedConstructor>(value: T) -> Self
    where
        I: __NcSupportedBy<T>,
    {
        value.__nc_construct_shared()
    }

    /// Allocates one shared implementation or returns `NC_E_OUT_OF_MEMORY`.
    /// Allocation refusal drops the value without publishing an owner.
    pub fn try_new<T: __NcSharedConstructor>(value: T) -> Result<Self, NcStatus>
    where
        I: __NcSupportedBy<T>,
    {
        value.__nc_try_construct_shared()
    }
}

// SAFETY: signed Shared construction grants concurrent calls and arbitrary-thread cleanup.
unsafe impl<T: ComInterface + ?Sized> Send for ComArc<T> where T: Send + Sync {}
// SAFETY: the same signed guarantee permits simultaneous calls through aliases.
unsafe impl<T: ComInterface + ?Sized> Sync for ComArc<T> where T: Send + Sync {}

/// Shared method access to a live COM interface for the lifetime of the borrow.
///
/// The signed interface determines worker permissions. Copying the view leaves
/// ownership unchanged. Shared owners, boxed owners and call-scoped implementations
/// can all provide the live target for shared access.
/// `Trace.shared_never_writes` in `proof/ComProof/Borrow.lean` covers a tree
/// with shared source permission. An implementation may still synchronize its own fields.
///
/// ```compile_fail
/// use neocogi_com::{ComArc, ComRef, IUnknown};
/// fn escape(owner: ComArc<IUnknown>) -> ComRef<'static, IUnknown> {
///     owner.as_com_ref()
/// }
/// ```
pub struct ComRef<'a, T: ComInterface + ?Sized> {
    /// Present pair borrowed for the declared lifetime.
    raw: NonNullComRaw<T>,
    /// Ties the view to the lifetime of its source borrow.
    _interface: PhantomData<&'a T>,
}
impl<T: ComInterface + ?Sized> Copy for ComRef<'_, T> {}
impl<T: ComInterface + ?Sized> Clone for ComRef<'_, T> {
    /// Copies only an existing borrow, never another owned reference.
    fn clone(&self) -> Self {
        *self
    }
}
// SAFETY: the signed Sync guarantee permits shared target access from a worker.
unsafe impl<T: ComInterface + ?Sized + Sync> Send for ComRef<'_, T> {}
// SAFETY: the same signed Sync guarantee permits simultaneous shared access.
unsafe impl<T: ComInterface + ?Sized + Sync> Sync for ComRef<'_, T> {}

/// Exclusive target access to a live COM interface.
///
/// The signed interface determines worker permissions. The borrow holds exclusive
/// authority for its lifetime and can make shorter shared or exclusive reborrows.
/// `exclusive_source_suspends_source_access` in `proof/ComProof/Borrow.lean` also
/// applies when an exclusive receiver provides a read-only result.
pub struct ComMut<'a, T: ComInterface + ?Sized> {
    /// Present pair borrowed for the declared lifetime.
    raw: NonNullComRaw<T>,
    /// Ties the view to the mutable borrow that provided exclusive access.
    _interface: PhantomData<&'a mut T>,
}

// SAFETY: transferring the exclusive borrow requires the signed Send permission.
// Sharing the borrow permits shared method access and requires signed Sync.
unsafe impl<T: ComInterface + ?Sized + Send> Send for ComMut<'_, T> {}
unsafe impl<T: ComInterface + ?Sized + Sync> Sync for ComMut<'_, T> {}

impl<T: crate::ComRustInterface> core::ops::Deref for ComArc<T> {
    type Target = T::Wrapper;
    /// Provides a transparent method view over this pair without allocating or retaining.
    fn deref(&self) -> &Self::Target {
        // SAFETY: this owner retains the pair/table and its threading evidence.
        T::__nc_wrapper_ref(unsafe { crate::ComInterfacePointer::borrow_pair(&self.raw) })
    }
}
impl<T: crate::ComRustInterface> core::ops::Deref for ComRef<'_, T> {
    type Target = T::Wrapper;
    /// Provides method access within the existing borrowed lifetime.
    fn deref(&self) -> &Self::Target {
        // SAFETY: the existing source borrow certifies this table and call lifetime.
        T::__nc_wrapper_ref(unsafe { crate::ComInterfacePointer::borrow_pair(&self.raw) })
    }
}
impl<T: crate::ComRustInterface> core::ops::Deref for ComMut<'_, T> {
    type Target = T::Wrapper;
    /// Reborrows the mutable interface as a shared method view.
    fn deref(&self) -> &Self::Target {
        // SAFETY: The borrow source keeps the matching object and table alive.
        T::__nc_wrapper_ref(unsafe { crate::ComInterfacePointer::borrow_pair(&self.raw) })
    }
}
impl<T: crate::ComRustInterface> core::ops::DerefMut for ComMut<'_, T> {
    /// Provides mutable lookup using this exclusive target borrow.
    fn deref_mut(&mut self) -> &mut Self::Target {
        // SAFETY: mutable lookup cannot replace the opaque unsized pair storage.
        T::__nc_wrapper_mut(unsafe { crate::ComInterfacePointer::borrow_pair_mut(&mut self.raw) })
    }
}
impl<T: ComInterface + ?Sized> ComArc<T> {
    /// Takes ownership of the raw pair's existing strong reference.
    ///
    /// # Safety
    /// A complete record must identify a live T implementation with a valid
    /// reference on a common shared header at the original object address.
    /// The header's immutable table array includes this view's exact signed identity,
    /// even if the incoming callable table is an alternate for that identity.
    /// The table must honor the output guarantees of [`ComInterface`].
    /// The header supplies [`crate::lifetime::NcObjectTypeInfo`] with the full
    /// owned class table at slot zero.
    /// The selected interface authorizes the implementation lifecycle on this thread
    /// and any worker it permits. Both addresses must be non-null.
    pub unsafe fn from_raw(raw: NcRawSharedOwner<T>) -> Self {
        Self {
            raw: unsafe { NonNullComRaw::from_present(raw.view) },
        }
    }

    /// Checks a complete shared transfer and preserves its supplied callable table.
    /// Rejection releases the original credit. An incomplete pair transfers none.
    ///
    /// # Safety
    /// A complete pair transfers one genuine shared credit as described by
    /// [`Self::from_raw`], except that its selected interface may be wrong.
    /// Its vtable prefix and any present identity and digest remain readable
    /// until validation finishes. The backing and cleanup remain valid on rejection.
    pub unsafe fn try_from_raw(owner: NcRawSharedOwner<T>) -> Result<Self, NcStatus> {
        let raw = NonNullComRaw::new(owner.view).ok_or(NC_E_POINTER)?;
        // SAFETY: the raw caller supplies a complete transfer on genuine backing.
        unsafe { raw::check_shared_transfer(raw.object, raw.vtable.cast(), &T::INTERFACE_ID) }?;
        Ok(Self { raw })
    }

    /// Takes ownership of a present strong reference or returns `None` for absence.
    ///
    /// # Safety
    /// Absence is two null words. A present record satisfies the exact interface,
    /// shared backing, permissions, and ownership obligations of [`Self::from_raw`].
    #[doc(hidden)]
    pub unsafe fn from_optional_raw(raw: NcRawSharedOwner<T>) -> Option<Self> {
        // SAFETY: This nullable raw import supplies absence or one established strong transfer.
        unsafe { NonNullComRaw::from_optional(raw.view) }.map(|raw| Self { raw })
    }

    /// Publishes one transferred strong owner from already present parts.
    ///
    /// # Safety
    /// The non-null pair transfers the credit and satisfies the same backing,
    /// exact callable view and signed permissions as `from_raw`.
    #[doc(hidden)]
    pub unsafe fn __nc_from_non_null_parts(object: NonNull<c_void>, vtable: NonNull<T::VTable>) -> Self {
        Self { raw: NonNullComRaw { object, vtable } }
    }

    /// Identifies the class through the owned allocation's type information.
    /// The selected callable interface does not affect this identity.
    pub fn com_typeid(&self) -> crate::TypeId {
        // SAFETY: this typed owner retains the matching lifetime header and
        // the allocating class's immutable extended table.
        let table = unsafe { self.raw.object.cast::<NcSharedLifetimeState>().as_ref().type_info().class_table() };
        crate::TypeId { guid: table.type_id }
    }

    /// Provides the object and selected method table for dispatch.
    pub fn as_raw(&self) -> ComRaw<T> {
        self.raw.as_raw()
    }

    /// Returns a retainable ABI borrow of this owner without incrementing the strong count.
    /// The caller keeps this owner live while using the raw record.
    pub fn as_raw_shared_borrow(&self) -> NcRawSharedBorrow<T> {
        NcRawSharedBorrow { view: self.as_raw() }
    }

    /// Encodes a borrowed ABI view of this owner without acquiring a credit.
    pub(crate) fn as_shared_borrow(&self) -> NcSharedBorrow<T> {
        NcSharedBorrow { raw: self.raw }
    }

    /// Creates one weak observer of the same allocation.
    pub fn downgrade(&self) -> crate::ComWeak<T> {
        let control = self.raw.object.cast::<NcSharedLifetimeState>();
        // SAFETY: This strong owner protects the common header and interface tables
        // through weak acquisition. The new token inherits the signed permissions.
        unsafe {
            control.as_ref().weak_retain();
            crate::ComWeak::from_present_owned(control)
        }
    }

    /// Borrows a typed view without acquiring any ownership.
    pub fn as_com_ref(&self) -> ComRef<'_, T> {
        ComRef { raw: self.raw, _interface: PhantomData }
    }

    /// Transfers this reference and its original selected view.
    pub fn into_raw(self) -> NcRawSharedOwner<T> {
        let owner = core::mem::ManuallyDrop::new(self);
        NcRawSharedOwner { view: owner.as_raw() }
    }

    /// Acquires a strong credit or returns `NC_E_OUT_OF_RANGE` on exhaustion.
    pub fn try_clone(&self) -> Result<Self, NcStatus> {
        // SAFETY: self retains the live allocation and the selected interface.
        unsafe { self.raw.object.cast::<NcSharedLifetimeState>().as_ref().try_retain() }?;
        Ok(Self { raw: self.raw })
    }

    /// Acquires a weak credit or returns `NC_E_OUT_OF_RANGE` on exhaustion.
    pub fn try_downgrade(&self) -> Result<crate::ComWeak<T>, NcStatus> {
        let control = self.raw.object.cast::<NcSharedLifetimeState>();
        // SAFETY: self retains the allocation and establishes its exact interface.
        unsafe { control.as_ref().try_weak_retain() }?;
        Ok(unsafe { crate::ComWeak::from_present_owned(control) })
    }

    /// Selects the exact requested facet then acquires one reference.
    ///
    /// Failed selection retains nothing. Success uses the original allocation
    /// with the selected interface's permissions.
    pub fn query<U>(&self) -> Result<ComArc<U>, NcStatus>
    where
        U: ComInterface + __NcSupportedBy<T>,
    {
        // SAFETY: this owner retains the exact shared allocation and callable view.
        let raw = unsafe { select_shared::<T, U>(self.raw) }?;
        // SAFETY: self retains the common header and selection proves the interface.
        unsafe { raw.object.cast::<NcSharedLifetimeState>().as_ref().retain() };
        Ok(ComArc { raw })
    }

    /// Moves this strong credit to the selected exact interface.
    /// Selection failure returns its status and releases this owner.
    pub fn into_interface<U>(self) -> Result<ComArc<U>, NcStatus>
    where
        U: ComInterface + __NcSupportedBy<T>,
    {
        // SAFETY: this owner retains the exact shared allocation and callable view.
        let raw = unsafe { select_shared::<T, U>(self.raw) }?;
        core::mem::forget(self);
        Ok(ComArc { raw })
    }

    /// Checks an exact interface identity supplied by external metadata.
    pub fn supports_interface_bytes(&self, iid: crate::NcGuid, signature: &[u8; 32]) -> Result<(), NcStatus> {
        self.supports_interface_id(&crate::NcInterfaceId::new(iid, crate::NcAbiDigest::from_borrowed(signature)))
    }

    /// Selects and checks an exact table without acquiring another owner.
    pub fn supports_interface_id(&self, expected: &crate::NcInterfaceId) -> Result<(), NcStatus> {
        // SAFETY: the source keeps the common allocation and its table array live.
        let control = unsafe { self.raw.object.cast::<NcSharedLifetimeState>().as_ref() };
        unsafe { control.try_cast(expected) }.map(|_| ())
    }
}

/// Selects the exact interface while the pointer's borrowed owner retains its backing.
///
/// # Safety
/// The input pair identifies a retained shared allocation and exact interface T.
pub(crate) unsafe fn select_shared<T: ComInterface + ?Sized, U: ComInterface + __NcSupportedBy<T>>(
    raw: NonNullComRaw<T>,
) -> Result<NonNullComRaw<U>, NcStatus> {
    let control = raw.object.cast::<NcSharedLifetimeState>();
    let vtable = if const { T::INTERFACE_ID.const_eq(U::INTERFACE_ID) } {
        raw.vtable.cast()
    } else if const { U::INTERFACE_ID.const_eq(crate::IUnknown::INTERFACE_ID) } {
        // SAFETY: the retained allocation guarantees the canonical root.
        unsafe { control.as_ref().iunknown_vtable() }.cast()
    } else {
        // SAFETY: the source keeps the table array live and the signed
        // bound permits the selected interface's threading mode.
        unsafe { control.as_ref().try_cast(&U::INTERFACE_ID) }?.cast()
    };
    Ok(NonNullComRaw { object: raw.object, vtable })
}

impl<'a, T: ComInterface + ?Sized> ComRef<'a, T> {
    /// Validates an incoming borrowed contract before exposing typed methods.
    /// In `proof/ComProof/Wire.lean`, `Wire.checkRequiredPair` checks the two
    /// words and the signed interface. `exact_pair_preserves_words_and_identity`
    /// proves that a successful import keeps the supplied pair.
    ///
    /// # Safety
    /// A present pair has a readable common prefix. Its borrow source keeps the value,
    /// storage, and code live. An exact match must satisfy the access, threading
    /// and output obligations of [`Self::from_raw`].
    #[doc(hidden)]
    pub unsafe fn try_from_raw(raw: ComRaw<T>) -> Result<Self, NcStatus> {
        let raw = NonNullComRaw::new(raw).ok_or(NC_E_POINTER)?;
        unsafe { raw::validate_present_table(raw.vtable.cast(), &T::INTERFACE_ID) }?;
        // SAFETY: exact validation and the actual borrow source establish the borrow.
        Ok(unsafe { Self::from_present_borrowed(raw) })
    }

    /// Wraps a borrowed pair without retaining it.
    ///
    /// # Safety
    /// Both words are non-null. The pair implements T and grants shared target access. Its borrow source
    /// keeps the value, allocation, table and implementation code live for 'a and
    /// satisfies T's signed shared access and worker permissions. The table
    /// must honor the output guarantees of [`ComInterface`].
    pub unsafe fn from_raw(raw: ComRaw<T>) -> Self {
        let raw = unsafe { NonNullComRaw::from_present(raw) };
        // SAFETY: the raw caller establishes the exact shared borrow.
        unsafe { Self::from_present_borrowed(raw) }
    }

    /// Validates the active case of a tagged optional shared interface borrow.
    ///
    /// # Safety
    /// The selected case is initialized. A present pair supplies readable
    /// metadata and a live borrow under the requirements of [`Self::try_from_raw`].
    #[cfg(test)]
    pub(crate) unsafe fn try_from_tagged(wire: crate::ValueOption<ComRaw<T>>) -> Result<Option<Self>, NcStatus> {
        // SAFETY: the caller establishes the active union storage and its borrow.
        unsafe { wire.into_option() }?.map(|pair| unsafe { Self::try_from_raw(pair) }).transpose()
    }

    /// Wraps an established borrow whose pair is already present.
    ///
    /// # Safety
    /// The borrow source grants the exact shared access and signed permissions
    /// and keeps the target and table live for 'a.
    pub(crate) unsafe fn from_present_borrowed(raw: NonNullComRaw<T>) -> Self {
        Self { raw, _interface: PhantomData }
    }
    /// Borrows the raw pair without reference-count changes.
    pub fn as_raw(&self) -> ComRaw<T> {
        self.raw.as_raw()
    }
    /// Compares two live capabilities without querying or borrowing object state.
    /// The object/table ABI guarantees the same allocation address across all
    /// projections. Both borrow sources prevent their allocations from being reused.
    pub fn same_object<U: ComInterface + ?Sized>(&self, other: ComRef<'_, U>) -> bool {
        self.raw.object == other.raw.object
    }
}
impl<'a, T: ComInterface + ?Sized> From<&'a ComArc<T>> for ComRef<'a, T> {
    /// Borrows the owner for exactly the supplied lifetime.
    fn from(value: &'a ComArc<T>) -> Self {
        value.as_com_ref()
    }
}
impl<'a, T: ComInterface + ?Sized> ComMut<'a, T> {
    /// Validates a raw mutable borrow before exposing typed methods.
    ///
    /// # Safety
    /// A present pair has a readable common prefix. When the identity matches,
    /// the borrow source grants exclusive access for 'a and satisfies the lifetime,
    /// threading and output requirements of [`Self::from_raw`].
    #[doc(hidden)]
    pub unsafe fn try_from_raw(raw: ComRaw<T>) -> Result<Self, NcStatus> {
        let raw = NonNullComRaw::new(raw).ok_or(NC_E_POINTER)?;
        unsafe { raw::validate_present_table(raw.vtable.cast(), &T::INTERFACE_ID) }?;
        // SAFETY: exact validation and the actual borrow source establish the borrow.
        Ok(unsafe { Self::from_present_borrowed(raw) })
    }

    /// Wraps an established exclusive borrow from a present pair.
    ///
    /// # Safety
    /// Both words are non-null. The pair implements T and grants exclusive target
    /// access. The borrow source keeps the value, allocation, table and implementation code
    /// live for 'a and satisfies T's signed access and worker permissions. The
    /// table must honor the output guarantees of [`ComInterface`].
    pub unsafe fn from_raw(raw: ComRaw<T>) -> Self {
        // SAFETY: The caller establishes presence and exclusive target authority.
        unsafe { Self::from_present_borrowed(NonNullComRaw::from_present(raw)) }
    }

    /// Validates the active case of a tagged optional exclusive interface borrow.
    ///
    /// # Safety
    /// The selected case is initialized. A present pair supplies readable
    /// metadata and a live borrow under the requirements of [`Self::try_from_raw`].
    #[cfg(test)]
    pub(crate) unsafe fn try_from_tagged(wire: crate::ValueOption<ComRaw<T>>) -> Result<Option<Self>, NcStatus> {
        // SAFETY: the caller establishes the active union storage and its borrow.
        unsafe { wire.into_option() }?.map(|pair| unsafe { Self::try_from_raw(pair) }).transpose()
    }

    /// Wraps an established borrow whose pair is already present.
    ///
    /// # Safety
    /// The borrow source grants the exact exclusive access and signed permissions
    /// and keeps the target and table live for 'a.
    pub(crate) unsafe fn from_present_borrowed(raw: NonNullComRaw<T>) -> Self {
        Self { raw, _interface: PhantomData }
    }

    /// Provides shared method access for the duration of this shared reborrow.
    pub fn as_com_ref(&self) -> ComRef<'_, T> {
        ComRef { raw: self.raw, _interface: PhantomData }
    }

    /// Provides exclusive target access for the duration of this shorter reborrow.
    pub fn as_com_mut(&mut self) -> ComMut<'_, T> {
        ComMut { raw: self.raw, _interface: PhantomData }
    }

    /// Borrows the raw pair without transferring ownership.
    pub fn as_raw(&self) -> ComRaw<T> {
        self.raw.as_raw()
    }
}

impl<T: ComInterface + ?Sized> Clone for ComArc<T> {
    /// Acquires one additional allocation-wide reference.
    fn clone(&self) -> Self {
        // SAFETY: this owner keeps the common header live through the retain.
        unsafe { self.raw.object.cast::<NcSharedLifetimeState>().as_ref().retain() };
        Self { raw: self.raw }
    }
}
impl<T: ComInterface + ?Sized> Drop for ComArc<T> {
    /// Consumes exactly this reference; final release destroys the shared allocation.
    fn drop(&mut self) {
        // SAFETY: construction/clone established exactly one owned reference.
        unsafe { NcSharedLifetimeState::release(self.raw.object.cast()) };
    }
}
impl<T: ComInterface + ?Sized> core::fmt::Debug for ComArc<T> {
    /// Formats both addresses without dereferencing foreign storage.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("ComArc").field(&self.as_raw()).finish()
    }
}
impl<T: ComInterface + ?Sized> core::fmt::Debug for ComRef<'_, T> {
    /// Formats the borrowed pair without extending its lifetime.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("ComRef").field(&self.as_raw()).finish()
    }
}

/// Interface validation and shared ownership operations for native adapters.
pub(crate) mod raw {
    use core::{ffi::c_void, ptr::NonNull};
    use crate::{IUnknownVTable, NcInterfaceId, NcStatus, lifetime::NcSharedLifetimeState};

    /// Checks the table of a complete shared transfer, settling it on rejection.
    ///
    /// # Safety
    /// The complete pair transfers one live credit on genuine shared backing.
    /// Its table prefix and any present identity or digest are readable even
    /// on rejection. The producer permits lifecycle operations on this thread.
    #[inline(never)]
    pub(crate) unsafe fn check_shared_transfer(object: NonNull<c_void>, table: NonNull<IUnknownVTable>, expected: &NcInterfaceId) -> Result<(), NcStatus> {
        let checked = unsafe { validate_present_table(table, expected) };
        if checked.is_err() {
            // SAFETY: the entire transfer still owes its original allocation one release.
            unsafe { NcSharedLifetimeState::release(object.cast()) };
        }
        checked
    }

    /// Checks a present common table's identity without accessing its object.
    ///
    /// # Safety
    /// The table prefix, any present identity, and any present digests are readable.
    #[inline(never)]
    pub(crate) unsafe fn validate_present_table(table: NonNull<IUnknownVTable>, expected: &NcInterfaceId) -> Result<(), NcStatus> {
        let identity = unsafe { (*table.as_ptr()).interface_id };
        if identity.is_null() {
            return Err(crate::NC_E_POINTER);
        }
        // SAFETY: non-null identity metadata remains readable by the raw contract.
        let identity = unsafe { &*identity };
        if identity.iid != expected.iid {
            return Err(crate::NC_E_NOINTERFACE);
        }
        if identity.abi_signature != expected.abi_signature {
            return Err(crate::NC_E_ABI_VERSION);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{IUnknown, IUnknownVTable, lifetime::IUNKNOWN_VTABLE};

    /// Incomplete owner and borrow records carry no credit, even when their non-null
    /// word is unreadable. A stack dispatch borrow never reads a shared header.
    #[test]
    fn nullable_slots_and_header_free_borrows() {
        // SAFETY: These raw helpers accept a nullable pair. NCIDL options use a separate tag.
        unsafe {
            assert!(ComRef::<IUnknown>::try_from_tagged(crate::ValueOption::from_option(None)).unwrap().is_none());
            assert!(ComMut::<IUnknown>::try_from_tagged(crate::ValueOption::from_option(None)).unwrap().is_none());
            assert!(ComArc::<IUnknown>::from_optional_raw(NcRawSharedOwner::null()).is_none());
        }
        for view in [
            ComRaw::null(),
            ComRaw {
                object: core::ptr::dangling_mut(),
                vtable: core::ptr::null(),
            },
            ComRaw {
                object: core::ptr::null_mut(),
                vtable: core::ptr::dangling(),
            },
        ] {
            // SAFETY: A partial record transfers no reference and validates shape
            // before reading any pointer. This applies to borrows and owners alike.
            unsafe {
                assert_eq!(ComRef::<IUnknown>::try_from_raw(view).unwrap_err(), NC_E_POINTER);
                assert_eq!(
                    crate::testing::try_shared_from_raw::<IUnknown>(NcRawSharedOwner { view }).unwrap_err(),
                    NC_E_POINTER
                );
                assert_eq!(crate::testing::retain_shared(NcRawSharedBorrow { view }), 0);
                assert_eq!(crate::testing::release_shared(NcRawSharedOwner { view }), 0);
            }
        }

        let storage = 0_u8;
        let view = ComRaw::<IUnknown> {
            object: core::ptr::from_ref(&storage).cast_mut().cast(),
            vtable: &IUNKNOWN_VTABLE,
        };
        // SAFETY: IUnknown has no methods, and the stack value provides this pair
        // only through this scope. The object is smaller than a header.
        let borrow = unsafe { ComRef::try_from_raw(view) }.unwrap();
        assert_eq!(borrow.as_raw(), view);
        // SAFETY: The same live stack borrow source also grants the optional read borrow.
        assert_eq!(
            unsafe { ComRef::try_from_tagged(crate::ValueOption::from_option(Some(view))) }
                .unwrap()
                .unwrap()
                .as_raw(),
            view
        );
        let missing = IUnknownVTable { interface_id: core::ptr::null() };
        // SAFETY: The stack pair and missing identity prefix are both readable.
        let failed = unsafe { ComRef::<IUnknown>::try_from_raw(ComRaw { vtable: &missing, ..view }) };
        assert_eq!(failed.unwrap_err(), NC_E_POINTER);

        let mut storage = 0_u8;
        let view = ComRaw::<IUnknown> {
            object: core::ptr::from_mut(&mut storage).cast(),
            vtable: &IUNKNOWN_VTABLE,
        };
        // SAFETY: The stack storage grants each borrow exclusive access until
        // that borrow's last use. The exact dispatch table stays live for both.
        assert_eq!(unsafe { ComMut::from_raw(view) }.as_raw(), view);
        assert_eq!(
            unsafe { ComMut::try_from_tagged(crate::ValueOption::from_option(Some(view))) }
                .unwrap()
                .unwrap()
                .as_raw(),
            view
        );
    }
}
