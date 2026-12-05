//! Native admission rejects older ABI records before calling acquisition.
#![cfg(any(unix, windows))]

use std::{
    path::{Path, PathBuf},
    process::{Command, Output},
};
use neocogi_com_sdk::{NcStatus, NC_E_ABI_VERSION, NC_E_OUT_OF_RANGE};

#[path = "fixtures/legacy-bootstrap/src/preceding_v4.rs"]
mod preceding_v4;

#[path = "fixtures/legacy-bootstrap/src/previous_v4.rs"]
mod previous_v4;

#[path = "fixtures/legacy-bootstrap/src/registered_v4.rs"]
mod registered_v4;

/// A real generated adapter makes entry into authored acquisition observable.
mod host_admission {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use neocogi_com_sdk::{ComArc, IUnknown, NcStatus, RuntimeHandle, NC_E_CLOSED};

    /// Counts only calls that pass generated host admission.
    pub static CALLS: AtomicUsize = AtomicUsize::new(0);

    /// Fails normally after admission; no synthetic object or retained runtime is needed.
    #[neocogi_com_sdk::plugin(name = "nc.tests.v2_host_admission")]
    fn acquire(_runtime: RuntimeHandle) -> Result<ComArc<IUnknown>, NcStatus> {
        CALLS.fetch_add(1, Ordering::SeqCst);
        Err(NC_E_CLOSED)
    }
}

/// Only these fields are readable when the host advertises an unsupported ABI.
/// No child pointers or callback storage accompany this prefix.
#[repr(C)]
struct RejectedHostPrefix {
    /// Advertised full record size; unsupported versions must still stop at the prefix.
    size: usize,
    /// ABI header words, including historical version pairs.
    words: [u32; 2],
}

/// The previous draft used these same fixed prefixes with a different marker.
/// Exercise both directions with just the storage a rejected reader may inspect.
#[test]
fn typed_call_cutover_rejects_the_previous_draft_in_both_directions() {
    use neocogi_com_sdk::{NC_COM_ABI_MAGIC, NC_COM_ABI_VERSION, NcHostApi, NC_OK};
    const PREVIOUS: u32 = 0x4e43_415a;
    fn previous_descriptor(header: &[u32; 2]) -> NcStatus {
        if header == &[PREVIOUS, 4] { NC_OK } else { NC_E_ABI_VERSION }
    }
    fn previous_host(header: &RejectedHostPrefix) -> NcStatus {
        if header.size != core::mem::size_of::<NcHostApi>() {
            return NC_E_ABI_VERSION;
        }
        previous_descriptor(&header.words)
    }

    let old = RejectedHostPrefix {
        size: core::mem::size_of::<NcHostApi>(),
        words: [PREVIOUS, 4],
    };
    assert_eq!(previous_host(&old), NC_OK);
    assert_eq!(previous_descriptor(&old.words), NC_OK);
    // SAFETY: each rejection reads only the available fixed prefix.
    unsafe {
        assert_eq!(neocogi_com_sdk::validate_host_api(core::ptr::from_ref(&old).cast()), NC_E_ABI_VERSION);
        assert_eq!(neocogi_com_sdk::validate_plugin_descriptor(old.words.as_ptr().cast()), NC_E_ABI_VERSION);
    }
    let current = neocogi_com_host::initialize_process();
    let host = RejectedHostPrefix {
        size: current.size,
        words: [current.abi_magic, current.abi_version],
    };
    assert_eq!(host.words, [NC_COM_ABI_MAGIC, NC_COM_ABI_VERSION]);
    let descriptor = host_admission::plugin_descriptor();
    assert_eq!(previous_host(&host), NC_E_ABI_VERSION);
    assert_eq!(previous_descriptor(&[descriptor.abi_magic, descriptor.abi_version]), NC_E_ABI_VERSION);
}

