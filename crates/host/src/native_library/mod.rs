//! Platform-neutral dynamic-library handle abstraction.
//!
//! Conditional modules wrap Unix `dlopen`, Windows `LoadLibraryExW`, or a clear
//! unsupported-platform error behind one `DynamicLibrary` API. Loaded plugin
//! handles are pinned for the process lifetime because native COM vtables
//! and plugin descriptors remain embedded in their code and data segments.
//!
//! Each target implementation owns opening and symbol lookup.

use std::string::String;

/// Native open failure before the loader attaches implementation context.
#[derive(Debug)]
pub enum OpenLibraryError {
    /// This target has no native loader implementation.
    #[cfg(not(any(unix, windows)))]
    UnsupportedPlatform,
    /// The platform loader rejected the selected path.
    #[cfg(any(unix, windows))]
    OpenLibrary(String),
}

/// Failed lookup of an export in the selected module's native namespace.
pub enum SymbolError {
    /// The loader reports no callable symbol in the selected namespace.
    #[cfg(any(unix, windows))]
    Missing(String),
    /// Lookup or the export's provenance could not be established.
    Invalid(String),
}

impl SymbolError {
    /// Keeps the platform diagnostic for a mandatory symbol failure.
    pub fn into_message(self) -> String {
        match self {
            #[cfg(any(unix, windows))]
            Self::Missing(message) => message,
            Self::Invalid(message) => message,
        }
    }
}

#[cfg(unix)]
mod unix;
#[cfg(not(any(unix, windows)))]
mod unsupported;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
pub use unix::DynamicLibrary;
#[cfg(not(any(unix, windows)))]
pub use unsupported::DynamicLibrary;
#[cfg(windows)]
pub use windows::DynamicLibrary;
