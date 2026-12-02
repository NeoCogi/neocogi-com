//! Test-only adapters let the independent C fixture exercise the Rust SDK's
//! shared owners and the allocation header of a C-created object.

use core::{alloc::Layout, ptr};

use neocogi_com_sdk::testing;
use neocogi_com_sdk::{
    ComArc, ComValue, ComWeak, IUnknown, IUnknownVTable, NC_E_DROPPED, NC_E_INVALID_ARG, NC_E_OUT_OF_RANGE, NC_E_POINTER, NC_OK, NcInterfaceId,
    NcRawSharedLender, NcRawSharedOwner, NcSharedWeakLender, NcSharedWeakRaw, NcStatus, ValueBudget,
    lifetime::{NcObjectTypeInfo, NcSharedLifetimeState},
};

/// Layout of one complete C implementation allocation.
#[repr(C)]
struct NcSharedLayout {
    /// Number of bytes, including final padding to the allocation alignment.
    size: usize,
    /// Required allocation alignment.
    align: usize,
    /// Byte offset of the C implementation's payload from the allocation address.
    payload_offset: usize,
}

/// Computes the layout for an opaque header followed by a C implementation payload.
///
/// # Safety
/// A nonnull output points to writable, aligned storage for one layout.
#[unsafe(no_mangle)]
unsafe extern "C" fn nc_test_shared_layout(payload_size: usize, payload_align: usize, out: *mut NcSharedLayout) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    unsafe { out.write(NcSharedLayout { size: 0, align: 0, payload_offset: 0 }) };
    if !payload_align.is_power_of_two() {
        return NC_E_INVALID_ARG;
    }
    let Ok(payload) = Layout::from_size_align(payload_size, payload_align) else {
        return NC_E_OUT_OF_RANGE;
    };
    let Ok((layout, payload_offset)) = Layout::new::<NcSharedLifetimeState>().extend(payload) else {
        return NC_E_OUT_OF_RANGE;
    };
    let layout = layout.pad_to_align();
    unsafe {
        out.write(NcSharedLayout {
            size: layout.size(),
            align: layout.align(),
            payload_offset,
        })
    };
    NC_OK
}

/// Initializes one shared owner and its implicit weak credit before publication.
///
/// # Safety
/// If both pointers are nonnull, storage is fresh and aligned with space for
/// the shared header and implementation payload. The metadata and all its contents
/// obey the common shared contract through final deallocation. The implementation
/// initializes its own payload before exposing any handle.
#[unsafe(no_mangle)]
unsafe extern "C" fn nc_test_shared_init(storage: *mut NcSharedLifetimeState, permanent_type_info: *const NcObjectTypeInfo) -> NcStatus {
    if storage.is_null() {
        return NC_E_POINTER;
    }
    let Some(info) = (unsafe { permanent_type_info.as_ref() }) else {
        return NC_E_POINTER;
    };
    unsafe { storage.write(NcSharedLifetimeState::new(info)) };
    NC_OK
}

/// Adds one strong credit and returns the resulting count capped to u32.
///
/// # Safety
/// A complete pair lends genuine shared backing for this operation.
#[unsafe(no_mangle)]
unsafe extern "C" fn nc_test_shared_retain(lender: NcRawSharedLender<IUnknown>) -> u32 {
    unsafe { testing::retain_shared(lender) }
}

/// Consumes one strong credit and returns the remaining count capped to u32.
///
/// # Safety
/// A complete pair transfers exactly one strong credit of its shared backing.
#[unsafe(no_mangle)]
unsafe extern "C" fn nc_test_shared_release(owner: NcRawSharedOwner<IUnknown>) -> u32 {
    unsafe { testing::release_shared(owner) }
}

/// Selects the exact canonical table on the same object without taking a credit.
///
/// # Safety
/// A complete pair lends genuine shared backing. A nonnull request and its
/// digest are readable through the call. A nonnull output is writable, aligned
/// and disjoint from storage read by this operation.
#[unsafe(no_mangle)]
unsafe extern "C" fn nc_test_shared_select(lender: NcRawSharedLender<IUnknown>, requested: *const NcInterfaceId, out: *mut *const IUnknownVTable) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    unsafe { out.write(ptr::null()) };
    let Some(requested) = (unsafe { requested.as_ref() }) else {
        return NC_E_POINTER;
    };
    match unsafe { testing::select_shared(lender, requested) } {
        Ok(view) => {
            unsafe { out.write(view.vtable) };
            NC_OK
        }
        Err(status) => status,
    }
}

