//! Decode Cargo's build messages and select artifacts according to each consumer's role.

use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

use serde::Deserialize;

use crate::process::{Result, require_file};

/// The build event shared by the test harness and native deployment selectors.
#[derive(Deserialize)]
pub(crate) struct CompilerArtifact {
    /// Owning package manifest, compared by filesystem identity.
    pub(crate) manifest_path: PathBuf,
    /// Activated features for this compilation, including cached outputs.
    pub(crate) features: Vec<String>,
    /// Target declaration and actual source root used for this build.
    pub(crate) target: CargoTarget,
    /// Distinguishes a test harness from an ordinary build of the same target.
    pub(crate) profile: CargoProfile,
    /// Executable path reported by Cargo when the target is runnable.
    pub(crate) executable: Option<PathBuf>,
    /// Output files reported for the effective target, including native libraries.
    filenames: Vec<PathBuf>,
}

/// Target identity as built, including command-line crate-type overrides.
#[derive(Deserialize)]
pub(crate) struct CargoTarget {
    /// Cargo's target name, independent of its package name or deployed filename.
    pub(crate) name: String,
    /// Cargo target kinds used to distinguish tests, binaries and libraries.
    pub(crate) kind: Vec<String>,
    /// Effective Rust crate types for the emitted artifacts.
    crate_types: Vec<String>,
    /// Actual source root used by the compiler.
    pub(crate) src_path: PathBuf,
}

/// Artifact profile fields needed for file selection.
#[derive(Deserialize)]
pub(crate) struct CargoProfile {
    /// Whether Cargo asked the compiler to build a test harness.
    pub(crate) test: bool,
}

/// Cargo may emit diagnostics and status messages alongside build artifacts.
#[derive(Deserialize)]
#[serde(tag = "reason", rename_all = "kebab-case")]
enum CargoEvent {
    /// Fresh and cached artifact events have the same selection authority.
    CompilerArtifact(CompilerArtifact),
    /// Commands retain their existing diagnostic output through the process runner.
    #[serde(other)]
    Other,
}

/// Decodes each Cargo message once and retains the line number for malformed records.
pub(crate) fn compiler_artifacts(output: &str) -> impl Iterator<Item = Result<CompilerArtifact>> + '_ {
    output.lines().enumerate().filter_map(|(index, line)| {
        if !line.starts_with('{') {
            return None;
        }
        match serde_json::from_str(line) {
            Ok(CargoEvent::CompilerArtifact(artifact)) => Some(Ok(artifact)),
            Ok(CargoEvent::Other) => None,
            Err(error) => Some(Err(format!("invalid Cargo message at stdout line {}: {error}", index + 1).into())),
        }
    })
}

/// The two kinds of native output that can be staged or run independently.
#[derive(Clone, Copy)]
pub(crate) enum NativeOutput {
    /// One dynamic library for the running platform from an effective cdylib target.
    Library,
    /// One ordinary executable from a binary target.
    Executable,
}

impl NativeOutput {
    /// Admits only the effective target kind for the selected native role.
    fn matches(self, target: &CargoTarget) -> bool {
        match self {
            Self::Library => target.kind == ["cdylib"] && target.crate_types == ["cdylib"],
            Self::Executable => target.kind == ["bin"],
        }
    }
}

/// Selects the Cargo-reported file for one native target. Sample builds also
/// supply their maintained source root. Duplicate reports of one file are valid.
pub(crate) fn native_artifact(output: &str, manifest: &Path, name: &str, source: Option<&Path>, kind: NativeOutput) -> Result<PathBuf> {
    let manifest = manifest.canonicalize()?;
    let source = source.map(Path::canonicalize).transpose()?;
    let mut selected = BTreeSet::new();
    for artifact in compiler_artifacts(output) {
        let artifact = artifact?;
        let target = artifact.target;
        if target.name != name || artifact.profile.test || !kind.matches(&target) || artifact.manifest_path.canonicalize()? != manifest {
            continue;
        }
        if let Some(source) = &source {
            if target.src_path.canonicalize()? != *source {
                return Err(format!("unexpected Cargo source root for {name}: {}", target.src_path.display()).into());
            }
        }
        match kind {
            NativeOutput::Executable => selected.extend(artifact.executable),
            NativeOutput::Library => {
                selected.extend(
                    artifact
                        .filenames
                        .into_iter()
                        .filter(|path| path.extension().is_some_and(|ext| ext == std::env::consts::DLL_EXTENSION)),
                );
            }
        }
    }
    if selected.len() != 1 {
        return Err(format!(
            "expected one native Cargo artifact for {name} in {}, found {}",
            manifest.display(),
            selected.len()
        )
        .into());
    }
    let path = selected.into_iter().next().expect("one selected artifact");
    require_file(&path)?;
    Ok(path.canonicalize()?)
}

