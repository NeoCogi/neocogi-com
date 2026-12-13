//! Callback protocol tests with real common ABI backing.

use super::*;
use core::cell::Cell;
use crate::serialization::scope;
use crate::{IUnknown, IUnknownVTable, NC_E_BUSY, NC_OK};

/// One valid thread-local scoped table. The borrow source supplies a live stack object.
static SCOPED: IUnknownVTable = IUnknownVTable { interface_id: &IUnknown::INTERFACE_ID };

/// Shared callback view of the stack borrow source used by the protocol tests.
fn view(scoped_object: &scope::ScopedComObject<u8>) -> ComRaw<IUnknown> {
    ComRaw {
        object: ptr::from_ref(scoped_object).cast_mut().cast(),
        vtable: &SCOPED,
    }
}

/// Tests one native outcome and optional delivery without adopting an owner.
fn deliver(scoped_object: Option<&scope::ScopedComObject<u8>>, status: NcStatus, calls: &Cell<usize>) -> Result<Option<ComRaw<IUnknown>>, NcStatus> {
    assert!(status.is_ok());
    let raw = scoped_object.map(view);
    // SAFETY: The stand-in supplies a live exact borrow or the absent tag on
    // this thread. Every success calls back exactly once.
    unsafe {
        __nc_with_scoped_result::<IUnknown, _>(
            |borrow| {
                calls.set(calls.get() + 1);
                borrow.as_raw()
            },
            |context, abi_callback| {
                abi_callback(context, ValueOption::from_option(raw));
                status
            },
        )
    }
}

/// Some and None complete successfully, including a nonzero success status.
#[test]
fn present_and_absent_deliveries_are_distinct() {
    let scoped_object = scope::ScopedComObject::new(31u8);
    let calls = Cell::new(0);
    assert_eq!(deliver(Some(&scoped_object), NcStatus::from_code(1), &calls), Ok(Some(view(&scoped_object))));
    assert_eq!(deliver(None, NC_OK, &calls), Ok(None));
    assert_eq!(calls.get(), 1);
}

/// The exclusive callback borrows the exact present pair and supports absence.
#[test]
fn exclusive_callback_preserves_the_optional_pair() {
    let mut scoped_object = scope::ScopedComObject::new(31u8);
    let raw = ComRaw {
        object: ptr::from_mut(&mut scoped_object).cast(),
        vtable: &SCOPED,
    };
    // SAFETY: The exact stack borrow source grants exclusive access for the
    // synchronous callback; the returned words are only compared.
    let present = unsafe {
        __nc_with_scoped_mut_result::<IUnknown, _>(
            |mut borrow| borrow.as_com_mut().as_raw(),
            |context, abi_callback| {
                abi_callback(context, ValueOption::from_option(Some(raw)));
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
                abi_callback(context, ValueOption::from_option(None));
                NC_OK
            },
        )
    };
    assert_eq!(absent, Ok(None));
}

/// An invalid tag or malformed present pair reaches the caller as an error.
#[test]
fn invalid_delivered_borrow_never_calls_rust_closure() {
    let mut unknown = ValueOption::from_option(None);
    unknown.tag = 7;
    for (wire, error) in [
        (unknown, crate::NC_E_INVALID_TAG),
        (ValueOption::from_option(Some(ComRaw::null())), crate::NC_E_POINTER),
    ] {
        // SAFETY: the fixture calls once with a readable tagged C record.
        let result = unsafe {
            __nc_with_scoped_result::<IUnknown, ()>(
                |_| panic!("an invalid wire cannot deliver a borrow"),
                |context, callback| {
                    callback(context, wire);
                    NC_OK
                },
            )
        };
        assert_eq!(result, Err(error));
    }
}

