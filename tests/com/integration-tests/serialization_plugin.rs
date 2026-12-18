//! The production thin shim exposes the same factories and diagnostics as static linking.
use std::{path::Path, process::Command};
use neocogi_com_sdk::{ComSerialize, ComDeserialize, NcCopyFromBufferOffset, NcStatus, NC_E_INVALID_ARG, NC_E_NOINTERFACE, NC_E_OUT_OF_MEMORY};
use neocogi_com_sdk::serialization::{ISerializationPluginAbi, Format, Limits};

#[path = "support/allocation_probe.rs"]
mod allocation_probe;
#[path = "../../../crates/serialization/tests/support/json_numbers.rs"]
mod json_numbers;

/// Isolate each call so a regression to an aborting allocation identifies the failing operation.
#[test]
fn static_plugin_recovers_from_allocation_refusal() {
    const CASE: &str = "NC_TEST_SERIALIZATION_REFUSAL";
    if let Ok(case) = std::env::var(CASE) {
        exercise_refusal(&case);
        return;
    }
    for case in ["acquire", "default", "ncb", "json", "json-graph", "session", "unknown", "offset", "utf8"] {
        let child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "static_plugin_recovers_from_allocation_refusal", "--nocapture"])
            .env(CASE, case)
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&child.stdout);
        assert!(
            child.status.success() && stdout.contains("test result: ok. 1 passed"),
            "{case}: {}\n{stdout}\n{}",
            child.status,
            String::from_utf8_lossy(&child.stderr)
        );
    }
}

/// Refuse only the selected call's first allocation, then retry with the same binding or owner.
fn exercise_refusal(case: &str) {
    let runtime = neocogi_com_host::initialize_runtime();
    // SAFETY: The linked descriptor and all its code live for the lifetime of this child.
    let plugin = unsafe { runtime.register_plugin_descriptor(neocogi_com_serialization::plugin_descriptor()) }.unwrap();
    let bound = plugin.bind_root::<ISerializationPluginAbi>().unwrap();
    if case == "acquire" {
        retry_after_refusal(|| bound.acquire());
        return;
    }
    let root = bound.acquire().unwrap();
    match case {
        "default" => retry_after_refusal(|| root.default_format().into_result()),
        "ncb" | "json" | "json-graph" => retry_after_refusal(|| root.format(NcCopyFromBufferOffset::new(0, case.as_bytes())).into_result()),
        "session" => {
            let ncb = root.default_format().into_result().unwrap();
            retry_after_refusal(|| ncb.create_serializer(32, 1, 1, 1).into_result());
        }
        _ => {
            let (offset, name, expected) = match case {
                "unknown" => (0, b"unknown".as_slice(), NC_E_NOINTERFACE),
                "offset" => (1, b"ncb".as_slice(), NC_E_INVALID_ARG),
                "utf8" => (0, b"\xff".as_slice(), NC_E_INVALID_ARG),
                _ => panic!("unknown test case {case}"),
            };
            let probe = allocation_probe::Probe::start(Some(1));
            let result = root.format(NcCopyFromBufferOffset::new(offset, name));
            assert_eq!(probe.finish().attempts, 0);
            assert_eq!(result.into_result().unwrap_err(), expected);
        }
    }
}

/// Only the retry may return an owner. Disable injection before any assertion can allocate.
fn retry_after_refusal<T>(call: impl Fn() -> Result<T, NcStatus>) {
    let probe = allocation_probe::Probe::start(Some(1));
    let result = call();
    assert_eq!(probe.finish().denied, 1);
    assert_eq!(result.err(), Some(NC_E_OUT_OF_MEMORY));
    call().unwrap();
}

/// Application-owned state never crosses the native boundary as Rust storage.
#[derive(Debug, PartialEq, ComSerialize, ComDeserialize)]
struct State {
    count: u32,
    label: String,
    active: bool,
    /// Functional float serialization must survive target Debug stripping.
    weight: f64,
}

/// Tells the child harness to load the exact deployed library from the parent.
const STAGED_PLUGIN: &str = "NC_TEST_STAGED_SERIALIZATION_PLUGIN";

/// Stages the real deployment artifact and loads it from a fresh host process.
#[test]
fn native_shim_supplies_formats_and_failure_details() {
    if let Some(path) = std::env::var_os(STAGED_PLUGIN) {
        exercise_staged_plugin(Path::new(&path));
        return;
    }

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let stage = tempfile::tempdir().unwrap();
    let build = Command::new("rustup")
        .args(["run", "nightly", "cargo", "xtask", "stage-serialization"])
        .arg(stage.path())
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(build.status.success(), "{}", String::from_utf8_lossy(&build.stderr));

    let filename = format!("{}nc-serialization{}", std::env::consts::DLL_PREFIX, std::env::consts::DLL_SUFFIX);
    let artifact = stage.path().join(filename);
    assert!(artifact.is_file(), "expected deployed plugin at {}", artifact.display());
    // The child owns the loaded library until it exits, so Windows can also
    // delete the staging directory after the native host has finished.
    let host = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "native_shim_supplies_formats_and_failure_details", "--nocapture"])
        .env(STAGED_PLUGIN, &artifact)
        .output()
        .unwrap();
    assert!(
        host.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&host.stdout),
        String::from_utf8_lossy(&host.stderr)
    );
    assert!(String::from_utf8_lossy(&host.stdout).contains("test result: ok. 1 passed"));
    stage.close().unwrap();
}

