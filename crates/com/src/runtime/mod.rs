//! Typed Rust API wrappers over the supplied host's immutable C service tables.
//!
//! Runtime access is admitted once under process-lived backing guarantees.
//! Operations use those exact tables; no global lookup, implementation import
//! or fallback discovery can choose another registry. Registrations retain their
//! issuing table, and owned metadata copies can be used independently.

use std::fmt;
use std::io::Write;
use core::mem::MaybeUninit;
use std::path::Path;
use std::vec::Vec;

use crate::{
    NC_E_INSUFFICIENT_BUFFER, NC_E_INVALID_ARG, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE, NC_E_POINTER, NC_OK, NcDebugApi, NcPluginDescriptor, NcPluginApi,
    NcPluginInfo, NcStatus, NcUtf8View, RuntimeHandle, NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS,
};

mod diagnostics;
mod plugin;

pub use diagnostics::{RuntimeDiagnostics, DebugMessenger};
pub use plugin::{BoundRoot, FactoryInfo, PluginInfo, PluginOrigin, RegisteredPlugin};

/// Maximum number of elements copied by one Rust runtime-facade enumeration.
///
/// The Rust allocation is bounded by the maximum size of the host catalog.
pub const NC_COM_RUNTIME_MAX_ENUMERATION_ITEMS: usize = NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS;

/// Maximum number of retries after the initial runtime enumeration fill call.
///
/// Append-only registration may legitimately race an enumeration. After this
/// many strictly growing retries, the facade returns
/// [`NC_E_INSUFFICIENT_BUFFER`] so callers can retry the complete operation
/// later instead of chasing an indefinitely growing registry.
pub const NC_COM_RUNTIME_MAX_ENUMERATION_RETRIES: usize = 8;

/// Maximum UTF-8 byte length copied from one runtime inspection view.
pub const NC_COM_RUNTIME_MAX_INSPECTION_TEXT_BYTES: usize = 1024 * 1024;

