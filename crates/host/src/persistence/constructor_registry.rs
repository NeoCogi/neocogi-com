//! Exact class registrations for a caller-owned persistence registry.

use std::{
    collections::{HashMap, HashSet},
    mem, slice,
};
use neocogi_com_sdk::{
    IUnknown, NcGuid, NcObjectUnknownVTable, NcStatus, lifetime::NcObjectTypeInfo, TypeId, NC_E_ABI_VERSION, NC_E_INVALID_ARG, NC_E_NOINTERFACE,
    NC_E_NOT_FOUND, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE, NC_E_POINTER, NC_GUID_NIL,
};
use neocogi_com_sdk::persistence::{
    IPersistableAbi, NcArcReadEntry, NcBoxReadEntry, NcPersistenceConstructors, NcReadArc, NcReadBox,
    schema::{MAX_SCHEMA_BYTES, RegisteredSchema},
};
use neocogi_com_sdk::{__nc_find_interface, ComInterface};

/// One class's checked registration and its particular load callback.
#[derive(Clone, Copy)]
pub(super) struct RegisteredObjectType {
    /// The complete native type information that owns the described class table.
    pub(super) type_info: &'static NcObjectTypeInfo,
    /// The saved GUID installed in newly constructed owners.
    pub(super) current_type: TypeId,
    /// Validated input shape selected by the file GUID, possibly historical.
    pub(crate) input_schema: RegisteredSchema<'static>,
    /// The selected callback and its transfer policy.
    pub(super) constructor: RegisteredFactory,
}

/// Ownership policy established by a constructor's declared result slot.
#[derive(Clone, Copy)]
pub(crate) enum RegisteredFactory {
    /// Callback transfers one strong reference.
    Arc(NcReadArc),
    /// Callback transfers the unique boxed owner.
    Box(NcReadBox),
}

