//! C layout and call-through proof without selecting a runtime implementation.
//!
//! These immutable tables issue one fixture registration. The C peer calls both
//! result-returning signatures using its own declarations.
use neocogi_com_sdk::*;
use core::{
    ffi::c_void,
    mem::size_of,
    ptr,
    sync::atomic::{AtomicUsize, Ordering},
};

/// Defines typed fail-closed callbacks; no synthetic allocator/registry is hidden here.
macro_rules! unavailable {
    ($name:ident($($arg:ident: $ty:ty),* $(,)?)) => {
        unsafe extern "C" fn $name($($arg: $ty),*) -> NcStatus {
            let _ = ($($arg),*);
            NC_E_CLOSED
        }
    };
}
unavailable!(inspect(path: *const u8, len: usize, callback: Option<NcInspectPluginDescriptorCallback>, data: *mut c_void));
unavailable!(messenger(info: *const NcDebugMessengerCreateInfo, out: *mut u64));
unavailable!(context(out: *mut *mut NcPersistenceContext));
unavailable!(factory(context: *mut NcPersistenceContext, id: NcGuid, factory: &ComArc<persistence::IPersistenceFactoryAbi>));
unavailable!(save_object_tree(object: &ComArc<IUnknown>, limits: NcPersistenceLimits, write: Option<NcPersistenceWriteBytes>, data: *mut c_void));
unavailable!(restore_object_tree(context: *const NcPersistenceContext, bytes: *const u8, len: usize, limits: NcPersistenceLimits, out: *mut ComArc<IUnknown>));

/// Counts discovery on both independent supplied tables.
static LOOKUPS: AtomicUsize = AtomicUsize::new(0);

/// Writes the complete registration published in this fixture's one-entry catalog.
unsafe fn published(out: *mut NcPluginInfo) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    // SAFETY: This mock takes the same valid output slot as the host contract.
    unsafe {
        out.write(NcPluginInfo {
            plugin_id: plugin_descriptor().plugin_id,
            qualified_name: NcUtf8View {
                data: b"nc.tests.native_c_abi_host".as_ptr(),
                len: b"nc.tests.native_c_abi_host".len(),
            },
            version: NcUtf8View { data: b"0.0.0".as_ptr(), len: 5 },
            library_path: NcUtf8View::EMPTY,
            factory: NcFactoryInfo { interface: IUnknown::INTERFACE_ID },
            dependencies: ptr::null(),
            dependency_count: 0,
            registration: NcPluginRegistration::new(0),
        })
    };
    NC_OK
}

/// The linked descriptor must match the fixture's registered provider.
unsafe extern "C" fn register(plugin: *const NcPluginDescriptor, out: *mut NcPluginInfo) -> NcStatus {
    if !ptr::eq(plugin, plugin_descriptor()) {
        return NC_E_INVALID_ARG;
    }
    unsafe { published(out) }
}

/// The native peer passes a counted path rather than a NUL-terminated string.
unsafe extern "C" fn load(path: *const u8, len: usize, out: *mut NcPluginInfo) -> NcStatus {
    if path.is_null() || len != 7 {
        return NC_E_INVALID_ARG;
    }
    // SAFETY: The caller supplies exactly this many readable path bytes.
    if unsafe { core::slice::from_raw_parts(path, len) } != b"fixture" {
        return NC_E_INVALID_ARG;
    }
    unsafe { published(out) }
}

/// Returns the issued index and exact root for a known GUID.
unsafe extern "C" fn info(id: NcGuid, out: *mut NcPluginInfo) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    LOOKUPS.fetch_add(1, Ordering::Relaxed);
    if id != plugin_descriptor().plugin_id {
        return NC_E_NOT_FOUND;
    }
    unsafe { published(out) }
}

/// Enumeration reports the same registered entry as lookup.
unsafe extern "C" fn infos(out: *mut NcPluginInfo, capacity: usize, len: *mut usize) -> NcStatus {
    if len.is_null() {
        return NC_E_POINTER;
    }
    // SAFETY: The output length is writable and disjoint from the record.
    unsafe { len.write(1) };
    if capacity == 0 {
        return NC_E_INSUFFICIENT_BUFFER;
    }
    unsafe { published(out) }
}

/// A live local owner used by the mock runtime and the generated bootstrap.
fn new_factory() -> ComArc<IUnknown> {
    ::neocogi_com_sdk::ComArc::<::neocogi_com_sdk::IUnknown>::new(super::NativeValue { value: 17 })
}

