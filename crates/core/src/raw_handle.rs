//! Explicit C representation of an object and one selected interface table.
//!
//! A raw pair carries no Rust ownership or lifetime. Admission checks its two
//! pointer words before touching either target. The declaring slot supplies
//! ownership or borrow authority. A checked typed slot also verifies the table's
//! interface identity. Rust handles carry the admitted non-null pointers.

use core::ffi::c_void;
use crate::ComInterface;

/// Two-word C ABI record for an object address and an interface dispatch table.
///
/// The canonical absent value has both fields null. A half-null pair is
/// malformed. A present value has both fields non-null. The producer of a
/// present pair supplies the matching live object and readable table for the
/// declaring slot. Presence alone establishes neither validity nor authority.
/// Copying the record acquires no strong credit. Public fields support foreign
/// adapters. Dereferencing either pointer requires the slot's safety contract.
#[repr(C)]
pub struct ComRaw<T: ComInterface + ?Sized> {
    /// Original object address, passed unchanged to every method. A borrowed
    /// slot can carry caller-owned storage, including a stack address.
    pub object: *mut c_void,
    /// Immutable table for the selected contract and concrete implementation.
    pub vtable: *const T::VTable,
}

impl<T: ComInterface + ?Sized> Copy for ComRaw<T> {}
impl<T: ComInterface + ?Sized> Clone for ComRaw<T> {
    /// Copies the ABI record without acquiring another reference.
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: ComInterface + ?Sized> ComRaw<T> {
    /// Constructs the canonical absent pair used by optional inputs and failed outputs.
    pub const fn null() -> Self {
        Self {
            object: core::ptr::null_mut(),
            vtable: core::ptr::null(),
        }
    }
    /// Reports canonical absence; a half-null malformed pair returns false.
    pub const fn is_null(self) -> bool {
        self.object.is_null() && self.vtable.is_null()
    }
    /// Checks only presence of both pointers, without proving memory or interface validity.
    pub const fn is_present(self) -> bool {
        !self.object.is_null() && !self.vtable.is_null()
    }
    /// Reinterprets the raw table type without validation, ownership, or dispatch.
    ///
    /// Like a raw-pointer cast, this does not prove the destination contract.
    /// Safe wrappers must validate identity or receive that proof from an unsafe caller.
    /// Generated inherited method views additionally rely on physical table prefixes.
    pub const fn cast<U: ComInterface + ?Sized>(self) -> ComRaw<U> {
        ComRaw {
            object: self.object,
            vtable: self.vtable.cast(),
        }
    }
}
impl<T: ComInterface + ?Sized> Default for ComRaw<T> {
    /// Defaults to absence, never to an owned object.
    fn default() -> Self {
        Self::null()
    }
}
impl<T: ComInterface + ?Sized> core::fmt::Debug for ComRaw<T> {
    /// Prints addresses without reading foreign storage.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("ComRaw").field("object", &self.object).field("vtable", &self.vtable).finish()
    }
}
impl<T: ComInterface + ?Sized> PartialEq for ComRaw<T> {
    /// Compares the selected view, not merely the allocation's identity.
    fn eq(&self, other: &Self) -> bool {
        self.object == other.object && self.vtable == other.vtable
    }
}
impl<T: ComInterface + ?Sized> Eq for ComRaw<T> {}

/// C transfer of one strong owner, independently of its selected method table.
///
/// Both pointers null denote absence. A partial record transfers no owner.
/// A complete record transfers exactly one credit on a common shared header at
/// the original object address. The declared slot and producer supply this authority.
///
/// ```compile_fail
/// use neocogi_com::{IUnknown, NcRawSharedOwner};
/// fn copyable<T: Copy>() {}
/// copyable::<NcRawSharedOwner<IUnknown>>();
/// ```
///
/// Dispatch loans do not carry a transferred owner:
/// ```compile_fail
/// use neocogi_com::{ComRef, IUnknown, NcRawSharedOwner};
/// fn owner(loan: ComRef<'_, IUnknown>) -> NcRawSharedOwner<IUnknown> { loan.as_raw() }
/// ```
/// ```compile_fail
/// use neocogi_com::{ComMut, IUnknown, NcRawSharedOwner};
/// fn owner(loan: ComMut<'_, IUnknown>) -> NcRawSharedOwner<IUnknown> { loan.as_raw() }
/// ```
#[repr(C)]
pub struct NcRawSharedOwner<T: ComInterface + ?Sized> {
    /// Selected interface at the canonical allocation address.
    pub view: ComRaw<T>,
}

impl<T: ComInterface + ?Sized> NcRawSharedOwner<T> {
    /// Returns a record carrying no owner.
    pub const fn null() -> Self {
        Self { view: ComRaw::null() }
    }

    /// Checks only the complete optional absence shape.
    pub const fn is_null(&self) -> bool {
        self.view.is_null()
    }

    /// Moves the transfer while reinterpreting its selected table type.
    pub const fn cast<U: ComInterface + ?Sized>(self) -> NcRawSharedOwner<U> {
        NcRawSharedOwner { view: self.view.cast() }
    }

    /// Lends this record's existing ownership authority as raw wire data.
    pub const fn as_lender(&self) -> NcRawSharedLender<T> {
        NcRawSharedLender { view: self.view }
    }
}

impl<T: ComInterface + ?Sized> Default for NcRawSharedOwner<T> {
    fn default() -> Self {
        Self::null()
    }
}

impl<T: ComInterface + ?Sized> core::fmt::Debug for NcRawSharedOwner<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("NcRawSharedOwner").field("view", &self.view).finish()
    }
}

/// Borrowed C wire of a shared owner that permits independent retention.
///
/// Copying the record acquires nothing. The producer retains the original
/// owner throughout the enclosing borrow and supplies its common shared backing.
///
/// Dispatch loans do not grant retention:
/// ```compile_fail
/// use neocogi_com::{ComRef, IUnknown, NcRawSharedLender};
/// fn lender(loan: ComRef<'_, IUnknown>) -> NcRawSharedLender<IUnknown> { loan.as_raw() }
/// ```
/// ```compile_fail
/// use neocogi_com::{ComMut, IUnknown, NcRawSharedLender};
/// fn lender(loan: ComMut<'_, IUnknown>) -> NcRawSharedLender<IUnknown> { loan.as_raw() }
/// ```
#[repr(C)]
pub struct NcRawSharedLender<T: ComInterface + ?Sized> {
    /// Selected method view of the live lender.
    pub view: ComRaw<T>,
}

impl<T: ComInterface + ?Sized> Copy for NcRawSharedLender<T> {}
impl<T: ComInterface + ?Sized> Clone for NcRawSharedLender<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: ComInterface + ?Sized> NcRawSharedLender<T> {
    /// Returns a wire that grants no access or ownership authority.
    pub const fn null() -> Self {
        Self { view: ComRaw::null() }
    }

    /// Reinterprets the lender's table type without changing its authority.
    pub const fn cast<U: ComInterface + ?Sized>(self) -> NcRawSharedLender<U> {
        NcRawSharedLender { view: self.view.cast() }
    }
}
