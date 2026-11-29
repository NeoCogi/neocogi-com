//! Owning and borrowed smart pointers for reference-counted COM interfaces.
//!
//! [`ComPtr`] models one owned reference and performs `AddRef`/`Release` on
//! clone/drop. [`ComRef`] lends shared method access and [`ComMut`] lends mutable method access.
//! An owner's signed interface determines its compile-time thread permissions.
//! A borrow carries its actual lender's permissions through method lookup.
//! All of these views use the same C object/table pair.
//!
//! | Rust handle | Required for Send | Required for Sync |
//! |---|---|---|
//! | `ComPtr`, `WeakComPtr` | Send and Sync | Send and Sync |
//! | `ComBox`, `ComMut` | Send | Sync |
//! | `ComRef` | Sync | Sync |
//!
//! `proof/ComProof/Borrow.lean` models the authority of the loans.
//! `read_worker_requires_sync` and `writing_worker_checks_returned_permission`
//! describe the evidence behind the loan thread bounds.
//!
//! [`ComPtr::query`] acquires another reference of the exact selected interface.
//! The new handle may have weaker permissions and the original retains its type.
//! The caller checks the signed target bound before querying native metadata.
//! A lifetime counter protects ownership. The provider also owes its signed
//! method, aliasing and lifecycle guarantees.

use core::marker::PhantomData;

use crate::{ComRaw, ComInterface, NC_E_POINTER, NcAbiThreadingMode, NcStatus};

/// Sealed marker for the compile-time threading capability of a COM handle.
///
/// The marker is part of the Rust type only; C ABI interface pairs have the
/// same representation regardless of threading mode. Sealing is important
/// because the crate's safe `Send` and `Sync` implementations recognize only
/// these capabilities and must not accept downstream-invented modes with
/// unspecified semantics.
pub trait ThreadingModel: Sized + sealed::Sealed + sealed::WeakensTo<Self> + 'static {
    /// Canonical ABI signature identity for this pointer threading mode.
    const ABI_THREADING_MODE: NcAbiThreadingMode;
}

/// A threading mode that supplies all the permissions of `Target`.
///
/// Every mode can be weakened to [`ThreadLocal`] or retained unchanged.
/// [`ThreadSafe`] also supplies either intermediate mode. Only the SDK can
/// implement this relation.
///
/// ```compile_fail
/// use neocogi_com::{ComMut, IUnknown, ThreadSend, ThreadSync};
/// fn strengthen(loan: ComMut<'_, IUnknown, ThreadSend>) {
///     let _ = loan.into_threading::<ThreadSync>();
/// }
/// ```
pub trait CanWeakenThreading<Target: ThreadingModel>: ThreadingModel + sealed::WeakensTo<Target> {}

impl<Source, Target> CanWeakenThreading<Target> for Source
where
    Source: ThreadingModel + sealed::WeakensTo<Target>,
    Target: ThreadingModel,
{
}

/// Default pointer mode carrying no permission for cross-thread use.
///
/// This restricts the particular pointer, not every alias to the underlying
/// object. A thread-safe object may be viewed through a `ThreadLocal` pointer as
/// a conservative capability downgrade. The marker deliberately makes both
/// owning and borrowed handles neither `Send` nor `Sync`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ThreadLocal {
    _not_send_sync: PhantomData<*mut ()>,
}

/// Pointer mode positively guaranteeing cross-thread calls and destruction.
///
/// Handles carrying this marker are `Send` and `Sync`, so the producer must
/// guarantee safe concurrent method calls and final release on an arbitrary
/// thread. The marker records that pre-existing guarantee; it does not create
/// synchronization or make a thread-local object safe.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ThreadSafe;

/// Permits moving a unique owner or mutable loan to another thread.
///
/// A shared target loan remains thread-local. The provider permits use and
/// destruction on the thread that receives the unique owner.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ThreadSend;

/// Permits sharing a live target reference across threads.
///
/// A whole owner or writable loan stays on its original thread. The shared
/// access guarantee applies while a live lender remains in place.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ThreadSync;

impl ThreadingModel for ThreadLocal {
    const ABI_THREADING_MODE: NcAbiThreadingMode = NcAbiThreadingMode::ThreadLocal;
}

impl ThreadingModel for ThreadSafe {
    const ABI_THREADING_MODE: NcAbiThreadingMode = NcAbiThreadingMode::ThreadSafe;
}

impl ThreadingModel for ThreadSend {
    const ABI_THREADING_MODE: NcAbiThreadingMode = NcAbiThreadingMode::ThreadSend;
}

impl ThreadingModel for ThreadSync {
    const ABI_THREADING_MODE: NcAbiThreadingMode = NcAbiThreadingMode::ThreadSync;
}

mod sealed {
    use super::{ThreadLocal, ThreadSafe, ThreadSend, ThreadSync, ThreadingModel};

    /// Prevents downstream crates from inventing unsupported threading modes.
    pub trait Sealed {}

    impl Sealed for ThreadLocal {}
    impl Sealed for ThreadSafe {}
    impl Sealed for ThreadSend {}
    impl Sealed for ThreadSync {}

