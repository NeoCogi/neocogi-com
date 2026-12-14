//! Isolated children exercise the public builders without mutating parent Cargo inputs.

use std::{error::Error, fs, io, path::Path, process::Command};
use super::{
    BuildError, Module, SharedSources, contract_links_name,
    test_support::{seed_unrelated, snapshot},
};
use crate::syntax::failure;

/// Selects a child scenario only in IDL's own unit-test executable.
const CASE: &str = "NEOCOGI_IDL_OUTPUT_ADMISSION_CASE";
/// Child marker prevents a filtered-out test from satisfying the parent.
const OBSERVED: &str = "observed output admission boundary";

/// Public builder frontends retain their distinct source ownership rules.
#[derive(Clone, Copy, Debug)]
enum Builder {
    /// Independently generates two local modules.
    Shared,
    /// Publishes one packaged file module through Cargo links metadata.
    File,
    /// Publishes one packaged multipart module through Cargo links metadata.
    Directory,
}

impl Builder {
    /// Stable test-only spelling passed to child processes.
    fn name(self) -> &'static str {
        match self {
            Self::Shared => "shared",
            Self::File => "file",
            Self::Directory => "directory",
        }
    }
    /// Decodes only the three explicitly selected child frontends.
    fn child() -> Self {
        match std::env::var("NEOCOGI_IDL_OUTPUT_BUILDER").unwrap().as_str() {
            "shared" => Self::Shared,
            "file" => Self::File,
            "directory" => Self::Directory,
            other => panic!("unknown builder {other}"),
        }
    }
    /// Replaces authored fields while keeping logical module identities fixed.
    fn sources(self, root: &Path, scalar: &str) {
        let source = root.join("schemas").join(match self {
            Self::Directory => "proof/a/part.ncidl",
            Self::Shared | Self::File => "proof/a.ncidl",
        });
        fs::create_dir_all(source.parent().unwrap()).unwrap();
        let ty = match self {
            Self::Shared => format!("ComOption<{scalar}>"),
            Self::File | Self::Directory => scalar.to_owned(),
        };
        fs::write(source, format!("struct Ready {{ value: {ty} }}")).unwrap();
        if matches!(self, Self::Shared) {
            fs::write(root.join("schemas/proof/z.ncidl"), "struct LongValue { value: u32 }").unwrap();
        }
    }
    /// Uses the actual public API and Cargo environment installed by the parent.
    fn build(self, owner: &str, reverse: bool) -> Result<(), BuildError> {
        match self {
            Self::Shared => {
                let request = SharedSources::new("schemas");
                let request = if reverse {
                    request.module("proof.z", owner).module("proof.a", "proof::a")
                } else {
                    request.module("proof.a", "proof::a").module("proof.z", owner)
                };
                assert_eq!(request.build()?.len(), 2);
            }
            Self::File => {
                Module::new("schemas", "proof/a.ncidl").rust_path(owner).build()?;
            }
            Self::Directory => {
                Module::directory("schemas", "proof/a").rust_path(owner).build()?;
            }
        }
        Ok(())
    }
}

