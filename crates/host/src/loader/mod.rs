//! Trusted native library loading and plugin publication.
//!
//! Native open, descriptor entry and metadata validation run before the catalog
//! lock. Publication commits descriptor, dependencies and first library path in
//! one plugin record. Reopening the same descriptor returns the original registration;
//! conflicting plugins are rejected. Native mappings remain process-pinned,
//! including inspection-only opens and failures after opening. No public library
//! or module identity is allocated.
//!
//! Live loading remains non-nestable. Loader initializers and descriptor
//! entrypoints must not start another COM load. No plugin code runs under the
//! catalog write lock.

use core::ffi::c_void;
use std::path::Path;

use neocogi_com::{NC_E_INVALID_ARG, NC_E_POINTER, NC_GET_PLUGIN_DESCRIPTOR_SYMBOL, NcGetPluginDescriptor, NcPluginDescriptor, NcPluginInfo, NcStatus};
use neocogi_com::persistence::{NC_GET_PERSISTENCE_CONSTRUCTORS_SYMBOL, NcGetPersistenceConstructors};

use crate::plugin_registry::{PluginOrigin, RegisteredPlugin};
use crate::descriptor::ValidatedPluginDescriptor;
use crate::native_library as library;
use crate::state::RuntimeState;

mod error;
mod inspection;
mod plan;

pub use error::{PluginLoadError, PluginLoadErrorKind};
pub use inspection::{FactoryInspection, PluginInspection, inspect_plugin_library};
pub use plan::{NC_COM_MAX_PLUGIN_PLAN_ARTIFACTS, PluginDependencyPlanError, plan_plugin_load_order};

/// Open handle for symbol resolution in a process-pinned native mapping.
/// The platform wrapper never unloads on drop; registration retains metadata,
/// while failed/repeated loads and inspection have the same mapping lifetime.
pub(crate) struct PinnedLibrary {
    /// Native handle retained privately; its mapping is never unloaded.
    library: library::DynamicLibrary,
}

impl PinnedLibrary {
    /// Opens one trusted path and classifies platform failures.
    ///
    /// # Safety
    /// The selected image is trusted code whose loader initializers do not
    /// start nested COM loads. Opened code remains pinned for process lifetime.
    unsafe fn open(path: &Path) -> Result<Self, PluginLoadError> {
        // Empty paths can select the running program on native loaders.
        #[cfg(any(unix, windows))]
        if path.as_os_str().is_empty() {
            return Err(PluginLoadError::new(PluginLoadErrorKind::OpenLibrary, path, None, "library path is empty"));
        }
        // Both live loading and inspection pin every successfully opened mapping;
        // only live loading additionally publishes a plugin record.
        // SAFETY: forwarded trusted-image obligations from the selected plugin path.
        let library = unsafe { library::DynamicLibrary::open(path) }.map_err(|error| match error {
            #[cfg(not(any(unix, windows)))]
            library::OpenLibraryError::UnsupportedPlatform => PluginLoadError::new(
                PluginLoadErrorKind::UnsupportedPlatform,
                path,
                None,
                "dynamic loading is not implemented for this target",
            ),
            #[cfg(any(unix, windows))]
            library::OpenLibraryError::OpenLibrary(message) => PluginLoadError::new(PluginLoadErrorKind::OpenLibrary, path, None, message),
        })?;
        Ok(Self { library })
    }

    /// Resolves and types the selected module's required plugin descriptor entrypoint.
    unsafe fn get_plugin_descriptor(&self, path: &Path) -> Result<NcGetPluginDescriptor, PluginLoadError> {
        // SAFETY: The caller selected trusted neocogi-com-sdk plugin code and the
        // returned address is called with the exact public plugin-descriptor ABI type.
        let symbol = unsafe { self.library.symbol(NC_GET_PLUGIN_DESCRIPTOR_SYMBOL.as_bytes()) }
            .map_err(|message| PluginLoadError::new(PluginLoadErrorKind::FindSymbol, path, None, message.into_message()))?;

        // SAFETY: The selected module exports this name, which uniquely
        // identifies the function signature under the trusted plugin ABI.
        Ok(unsafe { core::mem::transmute::<*mut c_void, NcGetPluginDescriptor>(symbol) })
    }

    /// Admits the fixed descriptor from this already pinned image.
    unsafe fn descriptor(&self, path: &Path) -> Result<ValidatedPluginDescriptor, PluginLoadError> {
        // SAFETY: the selected pinned module supplies its fixed descriptor entrypoint.
        let get = unsafe { self.get_plugin_descriptor(path)? };
        // SAFETY: the mapping keeps the descriptor and all referenced storage alive.
        let raw = unsafe { plugin_descriptor_from_entrypoint(get, path)? };
        // SAFETY: the getter supplies a readable header, then process-lived metadata on ABI match.
        unsafe { ValidatedPluginDescriptor::new(raw) }
            .map_err(|status| PluginLoadError::new(PluginLoadErrorKind::Metadata, path, Some(status), "invalid plugin descriptor"))
    }

