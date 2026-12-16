//! Binds one registered root contract and forwards its factory transfers.
//!
//! Binding captures the process-lived descriptor while holding the catalog
//! read guard. Each later call uses that descriptor directly.

use neocogi_com::{NC_E_ABI_VERSION, NC_E_NOINTERFACE, NC_E_OUT_OF_RANGE, NcBoundFactory, NcInterfaceId, NcPluginRegistration, NcStatus};

use crate::{
    api::{DebugIdentity, emit_error_with_identity},
    plugin_registry::PluginRegistry,
};

/// A bind refusal and the admitted descriptor that was responsible, if known.
#[derive(Debug)]
pub(crate) struct BindError {
    pub(crate) status: NcStatus,
    pub(crate) identity: Option<DebugIdentity>,
}

/// Resolves the signed root contract of an issued ordinal without running implementation code.
pub(crate) fn resolve_factory(registry: &PluginRegistry, registration: NcPluginRegistration, expected: NcInterfaceId) -> Result<NcBoundFactory, BindError> {
    let registered = registry.plugin_at(registration).ok_or(BindError {
        status: NC_E_OUT_OF_RANGE,
        identity: None,
    })?;
    let description = registered.descriptor.get();
    let identity = Some(DebugIdentity {
        plugin: description.plugin_id,
        interface: description.root_factory,
    });
    if description.root_factory.iid != expected.iid {
        return Err(BindError { status: NC_E_NOINTERFACE, identity });
    }
    if description.root_factory.abi_signature != expected.abi_signature {
        return Err(BindError { status: NC_E_ABI_VERSION, identity });
    }
    Ok(NcBoundFactory {
        context: core::ptr::from_ref(description).cast(),
        acquire: acquire_bound,
    })
}

/// Runs a previously bound bootstrap without a registry lock or another identity
/// lookup. The descriptor and its code stay pinned throughout process lifetime.
///
/// # Safety
/// The context comes from `resolve_factory` on this host.
unsafe extern "C" fn acquire_bound(context: *const core::ffi::c_void) -> neocogi_com::NcFactoryResult {
    let descriptor = unsafe { &*context.cast::<neocogi_com::NcPluginDescriptor>() };
    // SAFETY: Registration checked the callback once on the immutable descriptor.
    let bootstrap = unsafe { descriptor.acquire.unwrap_unchecked() };
    let result = unsafe { bootstrap(&crate::api::HOST_API) };
    if result.status().is_err() {
        emit_error_with_identity(
            neocogi_com::NC_DEBUG_TYPE_RUNTIME,
            result.status(),
            "interface plugin acquisition failed",
            Some(DebugIdentity {
                plugin: descriptor.plugin_id,
                interface: descriptor.root_factory,
            }),
        );
    }
    result
}

#[cfg(test)]
mod tests {
    use core::ffi::c_void;
    use std::sync::atomic::{AtomicPtr, AtomicUsize, Ordering};

    use neocogi_com::{
        ComRaw, IUnknownVTable, NcRawSharedOwner, NcAbiDigest, NcFactoryResult, NcGuid, NcHostApi, NcPluginDescriptor, NcStaticUtf8, guid_from_qualified_name,
    };

    use neocogi_com::lifetime::{NcObjectTypeInfo, NcSharedLifetimeState};

    use super::*;
    use crate::plugin_registry::PluginOrigin;
    use crate::factory_registration::prepare_factory_plugin;

