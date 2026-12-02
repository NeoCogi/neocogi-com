#[allow(unused_imports, unused_macros)]
mod test_contracts { include!(env!("NC_COM_TEST_CONTRACTS")); }
use neocogi_com_sdk::{com_object};

extern crate self as fixture_ui_object_ordinary_interface;
test_contracts::ui_object_ordinary_interface!();

#[com_object(IObject)]
/// The same object macro supports services and construction implementations.
struct Object;

impl IObject for Object {}

fn main() {}
