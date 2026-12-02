//! Allocation-free access admitted from one host's immutable C service graph.
//!
//! The handle is available without std or the optional runtime API methods so
//! an implementation can receive/retain supplied access without discovering or owning an
//! implementation. Rich runtime and persistence API wrappers remain capability-gated.

use core::fmt;

use crate::{NC_COM_ABI_VERSION, NcDebugApi, NcHostApi, NcPersistenceApi, NcPluginApi, NcStatus, validate_host_api};

/// Copyable access to the selected host's process-lived runtime services.
///
/// Copying this handle copies three immutable table references. It initializes,
/// allocates and owns no registry. Plugin acquisition receives it from the host;
/// reusable libraries accept it from their caller. There is no Default/global
/// discovery or safe constructor from arbitrary foreign storage. Access may cross
/// threads: admitted host callbacks support concurrent calls. Caller-owned
/// persistence contexts retain their separate thread-local/exclusive contract.
#[derive(Clone, Copy)]
pub struct RuntimeHandle {
    /// Admitted plugin/catalog operations whose callbacks execute in the host.
    pub(crate) runtime: &'static NcPluginApi,
    /// Diagnostics operations from the same immutable host service graph.
    pub(crate) debug: &'static NcDebugApi,
    /// Persistence operations retained by every context created through access.
    pub(crate) persistence: &'static NcPersistenceApi,
}

impl RuntimeHandle {
    /// Checks a raw host service graph at its first independent ingress.
    ///
    /// Prefix checks reject null/short/incompatible tables before complete typed
    /// borrows. Admission invokes no callbacks and retains no outer-record
    /// identity; the handle stores only references to the three service tables.
    ///
    /// # Safety
    ///
    /// The pointer satisfies `validate_host_api`'s readable-prefix contract. On
    /// supported layouts the complete reachable tables and callable code remain
    /// immutable and valid for process/Wasm-instance lifetime and describe the
    /// same host owner. Host entrypoints support concurrent access through handle
    /// copies; opaque caller-owned contexts retain their documented thread and
    /// exclusive-borrow requirements. Registered views carry stable ordinals
    /// from this plugin table and process-lived root identities. Binding checks
    /// the requested signed identity once. The bound callback uses its issuing
    /// host and honors the shared transfer and threading contracts on every call.
    /// Checks cannot prove these obligations; a static outer record alone
    /// does not establish raw child lifetimes.
    pub unsafe fn try_from_host_api(host: *const NcHostApi) -> Result<Self, NcStatus> {
        // SAFETY: The caller supplies the validator's prefix/backing obligations.
        let status = unsafe { validate_host_api(host) };
        if status.is_err() {
            return Err(status);
        }
        Ok(unsafe { Self::__from_validated_host_api(host) })
    }

    /// Borrows the tables of a host graph already checked at its independent ingress.
    ///
    /// # Safety
    /// `host` is a complete, current, coherent graph meeting all the process-lived
    /// table and threading guarantees of `try_from_host_api`.
    #[doc(hidden)]
    pub unsafe fn __from_validated_host_api(host: *const NcHostApi) -> Self {
        // SAFETY: Admission established all current sizes/versions. The caller
        // separately guarantees valid immutable process-lived child tables/code.
        let host = unsafe { &*host };
        Self {
            // SAFETY: Complete child tables and their lifetimes are promised above.
            runtime: unsafe { &*host.runtime },
            // SAFETY: Same immutable process-lived host graph.
            debug: unsafe { &*host.debug },
            // SAFETY: Same immutable process-lived host graph.
            persistence: unsafe { &*host.persistence },
        }
    }

    /// Returns the admitted native ABI version for this host.
    pub const fn abi_version(&self) -> u32 {
        NC_COM_ABI_VERSION
    }
}

impl fmt::Debug for RuntimeHandle {
    /// Describes admitted layouts without executing host callbacks or discovery.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RuntimeHandle")
            .field("abi_version", &self.abi_version())
            .field("runtime_table_bytes", &self.runtime.size)
            .field("debug_table_bytes", &self.debug.size)
            .field("persistence_table_bytes", &self.persistence.size)
            .finish()
    }
}
