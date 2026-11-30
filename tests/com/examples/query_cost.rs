//! Controlled five-interface query/ownership probe; no rendering or application work.
//! Run with `cargo run --release -p neocogi-com-tests --example query_cost`.
//! Each line reports integer nanoseconds per successful query plus balanced release;
//! discard the first warmup line and compare the remaining samples on the same host.
use neocogi_com_sdk::{com_object, ComInterface, IUnknown};
use std::{hint::black_box, time::Instant};

// Contract identity and wire codecs are compiled from examples/schemas/nc/examples/query_cost.ncidl.
#[allow(dead_code, unused_imports)]
mod bindings {
    include!(concat!(env!("OUT_DIR"), "/example_query_cost.rs"));
}
use bindings::*;

#[com_object(interfaces(ILeaf))]
/// State is irrelevant to query dispatch and deliberately empty.
struct Leaf;
impl IWidget for Leaf {}
impl ILayout for Leaf {}
impl IEvents for Leaf {}
impl ILeaf for Leaf {}

/// Times rotating successful queries with exactly balanced ownership transfers.
fn main() {
    let object = ::neocogi_com_sdk::ComArc::<::neocogi_com_sdk::IUnknown>::new(Leaf);
    let identities = [
        IUnknown::INTERFACE_ID,
        ILeafAbi::INTERFACE_ID,
        IWidgetAbi::INTERFACE_ID,
        ILayoutAbi::INTERFACE_ID,
        IEventsAbi::INTERFACE_ID,
    ];
    let source = black_box(object.as_raw_lender());
    // Repeated runs expose scheduling variation; ignore the first warmup sample.
    for _ in 0..6 {
        let start = Instant::now();
        for _ in 0..200_000 {
            for identity in &identities {
                // SAFETY: the owner keeps the allocation and operations live. Each
                // successful table selection is followed by one retain and release.
                unsafe {
                    let view = neocogi_com_sdk::raw::__nc_select_shared(source, black_box(identity)).unwrap();
                    neocogi_com_sdk::raw::add_ref(source);
                    neocogi_com_sdk::raw::release(neocogi_com_sdk::NcRawSharedOwner { view, ownership: source.ownership });
                }
            }
        }
        println!("{}", start.elapsed().as_nanos() / 1_000_000);
    }
}
