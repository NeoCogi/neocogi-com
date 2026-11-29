//! Exclusive COM ownership and borrowing of its live target.
//!
//! `proof/ComProof/Boxed.lean` models `ComBox` as the sole owner.
//! `owner_action_requires_idle` describes the loan restriction on consuming
//! `query`, `upcast`, `into_raw`, and `Drop`. `destroyed_is_terminal` describes the target
//! after provider-local destruction. `Borrow.lean` describes the loans made by
//! `as_com_ref`, `as_com_mut`, `query_ref`, and `query_mut`.

use core::ops::{Deref, DerefMut};

use crate::lifetime::{try_box_cast, NcBoxedLifetimeState};
use crate::ptr::NonNullComRaw;
use crate::{
    __ComSupportsInterfaceThreading, CanWeakenThreading, ComInterface, ComMut, ComRaw, ComRef, ComRustInterface, IUNKNOWN_INTERFACE_ID,
    NcInterfaceId, NcStatus, ThreadSend, ThreadSync, NC_E_POINTER,
};

/// Generated bridge from a concrete exclusive provider to its SDK allocator.
#[doc(hidden)]
pub trait __NcBoxConstructor: Sized {
    /// Publishes the exact selected interface directly from the concrete value.
    fn __nc_construct_box<I: ComInterface>(self) -> ComBox<I>
    where
        Self: __ComSupportsInterfaceThreading<I::Threading>;
}

/// The sole transferable owner of a live COM value.
///
/// Shared and mutable views borrow the target for the corresponding owner
/// borrow. Consuming interface selection moves this single owner. Drop destroys
/// the value and frees storage synchronously in the allocating provider.
/// The selected interface's signed threading declaration determines `Send` and
/// `Sync` for the owner.
///
/// ```compile_fail
/// use neocogi_com::{ComBox, IUnknown};
/// fn duplicate(owner: ComBox<IUnknown>) { let second = owner.clone(); }
/// ```
#[repr(transparent)]
pub struct ComBox<T: ComInterface + ?Sized> {
    /// Present object/table pair carrying the allocation's unique ownership token.
    raw: NonNullComRaw<T>,
}

impl<I: ComInterface> ComBox<I> {
    /// Allocates an exclusive generated provider directly as the selected interface.
    ///
    /// The expected type of `ComBox<I>` selects `I`. A build rejects a target
    /// absent from the provider's exact static catalog when it instantiates this
    /// call. The concrete Rust value must satisfy the selected threading bounds.
    pub fn new<T: __NcBoxConstructor + __ComSupportsInterfaceThreading<I::Threading>>(value: T) -> Self {
        value.__nc_construct_box()
    }
}

impl<T: ComInterface + ?Sized> ComBox<T> {
    /// Adopts the sole owner transferred by an exclusive provider, preserving its table.
    /// This unchecked transfer trusts the supplied pairing; checked ABI adoption
    /// independently validates identities and selects canonical dispatch.
    ///
    /// # Safety
    /// The present raw pair transfers one unique initialized owner, with common
    /// boxed storage and exact T identity. The value has no outstanding
    /// access loans, and its provider stays loaded until its owner is released.
    /// Every advertised interface honors its signed threading declaration, which
    /// covers inherited and queried access and permits destruction on another
    /// thread if the interface allows transfer. The provider's catalog contains
    /// the exact tables for every declared base and canonical `IUnknown`.
    /// Either null word makes the pair absent.
    pub unsafe fn from_raw_owned(raw: ComRaw<T>) -> Option<Self> {
        Some(Self { raw: NonNullComRaw::new(raw)? })
    }

