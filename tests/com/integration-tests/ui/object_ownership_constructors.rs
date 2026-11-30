use neocogi_com_sdk::{com_object, ComBox, ComArc, IUnknown};

/// Shared service constructors cannot publish exclusive instances.
#[com_object(interfaces(), ownership = shared)]
struct Service;

/// Exclusive classes cannot publish retainable shared instances.
#[com_object(interfaces(), ownership = exclusive)]
struct Widget;

fn main() {
    let _ = ComBox::<IUnknown>::new(Service);
    let _ = ComArc::<IUnknown>::new(Widget);
}
