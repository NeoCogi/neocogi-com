//! Owned NCB COM sessions whose boxes provide exclusive access to codec state.
use neocogi_com_sdk::ComResult;
use neocogi_com_sdk::serialization::*;
use crate::ncb as binary;
use neocogi_com_sdk::{ComBox, NcStatus, NC_E_INVALID_ARG, NcOutputWriter};

/// Owns one NCB document session; finishing freezes its bytes for output queries.
#[neocogi_com_sdk::com_object(interfaces(ISerializer, ISerializationOutput, ISerializationDiagnostics), ownership = exclusive, persist = false)]
pub struct NcbSerializer {
    /// Concrete codec state, accessed through the session's exclusive borrow.
    encoder: binary::Encoder<'static>,
    /// Optional application message copied only on a schema failure.
    message: Option<neocogi_com_sdk::__alloc::string::String>,
}

/// Owns immutable input and a mutable typed decoding cursor.
#[neocogi_com_sdk::com_object(interfaces(IDeserializer, ISerializationDiagnostics), ownership = exclusive, persist = false)]
pub struct NcbDeserializer {
    /// Owned input remains valid through every call and is released with the object.
    source: Source,
    /// Optional application schema message, never a borrowed foreign string.
    message: Option<neocogi_com_sdk::__alloc::string::String>,
}

/// Stateless shared factory whose document sessions each have exclusive ownership.
#[neocogi_com_sdk::com_object(ISerializationFormat)]
pub struct NcbFormat;

impl NcbSerializer {
    /// Allocates the sole owner of a fresh NCB format object; no host is linked.
    pub fn create(limits: Limits) -> Result<ComBox<ISerializerAbi>, binary::Error> {
        Self::session(limits).map_err(Into::into)
    }

