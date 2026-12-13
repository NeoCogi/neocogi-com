//! Assembly of host runtime operations and shared C callback utilities.
//!
//! The host provides one immutable service graph to application and implementation code.
//! Operation callbacks remain private function pointers and reach this host's
//! singleton. Helpers validate borrowed paths, implement count/fill copies and
//! route failures through the same host's debug registry.

use core::{mem, slice, str};
use std::path::Path;

use crate::debug;
use neocogi_com::{
    NC_COM_ABI_MAGIC, NC_COM_ABI_VERSION, NC_DEBUG_SEVERITY_ERROR, NC_E_INSUFFICIENT_BUFFER, NC_E_INVALID_ARG, NC_E_OUT_OF_RANGE, NC_E_POINTER, NC_OK,
    NcDebugApi, NcDebugMessage, NcPluginApi, NcStatus, NcUtf8View,
};

#[cfg(test)]
mod host_tests;
mod inspection;
mod persistence;
mod runtime;
use persistence::PERSISTENCE_API;

use inspection::{inspect_plugin_library_utf8, plugin_count, plugin_info, plugin_infos};
use runtime::{bind_factory_plugin, load_plugin_libraries_utf8, load_plugin_library_utf8, register_plugin_descriptor};

/// Immutable runtime-operation table supplied by the host API description.
pub(super) static RUNTIME_API: NcPluginApi = NcPluginApi {
    size: mem::size_of::<NcPluginApi>(),

    register_plugin_descriptor,
    load_plugin_library_utf8,
    bind_factory_plugin,
    plugin_info,
    plugin_count,
    plugin_infos,
    inspect_plugin_library_utf8,
    load_plugin_libraries_utf8,
};

/// Immutable debug-messenger table supplied by the host API description.
pub(super) static DEBUG_API: NcDebugApi = NcDebugApi {
    size: mem::size_of::<NcDebugApi>(),
    create_messenger: debug::create_messenger,
    destroy_messenger: debug::destroy_messenger,
};

/// Canonical immutable access description of this implementation's services.
/// No owned container or registry address crosses the ABI: callbacks execute in
/// the host and reach its private singleton. All backing survives main's return.
pub(crate) static HOST_API: neocogi_com::NcHostApi = neocogi_com::NcHostApi {
    size: mem::size_of::<neocogi_com::NcHostApi>(),
    abi_magic: NC_COM_ABI_MAGIC,
    abi_version: NC_COM_ABI_VERSION,
    runtime: &RUNTIME_API,
    debug: &DEBUG_API,
    persistence: &PERSISTENCE_API,
};

/// Validates a borrowed ABI UTF-8 path and returns a call-scoped `Path` view.
unsafe fn path_from_utf8<'a>(path: *const u8, path_len: usize) -> Result<&'a Path, NcStatus> {
    // This creates a call-scoped borrowed path view; dynamic loading consumes it
    // synchronously and copies the path into the registered plugin origin.
    if path_len == 0 {
        return Err(NC_E_INVALID_ARG);
    }
    if path.is_null() {
        return Err(NC_E_POINTER);
    }
    if path_len > isize::MAX as usize {
        return Err(NC_E_OUT_OF_RANGE);
    }
    // SAFETY: The caller guarantees `path` is readable for `path_len` bytes.
    let bytes = unsafe { slice::from_raw_parts(path, path_len) };
    if bytes.contains(&0) {
        return Err(NC_E_INVALID_ARG);
    }
    let path = str::from_utf8(bytes).map_err(|_| NC_E_INVALID_ARG)?;
    Ok(Path::new(path))
}

