//! Owning and borrowed smart pointers for reference-counted COM interfaces.
//!
//! [`ComArc`] models one owned reference and retains/releases the allocation on
//! clone/drop. [`ComRef`] lends shared method access and [`ComMut`] lends mutable method access.
//! The signed interface determines thread permissions. A borrow also stays tied to its lender.
//! All of these views use the same C object/table pair.
//!
//! | Rust handle | Required for Send | Required for Sync |
//! |---|---|---|
//! | `ComArc`, `ComWeak` | Send and Sync | Send and Sync |
//! | `ComBox`, `ComMut` | Send | Sync |
//! | `ComRef` | Sync | Sync |
//!
//! `proof/ComProof/Borrow.lean` models the authority of the loans.
//! `read_worker_requires_sync` and `writing_worker_checks_returned_permission`
//! describe the evidence behind the loan thread bounds.
//!
//! [`ComArc::query`] acquires another reference of the exact selected interface.
//! The new handle may have weaker permissions and the original retains its type.
//! The caller checks the signed target bound before querying native metadata.
//! A lifetime counter protects ownership. The provider also owes its signed
//! method, aliasing and lifecycle guarantees.

use core::marker::PhantomData;

use crate::{ComInterface, ComRaw, NC_E_POINTER, NcRawSharedLender, NcRawSharedOwner, NcStatus, __NcSupportedBy, lifetime::NcSharedLifetimeState};

/// Private non-null object/table pair shared by Rust owners and borrowed wrappers.
/// Non-null fields preserve the niche of the enclosing optional Rust handle.
/// These repr(C) fields match ComRaw for borrowed wrappers.
#[repr(C)]
pub(crate) struct NonNullComRaw<T: ComInterface + ?Sized> {
    /// Allocation retained or borrowed by the enclosing safe handle.
    object: core::ptr::NonNull<core::ffi::c_void>,
    /// Matching immutable selected method table.
    vtable: core::ptr::NonNull<T::VTable>,
}
impl<T: ComInterface + ?Sized> Copy for NonNullComRaw<T> {}
impl<T: ComInterface + ?Sized> Clone for NonNullComRaw<T> {
    /// Copies addresses without changing the enclosing handle's ownership policy.
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: ComInterface + ?Sized> NonNullComRaw<T> {
    /// Checks both pointers without reading foreign storage or proving identity.
    /// Presence alone establishes no value liveness, callable table, ownership or
    /// threading capability; the enclosing handle's construction supplies those
    /// obligations.
    pub(crate) fn new(raw: ComRaw<T>) -> Option<Self> {
        Some(Self {
            object: core::ptr::NonNull::new(raw.object)?,
            vtable: core::ptr::NonNull::new(raw.vtable.cast_mut())?,
        })
    }
    /// Borrows a C record without transferring a reference.
    pub(crate) fn as_raw(self) -> ComRaw<T> {
        ComRaw {
            object: self.object.as_ptr(),
            vtable: self.vtable.as_ptr(),
        }
    }
}

/// One shared ownership credit and a corresponding exact interface view.
///
/// All facets use the allocation's common shared header. Cloning retains once.
/// Releasing the final strong credit runs the provider's concrete destructor
/// through that header, irrespective of the selected facet.
#[repr(transparent)]
pub struct ComArc<T: ComInterface + ?Sized> {
    /// Exact object and method table, also used as storage for borrowed views.
    raw: NonNullComRaw<T>,
}

/// Generated bridge from a concrete shared provider to its SDK allocator.
#[doc(hidden)]
pub trait __NcSharedConstructor: Sized + 'static {
    /// Publishes the exact selected interface directly from the concrete value.
    fn __nc_construct_shared<I>(self) -> ComArc<I>
    where
        I: ComInterface + __NcSupportedBy<Self>;
}

impl<I: ComInterface> ComArc<I> {
    /// Allocates one shared provider and selects its exact signed interface.
    ///
    /// The concrete value must satisfy the selected interface's Rust bounds.
    /// Building the call requires that interface in the provider's static catalog.
    pub fn new<T: __NcSharedConstructor>(value: T) -> Self
    where
        I: __NcSupportedBy<T>,
    {
        value.__nc_construct_shared()
    }
}

// SAFETY: signed Shared construction grants concurrent calls and arbitrary-thread cleanup.
unsafe impl<T: ComInterface + ?Sized> Send for ComArc<T> where T: Send + Sync {}
// SAFETY: the same signed guarantee permits simultaneous calls through aliases.
unsafe impl<T: ComInterface + ?Sized> Sync for ComArc<T> where T: Send + Sync {}

