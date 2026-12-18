//! Real owned inspection, C callback and registration agree on readable native metadata.
#![cfg(any(unix, windows))]

use std::{
    path::{Path, PathBuf},
    process::Command,
};
use neocogi_com_sdk::*;
use neocogi_com::NcAcquirePluginFactory;

#[path = "fixtures/plugin-inspection/src/descriptors.rs"]
mod descriptors;
#[cfg(any(all(target_os = "linux", target_env = "gnu"), target_os = "macos", windows))]
#[path = "support/native_getter_origin.rs"]
mod native_getter_origin;

/// Builds one immutable native case; Cargo tracks option_env and rebuilds when this child env changes.
/// Every binary is copied before the next build, so pinned cases never share mutable storage.
fn build_case(case: usize, directory: &Path) -> PathBuf {
    build_case_with_name(case, directory, None)
}

/// Optionally gives the copied fixture the name an explicit native export
/// names. On macOS the linked install name addresses that same staged file.
fn build_case_with_name(case: usize, directory: &Path, named_export_target: Option<&str>) -> PathBuf {
    build_native_case(case, directory, named_export_target, None)
}

/// Builds one admitted plugin with an optional independently exported constructor table.
fn build_native_case(case: usize, directory: &Path, named_export_target: Option<&str>, constructors: Option<&str>) -> PathBuf {
    // Cargo serializes builds, but the copy must also finish before the next
    // test can replace the same fixture output with another case.
    static BUILD: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _build = BUILD.lock().unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("../../target"));
    let name = format!("{}nc_plugin_inspection_fixture{}", std::env::consts::DLL_PREFIX, std::env::consts::DLL_SUFFIX);
    let installed = named_export_target.map_or_else(
        || format!("case{case}-{name}"),
        |stem| format!("{}{stem}{}", std::env::consts::DLL_PREFIX, std::env::consts::DLL_SUFFIX),
    );
    let set_install_name = cfg!(target_os = "macos") && named_export_target.is_some();
    let mut command = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    command
        .arg(if set_install_name { "rustc" } else { "build" })
        .args(["--offline", "--locked", "--manifest-path"])
        .arg(root.join("integration-tests/fixtures/plugin-inspection/Cargo.toml"))
        .arg("--target-dir")
        .arg(&target)
        .env("NC_COM_INSPECTION_CASE", case.to_string());
    if let Some(mode) = constructors {
        command.args(["--features", "constructors"]).env("NC_COM_INSPECTION_CONSTRUCTORS", mode);
    }
    if set_install_name {
        command.args(["--", "-C"]).arg(format!("link-arg=-Wl,-install_name,@loader_path/{installed}"));
    }
    let output = command.output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let path = directory.join(installed);
    std::fs::copy(target.join("debug").join(name), &path).unwrap();
    path
}

