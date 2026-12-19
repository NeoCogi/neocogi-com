//! Header-free dispatch borrows and ownership of a separately returned allocation.

#[allow(unused_imports, unused_macros)]
mod test_contracts {
    include!(concat!(env!("OUT_DIR"), "/test_contracts.rs"));
}
extern crate self as fixture_borrowed_calls;
test_contracts::borrowed_calls!();

use neocogi_com_sdk::{
    ComResult, ComArc, ComInterface, ComRaw, ComRef, ComWeak, IUnknownVTable, NC_E_ABI_VERSION, NC_E_CLOSED, NC_E_OUT_OF_RANGE, NcOutputBuffer,
    NcRawSharedOwner, NcStatus,
    lifetime::{NcObjectTypeInfo, NcSharedLifetimeState},
};
use std::{
    cell::{Cell, RefCell},
    ffi::c_void,
    rc::Rc,
};

/// Observations kept alive after the returned allocation is reclaimed.
#[derive(Default)]
struct Events {
    destroyed: Cell<u32>,
    freed: Cell<u32>,
}

/// A callable stack receiver with no lifetime header.
struct Receiver {
    events: Rc<Events>,
    returned: RefCell<Option<ComWeak<IDerivedCounterAbi>>>,
}

/// Concrete result allocation B, independent of the receiver A.
#[repr(C)]
struct Returned {
    header: NcSharedLifetimeState,
    events: Rc<Events>,
}

unsafe extern "C" fn destroy(object: *mut c_void) {
    // SAFETY: Final strong release supplies the original live Returned.
    let events = unsafe { &(*object.cast::<Returned>()).events };
    events.destroyed.set(events.destroyed.get() + 1);
}

unsafe extern "C" fn free(object: *mut c_void) {
    // SAFETY: The final weak supplies the original Box, once.
    let returned = unsafe { Box::from_raw(object.cast::<Returned>()) };
    returned.events.freed.set(returned.events.freed.get() + 1);
}

static CLASS_TABLE: neocogi_com_sdk::NcObjectUnknownVTable = neocogi_com_sdk::NcObjectUnknownVTable::ordinary(concat!(module_path!(), "::Returned"));
static CLASS: NcObjectTypeInfo = NcObjectTypeInfo {
    destroy_value: destroy,
    deallocate: free,
    interfaces: [CLASS_TABLE.as_unknown_ptr(), (&raw const RESULT_TABLE).cast(), (&raw const RESULT_BASE).cast()].as_ptr(),
    interface_count: 3,
};

unsafe extern "C" fn receiver_value(_: *mut c_void, out: *mut u32) {
    // SAFETY: The generated caller provides one writable result slot.
    unsafe { out.write(23) };
}

unsafe extern "C" fn result_value(_: *mut c_void, out: *mut u32) {
    // SAFETY: The generated caller provides one writable result slot.
    unsafe { out.write(7) };
}

/// Independently authored ABI record for Option<ComArc<IDerivedCounter>>.
#[repr(C)]
union OwnerPayload {
    none: u8,
    some: core::mem::ManuallyDrop<NcRawSharedOwner<IDerivedCounterAbi>>,
}

#[repr(C)]
struct OptionalOwner {
    tag: i64,
    payload: OwnerPayload,
}