/// Old host records are rejected before children or authored code.
#[test]
fn retired_host_prefixes_are_rejected_before_authored_acquisition() {
    use std::sync::atomic::Ordering;
    use neocogi_com_sdk::{NcHostApi, NC_COM_ABI_MAGIC, NC_E_CLOSED, NC_OK};
    let descriptor = host_admission::plugin_descriptor();
    let acquire = descriptor.acquire.unwrap();
    host_admission::CALLS.store(0, Ordering::SeqCst);
    for words in [
        [1, 18],
        [2, 19],
        [3, 21],
        [3, 22],
        [4, 21],
        [4, 22],
        [4, 23],
        [24, 0],
        [0x4e43_4f4d, 4],
        [0x4e43_4f4d, 5],
        [previous_v4::PREVIOUS_MAGIC, previous_v4::PREVIOUS_VERSION],
        [registered_v4::MAGIC, registered_v4::VERSION],
        [preceding_v4::MAGIC, preceding_v4::VERSION],
        [0x4e43_4155, 4], // NCAU took nullable persistence borrows by value.
        [0x4e43_4156, 4], // NCAV preceded typed generated owner results.
        [0x4e43_4157, 4], // NCAW preceded tagged optional interface slots.
        [0x4e43_4158, 4], // NCAX used a tagged optional persistence children slot.
        [0x4e43_4159, 4], // NCAY checked generated borrows and used tagged optional interfaces.
        [0x4e43_415a, 4], // NCAZ used checked boxed inputs and unbound factory acquisition.
        [NC_COM_ABI_MAGIC, 5],
        [NC_COM_ABI_MAGIC, 24],
    ] {
        let prefix = RejectedHostPrefix {
            size: core::mem::size_of::<NcHostApi>(),
            words,
        };
        // SAFETY: An unsupported host needs only its aligned readable ABI prefix.
        let status = unsafe { neocogi_com_sdk::validate_host_api(core::ptr::from_ref(&prefix).cast()) };
        assert_eq!(status, NC_E_ABI_VERSION);
        assert_eq!(host_admission::CALLS.load(Ordering::SeqCst), 0);
    }
    let previous = RejectedHostPrefix {
        size: core::mem::size_of::<NcHostApi>(),
        words: [previous_v4::PREVIOUS_MAGIC, previous_v4::PREVIOUS_VERSION],
    };
    assert_eq!(unsafe { previous_v4::read_host_prefix(core::ptr::from_ref(&previous).cast()) }, NC_OK);
    let host = neocogi_com_host::initialize_process();
    // SAFETY: The frozen readers receive the stable current prefixes and stop
    // on the draft marker before reading any old-layout field.
    assert_eq!(unsafe { previous_v4::read_host_prefix(core::ptr::from_ref(host).cast()) }, NC_E_ABI_VERSION);
    assert_eq!(
        unsafe { previous_v4::read_descriptor_prefix(core::ptr::from_ref(descriptor).cast()) },
        NC_E_ABI_VERSION
    );
    assert_eq!(unsafe { previous_v4::read_descriptor_prefix(previous.words.as_ptr()) }, NC_OK);
    let registered = RejectedHostPrefix {
        size: core::mem::size_of::<NcHostApi>(),
        words: [registered_v4::MAGIC, registered_v4::VERSION],
    };
    // SAFETY: all inputs provide the aligned, readable prefixes requested by the frozen reader.
    unsafe {
        assert_eq!(registered_v4::read_host_prefix(core::ptr::from_ref(&registered).cast()), NC_OK);
        assert_eq!(registered_v4::read_descriptor_prefix(registered.words.as_ptr()), NC_OK);
        assert_eq!(registered_v4::read_host_prefix(core::ptr::from_ref(host).cast()), NC_E_ABI_VERSION);
        assert_eq!(registered_v4::read_descriptor_prefix(core::ptr::from_ref(descriptor).cast()), NC_E_ABI_VERSION);
    }
    let preceding = RejectedHostPrefix {
        size: core::mem::size_of::<NcHostApi>(),
        words: [preceding_v4::MAGIC, preceding_v4::VERSION],
    };
    // SAFETY: All arguments expose the stable prefixes checked by the reader.
    unsafe {
        assert_eq!(preceding_v4::read_host_prefix(core::ptr::from_ref(&preceding).cast()), NC_OK);
        assert_eq!(preceding_v4::read_descriptor_prefix(preceding.words.as_ptr()), NC_OK);
        assert_eq!(preceding_v4::read_host_prefix(core::ptr::from_ref(host).cast()), NC_E_ABI_VERSION);
        assert_eq!(preceding_v4::read_descriptor_prefix(core::ptr::from_ref(descriptor).cast()), NC_E_ABI_VERSION);
    }
    // SAFETY: This test executable retains the selected complete process host.
    let result = unsafe { acquire(host) };
    assert_eq!(unsafe { result.try_into_raw_owner(descriptor.root_factory) }.unwrap_err(), NC_E_CLOSED);
    assert_eq!(host_admission::CALLS.load(Ordering::SeqCst), 1);
}

/// Explicit subprocess operation; absent during the ordinary child-harness case.
const MODE: &str = "NC_GENERATION_CHILD_MODE";
/// Trusted fixture path chosen by the parent from Cargo's reported artifact.
const LIBRARY: &str = "NC_GENERATION_LIBRARY";
/// Detects any invocation of the retired callback; current bootstrap writes too.
const MARKER: &str = "NC_GENERATION_BOOTSTRAP_MARKER";
/// A required load returning would violate the mandatory failure contract.
const RETURNED: i32 = 97;

/// Stage a distinct implementation mapping before rebuilding the other feature mode.
fn implementation(features: Option<&str>) -> tempfile::TempDir {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let manifest = root.join("tests/com/integration-tests/fixtures/legacy-bootstrap/Cargo.toml");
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
    let output = command.output().expect("build generation fixture");
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let filename = format!("{}nc_legacy_bootstrap_fixture{}", std::env::consts::DLL_PREFIX, std::env::consts::DLL_SUFFIX);
    let expected = manifest.canonicalize().unwrap();
    let artifact = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|record| {
            record["reason"] == "compiler-artifact"
                && record["target"]["name"] == "nc_legacy_bootstrap_fixture"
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
fn child(mode: &str, stage: &Path, marker: &Path) -> Output {
    let filename = format!("{}nc_legacy_bootstrap_fixture{}", std::env::consts::DLL_PREFIX, std::env::consts::DLL_SUFFIX);
    Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "generation_child", "--nocapture"])
        .env(MODE, mode)
        .env(LIBRARY, stage.join(filename))
        .env(MARKER, marker)
        .output()
        .expect("run generation subprocess")
}

