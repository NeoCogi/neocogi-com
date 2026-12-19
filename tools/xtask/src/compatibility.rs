//! Independent compiler policies, exact harness admission and relocated execution.
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
};
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
pub(crate) use crate::native_fixture::require_named_execution;
use crate::{
    artifacts::{NativeOutput, compiler_artifacts, native_artifact},
    native_fixture::{NATIVE_C_CASES, require_native_c_execution},
    process::{Result, Runner, require_file, sources},
};

/// Only printed by the example after its calls, events, persistence and release pass.
const SUCCESS: &str = "factory object: 44 x 31";
/// Exact Cargo test target, source path relative to the host fixture, and
/// required passing test. The two targets have different source roots.
pub(crate) const RUNTIME_TESTS: &[(&str, &str, &str)] = &[
    (
        "factory_plugin_runtime",
        "../../support/factory_plugin_runtime_cases.rs",
        "generated_contract_factory_acquires_without_a_class_table",
    ),
    (
        "object_persistence",
        "../../object_persistence.rs",
        "registries_keep_constructor_admission_local",
    ),
];
/// Native rejection and successful acquisition required by qualification gates.
pub(crate) const ABI_ADMISSION_SENTINEL: &str = "incompatible_header_is_rejected_before_acquisition";
/// Both instrumentation modes must observe publication on final release.
const RELEASE_TESTS: [&str; 3] = [
    "lifetime::tests::concurrent_explicit_weak_releases_free_once",
    "lifetime::tests::ordering::final_strong_release_observes_peer_write",
    "lifetime::tests::ordering::final_weak_release_observes_destructor_write",
];

/// Pure ABI targets do not enable unused native runtime API wrappers.
pub(crate) const ABI_TESTS: &[(&str, &str)] = &[
    ("interface_wrappers", "shared_inherited_views_preserve_identity_and_lifecycle"),
    ("checked_values", "invalid_nested_bool_fails_copied_and_explicit_raw_imports"),
    ("foundation_values", "converted_input_reservation_failure_settles_exactly_one_owner"),
    (
        "array_construction",
        "borrowed_array_acquisition_releases_every_failed_owner_and_retains_success",
    ),
    ("output_buffers", "raw_output_initializes_only_reported_prefix_and_reuses_capacity"),
    (
        "output_completion",
        "generated_calls::generated_move_completes_with_all_further_allocation_denied",
    ),
    ("exclusive_com", "abi_container_transfer_and_removal_preserve_exclusive_ownership"),
    ("weak_com", "weak_tokens_do_not_retain_values_and_all_projections_share_identity"),
    ("recursive_interfaces", "raw_adapter_rejects_incompatible_borrows_and_releases_rejected_owners"),
];

/// Select an exact maintained sentinel without depending on table order.
pub(crate) fn abi_sentinel(name: &str) -> &'static str {
    ABI_TESTS.iter().find(|(target, _)| *target == name).expect("maintained ABI target").1
}

/// Selects the same host-free package features for native and interpreted ABI tests.
fn pure_abi_args(name: &str) -> Vec<OsString> {
    words(&["-p", "neocogi-com-tests", "--no-default-features", "--features", "std,macros", "--test", name])
}

/// Expected dependency graph of a single Cargo invocation.
pub(crate) enum RuntimeSelection<'a> {
    /// A named integration test using only the SDK's ABI surface.
    Pure(&'a str),
    /// The independent factory and persistence fixture owns its host.
    Host,
}

/// Inspect what Cargo actually compiled or reused. Runtime qualification checks
/// its executables separately because they must also survive relocation.
pub(crate) fn require_runtime_selection(root: &Path, output: &str, selection: RuntimeSelection<'_>) -> Result<()> {
    let sdk = root.join("crates/com/Cargo.toml").canonicalize()?;
    let host = root.join("crates/host/Cargo.toml").canonicalize()?;
    let tests = root.join("tests/com/Cargo.toml").canonicalize()?;
    let mut saw_sdk = false;
    let mut saw_host = false;
    let mut saw_test = false;
    for artifact in compiler_artifacts(output) {
        let artifact = artifact?;
        let owner = artifact.manifest_path.canonicalize()?;
        let target = artifact.target;
        let runtime = artifact.features.iter().any(|feature| feature == "runtime");
        if let RuntimeSelection::Pure(name) = selection {
            // A second package version must not hide behind a clean local SDK.
            if owner == host || target.name == "neocogi_com_host" {
                return Err(format!("{name} compiled the COM host").into());
            }
            if runtime && (owner == sdk || target.name == "neocogi_com_sdk") {
                return Err(format!("{name} enabled SDK runtime").into());
            }
            saw_test |= owner == tests && target.name == name && target.kind == ["test"] && artifact.profile.test && artifact.executable.is_some();
        }
        if !artifact.profile.test {
            saw_host |= owner == host && target.name == "neocogi_com_host" && target.kind == ["rlib"];
            saw_sdk |= owner == sdk && target.name == "neocogi_com_sdk" && target.kind == ["lib"] && runtime == matches!(selection, RuntimeSelection::Host);
        }
    }
    match selection {
        RuntimeSelection::Pure(name) if !saw_sdk || !saw_test => Err(format!("missing pure SDK or test executable for {name}").into()),
        RuntimeSelection::Host if !saw_sdk || !saw_host => Err("missing host or runtime-enabled SDK for host fixture".into()),
        _ => Ok(()),
    }
}

