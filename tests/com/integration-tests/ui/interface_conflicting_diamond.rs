//! The same IID cannot select incompatible vtables through two ancestry paths.
#[allow(unused_imports, unused_macros)]
mod test_contracts { include!(env!("NC_COM_TEST_CONTRACTS")); }
use neocogi_com_sdk::{com_object};

extern crate self as fixture_ui_interface_conflicting_diamond;
test_contracts::ui_interface_conflicting_diamond!();
extern crate self as fixture_ui_conflicting_right;
test_contracts::ui_conflicting_right!();

#[com_object(interfaces(ILeft, IRight))]
/// Never reaches runtime construction because its layout contract is inconsistent.
struct Object;
impl ILeft for Object {}
impl IRight for Object {
    fn changed(&self) -> Result<(), neocogi_com_sdk::NcStatus> {
        Ok(())
    }
}

/// Forces the same construction path used by real implementations.
fn main() {
    let _ = ::neocogi_com_sdk::ComArc::<::neocogi_com_sdk::IUnknown>::new(Object);
}
