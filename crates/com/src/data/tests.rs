//! Common shared lifecycle checks for the real byte and string implementations.

use super::*;
use core::cell::Cell;
use std::alloc::{GlobalAlloc, Layout, System};
use neocogi_com::IUnknown;

/// Observes the actual buffer and control addresses of one fixture.
#[derive(Clone, Copy)]
struct Frees {
    addresses: [*const u8; 2],
    counts: [usize; 2],
}

std::thread_local! {
    static WATCH: Cell<Option<Frees>> = const { Cell::new(None) };
    static REJECT: Cell<Option<Layout>> = const { Cell::new(None) };
}

struct FixtureAllocator;

#[global_allocator]
static ALLOCATOR: FixtureAllocator = FixtureAllocator;

// SAFETY: every allocation operation forwards to System with the same layout.
// Observation uses allocation-free thread-local storage.
unsafe impl GlobalAlloc for FixtureAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if REJECT
            .try_with(|reject| {
                if reject.get() == Some(layout) {
                    reject.set(None);
                    true
                } else {
                    false
                }
            })
            .unwrap_or(false)
        {
            return core::ptr::null_mut();
        }
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        unsafe { System.realloc(ptr, layout, size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let _ = WATCH.try_with(|watch| {
            if let Some(mut frees) = watch.get() {
                for (address, count) in frees.addresses.into_iter().zip(&mut frees.counts) {
                    if ptr.cast_const() == address {
                        *count = count.wrapping_add(1);
                    }
                }
                watch.set(Some(frees));
            }
        });
        unsafe { System.dealloc(ptr, layout) };
    }
}

/// Final strong release destroys the byte storage. The weak credit keeps the
/// original header until its own final release.
fn assert_separate_frees<I: ComInterface>(owner: ComArc<I>, buffer: *const u8) {
    let observer = owner.downgrade();
    let addresses = [buffer, owner.as_raw().object.cast_const().cast()];
    WATCH.with(|watch| assert!(watch.replace(Some(Frees { addresses, counts: [0; 2] })).is_none()));
    drop(owner);
    let after_strong = WATCH.with(|watch| watch.get().unwrap().counts);
    assert!(observer.upgrade().unwrap().is_none());
    drop(observer);
    let after_weak = WATCH.with(|watch| watch.take().unwrap().counts);
    assert_eq!(after_strong, [1, 0]);
    assert_eq!(after_weak, [1, 1]);
}

#[test]
fn final_strong_frees_the_buffer_and_final_weak_frees_the_header() {
    let bytes = vec![1, 2, 3];
    let bytes_buffer = bytes.as_ptr();
    assert_separate_frees(NcBytes::from_vec(bytes), bytes_buffer);

    let text = String::from("café 🦀");
    let text_buffer = text.as_ptr();
    assert_separate_frees(NcString::from_string(text), text_buffer);
}

#[test]
fn immutable_byte_owner_uses_the_common_weak_lifetime() {
    let bytes = NcBytes::from_vec(vec![1, 2, 3]);
    let weak = bytes.downgrade();
    let identity = bytes.query::<IUnknown>().unwrap();
    assert!(weak.same_object(&identity.downgrade()));
    let promoted = weak.upgrade().unwrap().unwrap();
    drop(bytes);
    drop(identity);
    assert_eq!(promoted.to_vec().unwrap(), vec![1, 2, 3]);
    drop(promoted);
    assert!(weak.upgrade().unwrap().is_none());
    assert!(weak.query::<IUnknown>().unwrap().same_object(&weak));
}

/// All three concrete tables must read their own storage and reject out-of-range reads.
#[test]
fn byte_and_string_receivers_preserve_index_and_copy_bounds() {
    let text = NcString::from_utf8_str("é");
    let bytes = text.query::<INcBytesAbi>().unwrap();
    let standalone = NcBytes::from_slice(&[0xff, 0]);
    assert_eq!(text.byte_len(), Ok(2));
    assert_eq!(text.byte_at(1), Ok(0xa9));
    assert_eq!(text.byte_at(2), Err(NC_E_OUT_OF_RANGE));
    let mut out = [0x55; 2];
    assert_eq!(text.copy_to(1, &mut out), Err(NC_E_OUT_OF_RANGE));
    assert_eq!(out, [0x55; 2]);
    for (owner, expected) in [(bytes, [0xc3, 0xa9]), (standalone, [0xff, 0])] {
        assert_eq!(owner.len(), Ok(2));
        assert_eq!(owner.byte_at(1), Ok(expected[1]));
        assert_eq!(owner.byte_at(2), Err(NC_E_OUT_OF_RANGE));
        owner.copy_to(0, &mut out).unwrap();
        assert_eq!(out, expected);
        assert_eq!(owner.copy_to(u64::MAX, &mut out), Err(NC_E_OUT_OF_RANGE));
        assert_eq!(out, expected);
    }
}

