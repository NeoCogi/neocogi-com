//! Callback protocol tests with real common ABI backing.

use super::*;
use core::cell::Cell;
use crate::serialization::scope;
use crate::{ComInterface, ComMut, ComRaw, ComRef, IUnknown, IUnknownVTable, NC_E_BUSY, NC_OK, ValueOption};

/// C callback for delivering a scoped interface borrow.
///
/// The implementation passes the caller's context unchanged and invokes the callback
/// on the calling thread before returning. The tag selects absence or a borrow.
/// A present pair supplies the exact declared interface and remains live under
/// its declared access and threading capability until the callback returns.
/// Any workers using the borrow must also finish before the callback returns.
/// The callback must not unwind.
#[doc(hidden)]
pub type NcScopedResultCallback<I> = NcScopedCallback<ValueOption<ComRaw<I>>>;

unsafe fn __nc_with_scoped_result<I, R>(
    callback: impl for<'borrow> FnOnce(Option<ComRef<'borrow, I>>) -> R,
    invoke: impl FnOnce(*mut c_void, NcScopedResultCallback<I>) -> NcStatus,
) -> Result<R, NcStatus>
where
    I: ComInterface,
{
    let state = __NcScopedCallbackState::new(callback);
    let abi_callback = state.shared_callback::<I>();
    unsafe { __nc_run_scoped_callback(state, abi_callback, invoke) }
}

unsafe fn __nc_with_scoped_mut_result<I, R>(
    callback: impl for<'borrow> FnOnce(Option<ComMut<'borrow, I>>) -> R,
    invoke: impl FnOnce(*mut c_void, NcScopedResultCallback<I>) -> NcStatus,
) -> Result<R, NcStatus>
where
    I: ComInterface,
{
    let state = __NcScopedCallbackState::new(callback);
    let abi_callback = state.mutable_callback::<I>();
    unsafe { __nc_run_scoped_callback(state, abi_callback, invoke) }
}

impl<F, R> __NcScopedCallbackState<F, R> {
    /// Selects the ABI entry point for a shared borrow and this Rust callback type.
    fn shared_callback<I: ComInterface>(&self) -> NcScopedResultCallback<I>
    where
        F: for<'borrow> FnOnce(Option<ComRef<'borrow, I>>) -> R,
    {
        Self::receive::<I>
    }

    /// Selects the ABI entry point for an exclusive borrow and this Rust callback type.
    fn mutable_callback<I: ComInterface>(&self) -> NcScopedResultCallback<I>
    where
        F: for<'borrow> FnOnce(Option<ComMut<'borrow, I>>) -> R,
    {
        Self::receive_mut::<I>
    }

    /// Provides a present pair for the duration of the shared callback.
    ///
    /// # Safety
    ///
    /// The context is the unique pointer to this invocation's live state.
    /// The raw pair and calling thread satisfy the enclosing invocation contract.
    unsafe extern "C" fn receive<I>(context: *mut c_void, raw: ValueOption<ComRaw<I>>)
    where
        I: ComInterface,
        F: for<'borrow> FnOnce(Option<ComRef<'borrow, I>>) -> R,
    {
        // SAFETY: The invocation supplies this exact state for one synchronous call.
        let state = unsafe { &mut *context.cast::<Self>() };
        // SAFETY: The native call supplies the live declared borrow source.
        unsafe { state.deliver(ComRef::<'_, I>::try_from_tagged(raw)) };
    }

    /// Passes a present pair as an exclusive reference to the Rust callback.
    ///
    /// # Safety
    /// The context, pair, and thread satisfy the enclosing exclusive invocation contract.
    unsafe extern "C" fn receive_mut<I>(context: *mut c_void, raw: ValueOption<ComRaw<I>>)
    where
        I: ComInterface,
        F: for<'borrow> FnOnce(Option<ComMut<'borrow, I>>) -> R,
    {
        // SAFETY: The synchronous caller supplied this exact context.
        let state = unsafe { &mut *context.cast::<Self>() };
        // SAFETY: The native call supplies a live exclusive target borrow.
        unsafe { state.deliver(ComMut::<'_, I>::try_from_tagged(raw)) };
    }

}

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
                borrow.map(|borrow| borrow.as_raw())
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
    assert_eq!(calls.get(), 2);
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
            |borrow| borrow.map(|mut borrow| borrow.as_com_mut().as_raw()),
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
            |borrow| assert!(borrow.is_none()),
            |context, abi_callback| {
                abi_callback(context, ValueOption::from_option(None));
                NC_OK
            },
        )
    };
    assert_eq!(absent, Ok(()));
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
    for raw in [None, Some(view(&scoped_object))] {
        // SAFETY: the invoking thread delivers one valid tagged borrow.
        let result = unsafe {
            __nc_with_scoped_result::<IUnknown, _>(
                |_| Err::<(), _>(NC_E_BUSY),
                |context, abi_callback| {
                    abi_callback(context, ValueOption::from_option(raw));
                    NC_OK
                },
            )
        };
        assert_eq!(result, Ok(Err(NC_E_BUSY)));
    }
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

/// A failed native call never enters the Rust closure. The closure remains
/// owned by the caller until the native call returns.
#[test]
fn unused_callback_drops_after_native_return() {
    let in_call = Cell::new(false);
    let drops = Cell::new(0);
    let probe = DropProbe { in_call: &in_call, drops: &drops };
    // SAFETY: the invocation returns failure without delivering an argument.
    let result = unsafe {
        __nc_with_scoped_result::<IUnknown, ()>(
            move |_| drop(probe),
            |_, _| {
                in_call.set(true);
                assert_eq!(drops.get(), 0);
                in_call.set(false);
                NC_E_BUSY
            },
        )
    };
    assert_eq!(result, Err(NC_E_BUSY));
    assert_eq!(drops.get(), 1);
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
    assert!(matches!(result, Ok(Ok(_))));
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
