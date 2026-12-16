//! Tagged method results can carry a non-Copy owner or a receiver-bound borrow.
//! The wire has no destructor. Native success transfers its active arm once.

use crate::{ComResultTag, NC_E_INVALID_TAG, NcStatus};
use core::mem::ManuallyDrop;

/// Method-root representation of an explicit `ComResult<T, Status>`.
/// The enclosing call status determines whether this record was initialized.
#[repr(C)]
pub struct NcMethodResult<W> {
    /// The bundled result ordinal selects one field of the payload.
    tag: i64,
    /// Only the selected arm has initialized storage.
    payload: Payload<W>,
}

/// The ordinary result union extended to ownership-transferring wire types.
#[repr(C)]
union Payload<W> {
    /// On success the receiver transfers the declared wire, including any owner.
    ok: ManuallyDrop<W>,
    /// On error the status is data, even if its numeric value is nonnegative.
    err: NcStatus,
}

impl<W> NcMethodResult<W> {
    /// Transfers the encoded success value into the native record.
    pub fn ok(value: W) -> Self {
        Self {
            tag: ComResultTag::Ok as i64,
            payload: Payload { ok: ManuallyDrop::new(value) },
        }
    }

    /// Delivers an application error without a success value or buffer counts.
    pub fn err(error: NcStatus) -> Self {
        Self {
            tag: ComResultTag::Err as i64,
            payload: Payload { err: error },
        }
    }

    /// Selects the success arm before either borrowing or moving its wire.
    ///
    /// # Safety
    /// A recognized error tag must have an initialized status payload.
    unsafe fn select_ok(&self) -> Result<(), NcStatus> {
        match self.tag {
            tag if tag == ComResultTag::Ok as i64 => Ok(()),
            // SAFETY: the ordinal selects the initialized status field.
            tag if tag == ComResultTag::Err as i64 => Err(unsafe { self.payload.err }),
            _ => Err(NC_E_INVALID_TAG),
        }
    }

    /// Borrows a copied wire in place so large arrays stay in the output slot.
    ///
    /// # Safety
    /// The producer initialized the selected field with a valid wire or status.
    pub unsafe fn ok_ref(&self) -> Result<&W, NcStatus> {
        // SAFETY: check the tag before accessing the initialized success field.
        unsafe {
            self.select_ok()?;
            Ok(&self.payload.ok)
        }
    }

    /// Takes the active payload exactly once. An unknown tag reads no payload.
    ///
    /// # Safety
    /// The producer initialized the selected field with a valid wire or status
    /// and transferred any selected ownership to this caller.
    pub unsafe fn take(self) -> Result<W, NcStatus> {
        // SAFETY: the tag selects the initialized field and the caller takes
        // ownership. The union has no destructor that could release it again.
        unsafe {
            self.select_ok()?;
            Ok(ManuallyDrop::into_inner(self.payload.ok))
        }
    }
}