/// One role's explicit code-generation policy, applied to all its dependencies.
#[derive(Clone, Copy, Debug, Serialize)]
pub(crate) struct Build {
    /// Installed Rustup selector, recorded with rustc -vV before execution.
    pub toolchain: &'static str,
    /// Cargo profile spelling; dev artifacts live in debug/.
    pub profile: &'static str,
    /// Executable panic strategy, never an unwind across COM.
    pub panic: &'static str,
    /// off/thin/fat link-time optimization policy.
    pub lto: &'static str,
    /// Nightly private-layout stress with a reproducible fixed seed.
    pub randomize: bool,
}
impl Build {
    /// Ordinary debug/unwind/no-LTO role for one compiler.
    pub const fn ordinary(toolchain: &'static str) -> Self {
        Self {
            toolchain,
            profile: "dev",
            panic: "unwind",
            lto: "off",
            randomize: false,
        }
    }
}
/// Two roles must agree on native target C ABI while selecting compilers separately.
#[derive(Clone, Copy, Debug, Serialize)]
struct Case {
    /// Stable report identity.
    name: &'static str,
    /// Final executable owns the process runtime and application assertions.
    host: Build,
    /// Plugins retain allocator-local object destruction.
    plugin: Build,
}
/// Deliberately small compatibility matrix shared by selection and receipts.
const CASES: [Case; 4] = [
    Case {
        name: "linked",
        host: Build::ordinary("stable"),
        plugin: Build::ordinary("stable"),
    },
    Case {
        name: "stable-host",
        host: Build::ordinary("stable"),
        plugin: Build {
            toolchain: "nightly",
            profile: "release",
            panic: "abort",
            lto: "fat",
            randomize: true,
        },
    },
    Case {
        name: "nightly-host",
        host: Build {
            toolchain: "nightly",
            profile: "release",
            panic: "abort",
            lto: "thin",
            randomize: true,
        },
        plugin: Build::ordinary("stable"),
    },
    Case {
        name: "stable-release",
        host: Build {
            toolchain: "stable",
            profile: "release",
            panic: "unwind",
            lto: "thin",
            randomize: false,
        },
        plugin: Build {
            toolchain: "stable",
            profile: "release",
            panic: "abort",
            lto: "fat",
            randomize: false,
        },
    },
];

/// Fixed suites reject misspellings before any sources or targets are created.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Suite {
    /// Native C/ABI/host-owned regressions and the relocated example.
    Linked,
    /// Both stable/nightly role directions.
    CrossVersion,
    /// CrossVersion plus different release/panic/LTO policies.
    BuildFlags,
    /// Pure Rust ownership/raw-storage interpretation.
    Safety,
    /// AddressSanitizer for host and plugins together.
    Address,
    /// ThreadSanitizer for host and plugins together.
    Thread,
    /// Both sanitizer cases, successful only after both finish.
    Sanitizers,
}
/// Parsed options preserve caller-relative report paths when the source root is borrowed.
pub(crate) struct Options {
    /// One complete qualification workload.
    pub suite: Suite,
    /// Receipt owned by the caller, never by temporary build output.
    pub report: Option<PathBuf>,
}
impl Options {
    /// Parse explicit flag/value pairs, rejecting ambiguous duplicates and extras.
    pub fn parse(args: &[OsString]) -> Result<Self> {
        let mut suite = None;
        let mut report = None;
        let mut args = args.iter();
        while let Some(flag) = args.next() {
            let value = args.next().ok_or("expected a value after compatibility option")?;
            match flag.to_str() {
                Some("--suite") if suite.is_none() => {
                    suite = Some(match value.to_str() {
                        Some("linked") => Suite::Linked,
                        Some("cross-version") => Suite::CrossVersion,
                        Some("build-flags") => Suite::BuildFlags,
                        Some("safety") => Suite::Safety,
                        Some("address") => Suite::Address,
                        Some("thread") => Suite::Thread,
                        Some("sanitizers") => Suite::Sanitizers,
                        _ => return Err(format!("unknown suite: {value:?}").into()),
                    })
                }
                Some("--report") if report.is_none() => report = Some(std::path::absolute(value)?),
                _ => return Err(format!("unknown or duplicate compatibility option: {flag:?}").into()),
            }
        }
        Ok(Self {
            suite: suite.unwrap_or(Suite::CrossVersion),
            report,
        })
    }
}

