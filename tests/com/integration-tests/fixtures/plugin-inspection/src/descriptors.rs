//! Immutable readable metadata cases shared by host registration and independently built DSOs.
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use neocogi_com::*;

/// Actual factory entries, independent of metadata discovery/inspection operations.
static ACQUISITIONS: AtomicUsize = AtomicUsize::new(0);

/// Reports whether any metadata-only operation accidentally invoked this factory.
pub fn acquisition_count() -> usize {
    ACQUISITIONS.load(SeqCst)
}

/// The first deliberate acquisition returns CLOSED; any earlier implicit entry changes that result.
unsafe extern "C" fn acquire(host: *const neocogi_com::NcHostApi) -> NcFactoryResult {
    // SAFETY: The bootstrap caller provides the documented host prefix.
    let admitted = unsafe { validate_host_api(host) };
    if admitted.is_err() {
        return NcFactoryResult::__nc_failure(admitted);
    }
    let status = if ACQUISITIONS.fetch_add(1, SeqCst) == 0 {
        NC_E_CLOSED
    } else {
        NC_E_INVALID_ARG
    };
    NcFactoryResult::__nc_failure(status)
}

/// A distinctive digest proves inspection copies the exact factory bytes.
pub const SIGNATURE: [u8; 32] = [0x5A; 32];
/// Declared order is deliberately different from lexical implementation order.
pub static DEPENDENCIES: [NcPluginDependencyDescriptor; 2] = [
    NcPluginDependencyDescriptor {
        plugin_id: guid_from_qualified_name("nc.tests.inspection.z_plugin"),
    },
    NcPluginDependencyDescriptor {
        plugin_id: guid_from_qualified_name("nc.tests.inspection.a_plugin"),
    },
];
/// Duplicate identities have valid storage but violate descriptor schema.
static DUPLICATES: [NcPluginDependencyDescriptor; 2] = [DEPENDENCIES[0], DEPENDENCIES[0]];
/// Readable, distinct hard dependencies for both count boundary cases.
static CAPACITY_DEPENDENCIES: [NcPluginDependencyDescriptor; NC_COM_MAX_PLUGIN_DEPENDENCIES + 1] = {
    let mut rows = [NcPluginDependencyDescriptor { plugin_id: NcGuid::nil() }; NC_COM_MAX_PLUGIN_DEPENDENCIES + 1];
    let mut index = 0;
    while index < rows.len() {
        rows[index].plugin_id = NcGuid::from_fields(index as u32 + 1, 0, 0, [0; 8]);
        index += 1;
    }
    rows
};
/// Non-UTF8 is stored in valid readable bytes, never an invalid Rust str.
static INVALID_TEXT: [u8; 1] = [0xFF];

/// Converts a complete static fixture buffer to text at compile time.
const fn fixture_text(bytes: &'static [u8]) -> &'static str {
    match core::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(_) => panic!("fixture text must be UTF-8"),
    }
}

/// The name at the byte limit and the next length both obey the name grammar.
const MAX_NAME: &str = fixture_text(&[b'n'; NC_DESCRIPTOR_QUALIFIED_NAME_MAX_LEN]);
const OVERLONG_NAME: &str = fixture_text(&[b'n'; NC_DESCRIPTOR_QUALIFIED_NAME_MAX_LEN + 1]);

/// Common valid metadata; no bootstrap or catalog state is needed to inspect it.
const BASE: NcPluginDescriptor = NcPluginDescriptor {
    abi_magic: NC_COM_ABI_MAGIC,
    abi_version: NC_COM_ABI_VERSION,
    plugin_id: guid_from_qualified_name("nc.tests.inspection.fixture"),
    qualified_name: NcStaticUtf8::from_static("nc.tests.inspection.fixture"),
    plugin_version: NcStaticUtf8::from_static("2.3.4"),
    dependency_count: 0,
    dependencies: core::ptr::null(),
    root_factory: NcInterfaceId::new(guid_from_qualified_name("nc.tests.inspection.Factory"), NcAbiDigest::from_static(&SIGNATURE)),
    acquire: Some(acquire),
};

/// Valid and malformed descriptors retain complete immutable storage for every reachable field.
pub static CASES: [NcPluginDescriptor; 16] = [
    BASE,
    NcPluginDescriptor {
        dependency_count: 2,
        dependencies: DEPENDENCIES.as_ptr(),
        ..BASE
    },
    NcPluginDescriptor {
        root_factory: NcInterfaceId::new(BASE.root_factory.iid, NcAbiDigest::EMPTY),
        ..BASE
    },
    NcPluginDescriptor {
        root_factory: NcInterfaceId::new(NcGuid::nil(), BASE.root_factory.abi_signature),
        ..BASE
    },
    NcPluginDescriptor {
        qualified_name: NcStaticUtf8 { data: INVALID_TEXT.as_ptr(), len: 1 },
        ..BASE
    },
    NcPluginDescriptor {
        dependency_count: 1,
        dependencies: core::ptr::null(),
        ..BASE
    },
    NcPluginDescriptor {
        dependency_count: 2,
        dependencies: DUPLICATES.as_ptr(),
        ..BASE
    },
    NcPluginDescriptor {
        abi_version: NC_COM_ABI_VERSION - 1,
        ..BASE
    },
    NcPluginDescriptor {
        plugin_version: NcStaticUtf8::from_static("2\n3"),
        ..BASE
    },
    NcPluginDescriptor { acquire: None, ..BASE },
    NcPluginDescriptor {
        dependency_count: NC_COM_MAX_PLUGIN_DEPENDENCIES as u32,
        dependencies: CAPACITY_DEPENDENCIES.as_ptr(),
        ..BASE
    },
    NcPluginDescriptor {
        dependency_count: CAPACITY_DEPENDENCIES.len() as u32,
        dependencies: CAPACITY_DEPENDENCIES.as_ptr(),
        ..BASE
    },
    NcPluginDescriptor {
        plugin_id: guid_from_qualified_name(MAX_NAME),
        qualified_name: NcStaticUtf8::from_static(MAX_NAME),
        plugin_version: NcStaticUtf8::from_static(fixture_text(&[b'v'; NC_DESCRIPTOR_VERSION_MAX_LEN])),
        ..BASE
    },
    NcPluginDescriptor {
        plugin_id: guid_from_qualified_name(OVERLONG_NAME),
        qualified_name: NcStaticUtf8::from_static(OVERLONG_NAME),
        ..BASE
    },
    NcPluginDescriptor {
        plugin_id: guid_from_qualified_name("nc.tests.inspection.overlong_version"),
        qualified_name: NcStaticUtf8::from_static("nc.tests.inspection.overlong_version"),
        plugin_version: NcStaticUtf8::from_static(fixture_text(&[b'v'; NC_DESCRIPTOR_VERSION_MAX_LEN + 1])),
        ..BASE
    },
    // Distinct valid plugin for the full-catalog native loading test.
    NcPluginDescriptor {
        plugin_id: guid_from_qualified_name("nc.tests.inspection.capacity_overflow"),
        qualified_name: NcStaticUtf8::from_static("nc.tests.inspection.capacity_overflow"),
        ..BASE
    },
];
