//! The root `IUnknown` contract and the marker for C-shaped COM interfaces.
//!
//! This module fixes the `IUnknown` identity, raw handle pair, vtable prefix,
//! and empty method descriptor. Generated and built-in interfaces implement
//! [`ComInterface`] to describe their identity, vtable type, and common identity prefix, independent of object layout.

use core::{ffi::c_void, ptr::NonNull};

use crate::guid::{NcGuid, NC_COM_GUID_NAMESPACE, guid_from_name};
use crate::metadata::{NcInterfaceDescriptor, NcInterfaceId, NcStaticUtf8};
use crate::abi_digest::NcAbiDigest;
use crate::{NcAbiThreadingMode, NcStatus};

/// Interface identifier for [`IUnknown`].
pub const IID_IUNKNOWN: NcGuid = NcGuid::from_fields(0x0000_0000, 0x0000, 0x0000, [0xc0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46]);

/// Reserved normative qualified name for [`IUnknown`].
pub const IUNKNOWN_QUALIFIED_NAME: &str = "IUnknown";

/// Fixed intrinsic ABI signature for the built-in [`IUnknown`] contract.
///
/// Built-ins have no IDL build script, so this checked-in constant plays the
/// same role as the byte string emitted by `neocogi` for ordinary contracts.
/// SHA-256 of the UTF-8 string `neocogi:intrinsic-abi:NCAU:IUnknown:identity`.
static IUNKNOWN_SIGNATURE_BYTES: [u8; NcAbiDigest::SHA256_LEN] = [
    98, 67, 155, 131, 231, 50, 52, 178, 52, 114, 27, 230, 60, 166, 103, 49, 159, 29, 132, 102, 162, 153, 9, 160, 103, 25, 120, 114, 120, 48, 115, 74,
];

/// Canonical ABI validation contract for [`IUnknown`].
pub const IUNKNOWN_ABI_SIGNATURE: NcAbiDigest = NcAbiDigest::from_static(&IUNKNOWN_SIGNATURE_BYTES);

/// Interface identity for [`IUnknown`].
pub const IUNKNOWN_INTERFACE_ID: NcInterfaceId = NcInterfaceId::new(IID_IUNKNOWN, IUNKNOWN_ABI_SIGNATURE);

/// The root contract marker implemented by every COM object.
/// No instance of this marker is stored in the allocation; ComRaw carries its table.
pub struct IUnknown {
    _never: core::convert::Infallible,
    _local: core::marker::PhantomData<*mut ()>,
}

/// C-compatible vtable for [`IUnknown`].
///
/// This table describes the selected method view. The declared ABI slot
/// supplies any ownership authority independently. Callers must keep the selected
/// table, metadata and implementation code available for as long as the borrow or owner lives.
#[repr(C)]
pub struct IUnknownVTable {
    /// Identity of the actual interface selected by this vtable, including its
    /// complete local contract signature. This points to immutable static metadata;
    /// it describes the projected interface, which may differ from IUnknown.
    pub interface_id: *const NcInterfaceId,
}

/// The implementation's built-in `IUnknown` vtable. It contains only the interface identity.
pub static IUNKNOWN_VTABLE: IUnknownVTable = IUnknownVTable { interface_id: &IUNKNOWN_INTERFACE_ID };

// SAFETY: Vtables contain only function pointers and
// immutable static identity metadata. Sharing the table does not grant cross-thread access to an object.
unsafe impl Sync for IUnknownVTable {}

/// Identifies an owned class declaration, or an exact saved class schema.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct TypeId {
    /// Canonical class GUID. File object IDs identify allocations separately.
    pub guid: NcGuid,
}

/// Exact `IUnknown` table in slot zero of an owned class's interface catalog.
///
/// Callable interface tables and stack-bound views use only `IUnknownVTable`.
/// This extension is read through the owned allocation's type information.
#[repr(C)]
pub struct NcObjectUnknownVTable {
    /// Exact `IUnknown` prefix used by ordinary interface dispatch.
    pub unknown: IUnknownVTable,
    /// Class or saved-schema GUID.
    pub type_id: NcGuid,
    /// Immutable canonical saved field description, null for ordinary classes.
    pub schema: *const u8,
    /// Number of readable schema bytes. An ordinary class supplies zero.
    pub schema_len: usize,
}

