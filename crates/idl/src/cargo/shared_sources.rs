//! Shared source imports with consumer-owned Rust generation, independent of Cargo links.

use std::{
    collections::{BTreeMap, btree_map::Entry},
    fs,
    path::{Path, PathBuf},
};

use super::{BuildError, BuildOutput, GraphModule, GraphRecord, GRAPH_SCHEMA, ModuleSources, required_path, write_emissions, generate_module_emission};
use crate::generate::{GenerationBatch, RustModulePaths, RustPath};

/// Generates selected modules directly from shared IDL namespace trees.
///
/// Each consuming crate runs its own build and owns its generated files. No
/// package, Cargo `links` owner, `DEP_*` exchange, runtime or registry is created.
/// Imported source is resolved from the configured roots and participates in the normal
/// canonical ABI computation. Rust locations affect generated paths, never ABI
/// identity. Two consumers may therefore generate the same contract independently.
///
/// Register every reachable non-bundled module either with [`Self::module`] to
/// emit local bindings, or [`Self::import`] to use Rust definitions already
/// exposed by an ordinary library. The latter is useful when a Rust helper API
/// passes its own generated values directly; it is not needed for COM calls.
/// The compiler supplies `neocogi.lang` through standard source references.
/// Registering a local emission or Rust import route for it fails with EIDL067.
#[derive(Clone, Debug)]
pub struct SharedSources {
    /// Source roots, relative to the consuming manifest unless absolute.
    roots: Vec<PathBuf>,
    /// Requested local emissions and explicit external Rust binding locations.
    bindings: Vec<Binding>,
    /// Optional Cargo rename of the SDK dependency.
    sdk_path: Option<String>,
}

/// One declared Rust location with an explicit source-generation policy.
#[derive(Clone, Debug)]
struct Binding {
    /// Exact dotted IDL module name; also determines its source path.
    module: String,
    /// Authored spelling whose validity is checked before discovery.
    rust_path: String,
    /// Whether this consumer emits the module rather than importing Rust types.
    emission: Emission,
}

/// One validated route supplies discovery, Rust emission and graph metadata.
struct AdmittedBinding<'a> {
    /// Canonical segments compared for equivalent optional root separators.
    path: RustPath,
    /// First accepted spelling, preserved in serialized graph records.
    spelling: &'a str,
    /// Local emission or ordinary Rust import.
    emission: Emission,
}

/// Distinguishes local generation from ordinary Rust imports without hidden fallback.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Emission {
    /// Generate this consumer's independent Rust definitions.
    Local,
    /// Resolve source for ABI identity but use an existing library's Rust types.
    Imported,
}