impl Suite {
    /// One authoritative selection keeps combined sanitizer success dependent on
    /// both ordered cases and prevents rolling compiler rows from drifting apart.
    fn cases(self) -> Vec<Case> {
        match self {
            Self::Linked => CASES[..1].to_vec(),
            Self::CrossVersion => CASES[1..3].to_vec(),
            Self::BuildFlags => CASES[1..].to_vec(),
            Self::Safety => vec![],
            Self::Address | Self::Thread | Self::Sanitizers => {
                let mut selected = Vec::new();
                if self != Self::Thread {
                    selected.push(Case {
                        name: "address",
                        host: Build::ordinary("nightly"),
                        plugin: Build::ordinary("nightly"),
                    });
                }
                if self != Self::Address {
                    selected.push(Case {
                        name: "thread",
                        host: Build::ordinary("nightly"),
                        plugin: Build::ordinary("nightly"),
                    });
                }
                selected
            }
        }
    }
}

/// Only these native sanitizer policies are supported; target support is explicit.
#[derive(Clone, Copy)]
pub(crate) enum Sanitizer {
    /// Address and checked allocation instrumentation.
    Address,
    /// Data-race instrumentation.
    Thread,
}
impl Sanitizer {
    /// Rust compiler flag and report spelling.
    fn name(self) -> &'static str {
        match self {
            Self::Address => "address",
            Self::Thread => "thread",
        }
    }
}

/// Shipped IDL operation required by both compiler-floor and archive qualification.
/// Keep the exact library-test path here so package and checkout gates agree.
pub(crate) const IMPORTED_INTERFACE_IMPLEMENTATION_TEST: &str = "backend_tests::binding_admission_tests::imported_interface_paths_construct_implementations";

/// Compiler-floor coverage of the Rust traits behind imported interface signatures.
pub(crate) const IMPORTED_INTERFACE_AUTO_TRAITS_TEST: &str = "backend_tests::binding_admission_tests::imported_declaration_requires_exact_rust_auto_traits";

/// Shipped independent consumers must execute legal logical namespace references
/// and real COM calls in the existing compiler-floor and archive library phases.
pub(crate) const SHARED_SOURCE_CONSUMER_TEST: &str = "backend_tests::shared_sources_tests::independent_shared_source_consumers_call_through_their_own_bindings";

/// A successful process must also report at least one actually executed test.
pub(crate) fn require_execution(output: &str) -> Result<()> {
    let expression = regex::Regex::new(r"test result: ok\. (\d+) passed; (\d+) failed;").unwrap();
    let mut passed = false;
    for captures in expression.captures_iter(output) {
        if &captures[2] != "0" {
            return Err("failed harness execution".into());
        }
        passed |= captures[1].parse::<usize>()? > 0;
    }
    if !passed {
        return Err("no successful nonempty test execution".into());
    }
    Ok(())
}
/// Requires a complete harness run and exact success lines for its semantic cases.
pub(crate) fn require_completed_execution(output: &str, required: &[&str]) -> Result<()> {
    require_execution(output)?;
    for case in required {
        require_named_execution(output, case)?;
    }
    Ok(())
}

/// Collects evidence from one complete harness run with its existing options.
pub(crate) fn execute_tests(execute: impl FnOnce(&[&str]) -> Result<String>, required: &[&str], harness: &[&str]) -> Result<Value> {
    let output = execute(harness)?;
    require_completed_execution(&output, required)?;
    Ok(json!({ "required": required, "named_success": (!required.is_empty()).then_some("passed"), "complete": "passed" }))
}

/// Construct one role's isolated Cargo command without any shell interpolation.
/// Cargo options must precede the separator that introduces harness arguments.
pub(crate) fn cargo_policy(
    runner: &Runner,
    build: Build,
    target: &Path,
    args: &[OsString],
    native: &str,
    sanitizer: Option<Sanitizer>,
    harness: &[&str],
) -> Result<(Runner, Vec<OsString>)> {
    let mut flags = Vec::new();
    if build.randomize {
        flags.extend(["-Zrandomize-layout".to_owned(), "-Zlayout-seed=107".to_owned()]);
    }
    let mut extra = words(&["--target", native]);
    if let Some(sanitizer) = sanitizer {
        if native != "x86_64-unknown-linux-gnu" {
            return Err("sanitizer execution requires x86_64-unknown-linux-gnu".into());
        }
        flags.push(format!("-Zsanitizer={}", sanitizer.name()));
        if matches!(sanitizer, Sanitizer::Thread) {
            // Apply the same counter synchronization to every instrumented role.
            flags.push("--cfg=neocogi_com_tsan".to_owned());
        }
        if args.first().is_some_and(|s| s == "build" || s == "test") {
            flags.push("-Clink-arg=-Wl,--export-dynamic".to_owned());
        }
        extra.push("-Zbuild-std".into());
    }
    let mut runner = runner.clone();
    for (key, value) in [
        ("RUSTUP_TOOLCHAIN".to_owned(), build.toolchain.to_owned()),
        ("CARGO_ENCODED_RUSTFLAGS".to_owned(), flags.join("\u{1f}")),
        ("CARGO_INCREMENTAL".to_owned(), "0".to_owned()),
        (format!("CARGO_PROFILE_{}_PANIC", build.profile.to_ascii_uppercase()), build.panic.to_owned()),
        (
            format!("CARGO_PROFILE_{}_LTO", build.profile.to_ascii_uppercase()),
            if build.lto == "off" { "false" } else { build.lto }.to_owned(),
        ),
        (
            format!("CARGO_PROFILE_{}_CODEGEN_UNITS", build.profile.to_ascii_uppercase()),
            if build.lto == "off" { "16" } else { "1" }.to_owned(),
        ),
    ] {
        runner.env.insert(key.into(), value.into());
    }
    let mut command = words(&["run", build.toolchain, "cargo"]);
    command.extend_from_slice(args);
    command.extend(words(&["--locked", "--target-dir"]));
    command.push(target.as_os_str().to_owned());
    command.extend(words(&["--profile", build.profile]));
    command.extend(extra);
    if !harness.is_empty() {
        command.push("--".into());
        command.extend(words(harness));
    }
    Ok((runner, command))
}
/// Run an explicit role policy; all process failures remain authoritative.
fn cargo(runner: &Runner, build: Build, target: &Path, args: &[OsString], native: &str, sanitizer: Option<Sanitizer>, harness: &[&str]) -> Result<String> {
    let (runner, args) = cargo_policy(runner, build, target, args, native, sanitizer, harness)?;
    runner.run("rustup", args)
}
/// Convert static command words while keeping dynamic paths as native OsStrings.
pub(crate) fn words(values: &[&str]) -> Vec<OsString> {
    values.iter().map(OsString::from).collect()
}
/// Add a fixture manifest as a native path argument.
fn manifest_args(root: &Path, command: &str, relative: &str) -> Vec<OsString> {
    let mut args = words(&[command, "--manifest-path"]);
    args.push(root.join(relative).into_os_string());
    args
}
/// Return native shared-library spelling; unsupported hosts fail explicitly.
fn library(name: &str) -> Result<String> {
    match std::env::consts::OS {
        "windows" => Ok(format!("{name}.dll")),
        "macos" => Ok(format!("lib{name}.dylib")),
        "linux" | "freebsd" | "openbsd" | "netbsd" => Ok(format!("lib{name}.so")),
        other => Err(format!("unsupported native platform: {other}").into()),
    }
}

