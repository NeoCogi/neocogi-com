//! Explicit subprocess policy and temporary source ownership shared by all tasks.
use std::{
    collections::BTreeMap,
    ffi::{OsStr, OsString},
    fs,
    io::{self, BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use tempfile::TempDir;

/// Task failures retain IO, Cargo and semantic-admission context for the CLI.
pub(crate) type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

/// Reports progress without making receipt publication depend on the output stream.
pub(crate) fn progress(arguments: std::fmt::Arguments<'_>) {
    let _ = io::stdout().write_fmt(arguments);
}

/// Mutes a failed progress stream while leaving the child's pipe available for evidence.
fn mirror_progress(mirror: &mut Option<impl Write>, arguments: std::fmt::Arguments<'_>) {
    if mirror.as_mut().is_some_and(|writer| writer.write_fmt(arguments).is_err()) {
        *mirror = None;
    }
}

/// A source root and its explicit inherited child environment; never mutates globals.
#[derive(Clone)]
pub(crate) struct Runner {
    /// Working directory for Cargo and relative fixture inputs; copied source
    /// roots are canonicalized during preparation, after receipt invalidation.
    pub root: PathBuf,
    /// Disk-backed scratch ownership, retained when source discovery is isolated.
    work: PathBuf,
    /// Credentials/tool discovery survive; ambient compiler/loader policy does not.
    pub env: BTreeMap<OsString, OsString>,
}

impl Runner {
    /// Capture an isolated environment with serial tests and caller-selected Cargo jobs.
    pub fn new(root: PathBuf) -> Self {
        Self {
            work: root.join("target/xtask-work"),
            root,
            env: clean_environment(std::env::vars_os()),
        }
    }

    /// Capture stdout for evidence and mirror it to the caller's stdout when available.
    /// Stderr stays live. Exit status always precedes marker admission.
    pub fn run<I, S>(&self, program: impl AsRef<OsStr>, args: I) -> Result<String>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.run_with_mirror(program, args, io::stdout())
    }

    /// Reaps the child before returning even if the progress stream closes.
    pub(crate) fn run_with_mirror<I, S>(&self, program: impl AsRef<OsStr>, args: I, mirror: impl Write) -> Result<String>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let mut command = Command::new(program);
        command
            .args(args)
            .current_dir(&self.root)
            .env_clear()
            .envs(&self.env)
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());
        let mut mirror = Some(mirror);
        mirror_progress(
            &mut mirror,
            format_args!("+ {:?} {:?}\n", command.get_program(), command.get_args().collect::<Vec<_>>()),
        );
        let mut child = command.spawn()?;
        let mut output = String::new();
        let read = (|| -> std::io::Result<()> {
            let mut reader = BufReader::new(child.stdout.take().expect("piped stdout"));
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line)? == 0 {
                    break;
                }
                mirror_progress(&mut mirror, format_args!("{line}"));
                output.push_str(&line);
            }
            Ok(())
        })();
        // Always reap on a decoding/read failure as well as on a nonzero exit.
        if read.is_err() {
            let _ = child.kill();
        }
        let status = child.wait()?;
        read?;
        if !status.success() {
            return Err(format!("command exited {status}: {:?}", command.get_program()).into());
        }
        Ok(output)
    }

    /// Run Cargo using an explicitly selected Rustup toolchain for all children.
    pub fn cargo(&self, toolchain: &str, args: &[&str]) -> Result<String> {
        let mut runner = self.clone();
        runner.env.insert("RUSTUP_TOOLCHAIN".into(), toolchain.into());
        runner.run("rustup", ["run", toolchain, "cargo"].into_iter().chain(args.iter().copied()))
    }

    /// Capture structured discovery output without dumping entire dependency graphs.
    /// Diagnostics remain live on stderr and a nonzero child always fails the task.
    pub fn read<I, S>(&self, program: impl AsRef<OsStr>, args: I) -> Result<String>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let mut command = Command::new(program);
        command.args(args).current_dir(&self.root).env_clear().envs(&self.env).stderr(Stdio::inherit());
        progress(format_args!("+ {:?} {:?}\n", command.get_program(), command.get_args().collect::<Vec<_>>()));
        let output = command.output()?;
        if !output.status.success() {
            return Err(format!("command exited {}: {:?}", output.status, command.get_program()).into());
        }
        Ok(String::from_utf8(output.stdout)?)
    }

    /// Allocate disk-backed scratch in the task's selected checkout output area.
    /// The checkout excludes target from workspace membership so temporary Cargo
    /// projects cannot join it when searching past a copied source workspace.
    pub fn scratch(&self, prefix: &str) -> Result<TempDir> {
        fs::create_dir_all(&self.work)?;
        Ok(tempfile::Builder::new().prefix(prefix).tempdir_in(&self.work)?)
    }

    /// Selected output root; isolated qualification keeps large artifacts on disk.
    pub fn target_dir(&self) -> PathBuf {
        self.env
            .get(&OsString::from("CARGO_TARGET_DIR"))
            .map(PathBuf::from)
            .unwrap_or_else(|| self.root.join("target"))
    }

    /// Separates Cargo configuration discovery from disk-backed build storage.
    /// Only small source files and temporary manifests use the system temp area.
    pub fn isolated(&self, prefix: &str) -> Result<(Workspace, Self)> {
        self.isolated_in(prefix, &std::env::temp_dir())
    }

    /// Creates an isolated owner under the selected temporary source parent.
    /// Keeping that filesystem input explicit also permits alias-path regression
    /// checks without mutating the process-wide temporary-directory environment.
    pub(crate) fn isolated_in(&self, prefix: &str, temporary_root: &Path) -> Result<(Workspace, Self)> {
        let checkout = self
            .root
            .canonicalize()
            .map_err(|error| format!("cannot prepare checkout {}: {error}", self.root.display()))?;
        let temporary_root = temporary_root
            .canonicalize()
            .map_err(|error| format!("cannot prepare temporary source parent {}: {error}", temporary_root.display()))?;
        // Compare canonical identities before changing Windows path spelling.
        // A long child may require the verbatim prefix even when its parent does not.
        if temporary_root.starts_with(&checkout) {
            let setting = if cfg!(windows) { "TMP or TEMP" } else { "TMPDIR" };
            return Err(format!(
                "temporary source parent {} is within checkout {}; set {setting} to a directory outside the checkout",
                temporary_root.display(),
                checkout.display(),
            )
            .into());
        }
        // Publish one resolved spelling for Cargo paths, including macOS aliases.
        // Use an ordinary Win32 spelling where equivalent for native tools.
        let files = tempfile::Builder::new()
            .prefix("neocogi-com-sdk-")
            .tempdir_in(dunce::simplified(&temporary_root))?;
        let work = self.scratch(prefix)?;
        let mut runner = self.clone();
        runner.root = files.path().to_owned();
        runner.work = work.path().join("xtask-work");
        runner.env.insert("CARGO_TARGET_DIR".into(), work.path().join("target").into_os_string());
        runner.temporary_files(runner.root.join("tmp"))?;
        Ok((Workspace { files, work }, runner))
    }

    /// Keep nested test-owned sources in the task's isolated source area.
    /// The separately selected Cargo target retains large outputs on disk.
    /// All three spellings cover Unix and Windows discovery.
    /// Enclosing workspaces must exclude this subtree (tmp directly, target for
    /// outer checkouts) so generated Cargo projects can own their own workspaces.
    pub fn temporary_files(&mut self, directory: PathBuf) -> Result<()> {
        fs::create_dir_all(&directory)?;
        for key in ["TMPDIR", "TMP", "TEMP"] {
            self.env.insert(key.into(), directory.as_os_str().to_owned());
        }
        Ok(())
    }
}