impl SharedSources {
    /// Selects a shared directory containing file and multipart module sources.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            roots: vec![root.into()],
            bindings: Vec::new(),
            sdk_path: None,
        }
    }

    /// Adds a source root owned by another subsystem.
    ///
    /// Paths are relative to the consuming manifest unless absolute. Every
    /// reachable module must have exactly one source owner across all roots;
    /// root order never chooses between conflicting definitions. Repeating the
    /// same canonical root is harmless.
    pub fn include_root(mut self, root: impl Into<PathBuf>) -> Self {
        self.roots.push(root.into());
        self
    }

    /// Emits a module at the supplied crate-rooted Rust location.
    /// Use an explicit self alias when the path names the consuming crate itself.
    pub fn module(mut self, module: impl Into<String>, rust_path: impl Into<String>) -> Self {
        self.bindings.push(Binding {
            module: module.into(),
            rust_path: rust_path.into(),
            emission: Emission::Local,
        });
        self
    }

    /// Uses an ordinary dependency's generated Rust definitions for an import.
    /// Source still comes from the shared roots and is checked in this build.
    /// Emitted uses certify the selected Rust type's own resolved declaration
    /// identity at compilation; matching module constants alone are insufficient.
    /// A surviving authored closed-interface import forwards all five public
    /// names from this route, so supplying facades must expose the complete
    /// trait/Abi/VTable/VtblFor/Wrapper family. Marker checks do not certify
    /// arbitrary independently authored sibling aliases; inherited code keeps
    /// using checked marker associations. Native value imports forward one name.
    pub fn import(mut self, module: impl Into<String>, rust_path: impl Into<String>) -> Self {
        self.bindings.push(Binding {
            module: module.into(),
            rust_path: rust_path.into(),
            emission: Emission::Imported,
        });
        self
    }

    /// Routes generated support through a renamed Cargo SDK dependency.
    pub fn sdk_path(mut self, path: impl Into<String>) -> Self {
        self.sdk_path = Some(path.into());
        self
    }

    /// Builds from Cargo's manifest directory into this consumer's `OUT_DIR`.
    /// Emits source rerun instructions, but no Cargo ownership metadata.
    /// Use source-only watched directories for incremental builds. A watched
    /// directory containing Cargo's OUT_DIR can trigger repeated generation.
    /// All requested generation and graph encoding complete before output work;
    /// filesystem finishing and publication can still fail with partial effects.
    pub fn build(self) -> Result<Vec<BuildOutput>, BuildError> {
        let manifest = required_path("CARGO_MANIFEST_DIR")?;
        let roots = self.roots.iter().map(|root| manifest.join(root)).collect::<Vec<_>>();
        self.build_at(&roots, &required_path("OUT_DIR")?)
    }

    /// Generates at explicit paths, with no dependency on process environment.
    /// All source admission, generation and graph encoding precede output work.
    /// Physical provenance finishing and publication remain fallible filesystem phases.
    fn build_at(&self, source_roots: &[PathBuf], output: &Path) -> Result<Vec<BuildOutput>, BuildError> {
        let mut bindings = BTreeMap::new();
        for binding in &self.bindings {
            if crate::standard::is_reserved_module(&binding.module) {
                return Err(BuildError::Resolve(
                    crate::ResolutionError {
                        diagnostics: vec![crate::standard::reserved_owner_diagnostic(&binding.module)],
                    }
                    .into(),
                ));
            }
            let name = binding.module.as_str();
            let path = RustPath::validate_location(name, &binding.rust_path).map_err(|error| BuildError::Idl(error.to_string()))?;
            match bindings.entry(name) {
                Entry::Vacant(slot) => {
                    slot.insert(AdmittedBinding {
                        path,
                        spelling: &binding.rust_path,
                        emission: binding.emission,
                    });
                }
                Entry::Occupied(slot) => {
                    if slot.get().path != path {
                        return Err(BuildError::Idl(format!("conflicting Rust locations for IDL module {name:?}")));
                    }
                    if slot.get().emission != binding.emission {
                        return Err(BuildError::Idl(format!("module {name:?} cannot be both locally generated and imported")));
                    }
                }
            }
        }
        let local = bindings
            .iter()
            .filter_map(|(&name, binding)| (binding.emission == Emission::Local).then_some(name));
        let mut pending = local.clone().map(str::to_owned).collect::<Vec<_>>();
        let Some(first) = local.clone().next() else {
            return Err(BuildError::Idl("shared source build requires at least one local module".into()));
        };
        let mut modules = BTreeMap::new();
        let mut roots = BTreeMap::new();
        // Only the overlap warning depends on finding a canonical output path.
        let mut watch_output = output.canonicalize().ok();
        while let Some(name) = pending.pop() {
            if crate::is_bundled_module(&name) || modules.contains_key(&name) {
                continue;
            }
            let route = bindings
                .get(name.as_str())
                .ok_or_else(|| BuildError::Idl(format!("shared IDL import {name:?} has no local or imported Rust location")))?;
            let (root, sources) = load_sources(source_roots, &name, &mut watch_output)?;
            roots.insert(name.clone(), root);
            let parsed = sources.parse()?;
            pending.extend(parsed.externals.iter().map(|external| external.module.clone()));
            let record = GraphModule {
                sources,
                rust_path: Some(route.spelling.to_owned()),
            };
            modules.insert(name, (record, parsed, &route.path));
        }
        let mut records = BTreeMap::new();
        let mut parsed = Vec::with_capacity(modules.len());
        let mut paths = BTreeMap::new();
        // Only discovered authored modules emit routes. Move parsed sources into
        // the resolver in canonical order without copying their declaration trees.
        for (name, (record, module, path)) in modules {
            paths.insert(name.clone(), path.clone());
            records.insert(name, record);
            parsed.push(module);
        }
        let resolved = crate::resolve_modules(parsed).map_err(BuildError::Resolve)?;
        super::emit_warnings(&resolved);
        let mut paths = RustModulePaths::from_validated_modules(paths);
        if let Some(path) = &self.sdk_path {
            paths.set_sdk_path(path).map_err(|source| BuildError::Idl(source.to_string()))?;
        }
        let batch = GenerationBatch::new(&resolved, &paths).map_err(|source| BuildError::Generation { module: first.to_owned(), source })?;
        let mut emissions = Vec::new();
        for name in local {
            emissions.push(generate_module_emission(
                &batch,
                name,
                output,
                None,
                "// Consumer-owned bindings from shared IDL sources; no Cargo links owner.",
            )?);
        }
        let graph = GraphRecord {
            schema: GRAPH_SCHEMA,
            modules: records,
            source_roots: roots,
        };
        let path = output.join("neocogi-idl-graph.json");
        let bytes = graph.encode(&path)?;
        fs::create_dir_all(output).map_err(|source| BuildError::Io {
            operation: "create generated output directory",
            path: output.to_owned(),
            source,
        })?;
        write_emissions(emissions, &graph.source_roots, &resolved, output, &bytes)
    }
}