    /// Stable fake factory interface used by raw acquisition validation.
    const FACTORY_ID: NcGuid = NcGuid::from_fields(1, 2, 3, [4; 8]);
    /// Complete fake interface identity stored in the vtable prefix.
    const FACTORY_INTERFACE: NcInterfaceId = NcInterfaceId::new(FACTORY_ID, NcAbiDigest::from_static(&[7; 32]));
    /// Counts factory allocations destroyed by their final Release.
    static FACTORY_DROPS: AtomicUsize = AtomicUsize::new(0);
    /// Serializes fixture counters so the parallel test harness cannot reset peers.
    static FIXTURE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    /// Records entry into the bootstrap before it can allocate an object.
    static FACTORY_ACQUISITIONS: AtomicUsize = AtomicUsize::new(0);
    /// Counts memory reclamation independently of value destruction.
    static FACTORY_FREES: AtomicUsize = AtomicUsize::new(0);
    /// Address actually transferred by the fixture bootstrap.
    static FACTORY_OBJECT: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());

    /// Observes destruction in the bootstrap's image.
    unsafe extern "C" fn destroy(_: *mut c_void) {
        FACTORY_DROPS.fetch_add(1, Ordering::SeqCst);
    }

    /// Frees the original, header-only fixture allocation.
    unsafe extern "C" fn free(this: *mut c_void) {
        FACTORY_FREES.fetch_add(1, Ordering::SeqCst);
        // SAFETY: The header engine supplies the original Box on final weak.
        unsafe { drop(Box::from_raw(this.cast::<NcSharedLifetimeState>())) };
    }

    /// Vtable prefix advertising the exact fake factory interface identity.
    static VTABLE: IUnknownVTable = IUnknownVTable { interface_id: &FACTORY_INTERFACE };
    static CLASS_TABLE: neocogi_com::NcObjectUnknownVTable = neocogi_com::NcObjectUnknownVTable::ordinary(concat!(module_path!(), "::Allocation"));
    static CLASS: NcObjectTypeInfo = NcObjectTypeInfo {
        destroy_value: destroy,
        deallocate: free,
        interfaces: [CLASS_TABLE.as_unknown_ptr(), &VTABLE as *const _].as_ptr(),
        interface_count: 2,
    };

    /// Allocates and transfers one fake root factory reference.
    unsafe extern "C" fn acquire(_host: *const NcHostApi) -> NcFactoryResult {
        FACTORY_ACQUISITIONS.fetch_add(1, Ordering::SeqCst);
        let object = Box::new(NcSharedLifetimeState::new(&CLASS));
        let view = ComRaw {
            object: Box::into_raw(object).cast(),
            vtable: &VTABLE,
        };
        FACTORY_OBJECT.store(view.object, Ordering::SeqCst);
        let owner = NcRawSharedOwner { view };
        // SAFETY: The pair transfers the initial shared reference with the
        // exact fixture vtable and its matching lifecycle.
        unsafe { NcFactoryResult::__nc_from_validated_raw(owner) }
    }

    /// Minimal validated registry record used only by resolution tests.
    static DESCRIPTION: NcPluginDescriptor = NcPluginDescriptor {
        abi_magic: neocogi_com::NC_COM_ABI_MAGIC,
        abi_version: neocogi_com::NC_COM_ABI_VERSION,
        plugin_id: guid_from_qualified_name("nc.tests.acquisition"),
        qualified_name: NcStaticUtf8::from_static("nc.tests.acquisition"),
        plugin_version: NcStaticUtf8::from_static("1.0.0"),
        dependency_count: 0,
        dependencies: core::ptr::null(),
        root_factory: FACTORY_INTERFACE,
        acquire: Some(acquire),
    };

    /// Registers a fixture and invokes the stock host slot with its advertised identity.
    fn bind_from_host(description: &'static NcPluginDescriptor) -> NcBoundFactory {
        // SAFETY: The descriptor and all reachable storage remain immutable and live.
        let info = unsafe { crate::state::RuntimeState::global().register_plugin_descriptor(description) }.unwrap();
        // SAFETY: The process host issued this ordinal and the expected digest is immutable.
        let mut out = core::mem::MaybeUninit::uninit();
        assert_eq!(
            unsafe { ((*crate::initialize_process().runtime).bind_factory_plugin)(info.registration, description.root_factory, out.as_mut_ptr()) },
            neocogi_com::NC_OK
        );
        unsafe { out.assume_init() }
    }

    /// Confirms lookup and invocation transfer one identity-checked owner.
    #[test]
    fn activates_only_the_exact_factory_interface() {
        let _fixture = FIXTURE_LOCK.lock().unwrap();
        FACTORY_DROPS.store(0, Ordering::SeqCst);
        FACTORY_FREES.store(0, Ordering::SeqCst);
        let binding = bind_from_host(&DESCRIPTION);
        let result = unsafe { (binding.acquire)(binding.context) };
        // SAFETY: The stock host transfers the validated live fixture pair.
        let out = unsafe { result.try_into_raw_owner(FACTORY_INTERFACE) }.unwrap();
        assert_eq!(out.view.object, FACTORY_OBJECT.load(Ordering::SeqCst));
        assert_eq!(out.view.vtable, &VTABLE as *const IUnknownVTable);
        assert_eq!(FACTORY_FREES.load(Ordering::SeqCst), 0);
        // SAFETY: Successful acquisition transferred the fixture's initial owner.
        assert_eq!(unsafe { neocogi_com::testing::release_shared(out) }, 0);
        assert_eq!(FACTORY_FREES.load(Ordering::SeqCst), 1);
        assert_eq!(FACTORY_DROPS.load(Ordering::SeqCst), 1);
    }

    /// A nominal IID match cannot enter bootstrap with absent or different bytes.
    #[test]
    fn signature_mismatch_is_rejected_before_bootstrap() {
        let _fixture = FIXTURE_LOCK.lock().unwrap();
        FACTORY_ACQUISITIONS.store(0, Ordering::SeqCst);
        let mut registry = PluginRegistry::new();
        // SAFETY: DESCRIPTION and all referenced code/buffers are immutable statics.
        let (registration, _) = registry.insert(unsafe { prepare_factory_plugin(&DESCRIPTION, PluginOrigin::Static) }.unwrap());
        /// The fixture's exact digest is [7; 32]; differ only at its final byte.
        static DIFFERENT_LAST_BYTE: [u8; 32] = {
            let mut bytes = [7; 32];
            bytes[31] = 8;
            bytes
        };
        for signature in [NcAbiDigest::EMPTY, NcAbiDigest::from_static(&DIFFERENT_LAST_BYTE)] {
            let mismatched = NcInterfaceId::new(FACTORY_ID, signature);
            let error = resolve_factory(&registry, registration, mismatched).unwrap_err();
            assert_eq!(error.status, NC_E_ABI_VERSION);
            let identity = error.identity.unwrap();
            assert_eq!(identity.plugin, DESCRIPTION.plugin_id);
            assert_eq!(identity.interface, FACTORY_INTERFACE);
        }
        assert_eq!(
            resolve_factory(&registry, NcPluginRegistration::new(usize::MAX), FACTORY_INTERFACE)
                .unwrap_err()
                .status,
            NC_E_OUT_OF_RANGE
        );
        assert_eq!(FACTORY_ACQUISITIONS.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn failed_factory_bootstraps_report_their_distinct_admitted_identities() {
        use neocogi_com::{NC_DEBUG_SEVERITY_ERROR, NC_DEBUG_TYPE_RUNTIME, NC_E_CLOSED, NcDebugMessage, NcDebugMessengerCreateInfo};
        thread_local! {
            static EVENTS: std::cell::RefCell<Vec<(NcGuid, NcInterfaceId)>> = const { std::cell::RefCell::new(Vec::new()) };
        }
        unsafe extern "C" fn fail(_: *const NcHostApi) -> NcFactoryResult {
            NcFactoryResult::__nc_failure(NC_E_CLOSED)
        }
        unsafe extern "C" fn record(_: u32, _: u32, message: *const NcDebugMessage, _: *mut c_void) {
            // SAFETY: The host passes the entire message by reference for this callback.
            let message = unsafe { &*message };
            if message.status == NC_E_CLOSED {
                // Reentering the catalog would block if a catalog guard remained live.
                let api = crate::initialize_process().runtime;
                let _ = unsafe { ((*api).plugin_count)() };
                EVENTS.with(|events| events.borrow_mut().push((message.plugin_id, message.interface_id)));
            }
        }
        static FIRST: NcPluginDescriptor = NcPluginDescriptor {
            plugin_id: guid_from_qualified_name("nc.tests.failed-acquisition-first"),
            qualified_name: NcStaticUtf8::from_static("nc.tests.failed-acquisition-first"),
            acquire: Some(fail),
            ..DESCRIPTION
        };
        static SECOND: NcPluginDescriptor = NcPluginDescriptor {
            plugin_id: guid_from_qualified_name("nc.tests.failed-acquisition-second"),
            qualified_name: NcStaticUtf8::from_static("nc.tests.failed-acquisition-second"),
            acquire: Some(fail),
            ..DESCRIPTION
        };
        let first = bind_from_host(&FIRST);
        let second = bind_from_host(&SECOND);
        let info = NcDebugMessengerCreateInfo {
            size: core::mem::size_of::<NcDebugMessengerCreateInfo>(),
            severity_mask: NC_DEBUG_SEVERITY_ERROR,
            value_type_mask: NC_DEBUG_TYPE_RUNTIME,
            callback: Some(record),
            user_data: core::ptr::null_mut(),
        };
        let mut handle = 0;
        let debug = unsafe { &*crate::initialize_process().debug };
        assert_eq!(unsafe { (debug.create_messenger)(&info, &mut handle) }, neocogi_com::NC_OK);
        let statuses = [first, second].map(|bound| unsafe { (bound.acquire)(bound.context) }.status());
        unsafe { (debug.destroy_messenger)(handle) };
        assert_eq!(statuses, [NC_E_CLOSED; 2]);
        EVENTS.with(|events| assert_eq!(*events.borrow(), [(FIRST.plugin_id, FACTORY_INTERFACE), (SECOND.plugin_id, FACTORY_INTERFACE)]));
    }
}
