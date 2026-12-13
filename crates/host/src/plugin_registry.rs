//! Runtime-owned index of registered plugins with one typed root.
//!
//! The fixed plugin descriptor supplies root acquisition. Native provenance
//! also stores an optional constructor export for explicit persistence import.

use std::collections::HashMap;
use std::vec::Vec;
use std::path::PathBuf;

use crate::descriptor::ValidatedPluginDescriptor;
use neocogi_com::{NcPluginDependencyDescriptor, NcGuid, NcPluginRegistration, NcStatus, persistence::NcGetPersistenceConstructors};

/// Append-only plugin records and identity lookup for the selected host owner.
/// Each plugin exposes one typed root factory; entries are plugins rather than
/// separately registered classes or factory implementations.
pub(crate) struct PluginRegistry {
    /// Records in successful registration order.
    plugins: Vec<RegisteredPlugin>,
    /// Plugin identity to ordered-record index.
    plugin_by_id: HashMap<NcGuid, NcPluginRegistration>,
}

impl PluginRegistry {
    /// Creates an empty plugin registry.
    pub(crate) fn new() -> Self {
        Self {
            plugins: Vec::new(),
            plugin_by_id: HashMap::new(),
        }
    }

    /// Returns whether this model already owns a plugin identity.
    pub(crate) fn contains_plugin(&self, plugin_id: NcGuid) -> bool {
        self.plugin_by_id.contains_key(&plugin_id)
    }

    /// Looks up the issued ordinal and its immutable record by plugin GUID.
    pub(crate) fn find(&self, plugin_id: NcGuid) -> Option<(NcPluginRegistration, &RegisteredPlugin)> {
        self.plugin_by_id
            .get(&plugin_id)
            .map(|&registration| (registration, &self.plugins[registration.index()]))
    }

    /// Selects an issued registration directly by order, checking its bounds.
    pub(crate) fn plugin_at(&self, registration: NcPluginRegistration) -> Option<&RegisteredPlugin> {
        self.plugins.get(registration.index())
    }

    /// Counts registered plugins from the authoritative ordered records.
    pub(crate) fn len(&self) -> usize {
        self.plugins.len()
    }

    /// Iterates issued ordinals and immutable records in registration order.
    pub(crate) fn plugins(&self) -> impl ExactSizeIterator<Item = (NcPluginRegistration, &RegisteredPlugin)> {
        self.plugins
            .iter()
            .enumerate()
            .map(|(index, plugin)| (NcPluginRegistration::new(index), plugin))
    }

    /// Requires every hard dependency to be registered before publication.
    pub(crate) fn validate_plugin_dependencies(&self, dependencies: &[NcPluginDependencyDescriptor]) -> Result<(), neocogi_com::NcStatus> {
        if dependencies.iter().any(|dependency| !self.contains_plugin(dependency.plugin_id)) {
            return Err(neocogi_com::NC_E_NOT_FOUND);
        }
        Ok(())
    }

    /// Reserves both sides of the catalog index before any batch record is published.
    pub(crate) fn reserve_additions(&mut self, count: usize) -> Result<(), neocogi_com::NcStatus> {
        self.plugins.try_reserve(count).map_err(|_| neocogi_com::NC_E_OUT_OF_MEMORY)?;
        self.plugin_by_id.try_reserve(count).map_err(|_| neocogi_com::NC_E_OUT_OF_MEMORY)?;
        Ok(())
    }

    /// Publishes one prevalidated entry at the next stable ordinal.
    pub(crate) fn insert(&mut self, plugin: RegisteredPlugin) -> (NcPluginRegistration, &RegisteredPlugin) {
        debug_assert!(!self.contains_plugin(plugin.descriptor.id()));
        let index = self.plugins.len();
        let registration = NcPluginRegistration::new(index);
        self.plugin_by_id.insert(plugin.descriptor.id(), registration);
        self.plugins.push(plugin);
        (registration, &self.plugins[index])
    }
}

/// One validated plugin descriptor and its first registration provenance.
pub(crate) struct RegisteredPlugin {
    /// One validated process-lived description owns identity and dependency views.
    pub(crate) descriptor: ValidatedPluginDescriptor,
    /// Actual provenance supplied before validation and atomic publication.
    pub(crate) origin: PluginOrigin,
}

/// Immutable provenance of a registered plugin; no separate module identity exists.
pub(crate) enum PluginOrigin {
    /// Descriptor and code are supplied by process-lifetime static storage.
    Static,
    /// The first successful native load owns the path used for diagnostics.
    /// Its heap-backed path remains live after metadata readers release their
    /// catalog guards. Platform opening pins the mapping independently of this
    /// record, including failed/repeated loads and inspection-only opens.
    Dynamic {
        /// Exact nonempty UTF-8 caller path, copied before publication.
        path: PathBuf,
        /// Lookup in the first loaded image's namespace. Its code remains pinned.
        constructors: Result<Option<NcGetPersistenceConstructors>, NcStatus>,
    },
}
