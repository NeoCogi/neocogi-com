//! A shared weak-field allocation survives moves while restore binds its target.

use core::{cell::OnceCell, ffi::c_void, marker::PhantomData, ptr::NonNull};
use crate::{
    ComArc, ComInterface, ComObject, ComWeak, IUnknown, IUnknownVTable, NC_E_INVALID_ARG, NcInterfaceId, NcObjectUnknownVTable, NcStatus, SharedBorrow,
    __ComSharedInner, __NcSupportedBy,
};
use super::{IWeakAssignment, IWeakAssignmentAbi, IWeakAssignmentVTable, IWeakAssignmentVtblFor};

/// A weak field that can be initialized once after its shared target exists.
///
/// A provider may move the slot while the reader retains its assignment
/// capability. The weak field becomes available after successful restore.
pub struct WeakSlot<I: ComInterface + __NcSupportedBy<IUnknown> + 'static> {
    owner: ComArc<IWeakAssignmentAbi>,
    marker: PhantomData<I>,
}

/// The private Local assignment allocation shared by the field and the host.
struct WeakSlotValue<I: ComInterface + __NcSupportedBy<IUnknown> + 'static> {
    weak: OnceCell<ComWeak<I>>,
}

// SAFETY: the sole SDK constructor allocates the exact shared layout used by
// these adapters. Its assignment interface and mutable cell are both Local.
unsafe impl<I: ComInterface + __NcSupportedBy<IUnknown> + 'static> ComObject for WeakSlotValue<I> {
    const UNKNOWN_VTABLE: &'static NcObjectUnknownVTable = &assignment_class_table(I::INTERFACE_ID);
    const VTABLES: &'static [*const IUnknownVTable] = &[
        Self::UNKNOWN_VTABLE.as_unknown_ptr(),
        (&IWeakAssignmentVtblFor::<Self>::VTABLE as *const IWeakAssignmentVTable).cast(),
    ];

    unsafe fn borrow_abi_ref<'a>(object: NonNull<c_void>) -> Result<&'a Self, NcStatus> {
        // SAFETY: the assignment table is installed only on this live shared storage.
        Ok(unsafe { __ComSharedInner::<Self>::borrow_ref(object) })
    }
}

/// Derives the private class GUID from the exact interface assigned by this slot.
const fn assignment_class_table(identity: NcInterfaceId) -> NcObjectUnknownVTable {
    let class = NcObjectUnknownVTable::ordinary(concat!(module_path!(), "::WeakSlotValue"));
    let namespace = neocogi_com::guid_from_name(class.type_id, &identity.iid.to_uuid_bytes());
    // SAFETY: a ComInterface's associated identity supplies a readable static digest.
    let signature = unsafe { identity.abi_signature.as_digest() }.expect("signed weak marker");
    NcObjectUnknownVTable {
        type_id: neocogi_com::guid_from_name(namespace, signature),
        ..class
    }
}

impl<I: ComInterface + __NcSupportedBy<IUnknown> + 'static> IWeakAssignment for WeakSlotValue<I> {
    fn assign(&self, target: SharedBorrow<'_, IUnknown>) -> crate::ComResult<(), NcStatus> {
        target
            .try_downgrade::<I>()
            .and_then(|weak| self.weak.set(weak).map_err(|_| NC_E_INVALID_ARG))
            .into()
    }
}

impl<I: ComInterface + __NcSupportedBy<IUnknown> + 'static> WeakSlot<I> {
    /// Creates an empty or initialized field without publishing partial state.
    pub fn try_new(weak: Option<ComWeak<I>>) -> Result<Self, NcStatus> {
        let weak = weak.map_or_else(OnceCell::new, OnceCell::from);
        // SAFETY: the value and generated thunks use this exact local shared backing.
        let owner = unsafe { __ComSharedInner::<WeakSlotValue<I>>::try_into_shared(WeakSlotValue { weak }) }?;
        Ok(Self { owner, marker: PhantomData })
    }

    /// Acquires an additional reference to this field's assignment storage.
    pub fn try_clone(&self) -> Result<Self, NcStatus> {
        Ok(Self {
            owner: self.owner.try_clone()?,
            marker: PhantomData,
        })
    }

    /// Reads the installed weak token, if the field has been initialized.
    pub fn get(&self) -> Option<&ComWeak<I>> {
        self.value().weak.get()
    }

    /// Initializes an ordinary Rust weak field after the caller allocates its target.
    pub fn set_once(&self, weak: ComWeak<I>) -> Result<(), NcStatus> {
        self.value().weak.set(weak).map_err(|_| NC_E_INVALID_ARG)
    }

    /// Returns a borrow of the exact assignment capability to the host.
    pub(super) fn assignment(&self) -> SharedBorrow<'_, IWeakAssignmentAbi> {
        SharedBorrow::from_arc(&self.owner)
    }

    /// Borrows the private value through the non-null allocation held by this slot.
    fn value(&self) -> &WeakSlotValue<I> {
        let object = self.assignment().allocation_key();
        // SAFETY: try_new installs this exact shared storage. Clones retain the
        // same allocation, and borrowing self keeps it live on the Local thread.
        unsafe { __ComSharedInner::<WeakSlotValue<I>>::borrow_ref(object) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{NcBytes, __alloc::boxed::Box};

    #[test]
    fn pending_assignment_survives_move_and_weak_expires_with_the_target() {
        let owner = NcBytes::from_slice(&[1, 2, 3]).query::<IUnknown>().unwrap();
        let slot = WeakSlot::<IUnknown>::try_new(None).unwrap();
        let pending = slot.assignment().try_retain().unwrap();
        let bytes_slot = WeakSlot::<crate::INcBytesAbi>::try_new(None).unwrap();
        assert_ne!(pending.com_typeid(), bytes_slot.owner.com_typeid());
        // SAFETY: this slot's typed owning borrow retains fully formed class metadata.
        let bytes_assignment = bytes_slot.assignment();
        let metadata = unsafe { bytes_assignment.type_info().class_table() };
        assert_eq!(metadata.schema_len, 0);
        let moved = Box::new(slot);
        let alias = moved.try_clone().unwrap();
        assert!(moved.get().is_none());
        pending.assign(SharedBorrow::from_arc(&owner)).into_result().unwrap();
        assert_eq!(pending.assign(SharedBorrow::from_arc(&owner)), crate::ComResult::Err(NC_E_INVALID_ARG));
        drop(pending);
        assert!(core::ptr::eq(moved.value(), alias.value()));
        assert_eq!(moved.get().unwrap().upgrade().unwrap().unwrap().as_raw(), owner.as_raw());
        drop(moved);
        drop(owner);
        assert!(alias.get().unwrap().upgrade().unwrap().is_none());
    }
}
