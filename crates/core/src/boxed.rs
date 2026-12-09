//! Exclusive COM ownership and borrowing of its live target.
//!
//! `proof/ComProof/Boxed.lean` models `ComBox` as the sole owner.
//! `owner_action_requires_idle` describes the borrow restriction on consuming
//! `query`, `upcast`, `into_raw`, and `Drop`. `destroyed_is_terminal` describes the target
//! after implementation-local destruction. `Borrow.lean` describes the borrows made by
//! `as_com_ref`, `as_com_mut`, `query_ref`, and `query_mut`.

use core::{
    ffi::c_void,
    mem::ManuallyDrop,
    ops::{Deref, DerefMut},
    ptr::NonNull,
};

use crate::lifetime::{try_box_cast, NcBoxedLifetimeState};
use crate::arc::NonNullComRaw;
use crate::{__NcSupportedBy, ComInterface, ComMut, ComRaw, ComRef, ComRustInterface, IUNKNOWN_INTERFACE_ID, NC_E_POINTER, NcInterfaceId, NcStatus, raw};

/// Generated bridge from a concrete exclusive implementation to its SDK allocator.
#[doc(hidden)]
pub trait __NcBoxConstructor: Sized + 'static {
    /// Publishes the exact selected interface directly from the concrete value.
    fn __nc_construct_box<I>(self) -> ComBox<I>
    where
        I: ComInterface + __NcSupportedBy<Self>;

    /// Fallibly publishes the selected interface and its sole owning credit.
    fn __nc_try_construct_box<I>(self) -> Result<ComBox<I>, NcStatus>
    where
        I: ComInterface + __NcSupportedBy<Self>;
}

/// The sole transferable owner of a live COM value.
///
/// Shared and mutable views borrow the target for the corresponding owner
/// borrow. Consuming interface selection moves this single owner. Drop destroys
/// the value and frees storage synchronously in the allocating module.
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
    /// Allocates an exclusive generated implementation directly as the selected interface.
    ///
    /// The expected type of `ComBox<I>` selects `I`. A build rejects a target
    /// absent from the implementation's exact static table array when it instantiates this
    /// call. The concrete Rust value must satisfy the selected threading bounds.
    pub fn new<T: __NcBoxConstructor>(value: T) -> Self
    where
        I: __NcSupportedBy<T>,
    {
        value.__nc_construct_box()
    }

    /// Allocates an exclusive implementation or returns `NC_E_OUT_OF_MEMORY`.
    /// Allocation refusal drops the value without publishing an owner.
    pub fn try_new<T: __NcBoxConstructor>(value: T) -> Result<Self, NcStatus>
    where
        I: __NcSupportedBy<T>,
    {
        value.__nc_try_construct_box()
    }
}

impl<T: ComInterface + ?Sized> ComBox<T> {
    /// Takes ownership of a raw boxed pair and preserves its supplied table.
    /// [`Self::try_from_raw`] checks the incoming identity and selects the
    /// implementation's vtable for this interface.
    ///
    /// # Safety
    /// **🛑 Passing a null object or vtable to this function is undefined behavior.**
    /// Use [`Self::into_raw`] to transfer an owner. Copying [`Self::as_raw`]
    /// and constructing another owner from that copy can cause a double free.
    ///
    /// The present raw pair transfers one unique initialized owner, with common
    /// boxed storage and exact T identity. The value has no outstanding
    /// borrows, and its implementation stays loaded until its owner is released.
    /// The header supplies [`crate::lifetime::NcObjectTypeInfo`] with the full
    /// owned class table at slot zero.
    /// The supplied table and its method code must stay live for every use of
    /// the returned box and its borrows.
    /// Every advertised interface honors its signed threading declaration, which
    /// covers inherited and queried access and permits destruction on another
    /// thread if the interface allows transfer. The implementation supplies a vtable for every declared base and for `IUnknown`.
    pub unsafe fn from_raw(raw: ComRaw<T>) -> Self {
        Self {
            raw: unsafe { NonNullComRaw::from_present(raw) },
        }
    }

