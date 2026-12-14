//! Conversion from raw pointers using real references and implementation-local cleanup.
use super::*;
use crate::{ComRaw, NcSharedWeakRaw, NC_E_ABI_VERSION, NC_E_NOINTERFACE, NC_E_POINTER};

/// This second zero-method table has valid boxed callbacks for the same concrete
/// storage, but is intentionally omitted from that allocation's interface tables.
static UNLISTED_BOX_TABLE: IUnknownVTable = IUnknownVTable {
    interface_id: &AlternateInterface::INTERFACE_ID,
};
/// A readable matching-implementation revision differing only in its final digest byte.
static STALE_UNKNOWN_BYTES: [u8; 32] = {
    // SAFETY: the intrinsic IUnknown digest is permanent initialized metadata.
    let mut bytes = unsafe { *IUnknown::INTERFACE_ID.abi_signature.as_digest().unwrap() };
    bytes[31] ^= 1;
    bytes
};
/// Identity borrows the fixture's permanent stale digest storage.
static STALE_UNKNOWN_ID: NcInterfaceId = NcInterfaceId::new(crate::IID_IUNKNOWN, crate::NcAbiDigest::from_static(&STALE_UNKNOWN_BYTES));
/// Methods and lifecycle are valid for boxed storage; only revision is stale.
static STALE_BOX_TABLE: IUnknownVTable = IUnknownVTable { interface_id: &STALE_UNKNOWN_ID };
/// Stale revision of the ordinary alternate interface, with only the final digest byte changed.
static STALE_ALTERNATE_BYTES: [u8; 32] = {
    // SAFETY: the fixture's alternate digest is permanent initialized metadata.
    let mut bytes = unsafe { *AlternateInterface::INTERFACE_ID.abi_signature.as_digest().unwrap() };
    bytes[31] ^= 1;
    bytes
};
/// Shares the requested nominal IID but advertises a different full digest.
static STALE_ALTERNATE_ID: NcInterfaceId = NcInterfaceId::new(AlternateInterface::INTERFACE_ID.iid, crate::NcAbiDigest::from_static(&STALE_ALTERNATE_BYTES));
/// The alternate canonical entry still uses the fixture's boxed lifecycle.
static STALE_ALTERNATE_BOX_TABLE: IUnknownVTable = IUnknownVTable { interface_id: &STALE_ALTERNATE_ID };
/// Both nominal IIDs have one canonical entry, including the exact IUnknown.
static STALE_BOX_CLASS: NcObjectTypeInfo = NcObjectTypeInfo {
    interfaces: [super::BOX_CLASS_TABLE.as_unknown_ptr(), &STALE_ALTERNATE_BOX_TABLE as *const IUnknownVTable].as_ptr(),
    interface_count: 2,
    ..BOX_CLASS
};

/// The lifecycle prefix is readable even when identity metadata is missing.
static MISSING_IDENTITY_BOX_TABLE: IUnknownVTable = IUnknownVTable { interface_id: core::ptr::null() };

/// `ComBox::try_from_raw` releases a rejected boxed owner at the original allocation.
#[test]
fn boxed_owner_identity_rejection_destroys_and_frees_once() {
    /// The test transfers a real boxed allocation with a rejected interface identity.
    fn reject<T: ComInterface<VTable = IUnknownVTable>>(class: &'static NcObjectTypeInfo, table: &'static IUnknownVTable, expected: NcStatus) {
        let (control, observed) = boxed_allocation_with_type_info(class);
        let raw = ComRaw::<T> { object: control.cast(), vtable: table };
        // SAFETY: tables and complete boxed storage remain readable. This transfers the sole owner.
        assert_eq!(unsafe { crate::ComBox::<T>::try_from_raw(raw) }.unwrap_err(), expected);
        assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
        assert_eq!(observed.freed.load(Ordering::SeqCst), 1);
    }
    reject::<IUnknown>(&BOX_CLASS, &UNLISTED_BOX_TABLE, NC_E_NOINTERFACE);
    reject::<IUnknown>(&BOX_CLASS, &STALE_BOX_TABLE, NC_E_ABI_VERSION);
    // An exact incoming table cannot override a stale canonical entry.
    reject::<AlternateInterface>(&STALE_BOX_CLASS, &BOX_ALTERNATE_ROOT, NC_E_ABI_VERSION);
    reject::<IUnknown>(&BOX_CLASS, &MISSING_IDENTITY_BOX_TABLE, NC_E_POINTER);
    // Incoming identity matches, but cannot invent allocation membership.
    reject::<AlternateInterface>(&BOX_CLASS, &UNLISTED_BOX_TABLE, NC_E_NOINTERFACE);
    reject::<AlternateInterface>(&BOX_CLASS, BOX_ROOT, NC_E_NOINTERFACE);
}

/// A checked boxed transfer with a copied table uses the allocation's canonical table.
#[test]
fn boxed_try_from_raw_uses_the_canonical_table_and_destroys_once() {
    let (control, observed) = boxed_allocation();
    let copied = IUnknownVTable { ..*BOX_ROOT };
    assert_ne!(&copied as *const _, BOX_ROOT as *const _);
    let raw = ComRaw::<IUnknown> { object: control.cast(), vtable: &copied };
    // SAFETY: the copied table matches this genuine boxed allocation. Its
    // identity and the allocation's list of interface tables are readable during conversion.
    let owner = unsafe { crate::ComBox::<IUnknown>::try_from_raw(raw) }.unwrap();
    assert_eq!(owner.as_raw().object, control.cast());
    assert_eq!(owner.as_raw().vtable, BOX_ROOT as *const _);
    drop(owner);
    assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
    assert_eq!(observed.freed.load(Ordering::SeqCst), 1);
}

