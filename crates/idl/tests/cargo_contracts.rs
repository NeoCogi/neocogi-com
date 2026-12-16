//! Real Cargo metadata exchange must distinguish every accepted logical module name.

use std::{fs, path::Path, process::Command};
use neocogi_idl::cargo::contract_links_name;

#[path = "../src/backend_tests/fixture_target.rs"]
mod fixture_target;

/// Encoded Cargo keys preserve separators and case even after Cargo uppercases them.
#[test]
fn contract_owner_names_round_trip_without_normalization_collisions() {
    let names = ["a_b.c", "a.b_c", "Case.same", "case.same", "_a.b2", "a._b2"];
    let mut keys = std::collections::BTreeSet::new();
    for module in names {
        let key = contract_links_name(module);
        assert!(keys.insert(key.to_ascii_uppercase()), "distinct DEP_* owner for {module}");
        let bytes = key
            .strip_prefix("nc_contract_")
            .unwrap()
            .as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(String::from_utf8(bytes).unwrap(), module);
    }
}

/// Independently built contracts compose through their build scripts, including names
/// that formerly collided before Cargo ran, plus case-only DEP_* names. Generated
/// copied-value codecs and a real COM call exercise the selected source graphs.
#[test]
fn colliding_display_names_build_and_call_together() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let project = tempfile::tempdir().unwrap();
    let long_module = format!("{}.{}", "a".repeat(130), "b".repeat(130));
    let packages = [
        ("left", "a_b.c", "Left", 1),
        ("right", "a.b_c", "Right", 2),
        ("upper", "Case.same", "Upper", 4),
        ("lower", "case.same", "Lower", 8),
        ("remote", long_module.as_str(), "IRemote", 0),
        ("host", "proof.host", "Host", 0),
    ];
    let implementations = &packages[..packages.len() - 1];
    fs::write(
        project.path().join("Cargo.toml"),
        "[workspace]\nresolver='2'\nmembers=['left','right','upper','lower','remote','host']\n",
    )
    .unwrap();
    for (package, module, name, _) in packages {
        let path = project.path().join(package);
        fs::create_dir_all(path.join("src")).unwrap();
        let source_path = format!("{}.ncidl", module.replace('.', "/"));
        let source = path.join("idl").join(&source_path);
        fs::create_dir_all(source.parent().unwrap()).unwrap();
        let mut manifest = format!(
            "[package]\nname='{package}'\nversion='0.0.0'\nedition='2024'\nlinks={:?}\n[dependencies]\nneocogi-com-sdk={{path={:?}}}\n",
            contract_links_name(module),
            root.join("crates/com"),
        );
        if package == "host" {
            for (dependency, _, _, _) in implementations {
                manifest.push_str(&format!("{dependency}={{path='../{dependency}'}}\n"));
            }
        }
        manifest.push_str(&format!("[build-dependencies]\nneocogi-idl={{path={:?}}}\n", root.join("crates/idl")));
        fs::write(path.join("Cargo.toml"), manifest).unwrap();
        fs::write(
            path.join("build.rs"),
            format!("fn main() {{ neocogi_idl::cargo::Module::new(\"idl\", {source_path:?}).rust_path({package:?}).build().unwrap(); }}\n"),
        )
        .unwrap();
        let mut library = String::from("include!(concat!(env!(\"OUT_DIR\"), \"/ncidl.include.rs\"));\n");
        let idl = if package == "host" {
            library.push_str(
                r#"
use neocogi_com_sdk::{com_object, NcStatus};
#[com_object(Host)]
struct Probe;
impl Host for Probe {
    fn sum(&self, value: Combined) -> Result<u32, NcStatus> {
        Ok(value.left.value + value.right.value + value.upper.value + value.lower.value)
    }
    fn read_remote(&self, source: neocogi_com_sdk::ComRef<'_, IRemoteAbi>) -> Result<u32, NcStatus> {
        source.read()
    }
}
#[test]
fn selected_contracts_execute() {
    let value = Combined {
        left: Left { value: 1 }, right: Right { value: 2 },
        upper: Upper { value: 4 }, lower: Lower { value: 8 },
    };
    let owner = ::neocogi_com_sdk::ComArc::<HostAbi>::new(Probe);
    assert_eq!(owner.sum(value), Ok(15));
    assert_eq!(owner.read_remote(remote::open().as_com_ref()), Ok(73));
    let entry = include_str!(concat!(env!("OUT_DIR"), "/ncidl.include.rs"));
    assert!(entry.contains("IDL module `proof.host`"));
    assert!(entry.contains("Demangle:"));
}
"#,
            );
            let mut text = String::new();
            for (_, dependency, imported, _) in implementations {
                text.push_str(&format!("extern {dependency};\nuse {dependency}::{imported};\n"));
            }
            text.push_str(
                "struct Combined { left: Left, right: Right, upper: Upper, lower: Lower }\n\
                 interface Host { fn sum(&self, value: Combined) -> u32; fn read_remote(&self, source: &IRemote) -> u32; }\n",
            );
            text
        } else if package == "remote" {
            library.push_str(
                r#"
use neocogi_com_sdk::{com_object, ComArc, NcStatus};
#[com_object(IRemote)]
struct Remote;
impl IRemote for Remote { fn read(&self) -> Result<u32, NcStatus> { Ok(73) } }
pub fn open() -> ComArc<IRemoteAbi> { ComArc::new(Remote) }
"#,
            );
            "interface IRemote { fn read(&self) -> u32; }".into()
        } else {
            format!("struct {name} {{ value: u32 }}\n")
        };
        fs::write(source, idl).unwrap();
        fs::write(path.join("src/lib.rs"), library).unwrap();
    }
    let output = Command::new("cargo")
        .args(["test", "--offline", "--message-format=json", "-p", "host", "--manifest-path"])
        .arg(project.path().join("Cargo.toml"))
        .env(
            "CARGO_TARGET_DIR",
            std::env::var_os("CARGO_TARGET_DIR").unwrap_or_else(|| root.join("target").into_os_string()),
        )
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("test selected_contracts_execute ... ok"));
    let remote_out = stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .find(|message| message["reason"] == "build-script-executed" && message["package_id"].as_str().is_some_and(|id| id.contains("/remote#")))
        .map(|message| std::path::PathBuf::from(message["out_dir"].as_str().unwrap()))
        .unwrap();
    let source = format!("{}.ncidl", long_module.replace('.', "/"));
    let parsed = neocogi_idl::parse_module(Path::new(&source), "interface IRemote { fn read(&self) -> u32; }").unwrap();
    let resolved = neocogi_idl::resolve_modules(vec![parsed]).unwrap();
    let id = resolved.module(&long_module).unwrap().module_id;
    let generated = format!("module_{}.rs", id.to_string().replace('-', ""));
    let map: neocogi_idl::RustSourceMap = serde_json::from_slice(&fs::read(remote_out.join(format!("{generated}.map"))).unwrap()).unwrap();
    assert_eq!(map.generated_file, generated);
    assert!(remote_out.join(generated).is_file());
    let file = map.sources.iter().find(|file| file.module == long_module).unwrap();
    assert_eq!(file.path, source);
    assert_eq!(
        remote_out.join(file.location.as_ref().unwrap()).canonicalize().unwrap(),
        project.path().join("remote/idl").join(file.path.as_str()).canonicalize().unwrap()
    );
}

