//! Immutable child lists lent to persistence factories.
//!
//! The build frame owns the children through the call. A factory may keep
//! the independent child owners returned by `get`.

use core::{ffi::c_void, ptr};
use neocogi_com_sdk::{
    ComArc, ComInterface, ComRaw, ComRef, IUnknown, IUnknownVTable, NC_E_OUT_OF_RANGE, NC_E_POINTER, NC_OK, NcStatus,
    persistence::{IObjectChildrenAbi, IObjectChildrenVTable},
};

#[cfg(test)]
mod tests;

/// Call-local view of the build frame's ordered child owners.
pub(super) struct Children<'a> {
    /// The frame keeps these owners live until the factory call returns.
    pub(super) values: &'a [ComArc<IUnknown>],
}

impl Children<'_> {
    /// Provides the same required interface for both empty and nonempty lists.
    pub(super) fn as_com_ref(&self) -> ComRef<'_, IObjectChildrenAbi> {
        let raw = ComRaw {
            object: ptr::from_ref(self).cast_mut().cast(),
            vtable: &CHILDREN_VTABLE,
        };
        // SAFETY: The exact Local table reads this immutable adapter and its
        // slice. Both stay live through the shared borrow of self.
        unsafe { ComRef::from_raw(raw) }
    }
}

/// Immutable method table for the persistence child-list interface.
static CHILDREN_VTABLE: IObjectChildrenVTable = IObjectChildrenVTable {
    unknown: IUnknownVTable {
        interface_id: &<IObjectChildrenAbi as ComInterface>::INTERFACE_ID,
    },
    count,
    get,
};

/// Reports the number of initialized children, including zero for a leaf.
///
/// # Safety
/// Non-null `this` points to a live Children adapter and non-null `out`
/// accepts one u32 write.
unsafe extern "C" fn count(this: *mut c_void, out: *mut u32) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    let Some(this) = core::ptr::NonNull::new(this) else {
        return NC_E_POINTER;
    };
    // SAFETY: the live list borrow grants shared access to the adapter and slice.
    let object = unsafe { this.cast::<Children<'_>>().as_ref() };
    let Ok(count) = u32::try_from(object.values.len()) else {
        return NC_E_OUT_OF_RANGE;
    };
    // SAFETY: the caller supplies a writable output slot.
    unsafe { out.write(count) };
    NC_OK
}

/// Transfers one independently owned child while preserving list ownership.
///
/// # Safety
/// Non-null `this` points to a live Children adapter and non-null `out`
/// accepts one owned interface-pair write.
unsafe extern "C" fn get(this: *mut c_void, index: u32, out: *mut ComArc<IUnknown>) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    let Some(this) = core::ptr::NonNull::new(this) else {
        return NC_E_POINTER;
    };
    // SAFETY: the live list borrow grants shared access to the adapter and slice.
    let object = unsafe { this.cast::<Children<'_>>().as_ref() };
    match object.values.get(index as usize) {
        Some(child) => {
            // SAFETY: Clone acquires a new owner and out transfers it to the caller.
            unsafe { out.write(child.clone()) };
            NC_OK
        }
        None => NC_E_OUT_OF_RANGE,
    }
}