    /// Defines the weakening allowed by the safe handle conversions.
    pub trait WeakensTo<Target: ThreadingModel> {}

    impl<Source: ThreadingModel> WeakensTo<ThreadLocal> for Source {}
    impl WeakensTo<ThreadSafe> for ThreadSafe {}
    impl WeakensTo<ThreadSend> for ThreadSafe {}
    impl WeakensTo<ThreadSync> for ThreadSafe {}
    impl WeakensTo<ThreadSend> for ThreadSend {}
    impl WeakensTo<ThreadSync> for ThreadSync {}
}

/// Private non-null object/table pair shared by Rust owners and borrowed wrappers.
/// NonNull preserves the two-word niche for Option<ComPtr>, unlike storing the
/// nullable C record directly. Its repr(C) fields match ComRaw for borrowed wrappers.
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

/// Owning, typed `{ object, interface_vtable }` COM handle.
///
/// Clone acquires one reference and Drop releases one. A counted owner may lend
/// shared access for its borrow lifetime. The interface marker and threading
/// mode remain static.
///
/// # Why two pointers are intentional
///
/// Earlier implementations stored one interface header per inheritance path,
/// then one per distinct contract, then one pointer per header with an owner
/// offset in its vtable. Those designs coupled logical interface identities to
/// physical object slots. They required header initialization, offset generation,
/// inherited-prefix owner recovery, and object storage growing with interfaces.
/// One early flattening also retained full inspection metadata at runtime; compact
/// dispatch must remain independent of those schemas under any representation.
///
/// This representation deliberately stores the allocation and selected table in
/// every handle. Query changes the table while preserving the object address;
/// ordinary methods receive the object directly. Objects contain no interface
/// headers and vtables contain no owner offsets. This removes that layout problem
/// rather than requiring a C++-style primary-base sharing algorithm.
///
/// The cost is explicit: on 64-bit targets a handle is 16 rather than 8 bytes.
/// Removing five old headers saves 40 bytes per object, offset by 8 extra bytes
/// per stored handle; the header/handle storage breaks even at five handles.
/// Alignment, application state, and static tables are separate costs. Larger
/// handles can increase memory traffic; no blanket speed or binary-size win is
/// promised. Review changes against measured object, handle, and deployment costs,
/// rather than treating the second pointer itself as accidental duplication.
///
/// Inherited method-table prefixes remain a separate dispatch-layout decision:
/// two-pointer handles do not by themselves deduplicate their function entries.
/// There is no backward-compatibility requirement to preserve the former ABI.
///
/// Query execution and ownership validation deliberately use one non-generic
/// body. Source and destination identities are data, not reasons to emit another
/// copy of the same checks for every typed handle. Generated object queries use
/// the same separation: small typed adapters supply their counter and tables to
/// one common implementation without exposing application state or field offsets.
pub struct ComPtr<T: ComInterface + ?Sized> {
    /// Present raw pair owning exactly one allocation-wide reference.
    raw: NonNullComRaw<T>,
}

/// Generated bridge from a concrete shared provider to its SDK allocator.
#[doc(hidden)]
pub trait __NcSharedConstructor: Sized {
    /// Publishes the exact selected interface directly from the concrete value.
    fn __nc_construct_shared<I: ComInterface>(self) -> ComPtr<I>
    where
        Self: crate::__ComSupportsInterfaceThreading<I::Threading>;
}

impl<I: ComInterface> ComPtr<I> {
    /// Allocates one shared provider and selects its exact signed interface.
    ///
    /// The concrete value must satisfy the selected interface's Rust bounds.
    /// Building the call requires that interface in the provider's static catalog.
    pub fn new<T: __NcSharedConstructor + crate::__ComSupportsInterfaceThreading<I::Threading>>(value: T) -> Self {
        value.__nc_construct_shared()
    }
}

// SAFETY: signed Shared construction grants concurrent calls and arbitrary-thread cleanup.
unsafe impl<T: ComInterface + ?Sized> Send for ComPtr<T> where T::Threading: CanWeakenThreading<ThreadSafe> {}
// SAFETY: the same signed guarantee permits simultaneous calls through aliases.
unsafe impl<T: ComInterface + ?Sized> Sync for ComPtr<T> where T::Threading: CanWeakenThreading<ThreadSafe> {}