/// Returns an optional owner and two boolean output prefixes. Scenario 4 publishes both prefixes.
unsafe extern "C" fn call_receiver<W>(
    this: *mut c_void,
    _: u64,
    good_len: u64,
    good: *mut u8,
    good_written: *mut u64,
    _: u64,
    bad_len: u64,
    bad: *mut u8,
    bad_written: *mut u64,
    scenario: u8,
    out: *mut W,
) {
    let out = out.cast::<neocogi_com_sdk::ValueResult<OptionalOwner, neocogi_com_sdk::NcStatus>>();
    assert_eq!((good_len, bad_len), (1, if scenario == 4 { 2 } else { 1 }));
    // SAFETY: The paired stack adapter and all prepared outputs are live.
    let receiver = unsafe { &*this.cast::<Receiver>() };
    unsafe {
        good.write(1);
        good_written.write(1);
        if scenario == 4 {
            bad.write(0);
            bad.add(1).write(1);
            bad_written.write(2);
        } else {
            // Report an excessive count without writing outside the one valid slot.
            bad.write(0);
            bad_written.write(bad_len + 1);
        }
    }
    match scenario {
        2 | 4 => {
            unsafe {
                out.write(neocogi_com_sdk::ValueResult::ok(OptionalOwner {
                    tag: 0,
                    payload: OwnerPayload { none: 0 },
                }))
            };
            return;
        }
        3 => {
            // SAFETY: an error is delivered in the same tagged slot.
            unsafe {
                good_written.write(0);
                bad_written.write(0);
                out.write(neocogi_com_sdk::ValueResult::err(NC_E_CLOSED));
            }
            return;
        }
        _ => {}
    }
    let object = Box::into_raw(Box::new(Returned {
        header: NcSharedLifetimeState::new(&CLASS),
        events: receiver.events.clone(),
    }));
    // SAFETY: The fixture allocated, initialized and selected this exact backing.
    let result = unsafe {
        ComArc::<IDerivedCounterAbi>::from_raw(NcRawSharedOwner {
            view: ComRaw {
                object: object.cast(),
                vtable: &RESULT_TABLE,
            },
        })
    };
    *receiver.returned.borrow_mut() = Some(result.downgrade());
    let mut result = result.into_raw();
    if scenario == 1 {
        result.view.vtable = &STALE_TABLE;
    }
    // SAFETY: the generated result slot supplies the matching writable tagged record.
    unsafe {
        out.write(neocogi_com_sdk::ValueResult::ok(OptionalOwner {
            tag: 1,
            payload: OwnerPayload {
                some: core::mem::ManuallyDrop::new(result),
            },
        }))
    };
}

/// The returned facet can report an implementation error without publishing outputs.
unsafe extern "C" fn call_result<W>(
    _: *mut c_void,
    _: u64,
    _: u64,
    _: *mut u8,
    good_written: *mut u64,
    _: u64,
    _: u64,
    _: *mut u8,
    bad_written: *mut u64,
    _: u8,
    out: *mut W,
) {
    // SAFETY: this slot always delivers the same declared optional owner.
    unsafe {
        good_written.write(0);
        bad_written.write(0);
        out.cast::<neocogi_com_sdk::ValueResult<OptionalOwner, NcStatus>>()
            .write(neocogi_com_sdk::ValueResult::err(NC_E_CLOSED));
    }
}

static RECEIVER_TABLE: IDerivedCounterVTable = IDerivedCounterVTable {
    base: ICounterVTable {
        unknown: IUnknownVTable {
            interface_id: &IDerivedCounterAbi::INTERFACE_ID,
        },
        value: receiver_value,
        malformed_output: call_receiver,
    },
};
static RESULT_BASE: ICounterVTable = ICounterVTable {
    unknown: IUnknownVTable { interface_id: &ICounterAbi::INTERFACE_ID },
    value: result_value,
    malformed_output: call_result,
};
static RESULT_TABLE: IDerivedCounterVTable = IDerivedCounterVTable {
    base: ICounterVTable {
        unknown: IUnknownVTable {
            interface_id: &IDerivedCounterAbi::INTERFACE_ID,
        },
        ..RESULT_BASE
    },
};
static STALE_IDENTITY: neocogi_com_sdk::NcInterfaceId =
    neocogi_com_sdk::NcInterfaceId::new(IDerivedCounterAbi::INTERFACE_ID.iid, neocogi_com_sdk::NcAbiDigest::from_static(&[7; 32]));
static STALE_TABLE: IDerivedCounterVTable = IDerivedCounterVTable {
    base: ICounterVTable {
        unknown: IUnknownVTable { interface_id: &STALE_IDENTITY },
        ..RESULT_BASE
    },
};