/// Checks the one registered slot and its signed factory identity.
fn check_request(registration: NcPluginRegistration, expected: NcInterfaceId) -> Result<(), NcStatus> {
    if registration.index() != 0 {
        return Err(NC_E_OUT_OF_RANGE);
    }
    if expected.iid != IUnknown::IID {
        return Err(NC_E_NOINTERFACE);
    }
    if expected != IUnknown::INTERFACE_ID {
        return Err(NC_E_ABI_VERSION);
    }
    Ok(())
}

/// Creates a Rust fixture owner for a matching registered root.
unsafe extern "C" fn acquire<const AVAILABLE: bool>(registration: NcPluginRegistration, expected: NcInterfaceId) -> NcFactoryResult {
    if let Err(status) = check_request(registration, expected) {
        return NcFactoryResult::__nc_failure(status);
    }
    if !AVAILABLE {
        return NcFactoryResult::__nc_failure(NC_E_CLOSED);
    }
    NcFactoryResult::__nc_from_result(Ok(new_factory()))
}

/// Supplied-table callback exercising failures after a native positive result.
unsafe extern "C" fn acquire_native_result(registration: NcPluginRegistration, expected: NcInterfaceId) -> NcFactoryResult {
    if let Err(status) = check_request(registration, expected) {
        return NcFactoryResult::__nc_failure(status);
    }
    // SAFETY: Only the native completion test uses this table. It sets up the
    // C factory before issuing calls and consumes every transferred reference.
    unsafe { nc_c_native_bootstrap(&NATIVE_HOST) }
}

/// Both fixture hosts expose one registered entry.
unsafe extern "C" fn count() -> usize {
    1
}
/// No fixture messenger is ever created.
unsafe extern "C" fn destroy_messenger(_handle: u64) {}
/// No fixture context is ever created.
unsafe extern "C" fn destroy_context(_context: *mut NcPersistenceContext) {}
static RUNTIME: NcPluginApi = NcPluginApi {
    size: size_of::<NcPluginApi>(),
    register_plugin_descriptor: register,
    load_plugin_library_utf8: load,
    acquire_factory_plugin: acquire::<true>,
    plugin_info: info,
    plugin_count: count,
    plugin_infos: infos,
    inspect_plugin_library_utf8: inspect,
};
static DEBUG: NcDebugApi = NcDebugApi {
    size: size_of::<NcDebugApi>(),
    create_messenger: messenger,
    destroy_messenger,
};
static PERSISTENCE: NcPersistenceApi = NcPersistenceApi {
    size: size_of::<NcPersistenceApi>(),
    create_context: context,
    destroy_context,
    register_factory: factory,
    save_object_tree,
    restore_object_tree,
};
static HOST: NcHostApi = NcHostApi {
    size: size_of::<NcHostApi>(),
    abi_magic: NC_COM_ABI_MAGIC,
    abi_version: NC_COM_ABI_VERSION,
    runtime: &RUNTIME,
    debug: &DEBUG,
    persistence: &PERSISTENCE,
};
static OTHER_RUNTIME: NcPluginApi = NcPluginApi {
    acquire_factory_plugin: acquire::<false>,
    ..RUNTIME
};
static OTHER_HOST: NcHostApi = NcHostApi { runtime: &OTHER_RUNTIME, ..HOST };
static NATIVE_RUNTIME: NcPluginApi = NcPluginApi {
    acquire_factory_plugin: acquire_native_result,
    ..RUNTIME
};
static NATIVE_HOST: NcHostApi = NcHostApi { runtime: &NATIVE_RUNTIME, ..HOST };
/// Counts entries into authored acquisition after the generated host check.
static ACQUISITIONS: AtomicUsize = AtomicUsize::new(0);

/// Returns an error then a live owner so the C consumer checks both result arms.
#[neocogi_com_sdk::plugin(name = "nc.tests.native_c_abi_host")]
fn acquire_root(runtime: RuntimeHandle) -> Result<ComArc<IUnknown>, NcStatus> {
    assert_eq!(runtime.abi_version(), NC_COM_ABI_VERSION);
    if ACQUISITIONS.fetch_add(1, Ordering::Relaxed) == 0 {
        return Err(NC_E_CLOSED);
    }
    Ok(new_factory())
}

