//! Runtime-selectable format COM objects and typed value traversal.
//!
//! The interfaces and value traits are shared with core; this facade provides
//! format API wrappers and implementation thunks. Concrete codecs, owning NCB/JSON session
//! state and NCB conveniences live in `neocogi-com-serialization`. Its scoped NCB
//! objects support allocation-free fixed buffers without a host runtime.

pub use neocogi_com::serialization::*;
#[rustfmt::skip]
mod implementations;
pub use implementations::*;
#[cfg(feature = "alloc")]
mod error;
#[cfg(feature = "alloc")]
pub use error::Error;

/// Selects a format through its shared COM factory and bounds each new document.
#[cfg(feature = "alloc")]
pub struct Format {
    /// Factory implementation may live in another linked artifact or plugin.
    object: crate::ComArc<ISerializationFormatAbi>,
    /// Per-document resource policy copied into each exclusive session.
    limits: Limits,
}
#[cfg(feature = "alloc")]
impl Format {
    /// Selects an arbitrary COM format implementation without linking a host implementation.
    pub fn new(object: crate::ComArc<ISerializationFormatAbi>, limits: Limits) -> Self {
        Self { object, limits }
    }
    /// Borrows the existing format factory for a caller-supplied host operation.
    #[cfg(feature = "runtime")]
    pub(crate) fn native_borrow(&self) -> crate::NcRawSharedBorrow<ISerializationFormatAbi> {
        crate::SharedBorrow::from_arc(&self.object).as_raw()
    }

    /// Returns the format limits already selected by its caller.
    #[cfg(feature = "runtime")]
    pub(crate) fn limits(&self) -> Limits {
        self.limits
    }
    /// Creates one independently mutable writer with implementation-owned output.
    pub fn serializer(&self) -> Result<crate::ComBox<ISerializerAbi>, crate::NcStatus> {
        Self::open_serializer(self.object.as_com_ref(), self.limits)
    }

    /// Opens a writer through the caller's exact format method borrow.
    #[doc(hidden)]
    pub fn open_serializer(factory: crate::ComRef<'_, ISerializationFormatAbi>, limits: Limits) -> Result<crate::ComBox<ISerializerAbi>, crate::NcStatus> {
        factory.create_serializer(
            limits.bytes as u64,
            u32::try_from(limits.elements).map_err(|_| crate::NC_E_OUT_OF_RANGE)?,
            u32::try_from(limits.depth).map_err(|_| crate::NC_E_OUT_OF_RANGE)?,
            limits.values as u64,
        )
    }
    /// Creates an owning source; the implementation copies input before returning.
    pub fn deserializer(&self, bytes: &[u8]) -> Result<crate::ComBox<IDeserializerAbi>, crate::NcStatus> {
        Self::open_deserializer(self.object.as_com_ref(), bytes, self.limits)
    }

    /// Opens a source directly through the caller's exact method borrow.
    #[doc(hidden)]
    pub fn open_deserializer(
        factory: crate::ComRef<'_, ISerializationFormatAbi>,
        bytes: &[u8],
        limits: Limits,
    ) -> Result<crate::ComBox<IDeserializerAbi>, crate::NcStatus> {
        if bytes.len() > limits.bytes {
            return Err(crate::NC_E_OUT_OF_RANGE);
        }
        factory.create_deserializer(
            crate::NcCopyFromBufferOffset::new(0, bytes),
            limits.bytes as u64,
            u32::try_from(limits.elements).map_err(|_| crate::NC_E_OUT_OF_RANGE)?,
            u32::try_from(limits.depth).map_err(|_| crate::NC_E_OUT_OF_RANGE)?,
            limits.values as u64,
        )
    }
    /// Writes a complete typed document and copies its committed bytes locally.
    pub fn serialize<T: crate::ComSerialize + ?Sized>(&self, value: &T) -> Result<crate::__alloc::vec::Vec<u8>, Error> {
        self.write_document(value, true, |status, writer| match writer {
            Some(writer) => Error::capture(status, writer),
            None => Error::from(status),
        })
    }
    /// Writes a complete document for a caller that needs only the status.
    ///
    /// Failed sessions are discarded without automatic failure reporting or
    /// copying diagnostics. The value may still report a failure explicitly.
    #[doc(hidden)]
    pub fn serialize_status<T: crate::ComSerialize + ?Sized>(&self, value: &T) -> Result<crate::__alloc::vec::Vec<u8>, crate::NcStatus> {
        self.write_document(value, false, |status, _| status)
    }
    /// Owns one session through the write, commit and checked output copy.
    fn write_document<T: crate::ComSerialize + ?Sized, E>(
        &self,
        value: &T,
        report_failure: bool,
        make_error: impl Fn(crate::NcStatus, Option<&crate::ComBox<ISerializerAbi>>) -> E,
    ) -> Result<crate::__alloc::vec::Vec<u8>, E> {
        let mut writer = self.serializer().map_err(|status| make_error(status, None))?;
        Serializer::new(writer.as_com_mut())
            .write_root(value, report_failure)
            .map_err(|status| make_error(status, Some(&writer)))?;
        let output = writer.query_ref::<ISerializationOutputAbi>().map_err(|status| make_error(status, None))?;
        Self::copy_output(output, self.limits.bytes).map_err(|status| make_error(status, None))
    }
    /// Checks both output counts before returning the copied committed bytes.
    pub(crate) fn copy_output(output: crate::ComRef<'_, ISerializationOutputAbi>, maximum: usize) -> Result<crate::__alloc::vec::Vec<u8>, crate::NcStatus> {
        let native_len = output.byte_len()?;
        neocogi_com::check_buffer_output::<u8>(native_len)?;
        let len = usize::try_from(native_len).map_err(|_| crate::NC_E_OUT_OF_RANGE)?;
        if len > maximum {
            return Err(crate::NC_E_OUT_OF_RANGE);
        }
        let mut bytes = crate::NcOutputBuffer::<u8>::new();
        let written = usize::try_from(output.copy_to(bytes.output(0, len))?).map_err(|_| crate::NC_E_OUT_OF_RANGE)?;
        if written != len || bytes.len() != len {
            return Err(crate::NC_E_INVALID_ARG);
        }
        Ok(bytes.into_vec())
    }
    /// Constructs a typed value and rejects trailing input before returning it.
    pub fn deserialize<T: crate::ComDeserialize>(&self, bytes: &[u8]) -> Result<T, Error> {
        let mut reader = self.deserializer(bytes)?;
        let result = Deserializer::with_limits(reader.as_com_mut(), self.limits).deserialize();
        result.map_err(|status| Error::capture(status, &reader))
    }
}