    /// Checks a transferred boxed argument or result and adopts its canonical interface table.
    /// Validates the supplied identity independently before selecting the table;
    /// copied equivalent tables are accepted without retaining another reference.
    /// `boxed_adoption_uses_canonical_table` and `canonical_rejection_keeps_boxed_cleanup`
    /// in `proof/ComProof/Wire.lean` describe the success and cleanup decisions.
    ///
    /// # Safety
    /// A present pair transfers the sole genuine boxed owner and its matching
    /// readable lifecycle table. Rejection consumes that boxed owner. The ABI
    /// producer guarantees boxed backing, that all dependent loans have ended,
    /// and the same signed interface, threading and catalog obligations as
    /// [`Self::from_raw_owned`].
    #[doc(hidden)]
    pub unsafe fn __nc_from_raw_owned_checked(raw: ComRaw<T>) -> Result<Self, NcStatus> {
        if !raw.is_present() {
            return Err(NC_E_POINTER);
        }
        // The producer guarantees boxed backing; identity rejection consumes
        // that known boxed owner directly, without selecting a release policy.
        let checked = unsafe { crate::raw::validate_interface(raw) }.and_then(|()| unsafe { try_box_cast(raw.object.cast(), &T::INTERFACE_ID) });
        let table = match checked {
            Ok(table) => table,
            Err(error) => {
                unsafe { NcBoxedLifetimeState::release(raw.object.cast()) };
                return Err(error);
            }
        };
        // SAFETY: both identity authorities agree. Move the sole owner into the
        // canonical view; do not cache the equivalent incoming table or retain.
        unsafe { Self::from_raw_owned(ComRaw { object: raw.object, vtable: table.cast() }) }.ok_or(NC_E_POINTER)
    }

    /// Transfers ownership without destruction; the recipient must adopt it once.
    pub fn into_raw(self) -> ComRaw<T> {
        core::mem::ManuallyDrop::new(self).raw.as_raw()
    }

    /// Borrows the raw C record without transferring or duplicating ownership.
    pub fn as_raw(&self) -> ComRaw<T> {
        self.raw.as_raw()
    }

