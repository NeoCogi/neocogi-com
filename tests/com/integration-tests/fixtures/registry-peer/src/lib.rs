//! Independently compiled implementation exercising nested access to the host registry.
extern crate self as nc_registry_peer;
#[cfg(not(feature = "private-persistence"))]
/// Generated contract shared with the linked host and its other plugins.
pub mod contracts {
    include!(env!("IDL_EXAMPLE_BINDINGS"));
}

#[cfg(not(feature = "private-persistence"))]
use neocogi_com_sdk::{ComArc, NC_E_NOT_FOUND, NcStatus, RuntimeHandle, guid_from_qualified_name};
#[cfg(not(feature = "private-persistence"))]
use contracts::ExampleFactoryAbi;

/// Required plugin A is admitted by the host before publishing this peer.
#[cfg(not(feature = "private-persistence"))]
const SAMPLE: neocogi_com_sdk::NcGuid = guid_from_qualified_name("nc.examples.factory_plugin_component");

/// Acquiring B publishes a marker in the supplied host and acquires A through
/// that same access. Returning A's owned root also exercises cross-DSO transfer.
/// Registering the same descriptor reuses its entry. Other plugins may register
/// concurrently, so only the controlled host checks the catalog size.
#[cfg(not(feature = "private-persistence"))]
#[neocogi_com_sdk::plugin(name = "nc.tests.registry-peer", dependencies = [SAMPLE])]
fn acquire(runtime: RuntimeHandle) -> Result<ComArc<ExampleFactoryAbi>, NcStatus> {
    // SAFETY: the host has pinned this DLL before calling its bootstrap. The
    // marker and every reachable field/function share that process-lived image.
    unsafe { runtime.register_plugin_descriptor(&MARKER) }?;
    runtime.find_plugin(SAMPLE).ok_or(NC_E_NOT_FOUND)?.acquire_root()
}

/// Metadata publication is separate from acquisition; the host observes this
/// only after entering B, and B keeps no cached/invented runtime implementation.
#[cfg(not(feature = "private-persistence"))]
static MARKER: neocogi_com_sdk::NcPluginDescriptor = neocogi_com_sdk::NcPluginDescriptor {
    plugin_id: guid_from_qualified_name("nc.tests.registry-peer.marker"),
    qualified_name: neocogi_com_sdk::NcStaticUtf8::from_static("nc.tests.registry-peer.marker"),
    ..*plugin_descriptor()
};

#[cfg(feature = "private-persistence")]
mod persistence;
