//! Owned complete plugin records and unregistered-library inspection.
//! Text and dependencies are copied; interface signatures remain in static or
//! pinned process-lived storage. No operation holds a catalog lock in user code.

use std::fmt;
use std::path::{Path, PathBuf};
use std::string::String;
use std::vec::Vec;

use crate::{
    ComInterface, ComArc, IUnknown, NC_COM_MAX_PLUGIN_DEPENDENCIES, NC_E_INVALID_ARG, NC_E_NOT_FOUND, NC_E_OUT_OF_RANGE, NC_E_POINTER, NC_OK, NcBoundFactory,
    NcPluginApi, NcPluginDescriptor, NcGuid, NcInterfaceId, NcPluginInfo, NcPluginRegistration, NcStatus,
};

use super::{RuntimeHandle, read_plugin_infos, read_utf8_view, status_to_result};

/// Owned inspection metadata for one registered plugin.
///
/// Look up a GUID from a [`RegisteredPlugin`] or enumeration. [`PluginOrigin`]
/// identifies static registration or the first successful dynamic load.
/// Text, paths and dependency GUIDs are owned copies; the factory signature view
/// remains backed by process-lived contract storage. This is a runtime output,
/// unlike the plugin-authored [`NcPluginDescriptor`] registration input.
/// Reading it does not acquire a factory, and changing it does not alter the catalog.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PluginInfo {
    /// Stable plugin identity.
    pub plugin_id: NcGuid,
    /// Qualified plugin name.
    pub qualified_name: String,
    /// Plugin version text.
    pub version: String,
    /// Static registration or the first successful dynamic library path.
    pub origin: PluginOrigin,
    /// Exact signed interface contract of the plugin's single factory.
    pub factory: FactoryInfo,
    /// Hard implementation GUIDs in declared order, copied from registration storage.
    pub dependencies: Vec<NcGuid>,
}

/// Owned provenance of a registered plugin, independent of native handles.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PluginOrigin {
    /// Metadata and code are supplied by statically linked process storage.
    Static,
    /// Registered from a trusted native export, including an explicit export facade.
    Dynamic {
        /// First successful caller path to the exporting library, preserved without reopening.
        path: PathBuf,
    },
}

/// The contract of a plugin's single factory, without acquiring a live object.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FactoryInfo {
    /// Exact IID and ABI signature in static or pinned contract storage.
    pub interface: NcInterfaceId,
}

/// Copyable access to one registered plugin on its issuing host.
///
/// Registration pins the implementation's metadata and code under the host contract.
/// Copying this handle acquires no COM reference. Each factory acquisition
/// runs the registered bootstrap and returns a separately owned reference.
///
/// ```compile_fail
/// use neocogi_com_sdk::{IUnknown, NcGuid};
///
/// fn acquire(guid: NcGuid) {
///     let _ = guid.acquire_root::<IUnknown>();
/// }
/// ```
#[derive(Clone, Copy)]
pub struct RegisteredPlugin {
    /// The admitted table that issued this registration.
    api: &'static NcPluginApi,
    /// Stable ordinal within the issuing table's catalog.
    registration: NcPluginRegistration,
    /// Plugin identity communicated to callers for diagnostics and selection.
    plugin_id: NcGuid,
    /// Exact process-lived contract used for erased acquisition.
    root_factory: NcInterfaceId,
}

impl RegisteredPlugin {
    /// Builds a handle from a successful registered view on its issuing table.
    /// Called only by the admitted runtime operations that receive this view.
    pub(super) fn issued(api: &'static NcPluginApi, info: NcPluginInfo) -> Self {
        Self {
            api,
            registration: info.registration,
            plugin_id: info.plugin_id,
            root_factory: info.factory.interface,
        }
    }

    /// Returns the registered plugin's identity.
    pub const fn plugin_id(&self) -> NcGuid {
        self.plugin_id
    }

