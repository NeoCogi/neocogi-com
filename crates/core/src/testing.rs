//! Raw fixture adapters for testing ownership and exact ABI identity.
//!
//! These helpers require the same genuine backing and live metadata as the
//! native contracts they exercise. Production entry points accept their
//! declared owners or borrows directly.

use core::{marker::PhantomData, ptr::NonNull};
use crate::{
    ComArc, ComInterface, ComRaw, ComWeak, IUnknown, NC_E_POINTER, NcInterfaceId, NcRawSharedBorrow, NcRawSharedOwner, NcSharedBorrow, NcSharedWeakBorrow,
    NcSharedWeakRaw, NcStatus, lifetime::NcSharedLifetimeState, arc::NonNullComRaw, raw::validate_present_table,
};

/// Checks a proposed shared transfer before a fixture writes a typed result.
/// Rejection consumes the original credit of a complete transfer.
///
/// # Safety
/// A complete pair transfers one genuine strong credit. The table and its
/// identity metadata are readable even on rejection. The producer supplies
/// the backing, lifetime and signed permissions of an accepted view.
pub unsafe fn try_shared_from_raw<T: ComInterface + ?Sized>(owner: NcRawSharedOwner<T>) -> Result<ComArc<T>, NcStatus> {
    // SAFETY: the fixture supplies the same ownership obligations as production.
    unsafe { ComArc::try_from_raw(owner) }
}

/// Checks a raw weak transfer, including an expired token. Rejection consumes
/// a present token's weak credit through the original allocation.
///
/// # Safety
/// A present token transfers one weak credit on its original
/// [`NcSharedLifetimeState`]. Its immutable catalog and cleanup code must stay live
/// through release of that credit, including if the requested identity is missing
/// or stale. The original weak cleanup must be permitted on the calling thread.
/// For a match, the producer also supplies `T`'s signed permissions for use of
/// the resulting owner, including promotion, rollback, and final deallocation.
pub unsafe fn try_weak_from_raw<T: ComInterface + ?Sized>(owner: NcSharedWeakRaw) -> Result<ComWeak<T>, NcStatus> {
    let control = NonNull::new(owner.control).ok_or(NC_E_POINTER)?;
    if let Err(status) = unsafe { control.as_ref().try_cast(&T::INTERFACE_ID) } {
        unsafe { NcSharedLifetimeState::weak_release(control) };
        return Err(status);
    }
    Ok(unsafe { ComWeak::from_present_owned(control) })
}

/// Validates a two-word shared borrow without acquiring a strong credit.
///
/// # Safety
/// A complete record provides genuine shared backing and a readable table and
/// identity. The producer supplies the exact signed view on success and keeps
/// its backing and implementation live through all owners acquired from the borrow.
pub unsafe fn shared_borrow_from_raw<T: ComInterface + ?Sized>(borrow: NcRawSharedBorrow<T>) -> Result<NcSharedBorrow<T>, NcStatus> {
    let raw = NonNullComRaw::new(borrow.view).ok_or(NC_E_POINTER)?;
    unsafe { validate_present_table(raw.vtable.cast(), &T::INTERFACE_ID) }?;
    Ok(NcSharedBorrow { raw })
}

/// Validates a weak borrow without retaining or promoting it.
///
/// # Safety
/// A present pointer provides genuine shared weak backing through acquisition.
/// Its table array and implementation remain live through any acquired tokens or strong
/// owners. The exact interface supplies the required signed permissions.
pub unsafe fn weak_borrow_from_raw<T: ComInterface + ?Sized>(borrow: NcSharedWeakRaw) -> Result<NcSharedWeakBorrow<T>, NcStatus> {
    let control = NonNull::new(borrow.control).ok_or(NC_E_POINTER)?;
    unsafe { control.as_ref().try_cast(&T::INTERFACE_ID) }?;
    Ok(NcSharedWeakBorrow { control, marker: PhantomData })
}

/// Acquires one independent owner through an already established raw borrow.
///
/// # Safety
/// Both words are present and provide the exact signed T interface and live
/// shared backing through the operation. The resulting owner may retain the
/// selected table and implementation under that interface's signed permissions.
pub unsafe fn clone_shared_from_raw<T: ComInterface + ?Sized>(borrow: NcRawSharedBorrow<T>) -> ComArc<T> {
    let raw = unsafe { NonNullComRaw::from_present(borrow.view) };
    unsafe { NcSharedBorrow { raw }.retain() }
}