    /// Creates the one owning writer, retaining its typed header failure if needed.
    fn session(limits: Limits) -> Result<ComBox<ISerializerAbi>, binary::Failure> {
        let value = Self {
            encoder: binary::Encoder::owned(limits)?,
            message: None,
        };
        ComBox::try_new(value).map_err(|status| binary::Failure::new(status, 0, "serializer allocation failed"))
    }
}
impl NcbDeserializer {
    /// Allocates one exclusive source object after admitting the document header.
    pub fn create(bytes: neocogi_com_sdk::__alloc::vec::Vec<u8>, limits: Limits) -> Result<ComBox<IDeserializerAbi>, binary::Error> {
        let value = Self {
            source: Source::Ready(binary::Decoder::new(bytes, limits)?),
            message: None,
        };
        ComBox::try_new(value).map_err(|status| binary::Failure::new(status, 0, "deserializer allocation failed").into())
    }
}
impl ISerializer for NcbSerializer {
    /// Delegates serialize_unit to the canonical NCB format state.
    fn serialize_unit(&mut self) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        <binary::Encoder as ISerializer>::serialize_unit(&mut self.encoder)
    }
    /// Delegates serialize_bool to the canonical NCB format state.
    fn serialize_bool(&mut self, value: ::core::primitive::bool) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        <binary::Encoder as ISerializer>::serialize_bool(&mut self.encoder, value)
    }
    /// Delegates serialize_u8 to the canonical NCB format state.
    fn serialize_u8(&mut self, value: ::core::primitive::u8) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        <binary::Encoder as ISerializer>::serialize_u8(&mut self.encoder, value)
    }
    /// Delegates serialize_u16 to the canonical NCB format state.
    fn serialize_u16(&mut self, value: ::core::primitive::u16) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        <binary::Encoder as ISerializer>::serialize_u16(&mut self.encoder, value)
    }
    /// Delegates serialize_u32 to the canonical NCB format state.
    fn serialize_u32(&mut self, value: ::core::primitive::u32) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        <binary::Encoder as ISerializer>::serialize_u32(&mut self.encoder, value)
    }
    /// Delegates serialize_u64 to the canonical NCB format state.
    fn serialize_u64(&mut self, value: ::core::primitive::u64) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        <binary::Encoder as ISerializer>::serialize_u64(&mut self.encoder, value)
    }
    /// Delegates serialize_i8 to the canonical NCB format state.
    fn serialize_i8(&mut self, value: ::core::primitive::i8) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        <binary::Encoder as ISerializer>::serialize_i8(&mut self.encoder, value)
    }
    /// Delegates serialize_i16 to the canonical NCB format state.
    fn serialize_i16(&mut self, value: ::core::primitive::i16) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        <binary::Encoder as ISerializer>::serialize_i16(&mut self.encoder, value)
    }
    /// Delegates serialize_i32 to the canonical NCB format state.
    fn serialize_i32(&mut self, value: ::core::primitive::i32) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        <binary::Encoder as ISerializer>::serialize_i32(&mut self.encoder, value)
    }
    /// Delegates serialize_i64 to the canonical NCB format state.
    fn serialize_i64(&mut self, value: ::core::primitive::i64) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        <binary::Encoder as ISerializer>::serialize_i64(&mut self.encoder, value)
    }
    /// Delegates serialize_f32 to the canonical NCB format state.
    fn serialize_f32(&mut self, value: ::core::primitive::f32) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        <binary::Encoder as ISerializer>::serialize_f32(&mut self.encoder, value)
    }
    /// Delegates serialize_f64 to the canonical NCB format state.
    fn serialize_f64(&mut self, value: ::core::primitive::f64) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        <binary::Encoder as ISerializer>::serialize_f64(&mut self.encoder, value)
    }
    /// Delegates serialize_string to the canonical NCB format state.
    fn serialize_string(&mut self, value: ::neocogi_com_sdk::NcCopyFromBufferOffset<'_, ::core::primitive::u8>) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        <binary::Encoder as ISerializer>::serialize_string(&mut self.encoder, value)
    }
    /// Delegates write_option to the canonical NCB format state.
    fn write_option(&mut self, present: ::core::primitive::bool) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        <binary::Encoder as ISerializer>::write_option(&mut self.encoder, present)
    }
    /// Delegates write_record to the canonical NCB format state.
    fn write_record(&mut self, fields: ::core::primitive::u32) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        <binary::Encoder as ISerializer>::write_record(&mut self.encoder, fields)
    }
    /// Delegates field to the canonical NCB format state.
    fn field(&mut self, name: ::neocogi_com_sdk::NcCopyFromBufferOffset<'_, ::core::primitive::u8>) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        <binary::Encoder as ISerializer>::field(&mut self.encoder, name)
    }
    /// Delegates write_sequence to the canonical NCB format state.
    fn write_sequence(&mut self, length: ::core::primitive::u32) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        <binary::Encoder as ISerializer>::write_sequence(&mut self.encoder, length)
    }
    /// Delegates write_map to the canonical NCB format state.
    fn write_map(&mut self, pairs: ::core::primitive::u32) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        <binary::Encoder as ISerializer>::write_map(&mut self.encoder, pairs)
    }
    /// Delegates write_variant to the canonical NCB format state.
    fn write_variant(
        &mut self,
        index: ::core::primitive::u32,
        name: ::neocogi_com_sdk::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
        has_payload: bool,
    ) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        <binary::Encoder as ISerializer>::write_variant(&mut self.encoder, index, name, has_payload)
    }
    /// Delegates fail to the canonical NCB format state.
    fn fail(
        &mut self,
        status: NcStatus,
        message: ::neocogi_com_sdk::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
    ) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        self.encoder
            .fail_application(status, message, |text| self.message = crate::diagnostics::copy_text(text).ok())
            .into()
    }
    /// Delegates finish to the canonical NCB format state.
    fn finish(&mut self) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        <binary::Encoder as ISerializer>::finish(&mut self.encoder)
    }
}
impl IDeserializer for NcbDeserializer {
    /// Delegates enter_value to the canonical NCB format state.
    fn enter_value(&mut self) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        self.source.call(<binary::Decoder as IDeserializer>::enter_value)
    }
    /// Delegates leave_value to the canonical NCB format state.
    fn leave_value(&mut self) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        self.source.call(<binary::Decoder as IDeserializer>::leave_value)
    }
    /// Delegates deserialize_unit to the canonical NCB format state.
    fn deserialize_unit(&mut self) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        self.source.call(<binary::Decoder as IDeserializer>::deserialize_unit)
    }
    /// Delegates deserialize_bool to the canonical NCB format state.
    fn deserialize_bool(&mut self) -> ComResult<::core::primitive::bool, ::neocogi_com_sdk::NcStatus> {
        self.source.call(<binary::Decoder as IDeserializer>::deserialize_bool)
    }
    /// Delegates deserialize_u8 to the canonical NCB format state.
    fn deserialize_u8(&mut self) -> ComResult<::core::primitive::u8, ::neocogi_com_sdk::NcStatus> {
        self.source.call(<binary::Decoder as IDeserializer>::deserialize_u8)
    }
    /// Delegates deserialize_u16 to the canonical NCB format state.
    fn deserialize_u16(&mut self) -> ComResult<::core::primitive::u16, ::neocogi_com_sdk::NcStatus> {
        self.source.call(<binary::Decoder as IDeserializer>::deserialize_u16)
    }
    /// Delegates deserialize_u32 to the canonical NCB format state.
    fn deserialize_u32(&mut self) -> ComResult<::core::primitive::u32, ::neocogi_com_sdk::NcStatus> {
        self.source.call(<binary::Decoder as IDeserializer>::deserialize_u32)
    }
    /// Delegates deserialize_u64 to the canonical NCB format state.
    fn deserialize_u64(&mut self) -> ComResult<::core::primitive::u64, ::neocogi_com_sdk::NcStatus> {
        self.source.call(<binary::Decoder as IDeserializer>::deserialize_u64)
    }
    /// Delegates deserialize_i8 to the canonical NCB format state.
    fn deserialize_i8(&mut self) -> ComResult<::core::primitive::i8, ::neocogi_com_sdk::NcStatus> {
        self.source.call(<binary::Decoder as IDeserializer>::deserialize_i8)
    }
    /// Delegates deserialize_i16 to the canonical NCB format state.
    fn deserialize_i16(&mut self) -> ComResult<::core::primitive::i16, ::neocogi_com_sdk::NcStatus> {
        self.source.call(<binary::Decoder as IDeserializer>::deserialize_i16)
    }
    /// Delegates deserialize_i32 to the canonical NCB format state.
    fn deserialize_i32(&mut self) -> ComResult<::core::primitive::i32, ::neocogi_com_sdk::NcStatus> {
        self.source.call(<binary::Decoder as IDeserializer>::deserialize_i32)
    }
    /// Delegates deserialize_i64 to the canonical NCB format state.
    fn deserialize_i64(&mut self) -> ComResult<::core::primitive::i64, ::neocogi_com_sdk::NcStatus> {
        self.source.call(<binary::Decoder as IDeserializer>::deserialize_i64)
    }
    /// Delegates deserialize_f32 to the canonical NCB format state.
    fn deserialize_f32(&mut self) -> ComResult<::core::primitive::f32, ::neocogi_com_sdk::NcStatus> {
        self.source.call(<binary::Decoder as IDeserializer>::deserialize_f32)
    }
    /// Delegates deserialize_f64 to the canonical NCB format state.
    fn deserialize_f64(&mut self) -> ComResult<::core::primitive::f64, ::neocogi_com_sdk::NcStatus> {
        self.source.call(<binary::Decoder as IDeserializer>::deserialize_f64)
    }
    /// Delegates string_len to the canonical NCB format state.
    fn string_len(&mut self) -> ComResult<::core::primitive::u32, ::neocogi_com_sdk::NcStatus> {
        self.source.call(<binary::Decoder as IDeserializer>::string_len)
    }
    /// Delegates copy_string to the canonical NCB format state.
    fn copy_string(
        &mut self,
        output: ::neocogi_com_sdk::NcOutputWriter<'_, ::core::primitive::u8>,
    ) -> ComResult<::core::primitive::u32, ::neocogi_com_sdk::NcStatus> {
        self.source.call(|decoder| <binary::Decoder as IDeserializer>::copy_string(decoder, output))
    }
    /// Delegates read_option to the canonical NCB format state.
    fn read_option(&mut self) -> ComResult<::core::primitive::bool, ::neocogi_com_sdk::NcStatus> {
        self.source.call(<binary::Decoder as IDeserializer>::read_option)
    }
    /// Delegates read_record to the canonical NCB format state.
    fn read_record(&mut self, maximum: ::core::primitive::u32) -> ComResult<::core::primitive::u32, ::neocogi_com_sdk::NcStatus> {
        self.source.call(|decoder| <binary::Decoder as IDeserializer>::read_record(decoder, maximum))
    }
    /// Delegates field to the canonical NCB format state.
    fn field(
        &mut self,
        name: ::neocogi_com_sdk::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
    ) -> ComResult<::core::primitive::bool, ::neocogi_com_sdk::NcStatus> {
        self.source.call(|decoder| <binary::Decoder as IDeserializer>::field(decoder, name))
    }
    /// Delegates read_sequence to the canonical NCB format state.
    fn read_sequence(&mut self) -> ComResult<::core::primitive::u32, ::neocogi_com_sdk::NcStatus> {
        self.source.call(<binary::Decoder as IDeserializer>::read_sequence)
    }
    /// Delegates read_map to the canonical NCB format state.
    fn read_map(&mut self) -> ComResult<::core::primitive::u32, ::neocogi_com_sdk::NcStatus> {
        self.source.call(<binary::Decoder as IDeserializer>::read_map)
    }
    /// Delegates variant_is to the canonical NCB format state.
    fn variant_is(
        &mut self,
        index: ::core::primitive::u32,
        name: ::neocogi_com_sdk::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
        has_payload: bool,
    ) -> ComResult<::core::primitive::bool, ::neocogi_com_sdk::NcStatus> {
        self.source
            .call(|decoder| <binary::Decoder as IDeserializer>::variant_is(decoder, index, name, has_payload))
    }
    /// Delegates fail to the canonical NCB format state.
    fn fail(
        &mut self,
        status: NcStatus,
        message: ::neocogi_com_sdk::NcCopyFromBufferOffset<'_, ::core::primitive::u8>,
    ) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        ComResult::from_fn(|| {
            self.source
                .decoder()?
                .fail_application(status, message, |text| self.message = crate::diagnostics::copy_text(text).ok())
        })
    }
    /// Delegates finish to the canonical NCB format state.
    fn finish(&mut self) -> ComResult<(), ::neocogi_com_sdk::NcStatus> {
        self.source.call(<binary::Decoder as IDeserializer>::finish)
    }
}
impl ISerializationOutput for NcbSerializer {
    /// Publishes a byte count only after the format session committed successfully.
    fn byte_len(&self) -> ComResult<u64, NcStatus> {
        self.encoder.bytes().map(|bytes| bytes.len() as u64).map_err(|_| NC_E_INVALID_ARG).into()
    }
    /// Copies only a complete document and never publishes a partial prefix.
    fn copy_to(&self, mut output: NcOutputWriter<'_, u8>) -> ComResult<u64, NcStatus> {
        ComResult::from_fn(|| {
            let bytes = self.encoder.bytes().map_err(|_| NC_E_INVALID_ARG)?;
            if output.offset() != 0 {
                return Err(NC_E_INVALID_ARG);
            }
            output.extend_from_slice(bytes)?;
            Ok(bytes.len() as u64)
        })
    }
}