/// Executes exactly one public-builder test with native Cargo input paths.
/// The non-Unicode-root variant needs Linux's native-byte filename support;
/// macOS CI rejects that fixture before any builder can be invoked.
fn child(test: &str, case: &str, builder: Builder, seeded: bool, reverse: bool, non_unicode: bool) {
    let fixture = tempfile::tempdir().unwrap();
    let root = fixture.path().join("consumer");
    #[cfg(target_os = "linux")]
    let root = if non_unicode {
        use std::{ffi::OsString, os::unix::ffi::OsStringExt};
        root.join(OsString::from_vec(b"native-\xff".to_vec()))
    } else {
        root
    };
    #[cfg(not(target_os = "linux"))]
    assert!(!non_unicode, "the non-Unicode-root fixture is Linux-only");
    fs::create_dir_all(&root).unwrap();
    let output = root.join("output");
    if !matches!(builder, Builder::Shared) {
        fs::create_dir_all(&output).unwrap();
    }
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args(["--exact", test, "--nocapture", "--test-threads=1"])
        .env(CASE, case)
        .env("NEOCOGI_IDL_OUTPUT_BUILDER", builder.name())
        .env("NEOCOGI_IDL_OUTPUT_SEEDED", if seeded { "yes" } else { "no" })
        .env("NEOCOGI_IDL_OUTPUT_REVERSE", if reverse { "yes" } else { "no" })
        .env("CARGO_MANIFEST_DIR", &root)
        .env("OUT_DIR", output)
        .env("CARGO_MANIFEST_LINKS", contract_links_name("proof.a"));
    #[cfg(all(target_os = "linux", not(miri)))]
    let result = if case == "budget" {
        crate::bounded_child::run(command)
    } else {
        command.output().unwrap()
    };
    #[cfg(not(all(target_os = "linux", not(miri))))]
    let result = command.output().unwrap();
    let stdout = String::from_utf8_lossy(&result.stdout);
    assert!(
        result.status.success(),
        "{builder:?}, seeded={seeded}, reverse={reverse}: {stdout}\n{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(stdout.contains(OBSERVED), "child must execute assertions: {stdout}");
    if case != "path" {
        // A successful seed may advertise metadata; only the rejected invocation
        // is denied success. The marker also proves that invocation actually ran.
        let rejected = if matches!(case, "budget" | "syntax" | "height" | "worker-first" | "worker-later") {
            stdout.split_once(&format!("begin {case} rejection")).expect("rejection marker").1
        } else {
            &stdout
        };
        assert!(!rejected.contains("cargo::metadata="), "rejection must not advertise success: {stdout}");
    }
}

/// A later complete-path rejection preserves all prior outputs, including bundled copies.
#[test]
fn complete_path_rejection_preserves_the_entire_output_tree() {
    if std::env::var(CASE).as_deref() == Ok("path") {
        let builder = Builder::child();
        let root = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
        let output = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
        let reverse = std::env::var("NEOCOGI_IDL_OUTPUT_REVERSE").unwrap() == "yes";
        builder.sources(&root, "u64");
        if std::env::var("NEOCOGI_IDL_OUTPUT_SEEDED").unwrap() == "yes" {
            builder.build("proof::z", reverse).unwrap();
            seed_unrelated(&output);
        }
        let before = snapshot(&output);
        builder.sources(&root, "u32");
        let error = builder.build(&"z".repeat(1020), reverse).unwrap_err();
        let BuildError::Generation { module: actual, source } = &error else {
            panic!("wrong rejection phase: {error:?}")
        };
        assert!(source.source().is_none(), "{error}");
        let message = error.to_string();
        assert!(message.contains("invalid public Rust path"), "{message}");
        let module = match builder {
            Builder::Shared => "proof.z",
            Builder::File | Builder::Directory => "proof.a",
        };
        assert_eq!(actual, module);
        assert!(message.contains(&format!("cannot generate module {module:?}")), "{message}");
        let suffix = match builder {
            Builder::Shared => "::LongValue",
            Builder::File | Builder::Directory => "::Ready",
        };
        assert!(message.contains(&format!("is {} bytes", 1020 + suffix.len())), "{message}");
        assert!(message.contains("maximum is 1024"), "{message}");
        assert_eq!(snapshot(&output), before);
        // The exact complete-path limit succeeds using the same current authored input.
        let prefix = "z".repeat(neocogi_com::NC_DESCRIPTOR_RUST_PATH_MAX_LEN - suffix.len());
        builder.build(&prefix, reverse).unwrap();
        assert_ne!(snapshot(&output), before);
        println!("{OBSERVED}");
        return;
    }
    for builder in [Builder::Shared, Builder::File, Builder::Directory] {
        for seeded in [false, true] {
            for reverse in [false, true] {
                child(
                    "cargo::output_admission_tests::complete_path_rejection_preserves_the_entire_output_tree",
                    "path",
                    builder,
                    seeded,
                    reverse,
                    false,
                );
            }
        }
    }
}

/// Both builders retain the I/O cause and preserve artifacts on generator denial.
#[test]
fn generation_worker_failure_preserves_the_entire_output_tree() {
    if let Ok(case @ ("worker-first" | "worker-later")) = std::env::var(CASE).as_deref() {
        let builder = Builder::child();
        let root = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
        let output = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
        builder.sources(&root, "u64");
        if std::env::var("NEOCOGI_IDL_OUTPUT_SEEDED").unwrap() == "yes" {
            builder.build("proof::z", false).unwrap();
            seed_unrelated(&output);
        }
        let before = snapshot(&output);
        builder.sources(&root, "u32");
        println!("begin {case} rejection");
        // Allow authored and bundled parsing, plus one generator for the later case.
        let (allowed, expected) = match (builder, case) {
            (Builder::Shared, "worker-later") => (4, "proof.z"),
            (Builder::Shared, _) => (3, "proof.a"),
            _ => (2, "proof.a"),
        };
        let denial = failure::after(allowed);
        let error = builder.build("proof::z", false).unwrap_err();
        drop(denial);
        let BuildError::Generation { module, .. } = &error else {
            panic!("denied wrong phase: {error:?}")
        };
        assert_eq!(module, expected);
        assert!(error.to_string().contains("cannot start generated-Rust syntax worker"), "{error}");
        let generator = error.source().unwrap().downcast_ref::<crate::GenerateError>().unwrap();
        let source = generator.source().unwrap().downcast_ref::<io::Error>().unwrap();
        assert_eq!(source.kind(), io::ErrorKind::WouldBlock);
        assert!(source.to_string().contains("test denied syntax worker start"), "{error}");
        assert_eq!(snapshot(&output), before);
        println!("{OBSERVED}");
        return;
    }
    for seeded in [false, true] {
        for (builder, case) in [
            (Builder::File, "worker-first"),
            (Builder::Directory, "worker-first"),
            (Builder::Shared, "worker-first"),
            (Builder::Shared, "worker-later"),
        ] {
            child(
                "cargo::output_admission_tests::generation_worker_failure_preserves_the_entire_output_tree",
                case,
                builder,
                seeded,
                false,
                false,
            );
        }
    }
}

/// Native roots can serialize unsuccessfully even when relative map paths are UTF-8.
/// This needs a real non-UTF-8 directory, which the macOS CI filesystem rejects
/// during fixture setup. Keep its six public-builder cases on Linux; portable
/// path, worker and publication-preservation checks remain enabled on macOS.
#[cfg(target_os = "linux")]
#[test]
fn graph_encoding_rejection_precedes_output_changes() {
    if std::env::var(CASE).as_deref() == Ok("graph") {
        let builder = Builder::child();
        let root = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
        let output = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
        builder.sources(&root, "u32");
        if std::env::var("NEOCOGI_IDL_OUTPUT_SEEDED").unwrap() == "yes" {
            seed_unrelated(&output);
            fs::write(output.join("neocogi-idl-graph.json"), "old graph bytes").unwrap();
        } else {
            // Packaged Cargo supplies an existing OUT_DIR; SharedSources owns
            // its own creation and must leave an absent directory absent.
            if !matches!(builder, Builder::Shared) {
                fs::create_dir_all(&output).unwrap();
            }
        }
        let before = snapshot(&output);
        let error = builder.build("proof::z", false).unwrap_err();
        let BuildError::Idl(message) = error else {
            panic!("wrong rejection phase: {error:?}")
        };
        assert!(message.contains("encode IDL graph") && message.contains("not UTF-8"), "{message}");
        let source_root = root.join("schemas");
        let expected_root = if matches!(builder, Builder::Shared) {
            source_root.canonicalize().unwrap()
        } else {
            source_root
        };
        assert!(message.contains(&format!("{expected_root:?}")), "{message}");
        assert_eq!(snapshot(&output), before);
        println!("{OBSERVED}");
        return;
    }
    for builder in [Builder::Shared, Builder::File, Builder::Directory] {
        for seeded in [false, true] {
            child(
                "cargo::output_admission_tests::graph_encoding_rejection_precedes_output_changes",
                "graph",
                builder,
                seeded,
                false,
                true,
            );
        }
    }
}

/// An expansion-limit error precedes generation, maps, graph publication and
/// metadata for all public frontends, including a seeded entire output tree.
#[cfg(all(target_os = "linux", not(miri)))]
#[test]
fn expansion_limit_rejection_preserves_outputs() {
    if std::env::var(CASE).as_deref() == Ok("budget") {
        let builder = Builder::child();
        let root = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
        let output = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
        builder.sources(&root, "u32");
        if std::env::var("NEOCOGI_IDL_OUTPUT_SEEDED").unwrap() == "yes" {
            builder.build("proof::z", false).unwrap();
            seed_unrelated(&output);
        }
        let before = snapshot(&output);
        let path = root.join("schemas").join(match builder {
            Builder::Directory => "proof/a/part.ncidl",
            _ => "proof/a.ncidl",
        });
        fs::write(
            path,
            "struct Pair<A, B> { marker: u8 } struct Grow<T> { children: Vec<Grow<Pair<T, T>>> } struct Root { value: Grow<u8> }",
        )
        .unwrap();
        crate::bounded_child::cap();
        println!("begin budget rejection");
        let error = builder.build("proof::z", false).unwrap_err();
        let BuildError::Resolve(error) = error else {
            panic!("wrong rejection phase: {error:?}")
        };
        let message = error.to_string();
        assert!(message.contains("EIDL060"), "{message}");
        assert!(
            ["compiler work limit", "compiler storage limit", "compiler nesting limit"]
                .iter()
                .any(|reason| message.contains(reason)),
            "{message}"
        );
        assert_eq!(snapshot(&output), before);
        println!("{OBSERVED}");
        return;
    }
    for builder in [Builder::File, Builder::Directory, Builder::Shared] {
        for seeded in [false, true] {
            child(
                "cargo::output_admission_tests::expansion_limit_rejection_preserves_outputs",
                "budget",
                builder,
                seeded,
                false,
                false,
            );
        }
    }
}

/// Source and composed-type rejection happen before every Cargo publication,
/// including later modules/parts and existing successful output trees.
#[test]
fn nesting_rejection_preserves_outputs_and_withholds_cargo_success() {
    if let Ok(case) = std::env::var(CASE) {
        assert!(matches!(case.as_str(), "syntax" | "height"));
        let builder = Builder::child();
        let root = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
        let output = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
        let reverse = std::env::var("NEOCOGI_IDL_OUTPUT_REVERSE").unwrap() == "yes";
        builder.sources(&root, "u64");
        if std::env::var("NEOCOGI_IDL_OUTPUT_SEEDED").unwrap() == "yes" {
            builder.build("proof::z", reverse).unwrap();
            seed_unrelated(&output);
        }
        let before = snapshot(&output);
        let bad = if case == "syntax" {
            format!("struct Bad {{ value: {}u8{} }}", "Vec<".repeat(256), ">".repeat(256))
        } else {
            let nest = |ty| format!("{}{}{}", "[".repeat(48), ty, "; 1]".repeat(48));
            format!("struct Place<T> {{ item: {} }} struct Bad {{ value: Place<{}> }}", nest("T"), nest("u8"))
        };
        let path = match builder {
            Builder::Shared => root.join("schemas/proof/z.ncidl"),
            Builder::File => root.join("schemas/proof/a.ncidl"),
            Builder::Directory => root.join("schemas/proof/a/z_invalid.ncidl"),
        };
        fs::write(path, bad).unwrap();
        println!("begin {case} rejection");
        let error = builder.build("proof::z", reverse).unwrap_err().to_string();
        assert!(error.contains(if case == "syntax" { "EIDL068" } else { "EIDL060" }), "{error}");
        assert_eq!(snapshot(&output), before);
        println!("{OBSERVED}");
        return;
    }
    for case in ["syntax", "height"] {
        for builder in [Builder::Shared, Builder::File, Builder::Directory] {
            for seeded in [false, true] {
                for reverse in [false, true] {
                    child(
                        "cargo::output_admission_tests::nesting_rejection_preserves_outputs_and_withholds_cargo_success",
                        case,
                        builder,
                        seeded,
                        reverse,
                        false,
                    );
                }
            }
        }
    }
}

/// Both Cargo source owners reject an authored alias before publishing bindings.
#[test]
fn reserved_iunknown_iid_rejects_publication() {
    if std::env::var(CASE).as_deref() == Ok("reserved-iunknown") {
        let builder = Builder::child();
        let root = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
        let output = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
        builder.sources(&root, "u32");
        let before = snapshot(&output);
        let path = match builder {
            Builder::Shared | Builder::File => "schemas/proof/a.ncidl",
            Builder::Directory => "schemas/proof/a/part.ncidl",
        };
        fs::write(root.join(path), "#[id(\"00000000-0000-0000-c000-000000000046\")] interface Alias {}").unwrap();
        let error = builder.build("proof::z", false).unwrap_err().to_string();
        assert!(error.contains("EIDL075") && error.contains("reserved for IUnknown"), "{error}");
        assert_eq!(snapshot(&output), before);
        println!("{OBSERVED}");
        return;
    }
    for builder in [Builder::Shared, Builder::File, Builder::Directory] {
        child(
            "cargo::output_admission_tests::reserved_iunknown_iid_rejects_publication",
            "reserved-iunknown",
            builder,
            false,
            false,
            false,
        );
    }
}
