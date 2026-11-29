//! Index selection and checked completion of required root factory transfers.
//!
//! Resolution copies a validated bootstrap under the catalog read guard.
//! The caller drops the guard before invoking provider code.

use neocogi_com::{ComRaw, IUnknown, NC_E_ABI_VERSION, NC_E_NOINTERFACE, NC_E_OUT_OF_RANGE, NcAcquirePluginFactory, NcInterfaceId, NcPluginRegistration, NcStatus};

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

/// Invokes the resolved bootstrap and validates its transferred pair.
/// `Wire.accepted_factory_forward_preserves_pair` models forwarding the
/// same object and signed root table to the SDK after completion.
///
/// # Safety
/// The callback is the process-lived bootstrap returned by resolution and
/// honors the admitted ABI. The expected digest remains readable and immutable
/// for this call. The caller releases the catalog guard before provider entry.
pub(crate) unsafe fn acquire_factory(acquire: NcAcquirePluginFactory, expected: NcInterfaceId) -> Result<ComRaw<IUnknown>, NcStatus> {
    // SAFETY: The resolved callback remains mapped and the stock host supplies
    // a coherent process-lived service graph. The callback grants the raw
    // completion contract and its selected arm's initialized storage.
    unsafe { acquire(crate::initialize_process()).__nc_complete(expected) }
}

#[cfg(test)]
mod tests {
    use core::ffi::c_void;
    use std::sync::atomic::{AtomicPtr, AtomicU32, AtomicUsize, Ordering};

