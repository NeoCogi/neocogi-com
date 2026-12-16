//! Shared read-only diagnostic projection. Strings are copied only when a caller
//! asks for them; successful document traversal allocates no diagnostic objects.
use neocogi_com_sdk::{NcStatus, NcOutputWriter, NC_E_INVALID_ARG, NC_E_OUT_OF_RANGE};
use alloc::string::String;

/// Appends UTF-8 after admitting its storage in the current allocator.
pub(crate) fn append_text(output: &mut String, value: &str) -> Result<(), NcStatus> {
    output.try_reserve(value.len()).map_err(|_| neocogi_com_sdk::NC_E_OUT_OF_MEMORY)?;
    output.push_str(value);
    Ok(())
}

/// Copies borrowed text without aborting on allocation refusal.
pub(crate) fn copy_text(value: &str) -> Result<String, NcStatus> {
    let mut output = String::new();
    append_text(&mut output, value)?;
    Ok(output)
}

/// Fallible formatting for optional JSON diagnostic details.
#[cfg(feature = "json")]
#[derive(Default)]
pub(crate) struct Text(pub String);

#[cfg(feature = "json")]
impl core::fmt::Write for Text {
    fn write_str(&mut self, value: &str) -> core::fmt::Result {
        append_text(&mut self.0, value).map_err(|_| core::fmt::Error)
    }
}

/// Borrowed first-failure data, never transferred as a Rust value through COM.
pub(crate) struct Details<'a> {
    /// Original operation status, independent of the diagnostic query's status.
    pub status: NcStatus,
    /// Stable implementation-owned UTF-8 until the session is destroyed.
    pub message: &'a str,
    /// Logical path or `$` when only a byte cursor is available.
    pub path: &'a str,
    /// Source byte/cursor, with u64::MAX representing unavailable coordinates.
    pub offset: u64,
    /// One-based line, or zero for formats/operations without line information.
    pub line: u32,
    /// One-based column, or zero when unavailable.
    pub column: u32,
}
/// Copies one whole diagnostic string without publishing a short prefix.
pub(crate) fn copy(value: &str, mut output: NcOutputWriter<'_, u8>) -> Result<u32, NcStatus> {
    if output.offset() != 0 {
        return Err(NC_E_INVALID_ARG);
    }
    let length = u32::try_from(value.len()).map_err(|_| NC_E_OUT_OF_RANGE)?;
    output.extend_from_slice(value.as_bytes())?;
    Ok(length)
}
/// Derives the identical read-only COM surface for each concrete session's
/// borrowed `details` method, without retaining or erasing the implementation.
macro_rules! diagnostic_projection {
    ($object:ty) => {
        impl neocogi_com_sdk::serialization::ISerializationDiagnostics for $object {
            fn metadata(&self) -> neocogi_com_sdk::ComResult<neocogi_com_sdk::serialization::DiagnosticInfo, neocogi_com_sdk::NcStatus> {
                neocogi_com_sdk::ComResult::from_fn(|| {
                    let details = self.details()?;
                    Ok(neocogi_com_sdk::serialization::DiagnosticInfo {
                        status: details.status,
                        byte_offset: details.offset,
                        line: details.line,
                        column: details.column,
                        message_len: details.message.len() as u64,
                        path_len: details.path.len() as u64,
                    })
                })
            }
            fn copy_message(&self, output: neocogi_com_sdk::NcOutputWriter<'_, u8>) -> neocogi_com_sdk::ComResult<u32, neocogi_com_sdk::NcStatus> {
                neocogi_com_sdk::ComResult::from_fn(|| $crate::diagnostics::copy(self.details()?.message, output))
            }
            fn copy_path(&self, output: neocogi_com_sdk::NcOutputWriter<'_, u8>) -> neocogi_com_sdk::ComResult<u32, neocogi_com_sdk::NcStatus> {
                neocogi_com_sdk::ComResult::from_fn(|| $crate::diagnostics::copy(self.details()?.path, output))
            }
        }
    };
}
