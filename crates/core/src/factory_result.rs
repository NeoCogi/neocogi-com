//! Status-discriminated transfer of one required shared factory owner.

use core::mem::ManuallyDrop;
use crate::{ComInterface, ComArc, NcRawSharedOwner, IUnknown, NC_OK, NcInterfaceId, NcStatus, ptr::NonNullComRaw, raw};

/// Storage for the active arm selected by the enclosing status.
#[repr(C)]
union NcFactoryPayload {
    /// One owned factory, erased to its common identity prefix.
    owner: ManuallyDrop<NcRawSharedOwner<IUnknown>>,
    /// Inert bytes written for failure.
    inactive: [u8; core::mem::size_of::<NcRawSharedOwner<IUnknown>>()],
}

/// Native result of acquiring one required root factory.
///
/// Nonnegative status selects one shared owner record. Negative status
/// transfers no ownership and the consumer never reads its payload.
/// This carrier has no destructor. The receiver must consume the result and
/// account for the transferred reference on success.
#[repr(C)]
#[must_use = "a successful factory result transfers one owned reference"]
pub struct NcFactoryResult {
    /// Status code and payload discriminator.
    status: NcStatus,
    /// Storage for the selected arm. ABI padding is uninterpreted.
    payload: NcFactoryPayload,
}

impl NcFactoryResult {
    /// Adapts a typed factory result to the C return record.
    /// The signed root interface determines the shared owner's permissions.
    #[doc(hidden)]
    pub fn __nc_from_result<T: ComInterface>(result: Result<ComArc<T>, NcStatus>) -> Self {
        match result {
            Ok(owner) => {
                // SAFETY: Consuming the typed owner transfers its existing
                // shared reference and its exact selected table.
                unsafe { Self::__nc_from_validated_raw(owner.into_raw().cast()) }
            }
            Err(status) => Self::__nc_failure(status),
        }
    }

    /// Encodes a failure, normalizing any nonnegative Rust error status.
    #[doc(hidden)]
    pub const fn __nc_failure(status: NcStatus) -> Self {
        Self {
            status: status.normalize_error(),
            payload: NcFactoryPayload {
                inactive: [0; core::mem::size_of::<NcRawSharedOwner<IUnknown>>()],
            },
        }
    }

    /// Forwards the original, validated factory record with `NC_OK`.
    ///
    /// # Safety
    /// `owner` transfers one live shared reference, checked against the exact
    /// factory identity. It supplies readable matching lifecycle storage and
    /// honors the signed threading contract for the receiving caller. Its
    /// exact view is callable and its identity is in the allocation's catalog.
    #[doc(hidden)]
    pub unsafe fn __nc_from_validated_raw(owner: NcRawSharedOwner<IUnknown>) -> Self {
        Self {
            status: NC_OK,
            payload: NcFactoryPayload { owner: ManuallyDrop::new(owner) },
        }
    }

    /// Consumes a factory result, returning its exact accepted record.
    /// `Wire.completeFactory` in `proof/ComProof/Wire.lean` models arm
    /// selection, record validation and the rejected transfer's release.
    ///
    /// # Safety
    /// The producer initialized the selected arm. A complete record in the
    /// success arm transfers one live shared reference with a readable
    /// common prefix, readable identity when present, and matching lifecycle
    /// callbacks valid on this thread, even when identity validation rejects it.
    /// An accepted view is callable with the signed permissions, and its exact
    /// identity appears in the allocation's catalog. Any present expected or
    /// actual digest is readable and immutable.
    /// Incomplete records transfer no reference and need no readable pointees.
    #[doc(hidden)]
    pub unsafe fn __nc_complete(self, expected: NcInterfaceId) -> Result<NcRawSharedOwner<IUnknown>, NcStatus> {
        let pair = unsafe { self.complete_present(&expected) }?;
        Ok(NcRawSharedOwner { view: pair.as_raw() })
    }

    /// Completes the transfer as the requested exact factory without re-admission.
    ///
    /// # Safety
    /// The producer satisfies `__nc_complete`'s contract for T's exact signed view.
    #[doc(hidden)]
    pub unsafe fn __nc_complete_typed<T: ComInterface>(self) -> Result<ComArc<T>, NcStatus> {
        let pair = unsafe { self.complete_present(&T::INTERFACE_ID) }?;
        // SAFETY: exact validation and the declared transfer establish one owned T.
        Ok(unsafe { ComArc::__nc_from_non_null_parts(pair.object, pair.vtable.cast()) })
    }

