//! Regressions exercise actual process/harness boundaries without duplicate COM builds.
use std::{collections::BTreeMap, ffi::OsString, fs};
use serde_json::{Value, json};
use crate::{
    compatibility::*,
    native_fixture::{NATIVE_C_CASES, require_native_c_execution},
    process::{Result, Runner, clean_environment},
};

mod rustdoc;

/// Feature isolation is a property of every reported compilation, even on a cache hit.
#[test]
fn abi_build_requires_the_selected_test_and_the_expected_runtime_graph() -> Result<()> {
    let owner = tempfile::tempdir()?;
    let root = owner.path();
    let record = |path: &str, name: &str, kind: &str| -> Result<Value> {
        let directory = root.join(path);
        fs::create_dir_all(&directory)?;
        let manifest = directory.join("Cargo.toml");
        fs::write(&manifest, "")?;
        Ok(json!({
            "reason": "compiler-artifact", "manifest_path": manifest,
            "target": {"name": name, "kind": [kind], "crate_types": [kind], "src_path": directory.join("source.rs")},
            "features": ["std"], "profile": {"test": kind == "test"}, "filenames": [], "fresh": false
        }))
    };
    let sdk = record("crates/com", "neocogi_com_sdk", "lib")?;
    let mut runtime = sdk.clone();
    runtime["features"] = json!(["std", "runtime"]);
    let host = record("crates/host", "neocogi_com_host", "rlib")?;
    let mut test = record("tests/com", "weak_com", "test")?;
    let pure = |messages: &str| require_runtime_selection(root, messages, RuntimeSelection::Pure("weak_com"));
    let hosted = |messages: &str| require_runtime_selection(root, messages, RuntimeSelection::Host);
    assert!(pure(&format!("{sdk}\n{test}")).is_err());
    test["executable"] = json!(root.join("test"));
    let clean = format!("{sdk}\n{test}\ntest example ... ok");
    pure(&clean)?;
    pure(&clean.replace("\"fresh\":false", "\"fresh\":true"))?;
    assert!(pure(&sdk.to_string()).is_err());
    assert!(pure(&test.to_string()).is_err());
    assert!(pure(&clean.replace("weak_com", "wrong_test")).is_err());
    let mut unrelated = sdk.clone();
    unrelated["manifest_path"] = test["manifest_path"].clone();
    assert!(pure(&format!("{unrelated}\n{test}")).is_err());
    let mut incomplete = sdk.clone();
    incomplete.as_object_mut().unwrap().remove("features");
    assert!(pure(&format!("{incomplete}\n{test}")).is_err());
    assert!(pure(&format!("{clean}\n{host}")).is_err());
    runtime["fresh"] = json!(true);
    assert!(pure(&format!("{clean}\n{runtime}")).is_err());
    for mut foreign in [host.clone(), runtime.clone()] {
        foreign["manifest_path"] = test["manifest_path"].clone();
        assert!(pure(&format!("{clean}\n{foreign}")).is_err());
    }
    hosted(&format!("{host}\n{runtime}"))?;
    assert!(hosted(&format!("{host}\n{sdk}")).is_err());
    assert!(hosted(&runtime.to_string()).is_err());
    Ok(())
}

/// Passing layout helpers cannot substitute for either native protocol direction.
#[test]
fn native_fixture_requires_every_protocol_case_in_the_complete_run() -> Result<()> {
    let mut output = String::from("test layout ... ok\n");
    for case in NATIVE_C_CASES {
        output.push_str(&format!("test {case} ... ok\n"));
    }
    require_native_c_execution(&output)?;
    for case in NATIVE_C_CASES {
        let line = format!("test {case} ... ok\n");
        for replacement in [String::new(), format!("test {case} ... ignored\n"), format!("test {case}_renamed ... ok\n")] {
            let error = require_native_c_execution(&output.replace(&line, &replacement)).unwrap_err();
            assert!(error.contains(case));
        }
    }
    Ok(())
}

