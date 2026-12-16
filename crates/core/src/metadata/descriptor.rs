//! Native plugin records for static text and hard dependency identities.

use crate::guid::NcGuid;
use crate::status::{NC_E_INVALID_ARG, NC_E_POINTER, NcStatus};

/// Static UTF-8 metadata stored in descriptor tables.
///
/// This is a raw pointer/count view, not an owning string or a Rust borrow with
/// a tracked lifetime. Copying it does not copy its bytes or retain their module.
/// [`Self::as_str`] validates UTF-8 but is unsafe because the caller must keep
/// the backing allocation readable and immutable for the chosen return lifetime.
/// Public fields also allow foreign producers to supply invalid metadata.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NcStaticUtf8 {
    /// Pointer to UTF-8 bytes that remain valid while the shared library is
    /// loaded.
    pub data: *const u8,
    /// Number of bytes at `data`.
    pub len: u32,
}

// SAFETY: This descriptor is immutable ABI metadata. Producers must keep `data`
// valid while the descriptor is visible to a host.
unsafe impl Sync for NcStaticUtf8 {}

impl NcStaticUtf8 {
    /// Empty static UTF-8 metadata.
    pub const EMPTY: Self = Self { data: core::ptr::null(), len: 0 };

    /// Creates static UTF-8 metadata from a string literal or other static
    /// string.
    ///
    /// The ABI stores the byte length with `value.len() as u32`; this constructor
    /// does not reject an overlong input. Descriptor authors should use the
    /// much smaller limits enforced by [`crate::validate_qualified_name`] and
    /// [`crate::validate_version_text`] for their respective metadata fields.
    pub const fn from_static(value: &'static str) -> Self {
        Self {
            data: value.as_ptr(),
            len: value.len() as u32,
        }
    }

    /// Returns the byte length.
    pub const fn len(self) -> u32 {
        self.len
    }

    /// Returns whether the metadata string is empty.
    pub const fn is_empty(self) -> bool {
        self.len == 0
    }

    /// Borrows the metadata bytes.
    ///
    /// This performs no allocation or UTF-8 validation. Zero length returns an
    /// empty slice; a nonzero length with a null pointer returns `NC_E_POINTER`.
    /// No check can establish the validity of a non-null foreign pointer.
    ///
    /// # Safety
    ///
    /// If `self.len != 0`, `self.data` must point to `self.len` bytes that
    /// remain readable and immutable for the returned lifetime and satisfy
    /// [`core::slice::from_raw_parts`]'s allocation and size requirements.
    /// The caller selects `'a`; it is not constrained by this copied descriptor.
    pub unsafe fn as_bytes<'a>(self) -> Result<&'a [u8], NcStatus> {
        if self.len == 0 {
            return Ok(&[]);
        }
        if self.data.is_null() {
            return Err(NC_E_POINTER);
        }
        // SAFETY: The caller guarantees that non-empty metadata points to
        // `len` bytes valid for the returned lifetime; null was rejected above.
        Ok(unsafe { core::slice::from_raw_parts(self.data, self.len as usize) })
    }

    /// Borrows the metadata as UTF-8 text.
    ///
    /// No string is allocated. Invalid UTF-8 returns `NC_E_INVALID_ARG`; pointer
    /// errors are forwarded from [`Self::as_bytes`]. The raw view does not expose
    /// a safe, infallible `as_str(&self) -> &str` method.
    ///
    /// ```
    /// use neocogi_com::NcStaticUtf8;
    ///
    /// let name = NcStaticUtf8::from_static("example.widget");
    /// // SAFETY: The literal's immutable bytes remain live for the whole program.
    /// let text = unsafe { name.as_str() }?;
    /// assert_eq!(text, "example.widget");
    /// # Ok::<(), neocogi_com::NcStatus>(())
    /// ```
    ///
    /// # Safety
    ///
    /// The same pointer validity requirements as [`NcStaticUtf8::as_bytes`]
    /// apply.
    pub unsafe fn as_str<'a>(self) -> Result<&'a str, NcStatus> {
        // SAFETY: The caller supplied the same metadata lifetime and pointer
        // guarantees required by `as_bytes`; UTF-8 is validated afterward.
        core::str::from_utf8(unsafe { self.as_bytes()? }).map_err(|_| NC_E_INVALID_ARG)
    }
}

/// One hard neocogi-com-sdk plugin dependency.
///
/// Dependency metadata is declarative. It names a plugin that must already be
/// registered before the descriptor containing this entry may be registered;
/// it does not cause the runtime to locate or load another library.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NcPluginDependencyDescriptor {
    /// Stable identity of the required plugin.
    pub plugin_id: NcGuid,
}

