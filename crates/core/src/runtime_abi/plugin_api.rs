//! Unified plugin operations supplied by the host-owned `neocogi_com_host` runtime.
//! Registration, loading, factory acquisition, lookup, enumeration and unregistered
//! inspection share this table. Diagnostics and persistence have independent
//! lifecycles and tables. Callers admit this immutable size-prefixed table through
//! the host-supplied API description, which supplies the native ABI version.

use core::ffi::c_void;
use crate::{NcFactoryResult, NcPluginDescriptor, NcGuid, NcInterfaceId, NcStatus};
use super::{NcInspectPluginDescriptorCallback, NcPluginInfo, NcPluginRegistration, NcUtf8View};

/// Issuer-bound acquisition of a registered exact root. Each call may return a
/// new owner or fail. Copies retain access to the process-lived context and code.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct NcBoundFactory {
    /// Stable issuer-supplied context, passed back unchanged with every call.
    pub context: *const c_void,
    /// A successful call transfers the original exact root pair and one strong
    /// reference. A negative status leaves the payload inactive. The function is
    /// callable concurrently and reentrantly with the context from this binding.
    pub acquire: unsafe extern "C" fn(context: *const c_void) -> NcFactoryResult,
}

// SAFETY: The issuing host keeps the context and callback live and permits concurrent acquisition.
unsafe impl Send for NcBoundFactory {}
unsafe impl Sync for NcBoundFactory {}

