//! Self-contained plugin descriptors and typed factory acquisition.
//!
//! A plugin carries the exact interface identity of its host-supplied factory.
//! Compatibility is checked when that factory is requested; no runtime module
//! graph or contract-library ownership participates in registration. Object construction after
//! bootstrap occurs only through typed factory methods; no class table or erased
//! constructor frame is present in this ABI.

use crate::{
    NC_COM_ABI_MAGIC, NC_COM_ABI_VERSION, NC_E_ABI_VERSION, NC_E_INVALID_ARG, NC_E_POINTER, NC_OK, NcFactoryResult, NcHostApi, NcInterfaceId, NcGuid,
    NcPluginDependencyDescriptor, NcStaticUtf8, NcStatus, guid_from_qualified_name, validate_qualified_name, validate_version_text,
};

/// Stable native getter symbol. Its C signature and the descriptor header
/// remain readable across native ABI versions.
pub const NC_GET_PLUGIN_DESCRIPTOR_SYMBOL: &str = "nc_get_plugin_descriptor";

/// Fixed bootstrap operation that transfers one owned root factory reference.
///
/// Acquisition may construct a factory or retain an existing instance. Each
/// successful call transfers one owner; the runtime promises no singleton or
/// identity reuse between calls. Product construction remains on typed methods.
///
/// # Safety
///
/// The issuer supplies a complete host graph previously checked at independent
/// ingress with [`crate::validate_host_api`], or constructed by the host itself.
/// Supported tables and callback code remain immutable for process/Wasm-instance
/// lifetime and belong to one coherent host supporting concurrent entrypoints.
/// Caller-owned contexts keep their operation-specific thread/borrow rules.
/// The callback runs on this host without further graph validation. It initializes
/// the selected return arm and transfers one shared owner only for nonnegative
/// status. A handwritten bootstrap checks any raw proposal before publishing it.
/// The exact signed interface determines the minimum threading contract.
/// Calls may run concurrently. If separate local acquisitions return the same
/// allocation, the implementation must support the overlapping uses it grants.
/// The callback must not unwind through the C boundary.
pub type NcAcquirePluginFactory = unsafe extern "C" fn(host: *const NcHostApi) -> NcFactoryResult;

/// Implementation-authored registration input containing metadata and one root factory.
///
/// The plugin publishes its identity, release version, hard plugin dependencies,
/// exact signed factory interface contract and acquisition function. The runtime
/// validates this record without acquiring a factory. Registration retains the
/// descriptor; it does not take ownership of the implementation's storage.
///
/// This record and all reachable text, tables, signature bytes and bootstrap code
/// must remain immutable and live while used. Static registration requires process
/// lifetime storage; dynamic registration keeps the exporting library pinned.
/// A copied record copies pointers only and does not retain a library.
///
/// [`crate::NcPluginInfo`] is the runtime-produced lookup/enumeration output. It
/// includes the issued registration and its provenance. Neither
/// reading that output nor inspecting this descriptor transfers a COM reference.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NcPluginDescriptor {
    /// Permanent `NCBA` header marker, checked before reading the native ABI version.
    pub abi_magic: u32,
    /// Native ABI version, checked before reading plugin metadata.
    pub abi_version: u32,
    /// Stable plugin identity derived from `qualified_name`.
    pub plugin_id: NcGuid,
    /// Normative qualified plugin name.
    pub qualified_name: NcStaticUtf8,
    /// Static plugin version text.
    pub plugin_version: NcStaticUtf8,
    /// Number of hard plugin dependency IDs.
    pub dependency_count: u32,
    /// Pointer to `dependency_count` distinct dependency records.
    pub dependencies: *const NcPluginDependencyDescriptor,
    /// Exact IID and transitive ABI signature expected from the root factory.
    pub root_factory: NcInterfaceId,
    /// Fixed bootstrap supplied with access to the acquiring host.
    pub acquire: Option<NcAcquirePluginFactory>,
}

// SAFETY: Descriptor use requires an immutable reachable metadata graph. The
// acquisition pointer is code in the library that owns the descriptor; sharing
// the record does not upgrade the factory's declared threading capability.
unsafe impl Sync for NcPluginDescriptor {}