/// Shared method access to a live COM interface for the lender's lifetime.
///
/// Copying the view leaves ownership unchanged. Shared owners, boxed owners
/// and call-scoped providers can all supply a live loan. Calls use the
/// shared target borrow supplied by its lender.
/// `Trace.shared_never_writes` in `proof/ComProof/Borrow.lean` covers a tree
/// with shared source permission. A provider may still synchronize its own fields.
///
/// ```compile_fail
/// use neocogi_com::{ComPtr, ComRef, IUnknown};
/// fn escape(owner: ComPtr<IUnknown>) -> ComRef<'static, IUnknown> {
///     owner.as_com_ref()
/// }
/// ```
pub struct ComRef<'a, T: ComInterface + ?Sized, M: ThreadingModel = ThreadLocal> {
    /// Present pair borrowed for the declared lifetime.
    raw: NonNullComRaw<T>,
    /// Prevents the view from outliving its lending owner.
    _interface: PhantomData<&'a T>,
    /// Preserves thread affinity without changing the C representation.
    _mode: PhantomData<M>,
}
impl<T: ComInterface + ?Sized, M: ThreadingModel> Copy for ComRef<'_, T, M> {}
impl<T: ComInterface + ?Sized, M: ThreadingModel> Clone for ComRef<'_, T, M> {
    /// Copies only an existing borrow, never another owned reference.
    fn clone(&self) -> Self {
        *self
    }
}
// SAFETY: construction establishes cross-thread permission for the borrow's lifetime.
unsafe impl<T: ComInterface + ?Sized> Send for ComRef<'_, T, ThreadSync> {}
unsafe impl<T: ComInterface + ?Sized> Send for ComRef<'_, T, ThreadSafe> {}
// SAFETY: concurrent access follows that same producer guarantee.
unsafe impl<T: ComInterface + ?Sized> Sync for ComRef<'_, T, ThreadSync> {}
unsafe impl<T: ComInterface + ?Sized> Sync for ComRef<'_, T, ThreadSafe> {}

/// Exclusive target access borrowed from a live COM lender.
///
/// The loan holds exclusive authority for its lifetime. It can move between
/// calls and make shorter shared or exclusive reborrows.
/// `exclusive_source_suspends_lender` in `proof/ComProof/Borrow.lean` also
/// applies when an exclusive receiver lends a read-only result.
pub struct ComMut<'a, T: ComInterface + ?Sized, M: ThreadingModel = ThreadLocal> {
    /// Present pair borrowed for the declared lifetime.
    raw: NonNullComRaw<T>,
    /// Binds the loan to the lender's mutable borrow.
    _interface: PhantomData<&'a mut T>,
    /// Preserves the lender's threading capability.
    _mode: PhantomData<M>,
}

// SAFETY: Construction establishes cross-thread permission for the loan's life.
unsafe impl<T: ComInterface + ?Sized> Send for ComMut<'_, T, ThreadSend> {}
unsafe impl<T: ComInterface + ?Sized> Send for ComMut<'_, T, ThreadSafe> {}
// SAFETY: Shared access to the loan grants only shared method lookup.
unsafe impl<T: ComInterface + ?Sized> Sync for ComMut<'_, T, ThreadSync> {}
unsafe impl<T: ComInterface + ?Sized> Sync for ComMut<'_, T, ThreadSafe> {}

impl<T: crate::ComRustInterface> core::ops::Deref for ComPtr<T> {
    type Target = T::Wrapper<T::Threading>;
    /// Lends a transparent method view over this pair without allocating or retaining.
    fn deref(&self) -> &Self::Target {
        // SAFETY: this owner retains the pair/table and its threading evidence.
        T::__nc_wrapper_ref(unsafe { crate::ComInterfacePointer::borrow_pair(&self.raw) })
    }
}
impl<T: crate::ComRustInterface, M: ThreadingModel> core::ops::Deref for ComRef<'_, T, M> {
    type Target = T::Wrapper<M>;
    /// Lends method access within the existing borrowed lifetime.
    fn deref(&self) -> &Self::Target {
        // SAFETY: the existing source borrow certifies this table and call lifetime.
        T::__nc_wrapper_ref(unsafe { crate::ComInterfacePointer::borrow_pair(&self.raw) })
    }
}
impl<T: crate::ComRustInterface, M: ThreadingModel> core::ops::Deref for ComMut<'_, T, M> {
    type Target = T::Wrapper<M>;
    /// Lends shared method access while the mutable loan is shared-borrowed.
    fn deref(&self) -> &Self::Target {
        // SAFETY: The lender keeps the matching object and table alive.
        T::__nc_wrapper_ref(unsafe { crate::ComInterfacePointer::borrow_pair(&self.raw) })
    }
}
impl<T: crate::ComRustInterface, M: ThreadingModel> core::ops::DerefMut for ComMut<'_, T, M> {
    /// Lends mutable lookup using this exclusive target borrow.
    fn deref_mut(&mut self) -> &mut Self::Target {
        // SAFETY: mutable lookup cannot replace the opaque unsized pair storage.
        T::__nc_wrapper_mut(unsafe { crate::ComInterfacePointer::borrow_pair_mut(&mut self.raw) })
    }
}
impl<T: ComInterface + ?Sized> ComPtr<T> {
    /// Adopts one raw owned reference without incrementing its count.
    ///
    /// # Safety
    /// A present pair must identify T's exact live implementation and table and
    /// transfer one shared reference. Every advertised interface fulfills its
    /// signed minimum. T's signed mode applies to inherited and queried
    /// projections and to the lifecycle operations available through the owner,
    /// including eventual destruction and, after downgrade, weak deallocation.
    /// Both-null absence is allowed. A half-null pair violates the raw contract.
    pub unsafe fn from_raw_owned(raw: ComRaw<T>) -> Option<Self> {
        Some(Self {
            raw: NonNullComRaw::new(raw)?,
        })
    }
    /// Validates a returned contract before adopting its transferred reference.
    /// `owned_identity_rejection_keeps_declared_policy` in `proof/ComProof/Wire.lean`
    /// describes the cleanup obligation for a present rejected transfer.
    ///
    /// # Safety
    /// A present pair transfers an actual shared reference with readable matching
    /// lifecycle storage under this native ABI; no common allocation header is assumed.
    /// This checks interface identity, not the provider's ownership implementation.
    /// Even a wrong typed identity must be releasable through its selected table.
    /// A matching pair carries the signed interface and handle-mode obligations
    /// of [`Self::from_raw_owned`]. Null shapes need no dereference.
    #[doc(hidden)]
    pub unsafe fn __nc_from_raw_owned_checked(raw: ComRaw<T>) -> Result<Self, NcStatus> {
        // SAFETY: the caller supplies readable common lifecycle storage.
        if let Err(status) = unsafe { raw::validate_interface(raw) } {
            // SAFETY: a present mismatched interface still owns one common reference.
            unsafe { raw::release(raw) };
            return Err(status);
        }
        // SAFETY: validation proved T and the input transfers ownership unchanged.
        unsafe { Self::from_raw_owned(raw) }.ok_or(NC_E_POINTER)
    }
    /// Checks a nullable shared-owner transfer from a successful ABI call.
    ///
    /// # Safety
    /// A present pair satisfies the required checked transfer's lifecycle and
    /// threading obligations, including release on identity rejection.
    #[doc(hidden)]
    pub unsafe fn __nc_from_raw_optional_owned_checked(raw: ComRaw<T>) -> Result<Option<Self>, NcStatus> {
        if raw.is_null() {
            return Ok(None);
        }
        // SAFETY: The supplied transfer meets the checked owned result's contract.
        unsafe { Self::__nc_from_raw_owned_checked(raw) }.map(Some)
    }

