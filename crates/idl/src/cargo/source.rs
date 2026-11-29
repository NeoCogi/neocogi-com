//! Canonical filesystem loading for single-file and multipart IDL modules.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use crate::{ModuleName, ModuleSource, parse_module, parse_module_parts};
use serde::{Deserialize, Serialize};

use crate::cargo::BuildError;

/// Owned source text for exactly one logical IDL module.
///
/// The representation stays private so callers depend on module semantics rather
/// than the JSON graph layout used between Cargo build scripts. Paths exposed by
/// the accessors are normalized paths relative to the configured IDL root.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ModuleSources {
    /// File or directory path whose segments determine the logical module name.
    module_path: String,
    /// Source parts in deterministic path order, with exact authored UTF-8 text.
    sources: BTreeMap<String, String>,
}

/// The selected module's filesystem kind, separate from part discovery.
#[derive(PartialEq)]
enum SourceKind {
    File,
    Directory,
}

impl ModuleSources {
    /// Loads a module by inspecting whether its selected path is a file or directory.
    ///
    /// This is the shared entry point for tools that obtain the source path from
    /// package metadata. A file is one legacy module source; a directory owns all
    /// regular `.ncidl` parts recursively below it.
    pub fn load(idl_root: &Path, module_path: &Path) -> Result<Self, BuildError> {
        Self::load_as(idl_root, module_path, None)
    }

    /// Loads one explicitly selected legacy source file.
    pub(crate) fn load_file(idl_root: &Path, module_path: &Path) -> Result<Self, BuildError> {
        Self::load_as(idl_root, module_path, Some(SourceKind::File))
    }

    /// Loads every regular `.ncidl` part below one explicitly selected directory.
    pub(crate) fn load_directory(idl_root: &Path, module_path: &Path) -> Result<Self, BuildError> {
        Self::load_as(idl_root, module_path, Some(SourceKind::Directory))
    }

    /// Admits the selected kind and module identity before reading source text.
    fn load_as(idl_root: &Path, module_path: &Path, expected: Option<SourceKind>) -> Result<Self, BuildError> {
        let source_path = idl_root.join(module_path);
        let metadata = fs::metadata(&source_path).map_err(|source| BuildError::Io {
            operation: "inspect IDL module source",
            path: source_path.clone(),
            source,
        })?;

        let actual = if metadata.is_file() {
            SourceKind::File
        } else if metadata.is_dir() {
            SourceKind::Directory
        } else {
            return Err(BuildError::Idl(format!(
                "IDL module source is neither a regular file nor a directory: {}",
                source_path.display()
            )));
        };
        if expected.is_some_and(|kind| kind != actual) {
            return Err(BuildError::Idl(format!(
                "IDL module source has unexpected file kind: {}",
                source_path.display()
            )));
        }
        match actual {
            SourceKind::File => ModuleName::from_relative_source(module_path),
            SourceKind::Directory => ModuleName::from_relative_directory(module_path),
        }
        .map_err(|error| BuildError::Parse {
            path: module_path.to_owned(),
            source: error.into(),
        })?;
        let module_path = path_text(module_path)?;
        let sources = match actual {
            SourceKind::File => BTreeMap::from([(module_path.clone(), read_source(&source_path)?)]),
            SourceKind::Directory => read_parts(idl_root, &source_path)?,
        };
        Ok(Self { module_path, sources })
    }

    /// Returns the normalized source path that determines module identity.
    pub fn module_path(&self) -> &Path {
        Path::new(&self.module_path)
    }

    /// Borrows source parts in deterministic normalized path order.
    ///
    /// Part paths are diagnostic identities only; declaration ordering and ABI
    /// identity remain the responsibility of the pure IDL parser.
    pub fn parts(&self) -> impl Iterator<Item = (&Path, &str)> {
        self.sources.iter().map(|(path, source)| (Path::new(path), source.as_str()))
    }

    /// Parses the loaded text using file or directory module identity semantics.
    /// The error retains the selected path and the original parser failure.
    pub fn parse(&self) -> Result<crate::Module, BuildError> {
        let module_path = self.module_path();
        let parsed = if module_path.extension().and_then(|extension| extension.to_str()) == Some("ncidl") {
            if self.sources.len() != 1 {
                return Err(BuildError::Idl(format!(
                    "single-file IDL module {:?} contains {} source records",
                    self.module_path,
                    self.sources.len()
                )));
            }
            let source = self.sources.get(&self.module_path).ok_or_else(|| {
                BuildError::Idl(format!(
                    "single-file IDL module {:?} requires a source record at its exact path",
                    self.module_path
                ))
            })?;
            parse_module(module_path, source)
        } else {
            // The parser borrows the loaded parts and owns any diagnostic labels
            // it returns after the syntax worker finishes.
            let parts = self.parts().map(|(path, text)| ModuleSource { path, text }).collect::<Vec<_>>();
            parse_module_parts(module_path, &parts)
        };
        parsed.map_err(|source| BuildError::Parse { path: module_path.to_owned(), source })
    }
}