    /// Selects this plugin's pinned origin on the same admitted host table.
    pub(crate) fn issuer_and_ordinal(&self) -> (&'static NcPluginApi, NcPluginRegistration) {
        (self.api, self.registration)
    }

    /// Checks the signed interface on the issuing host once. Binding never invokes
    /// the plugin. Every subsequent acquisition runs its bootstrap independently.
    pub fn bind_root<T: ComInterface>(&self) -> Result<BoundRoot<T>, NcStatus> {
        Ok(BoundRoot {
            binding: self.bind(T::INTERFACE_ID)?,
            interface: core::marker::PhantomData,
        })
    }

    /// Binds and acquires one root. Retain a `BoundRoot` for repeated acquisitions.
    pub fn acquire_root<T: ComInterface>(&self) -> Result<ComArc<T>, NcStatus> {
        self.bind_root::<T>()?.acquire()
    }

    /// Acquires the declared factory and returns the same owner as `ComArc<IUnknown>`.
    /// The allocation's first interface table supplies its `IUnknown` vtable.
    pub fn acquire_root_erased(&self) -> Result<ComArc<IUnknown>, NcStatus> {
        let binding = self.bind(self.root_factory)?;
        // SAFETY: A successful binding returns the declared root. Its first interface table
        // implements IUnknown and the result transfers one strong reference.
        unsafe { (binding.acquire)(binding.context).__nc_complete_erased() }
    }

    /// Captures the issuer's reusable callback and context for this exact contract.
    fn bind(&self, expected: NcInterfaceId) -> Result<NcBoundFactory, NcStatus> {
        let mut out = core::mem::MaybeUninit::uninit();
        // SAFETY: The issuing host supplied this ordinal. The requested contract
        // is static or pinned, and success initializes the complete binding.
        status_to_result(unsafe { (self.api.bind_factory_plugin)(self.registration, expected, out.as_mut_ptr()) })?;
        Ok(unsafe { out.assume_init() })
    }
}

/// Access to the exact root interface `T` on the host which issued the binding.
/// The host keeps implementation code pinned. Each acquisition transfers its own credit.
/// Callers may share this binding between threads, including for local interfaces.
/// Each returned owner follows `T`'s threading contract on its acquiring thread.
pub struct BoundRoot<T: ComInterface> {
    /// The process-lived callback and context from this registration's host.
    binding: NcBoundFactory,
    /// Records the result interface without granting any existing owner to a thread.
    interface: core::marker::PhantomData<fn() -> T>,
}

impl<T: ComInterface> BoundRoot<T> {
    /// Calls the bound implementation without looking up its registration or identity again.
    pub fn acquire(&self) -> Result<ComArc<T>, NcStatus> {
        // SAFETY: The bound callback transfers exactly T on a nonnegative status.
        unsafe { (self.binding.acquire)(self.binding.context).__nc_complete_typed::<T>() }
    }
}

impl fmt::Debug for RegisteredPlugin {
    /// Describes the registered identity without executing host callbacks.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RegisteredPlugin").field("plugin_id", &self.plugin_id).finish_non_exhaustive()
    }
}

/// Stack context that transfers a Rust `FnOnce` result through a C callback.
struct PluginDescriptorCallbackContext<F, R> {
    /// Rust callback consumed on first entry so repeated calls can be rejected.
    callback: Option<F>,
    /// Value produced synchronously by the callback on success.
    result: Option<R>,
}