/// Finds one authoritative module across subsystem roots before any output is
/// written. File/directory conflicts and distinct roots claiming the same name
/// are errors, rather than order-dependent shadowing. Filesystem failures retain
/// their IO cause; only an absent candidate is ignored.
fn load_sources(roots: &[PathBuf], name: &str, watch_output: &mut Option<PathBuf>) -> Result<(PathBuf, ModuleSources), BuildError> {
    let relative = PathBuf::from(name.replace('.', "/"));
    let file = relative.with_extension("ncidl");
    let mut owner: Option<(PathBuf, PathBuf)> = None;
    for root in roots {
        for (candidate, directory) in [(&relative, true), (&file, false)] {
            let path = root.join(candidate);
            let metadata = match fs::metadata(&path) {
                Ok(metadata) => {
                    watch_source(&path, metadata.is_dir(), watch_output);
                    metadata
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    watch_missing_source(&path, watch_output)?;
                    continue;
                }
                Err(source) => {
                    return Err(BuildError::Io {
                        operation: "inspect shared IDL source",
                        path,
                        source,
                    });
                }
            };
            if metadata.is_dir() != directory || (!directory && !metadata.is_file()) {
                return Err(BuildError::Idl(format!("shared IDL source has unexpected file kind: {}", path.display())));
            }
            let canonical_root = fs::canonicalize(root).map_err(|source| BuildError::Io {
                operation: "canonicalize shared IDL root",
                path: root.clone(),
                source,
            })?;
            if let Some((prior_root, prior_candidate)) = &owner {
                if prior_root == &canonical_root && prior_candidate == candidate {
                    continue;
                }
                return Err(BuildError::Idl(format!(
                    "shared module {name:?} has ambiguous source owners: {} and {} (including both file and directory forms)",
                    prior_root.join(prior_candidate).display(),
                    path.display(),
                )));
            }
            owner = Some((canonical_root, candidate.clone()));
        }
    }
    let (root, candidate) = owner.ok_or_else(|| BuildError::Idl(format!("shared module {name:?} has no source in the configured roots")))?;
    let sources = ModuleSources::load(&root, &candidate)?;
    for (part, _) in sources.parts() {
        println!("cargo::rerun-if-changed={}", root.join(part).display());
    }
    Ok((root, sources))
}

/// Watches directory membership for an absent source candidate. Cargo treats a
/// missing rerun-if-changed path as dirty on every build. Watching its nearest
/// existing parent catches later creation. For caching, watched directories
/// must contain only inputs, since Cargo also notices writes made by the build.
fn watch_missing_source(path: &Path, watch_output: &mut Option<PathBuf>) -> Result<(), BuildError> {
    for parent in path.ancestors().skip(1) {
        match fs::metadata(parent) {
            Ok(metadata) if metadata.is_dir() => {
                watch_source(parent, true, watch_output);
                return Ok(());
            }
            Ok(_) => return Err(BuildError::Idl(format!("shared source ancestor is not a directory: {}", parent.display()))),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(source) => {
                return Err(BuildError::Io {
                    operation: "inspect shared source parent",
                    path: parent.to_owned(),
                    source,
                });
            }
        }
    }
    Err(BuildError::Idl(format!("shared source has no existing parent: {}", path.display())))
}

