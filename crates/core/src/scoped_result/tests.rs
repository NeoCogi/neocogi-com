//! Callback protocol tests with real common ABI backing.

use super::*;
use crate::serialization::scope;
use crate::{IUnknown, IUnknownVTable, NC_E_BUSY, NC_OK};

/// One valid thread-local scoped table. The lender supplies a live stack object.
static SCOPED: IUnknownVTable = IUnknownVTable { interface_id: &IUnknown::INTERFACE_ID };

/// Shared callback view of the stack lender used by the protocol tests.
fn view(lender: &scope::ScopedComProvider<u8>) -> ComRaw<IUnknown> {
    ComRaw {
        object: ptr::from_ref(lender).cast_mut().cast(),
        vtable: &SCOPED,
    }
}

/// Tests one native outcome and optional delivery without adopting an owner.
fn deliver(lender: Option<&scope::ScopedComProvider<u8>>, status: NcStatus, calls: &Cell<usize>) -> Result<Option<ComRaw<IUnknown>>, NcStatus> {
    let raw = lender.map_or_else(ComRaw::null, view);
    // SAFETY: The stand-in supplies a live exact borrow or the absent pair on
    // this thread. Tests exercise status/cardinality independently of the pair.
    unsafe {
        __nc_with_scoped_result::<IUnknown, _>(
            |borrow| {
                calls.set(calls.get() + 1);
                borrow.as_raw()
            },
            |context, abi_callback| {
                abi_callback(context, raw);
                status
            },
        )
    }
}

/// Some and None complete successfully, including a nonzero success status.
#[test]
fn present_and_absent_deliveries_are_distinct() {
    let lender = scope::ScopedComProvider::new(31u8);
    let calls = Cell::new(0);
    assert_eq!(deliver(Some(&lender), NcStatus::from_code(1), &calls), Ok(Some(view(&lender))));
    assert_eq!(deliver(None, NC_OK, &calls), Ok(None));
    assert_eq!(calls.get(), 1);
}

/// The exclusive callback borrows the exact present pair and supports absence.
#[test]
fn exclusive_callback_preserves_the_optional_pair() {
    let mut lender = scope::ScopedComProvider::new(31u8);
    let raw = ComRaw {
        object: ptr::from_mut(&mut lender).cast(),
        vtable: &SCOPED,
    };
    // SAFETY: The exact stack lender grants exclusive access for the
    // synchronous callback; the returned words are only compared.
    let present = unsafe {
        __nc_with_scoped_mut_result::<IUnknown, _>(
            |mut borrow| borrow.as_com_mut().as_raw(),
            |context, abi_callback| {
                abi_callback(context, raw);
                NC_OK
            },
        )
    };
    assert_eq!(present, Ok(Some(raw)));
    // SAFETY: The stand-in delivers canonical absence on the invoking thread.
    let absent = unsafe {
        __nc_with_scoped_mut_result::<IUnknown, ()>(
            |_| panic!("unexpected callback entry"),
            |context, abi_callback| {
                abi_callback(context, ComRaw::null());
                NC_OK
            },
        )
    };
    assert_eq!(absent, Ok(None));
}

/// Valid pre-delivery rejection differs from missing or late native failure.
#[test]
fn status_and_delivery_must_indicate_one_completion() {
    for (status, expected) in [(NC_E_BUSY, NC_E_BUSY), (NC_E_INVALID_ARG, NC_E_INVALID_ARG), (NC_OK, NC_E_INVALID_ARG)] {
        // SAFETY: The native stand-in returns before calling the ABI callback.
        let result = unsafe { __nc_with_scoped_result::<IUnknown, ()>(|_| panic!("unexpected callback entry"), |_, _| status) };
        assert_eq!(result, Err(expected));
    }
    let lender = scope::ScopedComProvider::new(31u8);
    let calls = Cell::new(0);
    // A callback followed by native failure also reports this same public code.
    assert_eq!(deliver(None, NC_E_INVALID_ARG, &calls), Err(NC_E_INVALID_ARG));
    assert_eq!(calls.get(), 0);
    assert_eq!(deliver(Some(&lender), NC_E_BUSY, &calls), Err(NC_E_INVALID_ARG));
    assert_eq!(calls.get(), 1);
}