/// Admit the complete, distinct expected executables from fresh or cached Cargo JSON.
pub(crate) fn qualification_artifacts(output: &str, manifest: &Path) -> Result<BTreeMap<String, PathBuf>> {
    let mut result = BTreeMap::new();
    let owner = manifest.canonicalize()?;
    for artifact in compiler_artifacts(output) {
        let artifact = artifact?;
        let Some(executable) = artifact.executable else {
            continue;
        };
        let target = artifact.target;
        let Some((_, source, _)) = RUNTIME_TESTS.iter().find(|(name, _, _)| *name == target.name) else {
            return Err(format!("unexpected host qualification executable: {}", target.name).into());
        };
        let expected = manifest.parent().unwrap().join(source);
        if artifact.manifest_path.canonicalize()? != owner
            || target.kind != ["test"]
            || !artifact.profile.test
            || target.src_path.canonicalize()? != expected.canonicalize()?
            || result.contains_key(&target.name)
        {
            return Err(format!("unexpected host qualification executable: {}", target.name).into());
        }
        require_file(&executable)?;
        result.insert(target.name, executable.canonicalize()?);
    }
    if result.len() != RUNTIME_TESTS.len() || result.values().collect::<BTreeSet<_>>().len() != result.len() {
        return Err("missing or duplicate host qualification test artifacts".into());
    }
    Ok(result)
}

/// Copies the selected artifact and verifies the relocated bytes before removing its build directory.
fn copy_artifact(original: &Path, relocated: &Path) -> Result<()> {
    let expected = Sha256::digest(fs::read(original)?);
    fs::copy(original, relocated)?;
    if Sha256::digest(fs::read(relocated)?) != expected {
        return Err(format!("relocated Cargo artifact differs from {}", original.display()).into());
    }
    Ok(())
}

/// Run relocated full host suites and bind their evidence to unchanged file bytes.
fn qualification_tests(runner: &Runner, artifacts: BTreeMap<String, PathBuf>) -> Result<Value> {
    let mut evidence = serde_json::Map::new();
    for (name, executable) in artifacts {
        let before = format!("{:x}", Sha256::digest(fs::read(&executable)?));
        let sentinel = RUNTIME_TESTS.iter().find(|(target, _, _)| *target == name).unwrap().2;
        let execution = execute_tests(|options| runner.run(&executable, options), &[sentinel], &["--test-threads=1"])?;
        if format!("{:x}", Sha256::digest(fs::read(&executable)?)) != before {
            return Err(format!("qualification executable changed: {name}").into());
        }
        evidence.insert(name, json!({"sha256": before, "host_owned_runtime": "passed", "execution": execution}));
    }
    Ok(evidence.into())
}

