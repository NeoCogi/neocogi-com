//! C layout and call-through proofs for fixture tables and the linked host.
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
unavailable!(register_arc(context: *mut NcPersistenceContext, row: *const persistence::NcArcReadEntry));
unavailable!(register_box(context: *mut NcPersistenceContext, row: *const persistence::NcBoxReadEntry));
unavailable!(register_plugin(context: *mut NcPersistenceContext, issuer: *const NcPluginApi, registration: NcPluginRegistration));
unavailable!(import_static(context: *mut NcPersistenceContext, provider: *const persistence::NcPersistenceConstructors));
unavailable!(
    restore_arc(
        context: *const NcPersistenceContext,
        format: NcRawSharedBorrow<serialization::ISerializationFormatAbi>,
        service: NcRawSharedBorrow<IUnknown>,
        bytes: *const u8,
        len: usize,
        limits: NcPersistenceLimits,
        out: *mut NcRawSharedOwner<IUnknown>,
    )
);
unavailable!(
    restore_box(
        context: *const NcPersistenceContext,
        format: NcRawSharedBorrow<serialization::ISerializationFormatAbi>,
        service: NcRawSharedBorrow<IUnknown>,
        bytes: *const u8,
        len: usize,
        limits: NcPersistenceLimits,
        out: *mut ComRaw<IUnknown>,
    )
);
unavailable!(
    save_arc(
        context: *const NcPersistenceContext,
        format: NcRawSharedBorrow<serialization::ISerializationFormatAbi>,
        root: NcRawSharedBorrow<IUnknown>,
        limits: NcPersistenceLimits,
        out: *mut ComRaw<serialization::ISerializationOutputAbi>,
    )
);
unavailable!(
    save_box(
        context: *const NcPersistenceContext,
        format: NcRawSharedBorrow<serialization::ISerializationFormatAbi>,
        root: NcRawBoxedBorrow<persistence::IPersistableAbi>,
        limits: NcPersistenceLimits,
        out: *mut ComRaw<serialization::ISerializationOutputAbi>,
    )
);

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

/// The linked descriptor must match the fixture's registered implementation.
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
    if expected.iid != IUnknown::INTERFACE_ID.iid {
        return Err(NC_E_NOINTERFACE);
    }
    if expected != IUnknown::INTERFACE_ID {
        return Err(NC_E_ABI_VERSION);
    }
    Ok(())
}

/// Returns the context and callback of this particular issuer. All three hosts
/// use ordinal zero. Acquisition never consults the ordinal again.
unsafe extern "C" fn bind<const HOST_KIND: u8>(registration: NcPluginRegistration, expected: NcInterfaceId, out: *mut NcBoundFactory) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    if let Err(status) = check_request(registration, expected) {
        return status;
    }
    let host = match HOST_KIND {
        0 => &HOST,
        1 => &OTHER_HOST,
        _ => &NATIVE_HOST,
    };
    unsafe {
        out.write(NcBoundFactory {
            context: ptr::from_ref(host).cast(),
            acquire,
        })
    };
    NC_OK
}

unsafe extern "C" fn acquire(context: *const c_void) -> NcFactoryResult {
    let host = unsafe { &*context.cast::<NcHostApi>() };
    // Reenter the issuing host on every acquisition.
    assert_eq!(unsafe { ((*host.runtime).plugin_count)() }, 1);
    if ptr::eq(host, &OTHER_HOST) {
        return NcFactoryResult::__nc_failure(NC_E_CLOSED);
    }
    if ptr::eq(host, &NATIVE_HOST) {
        // The C fixture proposes raw owners, including intentionally stale ones.
        // Check such proposals here before publishing a typed successful result.
        return unsafe { nc_c_native_bootstrap(host).check_raw(IUnknown::INTERFACE_ID) };
    }
    NcFactoryResult::__nc_from_result(Ok(new_factory()))
}

