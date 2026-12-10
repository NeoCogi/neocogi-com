//! Unit-test children exercise real Cargo build admission without production controls.
use std::{
    error::Error,
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};
use crate::{ModuleGraphError, ParseError, syntax::failure};
use super::{BuildError, Module, SharedSources, contract_links_name, test_support::snapshot};

/// Selects one private child. Ordinary IDL dependency builds never read it.
const CASE: &str = "NEOCOGI_IDL_UNIT_BUILD_FAILURE";
/// Libtest name plus a marker prevent a zero-test child from satisfying acceptance.
const TEST: &str = "cargo::worker_failure_tests::worker_failures_preserve_artifacts_and_metadata";
/// Written only after the child has checked the typed failure and unchanged files.
const OBSERVED: &str = "observed parser worker rejection";

/// Both builders preserve authored and compiler-owned source attribution.
#[test]
fn worker_failures_preserve_artifacts_and_metadata() {
    if let Ok(selection) = std::env::var(CASE) {
        let (case, source) = selection.split_once(':').unwrap();
        let (builder, stage) = case.split_once('-').unwrap();
        let output = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
        let before = snapshot(&output);
        let (allowed, expected_module) = match stage {
            "authored" => (0, None),
            "language" => (1, Some("neocogi.lang")),
            "persistence" => (2, Some("neocogi.com.persistence")),
            "serialization" => (3, Some("neocogi.com.serialization")),
            _ => panic!("unexpected worker stage {stage}"),
        };
        let _denial = failure::after(allowed);
        let error = match builder {
            "shared" => SharedSources::new("idl").module("proof.build", "fixture::bindings").build().unwrap_err(),
            "packaged" => {
                let builder = if source.ends_with(".ncidl") {
                    Module::new("idl", source)
                } else {
                    Module::directory("idl", source)
                };
                builder.build().unwrap_err()
            }
            _ => panic!("unknown worker failure fixture {case}"),
        };
        let cause = error.source().expect("the build error retains its typed cause");
        let parse = match &error {
            BuildError::Resolve(ModuleGraphError::BundledSource { module, source: ParseError::Worker(_) }) => {
                assert_eq!(Some(*module), expected_module);
                assert!(error.to_string().contains(&format!("bundled {module} source")));
                assert!(cause.is::<ModuleGraphError>());
                cause.source().unwrap()
            }
            BuildError::Parse { path, source: ParseError::Worker(_) } if expected_module.is_none() => {
                assert_eq!(path, Path::new(source));
                assert!(error.to_string().contains(&path.display().to_string()));
                cause
            }
            _ => panic!("failure occurred in the wrong admission phase: {error:?}"),
        };
        assert!(parse.is::<ParseError>());
        let worker = parse.source().unwrap().downcast_ref::<io::Error>().unwrap();
        assert_eq!(worker.kind(), io::ErrorKind::WouldBlock);
        assert!(worker.to_string().contains("test denied syntax worker start"));
        assert_eq!(snapshot(&output), before);
        println!("{OBSERVED}");
        return;
    }

    for directory in [false, true] {
        for seeded in [false, true] {
            let fixture = tempfile::tempdir().unwrap();
            let output = fixture.path().join("output");
            fs::create_dir(&output).unwrap();
            let relative = if directory { "proof/build" } else { "proof/build.ncidl" };
            let source = fixture.path().join("idl").join(relative);
            let source = if directory { source.join("part.ncidl") } else { source };
            fs::create_dir_all(source.parent().unwrap()).unwrap();
            // The authored module reaches serialization only through persistence.
            fs::write(source, "extern neocogi.com.persistence; interface Plain {}").unwrap();
            if seeded {
                let parsed = crate::parse_module(Path::new("proof/build.ncidl"), "interface Plain {}").unwrap();
                let resolved = crate::resolve_modules(vec![parsed]).unwrap();
                let stem = super::emission::module_file_stem(resolved.module("proof.build").unwrap().module_id);
                for name in [
                    &format!("{stem}.rs"),
                    &format!("{stem}.rs.map"),
                    &format!("{stem}.include.rs"),
                    super::emission::PACKAGED_INCLUDE,
                    "neocogi-idl-graph.json",
                    "unrelated",
                ] {
                    fs::write(output.join(name), format!("previous bytes for {name}")).unwrap();
                }
            }
            let before = snapshot(&output);
            for builder in ["packaged", "shared"] {
                for stage in ["authored", "language", "persistence", "serialization"] {
                    let case = format!("{builder}-{stage}");
                    let result = Command::new(std::env::current_exe().unwrap())
                        .args(["--exact", TEST, "--nocapture", "--test-threads=1"])
                        .env(CASE, format!("{case}:{relative}"))
                        .env("CARGO_MANIFEST_DIR", fixture.path())
                        .env("OUT_DIR", &output)
                        .env("CARGO_MANIFEST_LINKS", contract_links_name("proof.build"))
                        .output()
                        .unwrap();
                    let stdout = String::from_utf8_lossy(&result.stdout);
                    assert!(result.status.success(), "{case}: {stdout}\n{}", String::from_utf8_lossy(&result.stderr));
                    assert!(stdout.contains(OBSERVED), "child must execute its admission assertions: {stdout}");
                    assert!(!stdout.contains("cargo::metadata="), "failed admission advertised success: {stdout}");
                    assert_eq!(snapshot(&output), before);
                }
            }
        }
    }
}