impl RuntimeHandle {
    /// Borrows the admitted plugin operations without discovery or callbacks.
    fn runtime_api(&self) -> &'static NcPluginApi {
        self.runtime
    }

    /// Borrows diagnostics from the same admitted host graph.
    fn debug_api(&self) -> &'static NcDebugApi {
        self.debug
    }

    /// Returns callback-based runtime diagnostics operations.
    pub fn debug(&self) -> RuntimeDiagnostics<'_> {
        RuntimeDiagnostics::new(self)
    }

    /// Registers a plugin descriptor and returns access to its root factory.
    ///
    /// Registration publishes the plugin record after validating its metadata,
    /// plugin dependencies, and process identity mapping. Factory compatibility is checked during acquisition.
    /// The runtime borrows the descriptor's dependency tables. The plugin keeps
    /// the descriptor storage alive for the process lifetime. Owned application
    /// inspection results copy their own data. Inspection through
    /// [`Self::plugin_info`] returns a separate record with first registration
    /// provenance.
    /// Repeated registration preserves the first origin and issues the same entry.
    /// Registration makes no bootstrap calls.
    ///
    /// # Errors
    ///
    /// Returns metadata/ABI validation failures, [`crate::NC_E_NOT_FOUND`] for a
    /// missing hard dependency, or [`crate::NC_E_INVALID_ARG`] when a different
    /// descriptor already claims the plugin identity. A new registration at the
    /// catalog limit returns [`crate::NC_E_OUT_OF_RANGE`]. A repeated descriptor
    /// reuses its existing registration, including at capacity.
    ///
    /// # Safety
    ///
    /// `plugin`, its signature/text/dependency storage, and bootstrap code must
    /// remain immutable and loaded for the process lifetime. The outer static
    /// reference alone does not establish the lifetime of reachable raw pointers.
    /// The implementation must honor the root's exact signed threading contract and
    /// the bootstrap callback's shared ownership transfer contract.
    pub unsafe fn register_plugin_descriptor(&self, plugin: &'static NcPluginDescriptor) -> Result<RegisteredPlugin, NcStatus> {
        let api = self.runtime_api();
        let mut out = MaybeUninit::uninit();
        // SAFETY: The caller supplies the descriptor's complete process-lived
        // graph, and the local output is writable and disjoint.
        let status = unsafe { (api.register_plugin_descriptor)(plugin, out.as_mut_ptr()) };
        status_to_result(status)?;
        assert_eq!(status, NC_OK, "host returned an invalid plugin registration status");
        // SAFETY: NC_OK initializes the complete record from the admitted table.
        let info = unsafe { out.assume_init() };
        Ok(RegisteredPlugin::issued(api, info))
    }

    /// Loads a trusted plugin shared library into the selected runtime.
    ///
    /// The path must have a nonempty UTF-8 representation without interior NUL
    /// bytes. This is required plugin loading: any path conversion, loading,
    /// description, dependency, or registration failure prints/emits its
    /// diagnostic and aborts the process. Failure never returns; loading has no
    /// recoverable `try_` alternative.
    /// Plugin loading calls must not be nested: native loader initialization
    /// and the plugin description entrypoint must not directly or indirectly
    /// call this operation while another load is in progress.
    /// The runtime retains at most [`crate::NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS`]
    /// distinct static and dynamic registrations in total. A load that requires a
    /// new slot at capacity is also a fatal loading failure.
    ///
    /// Returns access to the registered plugin without a bootstrap call. Inspect
    /// its identity, release version and provenance through [`Self::plugin_info`].
    /// Repeated loads of the same descriptor reuse its first registration;
    /// conflicting descriptors abort through the mandatory loading policy.
    ///
    /// # Safety
    ///
    /// `path` must identify trusted neocogi-com-sdk factory plugin code. The runtime
    /// requires the standard generated plugin-descriptor export.
    pub unsafe fn load_plugin_library(&self, path: impl AsRef<Path>) -> RegisteredPlugin {
        // Live loading is mandatory for every caller, including interactive tools.
        // Reject local path conversion before entering the same fatal C operation.
        let path = path.as_ref();
        let path = path
            .to_str()
            .unwrap_or_else(|| fatal_plugin_load(format_args!("path is not valid UTF-8: {}", path.display())));
        let api = self.runtime_api();
        let mut out = MaybeUninit::uninit();
        // SAFETY: the UTF-8 path and output slot live through this call; the
        // caller accepted the trusted-library requirement. Native load errors
        // abort in the runtime; raw argument-validation errors return a status.
        let status = unsafe { (api.load_plugin_library_utf8)(path.as_ptr(), path.len(), out.as_mut_ptr()) };
        if status != NC_OK {
            fatal_plugin_load(status);
        }
        // SAFETY: NC_OK initializes the complete record from the admitted table.
        RegisteredPlugin::issued(api, unsafe { out.assume_init() })
    }

    /// Loads trusted plugin libraries and returns one registration per path in input order.
    ///
    /// The host opens the supplied paths in input order, then atomically publishes
    /// new registrations in dependency order. The existing catalog can supply
    /// dependencies, and ties among ready plugins follow first input position.
    /// Repeated descriptors reuse their first registration and provenance.
    ///
    /// Failures diagnose and abort. Native mappings already opened remain pinned,
    /// and a rejected batch adds no catalog records. Native initializers and
    /// descriptor entrypoints run before batch publication. Factory acquisition
    /// can use the completed batch. The host performs no path discovery or
    /// recursive plugin loading.
    ///
    /// # Safety
    ///
    /// Every path must identify trusted neocogi-com-sdk plugin code. Initializers
    /// and descriptor entrypoints must not start another plugin load.
    pub unsafe fn load_plugin_libraries<I, P>(&self, paths: I) -> Vec<RegisteredPlugin>
    where
        I: IntoIterator<Item = P>,
        P: AsRef<Path>,
    {
        let mut inputs = Vec::new();
        for path in paths {
            inputs.try_reserve(1).unwrap_or_else(|_| fatal_plugin_load(NC_E_OUT_OF_MEMORY));
            inputs.push(path);
        }
        let mut views = try_vec_with_capacity(inputs.len()).unwrap_or_else(|status| fatal_plugin_load(status));
        for path in &inputs {
            let path = path.as_ref();
            let text = path
                .to_str()
                .unwrap_or_else(|| fatal_plugin_load(format_args!("path is not valid UTF-8: {}", path.display())));
            views.push(NcUtf8View { data: text.as_ptr(), len: text.len() });
        }
        let mut records = try_vec_with_capacity(views.len()).unwrap_or_else(|status| fatal_plugin_load(status));
        let mut loaded = try_vec_with_capacity(views.len()).unwrap_or_else(|status| fatal_plugin_load(status));
        let api = self.runtime_api();
        // SAFETY: The views, their path backing and disjoint output capacity
        // remain live through the call. The caller selects trusted libraries.
        let status = unsafe { (api.load_plugin_libraries_utf8)(views.as_ptr(), views.len(), records.as_mut_ptr()) };
        if status != NC_OK {
            fatal_plugin_load(status);
        }
        // SAFETY: Success initializes exactly one complete record per input.
        unsafe { records.set_len(views.len()) };
        for info in records {
            loaded.push(RegisteredPlugin::issued(api, info));
        }
        loaded
    }
}