/// Adapts the inspection ABI's plugin-descriptor callback to a Rust closure.
///
/// # Safety
/// The host must pass a borrowed, validated descriptor synchronously and pass back the
/// exact live, exclusively borrowed context supplied by the SDK. Other callers
/// of the general inspection API may choose their own nullable context.
unsafe extern "C" fn receive_plugin_descriptor<F, R>(plugin: *const NcPluginDescriptor, user_data: *mut core::ffi::c_void) -> NcStatus
where
    F: FnOnce(&NcPluginDescriptor) -> Result<R, NcStatus>,
{
    // SAFETY: `user_data` points to the live stack context supplied by
    // `with_plugin_library_descriptor`, and the runtime invokes this callback
    // synchronously before that call returns.
    let context = unsafe { &mut *user_data.cast::<PluginDescriptorCallbackContext<F, R>>() };
    let Some(callback) = context.callback.take() else {
        return NC_E_INVALID_ARG;
    };
    // SAFETY: The runtime guarantees a validated plugin-descriptor graph for the
    // duration of this callback.
    match callback(unsafe { &*plugin }) {
        Ok(result) => {
            context.result = Some(result);
            NC_OK
        }
        Err(status) => status.normalize_error(),
    }
}

impl RuntimeHandle {
    /// Opens a trusted plugin library and supplies its validated descriptor to a callback.
    ///
    /// This operation does not register the plugin, construct objects, or
    /// follow its declared plugin dependencies. The descriptor and every
    /// pointer reachable from it are borrowed for the duration of the callback.
    /// Copy any metadata needed after this method returns. A successfully opened module
    /// remains pinned until process exit, including when later inspection or
    /// `callback` fails.
    ///
    /// # Errors
    ///
    /// Returns a loader or descriptor-validation status, or the error returned
    /// by `callback`. A path that cannot be represented as UTF-8 returns
    /// [`NC_E_INVALID_ARG`].
    ///
    /// # Safety
    ///
    /// `path` must identify trusted code. Opening a dynamic library may execute
    /// arbitrary platform loader code. `callback` must not panic because Rust
    /// panics cannot unwind through the C callback boundary.
    pub unsafe fn with_plugin_library_descriptor<R, F>(&self, path: impl AsRef<Path>, callback: F) -> Result<R, NcStatus>
    where
        F: FnOnce(&NcPluginDescriptor) -> Result<R, NcStatus>,
    {
        let path = path.as_ref().to_str().ok_or(NC_E_INVALID_ARG)?;
        let mut context = PluginDescriptorCallbackContext { callback: Some(callback), result: None };
        // SAFETY: The caller accepted the trusted-library requirement. The
        // stack context stays live for the runtime's synchronous callback.
        let status = unsafe {
            (self.runtime_api().inspect_plugin_library_utf8)(
                path.as_ptr(),
                path.len(),
                Some(receive_plugin_descriptor::<F, R>),
                core::ptr::from_mut(&mut context).cast(),
            )
        };
        status_to_result(status)?;
        context.result.ok_or(NC_E_INVALID_ARG)
    }

    /// Wraps a complete registration already published by the linked host.
    /// No catalog lookup, allocation or factory acquisition occurs here.
    ///
    /// # Safety
    /// `info` must be the unchanged record issued by this runtime's append-only
    /// catalog. Its ordinal must name that registration on this exact table and
    /// its factory contract and backing must remain valid for the process lifetime.
    #[doc(hidden)]
    pub unsafe fn __registered_plugin(&self, info: NcPluginInfo) -> RegisteredPlugin {
        RegisteredPlugin::issued(self.runtime_api(), info)
    }

    /// Finds an already registered plugin by GUID without acquiring its factory.
    ///
    /// This allocation-free lookup returns `None` when this host has no such
    /// registration. An admitted host must return only `NC_OK` or
    /// `NC_E_NOT_FOUND` for a lookup with valid output storage.
    pub fn find_plugin(&self, plugin_id: NcGuid) -> Option<RegisteredPlugin> {
        self.raw_plugin_info(plugin_id).map(|info| RegisteredPlugin::issued(self.runtime_api(), info))
    }

    /// Returns one complete owned plugin record, or `None` for an unknown GUID.
    /// Metadata lookup never acquires a factory or reopens its provenance path.
    pub fn plugin_info(&self, plugin_id: NcGuid) -> Result<Option<PluginInfo>, NcStatus> {
        self.raw_plugin_info(plugin_id).map(owned_plugin_info).transpose()
    }