/// C supplies a prefix for explicit raw-host validation before trusted bootstrap.
#[unsafe(no_mangle)]
unsafe extern "C" fn nc_test_validate_host(host: *const NcHostApi) -> NcStatus {
    unsafe { validate_host_api(host) }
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
    bind_factory_plugin: bind::<0>,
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
    register_arc,
    register_box,
    import_static,
    restore_arc,
    restore_box,
    save_arc,
    register_plugin,
    save_box,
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
    bind_factory_plugin: bind::<1>,
    ..RUNTIME
};
static OTHER_HOST: NcHostApi = NcHostApi { runtime: &OTHER_RUNTIME, ..HOST };
static NATIVE_RUNTIME: NcPluginApi = NcPluginApi {
    bind_factory_plugin: bind::<2>,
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
    fn nc_c_exercise_catalog(api: *const NcPluginApi, linked: *const NcPluginDescriptor, path: *const u8, len: usize, dynamic_id: NcGuid) -> i32;
    fn nc_c_prepare_native_factory(expected: *const NcInterfaceId, query_status: NcStatus);
    fn nc_c_factory_releases() -> u32;
    fn nc_c_factory_frees() -> u32;
    fn nc_c_factory_borrow() -> NcRawSharedBorrow<IUnknown>;
    fn nc_c_factory_iunknown_vtable() -> *const IUnknownVTable;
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
    let first = unsafe { RuntimeHandle::try_from_host_api(&HOST) }.unwrap();
    let second = unsafe { RuntimeHandle::try_from_host_api(&OTHER_HOST) }.unwrap();
    let first = unsafe { first.load_plugin_library("fixture") };
    let other = second.find_plugin(first.plugin_id()).unwrap();
    let lookups = LOOKUPS.load(Ordering::Relaxed);
    let bound = first.bind_root::<IUnknown>().unwrap();
    let closed = other.bind_root::<IUnknown>().unwrap();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            for _ in 0..4 {
                drop(bound.acquire().unwrap());
            }
        });
        scope.spawn(|| {
            for _ in 0..4 {
                assert_eq!(closed.acquire().unwrap_err(), NC_E_CLOSED);
            }
        });
    });
    drop(first.acquire_root_erased().unwrap());
    assert_eq!(other.acquire_root::<IUnknown>().unwrap_err(), NC_E_CLOSED);
    assert_eq!(LOOKUPS.load(Ordering::Relaxed), lookups);
    assert!(second.find_plugin(NcGuid::nil()).is_none());
}

/// Build the trusted provenance fixture for the test target, including cross-built
/// i686 tests. Keep the nested Cargo invocation off the enclosing build's lock.
fn provenance_library(output: &std::path::Path) -> std::path::PathBuf {
    use std::{env::consts, path::Path, process::Command};

    let target = env!("NC_FIXTURE_TARGET");
    let status = Command::new(env!("CARGO"))
        .args(["build", "--offline", "--locked", "--target", target, "--manifest-path"])
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../plugin-provenance/Cargo.toml"))
        .arg("--target-dir")
        .arg(output)
        .status()
        .unwrap();
    assert!(status.success());
    output
        .join(target)
        .join("debug")
        .join(format!("{}nc_plugin_provenance_fixture{}", consts::DLL_PREFIX, consts::DLL_SUFFIX))
}