    /// Retains a raw borrowed reference and returns a new owning handle.
    ///
    /// # Safety
    /// A present pair must implement T and remain live during AddRef. Any
    /// acquired owner must satisfy the obligations of [`Self::from_raw_owned`].
    pub unsafe fn clone_from_raw(raw: ComRaw<T>) -> Option<Self> {
        if !raw.is_present() {
            return None;
        }
        // SAFETY: the caller supplies T's live borrowed pair.
        if unsafe { raw::add_ref(raw) } == 0 {
            return None;
        }
        // SAFETY: the preceding AddRef transferred one new owner.
        unsafe { Self::from_raw_owned(raw) }
    }
    /// Acquires one shared reference from a declared shared-provider loan.
    ///
    /// # Safety
    /// A present pair remains live through acquisition. Its readable common
    /// table implements AddRef, and an exact match satisfies the threading
    /// obligations of [`Self::clone_from_raw`].
    #[doc(hidden)]
    pub unsafe fn __nc_clone_from_raw_checked(raw: ComRaw<T>) -> Result<Self, NcStatus> {
        // SAFETY: The lender guarantees readable live matching storage.
        unsafe { raw::validate_interface(raw) }?;
        // SAFETY: Exact identity is checked and the caller proves shared backing.
        unsafe { Self::clone_from_raw(raw) }.ok_or(crate::NC_E_INVALID_ARG)
    }
    /// Borrows the raw ABI pair without transferring ownership or extending lifetime.
    pub fn as_raw(&self) -> ComRaw<T> {
        self.raw.as_raw()
    }
    /// Creates a weak lifetime reference without retaining the object's value.
    /// Providers without the optional lifetime capability return NC_E_NOINTERFACE.
    pub fn downgrade(&self) -> Result<crate::WeakComPtr<T>, NcStatus> {
        // SAFETY: self retains/borrows the live source and preserves its capability.
        let raw = unsafe { crate::weak::downgrade(self.as_raw().cast()) }?;
        // SAFETY: successful downgrade transfers a token for this exact source.
        unsafe { crate::WeakComPtr::from_raw_owned(raw) }.ok_or(NC_E_POINTER)
    }