#[test]
fn header_free_receiver_survives_rejected_result_and_late_output_failure() {
    for (scenario, error, destructions) in [
        (0, NC_E_OUT_OF_RANGE, 1),
        (1, NC_E_ABI_VERSION, 1),
        (2, NC_E_OUT_OF_RANGE, 0),
        (3, NC_E_CLOSED, 0),
    ] {
        let events = Rc::new(Events::default());
        let receiver = Receiver {
            events: events.clone(),
            returned: RefCell::new(None),
        };
        // SAFETY: the stack adapter provides the exact pair for this scope.
        let borrowed = unsafe {
            ComRef::<IDerivedCounterAbi>::from_raw(ComRaw {
                object: core::ptr::from_ref(&receiver).cast_mut().cast(),
                vtable: &RECEIVER_TABLE,
            })
        };
        assert_eq!(borrowed.value(), 23);
        let mut good = NcOutputBuffer::new();
        let mut bad = NcOutputBuffer::new();
        assert_eq!(
            borrowed
                .malformed_output(good.output(0, 1), bad.output(0, 1), scenario)
                .into_result()
                .unwrap_err(),
            error
        );
        assert!(good.is_empty());
        assert!(bad.is_empty());
        assert_eq!(borrowed.value(), 23);
        assert_eq!(events.destroyed.get(), destructions);
        assert_eq!(events.freed.get(), 0);
        if let Some(weak) = receiver.returned.borrow_mut().take() {
            assert!(weak.upgrade().unwrap().is_none());
            drop(weak);
            assert_eq!(events.freed.get(), 1);
        } else {
            assert_eq!(destructions, 0);
        }
    }
}

#[test]
fn borrowed_builtin_handles_share_copy_and_utf8_validation() {
    use neocogi_com_sdk::{NcString, ComStringExt, ComBytesExt, INcBytesAbi};
    let string = NcString::from_utf8_str("snowman: ☃");
    let borrowed = string.as_com_ref();
    assert_eq!(borrowed.to_string().unwrap(), "snowman: ☃");
    let bytes = string.query::<INcBytesAbi>().unwrap();
    assert_eq!(bytes.as_com_ref().to_vec().unwrap(), "snowman: ☃".as_bytes());
    let mut out = [0; 3];
    borrowed.copy_to(9, &mut out).unwrap();
    assert_eq!(&out, "☃".as_bytes());
}

#[test]
fn absent_shared_owner_still_publishes_both_valid_prefixes() {
    let events = Rc::new(Events::default());
    let receiver = Receiver {
        events: events.clone(),
        returned: RefCell::new(None),
    };
    // SAFETY: the stack adapter provides its exact pair throughout this test.
    let borrowed = unsafe {
        ComRef::<IDerivedCounterAbi>::from_raw(ComRaw {
            object: core::ptr::from_ref(&receiver).cast_mut().cast(),
            vtable: &RECEIVER_TABLE,
        })
    };
    let mut good = NcOutputBuffer::new();
    let mut bad = NcOutputBuffer::new();
    let result = borrowed.malformed_output(good.output(0, 1), bad.output(0, 2), 4).into_result().unwrap();
    assert!(matches!(result, neocogi_com_sdk::ComOption::None));
    assert_eq!(good.as_slice(), [true]);
    assert_eq!(bad.as_slice(), [false, true]);
    assert_eq!(events.destroyed.get(), 0);
}

/// Separate generated storage lets the same read-only interface use both owning policies.
#[neocogi_com_sdk::com_object(interfaces(IOwnerValue))]
struct SharedValue {
    /// Observes final release even after both the source and its child are gone.
    #[com_persist(skip)]
    drops: Rc<Cell<u32>>,
}

impl Drop for SharedValue {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

#[neocogi_com_sdk::com_object(interfaces(IOwnerValue), ownership = exclusive)]
struct BoxedValue(u32);

impl IOwnerValue for SharedValue {
    fn value(&self) -> u32 {
        7
    }
}

impl IOwnerValue for BoxedValue {
    fn value(&self) -> u32 {
        self.0
    }
}

/// Keeps one child alive for the full duration of every receiver borrow.
#[neocogi_com_sdk::com_object(interfaces(IValueSource))]
struct ValueSource {
    /// Only the owning case clones this reference.
    child: ComArc<IOwnerValueAbi>,
}

impl IValueSource for ValueSource {
    fn access(&self, own: bool) -> ValueAccess<'_> {
        if own {
            ValueAccess::Own(self.child.clone())
        } else {
            ValueAccess::View(self.child.as_com_ref())
        }
    }
}

/// Probes the strong count without consuming any of the references under test.
fn strong_count(owner: &ComArc<IOwnerValueAbi>) -> u32 {
    // SAFETY: the clone transfers exactly one live shared reference to release.
    unsafe { neocogi_com_sdk::testing::release_shared(owner.clone().into_raw()) }
}