/// Each view can outlive the other and copy across UTF-8 character boundaries.
#[test]
fn both_string_views_copy_exact_byte_ranges_as_sole_owner() {
    let text = NcString::from_utf8_str("éλ");
    let bytes = text.query::<INcBytesAbi>().unwrap();
    drop(text);
    let mut out = [0; 2];
    bytes.copy_to(1, &mut out).unwrap();
    assert_eq!(out, [0xa9, 0xce]);
    assert_eq!(bytes.copy_to(3, &mut out), Err(NC_E_OUT_OF_RANGE));
    assert_eq!(bytes.copy_to(u64::MAX, &mut out), Err(NC_E_OUT_OF_RANGE));
    assert_eq!(out, [0xa9, 0xce]);
    let raw = bytes.as_raw();
    // SAFETY: The byte owner is live and empty ranges permit a null destination.
    let empty = |offset| unsafe { ((*raw.vtable).copy_to)(raw.object, offset, 0, core::ptr::null_mut()) };
    assert_eq!(empty(4), NC_OK);
    assert_eq!(empty(5), NC_E_OUT_OF_RANGE);

    let text = bytes.query::<INcStringAbi>().unwrap();
    drop(bytes);
    out.fill(0);
    text.copy_to(1, &mut out).unwrap();
    assert_eq!(out, [0xa9, 0xce]);
    assert_eq!(text.copy_to(3, &mut out), Err(NC_E_OUT_OF_RANGE));
    assert_eq!(text.copy_to(u64::MAX, &mut out), Err(NC_E_OUT_OF_RANGE));
    assert_eq!(out, [0xa9, 0xce]);
    let raw = text.as_raw();
    // SAFETY: The string owner is live and empty ranges permit a null destination.
    let empty = |offset| unsafe { ((*raw.vtable).copy_to)(raw.object, offset, 0, core::ptr::null_mut()) };
    assert_eq!(empty(4), NC_OK);
    assert_eq!(empty(5), NC_E_OUT_OF_RANGE);
}

#[test]
fn string_and_its_byte_facet_keep_one_header_and_two_exact_tables() {
    let expected = "café 🦀";
    let text = NcString::from_utf8_str(expected);
    let bytes = text.query::<INcBytesAbi>().unwrap();
    let round_trip = bytes.query::<INcStringAbi>().unwrap();
    let identity = bytes.query::<IUnknown>().unwrap();
    let standalone = NcBytes::from_slice(expected.as_bytes());
    assert!(text.as_com_ref().same_object(bytes.as_com_ref()));
    assert!(identity.as_com_ref().same_object(text.as_com_ref()));
    assert_eq!(round_trip.as_raw().vtable, text.as_raw().vtable);
    assert_ne!(bytes.as_raw().vtable, standalone.as_raw().vtable);
    assert_eq!(identity.com_typeid(), text.com_typeid());
    assert_eq!(bytes.com_typeid(), text.com_typeid());
    assert_ne!(standalone.com_typeid(), text.com_typeid());
    let observed_text = text.downgrade();
    let observed_bytes = bytes.downgrade();
    assert!(observed_text.same_object(&observed_bytes));

    drop((text, round_trip, identity));
    assert_eq!(bytes.to_vec().unwrap(), expected.as_bytes());
    let promoted_text = observed_text.upgrade().unwrap().unwrap();
    assert_eq!(promoted_text.to_string().unwrap(), expected);
    drop((bytes, promoted_text));

    let expired_bytes = observed_text.query::<INcBytesAbi>().unwrap();
    let expired_text = observed_bytes.query::<INcStringAbi>().unwrap();
    assert!(expired_bytes.same_object(&expired_text));
    assert!(expired_bytes.upgrade().unwrap().is_none());
    assert!(expired_text.upgrade().unwrap().is_none());
}

#[cfg(feature = "macros")]
#[test]
fn fallible_generated_constructors_drop_values_on_allocation_refusal() {
    use crate::{ComBox, __ComBoxedInner};

    std::thread_local! { static DROPS: Cell<u32> = const { Cell::new(0) }; }

    struct ObserveDrop;

    impl Drop for ObserveDrop {
        fn drop(&mut self) {
            DROPS.with(|drops| drops.set(drops.get() + 1));
        }
    }

    #[crate::com_object(interfaces(), neocogi_com = crate, persist = false)]
    struct Shared {
        _observe: ObserveDrop,
    }

    #[crate::com_object(interfaces(), ownership = exclusive, neocogi_com = crate, persist = false)]
    struct Exclusive {
        _observe: ObserveDrop,
    }

    // Set a per-thread refusal for the real owner allocation layout, then observe
    // whether the as-yet private application value is destroyed.
    REJECT.with(|reject| reject.set(Some(Layout::new::<__ComSharedInner<Shared>>())));
    assert_eq!(ComArc::<IUnknown>::try_new(Shared { _observe: ObserveDrop }).unwrap_err(), NC_E_OUT_OF_MEMORY);
    assert_eq!(DROPS.with(Cell::get), 1);
    REJECT.with(|reject| reject.set(Some(Layout::new::<__ComBoxedInner<Exclusive>>())));
    assert_eq!(
        ComBox::<IUnknown>::try_new(Exclusive { _observe: ObserveDrop }).unwrap_err(),
        NC_E_OUT_OF_MEMORY
    );
    assert_eq!(DROPS.with(Cell::get), 2);
}
