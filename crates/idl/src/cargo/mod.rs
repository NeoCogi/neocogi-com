//! Cargo-specific loading, graph exchange, and generated-file ownership.

use std::{
    collections::{BTreeMap, BTreeSet},
    env, fmt, fs, io,
    path::{Path, PathBuf},
};

use crate::resolve_modules;

#[cfg(test)]
mod output_admission_tests;
#[cfg(test)]
pub(crate) mod test_support;
#[cfg(test)]
mod worker_failure_tests;
use serde::{Deserialize, Serialize};

use crate::generate::{GenerationBatch, RustModulePaths};

mod emission;
use emission::{PACKAGED_INCLUDE, generate_module_emission, write_emissions};

mod source;
mod source_map;
pub use source::ModuleSources;

mod shared_sources;
pub use shared_sources::SharedSources;

/// Reports accepted deprecated syntax once per source occurrence in the resolved
/// graph. Every rendered line uses Cargo's warning channel, including locations
/// and migration help; pure parsing/generation leave reporting to their caller.
fn emit_warnings(resolved: &crate::ResolvedModules) {
    for module in resolved.modules() {
        for warning in module.warnings() {
            for line in warning.to_string().lines() {
                println!("cargo::warning={line}");
            }
        }
    }
}

/// Declarative build request for exactly one contract module crate.
#[derive(Clone, Debug)]
pub struct Module {
    /// Directory containing the crate's IDL namespace tree.
    idl_root: PathBuf,
    /// File or directory that defines the logical module and its source parts.
    input: ModuleInput,
    /// Optional Rust location published to consumers, independent of IDL identity.
    rust_path: Option<String>,
    /// Optional Cargo rename of the SDK dependency.
    sdk_path: Option<String>,
}

/// Source layout selected for one logical contract module.
#[derive(Clone, Debug)]
enum ModuleInput {
    /// One legacy `.ncidl` file whose path defines module identity.
    File(PathBuf),
    /// One directory whose path defines identity and whose files are parts.
    Directory(PathBuf),
}

impl Module {
    /// Creates one module build request from a root and normalized source path.
    pub fn new(idl_root: impl Into<PathBuf>, source: impl Into<PathBuf>) -> Self {
        Self {
            idl_root: idl_root.into(),
            input: ModuleInput::File(source.into()),
            rust_path: None,
            sdk_path: None,
        }
    }

    /// Creates one module build request from every `.ncidl` part in a directory.
    ///
    /// The directory path relative to `idl_root` defines module identity. Part
    /// names, nesting, and filesystem enumeration order do not affect the ABI.
    pub fn directory(idl_root: impl Into<PathBuf>, module_directory: impl Into<PathBuf>) -> Self {
        Self {
            idl_root: idl_root.into(),
            input: ModuleInput::Directory(module_directory.into()),
            rust_path: None,
            sdk_path: None,
        }
    }

    /// Publishes declarations from a crate-rooted Rust module instead of a dedicated crate.
    ///
    /// For example, `example_api::contracts` keeps the logical contract identity
    /// `example.contracts` while exposing its bindings inside the owning facade.
    /// Validation occurs during build, before any generated output is written.
    /// Consumers importing a closed interface forward its full public Rust
    /// family from the selected route. A custom supplying facade must expose
    /// the trait and all four companions, not only the marker or used methods.
    pub fn rust_path(mut self, path: impl Into<String>) -> Self {
        self.rust_path = Some(path.into());
        self
    }

    /// Routes generated support through a renamed Cargo SDK dependency.
    pub fn sdk_path(mut self, path: impl Into<String>) -> Self {
        self.sdk_path = Some(path.into());
        self
    }