/// An incoming graph cannot replace the local raw record when its parse is reused.
#[test]
fn packaged_builder_rejects_a_conflicting_local_record_from_a_dependency() {
    use std::collections::BTreeMap;
    use super::{GRAPH_SCHEMA, GraphModule, GraphRecord, ModuleSources, dependency_graph_variable};

    const SELECT: &str = "NEOCOGI_IDL_LOCAL_RECORD_CONFLICT";
    const TEST: &str = "cargo::worker_failure_tests::packaged_builder_rejects_a_conflicting_local_record_from_a_dependency";
    const OBSERVED: &str = "observed conflicting local record";
    if std::env::var_os(SELECT).is_some() {
        let output = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
        let before = snapshot(&output);
        let error = Module::new("idl", "proof/local.ncidl").build().unwrap_err();
        assert!(matches!(error, BuildError::Idl(message) if message.contains("conflicting sources or Rust locations for module \"proof.local\"")));
        assert_eq!(snapshot(&output), before);
        println!("{OBSERVED}");
        return;
    }

    let fixture = tempfile::tempdir().unwrap();
    let root = fixture.path();
    let dir = root.join("output");
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("neocogi-idl-graph.json"), "previous graph").unwrap();
    fs::create_dir_all(root.join("idl/proof")).unwrap();
    fs::write(root.join("idl/proof/local.ncidl"), "extern proof.upstream; interface Local {}").unwrap();
    let imported = root.join("dependency");
    fs::create_dir_all(imported.join("proof")).unwrap();
    let mut modules = BTreeMap::new();
    for (name, source) in [("upstream", "interface Upstream {}"), ("local", "interface Different {}")] {
        let relative = format!("proof/{name}.ncidl");
        fs::write(imported.join(&relative), source).unwrap();
        let sources = ModuleSources::load_file(&imported, Path::new(&relative)).unwrap();
        modules.insert(format!("proof.{name}"), GraphModule { sources, rust_path: None });
    }
    let graph = root.join("incoming.json");
    let record = GraphRecord {
        schema: GRAPH_SCHEMA,
        modules,
        source_roots: BTreeMap::new(),
    };
    fs::write(&graph, record.encode(&graph).unwrap()).unwrap();
    let result = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", TEST, "--nocapture", "--test-threads=1"])
        .env(SELECT, "1")
        .env("CARGO_MANIFEST_DIR", root)
        .env("OUT_DIR", &dir)
        .env("CARGO_MANIFEST_LINKS", contract_links_name("proof.local"))
        .env(dependency_graph_variable("proof.upstream"), graph)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&result.stdout);
    assert!(result.status.success(), "{stdout}\n{}", String::from_utf8_lossy(&result.stderr));
    assert!(stdout.contains(OBSERVED), "{stdout}");
    assert!(!stdout.contains("cargo::metadata="), "{stdout}");
}