/// Shared method access to a live COM interface for the lender's lifetime.
///
/// The signed interface determines worker permissions. Copying the view leaves
/// ownership unchanged. Shared owners, boxed owners and call-scoped providers
/// can all lend the live target for shared access.
/// `Trace.shared_never_writes` in `proof/ComProof/Borrow.lean` covers a tree
/// with shared source permission. A provider may still synchronize its own fields.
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
    /// Prevents the view from outliving its lending owner.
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

/// Exclusive target access borrowed from a live COM lender.
///
/// The signed interface determines worker permissions. The loan holds exclusive
/// authority for its lifetime and can make shorter shared or exclusive reborrows.
/// `exclusive_source_suspends_lender` in `proof/ComProof/Borrow.lean` also
/// applies when an exclusive receiver lends a read-only result.
pub struct ComMut<'a, T: ComInterface + ?Sized> {
    /// Present pair borrowed for the declared lifetime.
    raw: NonNullComRaw<T>,
    /// Binds the loan to the lender's mutable borrow.
    _interface: PhantomData<&'a mut T>,
}

// SAFETY: transferring the exclusive loan requires lender Send. Sharing the
// loan only permits shared method access and requires lender Sync.
unsafe impl<T: ComInterface + ?Sized + Send> Send for ComMut<'_, T> {}
unsafe impl<T: ComInterface + ?Sized + Sync> Sync for ComMut<'_, T> {}

impl<T: crate::ComRustInterface> core::ops::Deref for ComArc<T> {
    type Target = T::Wrapper;
    /// Lends a transparent method view over this pair without allocating or retaining.
    fn deref(&self) -> &Self::Target {
        // SAFETY: this owner retains the pair/table and its threading evidence.
        T::__nc_wrapper_ref(unsafe { crate::ComInterfacePointer::borrow_pair(&self.raw) })
    }
}
impl<T: crate::ComRustInterface> core::ops::Deref for ComRef<'_, T> {
    type Target = T::Wrapper;
    /// Lends method access within the existing borrowed lifetime.
    fn deref(&self) -> &Self::Target {
        // SAFETY: the existing source borrow certifies this table and call lifetime.
        T::__nc_wrapper_ref(unsafe { crate::ComInterfacePointer::borrow_pair(&self.raw) })
    }
}
impl<T: crate::ComRustInterface> core::ops::Deref for ComMut<'_, T> {
    type Target = T::Wrapper;
    /// Lends shared method access while the mutable loan is shared-borrowed.
    fn deref(&self) -> &Self::Target {
        // SAFETY: The lender keeps the matching object and table alive.
        T::__nc_wrapper_ref(unsafe { crate::ComInterfacePointer::borrow_pair(&self.raw) })
    }
}
impl<T: crate::ComRustInterface> core::ops::DerefMut for ComMut<'_, T> {
    /// Lends mutable lookup using this exclusive target borrow.
    fn deref_mut(&mut self) -> &mut Self::Target {
        // SAFETY: mutable lookup cannot replace the opaque unsized pair storage.
        T::__nc_wrapper_mut(unsafe { crate::ComInterfacePointer::borrow_pair_mut(&mut self.raw) })
    }
}
impl<T: ComInterface + ?Sized> ComArc<T> {
    /// Adopts one complete strong transfer without retaining.
    ///
    /// # Safety
    /// A complete record must identify a live T implementation with a valid
    /// reference on a common shared header at the original object address.
    /// The header's immutable catalog includes this view's exact signed identity,
    /// even if the incoming callable table is an alternate for that identity.
    /// The selected interface authorizes the provider lifecycle on this thread
    /// and any worker it permits. Incomplete records transfer no ownership.
    pub unsafe fn from_raw_owned(raw: NcRawSharedOwner<T>) -> Option<Self> {
        Some(Self { raw: NonNullComRaw::new(raw.view)? })
    }

    /// Checks the exact identity and consumes one genuinely transferred owner.
    ///
    /// # Safety
    /// A complete record transfers a valid shared credit and has a readable
    /// table prefix, even if the exact identity is rejected. An accepted view
    /// satisfies the catalog, dispatch and threading rules of `from_raw_owned`.
    #[doc(hidden)]
    pub unsafe fn __nc_from_raw_owned_checked(raw: NcRawSharedOwner<T>) -> Result<Self, NcStatus> {
        // SAFETY: the declared transfer supplies its own common header even
        // on rejection. Validation proves the exact T identity before adoption.
        let checked = unsafe { raw::check_required_shared_transfer(raw.cast(), &T::INTERFACE_ID) }?;
        Ok(unsafe { Self::from_raw_owned(checked.cast()) }.expect("complete shared owner"))
    }

