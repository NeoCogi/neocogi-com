//! One shared plugin root selects independently compiled format implementations.
use neocogi_com_sdk::ComResult;
use neocogi_com_sdk::{ComArc, NcStatus, NcCopyFromBufferOffset, NC_E_NOINTERFACE, NC_E_INVALID_ARG};
use neocogi_com_sdk::serialization::*;
use crate::ncb::NcbFormat;
#[cfg(feature = "json")]
use crate::json::JsonFormat;

/// Stateless selection service; it owns no document sessions or application values.
#[neocogi_com_sdk::com_object(ISerializationPlugin)]
struct Formats;

impl ISerializationPlugin for Formats {
    /// NCB is always enabled. Refusal to allocate its owner leaves this root usable.
    fn default_format(&self) -> ComResult<ComArc<ISerializationFormatAbi>, NcStatus> {
        ComArc::try_new(NcbFormat).into()
    }
    /// Validate the name before allocating. Only a successful selection transfers an owner.
    fn format(&self, name: NcCopyFromBufferOffset<'_, u8>) -> ComResult<ComArc<ISerializationFormatAbi>, NcStatus> {
        if name.offset() != 0 {
            return ComResult::Err(NC_E_INVALID_ARG);
        }
        match core::str::from_utf8(name.as_slice()) {
            Ok("ncb") => self.default_format(),
            #[cfg(feature = "json")]
            Ok("json") => ComArc::try_new(JsonFormat::COUNTED).into(),
            #[cfg(feature = "json")]
            Ok("json-graph") => ComArc::try_new(JsonFormat::GRAPH).into(),
            Ok(_) => ComResult::Err(NC_E_NOINTERFACE),
            Err(_) => ComResult::Err(NC_E_INVALID_ARG),
        }
    }
}

/// Constructs a root directly with Rust's infallible allocation policy.
/// Acquire through the registered plugin to recover from allocation refusal.
pub fn factory() -> ComArc<ISerializationPluginAbi> {
    ComArc::new(Formats)
}

/// Both static and native acquisition return the allocation status without publishing a partial root.
#[neocogi_com_sdk::plugin(name = "nc.serialization")]
fn acquire(_runtime: neocogi_com_sdk::RuntimeHandle) -> Result<ComArc<ISerializationPluginAbi>, NcStatus> {
    ComArc::try_new(Formats)
}