    /// Lends shared target access while this owner keeps the value live.
    pub fn as_com_ref(&self) -> ComRef<'_, T, T::Threading> {
        // SAFETY: this owner keeps the initialized value alive throughout the borrow.
        unsafe { ComRef::from_raw_borrowed(self.as_raw()) }.expect("present exclusive owner")
    }

    /// Lends exclusive target access while this owner keeps the value live.
    pub fn as_com_mut(&mut self) -> ComMut<'_, T, T::Threading> {
        // SAFETY: The exclusive owner reborrow grants unique access to the live target.
        unsafe { ComMut::from_raw_borrowed(self.as_raw()) }.expect("present exclusive owner")
    }

    /// Selects an interface by moving, rather than duplicating, the sole owner.
    /// Failure returns the unchanged owner. Interface selection is not authority
    /// to destroy an object that the caller may still need (including an ancestor
    /// of an active receiver); the caller decides whether to retry or drop it.
    /// Selecting the same exact interface reuses this owner's validated table.
    /// The target can retain or discard this owner's threading permissions.
    pub fn query<U: ComInterface>(self) -> Result<ComBox<U>, (NcStatus, Self)>
    where
        T::Threading: CanWeakenThreading<U::Threading>,
    {
        // This owner already proves its exact interface contract. Resolve the
        // identity comparison during compilation: relying on LTO to fold ordinary
        // PartialEq kept per-type comparisons in size-optimized provider code.
        // A different revision must still take checked discovery, even for the
        // same IID. Both identities come from static unsafe ComInterface proofs.
        let identical = const { T::INTERFACE_ID.const_eq(U::INTERFACE_ID) };
        let table = match identical {
            true => self.as_raw().vtable.cast(),
            false => match unsafe { try_box_cast(self.as_raw().object.cast(), &U::INTERFACE_ID) } {
                Ok(table) => table,
                Err(status) => return Err((status, self)),
            },
        };
        let raw = self.into_raw();
        // SAFETY: exact identity or checked lookup establishes U. The unchanged
        // allocation transfers its sole owner. The source satisfies the target's
        // threading requirements, and no retention or borrowing is added.
        Ok(unsafe { ComBox::from_raw_owned(ComRaw { object: raw.object, vtable: table.cast() }) }.expect("present owner"))
    }

    /// Moves the sole owner to an exact declared base or canonical `IUnknown`.
    ///
    /// The result type selects the base. A build checks its exact ancestry when
    /// it instantiates this call. A valid boxed provider always supplies the
    /// corresponding table. The resulting owner carries the base's threading
    /// permissions. Use [`Self::query`] when the interface is discovered at run time.
    pub fn upcast<U: ComInterface>(self) -> ComBox<U>
    where
        T: ComRustInterface,
        T::Threading: CanWeakenThreading<U::Threading>,
    {
        const {
            if !U::INTERFACE_ID.const_eq(IUNKNOWN_INTERFACE_ID) {
                let chain = T::__NC_INTERFACE_CHAIN;
                // The first entry describes T itself. Only its bases are upcasts.
                let mut index = 1;
                while index < chain.len() {
                    let base = chain[index];
                    if NcInterfaceId::new(base.interface_id, base.abi_signature).const_eq(U::INTERFACE_ID) {
                        break;
                    }
                    index += 1;
                }
                assert!(index < chain.len(), "upcast target is not an exact declared base");
            }
        }
        self.query().expect("boxed provider must supply its exact base table")
    }

    /// Lends shared target access through another exact interface.
    ///
    /// The view inherits the owner borrow and its threading permission. Missing
    /// contracts and revision mismatches remain distinct errors.
    pub fn query_ref<U: ComInterface>(&self) -> Result<ComRef<'_, U, T::Threading>, NcStatus> {
        let object = self.as_raw().object;
        // SAFETY: this owner retains common exclusive storage and immutable class
        // tables. Lookup checks U's exact identity without changing ownership.
        let vtable = unsafe { try_box_cast(object.cast(), &U::INTERFACE_ID) }?;
        // SAFETY: lookup certifies the table, and borrowing self retains the
        // matching storage and initialized value for the returned Rust lifetime.
        unsafe { ComRef::from_raw_borrowed(ComRaw { object, vtable: vtable.cast() }) }.ok_or(NC_E_POINTER)
    }

    /// Lends exclusive target access through another exact interface.
    pub fn query_mut<U: ComInterface>(&mut self) -> Result<ComMut<'_, U, T::Threading>, NcStatus> {
        let object = self.as_raw().object;
        // SAFETY: the exclusive owner borrow retains boxed storage and authorizes
        // mutable access. Lookup selects U's exact table without transferring it.
        let vtable = unsafe { try_box_cast(object.cast(), &U::INTERFACE_ID) }?;
        unsafe { ComMut::from_raw_borrowed(ComRaw { object, vtable: vtable.cast() }) }.ok_or(NC_E_POINTER)
    }
}

impl<T: ComInterface + ?Sized> Drop for ComBox<T> {
    fn drop(&mut self) {
        // SAFETY: Drop consumes the sole owner after its loans have ended.
        unsafe { NcBoxedLifetimeState::release(self.raw.as_raw().object.cast()) };
    }
}

// SAFETY: The producer's transfer capability covers both use and destruction.
unsafe impl<T: ComInterface + ?Sized> Send for ComBox<T> where T::Threading: CanWeakenThreading<ThreadSend> {}
// SAFETY: Sharing the owner by reference permits only shared target access.
unsafe impl<T: ComInterface + ?Sized> Sync for ComBox<T> where T::Threading: CanWeakenThreading<ThreadSync> {}

impl<T: ComRustInterface> Deref for ComBox<T> {
    type Target = T::Wrapper<T::Threading>;

    fn deref(&self) -> &Self::Target {
        // SAFETY: the owner borrow retains the target and grants shared access.
        T::__nc_wrapper_ref(unsafe { crate::ComInterfacePointer::borrow_pair(&self.raw) })
    }
}

impl<T: ComRustInterface> DerefMut for ComBox<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        // SAFETY: the unique owner borrow grants exclusive access to the target.
        T::__nc_wrapper_mut(unsafe { crate::ComInterfacePointer::borrow_pair_mut(&mut self.raw) })
    }
}

impl<T: ComInterface + ?Sized> core::fmt::Debug for ComBox<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("ComBox").field(&self.as_raw().object).finish()
    }
}