    /// Resolves the optional export now, deferring its first call to explicit import.
    unsafe fn persistence_constructors(&self) -> Result<Option<NcGetPersistenceConstructors>, NcStatus> {
        // SAFETY: this optional name has a fixed signature under the trusted plugin ABI.
        match unsafe { self.library.symbol(NC_GET_PERSISTENCE_CONSTRUCTORS_SYMBOL.as_bytes()) } {
            Ok(address) => {
                // SAFETY: lookup uses this pinned image's export namespace.
                Ok(Some(unsafe { core::mem::transmute::<*mut c_void, NcGetPersistenceConstructors>(address) }))
            }
            #[cfg(any(unix, windows))]
            Err(library::SymbolError::Missing(_)) => Ok(None),
            Err(library::SymbolError::Invalid(_)) => Err(NC_E_INVALID_ARG),
        }
    }
}

impl RuntimeState {
    /// Loads a factory plugin shared library and registers its description.
    ///
    /// Returns the registered view after atomically publishing its descriptor and
    /// library provenance. The same descriptor reuses the first registration;
    /// another descriptor claiming its identity is rejected. Static and dynamic
    /// registrations share [`neocogi_com::NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS`] slots.
    /// Capacity errors reach the public mandatory-load boundary and abort.
    ///
    /// There is intentionally no explicit plugin unload API. Successful loads
    /// are stored in the process-global runtime and remain mapped until process
    /// exit. A post-open failure pins the module; the public live-loading ABI
    /// emits the diagnostic and aborts instead of returning to the host.
    ///
    /// # Safety
    ///
    /// `path` must identify a trusted neocogi-com-sdk plugin library. Loading a dynamic
    /// library can run arbitrary platform loader code, and the exported
    /// descriptor symbol is trusted FFI metadata until validation rejects it.
    /// That code must not directly or indirectly start nested neocogi-com-sdk loading.
    pub unsafe fn load_plugin_library(&self, path: impl AsRef<Path>) -> Result<NcPluginInfo, PluginLoadError> {
        let path = path.as_ref();
        // SAFETY: The selected library promises process-lived immutable metadata and code.
        let module = unsafe { PinnedLibrary::open(path) }?;
        // SAFETY: the trusted image remains pinned after the wrapper is dropped.
        let descriptor = unsafe { module.descriptor(path) }?;
        let constructors = unsafe { module.persistence_constructors() };
        let plugin = RegisteredPlugin {
            descriptor,
            origin: PluginOrigin::Dynamic { path: path.to_path_buf(), constructors },
        };
        // Descriptor, dependencies and provenance enter the catalog together.
        // Native loading and metadata validation above invoke no code under this lock.
        self.write_catalog().commit_factory_plugin_registration(plugin).map_err(|status| {
            PluginLoadError::new(
                PluginLoadErrorKind::Registration,
                path,
                Some(status),
                "runtime registration rejected the plugin descriptor",
            )
        })
    }
}

/// Invokes one resolved plugin descriptor entrypoint.
unsafe fn plugin_descriptor_from_entrypoint(get_descriptor: NcGetPluginDescriptor, path: &Path) -> Result<*const NcPluginDescriptor, PluginLoadError> {
    let mut plugin = core::ptr::null();
    // SAFETY: The resolved ABI receives one valid output pointer slot.
    let status = unsafe { get_descriptor(&mut plugin) };
    if status.is_err() {
        return Err(PluginLoadError::new(
            PluginLoadErrorKind::Entrypoint,
            path,
            Some(status),
            "plugin descriptor entrypoint returned an error",
        ));
    }
    if plugin.is_null() {
        return Err(PluginLoadError::new(
            PluginLoadErrorKind::Entrypoint,
            path,
            Some(NC_E_POINTER),
            "plugin descriptor entrypoint returned null",
        ));
    }
    Ok(plugin)
}

/// Opens and admits immutable metadata once, without publication or factory acquisition.
/// Owned inspection, synchronous callbacks and live loading share this boundary.
/// Native opening pins the mapping on success and every later failure.
///
/// # Safety
/// The path selects plugin code honoring the descriptor ABI and the process
/// lifetime of all reachable metadata/code. Entry must not start a nested load.
pub(crate) unsafe fn open_plugin_descriptor(path: &Path) -> Result<ValidatedPluginDescriptor, PluginLoadError> {
    // SAFETY: the caller selects a trusted image honoring the descriptor contract.
    let module = unsafe { PinnedLibrary::open(path) }?;
    // SAFETY: inspection uses the same pinned required descriptor contract.
    unsafe { module.descriptor(path) }
}

#[cfg(all(test, any(unix, windows)))]
mod path_tests {
    use super::{PluginLoadErrorKind, inspect_plugin_library};
    use std::path::Path;

    /// An empty selection fails during open before descriptor lookup.
    #[test]
    fn empty_plugin_path_fails_at_open() {
        let path = Path::new("");
        // SAFETY: An empty path selects no native image. The test must never call a getter.
        let error = unsafe { inspect_plugin_library(path) }.unwrap_err();
        assert_eq!(error.kind(), PluginLoadErrorKind::OpenLibrary);
        assert_eq!(error.path(), path);
        assert_eq!(error.status(), None);
        assert_eq!(error.message(), "library path is empty");
    }
}
