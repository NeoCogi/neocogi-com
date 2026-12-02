//! One checked Rust visitor for a synchronous optional interface loan.

use core::{cell::Cell, ffi::c_void, ptr};

use crate::{ComInterface, ComMut, ComRaw, ComRef, NC_E_INVALID_ARG, NcStatus};

/// C continuation for delivery of a call-scoped interface loan.
///
/// The provider passes the caller's context unchanged and invokes the callback
/// on the calling thread before returning. Two null words denote absence.
/// A present pair supplies the exact declared interface and remains live under
/// its declared access and threading capability for the complete callback.
/// Workers using permitted loans must finish before the callback returns.
/// The callback must not unwind.
#[doc(hidden)]
pub type NcScopedResultCallback<I> = unsafe extern "C" fn(context: *mut c_void, loan: ComRaw<I>);

/// Invokes a scoped getter and returns the Rust visitor's output if it saw a loan.
///
/// The visitor runs once for a valid present pair. The native status and the
/// visitor's return value remain independent. The loan cannot escape the visitor.
///
/// ```compile_fail
/// use neocogi_com::{ComRef, IUnknown, NC_OK, NcStatus, __nc_with_scoped_result};
///
/// fn escape() -> Result<Option<ComRef<'static, IUnknown>>, NcStatus> {
///     unsafe { __nc_with_scoped_result::<IUnknown, _>(|loan| loan, |_, _| NC_OK) }
/// }
/// ```
///
/// # Safety
///
/// `invoke` may use the callback and context only synchronously on this thread.
/// It must pass the context unchanged and preserve it through every invocation.
/// An absent pair has two null words. A present pair has two non-null words and
/// identifies a live exact interface with the declared slot mode of `I`,
/// supported by its lender for the callback's entire execution.
/// An inherited operation uses the base interface's signed permissions. The
/// callback, context and loans must not be used after their respective scopes.
#[doc(hidden)]
pub unsafe fn __nc_with_scoped_result<I, R>(
    visit: impl for<'loan> FnOnce(ComRef<'loan, I>) -> R,
    invoke: impl FnOnce(*mut c_void, NcScopedResultCallback<I>) -> NcStatus,
) -> Result<Option<R>, NcStatus>
where
    I: ComInterface,
{
    let state = VisitorState::new(visit);
    let callback = state.shared_callback::<I>();
    run_visitor(state, callback, invoke)
}

/// Invokes an exclusive scoped visitor whose callable result remains valid
/// only until that visitor returns.
///
/// # Safety
///
/// `invoke` follows the same synchronous context and pair obligations as
/// [`__nc_with_scoped_result`]. A present pair must additionally carry an
/// exclusive target reborrow for the complete visit.
#[doc(hidden)]
pub unsafe fn __nc_with_scoped_mut_result<I, R>(
    visit: impl for<'loan> FnOnce(ComMut<'loan, I>) -> R,
    invoke: impl FnOnce(*mut c_void, NcScopedResultCallback<I>) -> NcStatus,
) -> Result<Option<R>, NcStatus>
where
    I: ComInterface,
{
    let state = VisitorState::new(visit);
    let callback = state.mutable_callback::<I>();
    run_visitor(state, callback, invoke)
}

/// The caller owns the callback context until native return, including any
/// rejected result or unused user visitor that still needs to be dropped.
/// `completeVisitor` in `proof/ComProof/Wire.lean` describes the status and
/// cardinality check. The Rust state also carries the actual visitor result.
fn run_visitor<I: ComInterface, F, R>(
    state: VisitorState<F, R>,
    callback: NcScopedResultCallback<I>,
    invoke: impl FnOnce(*mut c_void, NcScopedResultCallback<I>) -> NcStatus,
) -> Result<Option<R>, NcStatus> {
    let status = invoke(ptr::from_ref(&state).cast_mut().cast(), callback);
    match (state.delivery.into_inner(), status.is_ok()) {
        (Delivery::Unvisited(_), false) => Err(status),
        (Delivery::Once(_), true) => Ok(state.result.into_inner()),
        (Delivery::Duplicate(_), _) | (Delivery::Once(_), false) | (Delivery::Unvisited(_), true) => Err(NC_E_INVALID_ARG),
    }
}

