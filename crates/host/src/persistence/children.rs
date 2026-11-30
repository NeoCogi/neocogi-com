//! Immutable, runtime-owned child lists lent to persistence factories.
//!
//! Factories use the list loan for the call and may keep the owned child
//! references returned by `get`. Only COM reference counting changes the list
//! after publication. Final strong release drops the child owners. Weak observers
//! retain the inactive list storage through final weak release.

use core::ffi::c_void;
use neocogi_com_sdk::{
    ComArc, ComInterface, ComObject, IUnknown, IUnknownVTable, NcStatus, NC_E_OUT_OF_RANGE, NC_E_POINTER, NC_OK, __ComSharedInner,
    lifetime::IUNKNOWN_VTABLE,
    persistence::{IObjectChildrenAbi, IObjectChildrenVTable},
};

#[cfg(test)]
mod tests;

/// Immutable payload containing the completed children.
#[repr(transparent)]
struct Children {
    /// Child ownership ends with the final strong list credit.
    values: Vec<ComArc<IUnknown>>,
}

// SAFETY: the catalog exposes only shared reads of this exact storage. The
// list and IUnknown are Local, matching the stored children's permissions.
unsafe impl ComObject for Children {
    const UNKNOWN_VTABLE: &'static IUnknownVTable = &IUNKNOWN_VTABLE;
    const VTABLES: &'static [*const IUnknownVTable] = &[Self::UNKNOWN_VTABLE, (&raw const CHILDREN_VTABLE).cast()];

    unsafe fn borrow_abi_ref<'a>(object: core::ptr::NonNull<c_void>) -> Result<&'a Self, NcStatus> {
        // SAFETY: the matched receiver remains live through the shared loan.
        unsafe { __ComSharedInner::<Self>::borrow_ref(object) }
    }
}

/// Publishes an immutable list, or drops all input owners on allocation refusal.
pub(super) fn create(values: Vec<ComArc<IUnknown>>) -> Result<ComArc<IObjectChildrenAbi>, NcStatus> {
    // Reject a count that the u32 list contract cannot represent before publish.
    u32::try_from(values.len()).map_err(|_| NC_E_OUT_OF_RANGE)?;
    // SAFETY: Children uses this same common storage in every method thunk.
    unsafe { __ComSharedInner::try_into_shared(Children { values }) }
}

/// Immutable method table for the persistence child-list interface.
static CHILDREN_VTABLE: IObjectChildrenVTable = IObjectChildrenVTable {
    unknown: IUnknownVTable {
        interface_id: &<IObjectChildrenAbi as ComInterface>::INTERFACE_ID,
    },
    count,
    get,
};

/// Reports the count checked before the list was published.
///
/// # Safety
/// `this` is a live list; non-null `out` accepts one u32 write.
unsafe extern "C" fn count(this: *mut c_void, out: *mut u32) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    let Some(this) = core::ptr::NonNull::new(this) else {
        return NC_E_POINTER;
    };
    // SAFETY: the live list loan grants shared access to the payload.
    match unsafe { Children::borrow_abi_ref(this) } {
        Ok(object) => {
            // SAFETY: The count fits u32 and the output is writable.
            unsafe { out.write(object.values.len() as u32) };
            NC_OK
        }
        Err(status) => status,
    }
}

/// Transfers one independently owned child while preserving list ownership.
///
/// # Safety
/// `this` is a live list; non-null `out` accepts one interface-pointer write.
unsafe extern "C" fn get(this: *mut c_void, index: u32, out: *mut ComArc<IUnknown>) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    let Some(this) = core::ptr::NonNull::new(this) else {
        return NC_E_POINTER;
    };
    // SAFETY: the live list loan grants shared access to the payload.
    let object = match unsafe { Children::borrow_abi_ref(this) } {
        Ok(object) => object,
        Err(status) => return status,
    };
    match object.values.get(index as usize) {
        Some(child) => {
            // SAFETY: Clone acquires a new owner and out transfers it to the caller.
            unsafe { out.write(child.clone()) };
            NC_OK
        }
        None => NC_E_OUT_OF_RANGE,
    }
}