/// Exercises the real loader at capacity in fresh catalogs, including its fatal boundary.
#[test]
fn required_native_loads_share_the_static_catalog_limit() {
    const MODE: &str = "NC_COM_TEST_CATALOG_CAPACITY";
    const FIRST: &str = "NC_COM_TEST_CAPACITY_FIRST_LIBRARY";
    const NEXT: &str = "NC_COM_TEST_CAPACITY_NEXT_LIBRARY";
    const RETURNED_EXIT_CODE: i32 = 97;
    if let Some(mode) = std::env::var_os(MODE) {
        let runtime = crate::host_runtime();
        assert!(runtime.plugins().unwrap().is_empty());
        for ordinal in 0..NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS - 1 {
            let name = Box::leak(format!("nc.tests.native_capacity.plugin{ordinal}").into_boxed_str());
            let description = Box::leak(Box::new(NcPluginDescriptor {
                plugin_id: guid_from_qualified_name(name),
                qualified_name: NcStaticUtf8::from_static(name),
                ..descriptors::CASES[0]
            }));
            // SAFETY: this subprocess keeps the descriptor, text and bootstrap live until exit.
            unsafe { runtime.register_plugin_descriptor(description) }.unwrap();
        }
        let first = PathBuf::from(std::env::var_os(FIRST).unwrap());
        let admitted = if mode == "batch-overflow" {
            None
        } else {
            let admitted = load_capacity_fixture(&first);
            assert_eq!(admitted.registration.index(), NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS - 1);
            assert_eq!(runtime.plugins().unwrap().len(), NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS);
            Some(admitted)
        };
        if mode == "repeat" {
            let admitted = admitted.unwrap();
            let repeated = load_capacity_fixture(&first);
            assert_eq!(repeated.registration, admitted.registration);
            assert_eq!(repeated.plugin_id, admitted.plugin_id);
            // SAFETY: Every input repeats the same trusted pinned image.
            let batch = unsafe { neocogi_com_host::load_plugin_libraries(std::iter::repeat_n(&first, NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS + 1)) };
            assert_eq!(batch.len(), NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS + 1);
            assert!(batch.iter().all(|plugin| plugin.plugin_id() == admitted.plugin_id));
            let info = runtime.plugin_info(admitted.plugin_id).unwrap().unwrap();
            assert_eq!(info.origin, PluginOrigin::Dynamic { path: first });
            assert_eq!(runtime.plugins().unwrap().len(), NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS);
            return;
        }

        let info = NcDebugMessengerCreateInfo {
            size: core::mem::size_of::<NcDebugMessengerCreateInfo>(),
            severity_mask: NC_DEBUG_SEVERITY_ERROR,
            value_type_mask: NC_DEBUG_TYPE_PLUGIN,
            callback: Some(observe_capacity_failure),
            user_data: core::ptr::null_mut(),
        };
        // SAFETY: the static observer and its ignored context remain valid through the load.
        let _observer = unsafe { runtime.debug().create_messenger(&info) }.unwrap();
        let next = PathBuf::from(std::env::var_os(NEXT).unwrap());
        match mode.to_str().unwrap() {
            "overflow" => {
                // SAFETY: The parent built and staged this trusted dependency-free plugin.
                unsafe { runtime.load_plugin_library(next) };
            }
            "batch-overflow" => {
                // SAFETY: The parent staged both trusted independent plugins.
                unsafe { neocogi_com_host::load_plugin_libraries([&first, &next]) };
            }
            _ => unreachable!("unknown capacity mode"),
        }
        std::process::exit(RETURNED_EXIT_CODE);
    }

    let directory = tempfile::tempdir().unwrap();
    let first = build_case(0, directory.path());
    let next = build_case(descriptors::CASES.len() - 1, directory.path());
    for mode in ["repeat", "overflow", "batch-overflow"] {
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "required_native_loads_share_the_static_catalog_limit", "--nocapture"])
            .env(MODE, mode)
            .env(FIRST, &first)
            .env(NEXT, &next)
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        if mode == "repeat" {
            assert!(output.status.success(), "{stdout}\n{stderr}");
        } else {
            assert!(!output.status.success(), "{stdout}\n{stderr}");
            assert_ne!(output.status.code(), Some(RETURNED_EXIT_CODE), "{stdout}\n{stderr}");
            #[cfg(unix)]
            {
                use std::os::unix::process::ExitStatusExt;
                assert_eq!(output.status.signal(), Some(6), "{stdout}\n{stderr}");
            }
            assert!(stdout.contains(&format!("capacity-error {}", NC_E_OUT_OF_RANGE.code())), "{stdout}\n{stderr}");
            let expected_count = NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS - usize::from(mode == "batch-overflow");
            assert!(stdout.contains(&format!("catalog-count {expected_count}")), "{stdout}\n{stderr}");
            assert!(stderr.contains(&*next.to_string_lossy()), "{stderr}");
        }
    }
}

/// Calls the same public native entry as the Rust loader and captures its returned ordinal.
fn load_capacity_fixture(path: &Path) -> NcPluginInfo {
    let text = path.to_str().unwrap();
    let host = neocogi_com_host::initialize_process();
    let mut out = core::mem::MaybeUninit::uninit();
    // SAFETY: the host bundle is process-lived, the path names a trusted fixture, and out is writable.
    let status = unsafe { ((*host.runtime).load_plugin_library_utf8)(text.as_ptr(), text.len(), out.as_mut_ptr()) };
    assert_eq!(status, NC_OK);
    // SAFETY: success initialized the complete plugin view.
    unsafe { out.assume_init() }
}

/// Reports the exact native capacity status independently of the fatal console message.
unsafe extern "C" fn observe_capacity_failure(_: u32, _: u32, message: *const NcDebugMessage, _: *mut core::ffi::c_void) {
    use std::io::Write;
    // SAFETY: the admitted observer receives a live message throughout the callback.
    let status = unsafe { (*message).status };
    // The failed batch must release its write guard before this callback reads.
    let catalog_count = crate::host_runtime().plugins().map_or(usize::MAX, |plugins| plugins.len());
    let mut stdout = std::io::stdout().lock();
    let _ = writeln!(stdout, "capacity-error {}", status.code());
    let _ = writeln!(stdout, "catalog-count {catalog_count}");
    let _ = stdout.flush();
}

