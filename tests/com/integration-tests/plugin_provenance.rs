//! Real native-library publication, idempotency, conflicts and retained lifetime.
#![cfg(unix)]

use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use neocogi_com_sdk::{
    NC_DEBUG_SEVERITY_ERROR, NC_DEBUG_TYPE_PLUGIN, NC_E_CLOSED, NC_E_INVALID_ARG, NC_E_POINTER, NC_OK, NcDebugMessage, NcDebugMessengerCreateInfo, NcGuid,
    NcPluginInfo, PluginOrigin, guid_from_qualified_name,
};

/// Carries the parent's distinct native files into the fatal-conflict subprocess.
const CONFLICT_PATHS: &str = "NC_COM_PROVENANCE_CONFLICT_PATHS";
const CONFLICT_BATCH: &str = "NC_COM_PROVENANCE_CONFLICT_BATCH";

/// Loads through the facade and raw plugin table, preserves the first path and
/// issued ordinal, and invokes retained code after removing the original file.
#[test]
fn native_plugin_origin_is_atomic_idempotent_and_process_pinned() {
    let library = build_library();
    let first = library.with_file_name(format!("première-{}{}", std::process::id(), std::env::consts::DLL_SUFFIX));
    let second = library.with_file_name(format!("second-{}{}", std::process::id(), std::env::consts::DLL_SUFFIX));
    std::fs::copy(&library, &first).unwrap();
    std::fs::copy(&library, &second).unwrap();

    // Distinct copied mappings expose different descriptor addresses despite
    // identical metadata. The fatal load must fail at identity publication.
    for batch in [false, true] {
        let child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "conflicting_plugin_child", "--nocapture"])
            .env(CONFLICT_PATHS, std::env::join_paths([&first, &second]).unwrap())
            .env(CONFLICT_BATCH, if batch { "batch" } else { "single" })
            .output()
            .unwrap();
        assert_eq!(child.status.signal(), Some(6), "{}", String::from_utf8_lossy(&child.stderr));
        let stderr = String::from_utf8_lossy(&child.stderr);
        assert!(stderr.contains("Registration"), "{stderr}");
        assert!(stderr.contains("NC_E_INVALID_ARG"), "{stderr}");
        let expected_count = usize::from(!batch);
        let stdout = String::from_utf8_lossy(&child.stdout);
        assert!(stdout.contains(&format!("observed {expected_count} registrations")), "{stdout}");
    }
    std::fs::remove_file(second).unwrap();

    let runtime = crate::host_runtime();
    let id = guid_from_qualified_name("nc.tests.provenance");
    // Unregistered inspection borrows a validated descriptor, returns callback
    // results/errors synchronously, and permits reentrant metadata reads.
    assert_eq!(
        unsafe {
            runtime.with_plugin_library_descriptor(&first, |description| {
                assert!(runtime.plugins()?.is_empty());
                assert_eq!(runtime.plugin_info(description.plugin_id)?, None);
                Ok(description.plugin_id)
            })
        }
        .unwrap(),
        id
    );
    assert_eq!(
        unsafe { runtime.with_plugin_library_descriptor(&first, |_| Err::<(), _>(NC_E_CLOSED)) },
        Err(NC_E_CLOSED)
    );
    // SAFETY: This fixture remains trusted and inspection invokes the closure
    // synchronously. An error carrying a success code must be normalized.
    assert_eq!(
        unsafe { runtime.with_plugin_library_descriptor(&first, |_| Err::<(), _>(NC_OK)) },
        Err(NC_E_INVALID_ARG)
    );
    assert!(runtime.plugins().unwrap().is_empty());
    let api = unsafe { &*neocogi_com_host::initialize_process().runtime };
    let alias = first.parent().unwrap().join(".").join(first.file_name().unwrap());
    let bytes = alias.to_str().unwrap().as_bytes();
    // SAFETY: All paths select the trusted fixture. The ABI accepts a null
    // output as a defensive rejection input before attempting native load.
    assert_eq!(
        unsafe { (api.load_plugin_library_utf8)(bytes.as_ptr(), bytes.len(), core::ptr::null_mut()) },
        NC_E_POINTER
    );
    assert!(runtime.find_plugin(id).is_none());
    let plugin = unsafe { runtime.load_plugin_library(&first) };
    assert_eq!(plugin.plugin_id(), id);
    assert_eq!(unsafe { runtime.load_plugin_library(&first) }.plugin_id(), id);
    let mut raw = core::mem::MaybeUninit::<NcPluginInfo>::uninit();
    // SAFETY: Path bytes and output storage remain live for the synchronous call.
    assert_eq!(unsafe { (api.load_plugin_library_utf8)(bytes.as_ptr(), bytes.len(), raw.as_mut_ptr()) }, NC_OK);
    let loaded = unsafe { raw.assume_init() };
    assert_eq!(loaded.plugin_id, id);
    assert_eq!(loaded.registration.index(), 0);
    // Compare the raw spelling because Path equality normalizes the ./ alias.
    let expected = first.to_str().unwrap().as_bytes();
    assert_ne!(bytes, expected);
    assert!(!loaded.library_path.data.is_null());
    // SAFETY: The host pins the registered path bytes for the process lifetime.
    let spelling = unsafe { std::slice::from_raw_parts(loaded.library_path.data, loaded.library_path.len) };
    assert_eq!(spelling, expected);
    let mut lookup = loaded;
    // SAFETY: The empty path is a valid preflight rejection input. Every output
    // has aligned, writable storage for a complete initialized record.
    assert_eq!(unsafe { (api.load_plugin_library_utf8)(bytes.as_ptr(), 0, &mut lookup) }, NC_E_INVALID_ARG);
    assert_eq!(lookup, loaded);
    let sentinel = NcPluginInfo { plugin_id: NcGuid::nil(), ..loaded };
    lookup = sentinel;
    assert_eq!(unsafe { (api.plugin_info)(id, &mut lookup) }, NC_OK);
    assert_eq!(lookup, loaded);
    let mut listed = [sentinel];
    let mut len = 0;
    assert_eq!(unsafe { (api.plugin_infos)(listed.as_mut_ptr(), listed.len(), &mut len) }, NC_OK);
    assert_eq!(len, 1);
    assert_eq!(listed, [loaded]);
    // SAFETY: Both spellings select the same trusted, already registered image.
    let repeated = unsafe { neocogi_com_host::load_plugin_libraries([&alias, &first, &alias]) };
    assert_eq!(repeated.len(), 3);
    assert!(repeated.iter().all(|handle| handle.plugin_id() == id));
    let info = runtime.plugin_info(id).unwrap().unwrap();
    assert_eq!(runtime.plugins().unwrap().as_slice(), core::slice::from_ref(&info));
    assert_eq!(info.qualified_name, "nc.tests.provenance");
    assert_eq!(info.origin, PluginOrigin::Dynamic { path: first.clone() });

    std::fs::remove_file(&first).unwrap();
    assert_eq!(runtime.plugin_info(id).unwrap().unwrap(), info);
    // Reaching the distinctive bootstrap result proves dispatch never reopened
    // the missing path and the defining native mapping remains callable.
    assert_eq!(plugin.acquire_root_erased().unwrap_err(), NC_E_CLOSED);
    for handle in repeated {
        assert_eq!(handle.acquire_root_erased().unwrap_err(), NC_E_CLOSED);
    }
}

