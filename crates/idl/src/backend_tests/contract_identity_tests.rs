//! Independently emitted contracts negotiate names and exact signatures without versions.

use std::{fs, path::Path, process::Command};
use super::{name_ownership_tests::run_consumers_with_files, test_consumer::Consumer};
use crate::{generate::RustModulePaths, ResolvedModules};

/// Resolves a value dependency and its callable consumer with stable logical names.
fn graph(value: &str, interface: &str) -> ResolvedModules {
    crate::resolve_modules(vec![
        crate::parse_module(Path::new("proof/units.ncidl"), value).unwrap(),
        crate::parse_module(
            Path::new("proof/clock.ncidl"),
            &format!("extern proof.units; use proof.units::Duration; {interface}"),
        )
        .unwrap(),
    ])
    .unwrap()
}

/// Each peer owns different Rust definitions while retaining its resolved contract bytes.
fn peer(name: &str, graph: &ResolvedModules) -> String {
    let mut paths = RustModulePaths::default();
    for module in ["units", "clock"] {
        paths
            .insert(&format!("proof.{module}"), &format!("identity_consumer::{name}::{module}"))
            .unwrap();
    }
    let mut source = format!("pub mod {name} {{\n");
    for module in ["units", "clock"] {
        let generated = crate::generate::generate_rust_with_paths(graph, &format!("proof.{module}"), &paths).unwrap();
        source.push_str(&format!("pub mod {module} {{\n{generated}\n}}\n"));
    }
    source.push_str("}\n");
    source
}

/// Explicit overrides and unannotated peers make real calls.
/// Transitive same-layout edits reject by SHA; distinct semantic names reject by IID.
#[test]
fn versionless_peers_negotiate_exact_transitive_contracts() {
    let value = "struct Duration { ticks: u32 }";
    let interface = "interface Clock { fn read(&self) -> Duration; }";
    let plain = graph(value, interface);
    let iid = plain.module("proof.clock").unwrap().declaration("Clock").unwrap().id;
    let explicit = graph(value, &format!("#[id(\"{iid}\")] {interface}"));
    let changed = graph("struct Duration { milliseconds: u32 }", interface);
    let renamed = graph(value, "interface ClockMilliseconds { fn read(&self) -> Duration; }");
    let mut source = "extern crate self as identity_consumer;\n".to_owned();
    for (name, graph) in [("plain", plain), ("explicit", explicit), ("changed", changed), ("renamed", renamed)] {
        source.push_str(&peer(name, &graph));
    }
    source.push_str(
        r#"
        use neocogi_com_sdk::{ComInterface, NcAbiDigest, NcInterfaceId, NcStatus, NC_E_ABI_VERSION, NC_E_NOINTERFACE};
        #[neocogi_com_sdk::com_object(plain::clock::Clock)]
        struct Clock;
        impl plain::clock::Clock for Clock {
            fn read(&self) -> plain::units::Duration {
                plain::units::Duration { ticks: 41 }
            }
        }
        #[neocogi_com_sdk::com_object(changed::clock::Clock)]
        struct ChangedClock;
        impl changed::clock::Clock for ChangedClock {
            fn read(&self) -> changed::units::Duration {
                changed::units::Duration { milliseconds: 42 }
            }
        }
        #[neocogi_com_sdk::com_object(renamed::clock::ClockMilliseconds)]
        struct MillisecondClock;
        impl renamed::clock::ClockMilliseconds for MillisecondClock {
            fn read(&self) -> renamed::units::Duration {
                renamed::units::Duration { ticks: 43 }
            }
        }
        #[test]
        fn exact_identity_calls() {
            let root = ::neocogi_com_sdk::ComArc::<::neocogi_com_sdk::IUnknown>::new(Clock);
            let peer = root.query::<explicit::clock::ClockAbi>().unwrap();
            assert_eq!(peer.read().ticks, 41);
            assert_eq!(root.query::<plain::clock::ClockAbi>().unwrap().read().ticks, 41);

            let identity = explicit::clock::ClockAbi::INTERFACE_ID;
            assert_eq!(identity, plain::clock::ClockAbi::INTERFACE_ID);
            assert_eq!(explicit::clock::ClockAbi::INTERFACE_CHAIN, [identity]);
            let reflected = explicit::clock::ClockAbi::IDL_INTERFACE.identity;
            assert_eq!(identity, NcInterfaceId::new(reflected.iid, NcAbiDigest::from_static(reflected.abi_signature)));
            // SAFETY: the queried owner keeps its exact vtable and identity live.
            let actual = unsafe { *(*peer.as_raw().vtable).unknown.interface_id };
            assert_eq!(identity, actual);

            assert_eq!(plain::clock::ClockAbi::INTERFACE_ID.iid, changed::clock::ClockAbi::INTERFACE_ID.iid);
            assert_ne!(plain::clock::ClockAbi::INTERFACE_ID.abi_signature, changed::clock::ClockAbi::INTERFACE_ID.abi_signature);
            assert!(matches!(root.query::<changed::clock::ClockAbi>(), Err(NC_E_ABI_VERSION)));
            assert!(matches!(root.query::<renamed::clock::ClockMillisecondsAbi>(), Err(NC_E_NOINTERFACE)));
            let changed = ::neocogi_com_sdk::ComArc::<::neocogi_com_sdk::IUnknown>::new(ChangedClock);
            assert_eq!(changed.query::<changed::clock::ClockAbi>().unwrap().read().milliseconds, 42);
            assert!(matches!(changed.query::<plain::clock::ClockAbi>(), Err(NC_E_ABI_VERSION)));
            let renamed = ::neocogi_com_sdk::ComArc::<::neocogi_com_sdk::IUnknown>::new(MillisecondClock);
            assert_eq!(renamed.query::<renamed::clock::ClockMillisecondsAbi>().unwrap().read().ticks, 43);
            assert!(matches!(renamed.query::<plain::clock::ClockAbi>(), Err(NC_E_NOINTERFACE)));
        }
    "#,
    );
    run_consumers_with_files(
        Consumer::new("versionless-identity-consumer"),
        [("independent contracts".to_owned(), source)],
        &[],
        &["exact_identity_calls"],
    );
}

