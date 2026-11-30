use neocogi_com_sdk::{com_object, ComBox, ComArc, IUnknown};

/// Shared objects accept initialized values, with no initializer closure API.
#[com_object(interfaces())]
struct Shared;

/// Exclusive objects use the same ordinary-construction contract.
#[com_object(interfaces(), ownership = exclusive)]
struct Exclusive;

fn main() {
    let _ = ComArc::<IUnknown>::new_cyclic(|_| Shared);
    let _ = ComBox::<IUnknown>::new_cyclic(|_| Exclusive);
}