/// A call-scoped registration row. Choosing a variant fixes the result slot
/// and its ownership contract before inspecting any supplied class metadata.
enum Row<'a> {
    /// The reader must return a shared owner.
    Arc(&'a NcArcReadEntry),
    /// The reader must return one exclusive owner.
    Box(&'a NcBoxReadEntry),
}

/// Native entries admitted for this operation context, including load-only aliases.
#[derive(Default)]
pub(crate) struct ConstructorRegistry {
    entries: HashMap<TypeId, RegisteredObjectType>,
}

impl ConstructorRegistry {
    /// Selects the exact entry of a file's type GUID, including load aliases.
    pub(super) fn lookup(&self, id: TypeId) -> Result<RegisteredObjectType, NcStatus> {
        self.entries.get(&id).copied().ok_or(NC_E_NOT_FOUND)
    }

    /// Selects a current entry for its declared transfer policy during save.
    pub(super) fn current(&self, id: TypeId, boxed: bool) -> Result<RegisteredObjectType, NcStatus> {
        let entry = self.lookup(id)?;
        if entry.current_type != id || matches!(entry.constructor, RegisteredFactory::Box(_)) != boxed {
            return Err(NC_E_INVALID_ARG);
        }
        Ok(entry)
    }

    /// Admits one shared row through the same validator as a native batch.
    ///
    /// # Safety
    /// The row is readable for this call. Its metadata and code stay live
    /// throughout the registration, including any historical schema.
    pub(crate) unsafe fn register_arc(&mut self, row: *const NcArcReadEntry) -> Result<(), NcStatus> {
        // SAFETY: The producer supplies the readable row and its permanent dependencies.
        unsafe { self.register(Row::Arc(&checked_slice(row, 1)?[0])) }
    }

    /// Admits one exclusive row through the same validator as a native batch.
    ///
    /// # Safety
    /// The row is readable for this call. Its metadata and code stay live
    /// throughout the registration, including any historical schema.
    pub(crate) unsafe fn register_box(&mut self, row: *const NcBoxReadEntry) -> Result<(), NcStatus> {
        // SAFETY: The producer supplies the readable row and its permanent dependencies.
        unsafe { self.register(Row::Box(&checked_slice(row, 1)?[0])) }
    }

    /// Publishes one checked registration while preserving any prior entry on failure.
    ///
    /// # Safety
    /// All class and schema backing and the callback obey the row's lifetime contract.
    unsafe fn register(&mut self, row: Row<'_>) -> Result<(), NcStatus> {
        // SAFETY: The registration caller supplies the row's retained backing.
        let (key, entry) = unsafe { validate(row) }?;
        if self.entries.contains_key(&key) {
            return Err(NC_E_INVALID_ARG);
        }
        self.entries.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        self.entries.insert(key, entry);
        Ok(())
    }

    /// Admits a whole native provider table before mutating the caller's registry.
    ///
    /// # Safety
    /// The provider keeps its readable sized table, arrays, classes and callbacks
    /// valid for their native lifetimes. An optional plugin GUID selects the issuing provider.
    pub(crate) unsafe fn import(&mut self, table: *const NcPersistenceConstructors, plugin: Option<NcGuid>) -> Result<(), NcStatus> {
        // SAFETY: a present provider table starts with a readable size word.
        if unsafe { checked_slice(table.cast::<usize>(), 1) }?[0] < mem::size_of::<NcPersistenceConstructors>() {
            return Err(NC_E_ABI_VERSION);
        }
        // SAFETY: the provider promises the checked prefix is readable and initialized.
        let table = &unsafe { checked_slice(table, 1) }?[0];
        if plugin.is_some_and(|expected| expected != table.plugin_id) {
            return Err(NC_E_INVALID_ARG);
        }
        let arcs = unsafe { checked_slice(table.arcs, table.arc_count) }?;
        let boxes = unsafe { checked_slice(table.boxes, table.box_count) }?;
        let count = arcs.len().checked_add(boxes.len()).ok_or(NC_E_OUT_OF_RANGE)?;
        let mut pending = HashMap::new();
        pending.try_reserve(count).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        for row in arcs.iter().map(Row::Arc).chain(boxes.iter().map(Row::Box)) {
            // SAFETY: Imported rows promise the same backing lifetime as direct registration.
            let (key, entry) = unsafe { validate(row) }?;
            if self.entries.contains_key(&key) || pending.insert(key, entry).is_some() {
                return Err(NC_E_INVALID_ARG);
            }
        }
        self.entries.try_reserve(count).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        self.entries.extend(pending);
        Ok(())
    }
}

impl RegisteredObjectType {
    /// Checks a reference in the input document against the exact interface
    /// the selected reader must supply, before constructing the target.
    pub(crate) fn require_interface(&self, iid: NcGuid, digest: &[u8; 32]) -> Result<(), NcStatus> {
        // SAFETY: Admission checked the immutable table array and each signed identity.
        let tables = unsafe { slice::from_raw_parts(self.type_info.interfaces, self.type_info.interface_count) };
        for &table in tables {
            // SAFETY: Registration keeps the catalog and signature bytes readable.
            let identity = unsafe { &*(*table).interface_id };
            if identity.iid == iid {
                return if unsafe { identity.abi_signature.as_digest() } == Some(digest) {
                    Ok(())
                } else {
                    Err(NC_E_ABI_VERSION)
                };
            }
        }
        Err(NC_E_NOINTERFACE)
    }

    /// Checks the allocating class against this reader's admitted current class.
    /// Expected signed facets are checked in registration order before extras.
    /// Separate implementations may publish equivalent catalogs at different addresses.
    ///
    /// # Safety
    /// A live owner keeps `actual`, its extended slot-zero class table and its
    /// immutable catalog of distinct, readable signed interfaces valid.
    pub(super) unsafe fn verify_class(self, actual: &NcObjectTypeInfo) -> Result<(), NcStatus> {
        if core::ptr::eq(self.type_info, actual) {
            return Ok(());
        }
        // SAFETY: The owner supplies its extended class table in slot zero.
        if unsafe { actual.class_table() }.type_id != self.current_type.guid {
            return Err(NC_E_INVALID_ARG);
        }
        // SAFETY: Registration admitted the expected catalog. The caller
        // supplies the live allocation's readable immutable catalog.
        let expected = unsafe { slice::from_raw_parts(self.type_info.interfaces, self.type_info.interface_count) };
        let actual = unsafe { slice::from_raw_parts(actual.interfaces, actual.interface_count) };
        for &table in expected {
            // SAFETY: The admitted entry has a live prefix and signed identity.
            let identity = unsafe { &*(*table).interface_id };
            unsafe { __nc_find_interface(actual, identity) }?;
        }
        if actual.len() != expected.len() {
            return Err(NC_E_INVALID_ARG);
        }
        Ok(())
    }
}

/// Checks native slice shape and extents before borrowing provider-owned storage.
///
/// # Safety
/// A correctly shaped nonempty array has initialized immutable backing for
/// the entire returned lifetime.
unsafe fn checked_slice<'a, T>(data: *const T, count: usize) -> Result<&'a [T], NcStatus> {
    if count == 0 {
        return Ok(&[]);
    }
    if data.is_null() || !data.is_aligned() {
        return Err(NC_E_POINTER);
    }
    let bytes = count.checked_mul(mem::size_of::<T>()).ok_or(NC_E_OUT_OF_RANGE)?;
    if bytes > isize::MAX as usize || data.addr().checked_add(bytes).is_none() {
        return Err(NC_E_OUT_OF_RANGE);
    }
    // SAFETY: Correct shape was checked and the provider backs the declared array.
    Ok(unsafe { slice::from_raw_parts(data, count) })
}

/// Validates the current class and chooses the schema used to read the file.
/// The current class remains authoritative for all returned owners.
///
/// # Safety
/// The provider backs readable native class metadata and any nonempty
/// historical schema with immutable storage for the registered lifetime.
unsafe fn validate(row: Row<'_>) -> Result<(TypeId, RegisteredObjectType), NcStatus> {
    let (type_info, alias, input, length, constructor) = match row {
        Row::Arc(row) => (
            row.type_info,
            row.saved_alias,
            row.input_schema,
            row.input_schema_len,
            RegisteredFactory::Arc(row.read.ok_or(NC_E_POINTER)?),
        ),
        Row::Box(row) => (
            row.type_info,
            row.saved_alias,
            row.input_schema,
            row.input_schema_len,
            RegisteredFactory::Box(row.read.ok_or(NC_E_POINTER)?),
        ),
    };
    // SAFETY: the provider keeps the exact immutable owned object metadata live.
    let type_info = &unsafe { checked_slice(type_info, 1) }?[0];
    let tables = unsafe { checked_slice(type_info.interfaces, type_info.interface_count) }?;
    let mut iids = HashSet::new();
    for &table in tables {
        // SAFETY: a present aligned table has a readable IUnknown prefix.
        let prefix = &unsafe { checked_slice(table, 1) }?[0];
        // SAFETY: a present aligned identity has the public read-only native layout.
        let identity = &unsafe { checked_slice(prefix.interface_id, 1) }?[0];
        if identity.abi_signature.is_empty() {
            return Err(NC_E_ABI_VERSION);
        }
        if !identity.abi_signature.has_nonwrapping_extent() {
            return Err(NC_E_OUT_OF_RANGE);
        }
        if identity.iid == NC_GUID_NIL || iids.contains(&identity.iid) {
            return Err(NC_E_INVALID_ARG);
        }
        iids.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        iids.insert(identity.iid);
    }
    let first = *tables.first().ok_or(NC_E_INVALID_ARG)?;
    // SAFETY: the provider supplies the advertised interface table array.
    unsafe { __nc_find_interface(slice::from_ref(&first), &IUnknown::INTERFACE_ID) }?;
    unsafe { __nc_find_interface(tables, &IPersistableAbi::INTERFACE_ID) }?;
    // SAFETY: the first owned class table is published with the extended layout.
    let table = &unsafe { checked_slice(first.cast::<NcObjectUnknownVTable>(), 1) }?[0];
    if table.schema_len > MAX_SCHEMA_BYTES {
        return Err(NC_E_OUT_OF_RANGE);
    }
    let bytes = unsafe { checked_slice(table.schema, table.schema_len) }?;
    let current_type = TypeId { guid: table.type_id };
    let current_schema = RegisteredSchema::validate(bytes, current_type)?;
    let key = if alias == NC_GUID_NIL {
        current_type
    } else if alias == current_type.guid {
        return Err(NC_E_INVALID_ARG);
    } else {
        TypeId { guid: alias }
    };
    // Omitting the schema explicitly promises the current field shape, even
    // for a load-only alias. Changed historical shapes must match their own GUID.
    let input_schema = if length == 0 {
        if !input.is_null() {
            return Err(NC_E_INVALID_ARG);
        }
        current_schema
    } else {
        if alias == NC_GUID_NIL {
            return Err(NC_E_INVALID_ARG);
        }
        if length > MAX_SCHEMA_BYTES {
            return Err(NC_E_OUT_OF_RANGE);
        }
        // SAFETY: The provider keeps the checked historical bytes live like the class table.
        let historical = unsafe { checked_slice(input, length) }?;
        RegisteredSchema::validate(historical, key)?
    };
    Ok((
        key,
        RegisteredObjectType {
            input_schema,
            type_info,
            current_type,
            constructor,
        },
    ))
}

#[cfg(all(test, not(miri)))]
mod tests {
    use super::*;
    use neocogi_com_sdk::{ComObject, NcAbiDigest, NcInterfaceId, SharedBorrow, com_object, __ComBoxedInner, __ComSharedInner};
    use neocogi_com_sdk::persistence::{
        IPersistable, IWeakAssignment, IWeakAssignmentAbi, IWeakAssignmentVtblFor, ObjectReader, ReadObject, read_arc_for, read_box_for,
    };

    #[com_object(persist = "proof.RegistryRoot")]
    struct Root {}

    #[com_object(IWeakAssignment, persist = "proof.RegisteredShared")]
    struct ArcChild {}

    #[com_object(IWeakAssignment, ownership = exclusive, persist = "proof.RegisteredBoxed")]
    struct BoxChild {}

    macro_rules! providers {
        ($($ty:ty),*) => {$(
            impl ReadObject for $ty {
                fn read(_: &mut ObjectReader<'_>) -> Result<Self, NcStatus> { panic!("registration never calls a constructor") }
            }
        )*};
    }
    providers!(Root, ArcChild, BoxChild);

    macro_rules! implement_assignment {
        ($($ty:ty),*) => {$(
            impl IWeakAssignment for $ty {
                fn assign(&self, _: SharedBorrow<'_, IUnknown>) -> Result<(), NcStatus> {
                    panic!("registration never calls an object")
                }
            }
        )*};
    }
    implement_assignment!(ArcChild, BoxChild);

    /// Builds a row backed by generated permanent class tables.
    fn arc_row(info: *const NcObjectTypeInfo, alias: NcGuid) -> NcArcReadEntry {
        NcArcReadEntry {
            type_info: info,
            saved_alias: alias,
            input_schema: core::ptr::null(),
            input_schema_len: 0,
            read: Some(read_arc_for::<ArcChild>),
        }
    }

    #[test]
    fn exact_catalog_matches_by_value_and_checks_required_facets_before_extras() {
        use neocogi_com_sdk::{IUnknownVTable, NC_E_NOINTERFACE, guid_from_qualified_name};

        let original = __ComSharedInner::<ArcChild>::type_info();
        let mut registry = ConstructorRegistry::default();
        // SAFETY: The generated descriptor and reader remain live for registration and use.
        unsafe { registry.register_arc(&arc_row(original, NC_GUID_NIL)) }.unwrap();
        let entry = registry.current(ArcChild::com_typeid(), false).unwrap();
        // SAFETY: The generated class publishes a nonempty array of exact tables.
        let tables = unsafe { slice::from_raw_parts(original.interfaces, original.interface_count) };
        let first = tables[0];
        let persist = unsafe { __nc_find_interface(tables, &IPersistableAbi::INTERFACE_ID) }.unwrap();
        let assignment = unsafe { __nc_find_interface(tables, &IWeakAssignmentAbi::INTERFACE_ID) }.unwrap();
        static STALE: NcInterfaceId = NcInterfaceId::new(IWeakAssignmentAbi::INTERFACE_ID.iid, NcAbiDigest::from_static(&[0; 32]));
        static EXTRA: NcInterfaceId = NcInterfaceId::new(guid_from_qualified_name("proof.ExtraCatalogFacet"), NcAbiDigest::from_static(&[1; 32]));
        // SAFETY: Generated identity holds the exact static assignment digest.
        let digest = unsafe { IWeakAssignmentAbi::INTERFACE_ID.abi_signature.as_digest() }.unwrap();
        assert_eq!(entry.require_interface(IWeakAssignmentAbi::INTERFACE_ID.iid, digest), Ok(()));
        assert_eq!(entry.require_interface(STALE.iid, &[0; 32]), Err(NC_E_ABI_VERSION));
        assert_eq!(entry.require_interface(EXTRA.iid, digest), Err(NC_E_NOINTERFACE));
        let stale = IWeakAssignmentVtblFor::<ArcChild>::with_identity(&STALE);
        let extra = IUnknownVTable { interface_id: &EXTRA };
        let verify = |tables: &[*const IUnknownVTable]| {
            let actual = NcObjectTypeInfo {
                destroy_value: original.destroy_value,
                deallocate: original.deallocate,
                interfaces: tables.as_ptr(),
                interface_count: tables.len(),
            };
            // SAFETY: Every proposal has the genuine class at slot zero and
            // distinct readable signed facets. The verifier only reads metadata.
            unsafe { entry.verify_class(&actual) }
        };
        // Deliberately swap the two non-root entries from the admitted order.
        let mut reversed = [first, tables[2], tables[1]];
        assert_eq!(verify(&reversed), Ok(()));
        // An equivalent table at a different address also advertises the same contract.
        let alternate = IWeakAssignmentVtblFor::<ArcChild>::with_identity(&IWeakAssignmentAbi::INTERFACE_ID);
        let index = reversed.iter().position(|&table| table == assignment).unwrap();
        reversed[index] = core::ptr::from_ref(&alternate).cast();
        assert_eq!(verify(&reversed), Ok(()));
        assert_eq!(verify(&[first, persist]), Err(NC_E_NOINTERFACE));
        assert_eq!(verify(&[first, persist, assignment, &extra]), Err(NC_E_INVALID_ARG));
        assert_eq!(verify(&[first, persist, core::ptr::from_ref(&stale).cast(), &extra]), Err(NC_E_ABI_VERSION));
    }

    #[test]
    fn a_load_alias_selects_its_reader_but_cannot_admit_a_live_class() {
        let mut registry = ConstructorRegistry::default();
        let class = ArcChild::com_typeid();
        let alias = TypeId {
            guid: neocogi_com::guid_from_qualified_name("proof.HistoricalLeaf"),
        };
        // SAFETY: The generated table and reader stay live through both registrations.
        unsafe {
            let info = __ComSharedInner::<ArcChild>::type_info();
            registry.register_arc(&arc_row(info, NC_GUID_NIL)).unwrap();
            registry.register_arc(&arc_row(info, alias.guid)).unwrap();
        }
        assert!(registry.current(class, false).is_ok());
        assert!(matches!(registry.current(class, true), Err(NC_E_INVALID_ARG)));
        assert!(matches!(registry.current(alias, false), Err(NC_E_INVALID_ARG)));
        let historical = registry.lookup(alias).unwrap();
        assert_eq!(historical.current_type, class);
        assert_eq!(historical.input_schema.bytes(), registry.lookup(class).unwrap().input_schema.bytes());
    }

    #[test]
    fn historical_schema_is_checked_before_any_registration_is_published() {
        let mut registry = ConstructorRegistry::default();
        let old = Root::UNKNOWN_VTABLE;
        let current = ArcChild::UNKNOWN_VTABLE;
        let valid = NcArcReadEntry {
            input_schema: old.schema,
            input_schema_len: old.schema_len,
            ..arc_row(__ComSharedInner::<ArcChild>::type_info(), old.type_id)
        };
        let null = core::ptr::null();
        for (row, status) in [
            (NcArcReadEntry { saved_alias: NC_GUID_NIL, ..valid }, NC_E_INVALID_ARG),
            (NcArcReadEntry { saved_alias: current.type_id, ..valid }, NC_E_INVALID_ARG),
            (NcArcReadEntry { input_schema: null, ..valid }, NC_E_POINTER),
            (NcArcReadEntry { input_schema_len: 0, ..valid }, NC_E_INVALID_ARG),
            (NcArcReadEntry { input_schema_len: 1, ..valid }, NC_E_INVALID_ARG),
            (
                NcArcReadEntry {
                    input_schema: current.schema,
                    input_schema_len: current.schema_len,
                    ..valid
                },
                NC_E_INVALID_ARG,
            ),
            (
                NcArcReadEntry {
                    input_schema_len: MAX_SCHEMA_BYTES + 1,
                    ..valid
                },
                NC_E_OUT_OF_RANGE,
            ),
            (NcArcReadEntry { read: None, ..valid }, NC_E_POINTER),
        ] {
            // SAFETY: The generated schemas are permanent. Lengths beyond the
            // admission limit are rejected before borrowing the proposed slice.
            assert_eq!(unsafe { registry.register_arc(&row) }, Err(status));
            assert!(registry.entries.is_empty());
        }
        // SAFETY: Both schemas and the reader have static backing.
        unsafe { registry.register_arc(&valid) }.unwrap();
        let entry = registry.lookup(Root::com_typeid()).unwrap();
        assert_eq!(entry.current_type, ArcChild::com_typeid());
        assert_eq!(entry.input_schema.bytes().as_ptr(), old.schema);
        assert_eq!(entry.input_schema.bytes().len(), old.schema_len);
        assert!(matches!(registry.current(Root::com_typeid(), false), Err(NC_E_INVALID_ARG)));
        // SAFETY: The same live backing is valid for this duplicate proposal.
        assert_eq!(unsafe { registry.register_arc(&valid) }, Err(NC_E_INVALID_ARG));
    }

    #[test]
    fn boxed_migration_retains_the_old_schema_and_current_catalog() {
        let old = Root::UNKNOWN_VTABLE;
        let row = NcBoxReadEntry {
            type_info: __ComBoxedInner::<BoxChild>::type_info(),
            saved_alias: old.type_id,
            input_schema: old.schema,
            input_schema_len: old.schema_len,
            read: Some(read_box_for::<BoxChild>),
        };
        let mut registry = ConstructorRegistry::default();
        // SAFETY: The row is temporary and all referenced storage is static.
        unsafe { registry.register_box(&row) }.unwrap();
        let entry = registry.lookup(Root::com_typeid()).unwrap();
        assert_eq!(entry.current_type, BoxChild::com_typeid());
        assert_eq!(entry.input_schema.bytes().as_ptr(), old.schema);
        assert!(matches!(entry.constructor, RegisteredFactory::Box(_)));
        // SAFETY: Generated identities always refer to immutable static digests.
        let identity = IWeakAssignmentAbi::INTERFACE_ID;
        let digest = unsafe { identity.abi_signature.as_digest() }.unwrap();
        assert_eq!(entry.require_interface(identity.iid, digest), Ok(()));
    }

    #[test]
    fn an_invalid_native_batch_publishes_no_entries_through_the_host_table() {
        let runtime = crate::initialize_runtime();
        let mut registry = neocogi_com_sdk::persistence::ObjectFactoryRegistry::new(&runtime).unwrap();
        let plugin = neocogi_com::guid_from_qualified_name("proof.LinkedProvider");
        let arc = arc_row(__ComSharedInner::<ArcChild>::type_info(), NC_GUID_NIL);
        let mut boxed = NcBoxReadEntry {
            type_info: __ComBoxedInner::<BoxChild>::type_info(),
            saved_alias: NC_GUID_NIL,
            input_schema: core::ptr::null(),
            input_schema_len: 0,
            read: None,
        };
        // SAFETY: the table and arrays are readable during admission, and the callbacks
        // and type info referred to by an accepted entry have process lifetime.
        unsafe {
            let provider = |boxed: &NcBoxReadEntry| NcPersistenceConstructors {
                size: mem::size_of::<NcPersistenceConstructors>(),
                plugin_id: plugin,
                arcs: &arc,
                arc_count: 1,
                boxes: boxed,
                box_count: 1,
            };
            assert_eq!(registry.import_static(&provider(&boxed)), Err(NC_E_POINTER));
            boxed.read = Some(read_box_for::<BoxChild>);
            registry.import_static(&provider(&boxed)).unwrap();
            assert_eq!(registry.register_arc::<ArcChild>(), Err(NC_E_INVALID_ARG));
            assert_eq!(registry.register_box::<BoxChild>(), Err(NC_E_INVALID_ARG));
        }
        registry.register_arc::<Root>().unwrap();
    }

    #[test]
    fn wrapping_native_extents_and_invalid_class_iids_fail_before_publication() {
        let wrapping = core::ptr::without_provenance::<u8>(usize::MAX);
        // SAFETY: the impossible address extent is rejected before any array borrow.
        assert_eq!(unsafe { checked_slice(wrapping, 2) }.err(), Some(NC_E_OUT_OF_RANGE));

        // The C producer stores a pointer for NcAbiDigest in the identity record.
        #[repr(C)]
        struct NativeIdentity {
            iid: NcGuid,
            digest: *const [u8; NcAbiDigest::SHA256_LEN],
        }
        let invalid = NativeIdentity {
            iid: IUnknown::INTERFACE_ID.iid,
            digest: core::ptr::without_provenance(usize::MAX),
        };
        let invalid_prefix = neocogi_com_sdk::IUnknownVTable {
            interface_id: core::ptr::from_ref(&invalid).cast(),
        };
        let invalid_tables = [core::ptr::from_ref(&invalid_prefix)];
        let original = __ComSharedInner::<ArcChild>::type_info();
        let invalid_digest = NcObjectTypeInfo {
            destroy_value: original.destroy_value,
            deallocate: original.deallocate,
            interfaces: invalid_tables.as_ptr(),
            interface_count: invalid_tables.len(),
        };
        // SAFETY: The surrounding native records are valid and readable. The
        // required digest's impossible extent is rejected before reading bytes.
        assert!(matches!(
            unsafe { validate(Row::Arc(&arc_row(&invalid_digest, NC_GUID_NIL))) },
            Err(NC_E_OUT_OF_RANGE)
        ));

        static NIL: neocogi_com_sdk::IUnknownVTable = neocogi_com_sdk::IUnknownVTable {
            interface_id: &NcInterfaceId::new(NC_GUID_NIL, NcAbiDigest::from_static(&[4; 32])),
        };
        let tables = <ArcChild as neocogi_com_sdk::ComObject>::VTABLES;
        for extra in [tables[1], &NIL as *const _] {
            let bad_tables = [tables[0], tables[1], extra];
            let bad = NcObjectTypeInfo {
                destroy_value: original.destroy_value,
                deallocate: original.deallocate,
                interfaces: bad_tables.as_ptr(),
                interface_count: bad_tables.len(),
            };
            let mut registry = ConstructorRegistry::default();
            // SAFETY: the supplied prefixes and array are readable through validation,
            // which rejects their invalid IID before committing any borrowed metadata.
            let result = unsafe { registry.register_arc(&arc_row(&bad, NC_GUID_NIL)) };
            assert_eq!(result, Err(NC_E_INVALID_ARG));
            assert!(registry.entries.is_empty());
        }
    }
}
