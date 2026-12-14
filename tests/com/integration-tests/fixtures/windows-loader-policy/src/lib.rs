//! Independent Windows implementation with a real ordinary helper DLL import.

use neocogi_com::{
    IUNKNOWN_INTERFACE_ID, NC_COM_ABI_MAGIC, NC_COM_ABI_VERSION, NC_E_CLOSED, NC_E_POINTER, NC_OK, NcFactoryResult, NcPluginDescriptor, NcStaticUtf8,
    NcStatus, guid_from_qualified_name, validate_host_api,
};

unsafe extern "C" {
    /// Imported from the same-basename genuine or alternative helper mapping.
    fn nc_policy_helper_origin() -> i32;
}

/// This test does not construct an object; successful lookup reaches this code.
unsafe extern "C" fn acquire(host: *const neocogi_com::NcHostApi) -> NcFactoryResult {
    // SAFETY: The bootstrap caller provides the documented host prefix.
    let admitted = unsafe { validate_host_api(host) };
    NcFactoryResult::__nc_failure(if admitted.is_err() { admitted } else { NC_E_CLOSED })
}

/// Process-lifetime immutable implementation metadata owned by this mapping.
static DESCRIPTION: NcPluginDescriptor = NcPluginDescriptor {
    abi_magic: NC_COM_ABI_MAGIC,
    abi_version: NC_COM_ABI_VERSION,
    plugin_id: guid_from_qualified_name("nc.tests.windows_policy"),
    qualified_name: NcStaticUtf8::from_static("nc.tests.windows_policy"),
    plugin_version: NcStaticUtf8::from_static("1.0.0"),
    dependency_count: 0,
    dependencies: core::ptr::null(),
    root_factory: IUNKNOWN_INTERFACE_ID,
    acquire: Some(acquire),
};

/// Supplies the real descriptor discovery ABI used by the native loader.
///
/// # Safety
/// `out` must be null or writable for one descriptor pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nc_get_plugin_descriptor(out: *mut *const NcPluginDescriptor) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    // The retained getter calls the imported function, preventing the linker
    // from discarding the dependency. File I/O here is outside DllMain.
    // SAFETY: the native import has the exact C signature declared above.
    let origin = unsafe { nc_policy_helper_origin() };
    let marker = std::env::var_os("NC_COM_POLICY_GETTER").expect("getter marker path");
    std::fs::write(marker, origin.to_string()).expect("write getter marker");
    // SAFETY: The loader provides one output slot; metadata remains mapped.
    unsafe { *out = &DESCRIPTION };
    NC_OK
}