impl NcObjectUnknownVTable {
    /// Builds the owned table of an ordinary Rust class declaration.
    ///
    /// The generated name combines `module_path!()`, `::`, and the unraw
    /// struct identifier. Generic instantiations share the same name, as can
    /// distinct function-local declarations with the same identifier in one module.
    pub const fn ordinary(qualified_name: &str) -> Self {
        const NAMESPACE: NcGuid = guid_from_name(NC_COM_GUID_NAMESPACE, b"neocogi.owned-class.v1");
        Self {
            unknown: IUnknownVTable { interface_id: &IUNKNOWN_INTERFACE_ID },
            type_id: guid_from_name(NAMESPACE, qualified_name.as_bytes()),
            schema: core::ptr::null(),
            schema_len: 0,
        }
    }

    /// Returns the prefix pointer with provenance for the entire class table.
    pub const fn as_unknown_ptr(&self) -> *const IUnknownVTable {
        (self as *const Self).cast()
    }
}

// SAFETY: this table itself is immutable, and reading its schema pointer
// requires the owned producer's contract. Sharing it grants no object access.
unsafe impl Sync for NcObjectUnknownVTable {}

/// Construction proof connecting generated projections to a concrete Rust value.
///
/// # Safety
///
/// An implementation recovers the exact initialized value from its class's
/// shared or boxed storage. The interface tables and the lifetime header must
/// agree for every instance. Shared storage permits only shared value access.
/// Every advertised interface fulfills its own signed threading minimum.
/// Shared and boxed owners carry the mode of their selected interface. The supplied mode covers inherited and
/// same-object dispatch, retain, release, promotion and implementation cleanup where
/// applicable. A transferable handle can put destruction or deallocation on a
/// different thread, including deallocation after the final weak release.
pub unsafe trait ComObject: Sized + 'static {
    /// The allocating module's owned class table, also stored in `VTABLES[0]`.
    const UNKNOWN_VTABLE: &'static NcObjectUnknownVTable;
    /// Immutable exact tables for this storage. Slot zero points to the whole
    /// class table through its `IUnknown` prefix.
    const VTABLES: &'static [*const crate::IUnknownVTable];

    /// Recovers the live target for a shared borrow.
    ///
    /// # Safety
    /// The receiver must address the exact matching initialized storage.
    /// The caller must retain the implementation and grant shared target access for
    /// the requested lifetime.
    unsafe fn borrow_abi_ref<'a>(object: NonNull<c_void>) -> Result<&'a Self, NcStatus>;
}

/// Metadata and raw-pair contract implemented by every COM ABI interface type.
///
/// Define callable contracts in `.ncidl`; the compiler emits this implementation.
/// The macro generates this implementation together with the interface marker,
/// vtable, identity, and ABI signature. The trait remains public and unsealed for
/// low-level foreign-interface adapters, but handwritten implementations are an
/// unsafe extension point.
///
/// Sealing cannot distinguish macro output from handwritten downstream code:
/// an attribute procedural macro expands to ordinary code in the consumer
/// crate and has no privileged access to a private sealing supertrait. A private
/// seal would block the generated implementation too, while a public hidden seal
/// would provide no enforcement. The unsafe implementation boundary prevents
/// safe handwritten implementations without blocking generated interfaces.
///
/// # Safety
///
/// An implementation is a proof that all of the following invariants hold:
///
/// - Self is a marker for an exact interface contract. Its VTable has the
///   [`IUnknownVTable`] prefix and methods accepting the allocation address.
/// - The producer supplying a typed use of `ComRaw<Self>` provides a live object and its
///   matching readable table. Storage, immutable table and identity, and
///   implementation code stay valid throughout the access granted by the slot. A
///   [`crate::ComRef`] or [`crate::ComMut`] carries a live shared or exclusive
///   target borrow from its borrow source and can refer to caller-owned storage.
/// - A checked constructor such as [`crate::ComRef::try_from_raw`] checks both
///   pointer words before reading the table and validating its exact identity.
///   A slot that directly transfers a typed owner or provides a typed borrow
///   requires the producer to supply that exact pair. A by-value boxed input
///   moves an already-typed owner with its supplied table. A producer entering
///   the typed API with a raw proposal can use [`crate::ComBox::try_from_raw`]
///   to check the proposed identity and select the implementation's table.
///   An inherited Rust view may use a physically compatible base table prefix;
///   conversion to an exact raw ABI slot requires that slot's identity.
/// - The marker's Rust `Send` and `Sync` traits and `Self::THREADING` agree
///   with its signed identity. Every advertised interface fulfills its own
///   signed requirements when granting access to a method receiver. A projection
///   uses the selected interface's permissions.
/// - Ownership transfers are governed by the declaring ABI slot. A shared
///   owner relies on a common shared lifetime header whose interface tables include the selected interface.
///   A boxed owner relies on the allocation's boxed lifetime header. In both
///   headers, slot zero of the allocation's type information points to the
///   full, readable [`NcObjectUnknownVTable`].
///
/// Violating these invariants can make safe operations such as
/// [`crate::ComArc::query`], `Clone`, or `Drop` cause undefined behavior.
pub unsafe trait ComInterface: __NcSupportedBy<Self> {
    /// Stable interface identity used by `QueryInterface`.
    const INTERFACE_ID: NcInterfaceId;