    /// Publishes the sole boxed owner from already present parts.
    ///
    /// # Safety
    /// The non-null pair transfers the sole owner and satisfies the backing,
    /// exact callable table, and signed access obligations of `from_raw`.
    #[doc(hidden)]
    pub unsafe fn __nc_from_non_null_parts(object: NonNull<c_void>, vtable: NonNull<T::VTable>) -> Self {
        Self { raw: NonNullComRaw { object, vtable } }
    }

    /// Checks a raw boxed owner and selects the implementation's vtable for its interface.
    /// Validates the supplied identity independently before selecting the table;
    /// copied equivalent tables are accepted without retaining another reference.
    /// `try_box_from_raw_uses_implementation_table` and `implementation_table_rejection_keeps_boxed_cleanup`
    /// in `proof/ComProof/Wire.lean` describe the success and cleanup decisions.
    ///
    /// # Safety
    /// An incomplete pair transfers no ownership. A complete pair transfers
    /// the sole owner of an initialized boxed allocation. All dependent borrows
    /// must have ended. The original boxed header, implementation metadata and
    /// cleanup code must remain valid through rejection or final release.
    /// The allocation's [`crate::lifetime::NcObjectTypeInfo`] supplies the full
    /// owned class table at slot zero.
    ///
    /// The supplied vtable prefix and any present identity and digest must be
    /// aligned and readable through this call. The returned owner uses the table
    /// selected from the allocation. That table and its method code stay live
    /// for the owner's lifetime and all its borrows. The implementation supplies
    /// `IUnknown` and all declared bases and honors each advertised interface's
    /// signed threading requirements, including any permitted cross-thread drop.
    pub unsafe fn try_from_raw(raw: ComRaw<T>) -> Result<Self, NcStatus> {
        let raw = NonNullComRaw::new(raw).ok_or(NC_E_POINTER)?;
        // The producer supplies boxed backing. Check the supplied table before
        // table lookup so the implementation’s own vtable cannot mask a bad incoming identity.
        let checked =
            unsafe { raw::validate_present_table(raw.vtable.cast(), &T::INTERFACE_ID) }.and_then(|()| unsafe { try_box_cast::<T>(raw.object.cast()) });
        let table = match checked {
            Ok(table) => table,
            Err(error) => {
                unsafe { NcBoxedLifetimeState::release(raw.object.cast()) };
                return Err(error);
            }
        };
        // SAFETY: both tables implement T. Keep the implementation's table and move the sole owner.
        Ok(Self {
            raw: NonNullComRaw { object: raw.object, vtable: table.cast() },
        })
    }

    /// Transfers the sole owner to the caller, who must take responsibility for releasing it.
    pub fn into_raw(self) -> ComRaw<T> {
        ManuallyDrop::new(self).raw.as_raw()
    }

    /// Identifies the class through the owned allocation's type information.
    /// The selected callable interface does not affect this identity.
    pub fn com_typeid(&self) -> crate::TypeId {
        // SAFETY: this typed owner retains the matching lifetime header and
        // the allocating class's immutable extended table.
        let table = unsafe { self.raw.object.cast::<NcBoxedLifetimeState>().as_ref().type_info().class_table() };
        crate::TypeId { guid: table.type_id }
    }

    /// The present pair of the one live owner, for the typed owner borrow.
    pub(crate) fn non_null_pair(&self) -> NonNullComRaw<T> {
        self.raw
    }

    /// Borrows the raw C record without transferring or duplicating ownership.
    pub fn as_raw(&self) -> ComRaw<T> {
        self.raw.as_raw()
    }