/// Returning an application Result preserves it as caller-owned data.
#[test]
fn callback_result_is_independent_of_native_status() {
    let lender = scope::ScopedComProvider::new(31u8);
    // SAFETY: The callback uses a live exact scoped pair on the invoking thread.
    let result = unsafe {
        __nc_with_scoped_result::<IUnknown, _>(
            |_| Err::<(), _>(NC_E_BUSY),
            |context, abi_callback| {
                abi_callback(context, view(&lender));
                NC_OK
            },
        )
    };
    assert_eq!(result, Ok(Some(Err(NC_E_BUSY))));
}

/// Counts destruction while checking native code has released its borrowed state.
struct DropProbe<'a> {
    /// Whether the native entry still owns an active invocation.
    in_call: &'a Cell<bool>,
    /// Number of destructors completed.
    drops: &'a Cell<usize>,
}

impl Drop for DropProbe<'_> {
    fn drop(&mut self) {
        assert!(!self.in_call.get());
        self.drops.set(self.drops.get() + 1);
    }
}

/// Later callback attempts preserve the first result without decoding a pair.
#[test]
fn duplicate_deliveries_skip_pair_decoding() {
    let state = CallbackState::new(|value| value);
    state.deliver(|| Some(17u8));
    for _ in 0..2 {
        state.deliver(|| -> Option<u8> { panic!("duplicate delivery must skip decoding") });
    }
    assert!(matches!(state.delivery.into_inner(), Delivery::Duplicate(None)));
    assert_eq!(state.result.into_inner(), Some(17));
}

/// Duplicate delivery under reentry must preserve R through native return.
#[test]
fn a_reentrant_duplicate_is_terminal_and_drops_the_result_after_return() {
    let lender = scope::ScopedComProvider::new(31u8);
    let reentry = Cell::new(None::<(*mut c_void, NcScopedResultCallback<IUnknown>)>);
    let in_call = Cell::new(false);
    let drops = Cell::new(0);
    let calls = Cell::new(0);
    // SAFETY: Both deliveries are on this thread with the exact live borrow and
    // freshly installed context. Duplicate delivery is the tested protocol error.
    let result = unsafe {
        __nc_with_scoped_result::<IUnknown, _>(
            |_| {
                calls.set(calls.get() + 1);
                let (context, abi_callback) = reentry.get().unwrap();
                abi_callback(context, view(&lender));
                DropProbe { in_call: &in_call, drops: &drops }
            },
            |context, abi_callback| {
                in_call.set(true);
                reentry.set(Some((context, abi_callback)));
                abi_callback(context, view(&lender));
                abi_callback(context, view(&lender));
                reentry.set(None);
                assert_eq!(drops.get(), 0);
                in_call.set(false);
                NC_OK
            },
        )
    };
    assert!(matches!(result, Err(NC_E_INVALID_ARG)));
    assert_eq!(calls.get(), 1);
    assert_eq!(drops.get(), 1);
}

/// An absent first delivery consumes the slot without consuming the Rust callback.
#[test]
fn a_duplicate_after_absence_drops_the_unused_callback_after_return() {
    let lender = scope::ScopedComProvider::new(31u8);
    let in_call = Cell::new(false);
    let drops = Cell::new(0);
    let probe = DropProbe { in_call: &in_call, drops: &drops };
    // SAFETY: Both deliveries use the same live context and synchronous thread.
    let result = unsafe {
        __nc_with_scoped_result::<IUnknown, _>(
            move |_| drop(probe),
            |context, abi_callback| {
                in_call.set(true);
                abi_callback(context, ComRaw::null());
                abi_callback(context, view(&lender));
                assert_eq!(drops.get(), 0);
                in_call.set(false);
                NC_OK
            },
        )
    };
    assert_eq!(result, Err(NC_E_INVALID_ARG));
    assert_eq!(drops.get(), 1);
}