/// Runs each native constructor admission against a fresh process catalog.
#[test]
fn imports_constructors_only_from_the_registered_native_source() {
    const MODE: &str = "NC_COM_TEST_CONSTRUCTOR_SOURCE";
    const PATH: &str = "NC_COM_TEST_CONSTRUCTOR_LIBRARY";
    if let Some(mode) = std::env::var_os(MODE) {
        let path = PathBuf::from(std::env::var_os(PATH).unwrap());
        let runtime = host_runtime();
        let host = neocogi_com_host::initialize_process();
        if mode == "static-first" {
            // SAFETY: inspection pins the descriptor and its code for the process.
            unsafe {
                runtime.with_plugin_library_descriptor(&path, |descriptor| {
                    let mut registration = core::mem::MaybeUninit::uninit();
                    let status = ((*host.runtime).register_plugin_descriptor)(descriptor, registration.as_mut_ptr());
                    assert_eq!(status, NC_OK);
                    Ok(())
                })
            }
            .unwrap();
        }
        // SAFETY: the parent compiled and staged immutable trusted fixtures.
        let plugin = unsafe { neocogi_com_host::load_plugin_libraries([&path]) }[0];
        // Reopening through a removed path would now fail. The catalog should
        // keep only the original native provenance and pinned getter.
        #[cfg(unix)]
        std::fs::remove_file(path).unwrap();
        // SAFETY: the host owns complete immutable tables and this test uses
        // an exclusive context on this thread for the following calls.
        unsafe {
            let persistence = &*host.persistence;
            let mut context = core::ptr::null_mut();
            assert_eq!((persistence.create_context)(&mut context), NC_OK);
            let foreign_issuer = core::mem::MaybeUninit::<neocogi_com::NcPluginApi>::uninit();
            assert_eq!(
                (persistence.register_plugin)(context, foreign_issuer.as_ptr(), neocogi_com::NcPluginRegistration::new(0)),
                NC_E_INVALID_ARG,
            );
            assert_eq!(
                (persistence.register_plugin)(context, host.runtime, neocogi_com::NcPluginRegistration::new(usize::MAX)),
                NC_E_NOT_FOUND,
            );
            (persistence.destroy_context)(context);
        }
        let mut registry = persistence::ObjectFactoryRegistry::new(&runtime).unwrap();
        let expected = match mode.to_str().unwrap() {
            "absent" | "static-first" => Err(NC_E_NOT_FOUND),
            "mismatch" | "dependency" => Err(NC_E_INVALID_ARG),
            "short" => Err(NC_E_ABI_VERSION),
            "valid" => Ok(()),
            _ => unreachable!("unknown native test mode"),
        };
        assert_eq!(registry.register_plugin(&plugin), expected);
        if expected.is_ok() {
            assert_eq!(registry.register_plugin(&plugin), Err(NC_E_CLOSED));
        }
        return;
    }

    let invoke = |mode: &str, path: &Path| {
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "imports_constructors_only_from_the_registered_native_source", "--nocapture"])
            .env(MODE, mode)
            .env(PATH, path)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{mode}: {}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    };
    for mode in ["absent", "valid", "mismatch", "short", "static-first"] {
        let directory = tempfile::tempdir().unwrap();
        let path = build_native_case(0, directory.path(), None, (mode != "absent").then_some(mode));
        invoke(mode, &path);
    }
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        let directory = tempfile::tempdir().unwrap();
        let path = native_getter_origin::build_constructor_import(directory.path());
        invoke("dependency", &path);
    }
}

