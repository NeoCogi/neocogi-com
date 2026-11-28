//! C callbacks for runtime registration, loading, and factory acquisition.
//!
//! These adapters normalize raw-pointer validation, status mapping, and debug
//! emission before delegating to the Rust implementation. They never expose
//! Rust errors, paths, or owned containers across the ABI boundary. Live plugin
//! loading is fail-fatal after detailed diagnostic emission, whereas direct
//! registration and factory acquisition return ordinary statuses.

use neocogi_com::{
    NC_DEBUG_TYPE_PLUGIN, NC_DEBUG_TYPE_RUNTIME, NC_DEBUG_TYPE_VALIDATION, NC_E_INVALID_ARG, NC_E_LOAD_FAILED, NC_E_POINTER, NC_OK, NcFactoryResult,
    NcPluginDescriptor, NcInterfaceId, NcPluginInfo, NcPluginRegistration, NcStatus,
};

use crate::factory_acquisition;
use crate::loader::PluginLoadErrorKind;
use crate::state::RuntimeState;
use std::io::Write;

use super::{emit_error, path_from_utf8};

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
    // SAFETY: The caller supplies readable path bytes and a disjoint output.
    let path = match unsafe { path_from_utf8(path, path_len) } {
        Ok(path) => path,
        Err(status) => return status,
    };
    let runtime = RuntimeState::global();

    // SAFETY: Loading executes trusted code selected by the caller.
    match unsafe { runtime.load_plugin_library(path) } {
        Ok(info) => {
            // SAFETY: The caller supplies one valid, disjoint output record.
            unsafe { out.write(info) };
            NC_OK
        }
        Err(error) => {
            let status = error.status().unwrap_or_else(|| load_error_status(error.kind()));
            let detail = error.to_string();
            emit_error(NC_DEBUG_TYPE_PLUGIN, status, &detail);
            // The callback may use stderr itself. Lock only after delivery and
            // preserve mandatory abort even when the console refuses the write.
            let _ = writeln!(std::io::stderr().lock(), "fatal neocogi-com-sdk plugin load failure: {detail}");
            // Required plugin loading is fail-fatal. An opened library has
            // already been pinned by the loader, so aborting here cannot race
            // an unload of code reached by loader hooks or the entrypoint.
            std::process::abort()
        }
    }
}

/// Selects a registered root by ordinal and releases the read guard before bootstrap.
pub(super) unsafe extern "C" fn acquire_factory_plugin(registration: NcPluginRegistration, expected: NcInterfaceId) -> NcFactoryResult {
    let acquisition = {
        let catalog = RuntimeState::global().read_catalog();
        factory_acquisition::resolve_factory(&catalog, registration, expected)
    };
    // SAFETY: Resolution copies a validated process-lived callback. The raw
    // caller provides its expected digest for this call. Provider code can re-enter
    // the host because the catalog guard has been released.
    match acquisition.and_then(|acquire| unsafe { factory_acquisition::acquire_factory(acquire, expected) }) {
        // SAFETY: Completion validated the exact transferred shared pair.
        Ok(owner) => unsafe { NcFactoryResult::__nc_from_validated_raw(owner) },
        Err(status) => {
            emit_error(NC_DEBUG_TYPE_RUNTIME, status, "interface plugin acquisition failed");
            NcFactoryResult::__nc_failure(status)
        }
    }
}

/// Maps detailed internal loader phases to the stable public status categories.
pub(super) fn load_error_status(kind: PluginLoadErrorKind) -> NcStatus {
    // Platform diagnostics remain available through the debug callback. The C
    // status preserves only categories standardized by the runtime ABI.
    match kind {
        PluginLoadErrorKind::OpenLibrary | PluginLoadErrorKind::FindSymbol | PluginLoadErrorKind::Entrypoint | PluginLoadErrorKind::UnsupportedPlatform => {
            NC_E_LOAD_FAILED
        }
        PluginLoadErrorKind::Metadata | PluginLoadErrorKind::Registration => NC_E_INVALID_ARG,
    }
}
