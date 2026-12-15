//! Ordinary live classes cannot register either kind of saved constructor.
use neocogi_com_sdk::{com_object, persistence::ObjectFactoryRegistry};

#[com_object(persist = false)]
struct Live;

#[com_object(ownership = exclusive, persist = false)]
struct Session;

fn register(registry: &mut ObjectFactoryRegistry) {
    let _ = registry.register_arc::<Live>();
    let _ = registry.register_box::<Session>();
}

fn main() {}
