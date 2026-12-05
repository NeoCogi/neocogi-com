//! Complete raw/facade catalog snapshots and process-lived borrowed storage.

use core::{mem::MaybeUninit, ptr};
use std::sync::atomic::{AtomicUsize, Ordering};
use neocogi_com_sdk::*;

#[path = "support/allocation_probe.rs"]
mod allocation_probe;

/// Counts bootstrap calls so metadata operations cannot silently acquire objects.
static ACQUIRES: AtomicUsize = AtomicUsize::new(0);
/// Distinguishes the consumer's implementation-level miss from every other entry.
unsafe extern "C" fn acquire<const CONSUMER: bool>(host: *const NcHostApi) -> NcFactoryResult {
    // SAFETY: The bootstrap caller provides the documented host prefix.
    let admitted = unsafe { validate_host_api(host) };
    if admitted.is_err() {
        return NcFactoryResult::__nc_failure(admitted);
    }
    ACQUIRES.fetch_add(1, Ordering::SeqCst);
    NcFactoryResult::__nc_failure(if CONSUMER { NC_E_NOT_FOUND } else { NC_E_CLOSED })
}
/// Allocates immutable process-lifetime metadata, mirroring a pinned descriptor.
fn description(name: &'static str, dependencies: &'static [NcPluginDependencyDescriptor], acquire: NcAcquirePluginFactory) -> &'static NcPluginDescriptor {
    Box::leak(Box::new(NcPluginDescriptor {
        abi_magic: NC_COM_ABI_MAGIC,
        abi_version: NC_COM_ABI_VERSION,
        plugin_id: guid_from_qualified_name(name),
        qualified_name: NcStaticUtf8::from_static(name),
        plugin_version: NcStaticUtf8::from_static("0.1.0"),
        dependency_count: dependencies.len() as u32,
        dependencies: dependencies.as_ptr(),
        root_factory: IUnknown::INTERFACE_ID,
        acquire: Some(acquire),
    }))
}

/// Counts synchronous validation diagnostics without allocating in the callback.
unsafe extern "C" fn count_diagnostic(_severity: u32, _kind: u32, _message: *const NcDebugMessage, user_data: *mut core::ffi::c_void) {
    // SAFETY: The caller retains the counter until each messenger is destroyed.
    unsafe { &*user_data.cast::<AtomicUsize>() }.fetch_add(1, Ordering::Relaxed);
}

/// Exercises the full debug snapshot through the public plugin registration path.
fn assert_missing_dependency_diagnostic(runtime: RuntimeHandle, consumer: &'static NcPluginDescriptor) {
    let count = AtomicUsize::new(0);
    let create_info = NcDebugMessengerCreateInfo {
        size: core::mem::size_of::<NcDebugMessengerCreateInfo>(),
        severity_mask: NC_DEBUG_SEVERITY_ERROR,
        value_type_mask: NC_DEBUG_TYPE_VALIDATION,
        callback: Some(count_diagnostic),
        user_data: ptr::from_ref(&count).cast_mut().cast(),
    };
    let messengers: [_; NC_COM_RUNTIME_MAX_ACTIVE_DEBUG_MESSENGERS] = core::array::from_fn(|_| {
        // SAFETY: The thread-safe counter outlives every registration.
        unsafe { runtime.debug().create_messenger(&create_info) }.unwrap()
    });

    let probe = allocation_probe::Probe::start(None);
    // SAFETY: `description` supplies immutable process-lived metadata and code.
    let status = unsafe { runtime.register_plugin_descriptor(consumer) }.map(|_| ());
    let report = probe.finish();
    drop(messengers);

    assert_eq!(status, Err(NC_E_NOT_FOUND));
    assert_eq!(count.load(Ordering::Relaxed), NC_COM_RUNTIME_MAX_ACTIVE_DEBUG_MESSENGERS);
    assert_eq!(report.attempts, 0);
    assert_eq!(report.denied, 0);
}

