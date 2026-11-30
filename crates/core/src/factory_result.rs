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
        if !owner.is_present() {
            return Err(crate::NC_E_POINTER);
        }
        // SAFETY: The caller supplies the required backing for complete records.
        if let Err(status) = unsafe { raw::__nc_validate_iunknown_interface(owner.view, &expected) } {
            // SAFETY: The complete record owns one reference under the supplied
            // lifecycle. Release ignores absent and malformed null shapes.
            unsafe { raw::release(owner) };
            return Err(status);
        }
        Ok(owner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ComRaw, NC_E_CLOSED, NC_E_INVALID_ARG, NC_E_POINTER};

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
                assert_eq!(malformed.__nc_complete(IUnknown::INTERFACE_ID).unwrap_err(), NC_E_POINTER);
            }
        }
    }
}