impl NcPluginDescriptor {
    /// Borrows hard plugin dependencies after checking pointer/count shape.
    ///
    /// # Safety
    ///
    /// The descriptor and dependency table must remain readable for the
    /// returned lifetime.
    pub unsafe fn dependencies<'a>(&self) -> Result<&'a [NcPluginDependencyDescriptor], NcStatus> {
        // SAFETY: The caller supplies the backing lifetime; the helper checks
        // null/count shape before constructing a slice.
        unsafe { descriptor_slice(self.dependencies, self.dependency_count) }
    }
}

/// Getter exported by one plugin shared library.
///
/// The symbol and C signature are fixed across native ABI versions. A successful
/// getter provides immutable metadata beginning with the native ABI header.
/// Null output returns [`NC_E_POINTER`]. Generated implementations write their
/// compile-time-checked descriptor directly to a usable slot. A handwritten
/// getter performing fallible work clears the slot first and leaves it null
/// on failure. Discovery validates the returned graph at the loader boundary.
///
/// # Safety
///
/// `out` must be null or aligned and writable for one descriptor pointer. On
/// success it receives immutable metadata, including all reachable text, tables,
/// signatures and bootstrap code, valid while the exporting library is mapped.
/// The getter must not unwind through the C boundary.
pub type NcGetPluginDescriptor = unsafe extern "C" fn(out: *mut *const NcPluginDescriptor) -> NcStatus;

/// Validates one complete plugin descriptor without allocation.
///
/// This pass validates metadata only and never invokes plugin acquisition. The
/// caller can therefore inspect or register a plugin without constructing it.
///
/// # Safety
///
/// `plugin` must be null or supply an aligned, readable leading `u32`. If it
/// matches [`NC_COM_ABI_MAGIC`], the following `u32` version must be readable
/// too. For the current version, the complete aligned record, its tables,
/// strings and any present 32-byte digests must be readable for this call.
pub unsafe fn validate_plugin_descriptor(plugin: *const NcPluginDescriptor) -> NcStatus {
    if plugin.is_null() {
        return NC_E_POINTER;
    }
    // SAFETY: The caller grants the first word before the header is recognized.
    if unsafe { plugin.cast::<u32>().read() } != NC_COM_ABI_MAGIC {
        return NC_E_ABI_VERSION;
    }
    // SAFETY: The permanent marker grants the version field at its fixed offset.
    if unsafe { (&raw const (*plugin).abi_version).read() } != NC_COM_ABI_VERSION {
        return NC_E_ABI_VERSION;
    }
    // SAFETY: The supported version grants the complete record and valid backing.
    let plugin = unsafe { &*plugin };
    // SAFETY: The caller guarantees both static text views remain readable.
    let Ok(name) = (unsafe { plugin.qualified_name.as_str() }) else {
        return NC_E_INVALID_ARG;
    };
    // SAFETY: The caller guarantees both static text views remain readable.
    let Ok(version) = (unsafe { plugin.plugin_version.as_str() }) else {
        return NC_E_INVALID_ARG;
    };
    if validate_qualified_name(name).is_err()
        || validate_version_text(version).is_err()
        || plugin.plugin_id != guid_from_qualified_name(name)
        || plugin.root_factory.iid.is_nil()
        || plugin.root_factory.abi_signature.is_empty()
        || plugin.acquire.is_none()
    {
        return NC_E_INVALID_ARG;
    }
    // SAFETY: The caller guarantees the dependency table lifetime for this validation.
    let dependencies = match unsafe { plugin.dependencies() } {
        Ok(dependencies) => dependencies,
        Err(status) => return status,
    };
    if dependency_error(plugin.plugin_id, dependencies).is_some() {
        return NC_E_INVALID_ARG;
    }
    NC_OK
}

/// A defect in the list of resolved hard dependency identities.
enum DependencyError {
    /// Dependencies identify concrete plugins.
    Nil,
    /// A plugin cannot require its own registration before it is registered.
    SelfReference,
    /// A single implementation ID was required at two positions.
    Duplicate,
}

/// Both generated and dynamically discovered metadata use resolved GUID values.
const fn dependency_error(plugin: NcGuid, dependencies: &[NcPluginDependencyDescriptor]) -> Option<DependencyError> {
    let mut index = 0;
    while index < dependencies.len() {
        let id = dependencies[index].plugin_id;
        if id.is_nil() {
            return Some(DependencyError::Nil);
        }
        if id.const_eq(plugin) {
            return Some(DependencyError::SelfReference);
        }
        let mut previous = 0;
        while previous < index {
            if id.const_eq(dependencies[previous].plugin_id) {
                return Some(DependencyError::Duplicate);
            }
            previous += 1;
        }
        index += 1;
    }
    None
}