    /// Borrows a typed view without changing the count.
    pub fn as_com_ref(&self) -> ComRef<'_, T, T::Threading> {
        ComRef {
            raw: self.raw,
            _interface: PhantomData,
            _mode: PhantomData,
        }
    }
    /// Transfers this owner's pair; the recipient must eventually release it once.
    pub fn into_raw(self) -> ComRaw<T> {
        core::mem::ManuallyDrop::new(self).raw.as_raw()
    }

    /// Selects another contract on the same allocation and acquires one reference.
    /// The object address stays unchanged. The target may retain or weaken the
    /// source's signed permissions, and the original owner keeps its type.
    pub fn query<U: ComInterface>(&self) -> Result<ComPtr<U>, NcStatus>
    where
        T::Threading: CanWeakenThreading<U::Threading>,
    {
        let identical = const { T::INTERFACE_ID.const_eq(U::INTERFACE_ID) };
        if identical {
            // SAFETY: this owner is live and proves the exact interface contract.
            // Retaining another reference to the same interface table requires only
            // AddRef without dynamic C ABI interface discovery.
            unsafe { raw::add_ref(self.as_raw()) };
            Ok(ComPtr {
                raw: NonNullComRaw::new(ComRaw {
                    object: self.as_raw().object,
                    vtable: self.as_raw().vtable.cast(),
                })
                .expect("present source interface"),
            })
        } else {
            // SAFETY: this owner keeps the matching allocation/table pair alive.
            let out = unsafe { raw::__nc_query_interface(self.as_raw().cast::<crate::IUnknown>(), &U::INTERFACE_ID) }?;
            // SAFETY: the shared query body validates exact identity and transfers one owner.
            unsafe { ComPtr::<U>::from_raw_owned(out.cast()) }.ok_or(NC_E_POINTER)
        }
    }

    /// Checks a discovered contract with a call-scoped borrowed digest.
    pub fn supports_interface_bytes(&self, iid: crate::NcGuid, signature: &[u8; 32]) -> Result<(), NcStatus> {
        self.supports_interface_id(&crate::NcInterfaceId::new(iid, crate::NcAbiDigest::from_borrowed(signature)))
    }
    /// Queries and releases a discovered exact contract without inventing a Rust type.
    pub fn supports_interface_id(&self, expected: &crate::NcInterfaceId) -> Result<(), NcStatus> {
        // SAFETY: this owner retains the source through the common checked query.
        let out = unsafe { raw::__nc_query_interface(self.as_raw().cast::<crate::IUnknown>(), expected) }?;
        // SAFETY: the validated query transfers exactly one temporary reference.
        unsafe { raw::release(out) };
        Ok(())
    }
}
impl<'a, T: ComInterface + ?Sized, M: ThreadingModel> ComRef<'a, T, M> {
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
    /// keeps the value, allocation, table and provider code live for 'a under M.
    /// Every advertised interface honors its signed minimum. The loan preserves
    /// M for all inherited shared access it exposes.
    pub unsafe fn from_raw_borrowed(raw: ComRaw<T>) -> Option<Self> {
        Some(Self {
            raw: NonNullComRaw::new(raw)?,
            _interface: PhantomData,
            _mode: PhantomData,
        })
    }
    /// Borrows the raw pair without reference-count changes.
    pub fn as_raw(&self) -> ComRaw<T> {
        self.raw.as_raw()
    }
    /// Compares two live capabilities without querying or borrowing object state.
    /// The object/table ABI guarantees one canonical object address across all
    /// projections. Both lenders prevent their allocations from being reused.
    pub fn same_object<U: ComInterface + ?Sized, N: ThreadingModel>(&self, other: ComRef<'_, U, N>) -> bool {
        self.raw.object == other.raw.object
    }

    /// Preserves the shared loan with weaker threading evidence.
    pub fn into_threading<N: ThreadingModel>(self) -> ComRef<'a, T, N>
    where
        M: CanWeakenThreading<N>,
    {
        ComRef {
            raw: self.raw,
            _interface: PhantomData,
            _mode: PhantomData,
        }
    }

    /// Removes cross-thread permission without changing the borrow or count.
    pub fn into_thread_local(self) -> ComRef<'a, T, ThreadLocal> {
        self.into_threading::<ThreadLocal>()
    }
}
impl<'a, T: ComInterface + ?Sized> From<&'a ComPtr<T>> for ComRef<'a, T, T::Threading> {
    /// Borrows the owner for exactly the supplied lifetime.
    fn from(value: &'a ComPtr<T>) -> Self {
        value.as_com_ref()
    }
}
impl<'a, T: ComInterface + ?Sized, M: ThreadingModel> ComMut<'a, T, M> {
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
    /// allocation, table and code live and grants exclusive target access under
    /// M for the full loan lifetime 'a.
    /// Every advertised interface honors its signed minimum. The loan preserves
    /// M for all inherited access and shared reborrows it exposes.
    pub(crate) unsafe fn from_raw_borrowed(raw: ComRaw<T>) -> Option<Self> {
        Some(Self {
            raw: NonNullComRaw::new(raw)?,
            _interface: PhantomData,
            _mode: PhantomData,
        })
    }

    /// Lends shared method access for the duration of this shared reborrow.
    pub fn as_com_ref(&self) -> ComRef<'_, T, M> {
        ComRef {
            raw: self.raw,
            _interface: PhantomData,
            _mode: PhantomData,
        }
    }

    /// Lends exclusive target access for the duration of this shorter reborrow.
    pub fn as_com_mut(&mut self) -> ComMut<'_, T, M> {
        ComMut {
            raw: self.raw,
            _interface: PhantomData,
            _mode: PhantomData,
        }
    }

    /// Borrows the raw pair without transferring ownership.
    pub fn as_raw(&self) -> ComRaw<T> {
        self.raw.as_raw()
    }

    /// Moves the exclusive loan with weaker threading evidence.
    pub fn into_threading<N: ThreadingModel>(self) -> ComMut<'a, T, N>
    where
        M: CanWeakenThreading<N>,
    {
        ComMut {
            raw: self.raw,
            _interface: PhantomData,
            _mode: PhantomData,
        }
    }

    /// Weakens threading permission for the remainder of the mutable loan.
    pub fn into_thread_local(self) -> ComMut<'a, T, ThreadLocal> {
        self.into_threading::<ThreadLocal>()
    }
}