/// Preserve pure ABI, native C and intentionally embedded library regression groups.
fn ordinary_tests(runner: &Runner, build: Build, target: &Path, native: &str, linked: bool, sanitizer: Option<Sanitizer>) -> Result<Value> {
    let mut evidence = serde_json::Map::new();
    let mut tests: Vec<(String, Vec<OsString>, Vec<&str>)> = Vec::new();
    if sanitizer.is_none() {
        tests.push((
            "plugin_abi_admission".into(),
            words(&["test", "-p", "neocogi-com-tests", "--features", "runtime", "--test", "plugin_abi_admission"]),
            vec![ABI_ADMISSION_SENTINEL],
        ));
    }
    if cfg!(windows) {
        tests.push((
            "windows_plugin_paths".into(),
            words(&["test", "-p", "neocogi-com-tests", "--features", "runtime", "--test", "windows_plugin_paths"]),
            vec!["windows_native_paths_and_dependency_search_are_explicit"],
        ));
    }
    if linked && cfg!(any(all(target_os = "linux", target_env = "gnu"), target_os = "macos", windows)) {
        tests.push((
            "plugin_inspection".into(),
            words(&["test", "-p", "neocogi-com-tests", "--features", "runtime", "--test", "plugin_inspection"]),
            vec!["native_getter_origin::getters_must_be_exported_by_the_selected_native_module"],
        ));
    }
    for &(name, sentinel) in ABI_TESTS {
        let mut args = words(&["test", "--message-format=json-render-diagnostics"]);
        args.extend(pure_abi_args(name));
        let execution = execute_tests(
            |harness| {
                let output = cargo(runner, build, target, &args, native, sanitizer, harness)?;
                require_runtime_selection(&runner.root, &output, RuntimeSelection::Pure(name))?;
                Ok(output)
            },
            &[sentinel],
            &[],
        )?;
        evidence.insert(name.into(), execution);
    }
    if sanitizer.is_some() {
        for package in ["neocogi-com", "neocogi-com-host", "neocogi-com-sdk"] {
            let mut args = words(&["test", "-p", package, "--lib"]);
            match package {
                "neocogi-com" => args.extend(words(&["--features", "std"])),
                "neocogi-com-sdk" => args.extend(words(&["--features", "runtime"])),
                _ => {}
            }
            let required = match (package, sanitizer) {
                ("neocogi-com", Some(Sanitizer::Thread)) => RELEASE_TESTS.to_vec(),
                _ => vec![],
            };
            tests.push((package.into(), args, required));
        }
    }
    for (name, args, required) in tests {
        evidence.insert(
            name,
            execute_tests(|harness| cargo(runner, build, target, &args, native, sanitizer, harness), &required, &[])?,
        );
    }
    if sanitizer.is_none() {
        let args = manifest_args(&runner.root, "test", "tests/com/integration-tests/fixtures/native-c-abi/Cargo.toml");
        let output = cargo(runner, build, target, &args, native, None, &[])?;
        require_execution(&output)?;
        require_native_c_execution(&output)?;
        evidence.insert(
            "native_c_abi".into(),
            json!({"required": NATIVE_C_CASES, "named_success": "passed", "complete": "passed"}),
        );
    }
    Ok(evidence.into())
}

/// Native role targets are cleaned before their copied artifacts execute.
fn clean(runner: &Runner, build: Build, target: &Path) -> Result<()> {
    runner.run(
        "rustup",
        words(&["run", build.toolchain, "cargo", "clean", "--target-dir"])
            .into_iter()
            .chain([target.as_os_str().to_owned()]),
    )?;
    Ok(())
}
/// Build one half of the policy-skew test before cleaning this role's target.
/// Both SDKs see the same NCIDL. Only the stable compiler gets a second
/// disposable source tree with a smaller default count for local acquisitions.
fn stage_sdk_limits(runner: &Runner, build: Build, kind: NativeOutput, native: &str, target: &Path, stage: &Path) -> Result<()> {
    let stage_role = |source: &Runner| -> Result<()> {
        let fixture = "tests/com/integration-tests/fixtures/sdk-limits/Cargo.toml";
        let manifest = source.root.join(fixture);
        let mut args = manifest_args(&source.root, "build", fixture);
        let (name, file, destination) = match kind {
            NativeOutput::Executable => {
                args.extend(words(&["--bin", "sdk-limits-host", "--features", "host"]));
                ("sdk-limits-host", "src/main.rs", format!("sdk-limits-host{}", std::env::consts::EXE_SUFFIX))
            }
            NativeOutput::Library => {
                args.extend(words(&["--lib", "--features", "dynamic-plugin"]));
                ("nc_sdk_limits", "src/lib.rs", library("nc_sdk_limits")?)
            }
        };
        args.push("--message-format=json-render-diagnostics".into());
        let messages = cargo(source, build, target, &args, native, None, &[])?;
        let artifact = native_artifact(&messages, &manifest, name, Some(&manifest.with_file_name(file)), kind)?;
        copy_artifact(&artifact, &stage.join(destination))
    };
    if build.toolchain != "stable" {
        return stage_role(runner);
    }
    let (owner, limited) = sources(runner)?;
    let result = (|| {
        let path = limited.root.join("crates/core/src/value.rs");
        let original = fs::read_to_string(&path)?;
        let declaration = "MAX_VALUE_COUNT: usize = 1_000_000;";
        if original.matches(declaration).count() != 1 {
            return Err("could not isolate SDK acquisition count policy".into());
        }
        fs::write(path, original.replace(declaration, "MAX_VALUE_COUNT: usize = 64;"))?;
        stage_role(&limited)
    })();
    crate::process::retire(owner, result)
}

