//! Borrowed Rust method views for statically declared COM interface inheritance.
//!
//! An inherited view provides methods through a table that still advertises the
//! derived identity. An owned base projection selects the exact base table
//! through shared QueryInterface or consuming boxed selection.

use crate::{ComInterface, __NcSupportedBy};

/// Associates a COM ABI marker with its generated borrowed Rust method wrapper.
///
/// Ordinary foreign interface adapters need only implement ComInterface. This
/// additional unsafe trait enables Deref-based method lookup without changing
/// the representation or ownership of a COM pointer.
///
/// # Safety
///
/// `Wrapper` must be an unsized `repr(transparent)` wrapper around
/// `ComInterfacePointer<Self>`. Its safe operations use the retained
/// interface/control/table storage and may not manufacture an owning reference
/// or extend the live target borrow. Inherited wrappers preserve the exact
/// base vtable prefix and target access while selecting the base's signed worker
/// permissions. Both hooks provide exactly their input storage and preserve its
/// lifetime and zero-length metadata. The wrapper may only implement Send and
/// Sync when the interface marker supplies the corresponding guarantee.
/// The opaque unsized field prevents safe replacement of the underlying pair,
/// including generic `mem::swap` from the generated type's own module.
/// The ancestry starts with this interface and then lists its exact declared
/// bases, including all transitive bases. Every object's interface table array also includes `IUnknown`.
pub unsafe trait ComRustInterface: ComInterface + Sized {
    /// Generated method wrapper whose lifetime is tied to the borrowed handle.
    type Wrapper: ?Sized;

    /// This interface and its deduplicated, exact declared ancestry.
    #[doc(hidden)]
    const __NC_INTERFACE_CHAIN: &'static [&'static crate::NcInterfaceDescriptor];

    /// Reconstructs the concrete shared method facade from core-owned opaque storage.
    #[doc(hidden)]
    fn __nc_wrapper_ref(pointer: &ComInterfacePointer<Self>) -> &Self::Wrapper;

    /// Reconstructs the concrete mutable facade without exposing replaceable pair storage.
    #[doc(hidden)]
    fn __nc_wrapper_mut(pointer: &mut ComInterfacePointer<Self>) -> &mut Self::Wrapper;
}

/// Certifies a declaring interface as a physical vtable prefix of this marker.
///
/// The IID selects a witness. The associated marker supplies exact Rust type
/// equality, independently of a native interface's nominal UUID. Generated
/// scoped helpers keep the actual live borrow and use only this table prefix.
///
/// # Safety
/// `Base` must be this marker or an ancestor reached solely through first-base
/// edges. Its complete vtable must start at offset zero of this marker's table,
/// with the same object address and compatible receiver access. This proof grants
/// no ownership transfer or separately queried base-interface identity.
#[doc(hidden)]
pub unsafe trait __NcScopedPrefix<const IID: u128>: ComInterface {
    /// Exact declaring marker selected through a checked first-base path.
    type Base: ComInterface;
}

/// Opaque borrowed object/table pointer for generated Rust interface methods.
///
/// This type has no public constructor, Clone, Copy, or ownership conversion.
/// A view is tied to the live target borrow supplied by its owner or borrow source.
/// Its raw pair may address an inherited prefix whose table still identifies
/// the derived interface. A separately owned base interface requires selecting
/// the base's exact table.
/// Its unsized tail always has length zero: the dynamic extent is exactly the
/// pair's two words. References are fat, while all stored handles remain two words.
#[repr(C)]
pub struct ComInterfacePointer<T: ComInterface> {
    /// Object/table pair kept valid by the owner or active borrow.
    pointer: crate::ComRaw<T>,
    /// Makes the entire opaque storage immovable through a safe mutable reference.
    tail: [()],
}

impl<T: ComInterface> ComInterfacePointer<T> {
    /// Provides a zero-tail method wrapper over a handle's non-null object/table pair.
    ///
    /// # Safety
    /// The pair's value, storage and table must remain valid for the borrow, and
    /// it must supply shared target access with T's signed worker permissions.
    pub(crate) unsafe fn borrow_pair(pair: &crate::arc::NonNullComRaw<T>) -> &Self {
        let pointer = core::ptr::slice_from_raw_parts(core::ptr::from_ref(pair).cast::<()>(), 0);
        // SAFETY: NonNullComRaw and ComRaw are repr(C) pairs of matching thin
        // pointer fields. NonNull has the pointer's layout/validity; both source
        // fields are present. The trailing [()] has alignment one and zero
        // extent, so zero metadata provides exactly the source's aligned extent.
        unsafe { &*(pointer as *const Self) }
    }

    /// Provides mutable method lookup without granting mutable access to the pair.
    ///
    /// # Safety
    /// The same obligations as borrow_pair apply. The borrow source must also supply
    /// exclusive target access for the entire facade borrow.
    pub(crate) unsafe fn borrow_pair_mut(pair: &mut crate::arc::NonNullComRaw<T>) -> &mut Self {
        let pointer = core::ptr::slice_from_raw_parts_mut(core::ptr::from_mut(pair).cast::<()>(), 0);
        // SAFETY: the same layout/extent proof as borrow_pair, with an exclusive
        // source reborrow. No safe method can move or mutate the private pair.
        unsafe { &mut *(pointer as *mut Self) }
    }

    /// Provides a physical base prefix while retaining the actual selected pair.
    ///
    /// # Safety
    /// U's complete vtable must be a physical prefix of this table. This does
    /// not certify U's separately queried identity or transfer any ownership.
    #[doc(hidden)]
    pub unsafe fn prefix<U: ComInterface + __NcSupportedBy<T>>(&self) -> &ComInterfacePointer<U> {
        // SAFETY: all opaque facades have the same pair layout and zero tail;
        // only the table's static pointee type changes under the caller's proof.
        unsafe { &*(core::ptr::from_ref(self) as *const ComInterfacePointer<U>) }
    }

    /// Provides mutable base lookup within this facade's exclusive source borrow.
    ///
    /// # Safety
    /// U must satisfy prefix's physical table proof. The source borrow
    /// lifetime and exclusive target access are preserved.
    #[doc(hidden)]
    pub unsafe fn prefix_mut<U: ComInterface + __NcSupportedBy<T>>(&mut self) -> &mut ComInterfacePointer<U> {
        // SAFETY: same zero-tail prefix proof, preserving the exclusive reborrow.
        unsafe { &mut *(core::ptr::from_mut(self) as *mut ComInterfacePointer<U>) }
    }

    /// Returns the raw object/table pair used by generated synchronous calls.
    ///
    /// This does not transfer ownership or certify the prefix as a separately
    /// projected base interface. Raw ABI use remains the caller's unsafe obligation.
    #[doc(hidden)]
    pub fn as_raw(&self) -> crate::ComRaw<T> {
        self.pointer
    }
}

// SAFETY: transferring exclusive access through this wrapper requires T's signed Send.
unsafe impl<T: ComInterface + Send> Send for ComInterfacePointer<T> {}
// SAFETY: shared access requires T's signed Sync and keeps the borrow lifetime.
unsafe impl<T: ComInterface + Sync> Sync for ComInterfacePointer<T> {}
