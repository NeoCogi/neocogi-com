#[allow(unused_imports, unused_macros)]
mod test_contracts { include!(env!("NC_COM_TEST_CONTRACTS")); }
use neocogi_com_sdk::{ComArc, IUnknown, com_object};

extern crate self as fixture_ui_comptr_thread_local_send;
test_contracts::ui_comptr_thread_local_send!();

#[com_object(interfaces(IThreadLocalSend))]
pub struct ThreadLocalObject;

impl IThreadLocalSend for ThreadLocalObject {
    fn value(&self) -> u32 {
        1
    }
}

fn main() {
    let unknown: ComArc<IUnknown> = ComArc::<IUnknown>::new(ThreadLocalObject);
    std::thread::spawn(move || drop(unknown));
}
