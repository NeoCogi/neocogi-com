include!(concat!(env!("OUT_DIR"), "/ncidl.include.rs"));
use neocogi_com_sdk::{com_object, NcStatus};
#[com_object(Counter)]
/// Concrete implementation for a generated counter call in an archive-only assembly.
struct Value;
impl Counter for Value {
    fn read(&self) -> Result<u32, NcStatus> { Ok(42) }
}
#[neocogi_com_sdk::plugin(name = "proof.archive.implementation")]
/// Acquire the consumer's implementation through the generated runtime contract.
fn acquire(_runtime: neocogi_com_sdk::RuntimeHandle) -> Result<neocogi_com_sdk::ComArc<CounterAbi>, NcStatus> {
    Ok(::neocogi_com_sdk::ComArc::new(Value))
}
/// Register and execute real COM calls through the linked host.
fn main() {
    let runtime = neocogi_com_host::initialize_runtime();
    assert_eq!(runtime.plugins().unwrap().len(), 0);
    // SAFETY: this extracted-only consumer links its complete implementation graph.
    let plugin = unsafe { runtime.register_plugin_descriptor(plugin_descriptor()) }.unwrap();
    let counter = plugin.acquire_root::<CounterAbi>().unwrap();
    assert_eq!(counter.read(), Ok(42));
    assert_eq!(runtime.abi_version(), neocogi_com_sdk::NC_COM_ABI_VERSION);
    assert_eq!(neocogi_com_host::initialize_runtime().plugins().unwrap().len(), 1);
    assert_eq!(counter.read(), Ok(42));
    println!("archive host: value=42; plugins=1");
}
