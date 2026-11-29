use neocogi_com_sdk::{ComInterface, IUNKNOWN_INTERFACE_ID, IUnknownVTable, NcAbiThreadingMode, __NcSupportedBy};

// A marker cannot assert the raw COM contract without an unsafe implementation.
struct ManualInterface(core::convert::Infallible, core::marker::PhantomData<*mut ()>);
unsafe impl<S: ?Sized> __NcSupportedBy<S> for ManualInterface {}

impl ComInterface for ManualInterface {
    const INTERFACE_ID: neocogi_com_sdk::NcInterfaceId = IUNKNOWN_INTERFACE_ID;
    type VTable = IUnknownVTable;
    const THREADING: NcAbiThreadingMode = NcAbiThreadingMode::LocalOnly;
}

fn main() {}
