//! C callbacks for runtime registration, loading, and factory acquisition.
//!
//! These adapters normalize raw-pointer validation, status mapping, and debug
//! emission before delegating to the Rust implementation. They never expose
//! Rust errors, paths, or owned containers across the ABI boundary. Live plugin
//! loading is fail-fatal after detailed diagnostic emission, whereas direct
//! registration and factory acquisition return ordinary statuses.

use neocogi_com::{
    NC_DEBUG_TYPE_PLUGIN, NC_DEBUG_TYPE_RUNTIME, NC_DEBUG_TYPE_VALIDATION, NC_E_INVALID_ARG, NC_E_LOAD_FAILED, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE,
    NC_E_POINTER, NC_OK, NcPluginDescriptor, NcInterfaceId, NcPluginInfo, NcPluginRegistration, NcStatus, NcUtf8View,
};

use crate::factory_acquisition;
use crate::loader::PluginLoadErrorKind;
use crate::state::RuntimeState;
use std::io::Write;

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
    // SAFETY: The same caller path and output obligations apply to one view.
    unsafe { load_plugin_libraries_utf8(&NcUtf8View { data: path, len: path_len }, 1, out) }
}

/// Checks the complete raw argument set before entering the issuing host's live loader.
pub(super) unsafe extern "C" fn load_plugin_libraries_utf8(paths: *const NcUtf8View, count: usize, out: *mut NcPluginInfo) -> NcStatus {
    if count == 0 {
        return NC_OK;
    }
    if paths.is_null() || out.is_null() {
        return NC_E_POINTER;
    }
    if !paths.is_aligned() || !out.is_aligned() {
        return NC_E_INVALID_ARG;
    }
    if core::alloc::Layout::array::<NcUtf8View>(count).is_err() || core::alloc::Layout::array::<NcPluginInfo>(count).is_err() {
        return NC_E_OUT_OF_RANGE;
    }
    // SAFETY: A nonempty input supplies count aligned views and valid backing.
    let paths = unsafe { core::slice::from_raw_parts(paths, count) };
    let mut validated = Vec::new();
    validated
        .try_reserve_exact(count)
        .unwrap_or_else(|_| fatal_load(NC_E_OUT_OF_MEMORY, "could not reserve plugin paths"));
    for path in paths {
        // SAFETY: Each path view is readable for its declared length.
        match unsafe { path_from_utf8(path.data, path.len) } {
            Ok(path) => validated.push(path),
            Err(status) => return status,
        }
    }
    // SAFETY: Every validated path selects trusted code under the caller's contract.
    let registered = unsafe { RuntimeState::global().load_plugin_libraries(&validated) }.unwrap_or_else(|error| {
        let status = error.status().unwrap_or_else(|| load_error_status(error.kind()));
        fatal_load(status, &error.to_string())
    });
    for (index, info) in registered.into_iter().enumerate() {
        // SAFETY: The host returns count views and out supplies count disjoint slots.
        unsafe { out.add(index).write(info) };
    }
    NC_OK
}

/// Delivers a mandatory-load failure before touching the console or aborting.
fn fatal_load(status: NcStatus, detail: &str) -> ! {
    emit_error(NC_DEBUG_TYPE_PLUGIN, status, detail);
    // The callback may use stderr itself. The catalog and console locks both
    // remain free during callback delivery.
    let _ = writeln!(std::io::stderr().lock(), "fatal neocogi-com-sdk plugin load failure: {detail}");
    std::process::abort()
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