/// Checks resolved values from a generated descriptor while compiling the implementation.
#[doc(hidden)]
pub const fn __nc_check_plugin_contract(plugin: NcGuid, root: NcInterfaceId, dependencies: &[NcPluginDependencyDescriptor]) {
    assert!(!root.iid.is_nil() && !root.abi_signature.is_empty(), "unsigned plugin root");
    match dependency_error(plugin, dependencies) {
        None => (),
        Some(DependencyError::Nil) => panic!("nil plugin dependency"),
        Some(DependencyError::SelfReference) => panic!("self plugin dependency"),
        Some(DependencyError::Duplicate) => panic!("duplicate plugin dependency GUID"),
    }
}

/// Publishes one validated static plugin descriptor through an export.
///
/// # Safety
///
/// `out` must be null or aligned and writable for one pointer. `plugin` must
/// remain valid while its exporting library is loaded, including every reachable metadata
/// pointer and bootstrap function. A static root reference alone does not prove
/// that those referenced allocations and code remain readable and callable.
pub unsafe fn return_plugin_descriptor(out: *mut *const NcPluginDescriptor, plugin: &'static NcPluginDescriptor) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    // Clear before validation so a failure never publishes stale metadata.
    // SAFETY: The caller guarantees one writable output slot.
    unsafe { *out = core::ptr::null() };
    // SAFETY: The caller guarantees the complete metadata graph remains valid,
    // not just the root covered by the shared reference.
    let status = unsafe { validate_plugin_descriptor(plugin) };
    if status.is_err() {
        return status;
    }
    // SAFETY: The output slot was checked above and validation succeeded.
    unsafe { *out = plugin };
    NC_OK
}

/// Constructs a slice from one immutable descriptor pointer/count pair.
///
/// # Safety
///
/// A non-null `pointer` must address `count` initialized readable values that
/// remain valid for the returned lifetime.
unsafe fn descriptor_slice<'a, T>(pointer: *const T, count: u32) -> Result<&'a [T], NcStatus> {
    if count == 0 {
        return Ok(&[]);
    }
    if pointer.is_null() {
        return Err(NC_E_POINTER);
    }
    // SAFETY: The caller supplies table readability and lifetime; null/count
    // shape was checked above.
    Ok(unsafe { core::slice::from_raw_parts(pointer, count as usize) })
}

#[cfg(test)]
mod tests {
    use crate::NcAbiDigest;
    use core::ptr;

    use super::*;

    /// Exact factory identity shared by the descriptor and acquisition tests.
    const FACTORY_ID: NcInterfaceId = NcInterfaceId::new(NcGuid::from_fields(6, 7, 8, [9; 8]), NcAbiDigest::from_static(&[5; 32]));

    /// Satisfies the fixed factory acquisition shape for descriptor validation.
    unsafe extern "C" fn acquire_factory(_host: *const NcHostApi) -> NcFactoryResult {
        NcFactoryResult::__nc_failure(NC_E_INVALID_ARG)
    }

    /// Complete plugin descriptor fixture with no plugin dependencies.
    static VALID_PLUGIN: NcPluginDescriptor = NcPluginDescriptor {
        abi_magic: NC_COM_ABI_MAGIC,
        abi_version: NC_COM_ABI_VERSION,
        plugin_id: guid_from_qualified_name("nc.tests.factory_plugin"),
        qualified_name: NcStaticUtf8::from_static("nc.tests.factory_plugin"),
        plugin_version: NcStaticUtf8::from_static("1.0.0"),
        dependency_count: 0,
        dependencies: ptr::null(),
        root_factory: FACTORY_ID,
        acquire: Some(acquire_factory),
    };

    /// Confirms valid metadata publishes the exact immutable description.
    #[test]
    fn validates_and_returns_plugin_descriptor() {
        // SAFETY: The fixture and all referenced metadata are immutable statics.
        assert_eq!(unsafe { validate_plugin_descriptor(&VALID_PLUGIN) }, NC_OK);
        let mut returned = ptr::null();
        // SAFETY: `returned` provides one writable pointer slot.
        assert_eq!(unsafe { return_plugin_descriptor(&mut returned, &VALID_PLUGIN) }, NC_OK);
        assert!(ptr::eq(returned, &VALID_PLUGIN));
    }