/// Selects an exact table without acquiring a reference.
///
/// # Safety
/// A complete record provides live shared backing and its immutable table array.
/// The request remains readable through selection.
pub unsafe fn select_shared(source: NcRawSharedBorrow<IUnknown>, expected: &NcInterfaceId) -> Result<ComRaw<IUnknown>, NcStatus> {
    let source = NonNullComRaw::new(source.view).ok_or(NC_E_POINTER)?;
    let header = unsafe { source.object.cast::<NcSharedLifetimeState>().as_ref() };
    let vtable = unsafe { header.try_cast(expected) }?;
    Ok(ComRaw {
        object: source.object.as_ptr(),
        vtable: vtable.as_ptr(),
    })
}

/// Selects the canonical `IUnknown` and acquires one weak credit from a strong borrow.
///
/// # Safety
/// A complete record provides genuine shared backing and keeps its immutable
/// tables and implementation live through acquisition and use of the weak token.
pub unsafe fn downgrade_shared(source: NcRawSharedBorrow<IUnknown>) -> Result<NcSharedWeakRaw, NcStatus> {
    let view = unsafe { select_shared(source, &IUnknown::INTERFACE_ID) }?;
    let control = view.object.cast::<NcSharedLifetimeState>();
    // SAFETY: The caller's strong borrow keeps the selected allocation live.
    unsafe { (*control).weak_retain() };
    Ok(NcSharedWeakRaw { control })
}

/// Promotes a weak borrow and transfers one strong credit with the requested table.
/// Terminal expiration returns absence before selection. A failed lookup rolls
/// back the strong credit through the original allocation.
/// The raw pair carries the runtime-requested interface. `IUnknown` here gives
/// the common table prefix. Adopting an `IUnknown` owner requires its exact view.
///
/// # Safety
/// A nonnull token provides genuine shared weak backing. Its immutable tables
/// and implementation remain live through acquisition and use of the result.
/// The caller may select the requested signed interface, whose identity and
/// digest remain readable during selection.
pub unsafe fn upgrade_weak(source: NcSharedWeakRaw, requested: &NcInterfaceId) -> Result<Option<NcRawSharedOwner<IUnknown>>, NcStatus> {
    let control = NonNull::new(source.control).ok_or(NC_E_POINTER)?;
    // SAFETY: The borrow source keeps the control live. Selection uses immutable metadata.
    let promoted = unsafe { NcSharedLifetimeState::upgrade(control, |header| header.try_cast(requested)) }?;
    Ok(promoted.map(|view| NcRawSharedOwner { view: view.as_raw() }))
}

/// Checks a complete pair against a runtime identity without dispatching.
///
/// # Safety
/// Present table metadata and the requested identity are readable.
pub unsafe fn validate_iunknown(raw: ComRaw<IUnknown>, expected: &NcInterfaceId) -> Result<(), NcStatus> {
    let pair = NonNullComRaw::new(raw).ok_or(NC_E_POINTER)?;
    unsafe { validate_present_table(pair.vtable, expected) }
}

/// Checks a complete pair against the exact static interface without dispatching.
///
/// # Safety
/// Present table metadata is readable under the current native ABI.
pub unsafe fn validate_interface<T: ComInterface + ?Sized>(raw: ComRaw<T>) -> Result<(), NcStatus> {
    unsafe { validate_iunknown(raw.cast(), &T::INTERFACE_ID) }
}

/// Retains one strong credit and reports the observed count, capped at `u32::MAX`.
/// An incomplete record contributes zero credits.
///
/// # Safety
/// A complete record provides live backing with a genuine shared header.
pub unsafe fn retain_shared<T: ComInterface + ?Sized>(borrow: NcRawSharedBorrow<T>) -> u32 {
    let Some(pair) = NonNullComRaw::new(borrow.view) else {
        return 0;
    };
    fixture_count(unsafe { pair.object.cast::<NcSharedLifetimeState>().as_ref().retain() })
}

/// Releases the original credit and reports the observed count, capped at `u32::MAX`.
/// An incomplete record transfers nothing.
///
/// # Safety
/// A complete record transfers one live strong credit on genuine shared
/// backing, even when its selected interface is rejected.
pub unsafe fn release_shared<T: ComInterface + ?Sized>(owner: NcRawSharedOwner<T>) -> u32 {
    let Some(pair) = NonNullComRaw::new(owner.view) else {
        return 0;
    };
    fixture_count(unsafe { NcSharedLifetimeState::release(pair.object.cast()) })
}

/// Narrows the saved atomic result to the fixture's reporting width.
fn fixture_count(count: usize) -> u32 {
    count.min(u32::MAX as usize) as u32
}