    /// Returns a coherent snapshot of complete records in registration order.
    /// One successful raw fill supplies every field; registration racing the
    /// preceding count is retried within the facade's allocation/retry bounds.
    pub fn plugins(&self) -> Result<Vec<PluginInfo>, NcStatus> {
        let api = self.runtime_api();
        let records = read_plugin_infos(
            || unsafe { (api.plugin_count)() },
            |out, capacity, out_len| unsafe { (api.plugin_infos)(out, capacity, out_len) },
        )?;
        let mut plugins = super::try_vec_with_capacity(records.len())?;
        for record in records {
            plugins.push(owned_plugin_info(record)?);
        }
        Ok(plugins)
    }

    /// Retrieves the complete borrowed record without allocating owned metadata.
    fn raw_plugin_info(&self, plugin_id: NcGuid) -> Option<NcPluginInfo> {
        let mut out = core::mem::MaybeUninit::uninit();
        // SAFETY: `out` is writable and initialized by a successful lookup.
        let status = unsafe { (self.runtime_api().plugin_info)(plugin_id, out.as_mut_ptr()) };
        match status {
            // SAFETY: NC_OK initialized one complete record, with process-lived views.
            NC_OK => Some(unsafe { out.assume_init() }),
            NC_E_NOT_FOUND => None,
            _ => panic!("host returned an invalid plugin lookup status: {status}"),
        }
    }
}

/// Validates scalar/array shape and copies the runtime's process-lived views.
/// Pointer readability comes from the admitted host-service contract, not these checks.
fn owned_plugin_info(info: NcPluginInfo) -> Result<PluginInfo, NcStatus> {
    let count = info.dependency_count;
    if count > NC_COM_MAX_PLUGIN_DEPENDENCIES {
        return Err(NC_E_OUT_OF_RANGE);
    }
    if count != 0 && info.dependencies.is_null() {
        return Err(NC_E_POINTER);
    }
    let mut dependencies = super::try_vec_with_capacity(count)?;
    if count != 0 {
        // SAFETY: Runtime records supply the descriptor's immutable, aligned,
        // process-lived dependency table. Destination GUID storage is independent.
        let borrowed = unsafe { core::slice::from_raw_parts(info.dependencies, count) };
        dependencies.extend(borrowed.iter().map(|dependency| dependency.plugin_id));
    }
    Ok(PluginInfo {
        plugin_id: info.plugin_id,
        qualified_name: read_utf8_view(info.qualified_name)?,
        version: read_utf8_view(info.version)?,
        origin: if info.library_path.len == 0 {
            PluginOrigin::Static
        } else {
            PluginOrigin::Dynamic {
                path: PathBuf::from(read_utf8_view(info.library_path)?),
            }
        },
        factory: FactoryInfo { interface: info.factory.interface },
        dependencies,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Reject malformed dependency shapes before reading memory or allocating;
    /// empty arrays accept null. These checks do not validate arbitrary pointers.
    #[test]
    fn owned_records_validate_dependency_shapes() {
        let mut raw = NcPluginInfo {
            plugin_id: NcGuid::nil(),
            qualified_name: crate::NcUtf8View::EMPTY,
            version: crate::NcUtf8View::EMPTY,
            library_path: crate::NcUtf8View::EMPTY,
            factory: crate::NcFactoryInfo { interface: crate::IUnknown::INTERFACE_ID },
            dependencies: core::ptr::null(),
            dependency_count: 0,
            registration: NcPluginRegistration::new(0),
        };
        assert!(owned_plugin_info(raw).unwrap().dependencies.is_empty());
        raw.dependency_count = 1;
        assert_eq!(owned_plugin_info(raw), Err(NC_E_POINTER));
        raw.dependency_count = NC_COM_MAX_PLUGIN_DEPENDENCIES + 1;
        assert_eq!(owned_plugin_info(raw), Err(NC_E_OUT_OF_RANGE));
    }
}