/// Returning an application Result preserves it as caller-owned data.
#[test]
fn callback_result_is_independent_of_native_status() {
    let scoped_object = scope::ScopedComObject::new(31u8);
    // SAFETY: The callback uses a live exact scoped pair on the invoking thread.
    let result = unsafe {
        __nc_with_scoped_result::<IUnknown, _>(
            |_| Err::<(), _>(NC_E_BUSY),
            |context, abi_callback| {
                abi_callback(context, ValueOption::from_option(Some(view(&scoped_object))));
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

/// The caller keeps the unused closure until normal native return, including
/// success with absence and failure before delivery.
#[test]
fn unused_callback_drops_after_native_return() {
    for status in [NC_OK, NC_E_BUSY] {
        let in_call = Cell::new(false);
        let drops = Cell::new(0);
        let probe = DropProbe { in_call: &in_call, drops: &drops };
        // SAFETY: success delivers absence exactly once and failure has no delivery.
        let result = unsafe {
            __nc_with_scoped_result::<IUnknown, ()>(
                move |_| drop(probe),
                |context, abi_callback| {
                    in_call.set(true);
                    if status.is_ok() {
                        abi_callback(context, ValueOption::from_option(None));
                    }
                    assert_eq!(drops.get(), 0);
                    in_call.set(false);
                    status
                },
            )
        };
        assert_eq!(result, if status.is_ok() { Ok(None) } else { Err(status) });
        assert_eq!(drops.get(), 1);
    }
}

/// Nested calls have independent caller-owned output and opaque implementation
/// completions. User results survive until after both native calls return.
#[test]
fn nested_calls_keep_independent_results() {
    let scoped_object = scope::ScopedComObject::new(31u8);
    let in_call = Cell::new(false);
    let drops = Cell::new(0);
    // SAFETY: each success calls its own context with a shared borrow of the live borrow source.
    let result = unsafe {
        __nc_with_scoped_result::<IUnknown, _>(
            |_| {
                __nc_with_scoped_result::<IUnknown, _>(
                    |_| DropProbe { in_call: &in_call, drops: &drops },
                    |context, callback| {
                        __nc_scoped_implementation(|call| {
                            callback(context, ValueOption::from_option(Some(view(&scoped_object))));
                            call.finish(NC_OK)
                        })
                    },
                )
            },
            |context, callback| {
                __nc_scoped_implementation(|call| {
                    in_call.set(true);
                    callback(context, ValueOption::from_option(Some(view(&scoped_object))));
                    assert_eq!(drops.get(), 0);
                    in_call.set(false);
                    call.finish(NC_OK)
                })
            },
        )
    };
    assert!(matches!(result, Ok(Some(Ok(Some(_))))));
    drop(result);
    assert_eq!(drops.get(), 1);
}

/// Rust code wrapping the non-unwinding native call can itself unwind.
/// Either its unused closure or its produced result must still drop once.
#[test]
fn local_invoker_unwind_drops_the_live_value() {
    let scoped_object = scope::ScopedComObject::new(31u8);
    for delivered in [false, true] {
        let drops = Cell::new(0);
        let in_call = Cell::new(false);
        let probe = DropProbe { in_call: &in_call, drops: &drops };
        let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            // SAFETY: the optional native delivery uses the original context and
            // live borrow source at most once. Only the outer Rust invoker unwinds.
            let _ = unsafe {
                __nc_with_scoped_result::<IUnknown, _>(
                    move |_| probe,
                    |context, callback| {
                        if delivered {
                            callback(context, ValueOption::from_option(Some(view(&scoped_object))));
                        }
                        panic!("local Rust invoker unwinds");
                    },
                )
            };
        }));
        assert!(unwound.is_err());
        assert_eq!(drops.get(), 1);
    }
}

/// User code runs inside the non-unwinding C callback, including on a Rust-to-Rust call.
#[test]
#[cfg_attr(miri, ignore)]
fn panicking_callback_stops_at_the_c_boundary() {
    const CHILD: &str = "NC_SCOPED_CALLBACK_PANIC_CHILD";
    if std::env::var_os(CHILD).is_some() {
        let _ = std::panic::catch_unwind(|| {
            let scoped_object = scope::ScopedComObject::new(31u8);
            // SAFETY: The native invocation synchronously delivers its single live borrow.
            unsafe {
                __nc_with_scoped_result::<IUnknown, ()>(
                    |_| panic!("scoped callback entered"),
                    |context, callback| {
                        callback(context, ValueOption::from_option(Some(view(&scoped_object))));
                        NC_OK
                    },
                )
            }
        });
        std::process::exit(97);
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "scoped_result::tests::panicking_callback_stops_at_the_c_boundary", "--nocapture"])
        .env(CHILD, "1")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert_ne!(output.status.code(), Some(97));
    assert!(std::string::String::from_utf8_lossy(&output.stderr).contains("scoped callback entered"));
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        assert_eq!(output.status.signal(), Some(6));
    }
}