    /// Checks a nullable shared transfer from a successful native call.
    ///
    /// # Safety
    /// Complete records satisfy the checked adoption contract.
    #[doc(hidden)]
    pub unsafe fn __nc_from_raw_optional_owned_checked(raw: NcRawSharedOwner<T>) -> Result<Option<Self>, NcStatus> {
        if raw.is_null() {
            return Ok(None);
        }
        unsafe { Self::__nc_from_raw_owned_checked(raw) }.map(Some)
    }

    /// Acquires a reference from an explicitly retainable native lender.
    ///
    /// # Safety
    /// A complete record lends live shared backing of the exact interface T
    /// and a coherent immutable catalog for the duration of the acquisition.
    pub unsafe fn clone_from_raw(raw: NcRawSharedLender<T>) -> Option<Self> {
        if !raw.is_present() {
            return None;
        }
        unsafe { raw::add_ref(raw) };
        unsafe { Self::from_raw_owned(NcRawSharedOwner { view: raw.view }) }
    }

    /// Validates the requested interface before acquiring from a shared lender.
    ///
    /// # Safety
    /// A complete record supplies a live shared lender with a readable table
    /// prefix even on rejection. An accepted lender meets `clone_from_raw`'s contract.
    #[doc(hidden)]
    pub unsafe fn __nc_clone_from_raw_checked(raw: NcRawSharedLender<T>) -> Result<Self, NcStatus> {
        if !raw.is_present() {
            return Err(NC_E_POINTER);
        }
        unsafe { raw::validate_interface(raw.view) }?;
        Ok(unsafe { Self::clone_from_raw(raw) }.expect("complete shared lender"))
    }

    /// Lends the object and selected method table for dispatch.
    pub fn as_raw(&self) -> ComRaw<T> {
        self.raw.as_raw()
    }

    /// Lends a retainable wire valid while this shared owner is borrowed.
    pub fn as_raw_lender(&self) -> NcRawSharedLender<T> {
        NcRawSharedLender { view: self.as_raw() }
    }