    /// Generates bindings and publishes the resolved graph to dependent builds.
    ///
    /// Cargo invokes this from the contract crate's `build.rs`. The crate must
    /// declare the exact conventionally derived `links` value; this prevents a
    /// package from advertising another module's generated artifacts.
    /// Generation and graph encoding precede output work. Physical provenance
    /// finishing and publication are fallible filesystem operations, not a transaction.
    pub fn build(self) -> Result<BuildOutput, BuildError> {
        let manifest_dir = required_path("CARGO_MANIFEST_DIR")?;
        let output_dir = required_path("OUT_DIR")?;
        let source_root = manifest_dir.join(&self.idl_root);
        // Emit the selected ownership path before loading so a failed build still
        // tells Cargo which authored path should trigger the next attempt.
        let own_sources = match &self.input {
            ModuleInput::File(relative_path) => {
                println!("cargo::rerun-if-changed={}", source_root.join(relative_path).display());
                ModuleSources::load_file(&source_root, relative_path)?
            }
            ModuleInput::Directory(relative_directory) => {
                println!("cargo::rerun-if-changed={}", source_root.join(relative_directory).display());
                let sources = ModuleSources::load_directory(&source_root, relative_directory)?;
                for (relative_path, _) in sources.parts() {
                    println!("cargo::rerun-if-changed={}", source_root.join(relative_path).display());
                }
                sources
            }
        };
        let own_record = GraphModule {
            sources: own_sources,
            rust_path: self.rust_path,
        };

        let own_module = own_record.sources.parse()?;
        let module_name = own_module.name.to_string();
        let expected_links = contract_links_name(&module_name);
        let actual_links = env::var("CARGO_MANIFEST_LINKS").map_err(|_| BuildError::MissingEnvironment("CARGO_MANIFEST_LINKS"))?;
        if actual_links != expected_links {
            return Err(BuildError::LinksMismatch {
                module: module_name,
                expected: expected_links,
                actual: actual_links,
            });
        }

        let mut source_roots = BTreeMap::from([(module_name.clone(), source_root.clone())]);
        let mut records = BTreeMap::new();
        records.insert(module_name.clone(), own_record);
        let dependency_modules = own_module.externals.iter().map(|external| external.module.clone()).collect::<BTreeSet<_>>();
        // Each incoming graph came through one real direct Cargo dependency.
        // Keep that route while merging source ownership; source reachability
        // alone does not put every transitive crate in rustc's extern prelude.
        let mut supplying_modules = BTreeMap::new();
        for dependency in &dependency_modules {
            // Bundled source is injected and fingerprinted by the resolver; it
            // has no separately built Rust crate or Cargo DEP_* exchange file.
            if crate::is_bundled_module(dependency) {
                continue;
            }
            let variable = dependency_graph_variable(dependency);
            println!("cargo::rerun-if-env-changed={variable}");
            let graph_path = env::var_os(&variable).ok_or_else(|| BuildError::MissingDependency {
                module: dependency.clone(),
                variable: variable.clone(),
            })?;
            let graph_path = PathBuf::from(graph_path);
            let graph_source = fs::read_to_string(&graph_path).map_err(|source_error| BuildError::Io {
                operation: "read dependency IDL graph",
                path: graph_path.clone(),
                source: source_error,
            })?;
            let graph: GraphRecord = serde_json::from_str(&graph_source).map_err(|source_error| BuildError::Json {
                operation: "decode dependency IDL graph",
                path: graph_path,
                source: source_error,
            })?;
            if graph.schema != GRAPH_SCHEMA {
                return Err(BuildError::Idl(format!(
                    "dependency module {dependency:?} uses unsupported graph schema {}",
                    graph.schema
                )));
            }
            if !graph.modules.contains_key(dependency) {
                return Err(BuildError::Idl(format!("dependency graph for {dependency:?} does not contain that module")));
            }
            for name in graph.modules.keys() {
                supplying_modules.entry(name.clone()).or_insert_with(|| dependency.clone());
            }
            merge_records(&mut records, graph.modules)?;
            // Identical contracts can be reached through different checkouts.
            // Locations guide navigation only and never establish source equality.
            for (name, root) in graph.source_roots {
                source_roots.entry(name).or_insert(root);
            }
        }

        let mut own_module = Some(own_module);
        let parsed = records
            .iter()
            .map(|(name, record)| {
                if name == &module_name {
                    // The exact merge above retains this admitted local record.
                    return Ok(own_module.take().expect("local record occurs once"));
                }
                let module = record.sources.parse()?;
                if module.name.to_string() != *name {
                    return Err(BuildError::Idl(format!(
                        "dependency graph key {name:?} disagrees with source-derived module {}",
                        module.name
                    )));
                }
                Ok(module)
            })
            .collect::<Result<Vec<_>, BuildError>>()?;
        let resolved = resolve_modules(parsed).map_err(BuildError::Resolve)?;
        emit_warnings(&resolved);
        let resolved_module = resolved
            .module(&module_name)
            .ok_or_else(|| BuildError::Idl("resolved graph lost the crate's own module".into()))?;
        // Rust locations travel with the source owner but never enter resolution
        // or hashing. Every transitive consumer uses the same validated mapping.
        let mut paths = RustModulePaths::default();
        if let Some(path) = &self.sdk_path {
            paths.set_sdk_path(path).map_err(|source| BuildError::Idl(source.to_string()))?;
        }
        for (name, record) in &records {
            if let Some(path) = &record.rust_path {
                paths.insert(name, path).map_err(|source| BuildError::Idl(source.to_string()))?;
            }
        }
        for (module, supplying_module) in supplying_modules {
            // An explicitly selected owner always wins. Otherwise sorted externs
            // choose the same first direct dependency for diamond-shaped graphs.
            let supplying_module = if dependency_modules.contains(&module) { &module } else { &supplying_module };
            paths
                .route_dependency(&resolved, &module, supplying_module)
                .map_err(|source| BuildError::Idl(source.to_string()))?;
        }
        let batch = GenerationBatch::new(&resolved, &paths).map_err(|source| BuildError::Generation { module: module_name.clone(), source })?;
        let emission = generate_module_emission(
            &batch,
            &module_name,
            &output_dir,
            Some(PACKAGED_INCLUDE),
            &format!(
                "// Cargo links `{expected_links}` encodes that exact module name as UTF-8 hex.\n// Demangle: strip `nc_contract_`, decode hex pairs, then read UTF-8."
            ),
        )?;

        let graph = GraphRecord {
            schema: GRAPH_SCHEMA,
            modules: records,
            source_roots,
        };
        let graph_path = output_dir.join("neocogi-idl-graph.json");
        let graph_bytes = graph.encode(&graph_path)?;
        let output = write_emissions(vec![emission], &graph.source_roots, &resolved, &output_dir, &graph_bytes)?
            .pop()
            .expect("packaged build prepared exactly one local module");

        println!("cargo::metadata=idl_graph={}", graph_path.display());
        println!("cargo::metadata=idl_source_map={}", output.source_map.display());
        println!("cargo::metadata=idl_include={}", output.include.display());
        println!("cargo::metadata=module_name={module_name}");
        println!("cargo::metadata=module_id={}", resolved_module.module_id);
        println!("cargo::metadata=abi_fingerprint={}", resolved_module.fingerprint_hex());

        Ok(output)
    }
}