impl ISerializationFormat for NcbFormat {
    /// Creates a fresh independently bounded NCB writer object.
    fn create_serializer(&self, max_bytes: u64, max_elements: u32, max_depth: u32, max_values: u64) -> ComResult<ComBox<ISerializerAbi>, NcStatus> {
        ComResult::from_fn(|| NcbSerializer::session(limits(max_bytes, max_elements, max_depth, max_values)?).map_err(|failure| failure.status))
    }
    /// Acquires the caller's complete input before returning a source object.
    fn create_deserializer(
        &self,
        input: neocogi_com_sdk::NcCopyFromBufferOffset<'_, u8>,
        max_bytes: u64,
        max_elements: u32,
        max_depth: u32,
        max_values: u64,
    ) -> ComResult<ComBox<IDeserializerAbi>, NcStatus> {
        ComResult::from_fn(|| {
            let limits = limits(max_bytes, max_elements, max_depth, max_values)?;
            if input.offset() != 0 {
                return Err(neocogi_com_sdk::NC_E_INVALID_ARG);
            }
            if input.len() > limits.bytes {
                return Err(neocogi_com_sdk::NC_E_OUT_OF_RANGE);
            }
            let mut bytes = neocogi_com_sdk::__alloc::vec::Vec::new();
            bytes.try_reserve_exact(input.len()).map_err(|_| neocogi_com_sdk::NC_E_OUT_OF_MEMORY)?;
            bytes.extend_from_slice(input.as_slice());
            NcbDeserializer::session(bytes, limits)
        })
    }
}
/// Validates fixed-width factory limits before local allocation or cursor construction.
fn limits(bytes: u64, elements: u32, depth: u32, values: u64) -> Result<Limits, NcStatus> {
    Ok(Limits {
        bytes: usize::try_from(bytes).map_err(|_| neocogi_com_sdk::NC_E_OUT_OF_RANGE)?,
        elements: elements as usize,
        depth: depth as usize,
        values: usize::try_from(values).map_err(|_| neocogi_com_sdk::NC_E_OUT_OF_RANGE)?,
    })
}