/// Reads discovered parts with paths relative to the configured source root.
fn read_parts(idl_root: &Path, module_directory: &Path) -> Result<BTreeMap<String, String>, BuildError> {
    let mut paths = Vec::new();
    discover_parts(module_directory, &mut paths)?;
    paths.sort();
    let mut sources = BTreeMap::new();
    for source_path in paths {
        let relative_path = source_path.strip_prefix(idl_root).map_err(|_| {
            BuildError::Idl(format!(
                "discovered IDL source {} outside configured root {}",
                source_path.display(),
                idl_root.display()
            ))
        })?;
        sources.insert(path_text(relative_path)?, read_source(&source_path)?);
    }
    Ok(sources)
}

/// Recursively discovers regular `.ncidl` parts without assigning order meaning.
fn discover_parts(directory: &Path, output: &mut Vec<PathBuf>) -> Result<(), BuildError> {
    let entries = fs::read_dir(directory).map_err(|source| BuildError::Io {
        operation: "read IDL module directory",
        path: directory.to_owned(),
        source,
    })?;
    for entry in entries {
        let entry = entry.map_err(|source| BuildError::Io {
            operation: "read IDL module directory entry",
            path: directory.to_owned(),
            source,
        })?;
        let path = entry.path();
        let file_type = entry.file_type().map_err(|source| BuildError::Io {
            operation: "inspect IDL module directory entry",
            path: path.clone(),
            source,
        })?;
        if file_type.is_dir() {
            // Nested directories organize parts of this selected module. Selecting
            // a file module instead never scans a same-named child directory.
            discover_parts(&path, output)?;
        } else if file_type.is_file() && path.extension().and_then(|extension| extension.to_str()) == Some("ncidl") {
            output.push(path);
        }
    }
    Ok(())
}

/// Reads one UTF-8 IDL part with its concrete filesystem path in failures.
fn read_source(path: &Path) -> Result<String, BuildError> {
    fs::read_to_string(path).map_err(|source| BuildError::Io {
        operation: "read IDL source",
        path: path.to_owned(),
        source,
    })
}

/// Persists exact native UTF-8 spelling for same-host Cargo graph exchange.
fn path_text(path: &Path) -> Result<String, BuildError> {
    path.to_str()
        .map(str::to_owned)
        .ok_or_else(|| BuildError::Idl(format!("IDL source path {path:?} is not UTF-8")))
}

#[cfg(test)]
mod tests {
    //! Filesystem-focused coverage for the source ownership boundary.

    use std::{error::Error, fs, path::Path};

    use tempfile::tempdir;

    use super::{BuildError, ModuleSources};
    use crate::{ModulePathError, ParseError};

    #[test]
    fn validates_module_identity_and_kind_before_reading() {
        let temporary = tempdir().unwrap();
        let root = temporary.path();
        let suffixless = Path::new("module");
        fs::write(root.join(suffixless), [0xff]).unwrap();
        for load in [ModuleSources::load, ModuleSources::load_file] {
            assert!(matches!(
                load(root, suffixless),
                Err(BuildError::Parse { path, source: ParseError::ModulePath(ModulePathError::Extension) }) if path == suffixless
            ));
        }

        let directory = Path::new("module.ncidl");
        fs::create_dir(root.join(directory)).unwrap();
        for part in ["a.ncidl", "b.ncidl"] {
            fs::write(root.join(directory).join(part), [0xff]).unwrap();
            for load in [ModuleSources::load, ModuleSources::load_directory] {
                assert!(matches!(
                    load(root, directory),
                    Err(BuildError::Parse { path, source: ParseError::ModulePath(ModulePathError::InvalidSegment(_)) }) if path == directory
                ));
            }
        }
        for error in [
            ModuleSources::load_file(root, directory).unwrap_err(),
            ModuleSources::load_directory(root, suffixless).unwrap_err(),
        ] {
            assert!(error.to_string().contains("unexpected file kind"), "{error}");
        }
    }