/// Delivery is marked before invoking the visitor. Duplicate delivery is terminal.
enum Delivery<F> {
    /// Native code has yet to call the continuation. This owns the visitor.
    Unvisited(F),
    /// The first delivery is in progress or has completed. An absent delivery
    /// keeps its unused visitor here until native return.
    Once(Option<F>),
    /// Additional delivery attempts retain the unused visitor, if any.
    Duplicate(Option<F>),
}

/// Stack-owned visitor and first-delivery result, isolated to the calling thread.
struct VisitorState<F, R> {
    /// Sticky cardinality across decoding, visitor execution and reentry.
    delivery: Cell<Delivery<F>>,
    /// Visitor result for a present first delivery.
    result: Cell<Option<R>>,
}

impl<F, R> VisitorState<F, R> {
    /// Starts a delivery while retaining the visitor until native code supplies a loan.
    fn new(visit: F) -> Self {
        Self {
            delivery: Cell::new(Delivery::Unvisited(visit)),
            result: Cell::new(None),
        }
    }

    /// Selects the shared callback for this context's exact Rust visitor type.
    fn shared_callback<I: ComInterface>(&self) -> NcScopedResultCallback<I>
    where
        F: for<'loan> FnOnce(ComRef<'loan, I>) -> R,
    {
        Self::receive::<I>
    }

    /// Selects the mutable callback for the matching Rust visitor type.
    fn mutable_callback<I: ComInterface>(&self) -> NcScopedResultCallback<I>
    where
        F: for<'loan> FnOnce(ComMut<'loan, I>) -> R,
    {
        Self::receive_mut::<I>
    }

    /// Lends the first present pair for the duration of the shared visitor.
    ///
    /// # Safety
    ///
    /// The context is the shared-derived pointer to this invocation's live state.
    /// The raw pair and calling thread satisfy the enclosing invocation contract.
    unsafe extern "C" fn receive<I>(context: *mut c_void, raw: ComRaw<I>)
    where
        I: ComInterface,
        F: for<'loan> FnOnce(ComRef<'loan, I>) -> R,
    {
        // SAFETY: The invocation supplies this exact state for one synchronous call.
        let state = unsafe { &*context.cast::<Self>() };
        // SAFETY: The native call supplies the live declared lender.
        state.deliver(|| unsafe { ComRef::<'_, I>::from_optional_raw(raw) });
    }

    /// Exclusive entry borrows the pair mutably while sharing the same
    /// one-delivery state machine and lifetime-independent visitor result.
    ///
    /// # Safety
    /// The context, pair, and thread satisfy the enclosing exclusive invocation contract.
    unsafe extern "C" fn receive_mut<I>(context: *mut c_void, raw: ComRaw<I>)
    where
        I: ComInterface,
        F: for<'loan> FnOnce(ComMut<'loan, I>) -> R,
    {
        // SAFETY: The synchronous caller supplied this exact context.
        let state = unsafe { &*context.cast::<Self>() };
        // SAFETY: The native call supplies a live exclusive target loan.
        state.deliver(|| unsafe { ComMut::<'_, I>::from_optional_raw(raw) });
    }

    /// Mark the callback before invoking foreign code. A reentrant duplicate
    /// changes only cardinality and never consumes the visitor or its output.
    /// Only the first delivery decodes the optional pair. Decoding examines
    /// the raw words and cannot reenter. The user visitor may reenter.
    fn deliver<L>(&self, decode: impl FnOnce() -> Option<L>)
    where
        F: FnOnce(L) -> R,
    {
        match self.delivery.replace(Delivery::Once(None)) {
            Delivery::Unvisited(visit) => match decode() {
                Some(loan) => self.result.set(Some(visit(loan))),
                None => self.delivery.set(Delivery::Once(Some(visit))),
            },
            Delivery::Once(unused) | Delivery::Duplicate(unused) => {
                self.delivery.set(Delivery::Duplicate(unused));
            }
        }
    }
}

#[cfg(test)]
mod tests;