#[cfg(all(test, windows))]
mod windows_tests {
    use super::{Result, Runner, retire};
    use std::{
        fs,
        path::{Component, Path, Prefix},
    };

    /// Windows spelling simplification must not conceal a real descendant.
    #[test]
    fn isolated_windows_sources_reject_a_verbatim_descendant() -> Result<()> {
        let parent = tempfile::tempdir()?;
        let checkout = parent.path().join("checkout");
        let descendant = checkout.join("a".repeat(180)).join("b".repeat(120));
        fs::create_dir_all(&descendant)?;
        let checkout = checkout.canonicalize()?;
        let descendant = descendant.canonicalize()?;
        assert!(matches!(dunce::simplified(&checkout).components().next(), Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::Disk(_))));
        assert!(
            matches!(dunce::simplified(&descendant).components().next(), Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::VerbatimDisk(_)))
        );
        let error = Runner::new(checkout.clone())
            .isolated_in("verbatim-descendant-", &descendant)
            .err()
            .expect("long temporary source parent is inside the checkout");
        assert!(error.to_string().contains("is within checkout"), "{error}");
        assert_eq!(fs::read_dir(descendant)?.count(), 0);
        assert!(!checkout.join("target").exists());
        Ok(())
    }

    /// Source ownership resolves aliases without forcing ordinary temporary
    /// paths into the extended namespace inherited by nested native builds.
    #[test]
    fn isolated_windows_sources_keep_native_linker_paths_compatible() -> Result<()> {
        let parent = tempfile::Builder::new().prefix("native path é ").tempdir()?;
        let canonical = parent.path().canonicalize()?;
        let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize()?;
        let (owner, mut runner) = Runner::new(checkout).isolated_in("native-path-", &canonical)?;
        let source = owner.path().to_owned();
        let result = (|| {
            assert!(matches!(source.components().next(), Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::Disk(_))));
            assert_eq!(source.canonicalize()?.parent(), Some(canonical.as_path()));
            assert_eq!(runner.root, source);
            for name in ["TMPDIR", "TMP", "TEMP"] {
                assert_eq!(runner.env.get(std::ffi::OsStr::new(name)), Some(&source.join("tmp").into_os_string()));
            }
            fs::write(
                source.join("Cargo.toml"),
                "[package]\nname='native-link-path'\nversion='0.0.0'\nedition='2024'\n[workspace]\n[lib]\ncrate-type=['cdylib']\npath='lib.rs'\n",
            )?;
            fs::write(
                source.join("lib.rs"),
                "#[unsafe(no_mangle)] pub extern \"C\" fn native_path_control() -> u32 { 17 }\n",
            )?;
            // Match the failing fixture: a nested target inherited from the
            // temporary source tree, not the outer checkout's output directory.
            let target = source.join("tmp/implementation-target");
            runner.env.insert("CARGO_TARGET_DIR".into(), target.clone().into_os_string());
            runner.cargo("stable", &["build", "--offline"])?;
            assert!(target.join("debug/native_link_path.dll").is_file());
            Ok(())
        })();
        retire(owner, result)?;
        assert!(!source.exists());
        Ok(())
    }
}

