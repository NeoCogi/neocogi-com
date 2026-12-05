//! Frozen NCAO/4 prefix and three-word shared owner from db4d888.

use core::ffi::c_void;
use neocogi_com_sdk::{NcStatus, NC_OK};
#[cfg(test)]
use neocogi_com_sdk::NC_E_ABI_VERSION;
#[cfg(not(test))]
use neocogi_com_sdk::{NcAbiDigest, NcGuid, NcInterfaceId, NcPluginDependencyDescriptor, NcStaticUtf8, NC_E_POINTER, guid_from_qualified_name};

pub const MAGIC: u32 = 0x4e43_414f;
pub const VERSION: u32 = 4;

#[repr(C)]
struct Host {
    size: usize,
    magic: u32,
    version: u32,
    runtime: *const c_void,
    debug: *const c_void,
    persistence: *const c_void,
}

/// Reads only the old descriptor prefix, in admission order.
#[cfg(test)]
pub unsafe fn read_descriptor_prefix(header: *const u32) -> NcStatus {
    if unsafe { header.read() } != MAGIC || unsafe { header.add(1).read() } != VERSION {
        return NC_E_ABI_VERSION;
    }
    NC_OK
}

/// Reads only the old host prefix, in admission order.
#[cfg(test)]
pub unsafe fn read_host_prefix(header: *const c_void) -> NcStatus {
    let host = header.cast::<Host>();
    if unsafe { (&raw const (*host).size).read() } != core::mem::size_of::<Host>()
        || unsafe { (&raw const (*host).magic).read() } != MAGIC
        || unsafe { (&raw const (*host).version).read() } != VERSION
    {
        return NC_E_ABI_VERSION;
    }
    NC_OK
}

#[cfg(not(test))]
#[repr(C)]
#[derive(Clone, Copy)]
struct View {
    object: *mut c_void,
    vtable: *const c_void,
}

#[cfg(not(test))]
#[repr(C)]
#[derive(Clone, Copy)]
struct Owner {
    view: View,
    ownership: *const c_void,
}

#[cfg(not(test))]
#[repr(C)]
union Payload {
    owner: Owner,
    inactive: [u8; core::mem::size_of::<Owner>()],
}

#[cfg(not(test))]
#[repr(C)]
struct FactoryResult {
    status: NcStatus,
    payload: Payload,
}

#[cfg(not(test))]
const _: () = {
    assert!(core::mem::size_of::<Owner>() == 3 * core::mem::size_of::<usize>());
    assert!(core::mem::size_of::<FactoryResult>() == 4 * core::mem::size_of::<usize>());
};

#[cfg(not(test))]
#[repr(C)]
struct Descriptor {
    magic: u32,
    version: u32,
    plugin_id: NcGuid,
    name: NcStaticUtf8,
    release: NcStaticUtf8,
    dependency_count: u32,
    dependencies: *const NcPluginDependencyDescriptor,
    root: NcInterfaceId,
    acquire: Option<unsafe extern "C" fn(*const Host) -> FactoryResult>,
}

// SAFETY: All reachable records are immutable and static.
#[cfg(not(test))]
unsafe impl Sync for Descriptor {}

/// The current loader must reject the descriptor before calling this old signature.
#[cfg(not(test))]
unsafe extern "C" fn trap(_host: *const Host) -> FactoryResult {
    super::record_marker(b"preceding-v4");
    std::process::abort()
}

#[cfg(not(test))]
static DESCRIPTOR: Descriptor = Descriptor {
    magic: MAGIC,
    version: VERSION,
    plugin_id: guid_from_qualified_name("nc.tests.legacy_bootstrap"),
    name: NcStaticUtf8::from_static("nc.tests.legacy_bootstrap"),
    release: NcStaticUtf8::from_static("0.0.0"),
    dependency_count: 0,
    dependencies: core::ptr::null(),
    root: NcInterfaceId::new(
        NcGuid::from_fields(2422821477, 38314, 22971, [152, 38, 218, 182, 237, 193, 229, 147]),
        NcAbiDigest::from_static(b"9&\xC2\x9C\xC1\xB9\xFC\xE5$\x8CV\x9F\xB3Q\xF4\xCC\x9D\x01>_\xDD\xE4\x01\xF7(G\xC1\xDF\r>\x87\xFB"),
    ),
    acquire: Some(trap),
};

/// The fixed getter provides the old descriptor.
#[cfg(not(test))]
#[unsafe(export_name = "nc_get_plugin_descriptor")]
unsafe extern "C" fn descriptor(out: *mut *const Descriptor) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    // SAFETY: The fixed getter grants distinct writable pointer storage.
    unsafe { out.write(&DESCRIPTOR) };
    NC_OK
}