#[cfg(test)]
mod tests {
    use crate::{NC_COM_ABI_VERSION, NcAbiDigest, NcAbiThreadingMode, NcGuid, NcInterfaceId, NcPluginDependencyDescriptor};

    #[test]
    fn native_abi_version_is_v4() {
        assert_eq!(NC_COM_ABI_VERSION, 4);
    }

    #[test]
    fn interface_id_none_requires_nil_iid_and_empty_signature() {
        /// Valid nonempty digest used to distinguish an attributed interface.
        static NONEMPTY_SIGNATURE: [u8; 32] = [1; 32];

        assert!(NcInterfaceId::NONE.is_none());
        assert!(!NcInterfaceId::new(NcGuid::nil(), NcAbiDigest::from_static(&NONEMPTY_SIGNATURE)).is_none());
    }

    /// Const evaluation and runtime equality agree for separate storage and absence.
    #[test]
    fn exact_interface_identity_is_const_and_compares_digest_contents() {
        /// Equal static contents deliberately live at a separate address.
        static LEFT: [u8; 32] = [0x5a; 32];
        /// Independent metadata may publish the same identity without pointer equality.
        static RIGHT: [u8; 32] = [0x5a; 32];
        const {
            assert!(
                NcInterfaceId::new(NcGuid::nil(), NcAbiDigest::from_static(&LEFT))
                    .const_eq(NcInterfaceId::new(NcGuid::nil(), NcAbiDigest::from_static(&RIGHT)))
            );
            assert!(NcInterfaceId::NONE.const_eq(NcInterfaceId::NONE));
            assert!(!NcInterfaceId::NONE.const_eq(NcInterfaceId::new(NcGuid::nil(), NcAbiDigest::from_static(&[0; 32]))));
        }
        assert_ne!(LEFT.as_ptr(), RIGHT.as_ptr());
        let left = NcInterfaceId::new(NcGuid::nil(), NcAbiDigest::from_static(&LEFT));
        let right = NcInterfaceId::new(NcGuid::nil(), NcAbiDigest::from_static(&RIGHT));
        assert!(left.const_eq(right));
        assert_eq!(left.const_eq(right), left == right);
        let zero = NcInterfaceId::new(NcGuid::nil(), NcAbiDigest::from_static(&[0; 32]));
        assert!(!zero.const_eq(NcInterfaceId::NONE));
    }

    /// No IID bit or digest bit may make distinct contracts take an identity fast path.
    #[test]
    fn exact_interface_identity_checks_every_iid_and_digest_bit() {
        let iid = NcGuid::from_fields(0x1234_5678, 0x9abc, 0xdef0, [0x5a; 8]);
        let expected = NcInterfaceId::new(iid, NcAbiDigest::from_static(&[0x5a; 32]));
        for bit in 0..128 {
            let mut bytes = iid.to_uuid_bytes();
            bytes[bit / 8] ^= 1 << (bit % 8);
            let changed = NcInterfaceId::new(NcGuid::from_uuid_bytes(bytes), expected.abi_signature);
            assert!(!expected.const_eq(changed), "IID bit {bit}");
            assert!(!changed.const_eq(expected), "IID bit {bit}, reverse");
        }
        for bit in 0..256 {
            let mut bytes = [0x5a; 32];
            bytes[bit / 8] ^= 1 << (bit % 8);
            let changed = NcInterfaceId::new(iid, NcAbiDigest::from_borrowed(&bytes));
            assert!(!expected.const_eq(changed), "digest bit {bit}");
            assert!(!changed.const_eq(expected), "digest bit {bit}, reverse");
        }
    }

    #[test]
    fn threading_mode_supports_independent_capabilities() {
        use NcAbiThreadingMode::{LocalOnly, Shared, SendOnly, SyncOnly};
        for (mode, supported) in [
            (LocalOnly, [true, false, false, false]),
            (Shared, [true, true, true, true]),
            (SendOnly, [true, false, true, false]),
            (SyncOnly, [true, false, false, true]),
        ] {
            assert_eq!([LocalOnly, Shared, SendOnly, SyncOnly].map(|required| mode.supports(required)), supported);
        }
    }

    #[test]
    fn plugin_dependency_c_layout_is_stable() {
        assert_eq!(core::mem::size_of::<NcPluginDependencyDescriptor>(), 16);
        assert_eq!(core::mem::align_of::<NcPluginDependencyDescriptor>(), 4);
        assert_eq!(core::mem::offset_of!(NcPluginDependencyDescriptor, plugin_id), 0);
    }
}
