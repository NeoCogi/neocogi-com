//! Exact class registrations for a caller-owned persistence registry.

use std::{
    collections::{HashMap, HashSet},
    mem, slice,
};
use neocogi_com_sdk::{
    IUnknown, NcGuid, NcObjectUnknownVTable, NcStatus, lifetime::NcObjectTypeInfo, TypeId, NC_E_ABI_VERSION, NC_E_INVALID_ARG, NC_E_NOT_FOUND,
    NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE, NC_E_POINTER, NC_GUID_NIL,
};
use neocogi_com_sdk::persistence::{
    IPersistableAbi, NcArcReadEntry, NcBoxReadEntry, NcPersistenceConstructors, NcReadArc, NcReadBox,
    schema::{MAX_SCHEMA_BYTES, RegisteredSchema},
};
use neocogi_com_sdk::{__nc_find_interface, ComInterface, NcAbiDigest, NcInterfaceId};

/// One class's checked registration and its particular load callback.
#[derive(Clone, Copy)]
pub(super) struct RegisteredObjectType {
    /// The complete native type information that owns the described class table.
    pub(super) type_info: &'static NcObjectTypeInfo,
    /// The checked canonical schema of the current class.
    pub(super) schema: RegisteredSchema<'static>,
    /// The saved GUID installed in newly constructed owners.
    pub(super) current_type: TypeId,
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

    /// Collects the file's type table from reachable class declarations, before
    /// acquiring any provider object or calling a writer.
    pub(super) fn type_table(&self, root: TypeId, boxed: bool, maximum: usize) -> Result<Vec<TypeId>, NcStatus> {
        self.current(root, boxed)?;
        let mut reached = HashSet::new();
        let mut pending = Vec::new();
        let mut fields = HashSet::new();
        add_type(root, maximum, &mut reached, &mut pending)?;
        let mut next = 0;
        while let Some(&id) = pending.get(next) {
            next += 1;
            self.lookup(id)?.schema.owning_fields(|field| {
                let key = (field.iid, field.signature, field.boxed);
                if fields.contains(&key) {
                    return Ok(());
                }
                fields.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
                fields.insert(key);
                let target = NcInterfaceId::new(field.iid, NcAbiDigest::from_static(field.signature));
                for (&candidate, entry) in &self.entries {
                    if candidate == entry.current_type && entry.matches(field.boxed, &target) {
                        add_type(candidate, maximum, &mut reached, &mut pending)?;
                    }
                }
                Ok(())
            })?;
        }
        pending.sort_unstable_by_key(|id| id.guid.to_uuid_bytes());
        Ok(pending)
    }