    /// Stable interface identifier used by `QueryInterface`.
    const IID: NcGuid = Self::INTERFACE_ID.iid;

    /// Canonical validation form of this interface's typed ABI contract.
    const ABI_SIGNATURE: NcAbiDigest = Self::INTERFACE_ID.abi_signature;

    /// Signed thread permissions used in native passing descriptors.
    const THREADING: NcAbiThreadingMode;

    /// The C-compatible vtable type for this interface.
    type VTable;
}

/// A source meets the Rust auto-trait requirements of this interface.
///
/// # Safety
///
/// Every `Send` or `Sync` guarantee of the target interface must also hold for
/// `Source`. Generated implementations enforce this with Rust trait bounds.
/// The source can be the concrete implementation during allocation or the interface
/// already held by a caller during same-object selection.
/// Imported NCIDL bindings check the marker's own `Send` and `Sync` traits.
/// Manual adapters must uphold this contract for each supported source.
#[doc(hidden)]
pub unsafe trait __NcSupportedBy<Source: ?Sized> {}

// SAFETY: the Local IUnknown interface requires neither Send nor Sync.
unsafe impl<Source: ?Sized> __NcSupportedBy<Source> for IUnknown {}

// SAFETY: IUnknown names the common vtable prefix. Its marker stores
// no object data; the constants describe the exact built-in root interface.
unsafe impl ComInterface for IUnknown {
    const INTERFACE_ID: NcInterfaceId = IUNKNOWN_INTERFACE_ID;

    const THREADING: NcAbiThreadingMode = NcAbiThreadingMode::LocalOnly;
    type VTable = IUnknownVTable;
}

impl IUnknown {
    /// Canonical validation form of this interface's typed ABI contract.
    pub const ABI_SIGNATURE: NcAbiDigest = IUNKNOWN_ABI_SIGNATURE;
    /// Stable identity for this interface ABI contract.
    pub const INTERFACE_ID: NcInterfaceId = IUNKNOWN_INTERFACE_ID;
    /// Descriptor for the root COM interface, which has no methods.
    ///
    /// Every generated object contains exactly one mapping to this interface
    /// contract. `#[com_object]` inserts that mapping automatically; users list
    /// only the additional interfaces their object implements.
    pub const INTERFACE_DESCRIPTOR: NcInterfaceDescriptor = NcInterfaceDescriptor {
        interface_id: IID_IUNKNOWN,
        qualified_name: NcStaticUtf8::from_static(IUNKNOWN_QUALIFIED_NAME),
        abi_signature: IUNKNOWN_ABI_SIGNATURE,
        base: crate::NcInterfaceId::NONE,
        method_count: 0,
        methods: core::ptr::null(),
    };
}