/// Fills from an exact-size record projection without a parallel ID collection.
///
/// # Safety
///
/// The iterator must report its actual length (internal callers use slice
/// projections). Nonnull outputs must provide writable, nonoverlapping storage
/// for `capacity` elements and one length respectively.
unsafe fn copy_to_out<T: Copy>(items: impl ExactSizeIterator<Item = T>, out: *mut T, capacity: usize, out_len: *mut usize) -> NcStatus {
    // Always publish the current required length first. In particular, callers
    // may pass a null/undersized data pointer to learn that length without any
    // partial output being written.
    if out_len.is_null() {
        return NC_E_POINTER;
    }
    // SAFETY: `out_len` is valid for one write by the caller's contract.
    unsafe { *out_len = items.len() };
    if items.len() > capacity {
        return NC_E_INSUFFICIENT_BUFFER;
    }
    if items.len() == 0 {
        return NC_OK;
    }
    if out.is_null() {
        return NC_E_POINTER;
    }
    for (index, item) in items.enumerate() {
        // SAFETY: ExactSizeIterator is provided only by internal slice/record
        // projections; its checked length bounds every caller-owned slot.
        unsafe { out.add(index).write(item) };
    }
    NC_OK
}

/// Delivers one synchronous error message through the global debug registry.
pub(crate) fn emit_error(value_type: u32, status: NcStatus, text: &str) {
    emit_error_with_identity(value_type, status, text, None);
}

/// The catalog supplies these identities only for already admitted plugins.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DebugIdentity {
    pub(crate) plugin: neocogi_com::NcGuid,
    pub(crate) interface: neocogi_com::NcInterfaceId,
}

/// Reports known identities without consulting the catalog during a callback.
pub(crate) fn emit_error_with_identity(value_type: u32, status: NcStatus, text: &str, identity: Option<DebugIdentity>) {
    // Debug dispatch is synchronous, so this borrowed text remains valid for
    // every callback and need not be copied into runtime-owned storage.
    let mut message = NcDebugMessage::new(status, NcUtf8View { data: text.as_ptr(), len: text.len() });
    if let Some(identity) = identity {
        message.plugin_id = identity.plugin;
        message.interface_id = identity.interface;
    }
    crate::state::RuntimeState::global().debug().emit(NC_DEBUG_SEVERITY_ERROR, value_type, &message);
}

#[cfg(test)]
mod tests {
    use core::ptr;
    use super::*;
    use core::ffi::c_void;
    use core::sync::atomic::{AtomicI32, Ordering};
    use neocogi_com::{
        NC_DEBUG_SEVERITY_ERROR, NC_DEBUG_TYPE_VALIDATION, NC_E_NOT_FOUND, NcDebugMessengerCreateInfo, NcFactoryInfo, NcGuid, NcInterfaceId,
        NcPluginDescriptor, NcPluginInfo, NcPluginRegistration,
    };

    unsafe extern "C" fn accept_inspected_descriptor(_plugin: *const NcPluginDescriptor, _user_data: *mut c_void) -> NcStatus {
        NC_OK
    }

    unsafe extern "C" fn record_debug_status(_severity: u32, _value_type: u32, message: *const NcDebugMessage, user_data: *mut c_void) {
        if message.is_null() || user_data.is_null() {
            return;
        }
        // SAFETY: The test installs pointers to live values for the messenger
        // lifetime, and the runtime guarantees the message for this callback.
        let status = unsafe { (*message).status.code() };
        // SAFETY: `user_data` points to the test's live `AtomicI32`.
        unsafe { &*user_data.cast::<AtomicI32>() }.store(status, Ordering::SeqCst);
    }

    /// The host advertises the same ABI as plugin descriptors.
    #[test]
    fn host_advertises_the_native_abi() {
        assert_eq!(crate::initialize_process().abi_version, NC_COM_ABI_VERSION);
        assert_eq!(crate::initialize_process().abi_magic, NC_COM_ABI_MAGIC);
    }

    #[test]
    fn host_supplies_complete_static_tables() {
        let runtime = unsafe { &*crate::initialize_process().runtime };
        let debug = unsafe { &*crate::initialize_process().debug };
        let persistence = unsafe { &*crate::initialize_process().persistence };

        assert_eq!(persistence.size, mem::size_of::<neocogi_com::NcPersistenceApi>());
        assert_eq!(runtime.size, mem::size_of::<NcPluginApi>());
        assert_eq!(debug.size, mem::size_of::<NcDebugApi>());
    }