/// Remove inherited build/loader overrides while retaining OS discovery and auth.
/// Case-specific settings are applied to cloned runners after this boundary.
pub(crate) fn clean_environment(values: impl IntoIterator<Item = (OsString, OsString)>) -> BTreeMap<OsString, OsString> {
    let mut env: BTreeMap<_, _> = values
        .into_iter()
        .filter(|(key, _)| {
            let name = key.to_string_lossy().to_ascii_uppercase();
            !name.starts_with("CARGO_PROFILE_")
                && !name.starts_with("CARGO_TARGET_")
                && !name.starts_with("RUSTUP_TOOLCHAIN")
                && !matches!(
                    name.as_str(),
                    "CARGO"
                        | "RUSTC"
                        | "RUSTC_WRAPPER"
                        | "RUSTC_WORKSPACE_WRAPPER"
                        | "RUSTFLAGS"
                        | "CARGO_ENCODED_RUSTFLAGS"
                        | "RUSTDOC"
                        | "RUSTDOCFLAGS"
                        | "CARGO_ENCODED_RUSTDOCFLAGS"
                        | "CARGO_BUILD_TARGET"
                        | "CARGO_BUILD_TARGET_DIR"
                        | "CARGO_BUILD_BUILD_DIR"
                        | "CARGO_BUILD_WARNINGS"
                        | "CARGO_BUILD_RUSTFLAGS"
                        | "CARGO_BUILD_RUSTC"
                        | "CARGO_BUILD_RUSTC_WRAPPER"
                        | "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER"
                        | "CARGO_BUILD_RUSTDOC"
                        | "CARGO_BUILD_RUSTDOCFLAGS"
                        | "MIRIFLAGS"
                        | "MIRI_SYSROOT"
                        | "ASAN_OPTIONS"
                        | "LSAN_OPTIONS"
                        | "TSAN_OPTIONS"
                        | "LD_LIBRARY_PATH"
                        | "DYLD_LIBRARY_PATH"
                        | "DYLD_FALLBACK_LIBRARY_PATH"
                        | "RUST_TEST_THREADS"
                        | "RUST_TEST_NOCAPTURE"
                        | "NC_COM_TEST_GETTER_ORIGIN"
                )
        })
        .collect();
    env.insert("RUST_TEST_THREADS".into(), "1".into());
    env
}