unsafe extern "C" {
    /// Reads independently declared C records and calls the generated adapter.
    fn nc_c_exercise_host_bootstrap(host: *const NcHostApi, plugin: *const NcPluginDescriptor, expected: NcStatus, incompatible: NcStatus) -> i32;
    fn nc_c_exercise_registration(api: *const NcPluginApi, plugin: *const NcPluginDescriptor, range_error: NcStatus) -> i32;
    fn nc_c_prepare_native_factory(expected: *const NcInterfaceId, query_status: NcStatus);
    fn nc_c_factory_releases() -> u32;
    fn nc_c_factory_frees() -> u32;
    fn nc_c_factory_lender() -> NcRawSharedLender<IUnknown>;
    fn nc_c_native_bootstrap(host: *const NcHostApi) -> NcFactoryResult;
    fn nc_c_native_acquire(registration: NcPluginRegistration, expected: NcInterfaceId) -> NcFactoryResult;
}

/// The C caller passes one complete host bundle and one retired version prefix.
#[test]
fn plain_c_forwards_host_access_to_the_typed_bootstrap() {
    // SAFETY: Both C and Rust borrow the complete static records. The C caller
    // also supplies an aligned, readable version prefix for the retired ABI.
    assert_eq!(
        unsafe { nc_c_exercise_host_bootstrap(ptr::from_ref(&HOST), plugin_descriptor(), NC_E_CLOSED, NC_E_ABI_VERSION) },
        1
    );
    assert_eq!(ACQUISITIONS.load(Ordering::Relaxed), 2);
}

/// C calls the registration and acquisition slots with their actual types.
#[test]
fn plain_c_uses_the_issued_registration() {
    // SAFETY: Both fixtures keep their immutable tables and descriptor storage live.
    assert_eq!(unsafe { nc_c_exercise_registration(&RUNTIME, plugin_descriptor(), NC_E_OUT_OF_RANGE) }, 1);
    let first = unsafe { RuntimeHandle::__from_host_api(&HOST) }.unwrap();
    let second = unsafe { RuntimeHandle::__from_host_api(&OTHER_HOST) }.unwrap();
    let first = unsafe { first.load_plugin_library("fixture") };
    let other = second.find_plugin(first.plugin_id()).unwrap();
    let lookups = LOOKUPS.load(Ordering::Relaxed);
    drop(first.acquire_root::<IUnknown>().unwrap());
    drop(first.acquire_root_erased().unwrap());
    assert_eq!(other.acquire_root::<IUnknown>().unwrap_err(), NC_E_CLOSED);
    assert_eq!(LOOKUPS.load(Ordering::Relaxed), lookups);
    assert!(second.find_plugin(NcGuid::nil()).is_none());
}

