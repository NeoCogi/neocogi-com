//! Owning and borrowed smart pointers for reference-counted COM interfaces.
//!
//! [`ComArc`] models one owned reference and performs `AddRef`/`Release` on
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

use core::{marker::PhantomData, ptr::NonNull};

use crate::{ComInterface, ComRaw, NC_E_POINTER, NcRawSharedLender, NcRawSharedOwner, NcSharedOwnerOps, NcStatus, __NcSupportedBy};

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
/// The validated method table is independent of the allocation's immutable
/// owner operations. Cloning retains once. Releasing the final strong credit
/// runs the provider's concrete destructor irrespective of the selected facet.
pub struct ComArc<T: ComInterface + ?Sized> {
    /// Exact object and method table, also used as storage for borrowed views.
    raw: NonNullComRaw<T>,
    /// Matched operations for the object at the original allocation address.
    ownership: NonNull<NcSharedOwnerOps>,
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
    /// reference and matching, readable owner operations for its original object.
    /// The selected interface authorizes the provider lifecycle on this thread
    /// and any worker it permits. Incomplete records transfer no ownership.
    pub unsafe fn from_raw_owned(raw: NcRawSharedOwner<T>) -> Option<Self> {
        Some(Self {
            raw: NonNullComRaw::new(raw.view)?,
            ownership: NonNull::new(raw.ownership.cast_mut())?,
        })
    }

    /// Checks the exact identity and consumes one genuinely transferred owner.
    ///
    /// # Safety
    /// The native producer grants the ownership and lifecycle guarantees in
    /// `from_raw_owned` even if the exact incoming table identity is rejected.
    #[doc(hidden)]
    pub unsafe fn __nc_from_raw_owned_checked(raw: NcRawSharedOwner<T>) -> Result<Self, NcStatus> {
        // SAFETY: the declared transfer supplies its matching release even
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
    /// and readable matched operations for the duration of the acquisition.
    pub unsafe fn clone_from_raw(raw: NcRawSharedLender<T>) -> Option<Self> {
        if !raw.is_present() {
            return None;
        }
        unsafe { raw::add_ref(raw) };
        unsafe { Self::from_raw_owned(NcRawSharedOwner { view: raw.view, ownership: raw.ownership }) }
    }

    /// Validates the requested interface before acquiring from a shared lender.
    ///
    /// # Safety
    /// A complete record supplies a live lender and its matched operations even
    /// when its selected identity fails validation.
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
        NcRawSharedLender {
            view: self.as_raw(),
            ownership: self.ownership.as_ptr(),
        }
    }

    /// Creates a weak observer when the owner supports native weak lifetimes.
    pub fn downgrade(&self) -> Result<crate::ComWeak<T>, NcStatus> {
        let raw = unsafe { crate::weak::downgrade(self.as_raw_lender().cast()) }?;
        Ok(unsafe { crate::ComWeak::from_raw_owned(raw) }.expect("validated weak token is present"))
    }