/// Deterministic outputs owned by one successful contract build script.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuildOutput {
    /// Exact dotted logical module name.
    pub module_name: String,
    /// Stable identity derived from the module name.
    pub module_id: neocogi_com::NcGuid,
    /// Transitive canonical ABI fingerprint.
    pub abi_fingerprint: [u8; 32],
    /// Generated Rust definitions loaded as a normal module by `include`.
    pub bindings: PathBuf,
    /// Small `.include.rs` entry that the contract crate includes and re-exports.
    /// A packaged [`Module`] always uses `ncidl.include.rs` inside `OUT_DIR`.
    /// Loading the definitions through a module preserves editor navigation.
    pub include: PathBuf,
    /// Readable provenance sidecar for exactly the generated bindings.
    pub source_map: PathBuf,
    /// Machine-readable source graph exported through Cargo metadata.
    pub dependency_graph: PathBuf,
}

/// Build-script failure with contextual paths and dependency names.
#[derive(Debug)]
pub enum BuildError {
    /// A required Cargo build-script variable was absent.
    MissingEnvironment(
        /// Exact variable expected from Cargo.
        &'static str,
    ),
    /// A direct imported contract crate did not publish graph metadata.
    MissingDependency {
        /// Logical module named by the IDL import.
        module: String,
        /// Cargo `DEP_*` variable expected from its `links` package.
        variable: String,
    },
    /// The package's `links` value does not own the source module.
    LinksMismatch {
        /// Logical module derived from the `.ncidl` path.
        module: String,
        /// Required conventional `links` value.
        expected: String,
        /// Value actually supplied by the package manifest.
        actual: String,
    },
    /// Filesystem operation failed at a concrete path.
    Io {
        /// Human-readable operation being attempted.
        operation: &'static str,
        /// File involved in the failed operation.
        path: PathBuf,
        /// Original operating-system I/O failure.
        source: io::Error,
    },
    /// JSON graph serialization failed at a concrete path.
    Json {
        /// Human-readable encode or decode operation.
        operation: &'static str,
        /// File involved in the failed operation.
        path: PathBuf,
        /// Original JSON codec failure.
        source: serde_json::Error,
    },
    /// The parser could not admit one authored source module.
    Parse {
        /// File or directory selected by the source loader.
        path: PathBuf,
        /// Owned parser error, including its source labels or worker failure.
        source: crate::ParseError,
    },
    /// Bundled admission or semantic resolution rejected the module graph.
    Resolve(
        /// Typed graph failure, retaining the parser and operating-system cause.
        crate::ModuleGraphError,
    ),
    /// Rust generation rejected one resolved module.
    Generation {
        /// Logical name of the module selected for generation.
        module: String,
        /// Original generator error, including any worker-start cause.
        source: crate::GenerateError,
    },
    /// Source selection, graph exchange, or publication preparation rejected the request.
    Idl(
        /// Complete source-level diagnostic.
        String,
    ),
}