    /// Registers exactly one checked constructor and preserves a prior entry on failure.
    ///
    /// # Safety
    /// The provider guarantees the permanent native type information and callback.
    pub(crate) unsafe fn register(&mut self, type_info: *const NcObjectTypeInfo, alias: NcGuid, constructor: RegisteredFactory) -> Result<(), NcStatus> {
        let (key, entry) = unsafe { validate(type_info, alias, constructor) }?;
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
        for NcArcReadEntry { type_info, saved_alias, read } in arcs.iter().copied() {
            let constructor = RegisteredFactory::Arc(read.ok_or(NC_E_POINTER)?);
            let (key, entry) = unsafe { validate(type_info, saved_alias, constructor) }?;
            if self.entries.contains_key(&key) || pending.insert(key, entry).is_some() {
                return Err(NC_E_INVALID_ARG);
            }
        }
        for NcBoxReadEntry { type_info, saved_alias, read } in boxes.iter().copied() {
            let constructor = RegisteredFactory::Box(read.ok_or(NC_E_POINTER)?);
            let (key, entry) = unsafe { validate(type_info, saved_alias, constructor) }?;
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
    /// Matches a field's declared transfer policy and exact signed interface.
    fn matches(self, boxed: bool, requested: &NcInterfaceId) -> bool {
        if matches!(self.constructor, RegisteredFactory::Box(_)) != boxed {
            return false;
        }
        // SAFETY: registration admitted this immutable array and its table identities.
        let tables = unsafe { slice::from_raw_parts(self.type_info.interfaces, self.type_info.interface_count) };
        unsafe { __nc_find_interface(tables, requested) }.is_ok()
    }
}

/// Charges the type limit and reserves both collections before publishing a new type.
fn add_type(id: TypeId, maximum: usize, reached: &mut HashSet<TypeId>, pending: &mut Vec<TypeId>) -> Result<(), NcStatus> {
    if reached.contains(&id) {
        return Ok(());
    }
    if pending.len() >= maximum.min(u32::MAX as usize) {
        return Err(NC_E_OUT_OF_RANGE);
    }
    reached.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
    pending.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
    reached.insert(id);
    pending.push(id);
    Ok(())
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

/// Checks the class's standalone IUnknown, persistence facet and compiled schema.
///
/// # Safety
/// A present type info pointer and its tables obey the native owned object contract.
unsafe fn validate(type_info: *const NcObjectTypeInfo, alias: NcGuid, constructor: RegisteredFactory) -> Result<(TypeId, RegisteredObjectType), NcStatus> {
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
    let schema = RegisteredSchema::validate(bytes, current_type)?;
    let key = if alias == NC_GUID_NIL {
        current_type
    } else if alias == current_type.guid {
        return Err(NC_E_INVALID_ARG);
    } else {
        TypeId { guid: alias }
    };
    Ok((
        key,
        RegisteredObjectType {
            type_info,
            schema,
            current_type,
            constructor,
        },
    ))
}

#[cfg(all(test, not(miri)))]
mod tests {
    use super::*;
    use neocogi_com_sdk::{ComArc, INcBytesAbi, com_object, __ComBoxedInner, __ComSharedInner};
    use neocogi_com_sdk::persistence::{
        IObjectChildren, IObjectChildrenAbi, IObjectChildrenVtblFor, IPersistable, IPersistableVtblFor, ObjectReader, ReadObject, WeakSlot, read_arc_for,
        read_box_for,
    };

    #[com_object(IPersistable, persist = "proof.RegistryRoot")]
    struct Root {
        owners: Option<Vec<ComArc<IObjectChildrenAbi>>>,
        weak: Option<WeakSlot<IUnknown>>,
    }

    #[com_object(interfaces(IPersistable, IObjectChildren), persist = "proof.RegisteredShared")]
    struct ArcChild {
        value: u16,
    }

    #[com_object(interfaces(IPersistable, IObjectChildren), ownership = exclusive, persist = "proof.RegisteredBoxed")]
    struct BoxChild {
        value: u16,
    }

    macro_rules! providers {
        ($($ty:ty),*) => {$(
            impl IPersistable for $ty {
                fn type_id(&self) -> Result<NcGuid, NcStatus> { panic!("registration never calls an object") }
                fn schema_version(&self) -> Result<u32, NcStatus> { panic!("registration never calls an object") }
                fn save_state(&self) -> Result<ComArc<INcBytesAbi>, NcStatus> { panic!("registration never calls an object") }
                fn child_count(&self) -> Result<u32, NcStatus> { panic!("registration never calls an object") }
                fn child(&self, _: u32) -> Result<ComArc<IUnknown>, NcStatus> { panic!("registration never calls an object") }
            }
            impl ReadObject for $ty {
                fn read(_: &mut ObjectReader<'_>) -> Result<Self, NcStatus> { panic!("registration never calls a constructor") }
            }
        )*};
    }
    providers!(Root, ArcChild, BoxChild);

    macro_rules! children {
        ($($ty:ty),*) => {$(
            impl IObjectChildren for $ty {
                fn count(&self) -> Result<u32, NcStatus> { panic!("type collection never calls an object") }
                fn get(&self, _: u32) -> Result<ComArc<IUnknown>, NcStatus> { panic!("type collection never calls an object") }
            }
        )*};
    }
    children!(ArcChild, BoxChild);

    #[test]
    fn exact_type_walk_ignores_weak_fields_aliases_and_wrong_ownership() {
        let mut registry = ConstructorRegistry::default();
        let root = Root::com_typeid();
        let leaf = ArcChild::com_typeid();
        let old = neocogi_com::guid_from_qualified_name("proof.HistoricalLeaf");
        // SAFETY: all type tables and callback shims are generated by the exact class declarations.
        unsafe {
            registry
                .register(__ComSharedInner::<Root>::type_info(), NC_GUID_NIL, RegisteredFactory::Arc(read_arc_for::<Root>))
                .unwrap();
            registry
                .register(
                    __ComSharedInner::<ArcChild>::type_info(),
                    NC_GUID_NIL,
                    RegisteredFactory::Arc(read_arc_for::<ArcChild>),
                )
                .unwrap();
            registry
                .register(__ComSharedInner::<ArcChild>::type_info(), old, RegisteredFactory::Arc(read_arc_for::<ArcChild>))
                .unwrap();
            registry
                .register(
                    __ComBoxedInner::<BoxChild>::type_info(),
                    NC_GUID_NIL,
                    RegisteredFactory::Box(read_box_for::<BoxChild>),
                )
                .unwrap();
        }
        let mut expected = [root, leaf];
        expected.sort_unstable_by_key(|id| id.guid.to_uuid_bytes());
        assert_eq!(registry.type_table(root, false, 2).unwrap(), expected);
        assert_eq!(registry.type_table(root, false, 1), Err(NC_E_OUT_OF_RANGE));
        assert_eq!(registry.type_table(root, true, 2), Err(NC_E_INVALID_ARG));
        assert_eq!(registry.type_table(TypeId { guid: old }, false, 2), Err(NC_E_INVALID_ARG));
        assert_eq!(registry.lookup(TypeId { guid: old }).unwrap().current_type, leaf);
        let wrong_signature = NcInterfaceId::new(IObjectChildrenAbi::IID, NcAbiDigest::from_static(&[0; 32]));
        assert!(!registry.lookup(leaf).unwrap().matches(false, &wrong_signature));
        let _ = (
            Root::write_fields,
            Root::read_fields,
            ArcChild::write_fields,
            ArcChild::read_fields,
            BoxChild::write_fields,
            BoxChild::read_fields,
        );
    }

    #[test]
    fn an_invalid_native_batch_publishes_no_entries_through_the_host_table() {
        let runtime = crate::initialize_runtime();
        let mut registry = neocogi_com_sdk::persistence::ObjectFactoryRegistry::new(&runtime).unwrap();
        let plugin = neocogi_com::guid_from_qualified_name("proof.LinkedProvider");
        let arc = NcArcReadEntry {
            type_info: __ComSharedInner::<ArcChild>::type_info(),
            saved_alias: NC_GUID_NIL,
            read: Some(read_arc_for::<ArcChild>),
        };
        let mut boxed = NcBoxReadEntry {
            type_info: __ComBoxedInner::<BoxChild>::type_info(),
            saved_alias: NC_GUID_NIL,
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
            iid: IUnknown::IID,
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
            unsafe { validate(&invalid_digest, NC_GUID_NIL, RegisteredFactory::Arc(read_arc_for::<ArcChild>)) },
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
            let result = unsafe { registry.register(&bad, NC_GUID_NIL, RegisteredFactory::Arc(read_arc_for::<ArcChild>)) };
            assert_eq!(result, Err(NC_E_INVALID_ARG));
            assert!(registry.entries.is_empty());
        }
    }
}