    /// Borrows a typed view without acquiring any ownership.
    pub fn as_com_ref(&self) -> ComRef<'_, T> {
        ComRef { raw: self.raw, _interface: PhantomData }
    }

    /// Transfers this existing reference and its original lifecycle operations.
    pub fn into_raw(self) -> NcRawSharedOwner<T> {
        let owner = core::mem::ManuallyDrop::new(self);
        NcRawSharedOwner {
            view: owner.as_raw(),
            ownership: owner.ownership.as_ptr(),
        }
    }

    /// Selects the exact requested facet then acquires one reference.
    ///
    /// Failed selection retains nothing. Success uses the original allocation
    /// and its owner operations, with the selected interface's permissions.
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
        unsafe { raw::add_ref(self.as_raw_lender()) };
        Ok(unsafe { ComArc::from_raw_owned(NcRawSharedOwner { view, ownership: self.ownership.as_ptr() }) }.expect("validated shared projection"))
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
        // SAFETY: this owner keeps its allocation and operations live.
        unsafe { raw::add_ref(self.as_raw_lender()) };
        Self { raw: self.raw, ownership: self.ownership }
    }
}
impl<T: ComInterface + ?Sized> Drop for ComArc<T> {
    /// Consumes exactly this reference; final release destroys the shared allocation.
    fn drop(&mut self) {
        // SAFETY: construction/clone established exactly one owned reference.
        unsafe { (self.ownership.as_ref().release)(self.as_raw().object) };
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
    /// An accepted transfer keeps its original three words and credit.
    ///
    /// # Safety
    /// A complete record transfers one live reference with a readable common
    /// table prefix and matching release operations valid on this thread even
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
            // SAFETY: the complete transfer still owns one credit governed by its supplied operations.
            unsafe { release(owner) };
            return Err(status);
        }
        Ok(owner)
    }

    /// Selects and verifies one method view without acquiring ownership.
    ///
    /// # Safety
    /// Source lends live shared storage and the matched owner operations through
    /// selection. The request's digest remains readable until return. A successful
    /// selector supplies the matching canonical table for this same allocation.
    #[doc(hidden)]
    #[inline(never)]
    pub unsafe fn __nc_select_shared(source: NcRawSharedLender<IUnknown>, expected: &NcInterfaceId) -> Result<ComRaw<IUnknown>, crate::NcStatus> {
        if !source.is_present() {
            return Err(crate::NC_E_POINTER);
        }
        let mut table = core::ptr::null();
        let status = unsafe { ((*source.ownership).select)(source.view.object, expected, &mut table) };
        if status.is_err() {
            return Err(status);
        }
        let view = ComRaw {
            object: source.view.object,
            vtable: table,
        };
        unsafe { __nc_validate_iunknown_interface(view, expected) }?;
        Ok(view)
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
    /// # Safety
    /// A complete record lends live shared storage with its matched operations.
    pub unsafe fn add_ref<T: ComInterface + ?Sized>(raw: NcRawSharedLender<T>) -> u32 {
        if !raw.is_present() {
            return 0;
        }
        let count = unsafe { ((*raw.ownership).retain)(raw.view.object) };
        assert_ne!(count, 0, "shared retain did not acquire an owner");
        count
    }

    /// Releases the original ownership credit of a complete shared record.
    ///
    /// # Safety
    /// A complete record transfers exactly one shared reference with matched
    /// owner operations, even if its method table's identity is rejected.
    pub unsafe fn release<T: ComInterface + ?Sized>(raw: NcRawSharedOwner<T>) -> u32 {
        if !raw.is_present() {
            return 0;
        }
        unsafe { ((*raw.ownership).release)(raw.view.object) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::c_void,
        sync::atomic::{AtomicU32, Ordering},
    };
    use crate::{IUnknown, IUnknownVTable, NcInterfaceId, NcSharedOwnerOps, NC_OK};

    /// Stack-owned foreign fixture; counts track logical owners without freeing storage.
    /// Tests keep it alive until every logical COM owner has been released.
    struct Probe {
        /// Live logical references, including transient successful query results.
        references: AtomicU32,
        /// Controls the selector's behavior for the alternate facet.
        selection: Selection,
    }

    #[derive(Clone, Copy)]
    enum Selection {
        Canonical,
        WrongIdentity,
        Null,
        Failed,
    }

    struct IProbe(core::convert::Infallible, core::marker::PhantomData<*mut ()>);
    unsafe impl<S: ?Sized> crate::__NcSupportedBy<S> for IProbe {}
    unsafe impl ComInterface for IProbe {
        const INTERFACE_ID: NcInterfaceId = NcInterfaceId::new(
            crate::NcGuid::from_fields(0x1234_5678, 0x1234, 0x5678, [1, 2, 3, 4, 5, 6, 7, 8]),
            crate::abi_digest::NcAbiDigest::from_static(&[1u8; 32]),
        );
        const THREADING: crate::NcAbiThreadingMode = crate::NcAbiThreadingMode::LocalOnly;
        type VTable = IUnknownVTable;
    }
    static PROBE_TABLE: IUnknownVTable = IUnknownVTable { interface_id: &IProbe::INTERFACE_ID };

    unsafe extern "C" fn select(object: *mut c_void, requested: *const NcInterfaceId, out: *mut *const IUnknownVTable) -> NcStatus {
        // SAFETY: tests supply a live Probe and readable request.
        let source = unsafe { &*object.cast::<Probe>() };
        if unsafe { *requested } == IProbe::INTERFACE_ID {
            // SAFETY: tests supply a writable out slot. Failure uses an unreadable
            // table sentinel to check that the caller reads status first.
            let (table, status) = match source.selection {
                Selection::Canonical => (&PROBE_TABLE as *const _, NC_OK),
                Selection::WrongIdentity => (&TABLE as *const _, NC_OK),
                Selection::Null => (core::ptr::null(), NC_OK),
                Selection::Failed => (core::ptr::dangling(), crate::NC_E_CLOSED),
            };
            unsafe { out.write(table) };
            return status;
        }
        unsafe { crate::__nc_select_table(object, requested, out, &[&TABLE, &PROBE_TABLE]) }
    }
    /// Counts the exact extra ownership created by a successful query.
    unsafe extern "C" fn retain(object: *mut c_void) -> u32 {
        // SAFETY: tests retain stack storage throughout all logical ownership.
        unsafe { (*object.cast::<Probe>()).references.fetch_add(1, Ordering::Relaxed) + 1 }
    }
    /// Balances logical ownership; the enclosing test owns the actual stack storage.
    unsafe extern "C" fn release(object: *mut c_void) -> u32 {
        // SAFETY: each caller transfers one existing logical reference.
        unsafe { (*object.cast::<Probe>()).references.fetch_sub(1, Ordering::Relaxed) - 1 }
    }
    static TABLE: IUnknownVTable = IUnknownVTable { interface_id: &IUnknown::INTERFACE_ID };
    static OPS: NcSharedOwnerOps = NcSharedOwnerOps { retain, release, select, downgrade: None };

    fn transfer<T: ComInterface>(view: ComRaw<T>) -> NcRawSharedOwner<T> {
        NcRawSharedOwner { view, ownership: &OPS }
    }

    /// A zero-method Shared contract for a provider without an SDK header.
    enum SharedProbe {}
    // SAFETY: this table is static and dispatches only atomic lifecycle callbacks.
    unsafe impl<S: ?Sized + Send + Sync> crate::__NcSupportedBy<S> for SharedProbe {}
    unsafe impl ComInterface for SharedProbe {
        const INTERFACE_ID: NcInterfaceId = NcInterfaceId::new(
            crate::guid_from_qualified_name("nc.tests.shared_headerless"),
            crate::NcAbiDigest::from_static(&[2; 32]),
        );
        const THREADING: crate::NcAbiThreadingMode = crate::NcAbiThreadingMode::Shared;
        type VTable = IUnknownVTable;
    }

    std::thread_local! {
        /// Records the final release through the Local projection on its worker.
        static LOCAL_RELEASE: core::cell::Cell<Option<u32>> = const { core::cell::Cell::new(None) };
    }

    /// Selects either facet while the original allocation remains owned.
    unsafe extern "C" fn select_worker(object: *mut c_void, requested: *const NcInterfaceId, out: *mut *const IUnknownVTable) -> NcStatus {
        unsafe { crate::__nc_select_table(object, requested, out, &[&TABLE, &PROBE_TABLE, &WORKER_SHARED]) }
    }

    /// Records finalization through the original allocator's operations.
    unsafe extern "C" fn release_worker(object: *mut c_void) -> u32 {
        let remaining = unsafe { release(object) };
        LOCAL_RELEASE.with(|last| last.set(Some(remaining)));
        remaining
    }

    static WORKER_SHARED: IUnknownVTable = IUnknownVTable { interface_id: &SharedProbe::INTERFACE_ID };
    static WORKER_OPS: NcSharedOwnerOps = NcSharedOwnerOps {
        release: release_worker,
        select: select_worker,
        ..OPS
    };

    #[test]
    fn signed_shared_query_releases_headerless_local_facet_on_worker() {
        let mut source = Probe {
            references: AtomicU32::new(1),
            selection: Selection::Canonical,
        };
        let raw = ComRaw {
            object: core::ptr::from_mut(&mut source).cast(),
            vtable: &WORKER_SHARED,
        };
        // SAFETY: the live fixture has one retained reference, static matching
        // tables and atomic lifecycle operations on the calling thread.
        let owner = unsafe { ComArc::<SharedProbe>::from_raw_owned(NcRawSharedOwner { view: raw, ownership: &WORKER_OPS }) }.unwrap();
        std::thread::scope(|scope| {
            scope
                .spawn(move || {
                    assert_eq!(owner.downgrade().unwrap_err(), crate::NC_E_NOINTERFACE);
                    let local = owner.query::<IProbe>().unwrap();
                    assert!(owner.as_com_ref().same_object(local.as_com_ref()));
                    drop(owner);
                    drop(local);
                    assert_eq!(LOCAL_RELEASE.with(core::cell::Cell::get), Some(0));
                })
                .join()
                .unwrap();
        });
        assert_eq!(source.references.load(Ordering::Relaxed), 0);
    }

    /// Borrowing a shared owner preserves its selected pair without a lifecycle call.
    #[test]
    fn borrowing_preserves_pair_and_strong_count() {
        let mut source = Probe {
            references: AtomicU32::new(1),
            selection: Selection::Canonical,
        };
        let raw = ComRaw {
            object: core::ptr::from_mut(&mut source).cast(),
            vtable: &TABLE,
        };
        // SAFETY: The fixture lives through the only owner. Its lifecycle count
        // is atomic and all tables are static.
        let owner = unsafe { ComArc::<IUnknown>::from_raw_owned(transfer(raw)) }.unwrap();
        assert_eq!(owner.as_raw(), raw);
        assert_eq!(owner.as_com_ref().as_raw(), raw);
        assert_eq!(source.references.load(Ordering::Relaxed), 1);
        drop(owner);
        assert_eq!(source.references.load(Ordering::Relaxed), 0);
    }

    /// Failed status and invalid selected tables leave owner accounting untouched.
    #[test]
    fn query_checks_status_and_exact_selected_identity_before_retaining() {
        for (selection, expected) in [
            (Selection::WrongIdentity, crate::NC_E_NOINTERFACE),
            (Selection::Null, NC_E_POINTER),
            (Selection::Failed, crate::NC_E_CLOSED),
        ] {
            let mut source = Probe { references: AtomicU32::new(1), selection };
            let raw = ComRaw {
                object: core::ptr::from_mut(&mut source).cast(),
                vtable: &TABLE,
            };
            // SAFETY: the source has one exact live root owner. A successful
            // selector result is null or a readable table for the wrong type.
            let owner = unsafe { ComArc::<IUnknown>::from_raw_owned(transfer(raw)) }.unwrap();
            let same = owner.query::<IUnknown>().expect("identical interface succeeds");
            assert_eq!(source.references.load(Ordering::Relaxed), 2);
            drop(same);

            assert_eq!(owner.query::<IProbe>().unwrap_err(), expected);
            assert_eq!(owner.supports_interface_id(&IProbe::INTERFACE_ID), Err(expected));
            assert_eq!(source.references.load(Ordering::Relaxed), 1);
            drop(owner);
            assert_eq!(source.references.load(Ordering::Relaxed), 0);
        }
    }

    /// Only canonical absence succeeds without a loan or acquired owner.
    #[test]
    fn nullable_loan_and_owner_slots_check_shape() {
        let mut source = Probe {
            references: AtomicU32::new(1),
            selection: Selection::Canonical,
        };
        let present = ComRaw::<IUnknown> {
            object: core::ptr::from_mut(&mut source).cast(),
            vtable: &TABLE,
        };
        let absent = ComRaw::null();
        // SAFETY: Canonical absence has no backing or ownership obligation.
        assert!(
            unsafe { ComRef::<IUnknown>::__nc_from_raw_optional_borrowed_checked(absent) }
                .unwrap()
                .is_none()
        );
        assert!(
            unsafe { ComArc::<IUnknown>::__nc_from_raw_optional_owned_checked(NcRawSharedOwner::null()) }
                .unwrap()
                .is_none()
        );

        for half_null in [
            ComRaw {
                object: present.object,
                vtable: core::ptr::null(),
            },
            ComRaw {
                object: core::ptr::null_mut(),
                vtable: present.vtable,
            },
        ] {
            // SAFETY: Neither checked helper reads pointers from half-null inputs.
            assert_eq!(
                unsafe { ComRef::<IUnknown>::__nc_from_raw_optional_borrowed_checked(half_null) }.unwrap_err(),
                NC_E_POINTER
            );
            assert_eq!(
                unsafe { ComArc::<IUnknown>::__nc_from_raw_optional_owned_checked(transfer(half_null)) }.unwrap_err(),
                NC_E_POINTER
            );
        }
        // SAFETY: The exact stack fixture keeps its value, lifecycle and table live.
        let borrowed = unsafe { ComRef::<IUnknown>::__nc_from_raw_optional_borrowed_checked(present) }
            .unwrap()
            .unwrap();
        assert_eq!(borrowed.as_raw(), present);
        assert_eq!(source.references.load(Ordering::Relaxed), 1);
        // SAFETY: The present pair transfers the fixture's one shared owner.
        let owned = unsafe { ComArc::<IUnknown>::__nc_from_raw_optional_owned_checked(transfer(present)) }
            .unwrap()
            .unwrap();
        assert_eq!(owned.as_raw(), present);
        drop(owned);
        assert_eq!(source.references.load(Ordering::Relaxed), 0);
    }

    /// Missing metadata rejects both views and consumes only the transferred owner.
    #[test]
    fn missing_identity_preserves_borrow_and_releases_shared_transfer() {
        let mut source = Probe {
            references: AtomicU32::new(1),
            selection: Selection::Canonical,
        };
        let table = IUnknownVTable { interface_id: core::ptr::null() };
        let raw = ComRaw {
            object: core::ptr::from_mut(&mut source).cast(),
            vtable: &table,
        };
        // SAFETY: Both words are readable and the borrowed check owns no count.
        assert_eq!(
            unsafe { ComRef::<IUnknown>::__nc_from_raw_optional_borrowed_checked(raw) }.unwrap_err(),
            NC_E_POINTER
        );
        assert_eq!(source.references.load(Ordering::Relaxed), 1);
        // SAFETY: This output transfers the fixture's sole owner. The common release
        // entry remains valid independently of the missing interface metadata.
        assert_eq!(
            unsafe { ComArc::<IUnknown>::__nc_from_raw_optional_owned_checked(transfer(raw)) }.unwrap_err(),
            NC_E_POINTER
        );
        assert_eq!(source.references.load(Ordering::Relaxed), 0);
    }

    /// A wrong returned contract is rejected through its common lifecycle table.
    #[test]
    fn wrong_identity_releases_owned_pair_and_null_shapes_are_rejected() {
        let mut source = Probe {
            references: AtomicU32::new(1),
            selection: Selection::Canonical,
        };
        let wrong_table = IUnknownVTable { interface_id: &NcInterfaceId::NONE };
        let raw = ComRaw {
            object: core::ptr::from_mut(&mut source).cast(),
            vtable: &wrong_table,
        };
        // SAFETY: the wrong identity still supplies a live common lifecycle prefix.
        assert!(unsafe { ComArc::<IUnknown>::__nc_from_raw_owned_checked(transfer(raw)) }.is_err());
        assert_eq!(source.references.load(Ordering::Relaxed), 0);
        for malformed in [
            ComRaw::null(),
            ComRaw {
                object: raw.object,
                vtable: core::ptr::null(),
            },
            ComRaw {
                object: core::ptr::null_mut(),
                vtable: &TABLE,
            },
        ] {
            // SAFETY: shape validation rejects these records without reading their pointers.
            assert_eq!(
                unsafe { ComArc::<IUnknown>::__nc_from_raw_owned_checked(transfer(malformed)) }.unwrap_err(),
                NC_E_POINTER
            );
        }
        assert_eq!(source.references.load(Ordering::Relaxed), 0);
    }
}