/// Creates one weak token at the allocation address while a strong owner lives.
///
/// # Safety
/// A complete pair lends genuine shared backing. A nonnull output is writable,
/// aligned and disjoint from storage read by this operation.
#[unsafe(no_mangle)]
unsafe extern "C" fn nc_test_shared_downgrade(lender: NcRawSharedLender<IUnknown>, out: *mut NcSharedWeakRaw) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    unsafe { out.write(NcSharedWeakRaw::null()) };
    let view = match unsafe { testing::select_shared(lender, &IUnknown::INTERFACE_ID) } {
        Ok(view) => view,
        Err(status) => return status,
    };
    // The C side keeps its original credit. The exact root pair lends a
    // temporary typed owner for downgrade.
    let owner = unsafe { testing::clone_shared_from_raw::<IUnknown>(NcRawSharedLender { view }) };
    unsafe { out.write(owner.downgrade().into_raw()) };
    NC_OK
}

/// Acquires one weak credit, including after the payload has been destroyed.
///
/// # Safety
/// A nonnull source lends genuine shared weak backing. A nonnull output is
/// writable, aligned and disjoint from storage read by this operation.
#[unsafe(no_mangle)]
unsafe extern "C" fn nc_test_weak_clone(source: NcSharedWeakRaw, out: *mut NcSharedWeakRaw) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    unsafe { out.write(NcSharedWeakRaw::null()) };
    match unsafe { decode_weak(&source) } {
        Ok(weak) => {
            unsafe { out.write(weak.into_raw()) };
            NC_OK
        }
        Err(status) => status,
    }
}

/// Consumes one weak credit. An empty token has no effect.
///
/// # Safety
/// A nonnull token transfers exactly one live weak credit.
#[unsafe(no_mangle)]
unsafe extern "C" fn nc_test_weak_release(owner: NcSharedWeakRaw) {
    // C transfers the existing weak credit, including after value destruction.
    if owner.is_present() {
        drop(unsafe { ComWeak::<IUnknown>::from_raw(owner) });
    }
}

/// Acquires one strong owner and selects the exact canonical table.
///
/// # Safety
/// A nonnull source lends genuine shared weak backing. A nonnull request and
/// its digest are readable through the call. A nonnull output is writable,
/// aligned and disjoint from storage read by this operation.
#[unsafe(no_mangle)]
unsafe extern "C" fn nc_test_weak_upgrade(source: NcSharedWeakRaw, requested: *const NcInterfaceId, out: *mut NcRawSharedOwner<IUnknown>) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    unsafe { out.write(NcRawSharedOwner::null()) };
    let Some(requested) = (unsafe { requested.as_ref() }) else {
        return NC_E_POINTER;
    };
    let weak = match unsafe { decode_weak(&source) } {
        Ok(weak) => weak,
        Err(status) => return status,
    };
    let owner = match weak.upgrade() {
        Ok(Some(owner)) => owner,
        Ok(None) => return NC_E_DROPPED,
        Err(status) => return status,
    };
    // A failed exact selection drops the temporary strong owner. Success
    // transfers the same credit with the requested canonical table.
    let view = match unsafe { testing::select_shared(owner.as_raw_lender(), requested) } {
        Ok(view) => view,
        Err(status) => return status,
    };
    let mut owner = owner.into_raw();
    owner.view = view;
    unsafe { out.write(owner) };
    NC_OK
}

/// Borrows the C token through the shared weak wire codec and acquires one credit.
///
/// # Safety
/// A present token keeps genuine shared backing and the implementation's IUnknown vtable
/// live for this call.
unsafe fn decode_weak(source: &NcSharedWeakRaw) -> Result<ComWeak<IUnknown>, NcStatus> {
    let lender = unsafe { testing::weak_lender_from_raw(*source) }?;
    unsafe { ComWeak::<IUnknown>::decode_value(&lender, &mut ValueBudget::default()) }
}