/// Isolates the mandatory-load abort from the parent test runner.
#[test]
fn conflicting_plugin_child() {
    let Some(paths) = std::env::var_os(CONFLICT_PATHS) else {
        return;
    };
    let runtime = crate::host_runtime();
    let observer = NcDebugMessengerCreateInfo {
        size: core::mem::size_of::<NcDebugMessengerCreateInfo>(),
        severity_mask: NC_DEBUG_SEVERITY_ERROR,
        value_type_mask: NC_DEBUG_TYPE_PLUGIN,
        callback: Some(observe_conflict),
        user_data: core::ptr::null_mut(),
    };
    // SAFETY: The callback is static and its unused context is null.
    let _observer = unsafe { runtime.debug().create_messenger(&observer) }.unwrap();
    if std::env::var_os(CONFLICT_BATCH).as_deref() == Some(std::ffi::OsStr::new("batch")) {
        // SAFETY: The parent created these trusted independent native fixtures.
        unsafe { neocogi_com_host::load_plugin_libraries(std::env::split_paths(&paths)) };
    } else {
        for path in std::env::split_paths(&paths) {
            // SAFETY: The parent created these trusted independent native fixtures.
            unsafe { runtime.load_plugin_library(path) };
        }
    }
    panic!("a second implementation claiming the same GUID must abort");
}

/// Reads the issuing catalog inside the fatal identity conflict callback.
unsafe extern "C" fn observe_conflict(_: u32, _: u32, _: *const NcDebugMessage, _: *mut core::ffi::c_void) {
    use std::io::Write;
    let count = crate::host_runtime().plugins().map_or(usize::MAX, |plugins| plugins.len());
    let mut stdout = std::io::stdout().lock();
    let _ = writeln!(stdout, "observed {count} registrations");
    let _ = stdout.flush();
}

/// Builds this shared library and its `neocogi-com` dependency under the
/// workspace target directory so `cargo clean` can remove them.
fn build_library() -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| manifest.join("../../target/plugin-provenance-fixture"));
    let output = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .args(["build", "--offline", "--locked", "--manifest-path"])
        .arg(manifest.join("integration-tests/fixtures/plugin-provenance/Cargo.toml"))
        .arg("--target-dir")
        .arg(&target)
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    target.join("debug").join(format!(
        "{}nc_plugin_provenance_fixture{}",
        std::env::consts::DLL_PREFIX,
        std::env::consts::DLL_SUFFIX
    ))
}

// This final test executable owns its isolated process runtime.
extern crate neocogi_com_host as _;

/// Initializes this final test executable's selected host and admits its static tables.
fn host_runtime() -> neocogi_com_sdk::RuntimeHandle {
    // SAFETY: the explicit implementation owns its complete process-lived graph.
    unsafe { neocogi_com_sdk::RuntimeHandle::try_from_host_api(neocogi_com_host::initialize_process()) }.expect("test host API is compatible")
}