/// Reports an unrecoverable plugin-loading failure and aborts the process.
fn fatal_plugin_load(detail: impl fmt::Display) -> ! {
    let _ = writeln!(std::io::stderr().lock(), "fatal neocogi-com-sdk plugin load failure: {detail}");
    std::process::abort()
}

/// Converts an ABI status to `Result` while preserving its exact error code.
fn status_to_result(status: NcStatus) -> Result<(), NcStatus> {
    // Preserve the exact status value so callers can distinguish pointer,
    // identity, interface, and ABI-version failures.
    if status.is_ok() { Ok(()) } else { Err(status) }
}

/// Reads a count/fill ABI enumeration into an initialized, bounded Rust vector.
///
/// Append-only registry growth is retried only while the required capacity
/// grows strictly and remains within the facade's resource policy.
fn read_plugin_infos(
    count: impl FnOnce() -> usize,
    fill: impl Fn(*mut NcPluginInfo, usize, *mut usize) -> NcStatus,
) -> Result<Vec<NcPluginInfo>, NcStatus> {
    // Registry state is append-only and may grow after `count`. Retry only when
    // the required capacity makes strict progress, and never expose partially
    // initialized vectors.
    let mut capacity = checked_enumeration_capacity(count())?;
    let mut retries = 0;
    loop {
        let mut values = try_vec_with_capacity(capacity)?;
        let mut out_len = 0;
        let status = fill(values.as_mut_ptr(), capacity, &mut out_len);
        if status == NC_E_INSUFFICIENT_BUFFER {
            if retries == NC_COM_RUNTIME_MAX_ENUMERATION_RETRIES {
                return Err(NC_E_INSUFFICIENT_BUFFER);
            }
            // The short fill reports the snapshot size without writing records.
            if out_len <= capacity {
                return Err(NC_E_INSUFFICIENT_BUFFER);
            }
            capacity = checked_enumeration_capacity(out_len)?;
            retries += 1;
            continue;
        }
        status_to_result(status)?;
        if out_len > capacity {
            return Err(NC_E_INSUFFICIENT_BUFFER);
        }
        // SAFETY: The runtime wrote exactly `out_len <= capacity` initialized
        // values on success.
        unsafe { values.set_len(out_len) };
        return Ok(values);
    }
}

/// Rejects an ABI-reported element count above the host allocation policy.
fn checked_enumeration_capacity(capacity: usize) -> Result<usize, NcStatus> {
    if capacity > NC_COM_RUNTIME_MAX_ENUMERATION_ITEMS {
        Err(NC_E_OUT_OF_RANGE)
    } else {
        Ok(capacity)
    }
}