/// A raw weak borrow and a later transfer use the same pointer and one count.
#[test]
fn expired_weak_raw_borrow_and_transfer_preserve_one_reference() {
    let (control, observed) = allocation();
    // SAFETY: The fixture supplies one strong owner. Move a freshly retained
    // weak reference into an exact IUnknown owner before releasing the strong one.
    let source = unsafe {
        (*control).weak_retain();
        let source = crate::ComWeak::<IUnknown>::from_raw(NcSharedWeakRaw { control });
        NcSharedLifetimeState::release(present(control));
        source
    };
    assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);

    let raw_borrow = source.as_raw();
    // SAFETY: `source` keeps the expired bookkeeping and its identity readable.
    let borrowed = unsafe { crate::testing::weak_borrow_from_raw::<IUnknown>(raw_borrow) }.unwrap();
    assert_eq!(borrowed.control.as_ptr(), control);
    // SAFETY: `source` still owns the only weak reference.
    assert_eq!(unsafe { (*control).weak_count.load(Ordering::Relaxed) }, 1);

    let transfer = source.into_raw();
    assert_eq!(transfer.control, raw_borrow.control);
    // SAFETY: `into_raw` moved one retained weak reference for this exact interface.
    let owner = unsafe { crate::ComWeak::<IUnknown>::from_raw(transfer) };
    assert!(owner.upgrade().unwrap().is_none());
    drop(owner);
    assert_eq!(observed.freed.load(Ordering::SeqCst), 1);
}

/// A rejected expired shared result releases the final shared weak exactly once.
#[test]
fn shared_identity_rejection_frees_the_final_expired_weak() {
    let (control, observed) = allocation();
    unsafe {
        (*control).weak_retain();
        NcSharedLifetimeState::release(super::present(control));
        assert_eq!(
            crate::testing::try_weak_from_raw::<crate::INcBytesAbi>(NcSharedWeakRaw { control }).unwrap_err(),
            NC_E_NOINTERFACE
        );
    }
    assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
    assert_eq!(observed.freed.load(Ordering::SeqCst), 1);
}

/// Non-present two-word shapes transfer no token, so neither dangling component
/// may be inspected while returning the precise pointer error.
#[test]
fn absent_and_half_null_boxed_owner_shapes_never_read_either_pointer() {
    let object = core::ptr::NonNull::<u8>::dangling().as_ptr().cast::<c_void>();
    let table = core::ptr::NonNull::<IUnknownVTable>::dangling().as_ptr();
    for raw in [
        ComRaw::null(),
        ComRaw { object, vtable: core::ptr::null() },
        ComRaw {
            object: core::ptr::null_mut(),
            vtable: table,
        },
    ] {
        // SAFETY: malformed non-present shapes explicitly transfer nothing.
        // The initialized records are readable; their components are never read.
        assert_eq!(unsafe { crate::ComBox::<IUnknown>::try_from_raw(raw) }.unwrap_err(), NC_E_POINTER);
    }
}

/// `ComMut::try_from_raw` rejects incomplete pairs before reading either pointee.
#[test]
fn raw_mutable_borrow_checks_presence_before_interface_metadata() {
    type Borrow<'a> = crate::ComMut<'a, IUnknown>;
    let object = core::ptr::NonNull::<u8>::dangling().as_ptr().cast::<c_void>();
    let table = core::ptr::NonNull::<IUnknownVTable>::dangling().as_ptr();
    // SAFETY: These incomplete shapes supply no borrow and need no readable pointees.
    unsafe {
        assert!(matches!(Borrow::try_from_raw(ComRaw::null()), Err(NC_E_POINTER)));
        assert!(matches!(Borrow::try_from_raw(ComRaw { object, vtable: core::ptr::null() }), Err(NC_E_POINTER)));
        assert!(matches!(
            Borrow::try_from_raw(ComRaw {
                object: core::ptr::null_mut(),
                vtable: table
            }),
            Err(NC_E_POINTER)
        ));
    }
}

/// `ComArc::from_optional_raw` preserves a present pair and takes its strong reference.
#[test]
fn optional_shared_transfer_preserves_the_incoming_view() {
    let (control, observed) = allocation();
    let copied = IUnknownVTable { ..*ROOT };
    let view = ComRaw::<IUnknown> { object: control.cast(), vtable: &copied };
    // SAFETY: This moves the fixture's initial credit with an exact live table.
    let owner = unsafe { crate::ComArc::from_optional_raw(NcRawSharedOwner { view }) }.unwrap();
    assert_eq!(owner.as_raw(), view);
    assert_eq!(owner.com_typeid().guid, super::SHARED_CLASS_TABLE.type_id);
    assert_eq!(unsafe { &*control }.strong_count.load(Ordering::Relaxed), 1);
    drop(owner);
    assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
    assert_eq!(observed.freed.load(Ordering::SeqCst), 1);
}