/// Emits the exact existing watch and advises about confirmed output overlap.
/// Directory canonicalization is advisory and never suppresses a watch.
fn watch_source(path: &Path, directory: bool, watch_output: &mut Option<PathBuf>) {
    println!("cargo::rerun-if-changed={}", path.display());
    if let Some(output) = watch_output.take_if(|output| directory && path.canonicalize().is_ok_and(|watch| output.starts_with(watch))) {
        println!(
            "cargo::warning=shared IDL watch {} contains Cargo OUT_DIR {}. Use a dedicated schema directory or put Cargo build output outside the watched inputs to cache unchanged builds.",
            path.display(),
            output.display(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// Multi-module outputs remain distinct for separator and case variants,
    /// including on case-insensitive filesystems. Rust paths never affect ABI.
    #[test]
    fn independent_outputs_preserve_exact_module_names_and_source_provenance() {
        let work = tempfile::tempdir().unwrap();
        let root = work.path().join("idl");
        let names = ["a_b.c", "a.b_c", "Case.same", "case.same"];
        let mut request = SharedSources::new(&root).import("unused.module", "unused::module");
        for (index, name) in names.into_iter().enumerate() {
            let source = root.join(name.replace('.', "/")).with_extension("ncidl");
            fs::create_dir_all(source.parent().unwrap()).unwrap();
            fs::write(&source, "struct Value { value: u32 }").unwrap();
            request = request.module(name, format!("first::module{index}"));
        }
        let output = work.path().join("generated");
        let before = crate::generate::STREAM_ANALYSES.get();
        let first = request.build_at(std::slice::from_ref(&root), &output).unwrap();
        assert_eq!(crate::generate::STREAM_ANALYSES.get() - before, 1, "one analysis for four outputs");
        let second = names
            .into_iter()
            .enumerate()
            .fold(SharedSources::new(&root), |request, (index, name)| {
                request.module(name, format!("second::module{index}"))
            })
            .build_at(std::slice::from_ref(&root), &work.path().join("another consumer"))
            .unwrap();
        let filenames = first
            .iter()
            .map(|module| module.include.file_name().unwrap().to_str().unwrap().to_ascii_lowercase())
            .collect::<BTreeSet<_>>();
        assert_eq!(filenames.len(), 4);
        for (left, right) in first.iter().zip(&second) {
            assert_eq!(left.module_name, right.module_name);
            assert_eq!(left.module_id, right.module_id);
            assert_eq!(left.abi_fingerprint, right.abi_fingerprint);
            let map: crate::RustSourceMap = serde_json::from_slice(&fs::read(&left.source_map).unwrap()).unwrap();
            assert_eq!(map.generated_file, left.bindings.file_name().unwrap().to_str().unwrap());
            for source in map.sources {
                assert!(output.join(source.location.unwrap()).exists());
            }
        }
    }

    /// Missing explicit Rust imports and ambiguous filesystem owners fail before output.
    #[test]
    fn rejects_unmapped_imports_and_ambiguous_source_owners() {
        let work = tempfile::tempdir().unwrap();
        let root = work.path().join("idl");
        fs::create_dir_all(root.join("proof")).unwrap();
        fs::write(
            root.join("proof/root.ncidl"),
            "extern proof.value; use proof.value::Value; struct Root { value: Value }",
        )
        .unwrap();
        fs::write(root.join("proof/value.ncidl"), "struct Value { value: u32 }").unwrap();
        let output = work.path().join("output");
        let request = SharedSources::new(&root).module("proof.root", "consumer::root");
        assert!(
            request
                .build_at(std::slice::from_ref(&root), &output)
                .unwrap_err()
                .to_string()
                .contains("no local or imported Rust location")
        );
        assert!(!output.exists());
        fs::create_dir(root.join("proof/root")).unwrap();
        let request = request.import("proof.value", "values::api");
        assert!(
            request
                .build_at(std::slice::from_ref(&root), &output)
                .unwrap_err()
                .to_string()
                .contains("both file and directory")
        );
        assert!(!output.exists());
    }

    /// Local/import conflicts and different Rust paths cannot silently select a winner.
    #[test]
    fn rejects_conflicting_binding_policies_and_paths() {
        let work = tempfile::tempdir().unwrap();
        for request in [
            SharedSources::new(work.path())
                .module("proof.value", "one::value")
                .import("proof.value", "one::value"),
            SharedSources::new(work.path())
                .module("proof.value", "one::value")
                .module("proof.value", "two::value"),
            SharedSources::new(work.path()).module("../escape", "one::value"),
            SharedSources::new(work.path()).module("proof.value", "crate::value"),
            SharedSources::new(work.path()).import("proof.value", "one::value"),
        ] {
            assert!(request.build_at(&[work.path().to_owned()], &work.path().join("output")).is_err());
            assert!(!work.path().join("output").exists());
        }
    }

    /// Compiler-owned bindings cannot be configured regardless of authored use.
    #[test]
    fn reserved_rust_routes_reject_before_source_discovery_and_output() {
        let work = tempfile::tempdir().unwrap();
        let root = work.path().join("idl");
        fs::create_dir_all(root.join("proof")).unwrap();
        let output = work.path().join("output");
        let entry = root.join("proof/root.ncidl");
        for (source, valid) in [
            ("struct Root { value: u32 }", true),
            ("struct Root { value: ComOption<u32> }", true),
            ("extern neocogi.lang; use neocogi.lang::ComOption; struct Root { value: ComOption<u32> }", true),
            ("struct", false),
        ] {
            fs::write(&entry, source).unwrap();
            let request = SharedSources::new(&root).module("proof.root", "consumer::root");
            if valid {
                let generated = request.clone().build_at(std::slice::from_ref(&root), &work.path().join("control")).unwrap();
                assert_eq!(generated.len(), 1);
                assert_eq!(generated[0].module_name, "proof.root");
            }
            for (module, bad) in ["neocogi.lang", "builtins"].into_iter().flat_map(|module| {
                [
                    (module, request.clone().module(module, "consumer::reserved")),
                    (module, request.clone().import(module, "supplier::reserved")),
                ]
            }) {
                let reject = |output: &Path| {
                    let error = bad.build_at(std::slice::from_ref(&root), output).unwrap_err();
                    let BuildError::Resolve(crate::ModuleGraphError::Resolution(error)) = error else {
                        panic!("wrong rejection: {error:?}")
                    };
                    assert_eq!(error.diagnostics[0].code, "EIDL067");
                    assert!(error.to_string().contains(&format!("{module} is reserved")), "{error}");
                };
                reject(&output);
                assert!(!output.exists());
                fs::create_dir(&output).unwrap();
                fs::write(output.join("include.rs"), "last good include").unwrap();
                reject(&output);
                assert_eq!(fs::read_to_string(output.join("include.rs")).unwrap(), "last good include");
                assert_eq!(fs::read_dir(&output).unwrap().count(), 1);
                fs::remove_dir_all(&output).unwrap();
            }
        }
    }

    /// Equivalent requested paths retain the first spelling and skip unused routes.
    #[test]
    fn canonical_routes_preserve_first_spelling_and_omit_unreachable_imports() {
        let work = tempfile::tempdir().unwrap();
        let root = work.path().join("idl");
        let output = work.path().join("output");
        fs::create_dir_all(root.join("proof")).unwrap();
        let build = |request: SharedSources| {
            let modules = request.build_at(std::slice::from_ref(&root), &output).unwrap();
            assert_eq!(modules.len(), 1);
            (
                fs::read(output.join("neocogi-idl-graph.json")).unwrap(),
                fs::read(&modules[0].bindings).unwrap(),
            )
        };
        for ty in ["u32", "ComOption<u32>"] {
            fs::write(root.join("proof/root.ncidl"), format!("struct Root {{ value: {ty} }}")).unwrap();
            let without_root = SharedSources::new(&root).module("proof.root", "consumer::root");
            let baseline = build(without_root.clone());
            assert_eq!(
                build(without_root.module("proof.root", "::consumer::root").import("unused.route", "unused::route")),
                baseline
            );
            let reversed = build(
                SharedSources::new(&root)
                    .module("proof.root", "::consumer::root")
                    .module("proof.root", "consumer::root"),
            );
            assert_eq!(reversed.1, baseline.1);
            let graph: serde_json::Value = serde_json::from_slice(&reversed.0).unwrap();
            assert_eq!(graph["modules"]["proof.root"]["rust_path"], "::consumer::root");
        }
    }

    /// Even unreachable registrations use logical admission before source lookup
    /// or publication; an existing output remains byte-for-byte untouched.
    #[test]
    fn invalid_unused_logical_registrations_preserve_output() {
        let work = tempfile::tempdir().unwrap();
        let output = work.path().join("output");
        fs::create_dir(&output).unwrap();
        let sentinel = output.join("existing");
        fs::write(&sentinel, b"unchanged").unwrap();
        for invalid in ["proof.type", "proof.gen", "proof._", "proof.r#ordinary", "proof.Café", "proof..value"] {
            let request = SharedSources::new(work.path())
                .module("proof.root", "consumer::root")
                .import(invalid, "values::api");
            let error = request.build_at(&[work.path().to_owned()], &output).unwrap_err().to_string();
            assert!(error.contains("invalid IDL module"), "{error}");
            assert!(error.contains(invalid), "{error}");
            assert_eq!(fs::read(&sentinel).unwrap(), b"unchanged");
            assert_eq!(fs::read_dir(&output).unwrap().count(), 1);
        }
    }
    /// The source map must resolve the original Unix path for each authored part.
    #[cfg(unix)]
    #[test]
    fn shared_source_maps_preserve_literal_backslashes_in_roots_and_parts() {
        let work = tempfile::tempdir().unwrap();
        let root = work.path().join(r"project\idl");
        let parts = [r"proof/value/packet\parts.ncidl", "proof/value/packet/parts.ncidl"];
        for (part, name) in parts.into_iter().zip(["First", "Second"]) {
            let path = root.join(part);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, format!("struct {name} {{ value: u32 }}")).unwrap();
        }
        let output = work.path().join("generated");
        let built = SharedSources::new(&root)
            .module("proof.value", "example::value")
            .build_at(std::slice::from_ref(&root), &output)
            .unwrap();
        let map: crate::RustSourceMap = serde_json::from_slice(&fs::read(&built[0].source_map).unwrap()).unwrap();
        for part in parts {
            let file = map.sources.iter().find(|file| file.path == part).unwrap();
            assert_eq!(
                output.join(file.location.as_ref().unwrap()).canonicalize().unwrap(),
                root.join(part).canonicalize().unwrap()
            );
        }
    }

    /// Separate subsystem roots resolve one graph with accurate source locations;
    /// duplicate roots are harmless, while a competing owner fails before output.
    #[test]
    fn subsystem_roots_resolve_imports_without_shadowing() {
        let work = tempfile::tempdir().unwrap();
        let com = work.path().join("com/schemas");
        let ui = work.path().join("ui/schemas");
        fs::create_dir_all(com.join("proof")).unwrap();
        fs::create_dir_all(ui.join("proof")).unwrap();
        fs::write(com.join("proof/value.ncidl"), "struct Value { value: u32 }").unwrap();
        fs::write(
            ui.join("proof/root.ncidl"),
            "extern proof.value; use proof.value::Value; struct Root { value: Value }",
        )
        .unwrap();
        let request = SharedSources::new(&ui)
            .include_root(&com)
            .include_root(ui.join("."))
            .module("proof.root", "consumer::root")
            .module("proof.value", "consumer::value");
        let output = work.path().join("output");
        request.build_at(&request.roots, &output).unwrap();
        let graph: GraphRecord = serde_json::from_slice(&fs::read(output.join("neocogi-idl-graph.json")).unwrap()).unwrap();
        assert_eq!(graph.source_roots["proof.root"], fs::canonicalize(&ui).unwrap());
        assert_eq!(graph.source_roots["proof.value"], fs::canonicalize(&com).unwrap());
        let before = fs::read(output.join("neocogi-idl-graph.json")).unwrap();
        fs::copy(com.join("proof/value.ncidl"), ui.join("proof/value.ncidl")).unwrap();
        let error = request.build_at(&request.roots, &output).unwrap_err();
        assert!(error.to_string().contains("ambiguous source owners"), "{error}");
        assert_eq!(fs::read(output.join("neocogi-idl-graph.json")).unwrap(), before);
        let fresh = work.path().join("fresh-output");
        assert!(request.build_at(&request.roots, &fresh).is_err());
        assert!(!fresh.exists());
    }

    /// IO failures stay distinguishable from a missing source namespace.
    #[cfg(unix)]
    #[test]
    fn source_inspection_preserves_io_failures() {
        let work = tempfile::tempdir().unwrap();
        let blocker = work.path().join("not-a-directory");
        fs::write(&blocker, "file").unwrap();
        let error = load_sources(&[blocker], "proof.value", &mut None).unwrap_err();
        assert!(matches!(error, BuildError::Io { .. }), "{error}");
        let missing = load_sources(&[work.path().join("missing")], "proof.value", &mut None).unwrap_err();
        assert!(matches!(missing, BuildError::Idl(_)), "{missing}");
    }
}