/// Real Cargo packages carry free value/interface types through two implementation hops
/// and a diamond. Consumers need only the immediate implementation, including when free
/// types are qualified in templates and no IDL import re-exports them by name.
#[test]
fn imported_generics_use_typed_routes_through_direct_implementations() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let project = tempfile::tempdir().unwrap();
    let sources = [
        (
            "leaf",
            "proof.leaf",
            "leaf::r#type",
            vec![],
            r#"
            struct Fixed { count: u32 }
            interface Service { fn read(&self) -> Fixed; }
            interface Common { fn common(&self) -> u32; #[scoped] fn observe(&self) -> ComOption<&Service>; }
        "#,
        ),
        (
            "left",
            "proof.left",
            "left::bindings",
            vec!["leaf"],
            r#"
            extern proof.leaf;
            struct Wrapper<T> { fixed: proof::leaf::Fixed, value: T }
            interface Reader<T>: proof::leaf::Common {
                fn read(&self, source: &proof::leaf::Service, extra: T) -> proof::leaf::Fixed;
            }
        "#,
        ),
        (
            "right",
            "proof.right",
            "right::bindings",
            vec!["leaf"],
            r#"
            extern proof.leaf;
            struct Other<T> { fixed: proof::leaf::Fixed, value: T }
            interface Tail { fn tail(&self) -> u32; }
            interface Branch: proof::leaf::Common + Tail {}
        "#,
        ),
        (
            "bridge",
            "proof.bridge",
            "bridge",
            vec!["left", "right"],
            r#"
            extern proof.left;
            extern proof.right;
            struct Combined<T> {
                left: proof::left::Wrapper<T>, right: proof::right::Other<T>
            }
            interface Root<T>: proof::left::Reader<T> + proof::right::Branch {}
        "#,
        ),
        (
            "consumer",
            "proof.consumer",
            "consumer",
            vec!["bridge"],
            r#"
            extern proof.bridge;
            struct Input { value: proof::bridge::Combined<u32> }
            interface Client: proof::bridge::Root<u32> {
                fn sum(&self, input: Input) -> u32;
            }
        "#,
        ),
    ];
    let parsed = sources
        .iter()
        .map(|(_, module, _, _, text)| neocogi_idl::parse_module(Path::new(&format!("{}.ncidl", module.replace('.', "/"))), text).unwrap())
        .collect();
    let graph = neocogi_idl::resolve_modules(parsed).unwrap();
    let module = graph.module("proof.consumer").unwrap();
    // Select public closed declarations by their retained logical template;
    // generated UUID spellings are deliberately not duplicated by this test.
    let closed = |template: &str| {
        module
            .declarations()
            .iter()
            .find(|declaration| {
                declaration
                    .specialization
                    .as_ref()
                    .is_some_and(|instance| instance.template.segments.join(".") == template)
            })
            .unwrap()
            .name
            .clone()
    };
    let (wrapper, other, combined, reader, implementation_root) = (
        closed("proof.left.Wrapper"),
        closed("proof.right.Other"),
        closed("proof.bridge.Combined"),
        closed("proof.left.Reader"),
        closed("proof.bridge.Root"),
    );
    fs::write(
        project.path().join("Cargo.toml"),
        "[workspace]\nresolver='2'\nmembers=['leaf','left','right','bridge','consumer']\n",
    )
    .unwrap();
    for (package, module, rust_path, dependencies, text) in &sources {
        let path = project.path().join(package);
        let source_path = format!("{}.ncidl", module.replace('.', "/"));
        let source = path.join("idl").join(&source_path);
        fs::create_dir_all(source.parent().unwrap()).unwrap();
        fs::create_dir_all(path.join("src")).unwrap();
        let mut manifest = format!(
            "[package]\nname='{package}'\nversion='0.0.0'\nedition='2024'\nlinks={:?}\n[dependencies]\nneocogi-com-sdk={{path={:?}}}\n",
            contract_links_name(module),
            root.join("crates/com"),
        );
        for dependency in dependencies {
            manifest.push_str(&format!("{dependency}={{path='../{dependency}'}}\n"));
        }
        manifest.push_str(&format!("[build-dependencies]\nneocogi-idl={{path={:?}}}\n", root.join("crates/idl")));
        fs::write(path.join("Cargo.toml"), manifest).unwrap();
        fs::write(
            path.join("build.rs"),
            format!("fn main() {{ neocogi_idl::cargo::Module::new(\"idl\", {source_path:?}).rust_path({rust_path:?}).build().unwrap(); }}\n"),
        )
        .unwrap();
        fs::write(source, text).unwrap();
        let entry = "include!(concat!(env!(\"OUT_DIR\"), \"/ncidl.include.rs\"));";
        let library = match *package {
            "leaf" => format!("pub mod r#type {{ {entry} }}"),
            // These convenience exports let the test implement the public
            // service without spelling compiler-private routing identifiers.
            // Generated consumers still use their compiler-selected routes.
            "left" => format!("pub mod bindings {{ {entry} }} pub use leaf::r#type::{{Common, CommonAbi, Fixed, Service, ServiceAbi, ServiceVtblFor}};"),
            "right" => format!("pub mod bindings {{ {entry} }}"),
            "bridge" => format!(
                "{entry} pub use left::bindings::*; pub use right::bindings::*; pub use left::{{Common, CommonAbi, Fixed, Service, ServiceAbi, ServiceVtblFor}};"
            ),
            "consumer" => format!(
                r#"
{entry}
use bridge::{{Branch, BranchAbi, Common, CommonAbi, Fixed, Service, ServiceAbi, ServiceVtblFor, Tail, TailAbi}};
use neocogi_com_sdk::{{com_object, ComInterface, ComOption, ComRef, NcStatus}};
#[com_object(Service)] struct Source;
impl Service for Source {{ fn read(&self) -> Result<Fixed, NcStatus> {{ Ok(Fixed {{ count: 40 }}) }} }}
#[com_object(Client)] struct Controller {{ source: neocogi_com_sdk::ComArc<ServiceAbi> }}
impl Common for Controller {{
    fn common(&self) -> Result<u32, NcStatus> {{ Ok(11) }}
    fn observe<R>(&self, callback: impl for<'a> FnOnce(Result<ComOption<ComRef<'a, ServiceAbi>>, NcStatus>) -> R) -> R {{
        callback(Ok(ComOption::Some(self.source.as_com_ref())))
    }}
}}
impl Tail for Controller {{ fn tail(&self) -> Result<u32, NcStatus> {{ Ok(29) }} }}
impl Branch for Controller {{}}
impl {reader} for Controller {{
    fn read(&self, source: ComRef<'_, ServiceAbi>, extra: u32) -> Result<Fixed, NcStatus> {{
        Ok(Fixed {{ count: source.read()?.count + extra }})
    }}
}}
impl {implementation_root} for Controller {{}}
impl Client for Controller {{
    fn sum(&self, input: Input) -> Result<u32, NcStatus> {{
        Ok(input.value.left.fixed.count + input.value.left.value + input.value.right.fixed.count + input.value.right.value)
    }}
}}
#[test] fn transitive_values_and_interfaces_call() {{
    let source = ::neocogi_com_sdk::ComArc::<ServiceAbi>::new(Source);
    let controller = ::neocogi_com_sdk::ComArc::<ClientAbi>::new(Controller {{ source: source.clone() }});
    assert_eq!(controller.read(source.as_com_ref(), 2).unwrap(), Fixed {{ count: 42 }});
    assert_eq!(controller.common(), Ok(11));
    assert_eq!(CommonAbi::with_observe(controller.as_com_ref(), |source| Option::<ComRef<'_, ServiceAbi>>::from(source).unwrap().read().unwrap().count), Ok(40));
    assert_eq!(controller.query::<TailAbi>().unwrap().tail(), Ok(29));
    assert_eq!(controller.query::<BranchAbi>().unwrap().common(), Ok(11));
    assert_eq!(ClientAbi::INTERFACE_CHAIN[3..], [CommonAbi::INTERFACE_ID, BranchAbi::INTERFACE_ID, TailAbi::INTERFACE_ID]);
    assert_eq!(controller.sum(Input {{ value: {combined} {{
        left: {wrapper} {{ fixed: Fixed {{ count: 10 }}, value: 3 }},
        right: {other} {{ fixed: Fixed {{ count: 20 }}, value: 9 }},
    }} }}), Ok(42));
    assert_eq!(Fixed::IDL_TYPE.rust_type, "leaf::r#type::Fixed");
    let descriptions = ClientAbi::IDL_INTERFACE.values;
    assert!(descriptions.iter().any(|value| value.rust_type == "leaf::r#type::Fixed"));
}}
"#
            ),
            _ => unreachable!("fixture package list is exhaustive"),
        };
        fs::write(path.join("src/lib.rs"), library).unwrap();
    }
    let target = fixture_target::FixtureTarget::new(project.path());
    let output = Command::new("cargo")
        .args(["test", "--offline", "-p", "consumer"])
        .current_dir(project.path())
        .env("CARGO_TARGET_DIR", target.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("test transitive_values_and_interfaces_call ... ok"));
}