/// Finds the implementation's vtable whose prefix contains the requested interface identity.
///
/// This shared lookup has no implementation-type parameter and reads no inspection
/// descriptors. The caller owns reference transfer, so failed lookup cannot leak a
/// reference and successful lookup alone does not extend the allocation's lifetime.
/// The same selection works in constant evaluation for generated static interface tables.
///
/// # Safety
/// The implementation supplies one immutable vtable per interface IID.
/// Each table has a permanently valid, immutable IUnknownVTable prefix and a
/// readable, immutable exact identity. Pair the returned table with its matching allocation.
#[doc(hidden)]
pub const unsafe fn __nc_find_interface(vtables: &[*const IUnknownVTable], requested: &NcInterfaceId) -> Result<*const IUnknownVTable, crate::NcStatus> {
    let mut index = 0;
    while index < vtables.len() {
        let vtable = vtables[index];
        // SAFETY: generated compact tables retain only valid permanent vtables.
        let actual = unsafe { &*(*vtable).interface_id };
        if actual.iid.const_eq(requested.iid) {
            return match actual.abi_signature.__const_eq(requested.abi_signature) {
                true => Ok(vtable),
                false => Err(crate::NC_E_ABI_VERSION),
            };
        }
        index += 1;
    }
    Err(crate::NC_E_NOINTERFACE)
}

#[cfg(test)]
mod tests {
    use super::{ComInterface, IID_IUNKNOWN, IUNKNOWN_INTERFACE_ID, IUNKNOWN_QUALIFIED_NAME, IUnknown};
    use super::IUNKNOWN_VTABLE;
    use crate::{IUnknownVTable, NC_E_ABI_VERSION, NC_E_NOINTERFACE, NcAbiDigest, NcGuid, NcInterfaceId, NcStatus, __nc_find_interface};

    #[test]
    fn static_table_selection_uses_the_runtime_identity_contract() {
        const TABLES: &[*const IUnknownVTable] = &[&IUNKNOWN_VTABLE];
        // SAFETY: the table array contains the permanent boxed IUnknown table.
        const EXACT: Result<*const IUnknownVTable, NcStatus> = unsafe { __nc_find_interface(TABLES, &IUNKNOWN_INTERFACE_ID) };
        const STALE: Result<*const IUnknownVTable, NcStatus> =
            unsafe { __nc_find_interface(TABLES, &NcInterfaceId::new(IID_IUNKNOWN, NcAbiDigest::from_static(&[0; 32]))) };
        const MISSING: Result<*const IUnknownVTable, NcStatus> =
            unsafe { __nc_find_interface(TABLES, &NcInterfaceId::new(NcGuid::nil(), IUnknown::ABI_SIGNATURE)) };

        assert_eq!(EXACT, Ok(&IUNKNOWN_VTABLE as *const _));
        assert_eq!(STALE, Err(NC_E_ABI_VERSION));
        assert_eq!(MISSING, Err(NC_E_NOINTERFACE));
    }

    #[test]
    fn iunknown_interface_identity_is_stable() {
        assert_eq!(IID_IUNKNOWN, <IUnknown as ComInterface>::IID);
        assert_eq!(
            IID_IUNKNOWN.to_uuid_bytes(),
            [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xc0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46,]
        );
        assert!(!IUnknown::ABI_SIGNATURE.is_empty());
        assert_eq!(IUNKNOWN_INTERFACE_ID, <IUnknown as ComInterface>::INTERFACE_ID);
        assert_eq!(IUNKNOWN_INTERFACE_ID, IUnknown::INTERFACE_ID);
        assert_eq!(IUnknown::INTERFACE_DESCRIPTOR.interface_id, IID_IUNKNOWN);
        assert_eq!(unsafe { IUnknown::INTERFACE_DESCRIPTOR.qualified_name.as_str() }, Ok(IUNKNOWN_QUALIFIED_NAME));
        assert_eq!(IUnknown::INTERFACE_DESCRIPTOR.abi_signature, IUnknown::ABI_SIGNATURE);
        assert_eq!(IUnknown::INTERFACE_DESCRIPTOR.method_count, 0);
        assert!(IUnknown::INTERFACE_DESCRIPTOR.methods.is_null());
    }

    /// Casting preserves both words without dereferencing a foreign allocation.
    #[test]
    fn unknown_raw_pair_is_two_words_and_absence_is_canonical() {
        assert_eq!(core::mem::size_of::<crate::ComRaw<IUnknown>>(), 2 * core::mem::size_of::<usize>());
        assert!(crate::ComRaw::<IUnknown>::null().cast::<crate::IUnknown>().is_null());
    }
}
