//! Independently built libraries for native ABI admission and live calls.

use neocogi_com_sdk::{NcStatus, persistence::IObjectChildrenAbi};
#[cfg(feature = "current")]
use neocogi_com_sdk::{ComArc, IUnknown, NC_E_OUT_OF_RANGE, persistence::IObjectChildren};

/// Records any call the parent process expects to detect across the image boundary.
fn record_call(value: &[u8]) {
    let path = std::env::var_os("NC_ABI_ADMISSION_TRACE").expect("parent supplies call trace path");
    std::fs::write(path, value).expect("write call trace");
}

/// Ordinary implementation-local object for the compatible control.
#[cfg(feature = "current")]
#[neocogi_com_sdk::com_object(neocogi_com_sdk::persistence::IObjectChildren)]
struct EmptyChildren;

#[cfg(feature = "current")]
impl IObjectChildren for EmptyChildren {
    fn count(&self) -> Result<u32, NcStatus> {
        Ok(0)
    }
    fn get(&self, _index: u32) -> Result<ComArc<IUnknown>, NcStatus> {
        Err(NC_E_OUT_OF_RANGE)
    }
}

/// The generated adapter uses the host graph already admitted by the runtime.
#[cfg(feature = "current")]
#[neocogi_com_sdk::plugin(name = "nc.tests.abi_admission")]
fn acquire(_runtime: neocogi_com_sdk::RuntimeHandle) -> Result<ComArc<IObjectChildrenAbi>, NcStatus> {
    record_call(b"current");
    Ok(ComArc::new(EmptyChildren))
}

#[cfg(not(feature = "current"))]
mod rejected {
    use super::{IObjectChildrenAbi, NcStatus, record_call};
    use neocogi_com_sdk::{
        ComInterface, NC_COM_ABI_MAGIC, NC_COM_ABI_VERSION, NC_E_CLOSED, NC_E_POINTER, NC_OK, NcFactoryResult, NcHostApi, NcPluginDescriptor, NcStaticUtf8,
        guid_from_qualified_name,
    };

    /// Valid metadata and the same signed root as the compatible control.
    /// Cases using the stable getter differ in one header field.
    static DESCRIPTOR: NcPluginDescriptor = NcPluginDescriptor {
        // A superseded WIP binary used this tag with the same ABI number.
        abi_magic: if cfg!(feature = "wrong-marker") { 0x4e43_415a } else { NC_COM_ABI_MAGIC },
        abi_version: if cfg!(any(feature = "wrong-marker", feature = "retired-getter")) {
            NC_COM_ABI_VERSION
        } else {
            NC_COM_ABI_VERSION + 1
        },
        plugin_id: guid_from_qualified_name("nc.tests.abi_admission"),
        qualified_name: NcStaticUtf8::from_static("nc.tests.abi_admission"),
        plugin_version: NcStaticUtf8::from_static(env!("CARGO_PKG_VERSION")),
        dependency_count: 0,
        dependencies: core::ptr::null(),
        root_factory: IObjectChildrenAbi::INTERFACE_ID,
        acquire: Some(unexpected_acquire),
    };

    /// Leaves evidence if a rejected descriptor reaches its authored callback.
    unsafe extern "C" fn unexpected_acquire(_host: *const NcHostApi) -> NcFactoryResult {
        record_call(b"unexpected acquisition");
        NcFactoryResult::__nc_failure(NC_E_CLOSED)
    }

    /// Returns static descriptor storage using the fixed C getter signature.
    ///
    /// # Safety
    /// A nonnull `out` is aligned and writable for one descriptor pointer.
    #[cfg_attr(feature = "retired-getter", unsafe(export_name = "nc_get_plugin_descriptor_v3"))]
    #[cfg_attr(not(feature = "retired-getter"), unsafe(no_mangle))]
    unsafe extern "C" fn nc_get_plugin_descriptor(out: *mut *const NcPluginDescriptor) -> NcStatus {
        if cfg!(feature = "retired-getter") {
            record_call(b"unexpected getter");
        }
        if out.is_null() {
            return NC_E_POINTER;
        }
        // SAFETY: The caller grants one pointer write. The descriptor stays mapped.
        unsafe { out.write(&DESCRIPTOR) };
        NC_OK
    }
}