    #[test]
    fn direct_counts_and_fill_contract_are_separate() {
        let api = unsafe { &*crate::initialize_process().runtime };
        let count = unsafe { (api.plugin_count)() };
        let mut out_len = usize::MAX;
        let mut values = Vec::<neocogi_com::NcPluginInfo>::with_capacity(count);
        let status = unsafe { (api.plugin_infos)(values.as_mut_ptr(), count, &mut out_len) };
        if status == NC_OK {
            assert_eq!(out_len, count);
        } else {
            // Another test can publish a plugin between the count and fill.
            assert_eq!(status, NC_E_INSUFFICIENT_BUFFER);
            assert!(out_len > count);
        }
    }

    #[test]
    fn fill_reports_required_capacity_without_partial_output() {
        let items = [10_u32, 20_u32];
        let mut out = [99_u32];
        let mut out_len = 0;
        let status = unsafe { copy_to_out(items.into_iter(), out.as_mut_ptr(), 1, &mut out_len) };
        assert_eq!(status, NC_E_INSUFFICIENT_BUFFER);
        assert_eq!(out_len, 2);
        assert_eq!(out, [99]);
    }

    /// Empty enumerations allow a null buffer; nonempty successful fills require
    /// storage. Invalid length pointers cannot change any output slots.
    #[test]
    fn fill_observes_pointer_and_empty_output_boundaries() {
        let mut len = usize::MAX;
        assert_eq!(unsafe { copy_to_out(core::iter::empty::<u32>(), ptr::null_mut(), 0, &mut len) }, NC_OK);
        assert_eq!(len, 0);
        assert_eq!(
            unsafe { copy_to_out([10_u32].into_iter(), ptr::null_mut(), 0, &mut len) },
            NC_E_INSUFFICIENT_BUFFER
        );
        assert_eq!(len, 1);
        assert_eq!(unsafe { copy_to_out([10_u32].into_iter(), ptr::null_mut(), 1, &mut len) }, NC_E_POINTER);
        let mut out = [99_u32; 3];
        assert_eq!(
            unsafe { copy_to_out([10_u32, 20].into_iter(), out.as_mut_ptr(), 3, ptr::null_mut()) },
            NC_E_POINTER
        );
        assert_eq!(out, [99; 3]);
        assert_eq!(unsafe { copy_to_out([10_u32, 20].into_iter(), out.as_mut_ptr(), 3, &mut len) }, NC_OK);
        assert_eq!(len, 2);
        assert_eq!(out, [10, 20, 99]);
    }

    #[test]
    fn load_path_validation_is_platform_independent() {
        assert_eq!(unsafe { path_from_utf8(ptr::null(), 0) }, Err(NC_E_INVALID_ARG));
        assert_eq!(unsafe { path_from_utf8(ptr::null(), 1) }, Err(NC_E_POINTER));

        let interior_nul = b"plugin\0suffix";
        assert_eq!(unsafe { path_from_utf8(interior_nul.as_ptr(), interior_nul.len()) }, Err(NC_E_INVALID_ARG));

        let invalid_utf8 = [0xff];
        assert_eq!(unsafe { path_from_utf8(invalid_utf8.as_ptr(), invalid_utf8.len()) }, Err(NC_E_INVALID_ARG));
    }