    /// Provides shared target access while this owner keeps the value live.
    pub fn as_com_ref(&self) -> ComRef<'_, T> {
        // SAFETY: this owner keeps the initialized value alive throughout the borrow.
        unsafe { ComRef::from_present_borrowed(self.raw) }
    }

    /// Provides exclusive target access while this owner keeps the value live.
    pub fn as_com_mut(&mut self) -> ComMut<'_, T> {
        // SAFETY: The exclusive owner reborrow grants unique access to the live target.
        unsafe { ComMut::from_present_borrowed(self.raw) }
    }

    /// Selects an interface by moving, rather than duplicating, the sole owner.
    /// Failure returns the unchanged owner. Interface selection is not authority
    /// to destroy an object that the caller may still need (including an ancestor
    /// of an active receiver); the caller decides whether to retry or drop it.
    /// Selecting the same exact interface reuses this owner's validated table.
    /// The target can retain or discard this owner's threading permissions.
    pub fn query<U>(self) -> Result<ComBox<U>, (NcStatus, Self)>
    where
        U: ComInterface + __NcSupportedBy<T>,
    {
        // This owner already proves its exact interface contract. Resolve the
        // identity comparison during compilation: relying on LTO to fold ordinary
        // PartialEq kept per-type comparisons in size-optimized implementation code.
        // A different revision must still take checked discovery, even for the
        // same IID. Both identities come from static unsafe ComInterface proofs.
        let identical = const { T::INTERFACE_ID.const_eq(U::INTERFACE_ID) };
        let table = match identical {
            true => self.raw.vtable.cast(),
            false => match unsafe { try_box_cast::<U>(self.raw.object.cast()) } {
                Ok(table) => table,
                Err(status) => return Err((status, self)),
            },
        };
        let object = ManuallyDrop::new(self).raw.object;
        // SAFETY: exact identity or checked lookup establishes U. The unchanged
        // allocation transfers its sole owner. The source satisfies the target's
        // threading requirements, and no retention or borrowing is added.
        Ok(ComBox {
            raw: NonNullComRaw { object, vtable: table.cast() },
        })
    }

    /// Moves the sole owner to an exact declared base or `IUnknown`.
    ///
    /// The result type selects the base. A build checks its exact ancestry when
    /// it instantiates this call. A valid boxed implementation always supplies the
    /// corresponding table. The resulting owner carries the base's threading
    /// permissions. Use [`Self::query`] when the interface is discovered at run time.
    pub fn upcast<U>(self) -> ComBox<U>
    where
        T: ComRustInterface,
        U: ComInterface + __NcSupportedBy<T>,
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
        self.query().expect("boxed implementation must supply its exact base table")
    }

    /// Provides shared target access through another exact interface.
    ///
    /// The owner borrow bounds the view's lifetime. The selected interface cannot
    /// require additional worker permissions. Lookup checks its exact identity.
    pub fn query_ref<U>(&self) -> Result<ComRef<'_, U>, NcStatus>
    where
        U: ComInterface + __NcSupportedBy<T>,
    {
        let object = self.raw.object;
        // SAFETY: this owner retains common exclusive storage and immutable class
        // tables. Lookup checks U's exact identity without changing ownership.
        let vtable = unsafe { try_box_cast::<U>(object.cast()) }?;
        // SAFETY: lookup certifies the table, and borrowing self retains the
        // matching storage and initialized value for the returned Rust lifetime.
        Ok(unsafe { ComRef::from_present_borrowed(NonNullComRaw { object, vtable: vtable.cast() }) })
    }

    /// Provides exclusive target access through another exact interface whose
    /// worker permissions are supported by this owner.
    pub fn query_mut<U>(&mut self) -> Result<ComMut<'_, U>, NcStatus>
    where
        U: ComInterface + __NcSupportedBy<T>,
    {
        let object = self.raw.object;
        // SAFETY: the exclusive owner borrow retains boxed storage and authorizes
        // mutable access. Lookup selects U's exact table without transferring it.
        let vtable = unsafe { try_box_cast::<U>(object.cast()) }?;
        Ok(unsafe { ComMut::from_present_borrowed(NonNullComRaw { object, vtable: vtable.cast() }) })
    }
}

impl<T: ComInterface + ?Sized> Drop for ComBox<T> {
    fn drop(&mut self) {
        // SAFETY: Drop consumes the sole owner after its borrows have ended.
        unsafe { NcBoxedLifetimeState::release(self.raw.object.cast()) };
    }
}

// SAFETY: The producer's transfer capability covers both use and destruction.
unsafe impl<T: ComInterface + ?Sized> Send for ComBox<T> where T: Send {}
// SAFETY: Sharing the owner by reference permits only shared target access.
unsafe impl<T: ComInterface + ?Sized> Sync for ComBox<T> where T: Sync {}

impl<T: ComRustInterface> Deref for ComBox<T> {
    type Target = T::Wrapper;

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