    #[test]
    fn graph_file_modules_require_their_exact_source_key() {
        let record: ModuleSources = serde_json::from_value(serde_json::json!({
            "module_path": "module.ncidl",
            "sources": {"another.ncidl": "interface IModule {}"},
        }))
        .unwrap();
        let error = record.parse().unwrap_err();
        assert!(error.to_string().contains("at its exact path"), "{error}");
    }

    /// The parser's two exact source labels survive both loader paths and can
    /// be inspected after the loaded source records are dropped.
    #[test]
    fn duplicate_declaration_retains_parser_diagnostic() {
        let temporary = tempdir().unwrap();
        let root = temporary.path();
        let first = "interface Repeated {}\n";
        let second = "/// The other declaration.\ninterface Repeated {}\n";
        let combined = format!("{first}{second}");
        fs::write(root.join("single.ncidl"), &combined).unwrap();
        fs::create_dir(root.join("split")).unwrap();
        fs::write(root.join("split/a.ncidl"), first).unwrap();
        fs::write(root.join("split/b.ncidl"), second).unwrap();

        for (module, labels) in [
            ("single.ncidl", [("single.ncidl", 3, combined.as_str()), ("single.ncidl", 1, combined.as_str())]),
            ("split", [("split/b.ncidl", 2, second), ("split/a.ncidl", 1, first)]),
        ] {
            let error = ModuleSources::load(root, Path::new(module)).unwrap().parse().unwrap_err();
            let BuildError::Parse {
                path,
                source: ParseError::Source(diagnostic),
            } = &error
            else {
                panic!("expected an authored parser diagnostic: {error:?}");
            };
            assert_eq!(path, Path::new(module));
            assert!(error.source().unwrap().is::<ParseError>());
            assert_eq!(error.to_string(), diagnostic.to_string());
            assert_eq!(diagnostic.code, "EIDL010");
            assert_eq!(diagnostic.labels.len(), 2);
            for (label, (path, line, text)) in diagnostic.labels.iter().zip(labels) {
                assert_eq!(label.span.path(), path);
                assert_eq!(label.span.start().line, line);
                let source = label.source().unwrap();
                assert_eq!(source.path(), path);
                assert_eq!(source.text(), text);
            }
        }
    }

    /// Confirms recursive discovery ignores unrelated files and preserves a stable
    /// path order while treating nested directories as organizational source parts.
    #[test]
    fn loads_directory_parts_as_one_module() {
        let temporary = tempdir().unwrap();
        let root = temporary.path().join("idl");
        let module = root.join("neocogi/ui");
        let nested = module.join("input");
        fs::create_dir_all(&nested).unwrap();
        fs::write(module.join("widgets.ncidl"), "interface IWidget {}").unwrap();
        fs::write(nested.join("geometry.ncidl"), "struct Size { width: u32 }").unwrap();
        fs::write(module.join("README.md"), "not IDL").unwrap();

        let sources = ModuleSources::load(&root, Path::new("neocogi/ui")).unwrap();
        let parsed = sources.parse().unwrap();

        assert_eq!(sources.module_path(), Path::new("neocogi/ui"));
        assert_eq!(
            sources.parts().map(|(path, _)| path).collect::<Vec<_>>(),
            [Path::new("neocogi/ui/input/geometry.ncidl"), Path::new("neocogi/ui/widgets.ncidl")]
        );
        assert_eq!(parsed.name.to_string(), "neocogi.ui");
        assert_eq!(
            parsed.declarations.iter().map(|item| item.name.as_str()).collect::<Vec<_>>(),
            ["IWidget", "Size"]
        );
    }

    /// Confirms a selected file module does not absorb sources belonging to a
    /// potential child module in the adjacent same-named directory.
    #[test]
    fn file_module_excludes_child_module_sources() {
        let temporary = tempdir().unwrap();
        let root = temporary.path().join("idl");
        fs::create_dir_all(root.join("neocogi/ui")).unwrap();
        fs::write(root.join("neocogi/ui.ncidl"), "struct Parent { value: u32 }").unwrap();
        fs::write(root.join("neocogi/ui/child.ncidl"), "struct Child { value: u32 }").unwrap();

        let sources = ModuleSources::load(&root, Path::new("neocogi/ui.ncidl")).unwrap();
        let parsed = sources.parse().unwrap();

        assert_eq!(sources.parts().count(), 1);
        assert_eq!(parsed.name.to_string(), "neocogi.ui");
        assert_eq!(parsed.declarations[0].name, "Parent");
    }
}