    /// Completes an exact factory transfer and moves it to canonical IUnknown.
    ///
    /// # Safety
    /// The producer satisfies `__nc_complete`'s contract for the supplied identity.
    #[doc(hidden)]
    pub unsafe fn __nc_complete_erased(self, expected: NcInterfaceId) -> Result<ComArc<IUnknown>, NcStatus> {
        let pair = unsafe { self.complete_present(&expected) }?;
        // SAFETY: admission validated the one incoming credit. Canonical IUnknown
        // requires only Local permissions, which the original owner supplies.
        let pair = unsafe { raw::select_shared_owner(pair, &IUnknown::INTERFACE_ID) }?;
        Ok(unsafe { ComArc::__nc_from_non_null_parts(pair.object, pair.vtable) })
    }

    /// Admits the status-selected transfer once and returns its present pair.
    ///
    /// # Safety
    /// The selected arm and expected identity meet `__nc_complete`'s raw contract.
    unsafe fn complete_present(self, expected: &NcInterfaceId) -> Result<NonNullComRaw<IUnknown>, NcStatus> {
        if self.status.is_err() {
            return Err(self.status);
        }
        // SAFETY: A nonnegative status selects the initialized owner arm.
        let owner = ManuallyDrop::into_inner(unsafe { self.payload.owner });
        // SAFETY: the selected arm supplies the complete-transfer contract.
        let pair = NonNullComRaw::new(owner.view).ok_or(crate::NC_E_POINTER)?;
        unsafe { raw::check_shared_transfer(pair.object, pair.vtable, expected) }?;
        Ok(pair)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::c_void,
        sync::atomic::{AtomicU32, Ordering::Relaxed},
    };
    use crate::lifetime::{NcObjectTypeInfo, NcSharedLifetimeState, IUNKNOWN_VTABLE};
    use crate::{ComRaw, IUnknownVTable, NC_E_ABI_VERSION, NC_E_CLOSED, NC_E_INVALID_ARG, NC_E_NOINTERFACE, NC_E_POINTER, NcAbiDigest};

    /// Local test interface with the common prefix and a distinct signed identity.
    struct IProbe(core::convert::Infallible, core::marker::PhantomData<*mut ()>);

    // SAFETY: the marker grants neither Send nor Sync, so every source meets its mode.
    unsafe impl<S: ?Sized> crate::__NcSupportedBy<S> for IProbe {}

    // SAFETY: the zero-method table has the common identity prefix and checked
    // transfers use the exact identity below and the probe's common shared header.
    unsafe impl ComInterface for IProbe {
        const INTERFACE_ID: NcInterfaceId = NcInterfaceId::new(crate::guid_from_qualified_name("nc.tests.factory_owner"), NcAbiDigest::from_static(&[6; 32]));
        const THREADING: crate::NcAbiThreadingMode = crate::NcAbiThreadingMode::LocalOnly;
        type VTable = IUnknownVTable;
    }

    const STALE_SIGNATURE: [u8; 32] = {
        let mut bytes = [6; 32];
        bytes[31] = 7;
        bytes
    };
    static STALE_ID: NcInterfaceId = NcInterfaceId::new(IProbe::IID, NcAbiDigest::from_static(&STALE_SIGNATURE));
    static STALE_TABLE: IUnknownVTable = IUnknownVTable { interface_id: &STALE_ID };
    static WRONG_TABLE: IUnknownVTable = IUnknownVTable { interface_id: &IUnknown::INTERFACE_ID };
    static MISSING_ID: IUnknownVTable = IUnknownVTable { interface_id: core::ptr::null() };
    static PROBE_TABLE: IUnknownVTable = IUnknownVTable { interface_id: &IProbe::INTERFACE_ID };