/// Plugin operations supplied by the host.
///
/// The callbacks register, inspect and acquire plugins in the selected host.
/// Diagnostics and persistence use sibling tables in the host API.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NcPluginApi {
    /// Size of this table in bytes.
    pub size: usize,
    /// Validates and atomically registers one plugin and its plugin dependency IDs.
    /// The pointer must meet [`crate::validate_plugin_descriptor`]'s readable
    /// header requirements. For the current ABI, the complete immutable descriptor
    /// graph and bootstrap code must remain live for the process lifetime.
    /// A successful call returns `NC_OK` and writes the complete registered view.
    /// The output must be aligned, writable for one record and must not overlap
    /// the descriptor or reachable storage. Null returns `NC_E_POINTER` before
    /// publication. Unsupported headers, invalid descriptors, missing dependencies
    /// and conflicting identities return validation statuses and leave output untouched.
    pub register_plugin_descriptor: unsafe extern "C" fn(plugin: *const NcPluginDescriptor, out: *mut NcPluginInfo) -> NcStatus,
    /// Loads and registers one trusted factory plugin, writing its registered view.
    /// Reopening the same descriptor reuses its registration and first path;
    /// a distinct descriptor claiming that identity is rejected. The path is
    /// readable for `path_len` nonempty UTF-8 bytes without interior NUL bytes.
    /// The output must be aligned, writable for one record and disjoint from
    /// the path. Null returns `NC_E_POINTER` before loading. The callback writes
    /// the complete view on `NC_OK` and leaves output untouched on failure.
    ///
    /// The library must export `nc_get_plugin_descriptor`. Class-table
    /// descriptor exports are not a loading mechanism. After argument
    /// validation, any native loading, description, dependency, or registration
    /// failure emits diagnostics and aborts the entire application. There is no
    /// recoverable loading mode. Raw argument errors return a status before
    /// loading; application loading wrappers must treat those as fatal too.
    pub load_plugin_library_utf8: unsafe extern "C" fn(path: *const u8, path_len: usize, out: *mut NcPluginInfo) -> NcStatus,
    /// Binds the requested IID and digest to a registration from this host before
    /// invoking implementation code. On success, writes a process-lived binding to
    /// `out`, which must be aligned and writable. Failure leaves output untouched.
    /// The issuer pins the registration and implementation code through registry growth.
    pub bind_factory_plugin: unsafe extern "C" fn(registration: NcPluginRegistration, expected: NcInterfaceId, out: *mut NcBoundFactory) -> NcStatus,
    /// Writes one complete plugin record, without acquiring its factory.
    /// `out` must be writable and aligned for one record. Null returns
    /// `NC_E_POINTER`. With valid storage, a registered GUID returns `NC_OK`
    /// and an unknown GUID returns `NC_E_NOT_FOUND`. Failure leaves storage
    /// untouched. Successful borrowed views and their ordinals remain valid
    /// for the life of the issuing table.
    pub plugin_info: unsafe extern "C" fn(plugin_id: NcGuid, out: *mut NcPluginInfo) -> NcStatus,
    /// Returns a snapshot count of registered plugins, including static ones.
    /// Registration can grow the count before the subsequent fill.
    pub plugin_count: unsafe extern "C" fn() -> usize,
    /// Copies complete plugin records in successful registration order.
    /// `out_len` must be writable for one length; otherwise `NC_E_POINTER`.
    /// The required length is written first. Insufficient capacity returns
    /// `NC_E_INSUFFICIENT_BUFFER` without writing records. Empty fills accept a
    /// null `out`; nonempty fills require aligned storage for `capacity` records.
    /// Outputs must not overlap. One fill holds one catalog read guard, giving
    /// a coherent snapshot; returned views survive the guard and catalog growth.
    pub plugin_infos: unsafe extern "C" fn(out: *mut NcPluginInfo, capacity: usize, out_len: *mut usize) -> NcStatus,
    /// Opens a trusted library without registration or factory acquisition.
    /// `path` is readable for `path_len` nonempty UTF-8 bytes without NUL.
    /// A nonnull callback obeys its synchronous borrow/no-unwind contract;
    /// `user_data` is passed through unchanged and may be null. Null callback
    /// returns `NC_E_POINTER`; path and loader/validation failures return statuses.
    /// Success invokes the callback exactly once without holding a catalog lock,
    /// returning its status unchanged. Once opened, mappings remain pinned even
    /// on subsequent failure. Opening may execute platform loader code.
    pub inspect_plugin_library_utf8:
        unsafe extern "C" fn(path: *const u8, path_len: usize, callback: Option<NcInspectPluginDescriptorCallback>, user_data: *mut c_void) -> NcStatus,
    /// Opens trusted libraries in caller order and atomically publishes their
    /// new registrations in dependency order. Among ready plugins, earliest
    /// input comes first. The issuing catalog can supply existing dependencies.
    ///
    /// Nonempty calls require aligned readable storage for `count` path views
    /// and disjoint writable storage for `count` records. Each path has the
    /// same nonempty UTF-8 requirement as `load_plugin_library_utf8`. A zero
    /// count succeeds without accessing either pointer. Raw argument failures
    /// return a status before any library opens and leave all outputs untouched.
    ///
    /// After argument validation, native loading or catalog failure diagnoses
    /// and aborts. Library initializers and descriptor getters can execute
    /// before any batch registration, and must not start another plugin load.
    /// On success, complete registered views are written in input order, with
    /// repeated descriptors reusing the original registration and provenance.
    pub load_plugin_libraries_utf8: unsafe extern "C" fn(paths: *const NcUtf8View, count: usize, out: *mut NcPluginInfo) -> NcStatus,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[cfg(target_pointer_width = "64")]
    fn unified_runtime_table_has_explicit_c_layout() {
        assert_eq!(core::mem::size_of::<NcPluginApi>(), 72);
        assert_eq!(core::mem::offset_of!(NcPluginApi, plugin_info), 32);
        assert_eq!(core::mem::offset_of!(NcPluginApi, plugin_count), 40);
        assert_eq!(core::mem::offset_of!(NcPluginApi, plugin_infos), 48);
        assert_eq!(core::mem::offset_of!(NcPluginApi, inspect_plugin_library_utf8), 56);
        assert_eq!(core::mem::offset_of!(NcPluginApi, load_plugin_libraries_utf8), 64);
    }
}
