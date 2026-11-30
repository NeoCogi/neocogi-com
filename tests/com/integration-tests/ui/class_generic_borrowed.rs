#[allow(unused_imports, unused_macros)]
mod test_contracts { include!(env!("NC_COM_TEST_CONTRACTS")); }
use neocogi_com_sdk::{com_object, NcStatus};

extern crate self as fixture_ui_class_generic_borrowed;
test_contracts::ui_class_generic_borrowed!();

#[com_object(interfaces(IRead))]
struct Reader<T: AsRef<str>> {
    value: T,
}
impl<T: AsRef<str>> IRead for Reader<T> {
    fn length(&self) -> Result<u32, NcStatus> {
        Ok(self.value.as_ref().len() as u32)
    }
}

fn main() {
    let value = String::from("stack-owned text");
    let _retained = ::neocogi_com_sdk::ComArc::<::neocogi_com_sdk::IUnknown>::new(Reader { value: value.as_str() });
}
