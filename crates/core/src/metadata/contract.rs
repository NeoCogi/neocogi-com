//! Exact native interface identities, logical value identities and thread permissions.
//! The IDL resolver assigns each declaration's digest before compiling its bindings.

use crate::guid::NcGuid;
use crate::abi_digest::NcAbiDigest;

/// Native ABI version shared by plugin descriptors, host services, and COM objects.
///
/// Both sides check this before accessing complete records. It is the sole
/// version for native ABI compatibility. During WIP, hosts and implementations
/// must be rebuilt from the same revision because incompatible drafts can
/// share the same version. After freeze, incompatible changes advance this value.
pub const NC_COM_ABI_VERSION: u32 = 4;

/// Permanent `NCBA` marker before the version in plugin descriptors and host APIs.
///
/// A match identifies readable version storage in the fixed header. The marker
/// is shared by ABI v4 and later versions. Only [`NC_COM_ABI_VERSION`] versions
/// the native layouts, calls, and ownership contracts.
pub const NC_COM_ABI_MAGIC: u32 = 0x4e43_4241;

/// Stable identity for one COM interface ABI contract.
///
/// This pairs the interface GUID with the generated ABI signature that describes the
/// exact lowered vtable contract.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct NcInterfaceId {
    /// Stable interface GUID.
    pub iid: NcGuid,
    /// Canonical interface ABI validation contract.
    pub abi_signature: NcAbiDigest,
}

impl NcInterfaceId {
    /// Sentinel used when no interface is present.
    pub const NONE: Self = Self {
        iid: NcGuid::nil(),
        abi_signature: NcAbiDigest::EMPTY,
    };

    /// Creates an interface identity from its GUID and ABI signature.
    pub const fn new(iid: NcGuid, abi_signature: NcAbiDigest) -> Self {
        Self { iid, abi_signature }
    }

    /// Compares every IID bit and complete digest contents in a const context.
    /// Typed owner queries share this predicate while retaining their distinct
    /// ownership actions. Different revisions return false for checked discovery;
    /// ancestry validation keeps its separate panic-on-conflict rule.
    pub(crate) const fn const_eq(self, other: Self) -> bool {
        self.iid.const_eq(other.iid) && self.abi_signature.__const_eq(other.abi_signature)
    }

    /// Returns whether this is the no-interface sentinel.
    pub const fn is_none(self) -> bool {
        self.iid.is_nil() && self.abi_signature.is_empty()
    }
}

/// Identity of a copied value used by [`crate::AbiType`] and intrinsic array signatures.
/// Each binary keeps this logical Rust value local. Calls use the type's explicit wire codec.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NcAbiType {
    /// C-compatible boolean value.
    Bool,
    /// Unsigned 8-bit integer.
    U8,
    /// Unsigned 16-bit integer.
    U16,
    /// Unsigned 32-bit integer.
    U32,
    /// Unsigned 64-bit integer.
    U64,
    /// Pointer-width unsigned integer.
    USize,
    /// Signed 8-bit integer.
    I8,
    /// Signed 16-bit integer.
    I16,
    /// Signed 32-bit integer.
    I32,
    /// Signed 64-bit integer.
    I64,
    /// Pointer-width signed integer.
    ISize,
    /// IEEE-754 binary32 floating-point value.
    F32,
    /// IEEE-754 binary64 floating-point value.
    F64,
    /// [`NcGuid`] value.
    NcGuid,
    /// [`crate::NcStatus`] value.
    NcStatus,
    /// Declaration-scoped ABI-safe aggregate identity.
    Aggregate(NcAbiDigest),
}

/// Signed threading permissions attached to a Rust COM interface.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NcAbiThreadingMode {
    /// Carries no permission for calls or final release from another thread.
    ///
    /// An implementation can expose this conservative view of a thread-safe object.
    LocalOnly,
    /// Positively guarantees that calls and final release may occur from any
    /// thread, including concurrent calls through aliases.
    Shared,
    /// Permits transferring a unique owner or an exclusive target borrow.
    SendOnly,
    /// Permits using shared target borrows across threads.
    SyncOnly,
}

impl NcAbiThreadingMode {
    /// Whether this capability covers all access permitted by the required mode.
    pub const fn supports(self, required: Self) -> bool {
        matches!(
            (self, required),
            (_, Self::LocalOnly) | (Self::Shared, _) | (Self::SendOnly, Self::SendOnly) | (Self::SyncOnly, Self::SyncOnly)
        )
    }
}
