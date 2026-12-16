//! Host-owned domain notification queue; plugin contracts have no channel dependency.
use neocogi_com_sdk::{ComArc, NcStatus, NcValueRef, NC_E_CLOSED};
use neocogi_example_com_host::contracts::{ExtentNotification, IExtentObserver, IExtentObserverAbi};

#[neocogi_com_sdk::com_object(neocogi_example_com_host::contracts::IExtentObserver, persist = false)]
/// Retains the sending endpoint, never the producer or application state.
struct Observer {
    /// Owned facts survive source destruction.
    sender: std::sync::mpsc::Sender<ExtentNotification>,
}
impl IExtentObserver for Observer {
    fn changed(&self, notification: NcValueRef<'_, ExtentNotification>) -> neocogi_com_sdk::ComResult<(), NcStatus> {
        notification
            .to_owned()
            .and_then(|value| self.sender.send(value).map_err(|_| NC_E_CLOSED))
            .into()
    }
}
/// Creates an ordinary host queue behind the domain's typed observer ABI.
pub fn channel() -> (ComArc<IExtentObserverAbi>, std::sync::mpsc::Receiver<ExtentNotification>) {
    let (sender, receiver) = std::sync::mpsc::channel();
    (ComArc::new(Observer { sender }), receiver)
}
