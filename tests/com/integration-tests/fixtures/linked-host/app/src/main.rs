//! The final application provides its linked runtime to separately built plugins.
extern crate self as linked_host_app;
/// Bindings compiled independently from both native plugins.
pub mod contracts {
    include!(env!("LINKED_HOST_BINDINGS"));
}
use std::path::Path;
use std::sync::{
    Barrier,
    atomic::{AtomicBool, Ordering},
};
use neocogi_com_sdk::{
    NC_DEBUG_SEVERITY_ERROR, NC_DEBUG_TYPE_PLUGIN, NcDebugMessage, NcDebugMessengerCreateInfo, RegisteredPlugin, RuntimeHandle, guid_from_qualified_name,
};

/// Loads the two generated plugins and checks nested access to the linked host.
fn main() {
    let mut paths = std::env::args_os().skip(1);
    let b = paths.next().expect("path to plugin B");
    let a = paths.next().expect("path to plugin A");
    let runtime = neocogi_com_host::initialize_runtime();
    assert_eq!(runtime.plugins().unwrap().len(), 0);
    let b_id = guid_from_qualified_name("nc.tests.linked_host.b");
    let a_id = guid_from_qualified_name("nc.tests.linked_host.a");
    let mode = paths.next();
    if mode.as_deref() == Some(std::ffi::OsStr::new("missing")) {
        let observer = NcDebugMessengerCreateInfo {
            size: core::mem::size_of::<NcDebugMessengerCreateInfo>(),
            severity_mask: NC_DEBUG_SEVERITY_ERROR,
            value_type_mask: NC_DEBUG_TYPE_PLUGIN,
            callback: Some(observe_load_failure),
            user_data: core::ptr::null_mut(),
        };
        // SAFETY: The observer's function is static, and A is the trusted fixture.
        let _observer = unsafe { runtime.debug().create_messenger(&observer) }.unwrap();
        unsafe { neocogi_com_host::load_plugin_libraries([&a]) };
        panic!("the required load returned despite its missing prerequisite");
    }
    if mode.as_deref() == Some(std::ffi::OsStr::new("existing")) {
        // SAFETY: B is the trusted generated prerequisite fixture.
        let registered = unsafe { runtime.load_plugin_library(&b) };
        assert_eq!(registered.plugin_id(), b_id);
        // SAFETY: Existing B supplies the dependency without a repeated input.
        let loaded = unsafe { neocogi_com_host::load_plugin_libraries([&a]) };
        assert_eq!(loaded[0].plugin_id(), a_id);
    }
    let plugins = load_observed(runtime, [a.as_ref(), b.as_ref(), b.as_ref()]);
    assert_eq!(plugins.iter().map(|plugin| plugin.plugin_id()).collect::<Vec<_>>(), [a_id, b_id, b_id]);
    // SAFETY: An empty batch selects no native images.
    let empty = unsafe { neocogi_com_host::load_plugin_libraries(std::iter::empty::<&Path>()) };
    assert!(empty.is_empty());
    assert_eq!(
        runtime.plugins().unwrap().iter().map(|plugin| plugin.plugin_id).collect::<Vec<_>>(),
        [b_id, a_id]
    );
    let marker = guid_from_qualified_name("nc.tests.linked_host.marker");
    assert!(runtime.find_plugin(marker).is_none());
    let root = plugins[0].acquire_root::<contracts::ICounterAbi>().unwrap();
    assert!(runtime.find_plugin(marker).is_some());
    for _ in 0..32 {
        assert_eq!(root.value(), neocogi_com_sdk::ComResult::Ok(42));
    }
    assert_eq!(runtime.plugins().unwrap().len(), 3);
    let again = neocogi_com_host::initialize_runtime();
    assert_eq!(again.plugins().unwrap().len(), 3);
    assert_eq!(std::thread::spawn(move || again.plugins().unwrap().len()).join().unwrap(), 3);
    drop(root);
    println!("one host: nested value=42; plugins=3");
}

/// Polls the real catalog concurrently, with a snapshot before and after the load.
fn load_observed(runtime: RuntimeHandle, paths: [&Path; 3]) -> Vec<RegisteredPlugin> {
    let start = Barrier::new(2);
    let finished = AtomicBool::new(false);
    let before = runtime.plugins().unwrap().len();
    std::thread::scope(|scope| {
        let reader = scope.spawn(|| {
            assert_eq!(runtime.plugins().unwrap().len(), before);
            start.wait();
            while !finished.load(Ordering::Acquire) {
                let seen = runtime.plugins().unwrap().len();
                assert!(seen == before || seen == 2, "reader observed a partial batch of {seen} plugins");
                std::thread::yield_now();
            }
            assert_eq!(runtime.plugins().unwrap().len(), 2);
        });
        start.wait();
        // SAFETY: These paths come from the fixture's trusted independent builds.
        let plugins = unsafe { neocogi_com_host::load_plugin_libraries(paths) };
        finished.store(true, Ordering::Release);
        reader.join().unwrap();
        plugins
    })
}

/// Reads the catalog inside the synchronous fatal error callback.
unsafe extern "C" fn observe_load_failure(_: u32, _: u32, message: *const NcDebugMessage, _: *mut core::ffi::c_void) {
    use std::io::Write;
    // SAFETY: The host passes the debug message by reference for the duration of this call.
    let status = unsafe { (*message).status };
    let count = neocogi_com_host::initialize_runtime().plugins().map_or(usize::MAX, |plugins| plugins.len());
    let mut stdout = std::io::stdout().lock();
    let _ = writeln!(stdout, "load error {} with {count} registrations", status.code());
    let _ = stdout.flush();
}