/// Own independently built plugins and final host; publish success after cleanup.
fn execute(runner: &Runner, case: Case, linked: bool, sanitizer: Option<Sanitizer>) -> Result<Value> {
    crate::process::progress(format_args!("{}\n", serde_json::to_string(&case)?));
    let mut versions = BTreeMap::new();
    for name in [case.host.toolchain, case.plugin.toolchain] {
        if !versions.contains_key(name) {
            versions.insert(name, runner.run("rustup", ["run", name, "rustc", "-vV"])?);
        }
    }
    let triples: BTreeSet<_> = versions
        .values()
        .map(|version| {
            version
                .lines()
                .find_map(|line| line.strip_prefix("host: "))
                .ok_or("missing compiler host triple")
        })
        .collect::<std::result::Result<_, _>>()?;
    if triples.len() != 1 {
        return Err("host/plugin compilers must target the same native C ABI".into());
    }
    let native = *triples.first().unwrap();
    let owner = runner.scratch("compatibility-")?;
    let work = owner.path();
    let result = (|| {
        let stage = work.join("relocated");
        fs::create_dir(&stage)?;
        let limits = work.join("sdk-limits");
        let cross_compiler = case.host.toolchain != case.plugin.toolchain;
        if cross_compiler {
            fs::create_dir(&limits)?;
        }
        let executable = format!("neocogi-example-com{}", std::env::consts::EXE_SUFFIX);
        let plugin = library("nc_example_com")?;
        let peer = library("nc_registry_peer")?;
        let peer_dir = "tests/com/integration-tests/fixtures/registry-peer";
        let mut peer_args = manifest_args(&runner.root, "rustc", &format!("{peer_dir}/Cargo.toml"));
        peer_args.extend(words(&["--lib", "--crate-type", "cdylib", "--features", "dynamic-plugin"]));
        for (role, build, mut args, directory, name, source, kind, filename) in [
            (
                "plugin",
                case.plugin,
                words(&[
                    "rustc",
                    "-p",
                    "neocogi-example-com-plugin",
                    "--lib",
                    "--crate-type",
                    "cdylib",
                    "--features",
                    "dynamic-plugin",
                ]),
                "examples/com-plugin",
                "nc_example_com",
                "src/lib.rs",
                NativeOutput::Library,
                &plugin,
            ),
            (
                "peer",
                case.plugin,
                peer_args,
                peer_dir,
                "nc_registry_peer",
                "src/lib.rs",
                NativeOutput::Library,
                &peer,
            ),
            (
                "host",
                case.host,
                words(&["build", "-p", "neocogi-example-com-host", "--bin", "neocogi-example-com"]),
                "examples/com-host",
                "neocogi-example-com",
                "src/main.rs",
                NativeOutput::Executable,
                &executable,
            ),
        ] {
            let target = work.join(role);
            args.push("--message-format=json-render-diagnostics".into());
            let messages = cargo(runner, build, &target, &args, native, sanitizer, &[])?;
            let directory = runner.root.join(directory);
            let artifact = native_artifact(&messages, &directory.join("Cargo.toml"), name, Some(&directory.join(source)), kind)?;
            copy_artifact(&artifact, &stage.join(filename))?;
            if cross_compiler && matches!(role, "host" | "plugin") {
                stage_sdk_limits(runner, build, kind, native, &target, &limits)?;
            }
            clean(runner, build, &target)?;
            if target.exists() {
                return Err(format!("build target survived cleanup: {}", target.display()).into());
            }
        }
        let mut runtime = runner.clone();
        if sanitizer.is_some() {
            runtime.env.insert("ASAN_OPTIONS".into(), "detect_leaks=0".into());
            runtime.env.insert("LSAN_OPTIONS".into(), "detect_leaks=0".into());
        }
        let mut groups = serde_json::Map::new();
        if linked || sanitizer.is_some() {
            let target = work.join("tests");
            groups.insert(
                "ordinary_abi_and_embedded".into(),
                ordinary_tests(&runtime, case.host, &target, native, linked, sanitizer)?,
            );
            clean(runner, case.host, &target)?;
            let manifest = runner.root.join("tests/com/integration-tests/fixtures/host-runtime/Cargo.toml");
            require_file(&manifest.with_file_name("Cargo.lock"))?;
            let mut args = manifest_args(&runner.root, "test", "tests/com/integration-tests/fixtures/host-runtime/Cargo.toml");
            args.extend(words(&["--tests", "--no-run", "--message-format=json-render-diagnostics"]));
            let output = cargo(runner, case.host, &target, &args, native, sanitizer, &[])?;
            require_runtime_selection(&runner.root, &output, RuntimeSelection::Host)?;
            let qualification = work.join("qualification");
            fs::create_dir(&qualification)?;
            let mut artifacts = BTreeMap::new();
            for (name, original) in qualification_artifacts(&output, &manifest)? {
                let destination = qualification.join(original.file_name().unwrap());
                copy_artifact(&original, &destination)?;
                artifacts.insert(name, destination);
            }
            clean(runner, case.host, &target)?;
            if target.exists() {
                return Err("qualification target survived cleanup".into());
            }
            let mut qualified = runtime.clone();
            qualified.root = qualification;
            groups.insert("host_runtime_regressions".into(), qualification_tests(&qualified, artifacts)?);
        }
        let expected: BTreeSet<_> = [&executable, &plugin, &peer].into_iter().map(OsString::from).collect();
        let actual = fs::read_dir(&stage)?
            .map(|entry| entry.map(|e| e.file_name()))
            .collect::<std::io::Result<BTreeSet<_>>>()?;
        if actual != expected {
            return Err("deployment must contain exactly host and two runtime-free plugins".into());
        }
        runtime.root = stage.clone();
        let output = runtime.run(stage.join(&executable), [stage.join(&plugin), stage.join(&peer)])?;
        if output.trim() != SUCCESS {
            return Err("host did not report completion of behavioral checks".into());
        }
        groups.insert("independent_sample".into(), json!("passed"));
        if cross_compiler {
            // All native targets have been removed. The observation must show
            // both real local policies and the full set of application entries.
            runtime.root = limits.clone();
            let host = limits.join(format!("sdk-limits-host{}", std::env::consts::EXE_SUFFIX));
            let output = runtime.run(host, [limits.join(library("nc_sdk_limits")?)])?;
            let expected = match case.host.toolchain {
                "stable" => "caller=limited provider=default calls=8",
                _ => "caller=default provider=limited calls=8",
            };
            if output.trim() != expected {
                return Err(format!("SDK acquisition control expected {expected:?}, got {output:?}").into());
            }
            groups.insert("independent_sdk_limits".into(), json!(output.trim()));
        }
        Ok(json!({"case": case, "compilers": versions, "sanitizer": sanitizer.map(Sanitizer::name), "groups": groups, "status": "passed"}))
    })();
    crate::process::retire(owner, result)
}

