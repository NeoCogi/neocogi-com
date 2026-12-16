//! A relocated monolith must run without any native NeoCogi library.

use std::{
    path::{Path, PathBuf},
    process::{Command, Output},
};

/// Runs a child command and keeps compiler/loader diagnostics on failure.
fn run(command: &mut Command) -> Output {
    let output = command.output().expect("start Cargo or sample host");
    assert!(
        output.status.success(),
        "{command:?}\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

/// Builds in a separate directory so nested Cargo never waits for the test's lock.
fn cargo(workspace: &Path, target: &Path, arguments: &[&str]) -> Command {
    let mut command = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    command
        .current_dir(workspace)
        .args(arguments)
        .args(["--offline", "--locked", "--target-dir"])
        .arg(target);
    command
}

/// Dynamic cross-builds live in the compatibility driver; this checks the static mode.
#[test]
fn ordinary_cargo_builds_a_relocatable_monolith() {
    let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let builds = tempfile::tempdir().unwrap();
    let target = builds.path();
    let monolith_stage = tempfile::tempdir().unwrap();
    let executable = format!("neocogi-example-com{}", std::env::consts::EXE_SUFFIX);

    // Cargo statically links the plugin's rlib and the runtime into one host.
    // No native plugin export or runtime search directory is required.
    run(&mut cargo(
        &workspace,
        target,
        &[
            "build",
            "-p",
            "neocogi-example-com-host",
            "--bin",
            "neocogi-example-com",
            "--features",
            "monolith",
        ],
    ));
    std::fs::copy(target.join("debug").join(&executable), monolith_stage.path().join(&executable)).unwrap();
    let monolith = run(Command::new(monolith_stage.path().join(executable))
        .env_remove("LD_LIBRARY_PATH")
        .env_remove("DYLD_LIBRARY_PATH"));
    assert_eq!(String::from_utf8(monolith.stdout).unwrap().trim(), "factory object: 44 x 31");
    assert_eq!(std::fs::read_dir(monolith_stage.path()).unwrap().count(), 1);
}
#[cfg(any(all(target_os = "linux", target_env = "gnu"), target_os = "macos", windows))]
#[path = "../support/notification_channel.rs"]
mod notification_channel;

#[cfg(any(all(target_os = "linux", target_env = "gnu"), target_os = "macos", windows))]
mod mixed_persistence {
    use super::{cargo, run};
    use std::{
        path::{Path, PathBuf},
        process::Command,
    };
    use neocogi_com_sdk::{
        ComArc, ComBox, ComObject, IUnknown, NC_E_INVALID_ARG, NC_E_NOT_FOUND, NcValueRef, com_object,
        persistence::{GraphLimits, ObjectFactoryRegistry, restore_arc, restore_arc_with_context, save_arc},
        serialization::{Format, Limits},
    };
    use neocogi_example_com_host::contracts::{ExampleFactoryAbi, ExampleObjectAbi, Extent, ExtentBinding};

    /// The executable can name the two published interfaces and stores their owners.
    #[com_object(persist = "nc.tests.MixedPluginObjects")]
    struct Mixed {
        example: ComArc<ExampleObjectAbi>,
        inline: ComBox<IUnknown>,
        peer_alias: ComArc<IUnknown>,
    }

    /// Its Arc field is first encountered through an inline object.
    #[com_object(ownership = exclusive, persist = "nc.tests.InlinePeer")]
    struct InlinePeer {
        peer: ComArc<IUnknown>,
    }

    /// A separately compiled producer for the private native peer's saved schema.
    #[com_object(persist = "nc.tests.PrivatePeerValue")]
    struct LinkedPeerValue {
        value: u16,
    }

    /// Starts the graph test in a subprocess that owns both pinned native mappings.
    #[test]
    fn restores_private_classes_from_two_independently_loaded_plugins() {
        const EXAMPLE: &str = "NC_COM_TEST_PRIVATE_EXAMPLE";
        const PEER: &str = "NC_COM_TEST_PRIVATE_PEER";
        if let Some(example) = std::env::var_os(EXAMPLE) {
            exercise(Path::new(&example), Path::new(&std::env::var_os(PEER).unwrap()));
            return;
        }

        let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
        let builds = tempfile::tempdir().unwrap();
        let target = builds.path();
        run(&mut cargo(
            &workspace,
            target,
            &[
                "rustc",
                "-p",
                "neocogi-example-com-plugin",
                "--features",
                "dynamic-plugin",
                "--lib",
                "--crate-type",
                "cdylib",
            ],
        ));
        run(&mut cargo(
            &workspace,
            target,
            &[
                "rustc",
                "--manifest-path",
                "tests/com/integration-tests/fixtures/registry-peer/Cargo.toml",
                "--features",
                "dynamic-plugin,private-persistence",
                "--lib",
                "--crate-type",
                "cdylib",
            ],
        ));
        let library = |name: &str| {
            target
                .join("debug")
                .join(format!("{}{name}{}", std::env::consts::DLL_PREFIX, std::env::consts::DLL_SUFFIX))
        };
        let output = run(Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "mixed_persistence::restores_private_classes_from_two_independently_loaded_plugins",
                "--nocapture",
            ])
            .env(EXAMPLE, library("nc_example_com"))
            .env(PEER, library("nc_registry_peer")));
        assert!(String::from_utf8_lossy(&output.stdout).contains("test result: ok. 1 passed"));
    }

    fn exercise(example: &Path, peer: &Path) {
        let runtime = neocogi_com_host::initialize_runtime();
        // SAFETY: the parent built these exact trusted native modules for this test.
        let example = unsafe { runtime.load_plugin_library(example) };
        let peer = unsafe { runtime.load_plugin_library(peer) };
        assert_ne!(example.plugin_id(), peer.plugin_id());
        let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
        registry.register_arc::<Mixed>().unwrap();
        registry.register_box::<InlinePeer>().unwrap();
        registry.register_plugin(&example).unwrap();

        let extent = Extent { width: 19, height: 13 };
        let example_object = example
            .acquire_root::<ExampleFactoryAbi>()
            .unwrap()
            .create(extent, NcValueRef::new(&ExtentBinding::Unobserved).unwrap())
            .into_result()
            .unwrap();
        let example_id = example_object.com_typeid();
        let peer_object = peer.acquire_root_erased().unwrap();
        let peer_id = peer_object.com_typeid();
        assert_ne!(example_id, peer_id);
        let linked_peer = ComArc::<IUnknown>::new(LinkedPeerValue { value: 73 });
        assert_eq!(linked_peer.com_typeid(), peer_id);
        let native_peer = peer_object.try_clone().unwrap();
        let root = ComArc::<IUnknown>::new(Mixed {
            example: example_object.try_clone().unwrap(),
            peer_alias: peer_object.try_clone().unwrap(),
            inline: ComBox::new(InlinePeer { peer: peer_object }),
        });
        let limits = GraphLimits::default();
        let binary = neocogi_com_serialization::ncb::format(Limits::default());
        assert_eq!(save_arc(&binary, &registry, &root, limits), Err(NC_E_NOT_FOUND));
        registry.register_plugin(&peer).unwrap();
        assert_eq!(registry.register_plugin(&peer), Err(NC_E_INVALID_ARG));

        let json = Format::new(neocogi_com_serialization::json::factory(), Limits::default());
        for format in [binary, json] {
            // The native peer's registered reader also admits an equivalent
            // catalog from the test executable, with different table addresses.
            let linked_bytes = save_arc(&format, &registry, &linked_peer, limits).unwrap();
            assert_eq!(linked_bytes, save_arc(&format, &registry, &native_peer, limits).unwrap());
            let native_copy = restore_arc::<IUnknown>(&format, &registry, &linked_bytes, limits).unwrap();
            assert_eq!(native_copy.com_typeid(), peer_id);
            assert_eq!(save_arc(&format, &registry, &native_copy, limits).unwrap(), linked_bytes);
            // The saved extent is shared by both loads. Each live observer
            // must see only the instance restored with its own context.
            let saved = save_arc(&format, &registry, &example_object, limits).unwrap();
            let load = || {
                let (observer, messages) = super::notification_channel::channel();
                let context = observer.query::<IUnknown>().unwrap();
                let object = restore_arc_with_context::<ExampleObjectAbi>(&format, &registry, &saved, Some(&context), limits).unwrap();
                assert_eq!(object.extent(), extent);
                assert_eq!(save_arc(&format, &registry, &object, limits).unwrap(), saved);
                (object, messages)
            };
            let (left, left_messages) = load();
            let (right, right_messages) = load();
            left.resize(Extent { width: 11, height: 22 }).into_result().unwrap();
            assert!(left_messages.try_recv().unwrap().source.same_object(&left.downgrade()));
            assert!(right_messages.try_recv().is_err());
            right.resize(Extent { width: 33, height: 44 }).into_result().unwrap();
            assert!(right_messages.try_recv().unwrap().source.same_object(&right.downgrade()));
            assert!(left_messages.try_recv().is_err());

            let bytes = save_arc(&format, &registry, &root, limits).unwrap();
            let restored = restore_arc::<IUnknown>(&format, &registry, &bytes, limits).unwrap();
            // SAFETY: the shared root was produced by the exact registered Mixed reader.
            let value = unsafe { Mixed::borrow_abi_ref(core::ptr::NonNull::new(restored.as_raw().object).unwrap()) }.unwrap();
            let allocation = core::ptr::NonNull::new(value.inline.as_raw().object).unwrap();
            // SAFETY: the InlinePeer reader produced the unique nested owner.
            let inline = unsafe { InlinePeer::borrow_abi_ref(allocation) }.unwrap();
            assert_eq!(value.example.extent(), extent);
            assert_eq!(value.example.com_typeid(), example_id);
            assert_eq!(inline.peer.com_typeid(), peer_id);
            assert!(inline.peer.as_com_ref().same_object(value.peer_alias.as_com_ref()));
            assert_eq!(save_arc(&format, &registry, &restored, limits).unwrap(), bytes);
        }
    }
}
