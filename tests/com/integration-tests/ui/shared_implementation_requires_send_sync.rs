#[allow(unused_imports, unused_macros)]
mod test_contracts { include!(env!("NC_COM_TEST_CONTRACTS")); }
use neocogi_com_sdk::{NcStatus, com_object};
use std::rc::Rc;

extern crate self as fixture_ui_shared_implementation_requires_send_sync;
test_contracts::ui_shared_implementation_requires_send_sync!();

#[com_object(interfaces(ISharedRequiresSendSync))]
pub struct LocalImplementation {
    #[com_persist(skip)]
    value: Rc<u32>,
}

impl ISharedRequiresSendSync for LocalImplementation {
    fn value(&self) -> Result<u32, NcStatus> {
        Ok(*self.value)
    }
}

fn main() {}