/// The source-policy check reads the repository outside Miri's isolation.
const MIRI_SKIPS: &[&str] = &["method_names::tests::every_public_handle_receiver_is_reserved"];
/// Interpret memory-access targets without native loading or diagnostic suppression.
fn safety(runner: &Runner) -> Result<Value> {
    let compiler = runner.run("rustup", ["run", "nightly", "rustc", "-vV"])?;
    runner.cargo("nightly", &["miri", "--version"])?;
    let owner = runner.scratch("miri-")?;
    let result = (|| {
        let mut targets = vec![
            (
                // Interpret quota semantics; native/MSRV/archive suites own the
                // separate borrowed-rendering and full code-generation checks.
                words(&["-p", "neocogi-idl", "--lib", "semantic_budget_"]),
                vec![
                    "specialize::tests::semantic_budget_cache_hits_spend_batch_work",
                    "specialize::tests::semantic_budget_composes_reentrant_descent",
                ],
            ),
            (
                // Prospective composition is separate from combined Descent;
                // interpret its real pre-copy gates and slice normalization too.
                words(&["-p", "neocogi-idl", "--lib", "composed_"]),
                vec![
                    "specialize::tests::composed_inline_height_is_checked_before_generated_copies",
                    "specialize::tests::composed_height_preserves_slice_normalization_and_phantom_arguments",
                ],
            ),
            (words(&["-p", "neocogi-com", "--lib", "--features", "std"]), {
                let mut required = RELEASE_TESTS.to_vec();
                required.push("abi::array_tests::array_signature_matches_known_sha256_and_distinguishes_shapes");
                required
            }),
            (
                words(&["-p", "neocogi-com", "--test", "array_values", "--features", "std"]),
                vec!["split_encoding_drops_child_local_and_completed_prefix_backing_once"],
            ),
            (
                words(&["-p", "neocogi-com-serialization", "--test", "arrays", "--features", "json"]),
                vec!["completed_array_and_record_drop_owners_on_each_late_failure"],
            ),
            (
                words(&["-p", "neocogi-com-host", "--lib"]),
                vec![
                    "api::host_tests::host_admission_checks_the_abi_before_following_children",
                    "api::host_tests::host_admission_rejects_oversized_service_prefixes",
                    "factory_registration::tests::static_registration_rejects_the_retired_descriptor_prefix",
                    "loader::plan::tests::orders_dependencies_before_dependents_deterministically",
                ],
            ),
            (
                words(&["-p", "neocogi-com-sdk", "--lib", "--features", "runtime"]),
                vec![
                    "tests::metadata_identity_query_checks_and_releases_a_concrete_projection",
                    "object::storage::tests::boxed_target_reborrows_and_cleanup_share_one_allocation",
                ],
            ),
        ];
        for (name, sentinel) in [
            ("implementation_state", "local_and_foreign_calls_share_one_field"),
            (
                "com_main",
                "copied_access::copied_access_outlives_the_outer_record_and_shares_state_across_threads",
            ),
            ("borrowed_values", "owned_message_outlives_producer_guard_and_source"),
        ] {
            targets.push((words(&["-p", "neocogi-com-tests", "--features", "runtime", "--test", name]), vec![sentinel]));
        }
        // Keep the interpreter workload explicit: adding a native ABI target
        // must not silently introduce native-only work or inflate Miri's matrix.
        for name in [
            "interface_wrappers",
            "checked_values",
            "foundation_values",
            "array_construction",
            "output_buffers",
            "output_completion",
            "exclusive_com",
            "weak_com",
        ] {
            let mut required = vec![abi_sentinel(name)];
            if name == "foundation_values" {
                required.push("prepared_converted_output_needs_no_allocation_during_plain_calls");
            }
            if name == "exclusive_com" {
                required.extend([
                    "thread_safe_owner_and_scoped_borrows_preserve_lifetime",
                    "boxed_transfer_and_sharing_follow_independent_implementation_evidence",
                    "scoped_mutable_result_holds_field_guard_through_joined_worker",
                ]);
            }
            targets.push((pure_abi_args(name), required));
        }
        let harness: Vec<_> = MIRI_SKIPS.iter().flat_map(|name| ["--skip", *name]).collect();
        let mut evidence = Vec::new();
        for (args, required) in targets {
            let mut command = words(&["run", "nightly", "cargo", "miri", "test"]);
            command.extend(args.clone());
            command.extend(words(&["--locked", "--target-dir"]));
            command.push(owner.path().as_os_str().to_owned());
            command.push("--".into());
            let executed = execute_tests(
                |options| runner.run("rustup", command.iter().cloned().chain(words(options))),
                &required,
                &harness,
            )?;
            // These selectors are static UTF-8 words, not filesystem paths.
            // Serialize readable words rather than OsString's platform byte enum.
            let labels = args.iter().map(|arg| arg.to_str().expect("static Miri selector")).collect::<Vec<_>>();
            evidence.push(json!({"target": labels, "execution": executed}));
        }
        Ok(json!({"suite": "safety", "compiler": compiler, "status": "passed", "targets": evidence.len(), "execution": evidence}))
    })();
    // Delete only this task's target, never cargo-miri's shared sysroot cache.
    crate::process::retire(owner, result)
}