    /// A genuine shared allocation with independent, externally owned observations.
    #[repr(C)]
    struct Probe<'a> {
        header: NcSharedLifetimeState,
        destroyed: &'a AtomicU32,
        freed: &'a AtomicU32,
    }

    unsafe extern "C" fn destroy(object: *mut c_void) {
        // SAFETY: Final strong release supplies the original live allocation.
        unsafe { (*object.cast::<Probe<'_>>()).destroyed.fetch_add(1, Relaxed) };
    }

    unsafe extern "C" fn free(object: *mut c_void) {
        // SAFETY: Final weak release supplies its original Box pointer once.
        let probe = unsafe { std::boxed::Box::from_raw(object.cast::<Probe<'_>>()) };
        probe.freed.fetch_add(1, Relaxed);
    }

    static CLASS: NcObjectTypeInfo = NcObjectTypeInfo {
        destroy_value: destroy,
        deallocate: free,
        interfaces: [&IUNKNOWN_VTABLE as *const _, &PROBE_TABLE as *const _].as_ptr(),
        interface_count: 2,
    };

    #[test]
    fn factory_result_has_two_word_payload_at_one_word_offset() {
        use core::mem::{offset_of, size_of};
        let word = size_of::<usize>();
        assert_eq!(size_of::<NcFactoryPayload>(), 2 * word);
        assert_eq!(offset_of!(NcFactoryResult, payload), word);
        assert_eq!(size_of::<NcFactoryResult>(), 3 * word);
    }

    #[test]
    fn only_the_selected_factory_result_arm_is_used() {
        // SAFETY: Incomplete records and the negative status need no pointees.
        unsafe {
            let failed = NcFactoryResult {
                status: NC_E_CLOSED,
                payload: NcFactoryPayload {
                    inactive: [0xff; core::mem::size_of::<NcRawSharedOwner<IUnknown>>()],
                },
            };
            assert_eq!(failed.__nc_complete(IUnknown::INTERFACE_ID).unwrap_err(), NC_E_CLOSED);
            let nonnegative_error = NcFactoryResult::__nc_from_result::<IUnknown>(Err(NC_OK));
            assert_eq!(nonnegative_error.__nc_complete(IUnknown::INTERFACE_ID).unwrap_err(), NC_E_INVALID_ARG);
            // Mask 0 is absent. Masks 1 and 2 are partial records.
            for mask in 0..3 {
                let view = ComRaw {
                    object: if mask & 1 == 0 { core::ptr::null_mut() } else { core::ptr::dangling_mut() },
                    vtable: if mask & 2 == 0 { core::ptr::null() } else { core::ptr::dangling() },
                };
                let malformed = NcFactoryResult {
                    status: NC_OK,
                    payload: NcFactoryPayload {
                        owner: ManuallyDrop::new(NcRawSharedOwner { view }),
                    },
                };
                assert_eq!(malformed.__nc_complete(IProbe::INTERFACE_ID).unwrap_err(), NC_E_POINTER);
                let typed = || NcRawSharedOwner { view: view.cast() };
                assert_eq!(ComArc::<IProbe>::__nc_from_raw_owned_checked(typed()).unwrap_err(), NC_E_POINTER);
                let optional = ComArc::<IProbe>::__nc_from_raw_optional_owned_checked(typed());
                if mask == 0 {
                    assert!(optional.unwrap().is_none());
                } else {
                    assert_eq!(optional.unwrap_err(), NC_E_POINTER);
                }
            }
        }
    }

    #[test]
    fn typed_and_factory_transfers_use_the_same_exact_identity_and_original_release() {
        for factory_status in [None, Some(NC_OK), Some(NcStatus::from_code(1))] {
            for (table, expected) in [
                (&MISSING_ID, Some(NC_E_POINTER)),
                (&WRONG_TABLE, Some(NC_E_NOINTERFACE)),
                (&STALE_TABLE, Some(NC_E_ABI_VERSION)),
                (&PROBE_TABLE, None),
            ] {
                let destroyed = AtomicU32::new(0);
                let freed = AtomicU32::new(0);
                let probe = std::boxed::Box::new(Probe {
                    header: NcSharedLifetimeState::new(&CLASS),
                    destroyed: &destroyed,
                    freed: &freed,
                });
                let object = std::boxed::Box::into_raw(probe).cast::<c_void>();
                let view = ComRaw::<IProbe> { object, vtable: table };
                let owner = NcRawSharedOwner { view };
                // Hold storage independently of the transferred strong credit so
                // rejection can be observed before the allocation is freed.
                let header = core::ptr::NonNull::new(object.cast::<NcSharedLifetimeState>()).unwrap();
                unsafe { header.as_ref().weak_retain() };
                let result = unsafe {
                    if let Some(status) = factory_status {
                        NcFactoryResult {
                            status,
                            payload: NcFactoryPayload { owner: ManuallyDrop::new(owner.cast()) },
                        }
                        .__nc_complete(IProbe::INTERFACE_ID)
                        .map(NcRawSharedOwner::cast::<IProbe>)
                    } else {
                        ComArc::<IProbe>::__nc_from_raw_owned_checked(owner).map(ComArc::into_raw)
                    }
                };
                if let Some(error) = expected {
                    assert_eq!(result.unwrap_err(), error);
                } else {
                    let accepted = result.unwrap();
                    assert_eq!(accepted.view, view);
                    assert_eq!(destroyed.load(Relaxed), 0);
                    assert_eq!(unsafe { raw::release(accepted) }, 0);
                }
                assert_eq!(destroyed.load(Relaxed), 1);
                assert_eq!(freed.load(Relaxed), 0);
                unsafe { NcSharedLifetimeState::weak_release(header) };
                assert_eq!(freed.load(Relaxed), 1);
            }
        }
    }
}
