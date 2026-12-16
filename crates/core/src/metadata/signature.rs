//! Human-readable rendering of precomputed signature bytes for diagnostics.

use crate::NcAbiDigest;
use alloc::string::String;

/// Formats one ABI signature for diagnostics and inspection artifacts.
///
/// SHA-256 signatures use a stable algorithm prefix followed by lowercase
/// hexadecimal bytes. The returned string is diagnostic; compatibility compares
/// the raw [`NcAbiDigest`] bytes.
///
/// # Safety
///
/// `signature` must be empty or reference readable immutable bytes for this
/// call. Generated signatures and validated descriptors from pinned components
/// satisfy that contract.
pub unsafe fn format_abi_signature(signature: NcAbiDigest) -> String {
    let mut out = String::new();
    // SAFETY: The caller guarantees readable immutable backing for a present signature.
    let Some(bytes) = (unsafe { signature.as_digest() }) else {
        // Absence has no algorithm label; it is never unchecked compatibility.
        return out;
    };
    out.push_str("sha-256:");
    /// Lowercase digits used to format binary signature bytes.
    const HEX: &[u8; 16] = b"0123456789abcdef";
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}
