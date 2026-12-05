//! Native admission checks record framing and the ABI version before acquisition.
#![cfg(any(unix, windows))]

use std::{
    path::{Path, PathBuf},
    process::{Command, Output},
};
use neocogi_com_sdk::{NcStatus, NC_E_ABI_VERSION, NC_E_OUT_OF_RANGE};

/// A real generated adapter makes entry into authored acquisition observable.
mod host_admission {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use neocogi_com_sdk::{ComArc, IUnknown, NcStatus, RuntimeHandle, NC_E_CLOSED};

    /// Counts calls from an admitted host.
    pub static CALLS: AtomicUsize = AtomicUsize::new(0);

    /// Fails normally after admission; no synthetic object or retained runtime is needed.
    #[neocogi_com_sdk::plugin(name = "nc.tests.host_abi_admission")]
    fn acquire(_runtime: RuntimeHandle) -> Result<ComArc<IUnknown>, NcStatus> {
        CALLS.fetch_add(1, Ordering::SeqCst);
        Err(NC_E_CLOSED)
    }
}

/// An independently supplied host must pass version admission before adoption.
#[test]
fn supplied_host_requires_the_native_abi_version() {
    use core::sync::atomic::Ordering;
    use neocogi_com_sdk::{NC_COM_ABI_MAGIC, NC_COM_ABI_VERSION, NC_E_CLOSED, NcHostApi, RuntimeHandle};

    /// Readable host prefix with no child tables.
    #[repr(C)]
    struct HostHeader {
        /// Advertised size of the current C record.
        size: usize,
        /// Permanent tag grants a readable version field.
        marker: u32,
        /// ABI version claimed by this test host.
        version: u32,
    }

    let descriptor = host_admission::plugin_descriptor();
    let acquire = descriptor.acquire.unwrap();
    host_admission::CALLS.store(0, Ordering::SeqCst);
    for version in [NC_COM_ABI_VERSION - 1, NC_COM_ABI_VERSION + 1] {
        let header = HostHeader {
            size: core::mem::size_of::<NcHostApi>(),
            marker: NC_COM_ABI_MAGIC,
            version,
        };
        // SAFETY: Unsupported versions supply only the fixed header. Admission
        // must reject them before constructing a reference to the full host.
        let result = unsafe { RuntimeHandle::try_from_host_api(core::ptr::from_ref(&header).cast()) };
        assert_eq!(result.err(), Some(NC_E_ABI_VERSION));
        assert_eq!(host_admission::CALLS.load(Ordering::SeqCst), 0);
    }

    // SAFETY: This executable retains the selected complete process host.
    let result = unsafe { acquire(neocogi_com_host::initialize_process()) };
    assert_eq!(result.status(), NC_E_CLOSED);
    assert_eq!(host_admission::CALLS.load(Ordering::SeqCst), 1);
}

/// Explicit subprocess operation; absent during the ordinary child-harness case.
const MODE: &str = "NC_ABI_ADMISSION_CHILD_MODE";
/// Trusted fixture path chosen by the parent from Cargo's reported artifact.
const LIBRARY: &str = "NC_ABI_ADMISSION_LIBRARY";
/// Path for events that show the fixture getter or acquisition was invoked.
const TRACE: &str = "NC_ABI_ADMISSION_TRACE";
/// A required load returning would violate the mandatory failure contract.
const RETURNED: i32 = 97;

/// Stage a distinct implementation mapping before rebuilding the other feature mode.
fn implementation(features: Option<&str>) -> tempfile::TempDir {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let manifest = root.join("tests/com/integration-tests/fixtures/plugin-abi-admission/Cargo.toml");
    let target = std::env::var_os("CARGO_TARGET_DIR").map(PathBuf::from).unwrap_or_else(|| root.join("target"));
    let mut command = Command::new(env!("CARGO"));
    command
        .args(["build", "--offline", "--locked", "--message-format=json", "--manifest-path"])
        .arg(&manifest)
        .arg("--target-dir")
        .arg(target);
    if let Some(features) = features {
        command.args(["--features", features]);
    }
    let output = command.output().expect("build ABI admission fixture");
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let filename = format!(
        "{}nc_plugin_abi_admission_fixture{}",
        std::env::consts::DLL_PREFIX,
        std::env::consts::DLL_SUFFIX
    );
    let expected = manifest.canonicalize().unwrap();
    let artifact = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|record| {
            record["reason"] == "compiler-artifact"
                && record["target"]["name"] == "nc_plugin_abi_admission_fixture"
                && record["target"]["kind"] == serde_json::json!(["cdylib"])
                && record["profile"]["test"] == false
                && record["manifest_path"]
                    .as_str()
                    .is_some_and(|path| Path::new(path).canonicalize().ok().as_deref() == Some(expected.as_path()))
        })
        .flat_map(|record| {
            record["filenames"]
                .as_array()
                .unwrap()
                .iter()
                .map(|path| PathBuf::from(path.as_str().unwrap()))
                .collect::<Vec<_>>()
        })
        .find(|path| path.file_name().is_some_and(|name| name == filename.as_str()))
        .expect("Cargo reports plugin library");
    let stage = tempfile::tempdir().expect("isolated implementation stage");
    std::fs::copy(artifact, stage.path().join(filename)).expect("copy exact native implementation");
    stage
}