/// Copy regular repository files recursively; targets and private evidence stay out.
/// Source fixtures are build inputs, not copies of the Git repository or reviews.
pub(crate) fn copy_tree(source: &Path, destination: &Path) -> Result<()> {
    fs::create_dir_all(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        if matches!(entry.file_name().to_str(), Some("target" | ".git" | "__pycache__" | "plans" | "reviews")) {
            continue;
        }
        let target = destination.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), target)?;
        } else {
            return Err(format!("unsupported source fixture entry: {}", entry.path().display()).into());
        }
    }
    Ok(())
}

/// Own a complete source fixture, keeping compile-time embedded paths alive.
/// Normal completion uses explicit close so cleanup failure prevents a green task.
pub(crate) fn sources(runner: &Runner) -> Result<(Workspace, Runner)> {
    let (owner, isolated) = runner.isolated("sources-")?;
    for relative in [
        "crates",
        "schemas",
        "tests",
        "tools/neocogi-inspect",
        "tools/xtask",
        "examples/com-plugin",
        "examples/com-host",
        "examples/getting-started",
        "examples/schemas",
        "docs",
    ] {
        copy_tree(&runner.root.join(relative), &owner.path().join(relative))?;
    }
    // All-target checks compile the Markdown test that embeds the proof map.
    // Copy only its source file so Lake build products stay outside the fixture.
    fs::create_dir(owner.path().join("proof"))?;
    for relative in ["README.md", "proof/README.md", "LICENSE-MIT", "rustfmt.toml", "Cargo.lock", "Cargo.toml"] {
        fs::copy(runner.root.join(relative), owner.path().join(relative))?;
    }
    Ok((owner, isolated))
}

/// Owns portable SDK sources outside nightly configuration discovery and their
/// separate disk-backed outputs. Neither location may outlive task teardown.
pub(crate) struct Workspace {
    /// Small inputs, without checkout Cargo or toolchain configuration.
    files: TempDir,
    /// Large artifacts and nested task scratch on the checkout filesystem.
    work: TempDir,
}
impl Workspace {
    /// Source root supplied to Cargo and retained while embedded paths are used.
    pub fn path(&self) -> &Path {
        self.files.path()
    }
}

/// Explicit cleanup shared by ordinary scratch and isolated source/output owners.
pub(crate) trait TaskOwner {
    /// Attempts teardown of every owned location before reporting success.
    fn close(self) -> std::io::Result<()>;
}
impl TaskOwner for TempDir {
    fn close(self) -> std::io::Result<()> {
        TempDir::close(self)
    }
}
impl TaskOwner for Workspace {
    fn close(self) -> std::io::Result<()> {
        let files = self.files.close();
        let work = self.work.close();
        match (files, work) {
            (Ok(()), Ok(())) => Ok(()),
            (Err(error), Ok(())) | (Ok(()), Err(error)) => Err(error),
            (Err(files), Err(work)) => Err(std::io::Error::other(format!("source cleanup: {files}; output cleanup: {work}"))),
        }
    }
}

/// Require the requested artifact itself to exist and contain bytes.
pub(crate) fn require_file(path: &Path) -> Result<()> {
    if !path.is_file() || path.metadata()?.len() == 0 {
        return Err(format!("missing or empty artifact: {}", path.display()).into());
    }
    Ok(())
}

