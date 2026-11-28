//! Frozen NCAB declarations from the preceding ABI-v4 draft.

use core::ffi::c_void;
use neocogi_com_sdk::{ComRaw, IUnknown, NC_OK, NcGuid, NcInterfaceId, NcPluginDependencyDescriptor, NcStaticUtf8, NcStatus};
#[cfg(test)]
use neocogi_com_sdk::NC_E_ABI_VERSION;
#[cfg(not(test))]
use neocogi_com_sdk::{ComInterface, NC_E_POINTER, guid_from_qualified_name, persistence::IObjectChildrenAbi};

/// The preceding native draft used the same numeric version.
pub const PREVIOUS_MAGIC: u32 = 0x4e43_4142;
pub const PREVIOUS_VERSION: u32 = 4;

type PreviousBootstrap = unsafe extern "C" fn(*const PreviousHost, *mut ComRaw<IUnknown>) -> NcStatus;
type PreviousAcquisition = unsafe extern "C" fn(NcGuid, NcInterfaceId, u32, *mut ComRaw<IUnknown>) -> NcStatus;

#[repr(C)]
struct PreviousPluginApi {
    size: usize,
    register: unsafe extern "C" fn(*const PreviousDescriptor) -> NcStatus,
    load: unsafe extern "C" fn(*const u8, usize, *mut NcGuid) -> NcStatus,
    acquire: PreviousAcquisition,
    // Unused function pointer slots in their original order.
    inspection: [unsafe extern "C" fn(); 4],
}

/// The old host keeps the same header size and pointer positions.
#[repr(C)]
struct PreviousHost {
    size: usize,
    magic: u32,
    version: u32,
    runtime: *const PreviousPluginApi,
    debug: *const c_void,
    persistence: *const c_void,
}

#[repr(C)]
pub struct PreviousDescriptor {
    magic: u32,
    version: u32,
    plugin_id: NcGuid,
    name: NcStaticUtf8,
    release: NcStaticUtf8,
    dependency_count: u32,
    dependencies: *const NcPluginDependencyDescriptor,
    root: NcInterfaceId,
    threading: u32,
    bootstrap: Option<PreviousBootstrap>,
}

// SAFETY: All reachable records and the callback are process-lived and immutable.
unsafe impl Sync for PreviousDescriptor {}

/// Prefix-only portion of the frozen descriptor reader.
/// The caller supplies one readable word, and two when the marker matches.
#[cfg(test)]
pub unsafe fn read_descriptor_prefix(header: *const u32) -> NcStatus {
    if unsafe { header.read() } != PREVIOUS_MAGIC || unsafe { header.add(1).read() } != PREVIOUS_VERSION {
        return NC_E_ABI_VERSION;
    }
    NC_OK
}

/// The old validator admits a prefix before accessing any child table.
/// The caller supplies an aligned readable host prefix.
#[cfg(test)]
pub unsafe fn read_host_prefix(header: *const c_void) -> NcStatus {
    let host = header.cast::<PreviousHost>();
    if unsafe { (&raw const (*host).size).read() } != core::mem::size_of::<PreviousHost>()
        || unsafe { (&raw const (*host).magic).read() } != PREVIOUS_MAGIC
        || unsafe { (&raw const (*host).version).read() } != PREVIOUS_VERSION
    {
        return NC_E_ABI_VERSION;
    }
    NC_OK
}

/// Fails conspicuously if the real old-signature callback is ever invoked.
#[cfg(not(test))]
unsafe extern "C" fn old_bootstrap(_host: *const PreviousHost, _out: *mut ComRaw<IUnknown>) -> NcStatus {
    super::record_marker(b"previous-v4");
    std::process::abort()
}

#[cfg(not(test))]
static DESCRIPTOR: PreviousDescriptor = PreviousDescriptor {
    magic: PREVIOUS_MAGIC,
    version: PREVIOUS_VERSION,
    plugin_id: guid_from_qualified_name("nc.tests.legacy_bootstrap"),
    name: NcStaticUtf8::from_static("nc.tests.legacy_bootstrap"),
    release: NcStaticUtf8::from_static("0.0.0"),
    dependency_count: 0,
    dependencies: core::ptr::null(),
    root: <IObjectChildrenAbi as ComInterface>::INTERFACE_ID,
    threading: 0,
    bootstrap: Some(old_bootstrap),
};

/// Fixed native export writing a pointer to the old descriptor layout.
/// The caller supplies writable pointer storage unless it passes null.
#[cfg(not(test))]
#[unsafe(export_name = "nc_get_plugin_descriptor")]
unsafe extern "C" fn descriptor(out: *mut *const PreviousDescriptor) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    unsafe { out.write(&DESCRIPTOR) };
    NC_OK
}