/// Invoke each admission operation in its own process, with no global env edits.
fn child(mode: &str, stage: &Path, trace: &Path) -> Output {
    let filename = format!(
        "{}nc_plugin_abi_admission_fixture{}",
        std::env::consts::DLL_PREFIX,
        std::env::consts::DLL_SUFFIX
    );
    Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "admission_child", "--nocapture"])
        .env(MODE, mode)
        .env(LIBRARY, stage.join(filename))
        .env(TRACE, trace)
        .output()
        .expect("run ABI admission subprocess")
}

/// Metadata admission rejects the wrong marker or version before acquisition.
#[test]
fn incompatible_header_is_rejected_before_acquisition() {
    let current = implementation(Some("current,dynamic-plugin"));
    for features in [None, Some("wrong-marker")] {
        let rejected = implementation(features);
        let trace = rejected.path().join("calls");
        let inspection = child("inspect", rejected.path(), &trace);
        assert!(inspection.status.success(), "{}", String::from_utf8_lossy(&inspection.stderr));
        assert!(!trace.exists(), "inspection invoked acquisition");
        let load = child("load", rejected.path(), &trace);
        let detail = String::from_utf8_lossy(&load.stderr);
        assert!(
            !load.status.success() && load.status.code() != Some(RETURNED),
            "required load returned: {detail}"
        );
        #[cfg(unix)]
        {
            use std::os::unix::process::ExitStatusExt;
            assert_eq!(load.status.signal(), Some(6), "wrong failure: {detail}");
        }
        assert!(
            detail.contains("fatal neocogi-com-sdk plugin load failure:") && detail.contains("NC_E_ABI_VERSION"),
            "wrong rejection: {detail}"
        );
        assert!(!trace.exists(), "mandatory loading invoked acquisition");
    }
    let trace = current.path().join("calls");
    let accepted = child("current", current.path(), &trace);
    assert!(accepted.status.success(), "{}", String::from_utf8_lossy(&accepted.stderr));
    assert_eq!(std::fs::read(trace).unwrap(), b"current", "current callback must actually execute");
}

/// The loader looks up the single fixed getter without falling back to old exports.
#[test]
fn retired_getter_is_not_called() {
    let rejected = implementation(Some("retired-getter"));
    let trace = rejected.path().join("calls");
    let inspected = child("retired-getter", rejected.path(), &trace);
    assert!(inspected.status.success(), "{}", String::from_utf8_lossy(&inspected.stderr));
    assert!(!trace.exists(), "the retired getter and acquisition must never execute");
}

/// Child entry: the current control makes real calls after admission.
#[test]
fn admission_child() {
    let Ok(mode) = std::env::var(MODE) else { return };
    let path = PathBuf::from(std::env::var_os(LIBRARY).expect("implementation path"));
    if mode == "retired-getter" {
        // SAFETY: Parent supplies a trusted fixture exposing only the old getter.
        let error = unsafe { neocogi_com_host::inspect_plugin_library(path) }.expect_err("retired getter must not be used");
        assert_eq!(error.kind(), neocogi_com_host::PluginLoadErrorKind::FindSymbol);
        return;
    }
    if mode == "inspect" {
        // SAFETY: Parent built immutable metadata with an incompatible header.
        let error = unsafe { neocogi_com_host::inspect_plugin_library(path) }.expect_err("incompatible header must be rejected");
        assert_eq!(error.status(), Some(NC_E_ABI_VERSION));
        assert_eq!(error.kind(), neocogi_com_host::PluginLoadErrorKind::Metadata);
        return;
    }
    // SAFETY: This executable explicitly owns the immutable process host graph.
    let runtime = unsafe { neocogi_com_sdk::RuntimeHandle::try_from_host_api(neocogi_com_host::initialize_process()) }.unwrap();
    // SAFETY: Parent supplies its own trusted native fixture. Incompatible metadata
    // is rejected at its header. Current metadata has complete static backing.
    let plugin = unsafe { runtime.load_plugin_library(path) };
    match mode.as_str() {
        "load" => std::process::exit(RETURNED),
        "current" => {
            let root = plugin.acquire_root::<neocogi_com_sdk::persistence::IObjectChildrenAbi>().unwrap();
            assert_eq!(root.count().unwrap(), 0);
            let error: NcStatus = match root.get(0) {
                Err(error) => error,
                Ok(_) => panic!("empty fixture returned a child"),
            };
            assert_eq!(error, NC_E_OUT_OF_RANGE);
            // This image acquires and promotes the weak token on the loaded
            // implementation's common header.
            let weak = root.downgrade();
            let promoted = weak.upgrade().unwrap().unwrap();
            assert_eq!(root.as_raw(), promoted.as_raw());
            drop(root);
            assert_eq!(promoted.count(), Ok(0));
            drop(promoted);
            assert!(weak.upgrade().unwrap().is_none());
        }
        _ => panic!("unknown ABI admission child mode"),
    }
}
