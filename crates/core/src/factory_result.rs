//! Status-discriminated transfer of one required shared factory owner.

use core::mem::ManuallyDrop;
use crate::{ComInterface, ComArc, NcRawSharedOwner, IUnknown, NC_OK, NcInterfaceId, NcStatus, raw};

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
                // shared reference. The cast retains its exact selected table and owner operations.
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
    /// honors the signed threading contract for the receiving caller.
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
    /// Any present expected or actual digest is readable and immutable.
    /// Incomplete records transfer no reference and need no readable pointees.
    #[doc(hidden)]
    pub unsafe fn __nc_complete(self, expected: NcInterfaceId) -> Result<NcRawSharedOwner<IUnknown>, NcStatus> {
        if self.status.is_err() {
            return Err(self.status);
        }
        // SAFETY: A nonnegative status selects the initialized owner arm.
        let owner = ManuallyDrop::into_inner(unsafe { self.payload.owner });
        // SAFETY: the selected arm supplies the complete-transfer contract.
        unsafe { raw::check_required_shared_transfer(owner, &expected) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::c_void,
        sync::atomic::{AtomicU32, Ordering::Relaxed},
    };
    use crate::{ComRaw, IUnknownVTable, NC_E_ABI_VERSION, NC_E_CLOSED, NC_E_INVALID_ARG, NC_E_NOINTERFACE, NC_E_POINTER, NcAbiDigest, NcSharedOwnerOps};

    /// Local test interface with the common prefix and a distinct signed identity.
    struct IProbe(core::convert::Infallible, core::marker::PhantomData<*mut ()>);

    // SAFETY: the marker grants neither Send nor Sync, so every source meets its mode.
    unsafe impl<S: ?Sized> crate::__NcSupportedBy<S> for IProbe {}

    // SAFETY: the zero-method table has the common identity prefix and checked
    // transfers use the exact identity below and the probe's matched operations.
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

    /// Stack-backed strong-only provider used for one fresh credit per call.
    struct Probe {
        /// Outstanding logical owners. The test itself keeps backing storage live.
        refs: AtomicU32,
        /// Additional credits acquired during the call.
        retains: AtomicU32,
        /// Interface negotiation attempted during admission.
        selects: AtomicU32,
        /// Calls through each distinguishable release callback on this object.
        releases: [AtomicU32; 2],
    }

    /// Counts an unexpected retain without changing the fixture's backing storage.
    unsafe extern "C" fn retain(object: *mut c_void) -> u32 {
        // SAFETY: each matched operation receives its live probe allocation.
        let probe = unsafe { &*object.cast::<Probe>() };
        probe.retains.fetch_add(1, Relaxed);
        probe.refs.fetch_add(1, Relaxed) + 1
    }

    /// Records selection and supports the exact static probe and root views.
    unsafe extern "C" fn select(object: *mut c_void, expected: *const NcInterfaceId, out: *mut *const IUnknownVTable) -> NcStatus {
        // SAFETY: the operations and live object are paired by the fixture.
        unsafe { &*object.cast::<Probe>() }.selects.fetch_add(1, Relaxed);
        // SAFETY: the caller lends the request and writable output to this selector.
        unsafe { crate::__nc_select_table(object, expected, out, &[&PROBE_TABLE, &WRONG_TABLE]) }
    }

    /// Consumes one logical credit through the chosen allocation's callback.
    unsafe extern "C" fn release<const INDEX: usize>(object: *mut c_void) -> u32 {
        // SAFETY: the complete transfer supplies its matched live probe.
        let probe = unsafe { &*object.cast::<Probe>() };
        probe.releases[INDEX].fetch_add(1, Relaxed);
        probe.refs.fetch_sub(1, Relaxed) - 1
    }

    static OPS: [NcSharedOwnerOps; 2] = [
        NcSharedOwnerOps {
            retain,
            release: release::<0>,
            select,
            downgrade: None,
        },
        NcSharedOwnerOps {
            retain,
            release: release::<1>,
            select,
            downgrade: None,
        },
    ];

    #[test]
    fn factory_result_has_three_word_payload_at_one_word_offset() {
        use core::mem::{offset_of, size_of};
        let word = size_of::<usize>();
        assert_eq!(size_of::<NcFactoryPayload>(), 3 * word);
        assert_eq!(offset_of!(NcFactoryResult, payload), word);
        assert_eq!(size_of::<NcFactoryResult>(), 4 * word);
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
            // Mask 0 is absent. Masks 1 through 6 are partial records.
            for mask in 0..7 {
                let view = ComRaw {
                    object: if mask & 1 == 0 { core::ptr::null_mut() } else { core::ptr::dangling_mut() },
                    vtable: if mask & 2 == 0 { core::ptr::null() } else { core::ptr::dangling() },
                };
                let ownership = if mask & 4 == 0 { core::ptr::null() } else { core::ptr::dangling() };
                let malformed = NcFactoryResult {
                    status: NC_OK,
                    payload: NcFactoryPayload {
                        owner: ManuallyDrop::new(NcRawSharedOwner { view, ownership }),
                    },
                };
                assert_eq!(malformed.__nc_complete(IProbe::INTERFACE_ID).unwrap_err(), NC_E_POINTER);
                let typed = || NcRawSharedOwner { view: view.cast(), ownership };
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
            for (index, ownership) in OPS.iter().enumerate() {
                for (table, expected) in [
                    (&MISSING_ID, Some(NC_E_POINTER)),
                    (&WRONG_TABLE, Some(NC_E_NOINTERFACE)),
                    (&STALE_TABLE, Some(NC_E_ABI_VERSION)),
                    (&PROBE_TABLE, None),
                ] {
                    let probe = Probe {
                        refs: AtomicU32::new(1),
                        retains: AtomicU32::new(0),
                        selects: AtomicU32::new(0),
                        releases: [AtomicU32::new(0), AtomicU32::new(0)],
                    };
                    let view = ComRaw::<IProbe> {
                        object: core::ptr::from_ref(&probe).cast_mut().cast(),
                        vtable: table,
                    };
                    let owner = NcRawSharedOwner { view, ownership };
                    // SAFETY: every complete case transfers the probe's one logical
                    // reference with its readable prefix and matching lifecycle.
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
                        assert_eq!(accepted.ownership, ownership as *const _);
                        assert_eq!(probe.refs.load(Relaxed), 1);
                        assert_eq!(probe.releases[index].load(Relaxed), 0);
                        // SAFETY: accepted carries the original matched transfer.
                        unsafe { raw::release(accepted) };
                    }
                    assert_eq!(probe.refs.load(Relaxed), 0);
                    assert_eq!(probe.retains.load(Relaxed), 0);
                    assert_eq!(probe.selects.load(Relaxed), 0);
                    assert_eq!(probe.releases[index].load(Relaxed), 1);
                    assert_eq!(probe.releases[1 - index].load(Relaxed), 0);
                }
            }
        }
    }
}