/// Receipt states follow running -> passed/failed; cleanup is part of the task.
#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum Status {
    /// Invalidates any previous success before preparation.
    Running,
    /// Every selected case and all owned cleanup completed.
    Passed,
    /// Preparation, execution or cleanup failed.
    Failed,
}
/// Caller-owned report cannot remain green after failed current preparation.
fn report(options: &Options, status: Status, cases: &[Value], error: Option<String>) -> Result<()> {
    if let Some(path) = &options.report {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(
            path,
            format!(
                "{}\n",
                serde_json::to_string_pretty(&json!({"suite": options.suite, "status": status, "cases": cases, "error": error}))?
            ),
        )?;
    }
    Ok(())
}
/// Invalidate old evidence before source preparation and finalize only after teardown.
pub(crate) fn run(runner: &Runner, options: Options) -> Result<()> {
    reported(&options, |cases| {
        let (owner, fixture) = sources(runner)?;
        let executed = (|| {
            if options.suite == Suite::Safety {
                cases.push(safety(&fixture)?);
            }
            for case in options.suite.cases() {
                let sanitizer = match case.name {
                    "address" => Some(Sanitizer::Address),
                    "thread" => Some(Sanitizer::Thread),
                    _ => None,
                };
                cases.push(execute(&fixture, case, options.suite == Suite::Linked, sanitizer)?);
                report(&options, Status::Running, cases, None)?;
            }
            Ok(())
        })();
        crate::process::retire(owner, executed)
    })
}

/// Own the receipt lifecycle around preparation, all cases and explicit cleanup.
/// Keeping publication outside task execution prevents teardown failures from
/// retaining a passed receipt, while completed cases survive a later failure.
pub(crate) fn reported(options: &Options, task: impl FnOnce(&mut Vec<Value>) -> Result<()>) -> Result<()> {
    report(options, Status::Running, &[], None)?;
    let mut cases = Vec::new();
    let result = task(&mut cases);
    match result {
        Ok(()) => {
            report(options, Status::Passed, &cases, None)?;
            crate::process::progress(format_args!("Compatibility checks passed: {} executed case(s)\n", cases.len()));
            Ok(())
        }
        Err(error) => {
            report(options, Status::Failed, &cases, Some(error.to_string()))?;
            Err(error)
        }
    }
}

#[cfg(test)]
mod selection_tests {
    use super::*;
    /// Combined workloads contain all required rows in their intended order.
    #[test]
    fn suite_selection_keeps_both_sanitizers_and_compiler_directions() {
        for (suite, names) in [
            (Suite::Linked, vec!["linked"]),
            (Suite::CrossVersion, vec!["stable-host", "nightly-host"]),
            (Suite::BuildFlags, vec!["stable-host", "nightly-host", "stable-release"]),
            (Suite::Safety, vec![]),
            (Suite::Address, vec!["address"]),
            (Suite::Thread, vec!["thread"]),
            (Suite::Sanitizers, vec!["address", "thread"]),
        ] {
            assert_eq!(suite.cases().iter().map(|case| case.name).collect::<Vec<_>>(), names);
        }
    }
}