    use neocogi_com::{
        IUnknownVTable, NC_E_POINTER, NC_OK, NcAbiDigest, NcFactoryResult, NcGuid, NcHostApi, NcPluginDescriptor, NcStaticUtf8, guid_from_qualified_name,
    };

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
    /// Counts lifecycle calls made during acquisition, before caller cleanup.
    static FACTORY_QUERIES: AtomicUsize = AtomicUsize::new(0);
    /// Counts AddRef separately from queries that might retain then release.
    static FACTORY_RETAINS: AtomicUsize = AtomicUsize::new(0);
    /// Counts consumption of rejected transfers before caller cleanup.
    static FACTORY_RELEASES: AtomicUsize = AtomicUsize::new(0);
    /// Address actually transferred by the fixture bootstrap.
    static FACTORY_OBJECT: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());

    /// Minimal owned COM storage used to exercise acquisition ownership rules.
    #[repr(C)]
    struct TestFactory {
        /// Reference count shared by the fixture's one projection.
        references: AtomicU32,
    }

    /// Returns the same fixture projection when its complete identity matches.
    unsafe extern "C" fn query_interface(this: *mut c_void, requested: *const NcInterfaceId, out: *mut neocogi_com::ComRaw<IUnknown>) -> NcStatus {
        FACTORY_QUERIES.fetch_add(1, Ordering::SeqCst);
        if this.is_null() || requested.is_null() || out.is_null() {
            return NC_E_POINTER;
        }
        // SAFETY: The caller grants one output write.
        unsafe { *out = neocogi_com::ComRaw::null() };
        // SAFETY: Non-null requested identity remains readable for the call.
        let requested = unsafe { &*requested };
        if requested.iid != FACTORY_INTERFACE.iid {
            return NC_E_NOINTERFACE;
        }
        if requested.abi_signature != FACTORY_INTERFACE.abi_signature {
            return NC_E_ABI_VERSION;
        }
        // SAFETY: The paired table describes this live fixture allocation.
        unsafe { add_ref(this) };
        // SAFETY: `out` is writable and this fixture has one projection address.
        unsafe { *out = neocogi_com::ComRaw { object: this, vtable: &VTABLE } };
        NC_OK
    }

    /// Adds one owned reference to the live fixture allocation.
    unsafe extern "C" fn add_ref(this: *mut c_void) -> u32 {
        FACTORY_RETAINS.fetch_add(1, Ordering::SeqCst);
        // SAFETY: The paired table receives its live allocation directly.
        let object = unsafe { &*this.cast::<TestFactory>() };
        object.references.fetch_add(1, Ordering::Relaxed) + 1
    }

    /// Releases one reference and destroys the fixture at zero.
    unsafe extern "C" fn release(this: *mut c_void) -> u32 {
        FACTORY_RELEASES.fetch_add(1, Ordering::SeqCst);
        // SAFETY: The paired table receives its live allocation directly.
        let object = unsafe { &*this.cast::<TestFactory>() };
        let previous = object.references.fetch_sub(1, Ordering::Release);
        let remaining = previous - 1;
        if remaining == 0 {
            std::sync::atomic::fence(Ordering::Acquire);
            FACTORY_DROPS.fetch_add(1, Ordering::SeqCst);
            // SAFETY: The final unique reference rebuilds the original Box once.
            unsafe { drop(Box::from_raw(this.cast::<TestFactory>())) };
        }
        remaining
    }

    /// Vtable prefix advertising the exact fake factory interface identity.
    static VTABLE: IUnknownVTable = IUnknownVTable {
        interface_id: &FACTORY_INTERFACE,
        query_interface,
        add_ref,
        release,
        downgrade: None,
    };

    /// Allocates and transfers one fake root factory reference.
    unsafe extern "C" fn acquire(_host: *const NcHostApi) -> NcFactoryResult {
        FACTORY_ACQUISITIONS.fetch_add(1, Ordering::SeqCst);
        let object = Box::new(TestFactory { references: AtomicU32::new(1) });
        let owner = ComRaw {
            object: Box::into_raw(object).cast(),
            vtable: &VTABLE,
        };
        FACTORY_OBJECT.store(owner.object, Ordering::SeqCst);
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
        FACTORY_QUERIES.store(0, Ordering::SeqCst);
        FACTORY_RETAINS.store(0, Ordering::SeqCst);
        FACTORY_RELEASES.store(0, Ordering::SeqCst);
        let result = acquire_from_host(&DESCRIPTION);
        // SAFETY: The stock host transfers the validated live fixture pair.
        let out = unsafe { result.__nc_complete(FACTORY_INTERFACE) }.unwrap();
        assert_eq!(out.object, FACTORY_OBJECT.load(Ordering::SeqCst));
        assert_eq!(out.vtable, &VTABLE as *const IUnknownVTable);
        assert_eq!(FACTORY_QUERIES.load(Ordering::SeqCst), 0);
        assert_eq!(FACTORY_RETAINS.load(Ordering::SeqCst), 0);
        assert_eq!(FACTORY_RELEASES.load(Ordering::SeqCst), 0);
        // SAFETY: Successful acquisition transferred the fixture's initial owner.
        unsafe { ((*out.vtable).release)(out.object) };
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
            for counter in [&FACTORY_DROPS, &FACTORY_QUERIES, &FACTORY_RETAINS, &FACTORY_RELEASES] {
                counter.store(0, Ordering::SeqCst);
            }
            let description = Box::leak(Box::new(NcPluginDescriptor {
                plugin_id: guid_from_qualified_name(name),
                qualified_name: NcStaticUtf8::from_static(name),
                root_factory: expected,
                ..DESCRIPTION
            }));
            let result = acquire_from_host(description);
            assert_eq!(FACTORY_QUERIES.load(Ordering::SeqCst), 0);
            assert_eq!(FACTORY_RETAINS.load(Ordering::SeqCst), 0);
            assert_eq!(FACTORY_RELEASES.load(Ordering::SeqCst), 1);
            assert_eq!(FACTORY_DROPS.load(Ordering::SeqCst), 1);
            // SAFETY: The stock host result obeys the factory transfer contract.
            assert_eq!(unsafe { result.__nc_complete(expected) }, Err(status));
        }
    }
}
