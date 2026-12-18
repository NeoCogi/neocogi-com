//! Synchronous delivery of a tagged interface borrow to a Rust callback.

use core::{ffi::c_void, marker::PhantomData, ptr};

use crate::NcStatus;

/// C callback for delivering an initialized enum during a scoped call.
#[doc(hidden)]
pub type NcScopedCallback<W> = unsafe extern "C" fn(context: *mut c_void, value: W);

/// Affine permission to complete one generated implementation invocation. Invariance
/// prevents substituting a completion obtained from a nested invocation.
#[doc(hidden)]
pub struct __NcScopedCall<'id>(PhantomData<fn(&'id ()) -> &'id ()>);

/// Only the continuation holding the matching call can create this receipt.
#[doc(hidden)]
pub struct __NcScopedCompletion<'id> {
    _call: __NcScopedCall<'id>,
    status: NcStatus,
}

impl<'id> __NcScopedCall<'id> {
    /// Records the status selected by this invocation's generated continuation.
    pub fn finish(self, status: NcStatus) -> __NcScopedCompletion<'id> {
        __NcScopedCompletion { _call: self, status }
    }
}

/// Gives a thunk one fresh completion permission. The thunk moves it into its
/// sole continuation. A normally returning implementation must return that
/// continuation's opaque result to produce a receipt of the required brand.
///
/// ```compile_fail
/// use neocogi_com::{__nc_scoped_implementation, NC_OK};
/// __nc_scoped_implementation(|_| NC_OK); // A success status cannot complete the call.
/// ```
///
/// ```compile_fail
/// use neocogi_com::{__nc_scoped_implementation, NC_OK};
/// __nc_scoped_implementation(|outer| {
///     __nc_scoped_implementation(|_inner| outer.finish(NC_OK));
///     panic!()
/// });
/// ```
#[doc(hidden)]
pub fn __nc_scoped_implementation(run: impl for<'id> FnOnce(__NcScopedCall<'id>) -> __NcScopedCompletion<'id>) -> NcStatus {
    run(__NcScopedCall(PhantomData)).status
}

/// A negative native status wins over any result. A successful status needs
/// one checked delivery before the callback result can leave this frame.
///
/// # Safety
///
/// The native call invokes the callback exactly once on success and zero
/// times on failure. It uses the calling thread, the original context and
/// an initialized active case with the declared access for the whole callback.
/// The callback uses the exact state type and may not unwind.
#[doc(hidden)]
pub unsafe fn __nc_run_scoped_callback<W, F, R>(
    mut state: __NcScopedCallbackState<F, R>,
    abi_callback: NcScopedCallback<W>,
    invoke: impl FnOnce(*mut c_void, NcScopedCallback<W>) -> NcStatus,
) -> Result<R, NcStatus> {
    let status = invoke(ptr::from_mut(&mut state).cast(), abi_callback);
    if status.is_err() {
        Err(status)
    } else {
        state.result.unwrap_or(Err(crate::NC_E_INVALID_ARG))
    }
}

/// Both Rust types stay in this caller's stack frame. Each valid delivery
/// consumes the closure and stores its result.
#[doc(hidden)]
pub struct __NcScopedCallbackState<F, R> {
    callback: Option<F>,
    result: Option<Result<R, NcStatus>>,
}

impl<F, R> __NcScopedCallbackState<F, R> {
    /// Starts one delivery frame for this closure.
    pub fn new(callback: F) -> Self {
        Self { callback: Some(callback), result: None }
    }

    /// Completes one delivery with the checked enum from the native call.
    ///
    /// # Safety
    /// This is the sole synchronous delivery for this context.
    pub unsafe fn deliver<L>(&mut self, borrow: Result<L, NcStatus>)
    where
        F: FnOnce(L) -> R,
    {
        self.result = Some(borrow.map(|borrow| {
            // SAFETY: only this invocation's sole ABI delivery can consume the closure.
            let callback = unsafe { self.callback.take().unwrap_unchecked() };
            callback(borrow)
        }));
    }
}

#[cfg(test)]
mod tests;