/// Reserves an exact vector capacity and maps allocation failure to ABI status.
fn try_vec_with_capacity<T>(capacity: usize) -> Result<Vec<T>, NcStatus> {
    let mut values = Vec::new();
    values.try_reserve_exact(capacity).map_err(|_| NC_E_OUT_OF_MEMORY)?;
    Ok(values)
}

/// Copies a bounded runtime-owned UTF-8 view into an owned Rust string.
fn read_utf8_view(view: NcUtf8View) -> Result<String, NcStatus> {
    if view.len == 0 {
        return Ok(String::new());
    }
    if view.len > NC_COM_RUNTIME_MAX_INSPECTION_TEXT_BYTES {
        return Err(NC_E_OUT_OF_RANGE);
    }
    if view.data.is_null() {
        return Err(NC_E_POINTER);
    }
    // Copy immediately: the C view is runtime-owned and has no Rust lifetime
    // that could safely escape this helper.
    // SAFETY: Runtime inspection views are readable for their advertised length
    // while the runtime remains loaded.
    let mut bytes = try_vec_with_capacity(view.len)?;
    unsafe {
        core::ptr::copy_nonoverlapping(view.data, bytes.as_mut_ptr(), view.len);
        bytes.set_len(view.len);
    }
    String::from_utf8(bytes).map_err(|_| NC_E_INVALID_ARG)
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::{NC_COM_RUNTIME_MAX_ENUMERATION_ITEMS, NC_COM_RUNTIME_MAX_ENUMERATION_RETRIES, NC_COM_RUNTIME_MAX_INSPECTION_TEXT_BYTES, read_utf8_view, read_plugin_infos};
    use crate::{IUNKNOWN_INTERFACE_ID, NC_E_INSUFFICIENT_BUFFER, NC_E_OUT_OF_RANGE, NC_OK, NcFactoryInfo, NcGuid, NcPluginInfo, NcPluginRegistration, NcStatus, NcUtf8View};

    fn plugin_info(index: usize) -> NcPluginInfo {
        let empty = NcUtf8View { data: core::ptr::null(), len: 0 };
        NcPluginInfo {
            plugin_id: NcGuid::nil(),
            qualified_name: empty,
            version: empty,
            library_path: empty,
            factory: NcFactoryInfo { interface: IUNKNOWN_INTERFACE_ID },
            dependencies: core::ptr::null(),
            dependency_count: 0,
            registration: NcPluginRegistration::new(index),
        }
    }

    #[test]
    fn runtime_facade_resource_policy_values_are_stable() {
        assert_eq!(NC_COM_RUNTIME_MAX_ENUMERATION_ITEMS, crate::NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS);
        assert_eq!(NC_COM_RUNTIME_MAX_ENUMERATION_RETRIES, 8);
        assert_eq!(NC_COM_RUNTIME_MAX_INSPECTION_TEXT_BYTES, 1024 * 1024);
    }

    #[test]
    fn plugin_snapshot_rejects_counts_above_the_host_limit_before_fill() {
        let fill_calls = Cell::new(0);
        let result = read_plugin_infos(
            || NC_COM_RUNTIME_MAX_ENUMERATION_ITEMS + 1,
            |_, _, _| {
                fill_calls.set(fill_calls.get() + 1);
                NC_OK
            },
        );

        assert_eq!(result.unwrap_err(), NC_E_OUT_OF_RANGE);
        assert_eq!(fill_calls.get(), 0);
    }

    #[test]
    fn plugin_snapshot_rejects_insufficient_buffer_without_capacity_progress() {
        let fill_calls = Cell::new(0);
        let result = read_plugin_infos(
            || 2,
            |_, capacity, out_len| {
                fill_calls.set(fill_calls.get() + 1);
                // SAFETY: the helper supplies one writable length slot.
                unsafe { *out_len = capacity };
                NC_E_INSUFFICIENT_BUFFER
            },
        );

        assert_eq!(result.unwrap_err(), NC_E_INSUFFICIENT_BUFFER);
        assert_eq!(fill_calls.get(), 1);
    }

    #[test]
    fn plugin_snapshot_retries_legitimate_registry_growth() {
        let fill_calls = Cell::new(0);
        let result = read_plugin_infos(
            || 1,
            |out, capacity, out_len| {
                let call = fill_calls.get();
                fill_calls.set(call + 1);
                if call == 0 {
                    // SAFETY: the helper supplies one writable length slot.
                    unsafe { *out_len = 2 };
                    return NC_E_INSUFFICIENT_BUFFER;
                }
                assert_eq!(capacity, 2);
                // SAFETY: The retried vector has capacity for these two values,
                // and `out_len` is a writable length slot.
                unsafe {
                    out.write(plugin_info(10));
                    out.add(1).write(plugin_info(20));
                    *out_len = 2;
                }
                NC_OK
            },
        );

        assert_eq!(result.unwrap(), vec![plugin_info(10), plugin_info(20)]);
        assert_eq!(fill_calls.get(), 2);
    }

    #[test]
    fn plugin_snapshot_stops_chasing_a_continuously_growing_registry() {
        let fill_calls = Cell::new(0);
        let result = read_plugin_infos(
            || 1,
            |_, capacity, out_len| {
                fill_calls.set(fill_calls.get() + 1);
                // SAFETY: the helper supplies one writable length slot.
                unsafe { *out_len = capacity + 1 };
                NC_E_INSUFFICIENT_BUFFER
            },
        );

        assert_eq!(result.unwrap_err(), NC_E_INSUFFICIENT_BUFFER);
        assert_eq!(fill_calls.get(), NC_COM_RUNTIME_MAX_ENUMERATION_RETRIES + 1);
    }

    #[test]
    fn read_utf8_view_rejects_oversized_runtime_text_before_reading_it() {
        let view = NcUtf8View {
            data: core::ptr::NonNull::<u8>::dangling().as_ptr().cast_const(),
            len: NC_COM_RUNTIME_MAX_INSPECTION_TEXT_BYTES + 1,
        };

        assert_eq!(read_utf8_view(view).unwrap_err(), NC_E_OUT_OF_RANGE);
    }

    #[test]
    fn plugin_snapshot_propagates_fill_errors() {
        const TEST_ERROR: NcStatus = NcStatus::from_code(-42);
        let result = read_plugin_infos(|| 0, |_, _, _| TEST_ERROR);

        assert_eq!(result.unwrap_err(), TEST_ERROR);
    }

    #[test]
    fn plugin_snapshot_accepts_empty_and_full_catalogs() {
        for expected in [0, NC_COM_RUNTIME_MAX_ENUMERATION_ITEMS] {
            let result = read_plugin_infos(
                || expected,
                |out, capacity, out_len| {
                    assert_eq!(capacity, expected);
                    // SAFETY: the helper provides capacity records and a writable length.
                    unsafe {
                        for index in 0..capacity {
                            out.add(index).write(plugin_info(index));
                        }
                        *out_len = capacity;
                    }
                    NC_OK
                },
            ).unwrap();
            assert_eq!(result.len(), expected);
            assert!(result.iter().enumerate().all(|(index, row)| row.registration.index() == index));
        }
    }

    #[test]
    fn plugin_snapshot_checks_the_length_on_short_and_successful_fills() {
        for (status, expected) in [
            (NC_E_INSUFFICIENT_BUFFER, NC_E_OUT_OF_RANGE),
            (NC_OK, NC_E_INSUFFICIENT_BUFFER),
        ] {
            let result = read_plugin_infos(|| 0, |_, capacity, out_len| {
                assert_eq!(capacity, 0);
                // SAFETY: the helper supplies one writable length slot.
                unsafe { *out_len = NC_COM_RUNTIME_MAX_ENUMERATION_ITEMS + 1 };
                status
            });
            assert_eq!(result.unwrap_err(), expected);
        }
    }
}