impl fmt::Display for BuildError {
    /// Writes a concise build-script diagnostic with concrete context.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingEnvironment(variable) => write!(formatter, "Cargo did not provide required build variable {variable}"),
            Self::MissingDependency { module, variable } => {
                write!(formatter, "IDL import {module:?} requires a contract dependency that publishes {variable}")
            }
            Self::LinksMismatch { module, expected, actual } => {
                write!(formatter, "contract crate for {module:?} must declare links = {expected:?}, found {actual:?}")
            }
            Self::Io { operation, path, source } => write!(formatter, "failed to {operation} {}: {source}", path.display()),
            Self::Json { operation, path, source } => write!(formatter, "failed to {operation} {}: {source}", path.display()),
            Self::Parse {
                path,
                source: source @ crate::ParseError::Worker(_),
            } => write!(formatter, "{}: {source}", path.display()),
            Self::Parse { source, .. } => source.fmt(formatter),
            Self::Resolve(source) => source.fmt(formatter),
            Self::Generation { module, source } => write!(formatter, "cannot generate module {module:?}: {source}"),
            Self::Idl(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for BuildError {
    /// Exposes the original typed cause for build tooling.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Json { source, .. } => Some(source),
            Self::Parse { source, .. } => Some(source),
            Self::Resolve(source) => Some(source),
            Self::Generation { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Schema version for Cargo-to-Cargo IDL source graph exchange.
// Schema 7 requires each module to expose typed transitive dependency routes.
// This is build metadata, independent of the native ABI version.
const GRAPH_SCHEMA: u32 = 7;

/// Serializable transitive module graph produced by a dependency build.
#[derive(Deserialize, Serialize)]
struct GraphRecord {
    /// Record schema version checked before reading any module fields.
    schema: u32,
    /// Modules keyed by exact dotted logical name.
    modules: BTreeMap<String, GraphModule>,
    /// Physical source roots for editor navigation only; never compared or hashed
    /// as semantic module records and never emitted into deployed Rust constants.
    source_roots: BTreeMap<String, PathBuf>,
}

impl GraphRecord {
    /// Encodes the admitted graph before either frontend publishes an output.
    /// Report the exact native root for paths the JSON schema cannot represent.
    fn encode(&self, path: &Path) -> Result<Vec<u8>, BuildError> {
        for (module, root) in &self.source_roots {
            if root.to_str().is_none() {
                return Err(BuildError::Idl(format!(
                    "cannot encode IDL graph: source root {root:?} for {module:?} is not UTF-8"
                )));
            }
        }
        serde_json::to_vec_pretty(self).map_err(|source| BuildError::Json {
            operation: "encode IDL graph",
            path: path.to_owned(),
            source,
        })
    }
}

/// Source record sufficient to repeat semantic resolution in a dependent crate.
#[derive(Deserialize, Eq, PartialEq, Serialize)]
struct GraphModule {
    /// Canonically loaded source topology, flattened in graph schema v4.
    #[serde(flatten)]
    sources: ModuleSources,
    /// Optional absolute Rust location; omitted for conventional contract crates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rust_path: Option<String>,
}

/// Merges dependency records while rejecting two sources for one logical name.
fn merge_records(target: &mut BTreeMap<String, GraphModule>, incoming: BTreeMap<String, GraphModule>) -> Result<(), BuildError> {
    for (name, record) in incoming {
        if target.get(&name).is_some_and(|existing| existing != &record) {
            return Err(BuildError::Idl(format!(
                "dependency graphs provide conflicting sources or Rust locations for module {name:?}"
            )));
        }
        target.entry(name).or_insert(record);
    }
    Ok(())
}

/// Returns one required Cargo path variable without lossy Unicode conversion.
fn required_path(variable: &'static str) -> Result<PathBuf, BuildError> {
    env::var_os(variable).map(PathBuf::from).ok_or(BuildError::MissingEnvironment(variable))
}

/// Mangles the exact dotted IDL module name into its unique Cargo `links` owner.
///
/// After `nc_contract_`, each UTF-8 byte becomes two lowercase hexadecimal digits.
/// Dots, underscores and letter case remain distinct, including after Cargo
/// uppercases this key for `DEP_*`. To demangle, strip the prefix, decode each
/// hex pair and read the resulting UTF-8 module name. This is a reversible name
/// encoding, not a hash, a native library name, a plugin ID or an ABI signature.
/// Callers validate the logical module name through normal IDL parsing first.
///
/// ```
/// assert_eq!(neocogi_idl::cargo::contract_links_name("a_b.c"), "nc_contract_615f622e63");
/// assert_eq!(neocogi_idl::cargo::contract_links_name("a.b_c"), "nc_contract_612e625f63");
/// ```
pub fn contract_links_name(module: &str) -> String {
    use std::fmt::Write;
    let mut name = String::from("nc_contract_");
    for byte in module.bytes() {
        write!(&mut name, "{byte:02x}").expect("writing to String cannot fail");
    }
    name
}

/// Derives Cargo's metadata environment variable for one imported module.
fn dependency_graph_variable(module: &str) -> String {
    format!("DEP_{}_IDL_GRAPH", contract_links_name(module).to_ascii_uppercase())
}

/// Replaces one generated file only when its contents changed.
pub(crate) fn write_changed(path: &Path, contents: &[u8]) -> Result<(), BuildError> {
    if fs::read(path).ok().as_deref() == Some(contents) {
        return Ok(());
    }
    fs::write(path, contents).map_err(|source| BuildError::Io {
        operation: "write generated output",
        path: path.to_owned(),
        source,
    })
}