/// Explicit teardown precedes success, and secondary teardown errors retain context.
pub(crate) fn retire<T>(owner: impl TaskOwner, result: Result<T>) -> Result<T> {
    match (result, owner.close()) {
        (Ok(value), Ok(())) => Ok(value),
        (Err(error), Ok(())) => Err(error),
        (Ok(_), Err(error)) => Err(format!("task cleanup failed: {error}").into()),
        (Err(error), Err(cleanup)) => Err(format!("{error}; task cleanup also failed: {cleanup}").into()),
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::{Result, Runner, retire};
    use std::{fs, os::unix::fs::symlink, path::Path};

    /// Cargo must see one SDK identity when a registry patch and a relative path
    /// reach the same crate below a temporary-parent alias, as on macOS /var.
    #[test]
    fn isolated_alias_paths_keep_one_cargo_package_identity() -> Result<()> {
        let parent = tempfile::tempdir()?;
        let physical = parent.path().join("physical");
        let alias = parent.path().join("alias");
        fs::create_dir(&physical)?;
        symlink(&physical, &alias)?;
        let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize()?;
        for temporary_root in [&physical, &alias] {
            let (owner, runner) = Runner::new(checkout.clone()).isolated_in("alias-identity-", temporary_root)?;
            let source = owner.path().to_owned();
            let target = runner.target_dir();
            let result = (|| {
                fs::write(
                    source.join("Cargo.toml"),
                    "[workspace]\nresolver='3'\nmembers=['sdk','bridge','consumer']\nexclude=['tmp']\n",
                )?;
                for name in ["sdk", "bridge", "consumer"] {
                    fs::create_dir_all(source.join(name).join("src"))?;
                }
                fs::write(
                    source.join("sdk/Cargo.toml"),
                    "[package]\nname='path-alias-sdk'\nversion='0.0.0'\nedition='2024'\n",
                )?;
                fs::write(source.join("sdk/src/lib.rs"), "pub struct Marker;\n")?;
                fs::write(
                    source.join("bridge/Cargo.toml"),
                    "[package]\nname='path-alias-bridge'\nversion='0.0.0'\nedition='2024'\n[dependencies]\npath-alias-sdk={path='../sdk'}\n",
                )?;
                fs::write(
                    source.join("bridge/src/lib.rs"),
                    "pub fn make() -> path_alias_sdk::Marker { path_alias_sdk::Marker }\n",
                )?;
                fs::write(
                    source.join("consumer/Cargo.toml"),
                    "[package]\nname='path-alias-consumer'\nversion='0.0.0'\nedition='2024'\n[dependencies]\npath-alias-sdk='=0.0.0'\npath-alias-bridge={path='../bridge'}\n",
                )?;
                fs::write(
                    source.join("consumer/src/main.rs"),
                    "fn main() { let _: path_alias_sdk::Marker = path_alias_bridge::make(); println!(\"one-sdk\"); }\n",
                )?;
                fs::create_dir(source.join(".cargo"))?;
                let path = toml::Value::String(source.join("sdk").to_str().unwrap().into());
                fs::write(
                    source.join(".cargo/config.toml"),
                    format!("[patch.crates-io]\npath-alias-sdk={{path={path}}}\n"),
                )?;
                let output = runner.cargo("1.85.0", &["run", "--offline", "--manifest-path", "consumer/Cargo.toml"])?;
                assert_eq!(output.trim(), "one-sdk");
                let graph: serde_json::Value =
                    serde_json::from_str(&runner.read("rustup", ["run", "1.85.0", "cargo", "metadata", "--offline", "--format-version=1"])?)?;
                let packages = graph["packages"].as_array().unwrap();
                assert_eq!(packages.iter().filter(|p| p["name"] == "path-alias-sdk").count(), 1);
                assert_eq!(source, source.canonicalize()?);
                assert_eq!(runner.root, source);
                for name in ["TMPDIR", "TMP", "TEMP"] {
                    assert_eq!(runner.env.get(std::ffi::OsStr::new(name)), Some(&source.join("tmp").into_os_string()));
                }
                Ok(())
            })();
            retire(owner, result)?;
            assert!(!source.exists());
            assert!(!target.exists());
        }
        Ok(())
    }
}
