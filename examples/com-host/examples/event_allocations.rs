//! Single-threaded allocation probe for domain notifications and ordinary updates.
//! Run with: cargo run -p neocogi-example-com-host --example event_allocations --features monolith

#[path = "../support/notification_channel.rs"]
mod notification_channel;
use std::{
    alloc::{GlobalAlloc, Layout, System},
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
};
use neocogi_com_sdk::{ComArc, RuntimeHandle};
use neocogi_com_sdk::NcValueRef;
use neocogi_example_com_host::contracts::{ExampleFactoryAbi, ExampleObjectAbi, Extent};

/// Gates counting around the measured setup or synchronous delivery only.
static COUNTING: AtomicBool = AtomicBool::new(false);
/// Counts allocation/reallocation calls, not bytes or elapsed time.
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
/// Largest requested allocation in a measured operation.
static LARGEST_ALLOCATION: AtomicUsize = AtomicUsize::new(0);

/// Delegates every memory operation unchanged to the system allocator.
struct CountingAllocator;
#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

/// Records allocation calls without allocating or taking a lock itself.
fn allocated(bytes: usize) {
    if COUNTING.load(Ordering::Relaxed) {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        LARGEST_ALLOCATION.fetch_max(bytes, Ordering::Relaxed);
    }
}
// SAFETY: Every operation forwards the caller's original allocation contract to System.
unsafe impl GlobalAlloc for CountingAllocator {
    /// Measures a normal allocation while preserving its requested layout.
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        allocated(layout.size());
        // SAFETY: GlobalAlloc callers provide the required valid layout.
        unsafe { System.alloc(layout) }
    }
    /// Measures a zeroed allocation without changing initialization guarantees.
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        allocated(layout.size());
        // SAFETY: The forwarded layout satisfies the allocator contract.
        unsafe { System.alloc_zeroed(layout) }
    }
    /// Reallocation may allocate even if a particular allocator grows in place.
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        allocated(size);
        // SAFETY: The pointer, old layout and new size come from a valid realloc call.
        unsafe { System.realloc(pointer, layout, size) }
    }
    /// Frees through the allocator that supplied the storage.
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: The caller supplies the live pointer and its original layout.
        unsafe { System.dealloc(pointer, layout) }
    }
}

/// Measures one synchronous operation and returns its result with the count.
fn count<T>(operation: impl FnOnce() -> T) -> (T, usize) {
    ALLOCATIONS.store(0, Ordering::Relaxed);
    LARGEST_ALLOCATION.store(0, Ordering::Relaxed);
    COUNTING.store(true, Ordering::Relaxed);
    let result = operation();
    COUNTING.store(false, Ordering::Relaxed);
    (result, ALLOCATIONS.load(Ordering::Relaxed))
}

/// Emits and drains scalar events; assertion formatting only runs on a failure.
fn deliver(object: &ComArc<ExampleObjectAbi>, messages: &std::sync::mpsc::Receiver<neocogi_example_com_host::contracts::ExtentNotification>) {
    for width in 0..10_000 {
        object.resize(Extent { width, height: 1 }).into_result().unwrap();
        let message = messages.try_recv().unwrap();
        let origin = message.source;
        let event = message.extent;
        assert_eq!(event.width, width);
        assert!(origin.upgrade().unwrap().unwrap().as_com_ref().same_object(object.as_com_ref()));
    }
}

/// Measures concrete receiver construction and repeated typed ABI delivery separately.
#[neocogi_com_sdk::com_main]
fn main(runtime: RuntimeHandle) {
    // A valid collection count followed by no elements must not reserve 64 MiB
    // for 65,536 records of 1,024 bytes each before detecting truncated input.
    count(|| {
        assert!(neocogi_com_serialization::ncb::from_slice::<Vec<[u8; 1024]>>(b"NCB\x01\0\0\x01\0").is_err());
    });
    let largest = LARGEST_ALLOCATION.load(Ordering::Relaxed);
    assert!(largest <= 4096, "malformed input reserved {largest} bytes before validation");
    println!("largest eager allocation for truncated large-record collection: {largest} bytes");
    // SAFETY: The immutable descriptor and implementation are linked into this executable.
    let plugin = unsafe { runtime.register_plugin_descriptor(nc_example_com::plugin_descriptor()) }.unwrap();
    let factory = plugin.acquire_root::<ExampleFactoryAbi>().unwrap();
    let unobserved = neocogi_example_com_host::contracts::ExtentBinding::Unobserved;
    let (silent, unobserved_construction) = count(|| {
        factory
            .create(Extent { width: 0, height: 0 }, NcValueRef::new(&unobserved).unwrap())
            .into_result()
            .unwrap()
    });
    println!("unobserved factory construction: {unobserved_construction} allocations");
    let ((), silent_delivery) = count(|| {
        for width in 0..10_000 {
            silent.resize(Extent { width, height: 1 }).into_result().unwrap();
        }
    });
    assert_eq!(silent_delivery, 0, "unobserved domain updates need no snapshot allocation");
    println!("10,000 unobserved updates: {silent_delivery} allocations");
    let ((queue, messages), binding) = count(notification_channel::channel);
    let events = neocogi_example_com_host::contracts::ExtentBinding::Observed(queue);
    let (object, observed_construction) = count(|| {
        factory
            .create(Extent { width: 0, height: 0 }, NcValueRef::new(&events).unwrap())
            .into_result()
            .unwrap()
    });
    let ((), delivery) = count(|| deliver(&object, &messages));
    println!("common receiver and channel: {binding} allocations");
    println!("observed factory construction: {observed_construction} allocations");
    println!("10,000 scalar events including channel storage: {delivery} allocations");
}