/// Independent executable starts with an empty global catalog; DSO fixtures contain no runtime.
#[test]
fn inspection_and_registration_share_admission_without_sharing_publication() {
    let directory = std::env::temp_dir().join(format!("nc-inspection-cases-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let runtime = crate::host_runtime();
    assert!(runtime.plugins().unwrap().is_empty());
    for (case, expected) in [
        NC_OK,
        NC_OK,
        NC_E_INVALID_ARG,
        NC_E_INVALID_ARG,
        NC_E_INVALID_ARG,
        NC_E_POINTER,
        NC_E_INVALID_ARG,
        NC_E_ABI_VERSION,
        NC_E_INVALID_ARG,
        NC_E_INVALID_ARG,
        NC_OK,
        NC_E_OUT_OF_RANGE,
        NC_OK,
        NC_E_INVALID_ARG,
        NC_E_INVALID_ARG,
    ]
    .into_iter()
    .enumerate()
    {
        let path = build_case(case, &directory);
        let before = runtime.plugins().unwrap();
        // SAFETY: the independently built fixture supplies initialized immutable metadata and code.
        let owned = unsafe { neocogi_com_host::inspect_plugin_library(&path) };
        // SAFETY: the callback is synchronous; the descriptor is admitted and its mapping pinned.
        let callback = unsafe {
            runtime.with_plugin_library_descriptor(&path, |description| {
                assert_eq!(runtime.plugins()?, before);
                assert_eq!(description.plugin_id, descriptors::CASES[case].plugin_id);
                let signature = description.root_factory.abi_signature;
                // SAFETY: this admitted descriptor supplies the complete immutable digest.
                assert_eq!(signature.as_digest().unwrap(), &descriptors::SIGNATURE);
                Ok((
                    description.acquire.unwrap(),
                    description.dependencies()?.iter().map(|dependency| dependency.plugin_id).collect::<Vec<_>>(),
                ))
            })
        };
        assert_eq!(runtime.plugins().unwrap(), before, "inspection must not publish case {case}");
        // SAFETY: the host copy and all reachable fields are immutable statics with the same schema.
        assert_eq!(unsafe { validate_plugin_descriptor(&descriptors::CASES[case]) }, expected);
        if expected.is_ok() {
            let owned = owned.unwrap();
            let (acquire, dependencies): (NcAcquirePluginFactory, _) = callback.unwrap();
            let description = &descriptors::CASES[case];
            assert_eq!(owned.abi_version, NC_COM_ABI_VERSION);
            assert_eq!(owned.plugin_id, description.plugin_id);
            // SAFETY: the fixture's text is immutable static storage for the advertised counts.
            let (name, version) = unsafe { (description.qualified_name.as_str().unwrap(), description.plugin_version.as_str().unwrap()) };
            assert_eq!(owned.qualified_name, name);
            assert_eq!(owned.plugin_version, version);
            assert_eq!(owned.factory.root_factory_signature, descriptors::SIGNATURE);
            assert_eq!(owned.factory.root_factory_id, description.root_factory.iid);
            assert_eq!(owned.dependencies, dependencies);
            match case {
                0 | 12 => assert!(dependencies.is_empty()),
                1 => assert_eq!(dependencies, descriptors::DEPENDENCIES.map(|dependency| dependency.plugin_id)),
                10 => assert_eq!(dependencies.len(), NC_COM_MAX_PLUGIN_DEPENDENCIES),
                _ => unreachable!("unexpected admitted descriptor case {case}"),
            }
            // On Unix unlink the original before invoking its copied function pointer.
            // Windows pins an open mapping against file deletion; process exit releases it.
            #[cfg(unix)]
            std::fs::remove_file(&path).unwrap();
            // SAFETY: every native open is process-pinned; even after unlink its code is live.
            // CLOSED on the first explicit call proves metadata operations did not bootstrap it.
            let factory = unsafe { acquire(neocogi_com_host::initialize_process()).try_into_raw_owner(description.root_factory) };
            assert_eq!(factory.unwrap_err(), NC_E_CLOSED);
        } else {
            assert_eq!(owned.unwrap_err().status(), Some(expected), "owned case {case}");
            assert_eq!(callback.unwrap_err(), expected, "callback case {case}");
        }
        // SAFETY: host metadata is process-lived. Only registration checks whether dependencies exist.
        let registration = unsafe { runtime.register_plugin_descriptor(&descriptors::CASES[case]) }.map(|plugin| plugin.plugin_id());
        assert_eq!(
            registration,
            if matches!(case, 1 | 10) {
                Err(NC_E_NOT_FOUND)
            } else if expected.is_ok() {
                Ok(descriptors::CASES[case].plugin_id)
            } else {
                Err(expected)
            }
        );
        assert_eq!(descriptors::acquisition_count(), 0, "registration must not invoke its host factory");
    }
    assert_eq!(runtime.plugins().unwrap().len(), 2);
    // Successful owned metadata already outlives its source file; malformed mappings stay pinned too.
    #[cfg(unix)]
    std::fs::remove_dir_all(directory).unwrap();
}

// This final executable owns exactly one process runtime; fixture DSOs use core only.
extern crate neocogi_com_host as _;

/// Initializes this final test executable's selected host and admits its static tables.
fn host_runtime() -> neocogi_com_sdk::RuntimeHandle {
    // SAFETY: the explicit implementation owns its complete process-lived graph.
    unsafe { neocogi_com_sdk::RuntimeHandle::try_from_host_api(neocogi_com_host::initialize_process()) }.expect("test host API is compatible")
}
