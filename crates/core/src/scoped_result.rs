//! One checked Rust callback for a synchronous optional interface borrow.

use core::{cell::Cell, ffi::c_void, ptr};

use crate::{ComInterface, ComMut, ComRaw, ComRef, NC_E_INVALID_ARG, NcStatus};

/// C callback for delivering a scoped interface borrow.
///
/// The provider passes the caller's context unchanged and invokes the callback
/// on the calling thread before returning. Two null words denote absence.
/// A present pair supplies the exact declared interface and remains live under
/// its declared access and threading capability until the callback returns.
/// Any workers using the borrow must also finish before the callback returns.
/// The callback must not unwind.
#[doc(hidden)]
pub type NcScopedResultCallback<I> = unsafe extern "C" fn(context: *mut c_void, borrow: ComRaw<I>);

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
/// It must pass the context unchanged and preserve it through every invocation.
/// An absent pair has two null words. A present pair has two non-null words and
/// identifies a live exact interface with the declared slot mode of `I`,
/// supported by its lender for the callback's entire execution.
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

/// The caller owns the callback context until native return, including any
/// rejected result or unused Rust callback that still needs to be dropped.
/// `completeCallback` in `proof/ComProof/Wire.lean` describes the status and
/// cardinality check. The Rust state also carries the actual callback result.
fn run_callback<I: ComInterface, F, R>(
    state: CallbackState<F, R>,
    abi_callback: NcScopedResultCallback<I>,
    invoke: impl FnOnce(*mut c_void, NcScopedResultCallback<I>) -> NcStatus,
) -> Result<Option<R>, NcStatus> {
    let status = invoke(ptr::from_ref(&state).cast_mut().cast(), abi_callback);
    match (state.delivery.into_inner(), status.is_ok()) {
        (Delivery::NotCalled(_), false) => Err(status),
        (Delivery::Once(_), true) => Ok(state.result.into_inner()),
        (Delivery::Duplicate(_), _) | (Delivery::Once(_), false) | (Delivery::NotCalled(_), true) => Err(NC_E_INVALID_ARG),
    }
}

/// Delivery is marked before invoking the callback. Duplicate delivery is terminal.
enum Delivery<F> {
    /// Native code has yet to call the ABI callback. This owns the Rust callback.
    NotCalled(F),
    /// The first delivery is in progress or has completed. An absent delivery
    /// keeps its unused callback here until native return.
    Once(Option<F>),
    /// Additional delivery attempts retain the unused callback, if any.
    Duplicate(Option<F>),
}

/// Stack-owned callback and first-delivery result, isolated to the calling thread.
struct CallbackState<F, R> {
    /// Sticky cardinality across decoding, callback execution and reentry.
    delivery: Cell<Delivery<F>>,
    /// Callback result for a present first delivery.
    result: Cell<Option<R>>,
}

impl<F, R> CallbackState<F, R> {
    /// Stores the Rust callback and records that delivery has yet to occur.
    fn new(callback: F) -> Self {
        Self {
            delivery: Cell::new(Delivery::NotCalled(callback)),
            result: Cell::new(None),
        }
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

    /// Lends the first present pair for the duration of the shared callback.
    ///
    /// # Safety
    ///
    /// The context is the shared-derived pointer to this invocation's live state.
    /// The raw pair and calling thread satisfy the enclosing invocation contract.
    unsafe extern "C" fn receive<I>(context: *mut c_void, raw: ComRaw<I>)
    where
        I: ComInterface,
        F: for<'borrow> FnOnce(ComRef<'borrow, I>) -> R,
    {
        // SAFETY: The invocation supplies this exact state for one synchronous call.
        let state = unsafe { &*context.cast::<Self>() };
        // SAFETY: The native call supplies the live declared lender.
        state.deliver(|| unsafe { ComRef::<'_, I>::from_optional_raw(raw) });
    }

    /// Passes the first present pair as an exclusive reference to the Rust callback.
    ///
    /// # Safety
    /// The context, pair, and thread satisfy the enclosing exclusive invocation contract.
    unsafe extern "C" fn receive_mut<I>(context: *mut c_void, raw: ComRaw<I>)
    where
        I: ComInterface,
        F: for<'borrow> FnOnce(ComMut<'borrow, I>) -> R,
    {
        // SAFETY: The synchronous caller supplied this exact context.
        let state = unsafe { &*context.cast::<Self>() };
        // SAFETY: The native call supplies a live exclusive target borrow.
        state.deliver(|| unsafe { ComMut::<'_, I>::from_optional_raw(raw) });
    }

    /// Record delivery before invoking the Rust callback. A reentrant duplicate
    /// changes only cardinality and never consumes the callback or its output.
    /// Only the first delivery decodes the optional pair. Decoding examines
    /// the raw words and cannot reenter. The user callback may reenter.
    fn deliver<L>(&self, decode: impl FnOnce() -> Option<L>)
    where
        F: FnOnce(L) -> R,
    {
        match self.delivery.replace(Delivery::Once(None)) {
            Delivery::NotCalled(callback) => match decode() {
                Some(borrow) => self.result.set(Some(callback(borrow))),
                None => self.delivery.set(Delivery::Once(Some(callback))),
            },
            Delivery::Once(unused) | Delivery::Duplicate(unused) => {
                self.delivery.set(Delivery::Duplicate(unused));
            }
        }
    }
}

#[cfg(test)]
mod tests;
