//! C callbacks for runtime registration, loading, and factory acquisition.
//!
//! These adapters normalize raw-pointer validation, status mapping, and debug
//! emission before delegating to the Rust implementation. They never expose
//! Rust errors, paths, or owned containers across the ABI boundary. Live plugin
//! loading is fail-fatal after detailed diagnostic emission, whereas direct
//! registration and factory acquisition return ordinary statuses.

use neocogi_com::{
    NC_DEBUG_TYPE_RUNTIME, NC_DEBUG_TYPE_VALIDATION, NC_E_INVALID_ARG, NC_E_POINTER, NC_OK, NcPluginDescriptor, NcInterfaceId, NcPluginInfo,
    NcPluginRegistration, NcStatus,
};

use crate::factory_acquisition;
use crate::loader::load_required_plugin_libraries;
use crate::state::RuntimeState;

use super::{emit_error, emit_error_with_identity, path_from_utf8};

/// Validates and atomically publishes one descriptor, returning its registered view.
pub(super) unsafe extern "C" fn register_plugin_descriptor(plugin: *const NcPluginDescriptor, out: *mut NcPluginInfo) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    let runtime = RuntimeState::global();
    // SAFETY: The caller promises a readable ABI header and, for the
    // current ABI, the complete process-lived metadata and code.
    match unsafe { runtime.register_plugin_descriptor(plugin) } {
        Ok(info) => {
            // SAFETY: The caller supplies one valid, disjoint output record.
            unsafe { out.write(info) };
            NC_OK
        }
        Err(status) => {
            emit_error(NC_DEBUG_TYPE_VALIDATION, status, "interface plugin registration failed");
            status
        }
    }
}

/// Performs required plugin loading and aborts after any load/registration failure.
pub(super) unsafe extern "C" fn load_plugin_library_utf8(path: *const u8, path_len: usize, out: *mut NcPluginInfo) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    if !out.is_aligned() {
        return NC_E_INVALID_ARG;
    }
    // SAFETY: The caller supplies readable path bytes and a disjoint output.
    let path = match unsafe { path_from_utf8(path, path_len) } {
        Ok(path) => path,
        Err(status) => return status,
    };
    // SAFETY: The validated path selects trusted code under the caller's contract.
    let info = unsafe { load_required_plugin_libraries(&[path]) }
        .pop()
        .expect("one path yields one registration");
    // SAFETY: The caller supplies one aligned, writable, disjoint output record.
    unsafe { out.write(info) };
    NC_OK
}

/// Checks the signed request once and returns a process-lived binding without
/// running implementation code. Later acquisitions need no registration or catalog lock.
pub(super) unsafe extern "C" fn bind_factory_plugin(
    registration: NcPluginRegistration,
    expected: NcInterfaceId,
    out: *mut neocogi_com::NcBoundFactory,
) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    let binding = {
        let catalog = RuntimeState::global().read_catalog();
        factory_acquisition::resolve_factory(&catalog, registration, expected)
    };
    match binding {
        Ok(binding) => {
            unsafe { out.write(binding) };
            NC_OK
        }
        Err(error) => {
            emit_error_with_identity(NC_DEBUG_TYPE_RUNTIME, error.status, "interface plugin binding failed", error.identity);
            error.status
        }
    }
}