/// Failed input admission still returns an owning diagnostic-bearing source from
/// the COM factory. The strict local constructor returns its native Error directly.
// Keeping the already allocated COM object's decoder inline avoids a second
// heap allocation and indirection for every successfully decoded document.
#[allow(clippy::large_enum_variant)]
enum Source {
    /// Input header and size were admitted; subsequent failures stay in the decoder.
    Ready(binary::Decoder<'static>),
    /// Initial parsing failed before a decoder could be published.
    Rejected(binary::Failure),
}
impl Source {
    /// Forwards only after construction has supplied a usable decoder.
    fn call<T>(&mut self, operation: impl FnOnce(&mut binary::Decoder<'static>) -> ComResult<T, NcStatus>) -> ComResult<T, NcStatus> {
        match self.decoder() {
            Ok(decoder) => operation(decoder),
            Err(status) => ComResult::Err(status),
        }
    }

    /// Rejects calls on an initially failed source without changing its diagnostic.
    fn decoder(&mut self) -> Result<&mut binary::Decoder<'static>, NcStatus> {
        match self {
            Self::Ready(value) => Ok(value),
            Self::Rejected(error) => Err(error.status),
        }
    }
}
impl NcbDeserializer {
    /// Creates a source whose first read reports an initial parse failure, if any.
    fn session(bytes: neocogi_com_sdk::__alloc::vec::Vec<u8>, limits: Limits) -> Result<ComBox<IDeserializerAbi>, NcStatus> {
        let source = match binary::Decoder::input(binary::Input::Owned(bytes), limits) {
            Ok(value) => Source::Ready(value),
            Err(error) => Source::Rejected(error),
        };
        ComBox::try_new(Self { source, message: None })
    }
    /// Borrows the original native diagnostic without allocating during queries.
    fn details(&self) -> Result<crate::diagnostics::Details<'_>, NcStatus> {
        let error = match &self.source {
            Source::Ready(value) => value.phase.failure(),
            Source::Rejected(error) => Some(*error),
        }
        .ok_or(NC_E_INVALID_ARG)?;
        Ok(crate::diagnostics::Details {
            status: error.status,
            message: self.message.as_deref().unwrap_or(error.diagnostic.message),
            path: "$",
            offset: error.diagnostic.offset as u64,
            line: 0,
            column: 0,
        })
    }
}
impl NcbSerializer {
    /// Exposes the first failed NCB operation; active/finished documents have no error.
    fn details(&self) -> Result<crate::diagnostics::Details<'_>, NcStatus> {
        let error = self.encoder.phase.failure().ok_or(NC_E_INVALID_ARG)?;
        Ok(crate::diagnostics::Details {
            status: error.status,
            message: self.message.as_deref().unwrap_or(error.diagnostic.message),
            path: "$",
            offset: error.diagnostic.offset as u64,
            line: 0,
            column: 0,
        })
    }
}
diagnostic_projection!(NcbSerializer);
diagnostic_projection!(NcbDeserializer);