/// Run with an empty process catalog regardless of test order or parallelism.
/// Require a completion marker so a stale libtest filter cannot pass silently.
#[test]
fn plain_c_inspects_and_enumerates_the_linked_catalog() {
    const CHILD_TARGET: &str = "NC_C_CATALOG_TARGET";
    const DONE: &str = "C catalog checks passed";
    let Some(target) = std::env::var_os(CHILD_TARGET) else {
        // A second Cargo tree under OUT_DIR exceeds the MSVC linker's path limit.
        // The parent can remove the build only after the child releases its pinned DLL.
        let stage = tempfile::tempdir().expect("short target for the catalog plugin");
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "host_abi::plain_c_inspects_and_enumerates_the_linked_catalog", "--nocapture"])
            .env(CHILD_TARGET, stage.path())
            .output()
            .unwrap();
        assert!(output.status.success() && String::from_utf8_lossy(&output.stdout).contains(DONE), "{output:?}");
        stage.close().expect("remove the catalog plugin after child exit");
        return;
    };

    let library = provenance_library(std::path::Path::new(&target));
    let path = library.to_str().unwrap();
    let api = neocogi_com_host::initialize_process().runtime;
    let id = guid_from_qualified_name("nc.tests.provenance");
    // SAFETY: Both tables and the linked descriptor are static. The trusted
    // library path lives through both calls and C borrows the descriptor only
    // synchronously, supplying disjoint writable storage for every output.
    assert_eq!(unsafe { nc_c_exercise_catalog(api, plugin_descriptor(), path.as_ptr(), path.len(), id) }, 1);
    println!("{DONE}");
}

