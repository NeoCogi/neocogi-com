//! Complete immutable views of registered plugins and their single factories.
//!
//! Registration, lookup and enumeration return the same record. Text, dependency descriptors
//! and interface signatures remain readable for the process lifetime: registration
//! is append-only, descriptors are static or pinned, and catalog-owned buffers
//! never change. Copy the views when independent application ownership is needed.

use core::ffi::c_void;
use super::NcUtf8View;
use crate::{NcPluginDescriptor, NcGuid, NcInterfaceId, NcStatus};

/// Maximum number of distinct static and dynamic registrations in one host.
/// Repeated descriptors reuse their registration. Inspection-only opens create no record.
pub const NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS: usize = crate::NC_COM_MAX_PLUGINS;

/// Receives one validated, unregistered descriptor synchronously.
/// `plugin` and reachable pointers are borrowed only during this callback and
/// must not be retained. `user_data` is passed through unchanged. The callback
/// must not unwind; its status is returned unchanged by the runtime.
pub type NcInspectPluginDescriptorCallback = unsafe extern "C" fn(plugin: *const NcPluginDescriptor, user_data: *mut c_void) -> NcStatus;

/// Ordinal of an entry in the issuing host's append-only plugin catalog.
///
/// Zero is a valid ordinal, and different host tables may issue the same
/// value. The native acquisition caller must use the issuing table.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NcPluginRegistration(usize);

impl NcPluginRegistration {
    /// Encodes a host catalog index as a raw registration. This does not establish provenance.
    pub const fn new(index: usize) -> Self {
        Self(index)
    }

    /// Returns the numeric catalog index without checking its origin or bounds.
    pub const fn index(self) -> usize {
        self.0
    }
}

/// Exact contract of the one root factory, without acquiring a live reference.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NcFactoryInfo {
    /// Exact IID and full ABI signature, retained for the process lifetime.
    pub interface: NcInterfaceId,
}

/// Complete borrowed description of one registered plugin.
/// Produced by registration, lookup and enumeration from a validated
/// [`NcPluginDescriptor`] and its first registration origin. The ordinal and
/// referenced storage survive catalog growth and lock release. Copying the
/// view does not acquire a factory reference.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NcPluginInfo {
    /// Stable plugin identity used for lookup.
    pub plugin_id: NcGuid,
    /// Qualified plugin name in immutable descriptor storage.
    pub qualified_name: NcUtf8View,
    /// Plugin release version text in immutable descriptor storage.
    pub version: NcUtf8View,
    /// First successful dynamic registration path; empty means static origin.
    /// This is provenance, not a file that callers need to reopen.
    pub library_path: NcUtf8View,
    /// The plugin's single root factory contract.
    pub factory: NcFactoryInfo,
    /// Immutable dependency descriptors in declared order, borrowed directly
    /// from the registered plugin's original description without a projection copy.
    /// May be null when `dependency_count` is zero; otherwise readable for exactly
    /// that many records. Registration validates this process-lived array.
    pub dependencies: *const crate::NcPluginDependencyDescriptor,
    /// Number of plugin dependency GUIDs in `dependencies`, at most [`crate::NC_COM_MAX_PLUGIN_DEPENDENCIES`].
    pub dependency_count: usize,
    /// Raw acquisition registration, usable with the table that issued this view.
    pub registration: NcPluginRegistration,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[cfg(target_pointer_width = "64")]
    fn complete_plugin_view_has_explicit_c_layout() {
        assert_eq!(core::mem::size_of::<NcFactoryInfo>(), 24);
        assert_eq!(core::mem::size_of::<NcPluginInfo>(), 112);
        assert_eq!(core::mem::offset_of!(NcPluginInfo, library_path), 48);
        assert_eq!(core::mem::offset_of!(NcPluginInfo, factory), 64);
        assert_eq!(core::mem::offset_of!(NcPluginInfo, dependencies), 88);
        assert_eq!(core::mem::offset_of!(NcPluginInfo, dependency_count), 96);
        assert_eq!(core::mem::offset_of!(NcPluginInfo, registration), 104);
    }
}