    /// Confirms plugin identity cannot disagree with its normative name.
    #[test]
    fn rejects_a_plugin_id_unrelated_to_its_name() {
        let invalid = NcPluginDescriptor {
            plugin_id: NcGuid::from_fields(99, 2, 3, [4; 8]),
            ..VALID_PLUGIN
        };
        // SAFETY: The stack root borrows only immutable static child tables.
        assert_eq!(unsafe { validate_plugin_descriptor(&invalid) }, NC_E_INVALID_ARG);
    }

    /// Rejects incompatible descriptor layouts before inspecting root metadata.
    #[test]
    fn rejects_descriptor_version_and_missing_factory_signature() {
        let incompatible = NcPluginDescriptor {
            abi_version: NC_COM_ABI_VERSION + 1,
            ..VALID_PLUGIN
        };
        // SAFETY: Both fixtures have readable roots and immutable child storage.
        assert_eq!(unsafe { validate_plugin_descriptor(&incompatible) }, NC_E_ABI_VERSION);
        let unsigned = NcPluginDescriptor {
            root_factory: NcInterfaceId::new(FACTORY_ID.iid, NcAbiDigest::EMPTY),
            ..VALID_PLUGIN
        };
        assert_eq!(unsafe { validate_plugin_descriptor(&unsigned) }, NC_E_INVALID_ARG);
    }

    /// Unsupported versions are rejected using only their common prefix,
    /// without a complete descriptor borrow, signature read or bootstrap access.
    #[test]
    fn rejects_unsupported_versions_from_the_prefix_alone() {
        assert_eq!(core::mem::offset_of!(NcPluginDescriptor, abi_magic), 0);
        assert_eq!(core::mem::offset_of!(NcPluginDescriptor, abi_version), 4);
        for unmarked in [0_u32, 1, 2, 3, 4, 5, 18, 19, 21, 22, 23, 24, 0x4e43_4158, 0x4e43_4159, 0x4e43_4f4d, u32::MAX] {
            // SAFETY: An unrecognized first word requires no trailing storage.
            assert_eq!(unsafe { validate_plugin_descriptor(ptr::from_ref(&unmarked).cast()) }, NC_E_ABI_VERSION);
        }
        for header in [
            [4, 23],
            [NC_COM_ABI_MAGIC, 3],
            [0x4e43_4f4d, 4],
            [0x4e43_4142, 4],
            [0x4e43_4146, 4],
            [0x4e43_4f4d, 5],
            [NC_COM_ABI_MAGIC, 5],
            [NC_COM_ABI_MAGIC, 24],
        ] {
            // SAFETY: Each prefix holds both words. Neither header grants metadata.
            assert_eq!(unsafe { validate_plugin_descriptor(header.as_ptr().cast()) }, NC_E_ABI_VERSION);
        }
    }

    /// Locks the new descriptor's field order to its documented C ABI layout.
    #[test]
    fn plugin_descriptor_layout_is_c_stable() {
        #[cfg(target_pointer_width = "64")]
        {
            assert_eq!(core::mem::size_of::<NcPluginDescriptor>(), 104);
            assert_eq!(core::mem::align_of::<NcPluginDescriptor>(), 8);
            assert_eq!(core::mem::offset_of!(NcPluginDescriptor, plugin_id), 8);
            assert_eq!(core::mem::offset_of!(NcPluginDescriptor, dependencies), 64);
            assert_eq!(core::mem::offset_of!(NcPluginDescriptor, root_factory), 72);
            assert_eq!(core::mem::offset_of!(NcPluginDescriptor, acquire), 96);
        }
        #[cfg(target_pointer_width = "32")]
        {
            assert_eq!(core::mem::size_of::<NcPluginDescriptor>(), 72);
            assert_eq!(core::mem::align_of::<NcPluginDescriptor>(), 4);
            assert_eq!(core::mem::offset_of!(NcPluginDescriptor, plugin_id), 8);
            assert_eq!(core::mem::offset_of!(NcPluginDescriptor, dependencies), 44);
            assert_eq!(core::mem::offset_of!(NcPluginDescriptor, root_factory), 48);
            assert_eq!(core::mem::offset_of!(NcPluginDescriptor, acquire), 68);
        }
    }
}
