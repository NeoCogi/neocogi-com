//! Nested plugin routes acquisition through its supplied host tables.
extern crate self as linked_host_a;
/// Independently generated shared contract bindings.
pub mod contracts {
    include!(env!("LINKED_HOST_BINDINGS"));
}
use neocogi_com_sdk::{ComArc, NC_E_NOT_FOUND, NcPluginDescriptor, NcStaticUtf8, NcStatus, RegisteredPlugin, RuntimeHandle, com_object, guid_from_qualified_name};
/// Hard plugin identity; B must already be registered before A is loaded.
const B_ID: neocogi_com_sdk::NcGuid = guid_from_qualified_name("nc.tests.linked_host.b");
#[com_object(contracts::ICounter, persist = false)]
/// Service retains the registration for its hard dependency.
struct Nested {
    /// Each method acquires B from the same catalog that admitted A.
    dependency: RegisteredPlugin,
}
impl contracts::ICounter for Nested {
    /// Acquire and call B while A's own generated ABI call remains active.
    fn value(&self) -> neocogi_com_sdk::ComResult<u32, NcStatus> {
        neocogi_com_sdk::ComResult::from_fn(|| {
            let leaf = self.dependency.acquire_root::<contracts::ICounterAbi>()?;
            Ok(leaf.value().into_result()? + 1)
        })
    }
}
/// Acquiring A re-enters the selected host for both publication and acquisition.
#[neocogi_com_sdk::plugin(name = "nc.tests.linked_host.a", version = "1.0.0", dependencies = [B_ID])]
fn acquire(runtime: RuntimeHandle) -> Result<ComArc<contracts::ICounterAbi>, NcStatus> {
    // SAFETY: The host pins A and its immutable marker descriptor before
    // entering bootstrap. Publication requires the host's catalog write lock.
    unsafe { runtime.register_plugin_descriptor(&MARKER) }?;
    let dependency = runtime.find_plugin(B_ID).ok_or(NC_E_NOT_FOUND)?;
    let leaf = dependency.acquire_root::<contracts::ICounterAbi>()?;
    assert_eq!(leaf.value().into_result()?, 41);
    Ok(ComArc::new(Nested { dependency }))
}

/// Distinct descriptor published only when A's bootstrap runs.
static MARKER: NcPluginDescriptor = NcPluginDescriptor {
    plugin_id: guid_from_qualified_name("nc.tests.linked_host.marker"),
    qualified_name: NcStaticUtf8::from_static("nc.tests.linked_host.marker"),
    ..*plugin_descriptor()
};
