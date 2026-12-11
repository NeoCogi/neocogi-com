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
            }.unwrap();
        }
        // SAFETY: the parent compiled and staged immutable trusted fixtures.
        let plugin = unsafe { runtime.load_plugin_library(&path) };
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
        assert!(output.status.success(), "{mode}: {}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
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
            assert_eq!(owned.abi_version, NC_COM_ABI_VERSION);
            assert_eq!(owned.plugin_id, descriptors::CASES[case].plugin_id);
            assert_eq!(owned.qualified_name, "nc.tests.inspection.fixture");
            assert_eq!(owned.plugin_version, "2.3.4");
            assert_eq!(owned.factory.root_factory_signature, descriptors::SIGNATURE);
            assert_eq!(owned.factory.root_factory_id, descriptors::CASES[case].root_factory.iid);
            assert_eq!(owned.dependencies, dependencies);
            match case {
                0 => assert!(dependencies.is_empty()),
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
            let factory = unsafe { acquire(neocogi_com_host::initialize_process()).try_into_raw_owner(descriptors::CASES[case].root_factory) };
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
    assert_eq!(runtime.plugins().unwrap().len(), 1);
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