    /// Creates one weak observer of the same allocation.
    pub fn downgrade(&self) -> crate::ComWeak<T> {
        let control = self.raw.object.cast::<NcSharedLifetimeState>();
        // SAFETY: This strong owner protects the common header and exact catalog
        // through weak acquisition. The new token inherits the signed permissions.
        unsafe {
            control.as_ref().weak_retain();
            crate::ComWeak::from_raw_owned(crate::NcSharedWeakRaw { control: control.as_ptr() }).expect("shared owner has a nonnull header")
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

    /// Selects the exact requested facet then acquires one reference.
    ///
    /// Failed selection retains nothing. Success uses the original allocation
    /// with the selected interface's permissions.
    pub fn query<U>(&self) -> Result<ComArc<U>, NcStatus>
    where
        U: ComInterface + __NcSupportedBy<T>,
    {
        let identical = const { T::INTERFACE_ID.const_eq(U::INTERFACE_ID) };
        let view = if identical {
            self.as_raw().cast()
        } else {
            unsafe { raw::__nc_select_shared(self.as_raw_lender().cast(), &U::INTERFACE_ID) }?.cast()
        };
        // SAFETY: The live source lends the common header and selection proves
        // the compatible exact interface. The retain supplies its owned credit.
        unsafe { self.raw.object.cast::<NcSharedLifetimeState>().as_ref().retain() };
        Ok(ComArc {
            raw: NonNullComRaw::new(view).expect("validated shared projection"),
        })
    }

    /// Checks an exact interface identity supplied by external metadata.
    pub fn supports_interface_bytes(&self, iid: crate::NcGuid, signature: &[u8; 32]) -> Result<(), NcStatus> {
        self.supports_interface_id(&crate::NcInterfaceId::new(iid, crate::NcAbiDigest::from_borrowed(signature)))
    }

    /// Selects and checks an exact table without acquiring another owner.
    pub fn supports_interface_id(&self, expected: &crate::NcInterfaceId) -> Result<(), NcStatus> {
        unsafe { raw::__nc_select_shared(self.as_raw_lender().cast(), expected) }.map(|_| ())
    }
}
impl<'a, T: ComInterface + ?Sized> ComRef<'a, T> {
    /// Validates an incoming borrowed contract before exposing typed methods.
    /// `borrowed_result_has_no_owned_effect` in `proof/ComProof/Wire.lean`
    /// describes validation that leaves ownership with the lender.
    ///
    /// # Safety
    /// A present pair has a readable common prefix. Its lender keeps the value,
    /// storage, and code live and grants the shared access and threading
    /// obligations of [`Self::from_raw_borrowed`] on an exact match.
    #[doc(hidden)]
    pub unsafe fn __nc_from_raw_borrowed_checked(raw: ComRaw<T>) -> Result<Self, NcStatus> {
        // SAFETY: the caller supplies readable common storage for the borrow.
        unsafe { raw::validate_interface(raw) }?;
        // SAFETY: the validated pair has the exact contract and unchanged lifetime.
        unsafe { Self::from_raw_borrowed(raw) }.ok_or(NC_E_POINTER)
    }
    /// Checks a nullable shared-method loan from a declared ABI argument.
    ///
    /// # Safety
    /// A present pair satisfies the shared-loan constructor's backing, target
    /// borrow and threading requirements.
    #[doc(hidden)]
    pub unsafe fn __nc_from_raw_optional_borrowed_checked(raw: ComRaw<T>) -> Result<Option<Self>, NcStatus> {
        if raw.is_null() {
            return Ok(None);
        }
        // SAFETY: The caller retains the live lender and matching threading mode.
        unsafe { Self::__nc_from_raw_borrowed_checked(raw) }.map(Some)
    }

    /// Wraps a borrowed pair without retaining it.
    ///
    /// # Safety
    /// A present pair implements T and grants shared target access. Its lender
    /// keeps the value, allocation, table and provider code live for 'a and
    /// satisfies T's signed shared access and worker permissions.
    pub unsafe fn from_raw_borrowed(raw: ComRaw<T>) -> Option<Self> {
        Some(Self {
            raw: NonNullComRaw::new(raw)?,
            _interface: PhantomData,
        })
    }
    /// Borrows the raw pair without reference-count changes.
    pub fn as_raw(&self) -> ComRaw<T> {
        self.raw.as_raw()
    }
    /// Compares two live capabilities without querying or borrowing object state.
    /// The object/table ABI guarantees one canonical object address across all
    /// projections. Both lenders prevent their allocations from being reused.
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
    /// Validates a raw mutable loan before exposing typed methods.
    ///
    /// # Safety
    /// A present pair has a readable common prefix. An exact match satisfies
    /// the exclusive lender and threading obligations of the raw constructor.
    #[doc(hidden)]
    pub unsafe fn __nc_from_raw_borrowed_checked(raw: ComRaw<T>) -> Result<Self, NcStatus> {
        // SAFETY: The raw caller supplies the readable live common prefix.
        unsafe { raw::validate_interface(raw) }?;
        // SAFETY: Validation established the exact interface. The caller
        // supplies the lifetime and mutable dispatch permission.
        unsafe { Self::from_raw_borrowed(raw) }.ok_or(NC_E_POINTER)
    }

    /// Checks an optional exclusive target loan. Both-null denotes absence.
    ///
    /// # Safety
    /// A present pair satisfies the exclusive-loan constructor's backing,
    /// target borrow and threading requirements.
    #[doc(hidden)]
    pub unsafe fn __nc_from_raw_optional_borrowed_checked(raw: ComRaw<T>) -> Result<Option<Self>, NcStatus> {
        if raw.is_null() {
            return Ok(None);
        }
        // SAFETY: the caller supplies the live exclusive lender for this pair.
        unsafe { Self::__nc_from_raw_borrowed_checked(raw) }.map(Some)
    }

    /// Wraps one mutable loan from a live lender.
    ///
    /// # Safety
    /// A present pair implements T. Its lender keeps the implementation value,
    /// allocation, table and code live and grants exclusive target access with
    /// T's signed worker permissions for the full loan lifetime 'a.
    pub(crate) unsafe fn from_raw_borrowed(raw: ComRaw<T>) -> Option<Self> {
        Some(Self {
            raw: NonNullComRaw::new(raw)?,
            _interface: PhantomData,
        })
    }

    /// Lends shared method access for the duration of this shared reborrow.
    pub fn as_com_ref(&self) -> ComRef<'_, T> {
        ComRef { raw: self.raw, _interface: PhantomData }
    }

    /// Lends exclusive target access for the duration of this shorter reborrow.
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
        unsafe { NcSharedLifetimeState::release(self.raw.object.as_ptr().cast()) };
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

/// Unsafe ABI operations on dispatch pairs and shared ownership records.
pub mod raw {
    use crate::{ComInterface, ComRaw, IUnknown, NcInterfaceId, NcRawSharedLender, NcRawSharedOwner};

    /// Settles one required shared transfer against the caller's exact identity.
    /// An accepted transfer keeps its original pair and credit.
    ///
    /// # Safety
    /// A complete record transfers one live reference with a readable common
    /// table prefix and common shared backing valid on this thread even
    /// on identity rejection. A nonnull table identity and any present actual
    /// or requested digest must be readable and immutable. Incomplete records
    /// transfer no reference and require no readable pointees.
    pub(crate) unsafe fn check_required_shared_transfer(
        owner: NcRawSharedOwner<IUnknown>,
        expected: &NcInterfaceId,
    ) -> Result<NcRawSharedOwner<IUnknown>, crate::NcStatus> {
        if !owner.is_present() {
            return Err(crate::NC_E_POINTER);
        }
        if let Err(status) = unsafe { __nc_validate_iunknown_interface(owner.view, expected) } {
            // SAFETY: the complete transfer still owns one credit on its original shared header.
            unsafe { release(owner) };
            return Err(status);
        }
        Ok(owner)
    }

    /// Selects and verifies one method view without acquiring ownership.
    ///
    /// # Safety
    /// A complete source lends live shared storage and its catalog through
    /// selection. The request's digest remains readable until return.
    #[doc(hidden)]
    #[inline(never)]
    pub unsafe fn __nc_select_shared(source: NcRawSharedLender<IUnknown>, expected: &NcInterfaceId) -> Result<ComRaw<IUnknown>, crate::NcStatus> {
        if !source.is_present() {
            return Err(crate::NC_E_POINTER);
        }
        // SAFETY: The complete lender's declared authority keeps its common
        // header and exact catalog live through the lookup.
        let header = unsafe { &*source.view.object.cast::<crate::lifetime::NcSharedLifetimeState>() };
        let vtable = unsafe { header.try_cast(expected) }?;
        Ok(ComRaw { object: source.view.object, vtable })
    }

    /// Selects a new exact view for an existing shared transfer.
    ///
    /// Success moves the credit unchanged. Failure consumes a complete transfer
    /// through its original header. An incomplete record owns no credit.
    ///
    /// # Safety
    /// A complete source transfers one genuine common-header owner. The caller
    /// supplies readable exact identity metadata and ensures the source's
    /// signed permissions cover lookup, cleanup and use of the selected facet.
    #[doc(hidden)]
    pub unsafe fn __nc_select_shared_owned(
        mut owner: NcRawSharedOwner<IUnknown>,
        expected: &NcInterfaceId,
    ) -> Result<NcRawSharedOwner<IUnknown>, crate::NcStatus> {
        // SAFETY: The complete transfer keeps its backing alive during lookup.
        match unsafe { __nc_select_shared(owner.as_lender(), expected) } {
            Ok(view) => {
                owner.view = view;
                Ok(owner)
            }
            Err(status) => {
                // SAFETY: The still-unconsumed original pair settles its one credit.
                unsafe { release(owner) };
                Err(status)
            }
        }
    }

    /// Checks presence and exact interface identity without invoking typed methods.
    /// `exact_pair_preserves_words_and_identity` in `proof/ComProof/Wire.lean`
    /// describes the successful shape and identity check.
    ///
    /// # Safety
    /// Present object/table pairs must have readable common prefixes under the
    /// current native ABI. Validation cannot establish arbitrary pointer validity.
    #[doc(hidden)]
    #[inline(never)]
    pub unsafe fn __nc_validate_iunknown_interface(raw: ComRaw<IUnknown>, expected: &NcInterfaceId) -> Result<(), crate::NcStatus> {
        if !raw.is_present() {
            return Err(crate::NC_E_POINTER);
        }
        // SAFETY: the caller grants access to the common prefix and static identity.
        let identity = unsafe { (*raw.vtable).interface_id };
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
    /// Validates T's exact contract through the common table prefix.
    ///
    /// # Safety
    /// Present pairs must have a readable common prefix for this native ABI.
    #[inline(always)]
    pub unsafe fn validate_interface<T: ComInterface + ?Sized>(raw: ComRaw<T>) -> Result<(), crate::NcStatus> {
        // SAFETY: the interface trait certifies the common table prefix.
        unsafe { __nc_validate_iunknown_interface(raw.cast::<crate::IUnknown>(), &T::INTERFACE_ID) }
    }
    /// Retains a declared shared lender and reports the count.
    ///
    /// A dispatch loan does not grant retention:
    /// ```compile_fail
    /// use neocogi_com::{ComRef, IUnknown, raw};
    /// fn retain(view: ComRef<'_, IUnknown>) {
    ///     unsafe { raw::add_ref(view.as_raw()); }
    /// }
    /// ```
    ///
    /// ```compile_fail
    /// use neocogi_com::{ComMut, IUnknown, raw};
    /// fn retain(view: ComMut<'_, IUnknown>) {
    ///     unsafe { raw::add_ref(view.as_raw()); }
    /// }
    /// ```
    ///
    /// # Safety
    /// A complete record lends live backing with a common shared header.
    pub unsafe fn add_ref<T: ComInterface + ?Sized>(raw: NcRawSharedLender<T>) -> u32 {
        if !raw.is_present() {
            return 0;
        }
        let header = unsafe { &*raw.view.object.cast::<crate::lifetime::NcSharedLifetimeState>() };
        unsafe { header.retain() }
    }

    /// Releases the original ownership credit of a complete shared record.
    ///
    /// Shared and exclusive method loans carry no transferred credit:
    /// ```compile_fail
    /// use neocogi_com::{ComRef, IUnknown, raw};
    /// fn release(view: ComRef<'_, IUnknown>) {
    ///     unsafe { raw::release(view.as_raw()); }
    /// }
    /// ```
    /// ```compile_fail
    /// use neocogi_com::{ComMut, IUnknown, raw};
    /// fn release(view: ComMut<'_, IUnknown>) {
    ///     unsafe { raw::release(view.as_raw()); }
    /// }
    /// ```
    ///
    /// # Safety
    /// A complete record transfers exactly one shared reference with matched
    /// common shared backing, even if its method table's identity is rejected.
    pub unsafe fn release<T: ComInterface + ?Sized>(raw: NcRawSharedOwner<T>) -> u32 {
        if !raw.is_present() {
            return 0;
        }
        unsafe { crate::lifetime::NcSharedLifetimeState::release(raw.view.object.cast()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{IUnknown, IUnknownVTable, lifetime::IUNKNOWN_VTABLE};

    /// Incomplete owners and lenders carry no credit, even when their non-null
    /// word is unreadable. A stack dispatch loan never reads a shared header.
    #[test]
    fn nullable_slots_and_header_free_borrows() {
        assert!(
            unsafe { ComRef::<IUnknown>::__nc_from_raw_optional_borrowed_checked(ComRaw::null()) }
                .unwrap()
                .is_none()
        );
        assert!(
            unsafe { ComArc::<IUnknown>::__nc_from_raw_optional_owned_checked(NcRawSharedOwner::null()) }
                .unwrap()
                .is_none()
        );
        for view in [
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
            // before reading any pointer. This applies to loans and owners alike.
            unsafe {
                assert_eq!(ComRef::<IUnknown>::__nc_from_raw_optional_borrowed_checked(view).unwrap_err(), NC_E_POINTER);
                assert_eq!(
                    ComArc::<IUnknown>::__nc_from_raw_optional_owned_checked(NcRawSharedOwner { view }).unwrap_err(),
                    NC_E_POINTER
                );
                assert_eq!(raw::add_ref(NcRawSharedLender { view }), 0);
                assert_eq!(raw::release(NcRawSharedOwner { view }), 0);
            }
        }

        let storage = 0_u8;
        let view = ComRaw::<IUnknown> {
            object: core::ptr::from_ref(&storage).cast_mut().cast(),
            vtable: &IUNKNOWN_VTABLE,
        };
        // SAFETY: IUnknown has no methods, and the stack value lends this pair
        // only through this scope. The object is smaller than a header.
        let borrow = unsafe { ComRef::__nc_from_raw_borrowed_checked(view) }.unwrap();
        assert_eq!(borrow.as_raw(), view);
        let missing = IUnknownVTable { interface_id: core::ptr::null() };
        // SAFETY: The stack pair and missing identity prefix are both readable.
        let failed = unsafe { ComRef::<IUnknown>::__nc_from_raw_borrowed_checked(ComRaw { vtable: &missing, ..view }) };
        assert_eq!(failed.unwrap_err(), NC_E_POINTER);
    }
}