#[cfg(all(test, any(unix, windows)))]
mod tests {
    use super::*;
    use crate::process::Runner;
    use std::fs;

    /// A native selector ignores other target kinds and library sidecars.
    #[test]
    fn native_artifact_selects_reported_library_among_sibling_outputs() -> Result<()> {
        let owner = tempfile::tempdir()?;
        let root = owner.path();
        let manifest = root.join("Cargo.toml");
        let source = root.join("lib.rs");
        let library = root.join(format!("relocated-name{}", std::env::consts::DLL_SUFFIX));
        let sidecar = root.join("library-import.lib");
        for path in [&manifest, &source, &library, &sidecar] {
            fs::write(path, b"artifact")?;
        }
        let event = serde_json::json!({
            "reason": "compiler-artifact", "features": [], "manifest_path": manifest,
            "target": {"name": "probe", "kind": ["cdylib"], "crate_types": ["cdylib"], "src_path": source},
            "profile": {"test": false}, "executable": null, "filenames": [library, sidecar],
        });
        let mut bin = event.clone();
        bin["target"]["kind"] = serde_json::json!(["bin"]);
        bin["target"]["src_path"] = serde_json::json!(root.join("main.rs"));
        let choose = |messages: &str| native_artifact(messages, &manifest, "probe", Some(&source), NativeOutput::Library);
        assert_eq!(choose(&format!("{bin}\n{event}"))?, library.canonicalize()?);
        let mut wrong_type = event;
        wrong_type["target"]["crate_types"] = serde_json::json!(["rlib"]);
        assert!(choose(&wrong_type.to_string()).is_err());
        Ok(())
    }

    /// Cargo's crate-type override applies to reported target data, not just the produced file.
    #[test]
    fn cargo_artifacts_select_a_real_cdylib_override_in_an_alternate_target() -> Result<()> {
        let owner = tempfile::tempdir()?;
        let root = owner.path();
        let manifest = root.join("Cargo.toml");
        let source = root.join("src/lib.rs");
        let alternate = root.join("alternate Cargo output");
        fs::write(
            &manifest,
            "[package]\nname='cargo-artifact-probe'\nversion='0.0.0'\nedition='2024'\n[lib]\ncrate-type=['rlib']\n[workspace]\n",
        )?;
        fs::create_dir(root.join("src"))?;
        fs::write(&source, "pub fn proof() {}\n")?;
        let runner = Runner::new(root.to_path_buf());
        let build = || {
            runner.run(
                "rustup",
                [
                    "run",
                    "1.85.0",
                    "cargo",
                    "rustc",
                    "--offline",
                    "--lib",
                    "--crate-type",
                    "cdylib",
                    "--message-format=json-render-diagnostics",
                    "--target-dir",
                ]
                .into_iter()
                .map(std::ffi::OsStr::new)
                .chain([alternate.as_os_str()]),
            )
        };
        let choose = |messages: &str| native_artifact(messages, &manifest, "cargo_artifact_probe", Some(&source), NativeOutput::Library);
        let messages = build()?;
        let artifact = choose(&messages)?;
        assert!(artifact.starts_with(alternate.canonicalize()?));
        assert_eq!(choose(&build()?)?, artifact);
        assert!(native_artifact(&messages, &manifest, "cargo_artifact_probe", Some(&source), NativeOutput::Executable).is_err());
        Ok(())
    }
}
