//! Measures separate shared ownership paths with an otherwise empty implementation.
//! Run with `cargo run --release -p neocogi-com-tests --example query_cost`.
//! Sample zero is warm-up. Each row includes the elapsed time and operation count.

use neocogi_com_sdk::{com_object, ComArc, ComInterface, IUnknown, NcAbiDigest, NcGuid, NcInterfaceId, NC_E_ABI_VERSION, NC_E_NOINTERFACE};
use std::{hint::black_box, time::Instant};

#[allow(dead_code, unused_imports)]
mod bindings {
    include!(concat!(env!("OUT_DIR"), "/example_query_cost.rs"));
}
use bindings::*;

#[com_object(interfaces(ILeaf))]
/// An empty implementation whose five interfaces use one shared allocation.
struct Leaf;
impl IWidget for Leaf {}
impl ILayout for Leaf {}
impl IEvents for Leaf {}
impl ILeaf for Leaf {}

/// Times a batch without rounding short operations to whole nanoseconds.
fn measure(label: &str, mut operation: impl FnMut()) {
    const ITERATIONS: u32 = 1_000_000;
    for sample in 0..6 {
        let start = Instant::now();
        for _ in 0..ITERATIONS {
            operation();
        }
        println!("{label}\t{sample}\t{ITERATIONS}\t{}", start.elapsed().as_nanos());
    }
}

fn main() {
    let owner = ComArc::<ILeafAbi>::new(Leaf);
    let weak = owner.downgrade();
    let missing = NcInterfaceId::new(NcGuid::from_uuid_bytes([0; 16]), IUnknown::INTERFACE_ID.abi_signature);
    let stale = NcInterfaceId::new(ILeafAbi::INTERFACE_ID.iid, NcAbiDigest::from_static(&[0xa5; 32]));
    assert_eq!(owner.supports_interface_id(&missing), Err(NC_E_NOINTERFACE));
    assert_eq!(owner.supports_interface_id(&stale), Err(NC_E_ABI_VERSION));

    println!("operation\tsample\titerations\telapsed_ns");
    measure("same-query/drop", || drop(black_box(black_box(&owner).query::<ILeafAbi>().unwrap())));
    measure("cross-query/drop", || drop(black_box(black_box(&owner).query::<ILayoutAbi>().unwrap())));
    measure("missing-iid", || {
        let _ = black_box(black_box(&owner).supports_interface_id(black_box(&missing)));
    });
    measure("stale-digest", || {
        let _ = black_box(black_box(&owner).supports_interface_id(black_box(&stale)));
    });
    measure("clone/drop", || drop(black_box(black_box(&owner).clone())));
    measure("upgrade/drop", || drop(black_box(black_box(&weak).upgrade().unwrap().unwrap())));
}