/// Both Cargo build routes reject retired attributes before emitting bindings.
/// Reusing one scratch consumer bounds disk usage; the build script changes between routes.
#[test]
fn cargo_build_apis_reject_numbered_declarations() {
    let consumer = Consumer::new("identity-number-consumer");
    let root = consumer.directory.path();
    let manifest = root.join("Cargo.toml");
    let mut source = fs::read_to_string(&manifest).unwrap();
    source.push_str(&format!(
        "[build-dependencies]\nneocogi-idl={{path={:?}}}\n",
        Path::new(env!("CARGO_MANIFEST_DIR"))
    ));
    // The owned-module route requires the canonical links name; SharedSources
    // ignores package ownership and uses its explicitly supplied Rust location.
    source = source.replace(
        "[package]\n",
        &format!("[package]\nlinks={:?}\n", crate::cargo::contract_links_name("proof.numbers")),
    );
    fs::write(manifest, source).unwrap();
    fs::create_dir_all(root.join("schemas/proof")).unwrap();
    for (build, attribute) in [
        (
            r#"neocogi_idl::cargo::Module::new("schemas", "proof/numbers.ncidl").rust_path("identity_number_consumer::contract")"#,
            "#[version(1)]",
        ),
        (
            r#"neocogi_idl::cargo::SharedSources::new("schemas").module("proof.numbers", "identity_number_consumer::contract")"#,
            r#"#[id(7, "9be73186-f123-47bc-8140-4a57825eeb21")]"#,
        ),
    ] {
        fs::write(root.join("schemas/proof/numbers.ncidl"), format!("{attribute} interface Reader {{}}")).unwrap();
        fs::write(
            root.join("build.rs"),
            format!("fn main() {{ if let Err(e) = {build}.build() {{ panic!(\"{{e}}\"); }} }}"),
        )
        .unwrap();
        let output = Command::new("cargo")
            .args(["check", "--offline", "--manifest-path"])
            .arg(root.join("Cargo.toml"))
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{build}");
        assert!(stderr.contains("error[EIDL001]") && stderr.contains("proof/numbers.ncidl:"), "{stderr}");
        assert!(stderr.contains(attribute), "{stderr}");
    }
}
