//! Private build storage shared by the compiler and checkout-only Cargo tests.

use std::path::{Path, PathBuf};

/// One lifetime per fixture, including successive builds of the same sources.
pub(super) enum FixtureTarget {
    /// The parent fixture already owns cleanup when Cargo has no configured root.
    Local(PathBuf),
    /// A unique child on the selected filesystem, removed after the final build.
    Private(tempfile::TempDir),
}

impl FixtureTarget {
    /// Resolve relative roots before a child changes its working directory.
    /// Preserve OS strings throughout so a non-UTF-8 target is still usable.
    pub(super) fn new(fixture: &Path) -> Self {
        match std::env::var_os("CARGO_TARGET_DIR") {
            Some(root) => {
                let root = std::path::absolute(root).unwrap();
                std::fs::create_dir_all(&root).unwrap();
                Self::Private(tempfile::tempdir_in(root).unwrap())
            }
            None => Self::Local(fixture.join("target")),
        }
    }

    /// Borrow the same target until every child using its artifacts has exited.
    pub(super) fn path(&self) -> &Path {
        match self {
            Self::Local(path) => path,
            Self::Private(directory) => directory.path(),
        }
    }
}
