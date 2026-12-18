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

use neocogi_com::{NC_E_INVALID_ARG, NC_GET_PLUGIN_DESCRIPTOR_SYMBOL, NcGetPluginDescriptor, NcStatus};
use neocogi_com::persistence::{NC_GET_PERSISTENCE_CONSTRUCTORS_SYMBOL, NcGetPersistenceConstructors};

use crate::plugin_registry::{PluginOrigin, RegisteredPlugin};
use crate::descriptor::ValidatedPluginDescriptor;
use crate::native_library as library;

mod batch;
pub use batch::load_plugin_libraries;
pub(crate) use batch::{load_required_plugin_libraries, plugin_path_without_nul};
mod dependencies;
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
        unsafe { plugin_descriptor_from_entrypoint(get, path) }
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

/// Prepares the dynamic record from one pinned image without publishing it.
///
/// # Safety
///
/// The caller selects trusted plugin code with the documented immutable
/// descriptor backing. Initializers and the getter obey the non-nested load rule.
unsafe fn prepare_plugin_library(text: &str) -> Result<RegisteredPlugin, PluginLoadError> {
    let path = Path::new(text);
    // SAFETY: The selected library promises process-lived immutable metadata and code.
    let module = unsafe { PinnedLibrary::open(path) }?;
    // SAFETY: Both lookups use the same selected image, which remains pinned.
    let descriptor = unsafe { module.descriptor(path) }?;
    let constructors = unsafe { module.persistence_constructors() };
    Ok(RegisteredPlugin {
        descriptor,
        origin: PluginOrigin::Dynamic { path: text.into(), constructors },
    })
}

/// Invokes the getter and admits its result before exposing any metadata.
///
/// # Safety
/// The getter comes from the selected pinned image. A non-null success
/// supplies a readable header and, on ABI match, process-lived backing.
unsafe fn plugin_descriptor_from_entrypoint(get_descriptor: NcGetPluginDescriptor, path: &Path) -> Result<ValidatedPluginDescriptor, PluginLoadError> {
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
    // SAFETY: The validator accepts null and checks the fixed header before
    // using the process-lived metadata supplied by a successful getter.
    unsafe { ValidatedPluginDescriptor::new(plugin) }.map_err(|status| {
        // A missing dependency table can also produce NC_E_POINTER. Only a
        // missing top-level descriptor is an entrypoint failure.
        if plugin.is_null() {
            PluginLoadError::new(
                PluginLoadErrorKind::Entrypoint,
                path,
                Some(status),
                "plugin descriptor entrypoint returned null",
            )
        } else {
            PluginLoadError::new(PluginLoadErrorKind::Metadata, path, Some(status), "invalid plugin descriptor")
        }
    })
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

#[cfg(test)]
mod tests {
    use super::*;
    use neocogi_com::{NC_E_POINTER, NC_OK};
    use neocogi_com::{
        IUNKNOWN_INTERFACE_ID, NC_COM_ABI_MAGIC, NC_COM_ABI_VERSION, NcFactoryResult, NcHostApi, NcPluginDependencyDescriptor, NcPluginDescriptor,
        NcStaticUtf8, guid_from_qualified_name,
    };

    /// Creates ordinary process-lived metadata without invoking construction.
    pub(super) const fn plugin(name: &'static str, dependencies: &'static [NcPluginDependencyDescriptor]) -> NcPluginDescriptor {
        /// Metadata tests must never enter a factory.
        unsafe extern "C" fn unused(_host: *const NcHostApi) -> NcFactoryResult {
            panic!("registration must not acquire the plugin root")
        }
        NcPluginDescriptor {
            abi_magic: NC_COM_ABI_MAGIC,
            abi_version: NC_COM_ABI_VERSION,
            plugin_id: guid_from_qualified_name(name),
            qualified_name: NcStaticUtf8::from_static(name),
            plugin_version: NcStaticUtf8::from_static("1.0.0"),
            dependencies: if dependencies.is_empty() { core::ptr::null() } else { dependencies.as_ptr() },
            dependency_count: dependencies.len() as u32,
            root_factory: IUNKNOWN_INTERFACE_ID,
            acquire: Some(unused),
        }
    }

    /// A null descriptor and a missing dependency table have the same status
    /// but belong to different phases of loading.
    #[test]
    fn getter_errors_distinguish_missing_descriptors_from_malformed_metadata() {
        /// Simulates a successful getter that failed to publish its descriptor.
        unsafe extern "C" fn missing(out: *mut *const NcPluginDescriptor) -> NcStatus {
            // SAFETY: The loader provides a writable descriptor slot.
            unsafe { out.write(core::ptr::null()) };
            NC_OK
        }

        /// Publishes readable metadata with one dependency and no backing array.
        unsafe extern "C" fn malformed(out: *mut *const NcPluginDescriptor) -> NcStatus {
            static DESCRIPTION: NcPluginDescriptor = NcPluginDescriptor {
                dependency_count: 1,
                ..plugin("nc.tests.loader.malformed", &[])
            };
            // SAFETY: The loader provides a writable slot and the descriptor is static.
            unsafe { out.write(&DESCRIPTION) };
            NC_OK
        }

        let path = Path::new("fixture");
        for (get, kind, message) in [
            (
                missing as NcGetPluginDescriptor,
                PluginLoadErrorKind::Entrypoint,
                "plugin descriptor entrypoint returned null",
            ),
            (malformed, PluginLoadErrorKind::Metadata, "invalid plugin descriptor"),
        ] {
            // SAFETY: Both fixtures return null or process-lived, readable backing.
            let error = unsafe { plugin_descriptor_from_entrypoint(get, path) }.err().unwrap();
            assert_eq!(error.kind(), kind);
            assert_eq!(error.path(), path);
            assert_eq!(error.status(), Some(NC_E_POINTER));
            assert_eq!(error.message(), message);
        }
    }

    /// An empty selection fails during open before descriptor lookup.
    #[cfg(any(unix, windows))]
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
