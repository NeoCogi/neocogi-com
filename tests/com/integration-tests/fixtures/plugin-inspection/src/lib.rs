//! Metadata-only native fixture: core types only, with no embedded runtime or registry.
mod descriptors;
use neocogi_com::{NcPluginDescriptor, NcStatus, NC_E_POINTER, NC_OK};

/// Supplies one immutable case selected when this particular native binary is compiled.
///
/// # Safety
/// A nonnull out pointer must be aligned and writable for one descriptor pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nc_get_plugin_descriptor(out: *mut *const NcPluginDescriptor) -> NcStatus {
    // SAFETY: the caller satisfies the exact descriptor getter contract.
    unsafe { write_descriptor(out) }
}

/// Writes this image's case without calling through its exported symbol.
unsafe fn write_descriptor(out: *mut *const NcPluginDescriptor) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    let case = option_env!("NC_COM_INSPECTION_CASE").unwrap_or("0").parse::<usize>().unwrap();
    // SAFETY: the native loader supplies one output slot. The selected case and
    // every referenced field are immutable and owned by this pinned mapping.
    unsafe { *out = &descriptors::CASES[case] };
    NC_OK
}

/// Publishes a selected constructor table result from an independently loaded image.
///
/// # Safety
/// The host passes one writable table pointer slot.
#[cfg(feature = "constructors")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nc_get_persistence_constructors(out: *mut *const neocogi_com::persistence::NcPersistenceConstructors) -> NcStatus {
    use core::{mem, ptr, sync::atomic::{AtomicBool, Ordering}};
    use neocogi_com::{NC_E_CLOSED, NcGuid, guid_from_qualified_name, persistence::NcPersistenceConstructors};

    static CALLED: AtomicBool = AtomicBool::new(false);
    static VALID: NcPersistenceConstructors = NcPersistenceConstructors {
        size: mem::size_of::<NcPersistenceConstructors>(),
        plugin_id: guid_from_qualified_name("nc.tests.inspection.fixture"),
        arcs: ptr::null(),
        arc_count: 0,
        boxes: ptr::null(),
        box_count: 0,
    };
    static MISMATCH: NcPersistenceConstructors = NcPersistenceConstructors { plugin_id: NcGuid::nil(), ..VALID };
    static SHORT: NcPersistenceConstructors = NcPersistenceConstructors { size: mem::size_of::<usize>(), ..VALID };

    if CALLED.swap(true, Ordering::Relaxed) {
        return NC_E_CLOSED;
    }
    let table = match option_env!("NC_COM_INSPECTION_CONSTRUCTORS") {
        Some("mismatch") => &MISMATCH,
        Some("short") => &SHORT,
        _ => &VALID,
    };
    // SAFETY: the host supplies the writable slot and keeps the native image pinned.
    unsafe { out.write(table) };
    NC_OK
}

/// Supplies the descriptor used by the C library with an ordinary import.
///
/// # Safety
/// The caller passes the same output slot as the ordinary descriptor getter.
#[cfg(all(feature = "constructors", target_os = "linux", target_env = "gnu"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nc_origin_descriptor(out: *mut *const NcPluginDescriptor) -> NcStatus {
    // SAFETY: the caller satisfies the exact descriptor getter contract.
    unsafe { write_descriptor(out) }
}
