use neocogi_com_sdk::{ComInterface, IUNKNOWN_INTERFACE_ID, IUnknownVTable, __nc_access::{LocalOnly}};

// A marker cannot assert the raw COM contract without an unsafe implementation.
enum ManualInterface {}

impl ComInterface for ManualInterface {
    const INTERFACE_ID: neocogi_com_sdk::NcInterfaceId = IUNKNOWN_INTERFACE_ID;
    type VTable = IUnknownVTable;
    type Threading = LocalOnly;
}

fn main() {}
