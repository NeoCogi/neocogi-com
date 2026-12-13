//! Explicit C representation of an object and one selected interface table.
//!
//! A raw pair carries no Rust ownership or lifetime. The declaring slot supplies
//! ownership or borrow authority. Checked conversion from a raw pair tests both
//! pointers and the table's interface identity. A typed slot's producer supplies
//! the exact interface and the ownership or access required by that slot.

use core::ffi::c_void;
use crate::ComInterface;

/// Two-word C ABI record for an object address and an interface dispatch table.
///
/// A present borrow or owner requires both fields non-null. Generated optional
/// slots select a present pair by tag. A present pair supplies the matching
/// live object and readable exact table under the declaring slot's contract.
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
    /// Constructs a raw record with both words null.
    pub const fn null() -> Self {
        Self {
            object: core::ptr::null_mut(),
            vtable: core::ptr::null(),
        }
    }
    /// Reports whether both raw words are null.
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
    /// Defaults to two null words.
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
/// A complete record transfers exactly one credit on a common shared header at
/// the original object address. The declared slot and producer supply this authority.
/// A checked conversion from raw treats an incomplete record as carrying no owner.
/// The raw record's null constructor carries no credit. A generated optional
/// owner result uses its enum tag to determine whether to read a transfer.
///
/// ```compile_fail
/// use neocogi_com::{IUnknown, NcRawSharedOwner};
/// fn copyable<T: Copy>() {}
/// copyable::<NcRawSharedOwner<IUnknown>>();
/// ```
///
/// Dispatch borrows do not carry a transferred owner:
/// ```compile_fail
/// use neocogi_com::{ComRef, IUnknown, NcRawSharedOwner};
/// fn owner(borrow: ComRef<'_, IUnknown>) -> NcRawSharedOwner<IUnknown> { borrow.as_raw() }
/// ```
/// ```compile_fail
/// use neocogi_com::{ComMut, IUnknown, NcRawSharedOwner};
/// fn owner(borrow: ComMut<'_, IUnknown>) -> NcRawSharedOwner<IUnknown> { borrow.as_raw() }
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

    /// Reports whether both raw words are null.
    pub const fn is_null(&self) -> bool {
        self.view.is_null()
    }

    /// Moves the transfer while reinterpreting its selected table type.
    pub const fn cast<U: ComInterface + ?Sized>(self) -> NcRawSharedOwner<U> {
        NcRawSharedOwner { view: self.view.cast() }
    }

    /// Borrows this record for the ABI without transferring or retaining its strong reference.
    /// The source owner must stay live while the returned record is used.
    pub const fn as_raw_shared_borrow(&self) -> NcRawSharedBorrow<T> {
        NcRawSharedBorrow { view: self.view }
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

/// Raw ABI borrow of a shared owner that permits the recipient to retain it.
///
/// Copying the record acquires nothing. The producer retains the original
/// owner throughout the enclosing borrow and supplies its common shared backing.
///
/// Dispatch borrows do not grant retention:
/// ```compile_fail
/// use neocogi_com::{ComRef, IUnknown, NcRawSharedBorrow};
/// fn retainable_borrow(borrow: ComRef<'_, IUnknown>) -> NcRawSharedBorrow<IUnknown> { borrow.as_raw() }
/// ```
/// ```compile_fail
/// use neocogi_com::{ComMut, IUnknown, NcRawSharedBorrow};
/// fn retainable_borrow(borrow: ComMut<'_, IUnknown>) -> NcRawSharedBorrow<IUnknown> { borrow.as_raw() }
/// ```
#[repr(C)]
pub struct NcRawSharedBorrow<T: ComInterface + ?Sized> {
    /// Exact method view kept live by the borrowed shared owner.
    pub view: ComRaw<T>,
}

impl<T: ComInterface + ?Sized> Copy for NcRawSharedBorrow<T> {}
impl<T: ComInterface + ?Sized> Clone for NcRawSharedBorrow<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: ComInterface + ?Sized> NcRawSharedBorrow<T> {
    /// Returns a wire that grants no access or ownership authority.
    pub const fn null() -> Self {
        Self { view: ComRaw::null() }
    }

    /// Reinterprets the borrowed table pointer without validating its interface.
    pub const fn cast<U: ComInterface + ?Sized>(self) -> NcRawSharedBorrow<U> {
        NcRawSharedBorrow { view: self.view.cast() }
    }
}
