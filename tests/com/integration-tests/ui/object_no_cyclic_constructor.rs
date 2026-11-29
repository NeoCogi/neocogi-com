use neocogi_com_sdk::{com_object, ComBox, IUnknown};

/// Shared objects accept initialized values, with no initializer closure API.
#[com_object(interfaces())]
struct Shared;

/// Exclusive objects use the same ordinary-construction contract.
#[com_object(interfaces(), ownership = exclusive)]
struct Exclusive;

fn main() {
    let _ = Shared::from_value_cyclic::<IUnknown>(|_| Shared);
    let _ = Shared::into_local_cyclic::<IUnknown>(|_| Shared);
    let _ = ComBox::<IUnknown>::new_cyclic(|_| Exclusive);
}
