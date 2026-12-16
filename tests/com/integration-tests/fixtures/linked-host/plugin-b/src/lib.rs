//! Leaf plugin receives the runtime originally selected by the application.
extern crate self as linked_host_b;
/// Independently generated shared contract bindings.
pub mod contracts {
    include!(env!("LINKED_HOST_BINDINGS"));
}
use neocogi_com_sdk::{ComArc, NcStatus, RuntimeHandle, com_object, guid_from_qualified_name};
#[com_object(contracts::ICounter)]
/// Private leaf implementation remains in this implementation module.
struct Leaf;
impl contracts::ICounter for Leaf {
    /// Real vtable dispatch returns the leaf's value.
    fn value(&self) -> neocogi_com_sdk::ComResult<u32, NcStatus> {
        neocogi_com_sdk::ComResult::Ok(41)
    }
}
/// Bootstrap must see A's registration through the original host's catalog.
#[neocogi_com_sdk::plugin(name = "nc.tests.linked_host.b", version = "1.0.0")]
fn acquire(runtime: RuntimeHandle) -> Result<ComArc<contracts::ICounterAbi>, NcStatus> {
    if runtime.find_plugin(guid_from_qualified_name("nc.tests.linked_host.a")).is_none() {
        return Err(neocogi_com_sdk::NC_E_NOT_FOUND);
    }
    Ok(ComArc::new(Leaf))
}
