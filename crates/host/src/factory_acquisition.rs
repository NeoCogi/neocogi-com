//! Binds one registered root contract and forwards its factory transfers.
//!
//! Binding captures the process-lived descriptor while holding the catalog
//! read guard. Each later call uses that descriptor directly.

use neocogi_com::{NC_E_ABI_VERSION, NC_E_NOINTERFACE, NC_E_OUT_OF_RANGE, NcBoundFactory, NcInterfaceId, NcPluginRegistration, NcStatus};

use crate::plugin_registry::PluginRegistry;

/// Resolves the signed root contract of an issued ordinal without running implementation code.
pub(crate) fn resolve_factory(registry: &PluginRegistry, registration: NcPluginRegistration, expected: NcInterfaceId) -> Result<NcBoundFactory, NcStatus> {
    let registered = registry.plugin_at(registration).ok_or(NC_E_OUT_OF_RANGE)?;
    let description = registered.descriptor.get();
    if description.root_factory.iid != expected.iid {
        return Err(NC_E_NOINTERFACE);
    }
    if description.root_factory.abi_signature != expected.abi_signature {
        return Err(NC_E_ABI_VERSION);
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
        crate::api::emit_error(neocogi_com::NC_DEBUG_TYPE_RUNTIME, result.status(), "interface plugin acquisition failed");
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
            assert_eq!(resolve_factory(&registry, registration, mismatched).unwrap_err(), NC_E_ABI_VERSION);
        }
        assert_eq!(
            resolve_factory(&registry, NcPluginRegistration::new(usize::MAX), FACTORY_INTERFACE).unwrap_err(),
            NC_E_OUT_OF_RANGE
        );
        assert_eq!(FACTORY_ACQUISITIONS.load(Ordering::SeqCst), 0);
    }
}