/// Real Cargo discovery admits the owner; losing or republishing a source fails.
#[test]
fn checkout_test_ownership_is_complete_and_unpublished() -> Result<()> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize()?;
    let runner = Runner::new(root.clone());
    let graph: Value = serde_json::from_str(&runner.read(
        "rustup",
        words(&[
            "run",
            "stable",
            "cargo",
            "metadata",
            "--offline",
            "--locked",
            "--no-deps",
            "--format-version",
            "1",
        ]),
    )?)?;
    let packages = graph["packages"].as_array().unwrap();
    crate::qualification::checkout_tests(&root, packages)?;
    let mut missing = packages.clone();
    let owner = missing.iter_mut().find(|package| package["name"] == "neocogi-tooling-tests").unwrap();
    let removed = owner["targets"].as_array_mut().unwrap().pop().unwrap();
    assert!(crate::qualification::checkout_tests(&root, &missing).is_err());
    let mut advertised = packages.clone();
    let public = advertised.iter_mut().find(|package| package["name"] == "neocogi-idl").unwrap();
    public["targets"].as_array_mut().unwrap().push(removed);
    assert!(crate::qualification::checkout_tests(&root, &advertised).is_err());
    Ok(())
}

/// A child mode supplies a marker followed by failure to test exit-code priority.
#[test]
fn subprocess_fixture() {
    if std::env::var_os("XTASK_FAILURE_CHILD").is_some() {
        println!("factory object: 44 x 31");
        std::process::exit(7);
    }
}
/// A matching success marker cannot conceal a failed executable.
#[test]
fn process_exit_precedes_output_admission() -> Result<()> {
    let root = tempfile::tempdir()?;
    let mut runner = Runner::new(root.path().into());
    runner.env.insert("XTASK_FAILURE_CHILD".into(), "1".into());
    let error = runner
        .run(std::env::current_exe()?, ["--exact", "tests::subprocess_fixture", "--nocapture"])
        .unwrap_err();
    assert!(error.to_string().contains("7"));
    Ok(())
}

/// The child finishes producing evidence even after the mirror closes.
#[test]
fn mirror_child() -> Result<()> {
    if let Some(exit) = std::env::var_os("XTASK_MIRROR_CHILD_EXIT") {
        println!("mirror breaks here");
        fs::write("child-complete", b"complete")?;
        println!("retained child completion");
        std::process::exit(exit.to_str().unwrap().parse()?);
    }
    Ok(())
}