/// Rust invokes independently compiled C functions with both ABI signatures.
#[test]
fn rust_completes_native_c_factory_results() {
    let expected = &IUnknown::INTERFACE_ID;
    // SAFETY: Only this test uses the C implementation. Its header and exact
    // signature remain live, and each successful transfer is consumed once.
    unsafe {
        nc_c_prepare_native_factory(expected, NC_E_CLOSED);
        let bootstrap: NcAcquirePluginFactory = nc_c_native_bootstrap;
        assert_eq!(bootstrap(&HOST).try_into_raw_owner(*expected).unwrap_err(), NC_E_CLOSED);
        nc_c_prepare_native_factory(expected, NC_OK);
        let bootstrap_owner = bootstrap(&HOST).try_into_raw_owner(*expected).unwrap();
        let borrow = nc_c_factory_borrow();
        assert_eq!(bootstrap_owner.view, borrow.view);
        drop(ComArc::<IUnknown>::from_raw(bootstrap_owner));
        let acquired = nc_c_native_acquire(NcPluginRegistration::new(0), *expected)
            .try_into_raw_owner(*expected)
            .unwrap();
        assert_eq!(acquired.view, nc_c_factory_borrow().view);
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
        assert_eq!(result.try_into_raw_owner(wrong).unwrap_err(), NC_E_NOINTERFACE);
        assert_eq!(nc_c_factory_releases(), 3);
        assert_eq!(nc_c_factory_frees(), 3);
        let mut wrong_digest = *expected.abi_signature.as_digest().unwrap();
        wrong_digest[31] ^= 1;
        let wrong = NcInterfaceId {
            iid: expected.iid,
            abi_signature: NcAbiDigest::from_static(Box::leak(Box::new(wrong_digest))),
        };
        let result = nc_c_native_acquire(NcPluginRegistration::new(0), *expected);
        assert_eq!(result.try_into_raw_owner(wrong).unwrap_err(), NC_E_ABI_VERSION);
        assert_eq!(nc_c_factory_releases(), 4);
        assert_eq!(nc_c_factory_frees(), 4);
        let missing_id = nc_c_native_acquire(NcPluginRegistration::new(2), *expected);
        assert_eq!(missing_id.try_into_raw_owner(*expected).unwrap_err(), NC_E_POINTER);
        assert_eq!(nc_c_factory_releases(), 5);
        assert_eq!(nc_c_factory_frees(), 5);
        let malformed = nc_c_native_acquire(NcPluginRegistration::new(1), *expected);
        assert_eq!(malformed.try_into_raw_owner(*expected).unwrap_err(), NC_E_POINTER);
        assert_eq!(nc_c_factory_releases(), 5);
        assert_eq!(nc_c_factory_frees(), 5);
        let failure = nc_c_native_acquire(NcPluginRegistration::new(3), *expected);
        assert_eq!(failure.try_into_raw_owner(*expected).unwrap_err(), NC_E_OUT_OF_RANGE);
        assert_eq!(nc_c_factory_releases(), 5);
        assert_eq!(nc_c_factory_frees(), 5);

        let runtime = RuntimeHandle::try_from_host_api(&NATIVE_HOST).unwrap();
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
        let original = nc_c_factory_borrow();
        assert_eq!(typed.as_raw().object, original.view.object);
        assert_eq!(typed.as_raw().vtable, original.view.vtable);
        assert_eq!(nc_c_factory_releases(), 0);
        assert_eq!(nc_c_factory_frees(), 0);
        let weak = typed.downgrade();
        let promoted = weak.upgrade().unwrap().unwrap();
        assert_eq!(promoted.as_raw().object, original.view.object);
        assert_eq!(promoted.as_raw().vtable, nc_c_factory_iunknown_vtable());
        drop(promoted);
        drop(typed);
        assert_eq!(nc_c_factory_releases(), 1);
        assert_eq!(nc_c_factory_frees(), 0);
        assert!(weak.upgrade().unwrap().is_none());
        drop(weak);
        assert_eq!(nc_c_factory_releases(), 1);
        assert_eq!(nc_c_factory_frees(), 1);

        nc_c_prepare_native_factory(expected, NC_OK);
        let erased = registration.acquire_root_erased().unwrap();
        let original = nc_c_factory_borrow();
        assert_eq!(erased.as_raw().object, original.view.object);
        assert_eq!(erased.as_raw().vtable, nc_c_factory_iunknown_vtable());
        assert_eq!(nc_c_factory_releases(), 0);
        assert_eq!(nc_c_factory_frees(), 0);
        drop(erased);
        assert_eq!(nc_c_factory_releases(), 1);
        assert_eq!(nc_c_factory_frees(), 1);
        nc_c_prepare_native_factory(expected, NC_E_CLOSED);
        assert_eq!(registration.acquire_root_erased().unwrap_err(), NC_E_CLOSED);
        assert_eq!(nc_c_factory_releases(), 0);
        assert_eq!(nc_c_factory_frees(), 0);
        // Observe the unmodified +1 status at the actual stock host boundary.
        // Only exact C transfers are supplied to its registered trusted bootstrap.
        let name = "nc.tests.native_c_stock_forward";
        let description = Box::leak(Box::new(NcPluginDescriptor {
            plugin_id: guid_from_qualified_name(name),
            qualified_name: NcStaticUtf8::from_static(name),
            acquire: Some(nc_c_native_bootstrap),
            ..*plugin_descriptor()
        }));
        let api = &*neocogi_com_host::initialize_process().runtime;
        let mut info = core::mem::MaybeUninit::uninit();
        assert_eq!((api.register_plugin_descriptor)(description, info.as_mut_ptr()), NC_OK);
        let mut binding = core::mem::MaybeUninit::uninit();
        assert_eq!(
            (api.bind_factory_plugin)(info.assume_init().registration, *expected, binding.as_mut_ptr()),
            NC_OK
        );
        let binding = binding.assume_init();
        nc_c_prepare_native_factory(expected, NC_E_CLOSED);
        let failed = (binding.acquire)(binding.context);
        assert_eq!(failed.status(), NC_E_CLOSED);
        assert_eq!(failed.__nc_complete_typed::<IUnknown>().unwrap_err(), NC_E_CLOSED);
        nc_c_prepare_native_factory(expected, NC_OK);
        let result = (binding.acquire)(binding.context);
        assert_eq!(result.status().code(), 1);
        let owner = result.__nc_complete_typed::<IUnknown>().unwrap();
        assert_eq!(owner.as_raw(), nc_c_factory_borrow().view);
        drop(owner);
        assert_eq!(nc_c_factory_releases(), 1);
        assert_eq!(nc_c_factory_frees(), 1);
    }
}