/// The old signature cannot pass merely by advertising a matching factory IID.
#[test]
fn retired_bootstrap_is_rejected_before_its_callback() {
    let current = implementation(Some("current,dynamic-plugin"));
    for features in [None, Some("legacy-unified"), Some("previous-v4"), Some("registered-v4"), Some("preceding-v4")] {
        let legacy = implementation(features);
        let marker = legacy.path().join("bootstrap.marker");
        let inspection = child("inspect", legacy.path(), &marker);
        assert!(inspection.status.success(), "{}", String::from_utf8_lossy(&inspection.stderr));
        assert!(!marker.exists(), "inspection invoked the retired callback");
        let load = child("load", legacy.path(), &marker);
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
        assert!(!marker.exists(), "mandatory loading invoked the retired callback");
    }
    let marker = current.path().join("bootstrap.marker");
    let accepted = child("current", current.path(), &marker);
    assert!(accepted.status.success(), "{}", String::from_utf8_lossy(&accepted.stderr));
    assert_eq!(std::fs::read(marker).unwrap(), b"current", "current callback must actually execute");
}

/// Native lookup never falls back to an ABI v1 getter.
#[test]
fn abi_v1_discovery_is_rejected_without_bootstrap() {
    let legacy = implementation(Some("legacy-symbol"));
    let marker = legacy.path().join("v1-bootstrap.marker");
    let inspected = child("v1-symbol", legacy.path(), &marker);
    assert!(inspected.status.success(), "{}", String::from_utf8_lossy(&inspected.stderr));
    assert!(!marker.exists(), "ABI v1 bootstrap must never execute");
}

/// Published ABI-v2 discovery is never used as a fallback for the new family.
#[test]
fn abi_v2_discovery_is_rejected_without_bootstrap() {
    let legacy = implementation(Some("legacy-v2-symbol"));
    let marker = legacy.path().join("v2-bootstrap.marker");
    let inspected = child("v2-symbol", legacy.path(), &marker);
    assert!(inspected.status.success(), "{}", String::from_utf8_lossy(&inspected.stderr));
    assert!(!marker.exists(), "ABI-v2 bootstrap must never execute");
}

/// Native lookup never falls back to an ABI v3 getter.
#[test]
fn abi_v3_discovery_is_rejected_without_bootstrap() {
    let legacy = implementation(Some("legacy-v3-symbol"));
    let marker = legacy.path().join("v3-bootstrap.marker");
    let inspected = child("v3-symbol", legacy.path(), &marker);
    assert!(inspected.status.success(), "{}", String::from_utf8_lossy(&inspected.stderr));
    assert!(!marker.exists(), "the ABI-v3 acquisition callback must remain uncalled");
}

/// The former WIP ABI v4 getter remains a distinct, retired export.
#[test]
fn abi_v4_discovery_is_rejected_without_bootstrap() {
    let legacy = implementation(Some("legacy-v4-symbol"));
    let marker = legacy.path().join("v4-bootstrap.marker");
    let inspected = child("v4-symbol", legacy.path(), &marker);
    assert!(inspected.status.success(), "{}", String::from_utf8_lossy(&inspected.stderr));
    assert!(!marker.exists(), "the ABI-v4 acquisition callback must remain uncalled");
}

/// Child entry: the current control makes real calls after admission.
#[test]
fn generation_child() {
    let Ok(mode) = std::env::var(MODE) else { return };
    let path = PathBuf::from(std::env::var_os(LIBRARY).expect("implementation path"));
    if matches!(mode.as_str(), "v1-symbol" | "v2-symbol" | "v3-symbol" | "v4-symbol") {
        // SAFETY: Parent supplies a trusted fixture exposing only the old getter.
        let error = unsafe { neocogi_com_host::inspect_plugin_library(path) }.expect_err("retired getter must not be used");
        assert_eq!(error.kind(), neocogi_com_host::PluginLoadErrorKind::FindSymbol);
        return;
    }
    if mode == "inspect" {
        // SAFETY: Parent built immutable legacy metadata with a readable prefix.
        let error = unsafe { neocogi_com_host::inspect_plugin_library(path) }.expect_err("legacy ABI must be rejected");
        assert_eq!(error.status(), Some(NC_E_ABI_VERSION));
        assert_eq!(error.kind(), neocogi_com_host::PluginLoadErrorKind::Metadata);
        return;
    }
    // SAFETY: This executable explicitly owns the immutable process host graph.
    let runtime = unsafe { neocogi_com_sdk::RuntimeHandle::try_from_host_api(neocogi_com_host::initialize_process()) }.unwrap();
    // SAFETY: Parent supplies its own trusted native fixture. Old metadata is
    // admitted only by its prefix; current metadata has complete static backing.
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
        _ => panic!("unknown generation child mode"),
    }
}