impl<T: ComInterface + ?Sized> Clone for ComPtr<T> {
    /// Acquires one additional allocation-wide reference.
    fn clone(&self) -> Self {
        // SAFETY: this owner keeps its common lifecycle prefix live.
        unsafe { raw::add_ref(self.as_raw()) };
        Self { raw: self.raw }
    }
}
impl<T: ComInterface + ?Sized> Drop for ComPtr<T> {
    /// Consumes exactly this reference; final release destroys the shared allocation.
    fn drop(&mut self) {
        // SAFETY: construction/clone established exactly one owned reference.
        unsafe { raw::release(self.as_raw()) };
    }
}
impl<T: ComInterface + ?Sized> core::fmt::Debug for ComPtr<T> {
    /// Formats both addresses without dereferencing foreign storage.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("ComPtr").field(&self.as_raw()).finish()
    }
}
impl<T: ComInterface + ?Sized, M: ThreadingModel> core::fmt::Debug for ComRef<'_, T, M> {
    /// Formats the borrowed pair without extending its lifetime.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("ComRef").field(&self.as_raw()).finish()
    }
}

/// Unsafe ABI operations on explicit object/table pairs.
pub mod raw {
    use crate::{ComInterface, ComRaw, IUnknown, NcInterfaceId};
    /// Performs query, exact contract validation, and ownership cleanup once for
    /// every source/destination interface combination. Types are checked at the
    /// boundary; the body requires only the common lifecycle prefix.
    ///
    /// Keeping this body non-generic prevents typed constants and ownership
    /// cleanup from duplicating the full query sequence in every caller. Success
    /// transfers one exact requested interface on the source allocation. A failed
    /// foreign call transfers nothing; a rejected successful result is released.
    ///
    /// # Safety
    /// Source must be a present, matching live object/table pair retained through
    /// the call. Expected identity metadata must be readable. A successful foreign
    /// query transfers one reference with a readable, releasable lifecycle prefix;
    /// null/half-null result shapes are rejected without reading their pointers.
    #[doc(hidden)]
    #[inline(never)]
    pub unsafe fn __nc_query_interface(source: ComRaw<IUnknown>, expected: &NcInterfaceId) -> Result<ComRaw<IUnknown>, crate::NcStatus> {
        let mut out = ComRaw::null();
        // SAFETY: the source owner lives through this synchronous operation.
        let status = unsafe { ((*source.vtable).query_interface)(source.object, expected, &mut out) };
        if status.is_err() {
            return Err(status);
        }
        // SAFETY: successful queries supply one common, releasable owned pair.
        let validation = unsafe { __nc_validate_iunknown_interface(out, expected) }.and_then(|()| match out.object == source.object {
            true => Ok(()),
            false => Err(crate::NC_E_INVALID_ARG),
        });
        match validation {
            Ok(()) => Ok(out),
            Err(status) => {
                // SAFETY: consume the successful query's transfer on rejection.
                unsafe {
                    release(out);
                }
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
    /// Retains a present borrowed pair; absent/malformed null shapes return zero.
    ///
    /// # Safety
    /// Present pairs must identify a live allocation and matching lifecycle table.
    pub unsafe fn add_ref<T: ComInterface + ?Sized>(raw: ComRaw<T>) -> u32 {
        if !raw.is_present() {
            return 0;
        }
        let raw = raw.cast::<crate::IUnknown>();
        // SAFETY: caller guarantees the matching live object and table.
        unsafe { ((*raw.vtable).add_ref)(raw.object) }
    }
    /// Consumes one owned reference; never accesses the object after final release.
    ///
    /// # Safety
    /// Present pairs must transfer one reference to their matching lifecycle table.
    pub unsafe fn release<T: ComInterface + ?Sized>(raw: ComRaw<T>) -> u32 {
        if !raw.is_present() {
            return 0;
        }
        let raw = raw.cast::<crate::IUnknown>();
        // SAFETY: caller transfers one reference and the table owns destruction.
        unsafe { ((*raw.vtable).release)(raw.object) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::c_void,
        sync::atomic::{AtomicU32, Ordering},
    };
    use crate::{IUnknown, IUnknownVTable, NcInterfaceId, NC_E_INVALID_ARG, NC_OK};

    /// Stack-owned foreign fixture; counts track logical owners without freeing storage.
    /// Tests keep it alive until every logical COM owner has been released.
    struct Probe {
        /// Live logical references, including transient successful query results.
        references: AtomicU32,
        /// Optional substitute allocation simulating a broken QueryInterface.
        destination: *mut c_void,
    }
    enum IProbe {}
    unsafe impl ComInterface for IProbe {
        const INTERFACE_ID: NcInterfaceId = NcInterfaceId::new(
            crate::NcGuid::from_fields(0x1234_5678, 0x1234, 0x5678, [1, 2, 3, 4, 5, 6, 7, 8]),
            crate::abi_digest::NcAbiDigest::from_static(&[1u8; 32]),
        );
        type Threading = ThreadLocal;
        type VTable = IUnknownVTable;
    }
    static PROBE_TABLE: IUnknownVTable = IUnknownVTable {
        interface_id: &IProbe::INTERFACE_ID,
        query_interface: query,
        add_ref: retain,
        release,
        downgrade: None,
    };

    /// Publishes a matching root table, optionally paired with the wrong object.
    unsafe extern "C" fn query(object: *mut c_void, requested: *const NcInterfaceId, out: *mut ComRaw<IUnknown>) -> NcStatus {
        // SAFETY: tests supply a live Probe and writable output record.
        let source = unsafe { &*object.cast::<Probe>() };
        let destination = match source.destination.is_null() {
            true => object,
            false => source.destination,
        };
        let vtable = match !requested.is_null() && unsafe { &*requested } == &IProbe::INTERFACE_ID {
            true => &PROBE_TABLE,
            false => &TABLE,
        };
        // SAFETY: destination is another live Probe; AddRef transfers one logical owner.
        unsafe {
            retain(destination);
            *out = ComRaw { object: destination, vtable };
        }
        NC_OK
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
    /// Valid root contract makes object-identity rejection independent of table checks.
    static TABLE: IUnknownVTable = IUnknownVTable {
        interface_id: &IUnknown::INTERFACE_ID,
        query_interface: query,
        add_ref: retain,
        release,
        downgrade: None,
    };

    /// A zero-method Shared contract for a provider without an SDK header.
    enum SharedProbe {}
    // SAFETY: this table is static and dispatches only atomic lifecycle callbacks.
    unsafe impl ComInterface for SharedProbe {
        const INTERFACE_ID: NcInterfaceId = NcInterfaceId::new(
            crate::guid_from_qualified_name("nc.tests.shared_headerless"),
            crate::NcAbiDigest::from_static(&[2; 32]),
        );
        type Threading = ThreadSafe;
        type VTable = IUnknownVTable;
    }

    std::thread_local! {
        /// Records the final release through the Local projection on its worker.
        static LOCAL_RELEASE: core::cell::Cell<Option<u32>> = const { core::cell::Cell::new(None) };
    }

    /// Selects a valid Local facet at the retained source address.
    unsafe extern "C" fn query_local(object: *mut c_void, requested: *const NcInterfaceId, out: *mut ComRaw<IUnknown>) -> NcStatus {
        // SAFETY: the live ABI invocation grants its identity and output slot.
        let requested = unsafe { *requested };
        unsafe { out.write(ComRaw::null()) };
        let vtable = if requested == IProbe::INTERFACE_ID {
            &WORKER_LOCAL
        } else if requested == IUnknown::INTERFACE_ID {
            &WORKER_UNKNOWN
        } else if requested == SharedProbe::INTERFACE_ID {
            &WORKER_SHARED
        } else {
            return crate::NC_E_NOINTERFACE;
        };
        // SAFETY: this provider is retained by the source owner during query.
        unsafe {
            retain(object);
            out.write(ComRaw { object, vtable });
        }
        NC_OK
    }

    /// Balances a Local reference and records which table finalized the object.
    unsafe extern "C" fn release_local(object: *mut c_void) -> u32 {
        // SAFETY: the caller transfers a live reference to this same provider.
        let remaining = unsafe { release(object) };
        LOCAL_RELEASE.with(|last| last.set(Some(remaining)));
        remaining
    }

    static WORKER_LOCAL: IUnknownVTable = IUnknownVTable {
        query_interface: query_local, release: release_local, ..PROBE_TABLE
    };
    static WORKER_UNKNOWN: IUnknownVTable = IUnknownVTable { query_interface: query_local, ..TABLE };
    static WORKER_SHARED: IUnknownVTable = IUnknownVTable {
        interface_id: &SharedProbe::INTERFACE_ID, query_interface: query_local, ..TABLE
    };

    #[test]
    fn signed_shared_query_releases_headerless_local_facet_on_worker() {
        let mut source = Probe { references: AtomicU32::new(1), destination: core::ptr::null_mut() };
        let raw = ComRaw { object: core::ptr::from_mut(&mut source).cast(), vtable: &WORKER_SHARED };
        // SAFETY: the live fixture has one retained reference, static matching
        // tables and atomic lifecycle operations on the calling thread.
        let owner = unsafe { ComPtr::<SharedProbe>::from_raw_owned(raw) }.unwrap();
        std::thread::scope(|scope| {
            scope.spawn(move || {
                assert_eq!(owner.downgrade().unwrap_err(), crate::NC_E_NOINTERFACE);
                let local = owner.query::<IProbe>().unwrap();
                assert!(owner.as_com_ref().same_object(local.as_com_ref()));
                drop(owner);
                drop(local);
                assert_eq!(LOCAL_RELEASE.with(core::cell::Cell::get), Some(0));
            }).join().unwrap();
        });
        assert_eq!(source.references.load(Ordering::Relaxed), 0);
    }

    /// Borrowing a shared owner preserves its selected pair without a lifecycle call.
    #[test]
    fn borrowing_preserves_pair_and_strong_count() {
        let mut source = Probe {
            references: AtomicU32::new(1),
            destination: core::ptr::null_mut(),
        };
        let raw = ComRaw {
            object: core::ptr::from_mut(&mut source).cast(),
            vtable: &TABLE,
        };
        // SAFETY: The fixture lives through the only owner. Its lifecycle count
        // is atomic, its destination field stays null, and all tables are static.
        let owner = unsafe { ComPtr::<IUnknown>::from_raw_owned(raw) }.unwrap();
        assert_eq!(owner.as_raw(), raw);
        assert_eq!(owner.as_com_ref().into_threading::<ThreadLocal>().as_raw(), raw);
        assert_eq!(source.references.load(Ordering::Relaxed), 1);
        drop(owner);
        assert_eq!(source.references.load(Ordering::Relaxed), 0);
    }

    /// Typed and discovered queries reject substitution and release its extra owner.
    #[test]
    fn query_rejects_another_object_without_leaking_its_reference() {
        let mut destination = Probe {
            references: AtomicU32::new(0),
            destination: core::ptr::null_mut(),
        };
        let mut source = Probe {
            references: AtomicU32::new(1),
            destination: core::ptr::from_mut(&mut destination).cast(),
        };
        let raw = ComRaw {
            object: core::ptr::from_mut(&mut source).cast(),
            vtable: &TABLE,
        };
        // SAFETY: source lives through Drop and its table supplies balanced lifecycle calls.
        let owner = unsafe { ComPtr::<IUnknown>::from_raw_owned(raw) }.unwrap();
        // Querying an identical interface takes the compile-time fast-path and succeeds directly.
        let same = owner.query::<IUnknown>().expect("identical interface fast-path succeeds");
        assert_eq!(source.references.load(Ordering::Relaxed), 2);
        drop(same);
        assert_eq!(source.references.load(Ordering::Relaxed), 1);

        // Querying a distinct interface goes through dynamic C ABI QueryInterface and rejects substitution.
        assert_eq!(owner.query::<IProbe>().unwrap_err(), NC_E_INVALID_ARG);
        assert_eq!(destination.references.load(Ordering::Relaxed), 0);
        assert_eq!(owner.supports_interface_id(&IProbe::INTERFACE_ID), Err(NC_E_INVALID_ARG));
        assert_eq!(destination.references.load(Ordering::Relaxed), 0);
        drop(owner);
        assert_eq!(source.references.load(Ordering::Relaxed), 0);
    }

    /// Only canonical absence succeeds without a loan or acquired owner.
    #[test]
    fn nullable_loan_and_owner_slots_check_shape() {
        let mut source = Probe {
            references: AtomicU32::new(1),
            destination: core::ptr::null_mut(),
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
        assert!(unsafe { ComPtr::<IUnknown>::__nc_from_raw_optional_owned_checked(absent) }.unwrap().is_none());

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
                unsafe { ComPtr::<IUnknown>::__nc_from_raw_optional_owned_checked(half_null) }.unwrap_err(),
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
        let owned = unsafe { ComPtr::<IUnknown>::__nc_from_raw_optional_owned_checked(present) }.unwrap().unwrap();
        assert_eq!(owned.as_raw(), present);
        drop(owned);
        assert_eq!(source.references.load(Ordering::Relaxed), 0);
    }

    /// Missing metadata rejects both views and consumes only the transferred owner.
    #[test]
    fn missing_identity_preserves_borrow_and_releases_shared_transfer() {
        let mut source = Probe {
            references: AtomicU32::new(1),
            destination: core::ptr::null_mut(),
        };
        let table = IUnknownVTable { interface_id: core::ptr::null(), ..TABLE };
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
            unsafe { ComPtr::<IUnknown>::__nc_from_raw_optional_owned_checked(raw) }.unwrap_err(),
            NC_E_POINTER
        );
        assert_eq!(source.references.load(Ordering::Relaxed), 0);
    }

    /// A wrong returned contract is rejected through its common lifecycle table.
    #[test]
    fn wrong_identity_releases_owned_pair_and_null_shapes_are_rejected() {
        let mut source = Probe {
            references: AtomicU32::new(1),
            destination: core::ptr::null_mut(),
        };
        let wrong_table = IUnknownVTable {
            interface_id: &NcInterfaceId::NONE,
            ..TABLE
        };
        let raw = ComRaw {
            object: core::ptr::from_mut(&mut source).cast(),
            vtable: &wrong_table,
        };
        // SAFETY: the wrong identity still supplies a live common lifecycle prefix.
        assert!(unsafe { ComPtr::<IUnknown>::__nc_from_raw_owned_checked(raw) }.is_err());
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
            assert_eq!(unsafe { ComPtr::<IUnknown>::__nc_from_raw_owned_checked(malformed) }.unwrap_err(), NC_E_POINTER);
        }
        assert_eq!(source.references.load(Ordering::Relaxed), 0);
    }
}
