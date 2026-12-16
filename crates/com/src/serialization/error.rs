//! Caller-owned diagnostic values copied through COM; no Rust error crosses an ABI.
use super::ISerializationDiagnosticsAbi;
use crate::{ComInterface, NcOutput, NcStatus};
use crate::__alloc::string::{String, ToString};

/// A failed document operation with its implementation's preserved first diagnostic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    /// Original operation status; diagnostic-query failures never replace it.
    pub status: NcStatus,
    /// Human-readable format, syntax or typed-schema failure.
    pub message: String,
    /// Logical field/index path rooted at `$`, when supplied by the implementation.
    pub path: String,
    /// Zero-based format cursor or offending source byte, when known.
    pub byte_offset: Option<u64>,
    /// One-based source line, when the parser supplies one.
    pub line: Option<u32>,
    /// One-based source column, when the parser supplies one.
    pub column: Option<u32>,
}
impl Error {
    /// Creates a diagnostic before any session/location exists.
    pub fn new(status: NcStatus, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
            path: "$".to_string(),
            byte_offset: None,
            line: None,
            column: None,
        }
    }
    /// Copies immutable details while the caller still retains the failed session.
    /// Implementation details describe this operation only if their status agrees.
    pub fn capture<I: ComInterface>(status: NcStatus, source: &crate::ComBox<I>) -> Self {
        let mut result = Self::from(status);
        let Ok(details) = source.query_ref::<ISerializationDiagnosticsAbi>() else {
            return result;
        };
        let crate::ComResult::Ok(metadata) = details.metadata() else {
            return result;
        };
        if metadata.status != status {
            return result;
        }
        if let Some(message) = copied(metadata.message_len, |output| details.copy_message(output).into_result()) {
            result.message = message;
        }
        if let Some(path) = copied(metadata.path_len, |output| details.copy_path(output).into_result()) {
            result.path = path;
        }
        result.byte_offset = (metadata.byte_offset != u64::MAX).then_some(metadata.byte_offset);
        result.line = (metadata.line != 0).then_some(metadata.line);
        result.column = (metadata.column != 0).then_some(metadata.column);
        result
    }
}
/// Admits a bounded foreign diagnostic before allocating local UTF-8 storage.
fn copied(len: u64, copy: impl FnOnce(NcOutput<'_, u8>) -> Result<u32, NcStatus>) -> Option<String> {
    let len = usize::try_from(len).ok()?;
    if len > 65_536 {
        return None;
    }
    let mut bytes = crate::NcOutputBuffer::<u8>::new();
    let written = usize::try_from(copy(bytes.output(0, len)).ok()?).ok()?;
    if written != len || bytes.len() != len {
        return None;
    }
    String::from_utf8(bytes.into_vec()).ok()
}
impl From<NcStatus> for Error {
    /// Retains failures that precede a session or lack a usable diagnostic projection.
    fn from(status: NcStatus) -> Self {
        Self::new(status, "serialization operation failed")
    }
}
impl core::fmt::Display for Error {
    /// Displays logical context and source coordinates without requiring raw ABI access.
    fn fmt(&self, out: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(out, "{} at {}", self.message, self.path)?;
        if let (Some(line), Some(column)) = (self.line, self.column) {
            write!(out, " (line {line}, column {column})")?;
        } else if let Some(offset) = self.byte_offset {
            write!(out, " (byte {offset})")?;
        }
        write!(out, ": status {}", self.status.code())
    }
}
impl core::error::Error for Error {}