    #[test]
    fn load_path_failure_leaves_plugin_output_untouched() {
        let sentinel = NcPluginInfo {
            plugin_id: NcGuid::from_fields(99, 0, 0, [0; 8]),
            qualified_name: NcUtf8View::EMPTY,
            version: NcUtf8View::EMPTY,
            library_path: NcUtf8View::EMPTY,
            factory: NcFactoryInfo { interface: NcInterfaceId::NONE },
            dependencies: ptr::null(),
            dependency_count: 0,
            registration: NcPluginRegistration::new(usize::MAX),
        };
        let mut info = sentinel;
        assert_eq!(unsafe { load_plugin_library_utf8(ptr::null(), 0, &mut info) }, NC_E_INVALID_ARG);
        assert_eq!(info, sentinel);
        assert_eq!(unsafe { load_plugin_library_utf8(ptr::null(), 0, ptr::null_mut()) }, NC_E_POINTER);
        assert_eq!(unsafe { load_plugin_library_utf8(ptr::null(), 1, &mut info) }, NC_E_POINTER);
        assert_eq!(info, sentinel);

        // Validate the entire raw batch before any library can open. The first
        // path is valid UTF-8 and names a missing library that would abort.
        let path = b"./not-a-plugin";
        let views = [NcUtf8View { data: path.as_ptr(), len: path.len() }, NcUtf8View::EMPTY];
        let mut batch = [sentinel; 2];
        assert_eq!(unsafe { load_plugin_libraries_utf8(ptr::null(), 0, ptr::null_mut()) }, NC_OK);
        assert_eq!(unsafe { load_plugin_libraries_utf8(ptr::null(), 2, batch.as_mut_ptr()) }, NC_E_POINTER);
        assert_eq!(unsafe { load_plugin_libraries_utf8(views.as_ptr(), 2, ptr::null_mut()) }, NC_E_POINTER);
        let unaligned_views = views.as_ptr().cast::<u8>().wrapping_add(1).cast();
        let unaligned_out = batch.as_mut_ptr().cast::<u8>().wrapping_add(1).cast();
        assert_eq!(unsafe { load_plugin_libraries_utf8(unaligned_views, 2, batch.as_mut_ptr()) }, NC_E_INVALID_ARG);
        assert_eq!(unsafe { load_plugin_libraries_utf8(views.as_ptr(), 2, unaligned_out) }, NC_E_INVALID_ARG);
        assert_eq!(
            unsafe { load_plugin_libraries_utf8(views.as_ptr(), usize::MAX, batch.as_mut_ptr()) },
            NC_E_OUT_OF_RANGE
        );
        assert_eq!(unsafe { load_plugin_libraries_utf8(views.as_ptr(), 2, batch.as_mut_ptr()) }, NC_E_INVALID_ARG);
        let overlong = NcUtf8View { data: path.as_ptr(), len: usize::MAX };
        assert_eq!(unsafe { load_plugin_libraries_utf8(&overlong, 1, batch.as_mut_ptr()) }, NC_E_OUT_OF_RANGE);
        assert_eq!(batch, [sentinel; 2]);
    }

    #[test]
    fn descriptor_inspection_validates_callback_and_path() {
        assert_eq!(
            unsafe { (RUNTIME_API.inspect_plugin_library_utf8)(ptr::null(), 0, None, ptr::null_mut()) },
            NC_E_POINTER
        );
        assert_eq!(
            unsafe { (RUNTIME_API.inspect_plugin_library_utf8)(ptr::null(), 0, Some(accept_inspected_descriptor), ptr::null_mut(),) },
            NC_E_INVALID_ARG
        );
    }

    #[test]
    fn debug_messenger_observes_runtime_validation_failure() {
        let observed = AtomicI32::new(0);
        let create_info = NcDebugMessengerCreateInfo {
            size: mem::size_of::<NcDebugMessengerCreateInfo>(),
            severity_mask: NC_DEBUG_SEVERITY_ERROR,
            value_type_mask: NC_DEBUG_TYPE_VALIDATION,
            callback: Some(record_debug_status),
            user_data: ptr::from_ref(&observed).cast_mut().cast(),
        };
        let debug = unsafe { &*crate::initialize_process().debug };
        let mut handle = 0;
        assert_eq!(unsafe { (debug.create_messenger)(&create_info, &mut handle) }, NC_OK);

        let runtime = unsafe { &*crate::initialize_process().runtime };
        let mut out = core::mem::MaybeUninit::<NcPluginInfo>::uninit();
        assert_eq!(unsafe { (runtime.register_plugin_descriptor)(ptr::null(), out.as_mut_ptr()) }, NC_E_POINTER);
        assert_eq!(observed.load(Ordering::SeqCst), NC_E_POINTER.code());

        unsafe { (debug.destroy_messenger)(handle) };
    }

    #[test]
    fn complete_plugin_lookup_validates_pointer_and_unknown_id() {
        assert_eq!(unsafe { plugin_info(NcGuid::nil(), ptr::null_mut()) }, NC_E_POINTER);
        let mut info = core::mem::MaybeUninit::<neocogi_com::NcPluginInfo>::uninit();
        assert_eq!(unsafe { plugin_info(NcGuid::nil(), info.as_mut_ptr()) }, NC_E_NOT_FOUND);
    }
}