/// A separate integration executable starts with an empty process registry.
#[test]
fn complete_records_are_coherent_owned_and_stable_across_growth() {
    let runtime = crate::host_runtime();
    assert_eq!(runtime.abi_version(), NC_COM_ABI_VERSION);
    let api = unsafe { &*neocogi_com_host::initialize_process().runtime };
    let mut len = usize::MAX;
    assert_eq!(unsafe { (api.plugin_infos)(ptr::null_mut(), 0, &mut len) }, NC_OK);
    assert_eq!(len, 0);
    assert!(runtime.plugins().unwrap().is_empty());

    let implementation = description("nc.tests.catalog.implementation", &[], acquire::<false>);
    let second = description("nc.tests.catalog.second", &[], acquire::<false>);
    let deps = Box::leak(Box::new([
        NcPluginDependencyDescriptor { plugin_id: second.plugin_id },
        NcPluginDependencyDescriptor { plugin_id: implementation.plugin_id },
    ]));
    let consumer = description("nc.tests.catalog.consumer", deps, acquire::<true>);
    let mut raw = MaybeUninit::<NcPluginInfo>::uninit();
    // SAFETY: Descriptors and all reachable metadata/code remain immutable and live.
    // `raw` is aligned and writable for a complete record.
    assert_eq!(unsafe { (api.register_plugin_descriptor)(implementation, ptr::null_mut()) }, NC_E_POINTER);
    assert!(runtime.find_plugin(implementation.plugin_id).is_none());
    assert_eq!(unsafe { (api.register_plugin_descriptor)(implementation, raw.as_mut_ptr()) }, NC_OK);
    let first = unsafe { raw.assume_init() };
    assert_eq!(first.registration.index(), 0);
    let mut saved = first;
    assert_eq!(unsafe { (api.register_plugin_descriptor)(consumer, &mut saved) }, NC_E_NOT_FOUND);
    assert_eq!(saved, first);
    assert!(runtime.find_plugin(consumer.plugin_id).is_none());
    assert_missing_dependency_diagnostic(runtime, consumer);
    unsafe { runtime.register_plugin_descriptor(second) }.unwrap();
    let plugin = unsafe { runtime.register_plugin_descriptor(consumer) }.unwrap();
    assert_eq!(plugin.plugin_id(), consumer.plugin_id);
    assert_eq!(unsafe { (api.register_plugin_descriptor)(consumer, &mut saved) }, NC_OK);
    assert_eq!(saved.registration.index(), 2);
    let mut lookup = first;
    assert_eq!(unsafe { (api.plugin_info)(consumer.plugin_id, &mut lookup) }, NC_OK);
    assert_eq!(lookup, saved);
    let discovered = runtime.find_plugin(consumer.plugin_id).unwrap();
    let bound = plugin.bind_root::<IUnknown>().unwrap();
    assert_eq!(discovered.plugin_id(), consumer.plugin_id);
    assert_eq!(unsafe { (api.plugin_count)() }, 3);
    assert_eq!(saved.dependencies, deps.as_ptr());
    let mut out = [saved; 4];
    assert_eq!(unsafe { (api.plugin_infos)(out.as_mut_ptr(), 1, &mut len) }, NC_E_INSUFFICIENT_BUFFER);
    assert_eq!(len, 3);
    assert_eq!(out, [saved; 4]);
    assert_eq!(unsafe { (api.plugin_infos)(out.as_mut_ptr(), 4, ptr::null_mut()) }, NC_E_POINTER);
    assert_eq!(out, [saved; 4]);
    assert_eq!(unsafe { (api.plugin_infos)(ptr::null_mut(), 3, &mut len) }, NC_E_POINTER);
    assert_eq!(unsafe { (api.plugin_infos)(out.as_mut_ptr(), 4, &mut len) }, NC_OK);
    assert_eq!(out[0], first);
    assert_eq!(out[1].plugin_id, second.plugin_id);
    assert_eq!(out[1].registration.index(), 1);
    assert_eq!(out[2], saved);
    assert_eq!(out[3], saved); // Capacity beyond the initialized prefix is untouched.
    assert_eq!(unsafe { (api.plugin_info)(NcGuid::nil(), &mut out[0]) }, NC_E_NOT_FOUND);
    assert_eq!(out[0].plugin_id, implementation.plugin_id);
    assert_eq!(runtime.plugin_info(NcGuid::nil()).unwrap(), None);
    assert!(runtime.find_plugin(NcGuid::nil()).is_none());

    let mut owned = runtime.plugin_info(consumer.plugin_id).unwrap().unwrap();
    assert_eq!(owned.dependencies, [second.plugin_id, implementation.plugin_id]);
    assert_eq!(owned.version, "0.1.0");
    assert_eq!(owned.factory.interface, IUnknown::INTERFACE_ID);
    assert_eq!(owned.origin, PluginOrigin::Static);
    let snapshot = runtime.plugins().unwrap();
    assert_eq!(snapshot[2], owned);
    owned.dependencies.clear();
    owned.qualified_name.clear();
    owned.version.clear();
    assert_eq!(runtime.plugin_info(consumer.plugin_id).unwrap().unwrap(), snapshot[2]);
    for index in 0..64 {
        let name = Box::leak(format!("nc.tests.catalog.growth{index}").into_boxed_str());
        unsafe {
            runtime.register_plugin_descriptor(description(name, &[], acquire::<false>)).unwrap();
        }
    }
    // These old pointers remain readable after the record vector has reallocated.
    assert_eq!(unsafe { (*saved.dependencies).plugin_id }, second.plugin_id);
    assert_eq!(
        unsafe { core::str::from_utf8_unchecked(core::slice::from_raw_parts(saved.qualified_name.data, saved.qualified_name.len)) },
        "nc.tests.catalog.consumer"
    );
    let current = runtime.plugins().unwrap();
    assert_eq!(current.len(), 67);
    for plugin in current {
        assert_eq!(Some(plugin.clone()), runtime.plugin_info(plugin.plugin_id).unwrap());
    }
    assert_eq!(ACQUIRES.load(Ordering::SeqCst), 0);
    // SAFETY: Exact process-lived identity. The out-of-range ordinal is the
    // documented raw bounds rejection input.
    let mut binding = core::mem::MaybeUninit::uninit();
    let invalid = unsafe { (api.bind_factory_plugin)(NcPluginRegistration::new(67), IUnknown::INTERFACE_ID, binding.as_mut_ptr()) };
    assert_eq!(invalid, NC_E_OUT_OF_RANGE);
    assert_eq!(ACQUIRES.load(Ordering::SeqCst), 0);
    // The same binding still names the consumer after the backing vector grows.
    assert_eq!(bound.acquire().unwrap_err(), NC_E_NOT_FOUND);
    assert_eq!(bound.acquire().unwrap_err(), NC_E_NOT_FOUND);
    assert_eq!(discovered.acquire_root_erased().unwrap_err(), NC_E_NOT_FOUND);
    assert_eq!(ACQUIRES.load(Ordering::SeqCst), 3);
}

// This final test executable owns its isolated process runtime.
extern crate neocogi_com_host as _;

/// Initializes this final test executable's selected host and admits its static tables.
fn host_runtime() -> neocogi_com_sdk::RuntimeHandle {
    // SAFETY: the explicit implementation owns its complete process-lived graph.
    unsafe { neocogi_com_sdk::RuntimeHandle::try_from_host_api(neocogi_com_host::initialize_process()) }.expect("test host API is compatible")
}