/// Rust invokes independently compiled C functions with both ABI signatures.
#[test]
fn rust_completes_native_c_factory_results() {
    let expected = &IUnknown::INTERFACE_ID;
    // SAFETY: Only this test uses the C provider. Its header and exact
    // signature remain live, and each successful transfer is consumed once.
    unsafe {
        nc_c_prepare_native_factory(expected, NC_OK);
        let bootstrap: NcAcquirePluginFactory = nc_c_native_bootstrap;
        assert_eq!(bootstrap(ptr::null()).__nc_complete(*expected).unwrap_err(), NC_E_CLOSED);
        let bootstrap_owner = bootstrap(&HOST).__nc_complete(*expected).unwrap();
        let lender = nc_c_factory_lender();
        assert_eq!(bootstrap_owner.view, lender.view);
        drop(ComArc::<IUnknown>::from_raw(bootstrap_owner));
        let acquired = nc_c_native_acquire(NcPluginRegistration::new(0), *expected).__nc_complete(*expected).unwrap();
        assert_eq!(acquired.view, nc_c_factory_lender().view);
        let owner = ComArc::<IUnknown>::from_raw(acquired);
        let weak = owner.downgrade();
        let promoted = weak.upgrade().unwrap().unwrap();
        assert_eq!(promoted.as_raw().object, owner.as_raw().object);
        assert_eq!(*(*promoted.as_raw().vtable).interface_id, *expected);
        drop(promoted);
        drop(owner);
        assert_eq!(nc_c_factory_releases(), 2);
        assert_eq!(nc_c_factory_frees(), 1);
        assert!(weak.upgrade().unwrap().is_none());
        drop(weak);
        assert_eq!(nc_c_factory_frees(), 2);
        let result = nc_c_native_acquire(NcPluginRegistration::new(0), *expected);
        let wrong = <super::INativeValueAbi as ComInterface>::INTERFACE_ID;
        assert_eq!(result.__nc_complete(wrong).unwrap_err(), NC_E_NOINTERFACE);
        assert_eq!(nc_c_factory_releases(), 3);
        assert_eq!(nc_c_factory_frees(), 3);
        let mut wrong_digest = *expected.abi_signature.as_digest().unwrap();
        wrong_digest[31] ^= 1;
        let wrong = NcInterfaceId {
            iid: expected.iid,
            abi_signature: NcAbiDigest::from_static(Box::leak(Box::new(wrong_digest))),
        };
        let result = nc_c_native_acquire(NcPluginRegistration::new(0), *expected);
        assert_eq!(result.__nc_complete(wrong).unwrap_err(), NC_E_ABI_VERSION);
        assert_eq!(nc_c_factory_releases(), 4);
        assert_eq!(nc_c_factory_frees(), 4);
        let missing_id = nc_c_native_acquire(NcPluginRegistration::new(2), *expected);
        assert_eq!(missing_id.__nc_complete(*expected).unwrap_err(), NC_E_POINTER);
        assert_eq!(nc_c_factory_releases(), 5);
        assert_eq!(nc_c_factory_frees(), 5);
        let malformed = nc_c_native_acquire(NcPluginRegistration::new(1), *expected);
        assert_eq!(malformed.__nc_complete(*expected).unwrap_err(), NC_E_POINTER);
        assert_eq!(nc_c_factory_releases(), 5);
        assert_eq!(nc_c_factory_frees(), 5);
        let failure = nc_c_native_acquire(NcPluginRegistration::new(3), *expected);
        assert_eq!(failure.__nc_complete(*expected).unwrap_err(), NC_E_OUT_OF_RANGE);
        assert_eq!(nc_c_factory_releases(), 5);
        assert_eq!(nc_c_factory_frees(), 5);

        let runtime = RuntimeHandle::__from_host_api(&NATIVE_HOST).unwrap();
        let registration = runtime.register_plugin_descriptor(plugin_descriptor()).unwrap();
        nc_c_prepare_native_factory(&wrong, NC_OK);
        assert_eq!(registration.acquire_root::<IUnknown>().unwrap_err(), NC_E_ABI_VERSION);
        assert_eq!(nc_c_factory_releases(), 1);
        assert_eq!(nc_c_factory_frees(), 1);
        assert_eq!(registration.acquire_root_erased().unwrap_err(), NC_E_ABI_VERSION);
        assert_eq!(nc_c_factory_releases(), 2);
        assert_eq!(nc_c_factory_frees(), 2);

        // The C bootstrap returns status code 1 with its exact alternate table.
        // Factory completion must consume the owner arm and preserve that table.
        nc_c_prepare_native_factory(expected, NC_OK);
        let typed = registration.acquire_root::<IUnknown>().unwrap();
        let original = nc_c_factory_lender();
        assert_eq!(typed.as_raw().object, original.view.object);
        assert_eq!(typed.as_raw().vtable, original.view.vtable);
        assert_eq!(nc_c_factory_releases(), 0);
        assert_eq!(nc_c_factory_frees(), 0);
        let weak = typed.downgrade();
        drop(typed);
        assert_eq!(nc_c_factory_releases(), 1);
        assert_eq!(nc_c_factory_frees(), 0);
        assert!(weak.upgrade().unwrap().is_none());
        drop(weak);
        assert_eq!(nc_c_factory_releases(), 1);
        assert_eq!(nc_c_factory_frees(), 1);

        nc_c_prepare_native_factory(expected, NC_OK);
        let erased = registration.acquire_root_erased().unwrap();
        let original = nc_c_factory_lender();
        assert_eq!(erased.as_raw().object, original.view.object);
        assert_ne!(erased.as_raw().vtable, original.view.vtable);
        assert_eq!(*(*erased.as_raw().vtable).interface_id, *expected);
        assert_eq!(nc_c_factory_releases(), 0);
        assert_eq!(nc_c_factory_frees(), 0);
        drop(erased);
        assert_eq!(nc_c_factory_releases(), 1);
        assert_eq!(nc_c_factory_frees(), 1);
        nc_c_prepare_native_factory(expected, NC_E_CLOSED);
        assert_eq!(registration.acquire_root_erased().unwrap_err(), NC_E_CLOSED);
        assert_eq!(nc_c_factory_releases(), 0);
        assert_eq!(nc_c_factory_frees(), 0);
    }
}
