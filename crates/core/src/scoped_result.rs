//! One Rust callback for a synchronous optional interface borrow.

use core::{ffi::c_void, marker::PhantomData, ptr};

use crate::{ComInterface, ComMut, ComRaw, ComRef, NcStatus, ValueOption};

/// C callback for delivering a scoped interface borrow.
///
/// The implementation passes the caller's context unchanged and invokes the callback
/// on the calling thread before returning. The tag selects absence or a borrow.
/// A present pair supplies the exact declared interface and remains live under
/// its declared access and threading capability until the callback returns.
/// Any workers using the borrow must also finish before the callback returns.
/// The callback must not unwind.
#[doc(hidden)]
pub type NcScopedResultCallback<I> = unsafe extern "C" fn(context: *mut c_void, borrow: ValueOption<ComRaw<I>>);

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

/// Invokes a scoped getter and returns the Rust callback's output for a present pair.
///
/// The callback runs once for a valid present pair. The native status and the
/// callback's return value remain independent. The borrow cannot escape the callback.
///
/// ```compile_fail
/// use neocogi_com::{ComRef, IUnknown, NC_OK, NcStatus, __nc_with_scoped_result};
///
/// fn escape() -> Result<Option<ComRef<'static, IUnknown>>, NcStatus> {
///     unsafe { __nc_with_scoped_result::<IUnknown, _>(|borrow| borrow, |_, _| NC_OK) }
/// }
/// ```
///
/// # Safety
///
/// `invoke` may use the ABI callback and context only synchronously on this thread.
/// It must pass the context unchanged and call the ABI callback exactly once
/// on a successful return (including absence), or zero times on error.
/// Native calls and their callbacks must not unwind across the C boundary.
/// When the tag selects a payload, its pair storage is initialized. A pair with
/// both words present has readable interface metadata. On an exact match, its
/// borrow source supplies the declared access and threading permissions of
/// `I` for the callback's entire execution.
/// An inherited operation uses the base interface's signed permissions. The
/// ABI callback, context and borrows must not be used after their respective scopes.
#[doc(hidden)]
pub unsafe fn __nc_with_scoped_result<I, R>(
    callback: impl for<'borrow> FnOnce(ComRef<'borrow, I>) -> R,
    invoke: impl FnOnce(*mut c_void, NcScopedResultCallback<I>) -> NcStatus,
) -> Result<Option<R>, NcStatus>
where
    I: ComInterface,
{
    let state = CallbackState::new(callback);
    let abi_callback = state.shared_callback::<I>();
    run_callback(state, abi_callback, invoke)
}

/// Invokes a scoped getter that supplies an exclusive borrow to the Rust callback.
///
/// # Safety
///
/// `invoke` follows the same synchronous context and pair obligations as
/// [`__nc_with_scoped_result`]. A present pair must additionally carry an
/// exclusive target reborrow until the callback returns.
#[doc(hidden)]
pub unsafe fn __nc_with_scoped_mut_result<I, R>(
    callback: impl for<'borrow> FnOnce(ComMut<'borrow, I>) -> R,
    invoke: impl FnOnce(*mut c_void, NcScopedResultCallback<I>) -> NcStatus,
) -> Result<Option<R>, NcStatus>
where
    I: ComInterface,
{
    let state = CallbackState::new(callback);
    let abi_callback = state.mutable_callback::<I>();
    run_callback(state, abi_callback, invoke)
}

/// The native status controls publication. The two owned options also handle
/// a local Rust invoker unwinding before or after a native call. Neither
/// missing-delivery nor duplicate-delivery checks run on normal return.
fn run_callback<I: ComInterface, F, R>(
    mut state: CallbackState<F, R>,
    abi_callback: NcScopedResultCallback<I>,
    invoke: impl FnOnce(*mut c_void, NcScopedResultCallback<I>) -> NcStatus,
) -> Result<Option<R>, NcStatus> {
    let status = invoke(ptr::from_mut(&mut state).cast(), abi_callback);
    if status.is_err() { Err(status) } else { state.result }
}

/// Both Rust types stay in this caller's stack frame. Absence leaves the unused
/// closure here until native return. Present delivery moves it out and stores R.
struct CallbackState<F, R> {
    callback: Option<F>,
    result: Result<Option<R>, NcStatus>,
}

impl<F, R> CallbackState<F, R> {
    fn new(callback: F) -> Self {
        Self { callback: Some(callback), result: Ok(None) }
    }

    /// Selects the ABI entry point for a shared borrow and this Rust callback type.
    fn shared_callback<I: ComInterface>(&self) -> NcScopedResultCallback<I>
    where
        F: for<'borrow> FnOnce(ComRef<'borrow, I>) -> R,
    {
        Self::receive::<I>
    }

    /// Selects the ABI entry point for an exclusive borrow and this Rust callback type.
    fn mutable_callback<I: ComInterface>(&self) -> NcScopedResultCallback<I>
    where
        F: for<'borrow> FnOnce(ComMut<'borrow, I>) -> R,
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
        F: for<'borrow> FnOnce(ComRef<'borrow, I>) -> R,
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
        F: for<'borrow> FnOnce(ComMut<'borrow, I>) -> R,
    {
        // SAFETY: The synchronous caller supplied this exact context.
        let state = unsafe { &mut *context.cast::<Self>() };
        // SAFETY: The native call supplies a live exclusive target borrow.
        unsafe { state.deliver(ComMut::<'_, I>::try_from_tagged(raw)) };
    }

    /// # Safety
    /// This is the sole synchronous delivery for this context.
    unsafe fn deliver<L>(&mut self, borrow: Result<Option<L>, NcStatus>)
    where
        F: FnOnce(L) -> R,
    {
        self.result = borrow.map(|borrow| borrow.map(|borrow| {
            // SAFETY: only this invocation's sole ABI delivery can consume the closure.
            let callback = unsafe { self.callback.take().unwrap_unchecked() };
            callback(borrow)
        }));
    }
}

#[cfg(test)]
mod tests;