#[test]
fn failed_mirror_preserves_child_completion_and_receipt() -> Result<()> {
    use std::io::{self, Write};

    #[derive(Default)]
    struct BrokenMirror {
        failures: usize,
    }

    impl Write for BrokenMirror {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            let marker = b"mirror breaks here";
            if self.failures != 0 || bytes.windows(marker.len()).any(|window| window == marker) {
                self.failures += 1;
                return Err(io::ErrorKind::BrokenPipe.into());
            }
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    for (exit, status) in [("0", "passed"), ("7", "failed")] {
        let root = tempfile::tempdir()?;
        let report = root.path().join("receipt.json");
        let options = Options {
            suite: Suite::Linked,
            report: Some(report.clone()),
        };
        let mut runner = Runner::new(root.path().into());
        runner.env.insert("XTASK_MIRROR_CHILD_EXIT".into(), exit.into());
        let mut mirror = BrokenMirror::default();
        let result = reported(&options, |cases| {
            let output = runner.run_with_mirror(std::env::current_exe()?, ["--exact", "tests::mirror_child", "--nocapture"], &mut mirror)?;
            assert!(output.contains("retained child completion"));
            cases.push(json!({"case":"mirror", "status":"passed"}));
            Ok(())
        });
        assert_eq!(mirror.failures, 1);
        assert_eq!(fs::read(root.path().join("child-complete"))?, b"complete");
        let receipt: Value = serde_json::from_slice(&fs::read(report)?)?;
        assert_eq!(receipt["status"], status);
        if exit == "0" {
            result?;
            assert_eq!(receipt["cases"], json!([{"case":"mirror", "status":"passed"}]));
        } else {
            assert!(result.unwrap_err().to_string().contains("7"));
            assert!(receipt["error"].as_str().unwrap().contains("7"));
        }
    }
    Ok(())
}

/// Exact semantic names and executed counts must survive ignored/filter cases.
#[test]
fn harness_admission_rejects_empty_substring_and_ignored_cases() -> Result<()> {
    // Unrelated successes cannot fulfill an ignored, absent or similarly named case.
    for output in [
        "test helper ... ok\ntest required ... ignored\ntest result: ok. 1 passed; 0 failed; 1 ignored;",
        "test required_suffix ... ok\ntest result: ok. 1 passed; 0 failed;",
        "test required ... FAILED\ntest helper ... ok",
        "test helper ... ok",
    ] {
        assert!(require_named_execution(output, "required").is_err());
    }
    require_named_execution("test required ... ok\ntest helper ... ok", "required")?;
    for output in [
        "",
        "test result: ok. 0 passed; 0 failed; 1 ignored;",
        "test result: FAILED. 1 passed; 1 failed;",
    ] {
        assert!(require_execution(output).is_err());
    }
    let evidence = execute_tests(
        |options| {
            assert_eq!(options, ["--skip", "unrelated"]);
            Ok("test required ... ok\ntest result: ok. 1 passed; 0 failed;".into())
        },
        &["required"],
        &["--skip", "unrelated"],
    )?;
    assert_eq!(evidence, json!({ "required": ["required"], "named_success": "passed", "complete": "passed" }));
    Ok(())
}
/// Real Rust test executables exercise ignored, failing and active sentinel paths.
#[test]
fn actual_harness_requires_sentinels_and_complete_execution() -> Result<()> {
    let checkout = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize()?;
    let runner = Runner::new(checkout);
    let owner = runner.scratch("harness-test-")?;
    let source = owner.path().join("cases.rs");
    fs::write(
        &source,
        r#"
        #[test] #[cfg_attr(ignored_required, ignore)]
        fn required_case() { assert!(!cfg!(failing_required)); }
        #[test] fn required_case_suffix() {}
        #[test] fn helper() { std::fs::write(std::env::var_os("HELPER_MARKER").unwrap(), b"ran").unwrap(); }
        #[test] #[ignore] fn unrelated_ignored() {}
    "#,
    )?;
    let result = (|| {
        for (mode, cfg) in [("ignored", Some("ignored_required")), ("failed", Some("failing_required")), ("active", None)] {
            let binary = owner.path().join(format!("{mode}{}", std::env::consts::EXE_SUFFIX));
            let mut args = words(&["--edition=2024", "--test"]);
            args.push(source.as_os_str().into());
            args.push("-o".into());
            args.push(binary.as_os_str().into());
            if let Some(cfg) = cfg {
                args.extend(words(&["--cfg", cfg]));
            }
            runner.run("rustc", args)?;
            let marker = owner.path().join(format!("{mode}.marker"));
            let mut child = runner.clone();
            child.env.insert("HELPER_MARKER".into(), marker.clone().into_os_string());
            let executed = execute_tests(|options| child.run(&binary, options), &["required_case"], &[]);
            if mode == "active" {
                executed?;
                assert_eq!(fs::read(&marker)?, b"ran");
                for required in [
                    vec!["required_cas"],
                    vec!["required_case", "unrelated_ignored"],
                    vec!["required_case", "missing_case"],
                ] {
                    assert!(execute_tests(|options| child.run(&binary, options), &required, &[]).is_err());
                }
                assert!(execute_tests(|options| child.run(&binary, options), &["required_case"], &["--skip", "required_case"]).is_err());
                execute_tests(
                    |options| child.run(&binary, options),
                    &["required_case", "required_case_suffix"],
                    &["--skip", "helper"],
                )?;
            } else {
                assert!(executed.is_err());
                assert_eq!(fs::read(&marker)?, b"ran");
            }
        }
        Ok(())
    })();
    crate::process::retire(owner, result)
}
/// Per-role command policy cannot inherit a caller's compiler/profile/loader state.
#[test]
fn explicit_policy_removes_ambient_state_and_keeps_harness_last() -> Result<()> {
    let env = clean_environment(
        [
            ("PATH", "tools"),
            ("CARGO_NET_OFFLINE", "true"),
            ("CARGO_REGISTRIES_TEST_TOKEN", "fake-test-value"),
            ("CARGO", "stale"),
            ("RUSTC", "stale"),
            ("RUSTUP_TOOLCHAIN", "stale"),
            ("RUSTFLAGS", "stale"),
            ("CARGO_ENCODED_RUSTFLAGS", "stale"),
            ("RUSTDOC", "stale"),
            ("RUSTDOCFLAGS", "stale"),
            ("CARGO_ENCODED_RUSTDOCFLAGS", "stale"),
            ("CARGO_BUILD_RUSTDOC", "stale"),
            ("CARGO_BUILD_RUSTDOCFLAGS", "stale"),
            ("CARGO_TARGET_DIR", "stale"),
            ("CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS", "stale"),
            ("CARGO_PROFILE_RELEASE_PANIC", "stale"),
            ("CARGO_BUILD_TARGET", "stale"),
            ("CARGO_BUILD_TARGET_DIR", "stale"),
            ("CARGO_BUILD_BUILD_DIR", "stale"),
            ("CARGO_BUILD_WARNINGS", "stale"),
            ("CARGO_BUILD_RUSTC", "stale"),
            ("LD_LIBRARY_PATH", "stale"),
            ("DYLD_LIBRARY_PATH", "stale"),
            ("MIRIFLAGS", "stale"),
            ("MIRI_SYSROOT", "stale"),
            ("ASAN_OPTIONS", "stale"),
            ("LSAN_OPTIONS", "stale"),
            ("TSAN_OPTIONS", "stale"),
            ("CARGO_BUILD_JOBS", "99"),
            ("RUST_TEST_THREADS", "99"),
            ("RUST_TEST_NOCAPTURE", "1"),
            ("NC_COM_TEST_GETTER_ORIGIN", "stale"),
        ]
        .into_iter()
        .map(|(a, b)| (a.into(), b.into())),
    );
    assert_eq!(
        env,
        BTreeMap::from([
            ("PATH".into(), "tools".into()),
            ("CARGO_NET_OFFLINE".into(), "true".into()),
            ("CARGO_REGISTRIES_TEST_TOKEN".into(), "fake-test-value".into()),
            ("CARGO_BUILD_JOBS".into(), "99".into()),
            ("RUST_TEST_THREADS".into(), "1".into())
        ])
    );
    let runner = Runner::new(std::env::current_dir()?);
    let build = Build {
        toolchain: "nightly",
        profile: "release",
        panic: "abort",
        lto: "fat",
        randomize: true,
    };
    let (runner, args) = cargo_policy(
        &runner,
        build,
        std::path::Path::new("target with spaces"),
        &words(&["test", "--lib"]),
        "x86_64-unknown-linux-gnu",
        Some(Sanitizer::Thread),
        &["--list"],
    )?;
    assert_eq!(&args[..3], words(&["run", "nightly", "cargo"]));
    assert_eq!(args[args.iter().position(|word| word == "--profile").unwrap() + 1], "release");
    assert_eq!(args[args.iter().position(|word| word == "--target").unwrap() + 1], "x86_64-unknown-linux-gnu");
    assert_eq!(&args[args.len() - 2..], words(&["--", "--list"]));
    assert!(args.iter().position(|s| s == "-Zbuild-std").unwrap() < args.iter().position(|s| s == "--").unwrap());
    assert!(args.contains(&OsString::from("target with spaces")));
    assert_eq!(runner.env[&OsString::from("CARGO_PROFILE_RELEASE_PANIC")], "abort");
    let flags = runner.env[&OsString::from("CARGO_ENCODED_RUSTFLAGS")].to_string_lossy();
    for flag in [
        "-Zrandomize-layout",
        "-Zsanitizer=thread",
        "--cfg=neocogi_com_tsan",
        "-Clink-arg=-Wl,--export-dynamic",
    ] {
        assert!(flags.contains(flag));
    }
    for sanitizer in [None, Some(Sanitizer::Address)] {
        let (other, _) = cargo_policy(&runner, build, "target".as_ref(), &words(&["test"]), "x86_64-unknown-linux-gnu", sanitizer, &[])?;
        let flags = other.env[&OsString::from("CARGO_ENCODED_RUSTFLAGS")].to_string_lossy();
        assert!(!flags.contains("neocogi_com_tsan"));
    }
    assert!(
        cargo_policy(
            &runner,
            build,
            "target".as_ref(),
            &words(&["test"]),
            "aarch64-apple-darwin",
            Some(Sanitizer::Thread),
            &[]
        )
        .is_err()
    );
    Ok(())
}
/// Source/manifest identity, cached artifacts, kind and executable bytes all matter.
#[test]
fn cargo_artifacts_reject_missing_foreign_duplicate_and_renamed_roots() -> Result<()> {
    let owner = tempfile::tempdir()?;
    let manifest = owner.path().join("fixtures/host-runtime/Cargo.toml");
    fs::create_dir_all(manifest.parent().unwrap())?;
    fs::write(&manifest, "[package]")?;
    fs::create_dir(owner.path().join("support"))?;
    let mut records = Vec::new();
    // Build the Cargo reports from the maintained fixture's real target
    // declarations so a stale source convention cannot pass this test.
    let fixture: toml::Value = toml::from_str(include_str!("../../../tests/com/integration-tests/fixtures/host-runtime/Cargo.toml"))?;
    for target in fixture["test"].as_array().unwrap() {
        let name = target["name"].as_str().unwrap();
        let executable = owner.path().join(format!("{name}.exe"));
        fs::write(&executable, name)?;
        let source = manifest.parent().unwrap().join(target["path"].as_str().unwrap());
        fs::write(&source, "// cases")?;
        records.push(json!({"reason":"compiler-artifact", "features": [], "manifest_path":manifest, "target":{"name":name,"kind":["test"],"crate_types":["bin"],"src_path":source},"profile":{"test":true},"executable":executable,"filenames":[executable],"fresh":false}));
    }
    let admit = |rows: &[Value]| qualification_artifacts(&rows.iter().map(Value::to_string).collect::<Vec<_>>().join("\n"), &manifest);
    for fresh in [false, true] {
        for record in &mut records {
            record["fresh"] = json!(fresh);
        }
        assert_eq!(admit(&records)?.len(), 2);
    }
    let executable = std::path::Path::new(records[0]["executable"].as_str().unwrap());
    let bytes = fs::read(executable)?;
    fs::write(executable, b"")?;
    assert!(admit(&records).is_err(), "empty executables are not build evidence");
    fs::write(executable, bytes)?;
    assert_eq!(admit(&records)?.len(), 2);
    assert!(admit(&records[..1]).is_err());
    let mut duplicates = records.clone();
    duplicates.push(records[0].clone());
    assert!(admit(&duplicates).is_err());
    for (pointer, value) in [
        ("/manifest_path", json!(owner.path().join("absent.toml"))),
        ("/executable", json!(owner.path().join("missing.exe"))),
        ("/target/name", json!("renamed")),
        ("/target/kind", json!(["bin"])),
        ("/target/src_path", json!(manifest)),
        ("/profile/test", json!(false)),
        ("/executable", records[1]["executable"].clone()),
    ] {
        let mut changed = records.clone();
        *changed[0].pointer_mut(pointer).unwrap() = value;
        assert!(admit(&changed).is_err(), "{pointer}");
    }
    Ok(())
}

/// Miri and compiler-spawning tests create standalone Cargo projects in TMPDIR.
/// Exercise Cargo's ancestor search with a generated package and path dependency;
/// neither manifest declares a workspace or knows its enclosing scratch location.
pub(crate) fn require_independent_temporary_package(runner: &Runner) -> Result<()> {
    let temporary = &runner.env[&OsString::from("TMPDIR")];
    for key in ["TMP", "TEMP"] {
        assert_eq!(&runner.env[&OsString::from(key)], temporary);
    }
    let package = tempfile::Builder::new().prefix("rustc-build-sysroot-").tempdir_in(temporary)?;
    fs::create_dir_all(package.path().join("src"))?;
    fs::create_dir_all(package.path().join("dependency/src"))?;
    fs::write(
        package.path().join("Cargo.toml"),
        "[package]\nname='scratch-sysroot'\nversion='0.0.0'\nedition='2024'\n[dependencies]\nscratch-dependency={path='dependency'}\n",
    )?;
    fs::write(package.path().join("src/lib.rs"), "pub use scratch_dependency::VALUE;\n")?;
    fs::write(
        package.path().join("dependency/Cargo.toml"),
        "[package]\nname='scratch-dependency'\nversion='0.0.0'\nedition='2024'\n",
    )?;
    fs::write(package.path().join("dependency/src/lib.rs"), "pub const VALUE: u8 = 1;\n")?;
    let result = (|| {
        let mut arguments = words(&["run", "stable", "cargo", "metadata", "--offline", "--format-version=1", "--manifest-path"]);
        arguments.push(package.path().join("Cargo.toml").into_os_string());
        let graph: Value = serde_json::from_str(&runner.read("rustup", arguments)?)?;
        assert_eq!(
            std::path::Path::new(graph["workspace_root"].as_str().unwrap()).canonicalize()?,
            package.path().canonicalize()?
        );
        assert_eq!(graph["workspace_members"].as_array().unwrap().len(), 1);
        assert_eq!(graph["packages"].as_array().unwrap().len(), 2);
        Ok(())
    })();
    crate::process::retire(package, result)
}

/// Copied sources retain the checkout manifest's temporary-project exclusion.
#[test]
fn temporary_cargo_projects_do_not_join_the_copied_workspace() -> Result<()> {
    let checkout = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize()?;
    let manifest = fs::read(checkout.join("Cargo.toml"))?;
    let (owner, fixture) = crate::process::sources(&Runner::new(checkout.clone()))?;
    let path = owner.path().to_owned();
    let target = fixture.target_dir();
    let result = (|| {
        assert_eq!(fs::read(fixture.root.join("Cargo.toml"))?, manifest);
        assert_eq!(fs::read(fixture.root.join("proof/README.md"))?, fs::read(checkout.join("proof/README.md"))?);
        assert!(!fixture.root.join("proof/.lake").exists());
        assert!(!fixture.root.starts_with(&checkout));
        assert!(!fixture.root.join(".cargo").exists());
        assert!(target.starts_with(checkout.join("target")));
        // Real stable Cargo must compile this SDK without discovering nightly
        // profile-rustflags or rebuilding std from the development checkout.
        fixture.cargo("stable", &["check", "-p", "neocogi-com", "--no-default-features", "--locked", "--offline"])?;
        require_independent_temporary_package(&fixture)
    })();
    crate::process::retire(owner, result)?;
    assert!(!path.exists());
    assert!(!target.exists());
    Ok(())
}

/// Native path identity, including aliases, decides qualification containment.
#[test]
fn isolated_sources_reject_checkout_temporary_parents() -> Result<()> {
    let owner = tempfile::tempdir()?;
    let checkout = owner.path().join("checkout");
    let descendant = checkout.join("temp");
    let sibling = owner.path().join("checkout-temp");
    fs::create_dir_all(&descendant)?;
    fs::create_dir(&sibling)?;
    let checkout = checkout.canonicalize()?;
    let runner = Runner::new(checkout.clone());
    let reject = |temporary_root: &std::path::Path| -> Result<()> {
        let error = runner
            .isolated_in("within-checkout-", temporary_root)
            .err()
            .expect("temporary source parent is inside the checkout")
            .to_string();
        let temporary_root = temporary_root.canonicalize()?;
        assert!(error.contains(&temporary_root.display().to_string()), "{error}");
        assert!(error.contains(&checkout.display().to_string()), "{error}");
        assert!(error.contains(if cfg!(windows) { "TMP or TEMP" } else { "TMPDIR" }), "{error}");
        Ok(())
    };
    reject(&checkout)?;
    reject(&descendant)?;
    #[cfg(unix)]
    {
        let alias = owner.path().join("outside-alias");
        std::os::unix::fs::symlink(&descendant, &alias)?;
        reject(&alias)?;
    }
    assert_eq!(fs::read_dir(descendant)?.count(), 0);
    assert!(!checkout.join("target").exists());

    let (workspace, isolated) = runner.isolated_in("outside-checkout-", &sibling)?;
    assert_eq!(workspace.path().canonicalize()?.parent(), Some(sibling.canonicalize()?.as_path()));
    assert!(isolated.target_dir().starts_with(checkout.join("target")));
    crate::process::retire(workspace, Ok(()))
}

/// Failed source preparation invalidates old success and leaves no scratch directory.
#[test]
fn failed_preparation_replaces_previous_success_receipt() -> Result<()> {
    let owner = tempfile::tempdir()?;
    let report = owner.path().join("receipt.json");
    fs::write(&report, "{\"status\":\"passed\"}")?;
    let runner = Runner::new(owner.path().into());
    assert!(
        run(
            &runner,
            Options {
                suite: Suite::Linked,
                report: Some(report.clone())
            }
        )
        .is_err()
    );
    let receipt: Value = serde_json::from_slice(&fs::read(report)?)?;
    assert_eq!(receipt["status"], "failed");
    assert_eq!(receipt["cases"], json!([]));
    assert_eq!(fs::read_dir(owner.path().join("target/xtask-work"))?.count(), 0);
    Ok(())
}
/// Flag validation precedes build work; default and combined workloads are explicit.
#[test]
fn compatibility_options_fail_closed() -> Result<()> {
    assert_eq!(Options::parse(&[])?.suite, Suite::CrossVersion);
    assert_eq!(Options::parse(&words(&["--suite", "sanitizers"]))?.suite, Suite::Sanitizers);
    for args in [
        vec!["--suite"],
        vec!["--suite", "typo"],
        vec!["--suite", "linked", "--suite", "thread"],
        vec!["--unknown", "value"],
    ] {
        assert!(Options::parse(&words(&args)).is_err());
    }
    Ok(())
}

/// Failed teardown and a failed second sanitizer keep completed evidence but fail.
#[test]
fn reports_publish_success_only_after_all_work_and_teardown() -> Result<()> {
    let owner = tempfile::tempdir()?;
    let path = owner.path().join("receipt.json");
    let options = Options {
        suite: Suite::Sanitizers,
        report: Some(path.clone()),
    };
    for reason in ["thread failure", "source cleanup failed"] {
        fs::write(&path, "{\"status\":\"passed\"}")?;
        let result = reported(&options, |cases| {
            let pending: Value = serde_json::from_slice(&fs::read(&path)?)?;
            assert_eq!(pending["status"], "running");
            assert_eq!(pending["cases"], json!([]));
            cases.push(json!({"case":"address", "status":"passed"}));
            Err(reason.into())
        });
        assert!(result.is_err());
        let receipt: Value = serde_json::from_slice(&fs::read(&path)?)?;
        assert_eq!(receipt["status"], "failed");
        assert_eq!(receipt["error"], reason);
        assert_eq!(receipt["cases"].as_array().unwrap().len(), 1);
    }
    reported(&options, |cases| {
        let pending: Value = serde_json::from_slice(&fs::read(&path)?)?;
        assert_eq!(pending["status"], "running");
        cases.extend([json!({"case":"address"}), json!({"case":"thread"})]);
        Ok(())
    })?;
    let receipt: Value = serde_json::from_slice(&fs::read(&path)?)?;
    assert_eq!(receipt["status"], "passed");
    assert_eq!(receipt["cases"].as_array().unwrap().len(), 2);
    Ok(())
}

/// A completed child result is withheld until its scratch has actually retired.
#[test]
fn owned_scratch_retires_after_success_and_failure() -> Result<()> {
    let owner = tempfile::tempdir()?;
    let path = owner.path().to_owned();
    fs::write(path.join("bytes"), b"fixture")?;
    assert_eq!(crate::process::retire(owner, Ok(42))?, 42);
    assert!(!path.exists());
    let owner = tempfile::tempdir()?;
    let path = owner.path().to_owned();
    let result = crate::process::retire::<()>(owner, Err("child failed".into()));
    assert!(result.unwrap_err().to_string().contains("child failed"));
    assert!(!path.exists());
    Ok(())
}

/// A real filesystem teardown error cannot publish a green completed-case receipt.
/// Replacing our empty scratch directory with a regular file makes remove_dir_all
/// fail on every native platform without privileged permissions or subprocess mocks.
#[test]
fn filesystem_cleanup_failure_keeps_the_receipt_failed() -> Result<()> {
    let outer = tempfile::tempdir()?;
    let report = outer.path().join("receipt.json");
    let options = Options {
        suite: Suite::Linked,
        report: Some(report.clone()),
    };
    for child_failed in [false, true] {
        let owner = tempfile::tempdir_in(outer.path())?;
        let path = owner.path().to_owned();
        fs::remove_dir(&path)?;
        fs::write(&path, b"deliberate cleanup failure")?;
        let result = reported(&options, |cases| {
            cases.push(json!({"status":"passed"}));
            crate::process::retire(owner, if child_failed { Err("child failed".into()) } else { Ok(()) })
        });
        let error = result.unwrap_err().to_string();
        assert!(error.contains("cleanup"));
        assert_eq!(error.contains("child failed"), child_failed);
        let receipt: Value = serde_json::from_slice(&fs::read(&report)?)?;
        assert_eq!(receipt["status"], "failed");
        assert_eq!(receipt["cases"].as_array().unwrap().len(), 1);
        assert_eq!(receipt["error"], error);
    }
    Ok(())
}

/// The real CLI invalidates old evidence before validating source preparation.
/// Build once in owned scratch and retain the executable outside its checkout
/// to exercise both a refused temporary parent and a missing source tree.
#[test]
fn standalone_cli_invalidates_receipts_before_validating_its_checkout() -> Result<()> {
    let repository = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize()?;
    let runner = Runner::new(repository.clone());
    let outer = runner.scratch("missing-checkout-test-")?;
    let source = tempfile::tempdir()?;
    crate::process::copy_tree(&repository.join("tools/xtask"), &source.path().join("tools/xtask"))?;
    let mut manifest: toml::Value = toml::from_str(&fs::read_to_string(repository.join("Cargo.toml"))?)?;
    manifest["workspace"]["members"] = toml::Value::Array(vec![toml::Value::String("tools/xtask".into())]);
    // Only xtask is copied. Retain the real versions and metadata it inherits
    // without declaring workspace dependencies on the missing SDK sources.
    let member: toml::Value = toml::from_str(include_str!("../Cargo.toml"))?;
    for section in ["package", "dependencies"] {
        manifest["workspace"][section]
            .as_table_mut()
            .unwrap()
            .retain(|key, _| member[section].get(key).and_then(|entry| entry.get("workspace")).and_then(toml::Value::as_bool) == Some(true));
    }
    fs::write(source.path().join("Cargo.toml"), toml::to_string(&manifest)?)?;
    fs::copy(repository.join("Cargo.lock"), source.path().join("Cargo.lock"))?;
    let mut arguments = words(&["run", "stable", "cargo", "build", "--offline", "-p", "xtask", "--manifest-path"]);
    arguments.push(source.path().join("Cargo.toml").into_os_string());
    arguments.push("--target-dir".into());
    let target = outer.path().join("target");
    arguments.push(target.clone().into_os_string());
    Runner::new(source.path().to_owned()).run("rustup", arguments)?;
    let executable_name = format!("xtask{}", std::env::consts::EXE_SUFFIX);
    let executable = outer.path().join(&executable_name);
    fs::copy(target.join("debug").join(&executable_name), &executable)?;
    let receipt_path = outer.path().join("receipt.json");
    let mut arguments = words(&["compatibility", "--suite", "linked", "--report"]);
    arguments.push(receipt_path.clone().into_os_string());
    let failed_receipt = |runner: &Runner| -> Result<String> {
        fs::write(&receipt_path, "{\"status\":\"passed\"}")?;
        assert!(runner.run(&executable, &arguments).is_err());
        let receipt: Value = serde_json::from_slice(&fs::read(&receipt_path)?)?;
        assert_eq!(receipt["status"], "failed");
        assert_eq!(receipt["cases"], json!([]));
        Ok(receipt["error"].as_str().unwrap().to_owned())
    };

    let selected = source.path().join("temporary-child");
    fs::create_dir(&selected)?;
    let mut child = runner.clone();
    for setting in ["TMPDIR", "TMP", "TEMP"] {
        child.env.insert(setting.into(), selected.as_os_str().to_owned());
    }
    let error = failed_receipt(&child)?;
    assert!(error.contains("is within checkout"), "{error}");
    assert!(error.contains(&selected.canonicalize()?.display().to_string()), "{error}");
    assert_eq!(fs::read_dir(selected)?.count(), 0);
    assert!(!source.path().join("target/xtask-work").exists());

    let missing = source.path().to_owned();
    source.close()?;
    fs::remove_dir_all(target)?;
    assert!(failed_receipt(&runner)?.contains("cannot prepare checkout"));
    assert!(!missing.exists(), "source validation must not recreate the removed checkout");
    crate::process::retire(outer, Ok(()))
}