/// Acquires the built-in formats, exercises calls, and copies back diagnostics.
fn exercise_staged_plugin(artifact: &Path) {
    let runtime = neocogi_com_host::initialize_runtime();
    // SAFETY: The parent stages a trusted local build of the production plugin.
    let plugin = unsafe { runtime.load_plugin_library(artifact) };
    let root = plugin.acquire_root::<ISerializationPluginAbi>().unwrap();
    let value = State {
        count: 42,
        label: "across the ABI".into(),
        active: true,
        weight: 0.125,
    };
    for name in ["ncb", "json", "json-graph"] {
        let format = Format::new(
            root.format(NcCopyFromBufferOffset::new(0, name.as_bytes())).into_result().unwrap(),
            Limits::default(),
        );
        let bytes = format.serialize(&value).unwrap();
        assert_eq!(format.deserialize::<State>(&bytes).unwrap(), value);
        persistence_round_trip(&runtime, &format);
        if name == "json-graph" {
            reject_invalid_assembly(&format);
        }
        if name == "json" {
            let error = format.deserialize::<State>(br#"{"count":true,"label":"bad","active":true}"#).unwrap_err();
            assert_eq!(error.path, "$.count");
            assert!(error.message.contains("u32"));
            let error = format.deserialize::<State>("{\n \"name\": \"é\",\n \"bad\": ]\n}".as_bytes()).unwrap_err();
            assert_eq!(error.byte_offset, Some(25));
            assert_eq!((error.line, error.column), (Some(3), Some(9)));
            json_numbers::assert_json_numbers(&format);
            compare_json_grammar(&format);
        }
    }
    let default = Format::new(root.default_format().into_result().unwrap(), Limits::default());
    assert!(default.serialize(&value).unwrap().starts_with(b"NCB\x01"));
}

/// A bad order aborts the exclusive session before it publishes bytes.
fn reject_invalid_assembly(format: &Format) {
    use neocogi_com_sdk::{NC_E_INVALID_ARG, NcCopyFromBufferOffset};
    use neocogi_com_sdk::serialization::{ISerializationOutputAbi, ISerializationSequenceAssemblyAbi};

    for (order, deferred) in [(&[0, 0][..], false), (&[0, 2], false), (&[0], false), (&[0, 1], true)] {
        let mut serializer = format.serializer().unwrap();
        assert!(
            serializer
                .query_mut::<ISerializationSequenceAssemblyAbi>()
                .unwrap()
                .begin_sequence_assembly(false, false)
                .into_result()
                .unwrap()
        );
        serializer.as_com_mut().serialize_u32(100).into_result().unwrap();
        if deferred {
            serializer
                .query_mut::<ISerializationSequenceAssemblyAbi>()
                .unwrap()
                .serialize_deferred_u32(0)
                .into_result()
                .unwrap();
        } else {
            serializer.as_com_mut().serialize_u32(200).into_result().unwrap();
        }
        let mut assembly = serializer.query_mut::<ISerializationSequenceAssemblyAbi>().unwrap();
        assert_eq!(
            assembly.end_sequence_assembly(NcCopyFromBufferOffset::new(0, order), NcCopyFromBufferOffset::new(0, &[])),
            neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG)
        );
        assert_eq!(serializer.as_com_mut().finish(), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
        assert!(serializer.query_ref::<ISerializationOutputAbi>().unwrap().byte_len().into_result().is_err());
    }
}

/// Exercises the graph API using the format from the independently loaded codec.
fn persistence_round_trip(runtime: &neocogi_com_sdk::RuntimeHandle, format: &Format) {
    use neocogi_com_sdk::{ComArc, IUnknown};
    use neocogi_com_sdk::persistence::{GraphLimits, ObjectFactoryRegistry, restore_arc, save_arc};
    let value = ComArc::<IUnknown>::new(Persistent { values: [1, 2, 3] });
    let mut registry = ObjectFactoryRegistry::new(runtime).unwrap();
    registry.register_arc::<Persistent>().unwrap();
    let limits = GraphLimits::default();
    let bytes = save_arc(format, &registry, &value, limits).unwrap();
    let restored = restore_arc::<IUnknown>(format, &registry, &bytes, limits).unwrap();
    assert_eq!(restored.com_typeid(), value.com_typeid());
    assert_eq!(save_arc(format, &registry, &restored, limits).unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(restore_arc::<IUnknown>(format, &registry, &bytes[..end], limits).is_err());
    }
    let mut trailing = bytes;
    trailing.push(b'0');
    assert!(restore_arc::<IUnknown>(format, &registry, &trailing, limits).is_err());
}

/// Concrete application values crossing the independently loaded codec.
#[neocogi_com_sdk::com_object(persist = "nc.tests.LoadedSerialization")]
struct Persistent {
    values: [u8; 3],
}

/// The unpublished test owner already uses serde_json for Cargo messages. Use it
/// as an independent syntax oracle over byte mutations, without linking it into
/// either production crate. This corpus avoids intentional range/duplicate-key
/// policy differences and exercises the actual parser inside the loaded library.
fn compare_json_grammar(format: &Format) {
    use neocogi_com_sdk::serialization::ISerializationDiagnosticsAbi;
    let original = "[true,false,null,17,-2,0.5,\"é\\n\",{\"nested\":[0,1]}]".as_bytes();
    let mut bytes = original.to_vec();
    for index in 0..bytes.len() {
        for replacement in 0..=127 {
            bytes[index] = replacement;
            let expected = serde_json::from_slice::<serde_json::Value>(&bytes).is_ok();
            let source = format.deserializer(&bytes).unwrap();
            let diagnostic = source.query_ref::<ISerializationDiagnosticsAbi>().unwrap();
            let accepted = diagnostic.metadata().into_result().is_err();
            assert_eq!(accepted, expected, "position {index}, byte {replacement}: {:?}", bytes);
        }
        bytes[index] = original[index];
    }
}
