//! Index selection and checked completion of required root factory transfers.
//!
//! Resolution copies a validated bootstrap under the catalog read guard.
//! The caller drops the guard before invoking provider code.

use neocogi_com::{IUnknown, NC_E_ABI_VERSION, NC_E_NOINTERFACE, NC_E_OUT_OF_RANGE, NcAcquirePluginFactory, NcInterfaceId, NcPluginRegistration, NcStatus};

use crate::plugin_registry::PluginRegistry;

/// Resolves the signed root contract of an issued ordinal without running provider code.
pub(crate) fn resolve_factory(
    registry: &PluginRegistry,
    registration: NcPluginRegistration,
    expected: NcInterfaceId,
) -> Result<NcAcquirePluginFactory, NcStatus> {
    let registered = registry.plugin_at(registration).ok_or(NC_E_OUT_OF_RANGE)?;
    let description = registered.descriptor.get();
    if description.root_factory.iid != expected.iid {
        return Err(NC_E_NOINTERFACE);
    }
    if description.root_factory.abi_signature != expected.abi_signature {
        return Err(NC_E_ABI_VERSION);
    }
    Ok(description.acquire.expect("validated plugin descriptor has a bootstrap callback"))
}

/// Invokes the resolved bootstrap and validates its transferred owner record.
/// `Wire.accepted_factory_forward_preserves_record` models forwarding the
/// same object and signed root table to the SDK after completion.
///
/// # Safety
/// The callback is the process-lived bootstrap returned by resolution and
/// honors the admitted ABI. The expected digest remains readable and immutable
/// for this call. The caller releases the catalog guard before provider entry.
pub(crate) unsafe fn acquire_factory(acquire: NcAcquirePluginFactory, expected: NcInterfaceId) -> Result<neocogi_com::NcRawSharedOwner<IUnknown>, NcStatus> {
    // SAFETY: The resolved callback remains mapped and the stock host supplies
    // a coherent process-lived service graph. The callback grants the raw
    // completion contract and its selected arm's initialized storage.
    unsafe { acquire(crate::initialize_process()).__nc_complete(expected) }
}

#[cfg(test)]
mod tests {
    use core::ffi::c_void;
    use std::sync::atomic::{AtomicPtr, AtomicUsize, Ordering};

    use neocogi_com::{
        ComRaw, IUnknownVTable, NcRawSharedOwner, NcAbiDigest, NcFactoryResult, NcGuid, NcHostApi, NcPluginDescriptor, NcStaticUtf8, guid_from_qualified_name,
    };

    use neocogi_com::lifetime::{NcObjectTypeInfo, NcSharedLifetimeState, IUNKNOWN_VTABLE};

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
    static CLASS: NcObjectTypeInfo = NcObjectTypeInfo {
        destroy_value: destroy,
        deallocate: free,
        interfaces: [&IUNKNOWN_VTABLE as *const _, &VTABLE as *const _].as_ptr(),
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
    fn acquire_from_host(description: &'static NcPluginDescriptor) -> NcFactoryResult {
        // SAFETY: The descriptor and all reachable storage remain immutable and live.
        let info = unsafe { crate::state::RuntimeState::global().register_plugin_descriptor(description) }.unwrap();
        // SAFETY: The process host issued this ordinal and the expected digest is immutable.
        unsafe { ((*crate::initialize_process().runtime).acquire_factory_plugin)(info.registration, description.root_factory) }
    }

    /// Confirms lookup and invocation transfer one identity-checked owner.
    #[test]
    fn activates_only_the_exact_factory_interface() {
        let _fixture = FIXTURE_LOCK.lock().unwrap();
        FACTORY_DROPS.store(0, Ordering::SeqCst);
        FACTORY_FREES.store(0, Ordering::SeqCst);
        let result = acquire_from_host(&DESCRIPTION);
        // SAFETY: The stock host transfers the validated live fixture pair.
        let out = unsafe { result.__nc_complete(FACTORY_INTERFACE) }.unwrap();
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

    /// Rejected owned pairs are consumed once without asking for another projection.
    #[test]
    fn rejects_the_returned_projection_without_querying_it() {
        let _fixture = FIXTURE_LOCK.lock().unwrap();
        static DIFFERENT_SIGNATURE: [u8; 32] = {
            let mut bytes = [7; 32];
            bytes[31] = 8;
            bytes
        };
        for (name, expected, status) in [
            ("nc.tests.acquisition.wrong_iid", IUnknown::INTERFACE_ID, NC_E_NOINTERFACE),
            (
                "nc.tests.acquisition.wrong_digest",
                NcInterfaceId::new(FACTORY_ID, NcAbiDigest::from_static(&DIFFERENT_SIGNATURE)),
                NC_E_ABI_VERSION,
            ),
        ] {
            for counter in [&FACTORY_DROPS, &FACTORY_FREES] {
                counter.store(0, Ordering::SeqCst);
            }
            let description = Box::leak(Box::new(NcPluginDescriptor {
                plugin_id: guid_from_qualified_name(name),
                qualified_name: NcStaticUtf8::from_static(name),
                root_factory: expected,
                ..DESCRIPTION
            }));
            let result = acquire_from_host(description);
            assert_eq!(FACTORY_FREES.load(Ordering::SeqCst), 1);
            assert_eq!(FACTORY_DROPS.load(Ordering::SeqCst), 1);
            // SAFETY: The stock host result obeys the factory transfer contract.
            assert_eq!(unsafe { result.__nc_complete(expected) }.unwrap_err(), status);
        }
    }
}