/// The enum borrows the receiver, but an extracted owner can outlive it.
#[test]
fn mixed_result_transfers_one_strong_reference_only_for_the_owning_case() {
    for own in [false, true] {
        let drops = Rc::new(Cell::new(0));
        let child = ComArc::<IOwnerValueAbi>::new(SharedValue { drops: drops.clone() });
        let source = ComArc::<IValueSourceAbi>::new(ValueSource { child: child.clone() });
        assert_eq!(strong_count(&child), 2);
        let result = source.access(own);
        assert_eq!(strong_count(&child), if own { 3 } else { 2 });
        let extracted = match (own, result) {
            (false, ValueAccess::View(view)) => {
                assert_eq!(view.as_raw(), child.as_raw());
                assert_eq!(view.value(), 7);
                None
            }
            (true, ValueAccess::Own(owner)) => {
                assert_eq!(owner.as_raw(), child.as_raw());
                Some(owner)
            }
            _ => panic!("wrong case for own = {own}"),
        };
        drop(child);
        assert_eq!(drops.get(), 0);
        drop(source);
        if let Some(owner) = extracted {
            assert_eq!(drops.get(), 0);
            assert_eq!(strong_count(&owner), 1);
            assert_eq!(owner.value(), 7);
            drop(owner);
        }
        assert_eq!(drops.get(), 1);
    }
}

#[neocogi_com_sdk::com_object(interfaces(IOwnerBorrowProbe))]
struct OwnerBorrowProbe;

impl IOwnerBorrowProbe for OwnerBorrowProbe {
    fn share(&self, source: neocogi_com_sdk::SharedBorrow<'_, IOwnerValueAbi>) -> ComResult<u32, NcStatus> {
        source.try_retain().map(|owner| owner.value()).into()
    }

    fn expired(&self, source: neocogi_com_sdk::WeakBorrow<'_, IOwnerValueAbi>) -> ComResult<bool, NcStatus> {
        ComResult::from_fn(|| Ok(source.try_query::<IOwnerValueAbi>()?.upgrade()?.is_none()))
    }

    fn exclusive(&self, source: neocogi_com_sdk::BoxBorrow<'_, IOwnerValueAbi>) -> ComResult<u32, NcStatus> {
        ComResult::Ok(source.as_com_ref().value())
    }
}

#[test]
fn generated_owner_borrows_cross_native_slots_with_the_declared_policy() {
    use neocogi_com_sdk::{BoxBorrow, ComBox, SharedBorrow, WeakBorrow, idl_metadata::MethodType};

    let probe = ComArc::<IOwnerBorrowProbeAbi>::new(OwnerBorrowProbe);
    let shared = ComArc::<IOwnerValueAbi>::new(SharedValue { drops: Rc::default() });
    let boxed = ComBox::<IOwnerValueAbi>::new(BoxedValue(11));
    assert_eq!(probe.share(SharedBorrow::from_arc(&shared)), ComResult::Ok(7));
    assert_eq!(probe.exclusive(BoxBorrow::from_box(&boxed)), ComResult::Ok(11));
    assert_eq!(boxed.value(), 11);
    let weak = shared.try_downgrade().unwrap();
    assert_eq!(probe.expired(WeakBorrow::from_weak(&weak)), ComResult::Ok(false));
    drop(shared);
    assert_eq!(probe.expired(WeakBorrow::from_weak(&weak)), ComResult::Ok(true));

    let iid = IOwnerValueAbi::INTERFACE_ID.iid;
    let methods = IOwnerBorrowProbeAbi::IDL_INTERFACE.methods;
    let [share, expired, exclusive] = methods else {
        panic!("three owner borrows")
    };
    assert_eq!(share.parameters[0].ty, MethodType::SharedOwnerBorrow(iid));
    assert_eq!(expired.parameters[0].ty, MethodType::WeakOwnerBorrow(iid));
    assert_eq!(exclusive.parameters[0].ty, MethodType::BoxedOwnerBorrow(iid));

    let raw = probe.as_raw();
    let mut out = neocogi_com_sdk::ValueResult::ok(0);
    // SAFETY: the native thunk checks shape before reading the owner slot. The
    // probe is live and the supplied result has writable storage.
    unsafe { ((*raw.vtable).share)(raw.object, neocogi_com_sdk::NcRawSharedBorrow { view: ComRaw::null() }, &mut out) };
    // SAFETY: the rejected input delivers a fully initialized error.
    assert_eq!(unsafe { out.take() }, Err(neocogi_com_sdk::NC_E_POINTER));
}
