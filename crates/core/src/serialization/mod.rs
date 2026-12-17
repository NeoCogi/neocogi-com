//! Format-neutral typed value construction through explicit COM sessions.
//!
//! Values stay statically typed in their owning binary. Only scalars, UTF-8,
//! named fields and bounded container operations cross the format interface.
//! Sessions have one root and finish once. Discard a failed session.

#[rustfmt::skip]
mod interfaces;
pub use interfaces::*;
#[doc(hidden)]
pub mod scope;
#[rustfmt::skip]
mod scoped;
#[doc(hidden)]
pub use scoped::{ISerializerVtblFor as ScopedSerializer, IDeserializerVtblFor as ScopedDeserializer};
/// Implementation companions used only by derived scoped core bindings.
pub(crate) use scoped::{IDeserializerVtblFor, ISerializerVtblFor};

use crate::{ComBox, ComDeserialize, ComSerialize, ComMut, NcStatus, NC_E_INVALID_ARG, NC_E_OUT_OF_RANGE};

/// Finite resource policy shared by format implementations and typed construction.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Maximum complete encoded document size, including format framing.
    pub bytes: usize,
    /// Maximum elements, record fields or map pairs in any container.
    pub elements: usize,
    /// Maximum root-to-leaf value depth; the root consumes one level.
    pub depth: usize,
    /// Maximum cumulative scalar and container values in the document.
    pub values: usize,
}
impl Default for Limits {
    /// Bounded initialization documents are the default, independent of format.
    fn default() -> Self {
        Self {
            bytes: 16 * 1024 * 1024,
            elements: 65_536,
            depth: 64,
            values: 1_000_000,
        }
    }
}

/// Storage for a full format view or its inherited object-writer view.
enum SerializerView<'call> {
    Format(ComMut<'call, ISerializerAbi>),
    Object(ComMut<'call, crate::persistence::IObjectWriterAbi>),
}

impl core::ops::Deref for SerializerView<'_> {
    type Target = ISerializerWrapper;

    fn deref(&self) -> &Self::Target {
        match self {
            Self::Format(view) => view,
            Self::Object(view) => view,
        }
    }
}

impl core::ops::DerefMut for SerializerView<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        match self {
            Self::Format(view) => view,
            Self::Object(view) => view,
        }
    }
}

/// State shared by all typed write scopes within one Rust serializer.
#[derive(Clone, Copy)]
enum WriteState {
    /// The document can accept another operation within its declared shape.
    Active,
    /// Every further typed operation returns the first observed failure.
    Failed(NcStatus),
    /// The native writer has committed the document.
    Finished,
}

/// Typed writing facade over an actual mutable COM format capability.
///
/// The first observed failure ends the traversal. Keep the native session only
/// to inspect its diagnostic, then discard it.
pub struct Serializer<'a> {
    /// Caller-retained or scoped implementation; no Rust implementation layout crosses COM.
    interface: SerializerView<'a>,
    /// Children which this Rust scope may still write, including its root value.
    remaining: usize,
    /// A typed body may write children but cannot commit the document.
    in_body: bool,
    /// First failure or successful finish of this Rust traversal.
    state: WriteState,
    /// The owning status-only driver discards the writer on failure.
    report_automatic_failures: bool,
}
impl<'a> Serializer<'a> {
    /// Borrows an active format session. The caller retains it until this facade is dropped.
    pub fn new(interface: ComMut<'a, ISerializerAbi>) -> Self {
        Self {
            interface: SerializerView::Format(interface),
            remaining: 1,
            in_body: false,
            state: WriteState::Active,
            report_automatic_failures: true,
        }
    }

    /// Uses the inherited format methods of an object writer's scoped view.
    #[doc(hidden)]
    pub fn for_object(interface: ComMut<'a, crate::persistence::IObjectWriterAbi>) -> Self {
        Self {
            interface: SerializerView::Object(interface),
            remaining: 1,
            in_body: false,
            state: WriteState::Active,
            report_automatic_failures: true,
        }
    }
    /// Writes one root and commits the session only after its complete success.
    pub fn serialize<T: ComSerialize + ?Sized>(&mut self, value: &T) -> Result<(), NcStatus> {
        self.require_active()?;
        if self.in_body {
            return Err(self.reject(NC_E_INVALID_ARG, "document finish inside a typed value"));
        }
        self.write(value)?;
        self.call_writer(ISerializerWrapper::finish)?;
        self.state = WriteState::Finished;
        Ok(())
    }

    /// Explicitly reports an invalid application value or schema on an active writer.
    /// A failed writer returns the earlier status before dispatch.
    pub fn error(&mut self, message: &str) -> NcStatus {
        self.record_failure(NC_E_INVALID_ARG, Some(message))
    }

    /// Checks that this traversal may invoke application code or a native method.
    fn require_active(&self) -> Result<(), NcStatus> {
        match self.state {
            WriteState::Active => Ok(()),
            WriteState::Failed(status) => Err(status),
            WriteState::Finished => Err(NC_E_INVALID_ARG),
        }
    }

    /// Keeps the first error and sends its diagnostic only when requested.
    fn record_failure(&mut self, status: NcStatus, message: Option<&str>) -> NcStatus {
        if let Err(first) = self.require_active() {
            return first;
        }
        let status = status.normalize_error();
        self.state = WriteState::Failed(status);
        if let Some(message) = message {
            let report = self.interface.fail(status, text(message));
            // A scoped writer can already have failed through an earlier borrow.
            if matches!(&self.interface, SerializerView::Object(_)) {
                let first = report.into_result().err().map_or(status, NcStatus::normalize_error);
                self.state = WriteState::Failed(first);
                return first;
            }
        }
        status
    }

    /// Records a Rust validation or application error under this traversal's policy.
    fn reject(&mut self, status: NcStatus, message: &str) -> NcStatus {
        self.record_failure(status, self.report_automatic_failures.then_some(message))
    }

    /// Records an error returned by a writer call. The format owns its diagnostic.
    fn call_writer(&mut self, call: impl FnOnce(&mut ISerializerWrapper) -> crate::ComResult<(), NcStatus>) -> Result<(), NcStatus> {
        self.require_active()?;
        call(&mut self.interface).into_result().map_err(|status| self.record_failure(status, None))
    }

    /// Converts a local count before it crosses the fixed-width COM boundary.
    fn count(&mut self, count: usize) -> Result<u32, NcStatus> {
        self.require_active()?;
        u32::try_from(count).map_err(|_| self.reject(NC_E_OUT_OF_RANGE, "length exceeds u32"))
    }
    /// Writes exactly one typed value. A nested provider cannot fill a sibling slot.
    pub fn write<T: ComSerialize + ?Sized>(&mut self, value: &T) -> Result<(), NcStatus> {
        self.claim()?;
        self.children(1, |writer| value.com_serialize(writer))
    }

    /// Starts one child within this typed scope before relaying its first operation.
    fn claim(&mut self) -> Result<(), NcStatus> {
        self.require_active()?;
        self.remaining = self.remaining.checked_sub(1).ok_or_else(|| self.reject(NC_E_INVALID_ARG, "unexpected child value"))?;
        Ok(())
    }

    /// Reborrows the same codec under a local bound, isolating this body from its parent.
    fn children(
        &mut self,
        count: usize,
        write: impl FnOnce(&mut Self) -> Result<(), NcStatus>,
    ) -> Result<(), NcStatus> {
        let parent = core::mem::replace(&mut self.remaining, count);
        let parent_body = core::mem::replace(&mut self.in_body, true);
        let result = write(self);
        self.in_body = parent_body;
        let unwritten = core::mem::replace(&mut self.remaining, parent);
        // The body may catch a failed write and return success or a different error.
        self.require_active()?;
        result.map_err(|status| self.reject(status, "invalid persistent value"))?;
        if unwritten != 0 {
            return Err(self.reject(NC_E_INVALID_ARG, "incomplete value"));
        }
        Ok(())
    }

    /// Streams optional presence and its statically typed child.
    pub fn serialize_option<T: ComSerialize>(&mut self, value: Option<&T>) -> Result<(), NcStatus> {
        self.claim()?;
        self.call_writer(|writer| writer.write_option(value.is_some()))?;
        if let Some(value) = value {
            self.children(1, |writer| value.com_serialize(writer))?;
        }
        Ok(())
    }

    /// Pointer-sized unsigned values have a portable u64 schema.
    pub fn serialize_usize(&mut self, value: usize) -> Result<(), NcStatus> {
        self.serialize_u64(value as u64)
    }

    /// Pointer-sized signed values have a portable i64 schema.
    pub fn serialize_isize(&mut self, value: isize) -> Result<(), NcStatus> {
        self.serialize_i64(value as i64)
    }

    /// Writes exactly the declared record fields through a bounded closure.
    pub fn record(&mut self, count: usize, write: impl FnOnce(&mut Self) -> Result<(), NcStatus>) -> Result<(), NcStatus> {
        let abi_count = self.count(count)?;
        self.claim()?;
        self.call_writer(|writer| writer.write_record(abi_count))?;
        self.children(count, write)
    }

    /// Writes exactly the declared number of ordered children.
    pub fn sequence(&mut self, count: usize, write: impl FnOnce(&mut Self) -> Result<(), NcStatus>) -> Result<(), NcStatus> {
        let abi_count = self.count(count)?;
        self.claim()?;
        self.call_writer(|writer| writer.write_sequence(abi_count))?;
        self.children(count, write)
    }

    /// Writes exactly the declared pairs as alternating keys and values.
    pub fn map(&mut self, count: usize, write: impl FnOnce(&mut Self) -> Result<(), NcStatus>) -> Result<(), NcStatus> {
        let abi_count = self.count(count)?;
        let children = count.checked_mul(2).ok_or_else(|| self.reject(NC_E_OUT_OF_RANGE, "collection element limit"))?;
        self.claim()?;
        self.call_writer(|writer| writer.write_map(abi_count))?;
        self.children(children, write)
    }

    /// Writes one enum tag and, when declared, exactly one typed payload.
    pub fn variant(
        &mut self,
        index: u32,
        name: &str,
        has_payload: bool,
        write: impl FnOnce(&mut Self) -> Result<(), NcStatus>,
    ) -> Result<(), NcStatus> {
        self.claim()?;
        self.call_writer(|writer| writer.write_variant(index, text(name), has_payload))?;
        self.children(usize::from(has_payload), write)
    }
}

/// Writes and finishes an owned session with explicit diagnostic reporting only.
/// Failure drops the writer. Success transfers the finished writer to the SDK.
#[doc(hidden)]
pub fn serialize_owned_status<T: ComSerialize + ?Sized>(
    mut writer: ComBox<ISerializerAbi>,
    value: &T,
) -> Result<ComBox<ISerializerAbi>, NcStatus> {
    let mut serializer = Serializer::new(writer.as_com_mut());
    serializer.report_automatic_failures = false;
    serializer.serialize(value)?;
    Ok(writer)
}

/// Storage for a full format view or its inherited object-reader view.
enum DeserializerView<'call> {
    Format(ComMut<'call, IDeserializerAbi>),
    Object(ComMut<'call, crate::persistence::IObjectReaderAbi>),
}

impl core::ops::Deref for DeserializerView<'_> {
    type Target = IDeserializerWrapper;

    fn deref(&self) -> &Self::Target {
        match self {
            Self::Format(view) => view,
            Self::Object(view) => view,
        }
    }
}

impl core::ops::DerefMut for DeserializerView<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        match self {
            Self::Format(view) => view,
            Self::Object(view) => view,
        }
    }
}

/// Typed construction facade over an actual mutable COM source capability.
pub struct Deserializer<'a> {
    /// Format-owned cursor and lifetime, retained by the caller or enclosing scope.
    interface: DeserializerView<'a>,
    /// Tracks a record whose caller did not account for all admitted fields.
    unread_fields: bool,
    /// Caller-side caps also bound allocation requests from foreign implementations.
    limits: Limits,
}
impl<'a> Deserializer<'a> {
    /// Uses default construction limits with the caller-retained format object.
    pub fn new(interface: ComMut<'a, IDeserializerAbi>) -> Self {
        Self::with_limits(interface, Limits::default())
    }
    /// Supplies explicit allocation and collection caps in addition to implementation limits.
    pub fn with_limits(interface: ComMut<'a, IDeserializerAbi>, limits: Limits) -> Self {
        Self {
            interface: DeserializerView::Format(interface),
            unread_fields: false,
            limits,
        }
    }
    /// Uses inherited format methods while an object reader owns the value scope.
    #[doc(hidden)]
    pub fn for_object(interface: ComMut<'a, crate::persistence::IObjectReaderAbi>) -> Self {
        // The object-reader scope admits its actual document limits before
        // returning a count or byte length. A second default would narrow them.
        let limits = Limits {
            bytes: usize::MAX,
            elements: usize::MAX,
            depth: usize::MAX,
            values: usize::MAX,
        };
        Self {
            interface: DeserializerView::Object(interface),
            unread_fields: false,
            limits,
        }
    }

    /// Constructs one root and requires complete document consumption.
    pub fn deserialize<T: ComDeserialize>(&mut self) -> Result<T, NcStatus> {
        let value = self.read()?;
        self.finish()?;
        Ok(value)
    }
    /// Requires complete consumption of the implementation's document.
    pub(crate) fn finish(&mut self) -> Result<(), NcStatus> {
        self.interface.finish().into_result()
    }
    /// Acquires one typed child under the implementation's structural budget.
    pub fn read<T: ComDeserialize>(&mut self) -> Result<T, NcStatus> {
        self.value(T::com_deserialize)
    }
    /// Opens a typed value scope, including for an aggregate enum payload.
    /// An error escaping the callback is reported to the session. On success
    /// the codec checks that the value was fully consumed.
    pub fn value<T>(&mut self, read: impl FnOnce(&mut Self) -> Result<T, NcStatus>) -> Result<T, NcStatus> {
        self.enter_value()?;
        let parent = core::mem::take(&mut self.unread_fields);
        let value = read(self);
        let unread = core::mem::replace(&mut self.unread_fields, parent);
        let value = value.map_err(|status| self.fail(status, "invalid persistent value"))?;
        self.leave_value()?;
        self.check_record_consumed(unread)?;
        Ok(value)
    }
    /// Opens a value scope, also used by the iterative persistence reader.
    pub(crate) fn enter_value(&mut self) -> Result<(), NcStatus> {
        self.interface.enter_value().into_result()
    }
    /// Closes a successfully consumed value scope.
    pub(crate) fn leave_value(&mut self) -> Result<(), NcStatus> {
        self.interface.leave_value().into_result()
    }
    /// Reports an invalid application value or schema. Returns the session's
    /// earlier failure, or `NC_E_INVALID_ARG` if this is its first failure.
    pub fn error(&mut self, message: &str) -> NcStatus {
        self.fail(NC_E_INVALID_ARG, message)
    }
    /// Both format and object readers return their first recorded failure.
    /// Keep the local error if the implementation acknowledges the report with success.
    fn fail(&mut self, status: NcStatus, message: &str) -> NcStatus {
        let status = status.normalize_error();
        let reported = self.interface.fail(status, text(message));
        reported.into_result().err().map_or(status, NcStatus::normalize_error)
    }
    /// Checks a foreign count before constructing any collection storage.
    fn count(&mut self, count: u32) -> Result<usize, NcStatus> {
        let count = count as usize;
        if count > self.limits.elements {
            return Err(self.fail(NC_E_OUT_OF_RANGE, "collection element limit"));
        }
        Ok(count)
    }
    /// Opens a record whose fields may be supplied in a format-specific order.
    /// The caller can handle a local callback error within this [`Self::value`]
    /// scope. Catching an error cannot clear a failure recorded by the codec.
    pub fn record<T>(&mut self, maximum: usize, read: impl FnOnce(&mut RecordFieldReader<'_, 'a>) -> Result<T, NcStatus>) -> Result<T, NcStatus> {
        let maximum = u32::try_from(maximum).map_err(|_| self.fail(NC_E_OUT_OF_RANGE, "length exceeds u32"))?;
        let count = self.interface.read_record(maximum).into_result()?;
        let count = self.count(count)?;
        if count > maximum as usize {
            return Err(self.error("unknown record fields"));
        }
        let mut fields = RecordFieldReader { reader: self, remaining: count };
        let value = read(&mut fields)?;
        fields.reader.unread_fields |= fields.remaining != 0;
        Ok(value)
    }
    /// Returns a typed record's additional consumption check to its object reader.
    #[doc(hidden)]
    pub fn has_unread_fields(&self) -> bool {
        self.unread_fields
    }
    /// Reports a record count disagreement after the codec accepts its scope.
    fn check_record_consumed(&mut self, unread: bool) -> Result<(), NcStatus> {
        if unread { Err(self.error("unconsumed record fields")) } else { Ok(()) }
    }
    /// Opens an ordered, counted collection and requires complete consumption.
    /// As with [`Self::record`], a local callback error can be handled before
    /// leaving the value. Reporting an error to the codec ends the session.
    pub fn sequence<T>(&mut self, read: impl FnOnce(&mut SequenceReader<'_, 'a>) -> Result<T, NcStatus>) -> Result<T, NcStatus> {
        let count = self.interface.read_sequence().into_result()?;
        let count = self.count(count)?;
        let mut sequence = SequenceReader { reader: self, remaining: count };
        let value = read(&mut sequence)?;
        if sequence.remaining != 0 {
            return Err(sequence.error("unconsumed sequence elements"));
        }
        Ok(value)
    }
    /// Maps authored case names and ordinals to this source's selected payload.
    pub fn variant(&mut self, cases: &[(&str, bool)]) -> Result<u32, NcStatus> {
        for (index, &(name, has_payload)) in cases.iter().enumerate() {
            let index = u32::try_from(index).map_err(|_| self.fail(NC_E_OUT_OF_RANGE, "length exceeds u32"))?;
            if self.interface.variant_is(index, text(name), has_payload).into_result()? {
                return Ok(index);
            }
        }
        Err(self.error("unknown enum variant"))
    }
    /// Pointer-sized schema integers must fit the receiving target.
    pub fn deserialize_usize(&mut self) -> Result<usize, NcStatus> {
        let value = self.interface.deserialize_u64().into_result()?;
        usize::try_from(value).map_err(|_| self.fail(NC_E_OUT_OF_RANGE, "usize overflow"))
    }
    /// Signed pointer-sized schema integers must fit the receiving target.
    pub fn deserialize_isize(&mut self) -> Result<isize, NcStatus> {
        let value = self.interface.deserialize_i64().into_result()?;
        isize::try_from(value).map_err(|_| self.fail(NC_E_OUT_OF_RANGE, "isize overflow"))
    }
    /// Distinguishes absence from a present unit/default value.
    pub fn deserialize_option<T: ComDeserialize>(&mut self) -> Result<Option<T>, NcStatus> {
        if self.interface.read_option().into_result()? {
            self.read().map(Some)
        } else {
            Ok(None)
        }
    }
    /// Acquires validated UTF-8 through fresh output storage, never a foreign String.
    #[cfg(feature = "alloc")]
    pub fn deserialize_string(&mut self) -> Result<alloc::string::String, NcStatus> {
        let len = self.interface.string_len().into_result()? as usize;
        if len > self.limits.bytes {
            return Err(self.fail(NC_E_OUT_OF_RANGE, "document byte limit"));
        }
        let mut output = crate::NcOutputBuffer::<u8>::new();
        let written = self.interface.copy_string(output.output(0, len)).into_result()? as usize;
        if output.len() != len || written != len {
            return Err(self.error("invalid string length"));
        }
        alloc::string::String::from_utf8(output.into_vec()).map_err(|_| self.error("invalid UTF-8"))
    }
    /// Constructs a bounded typed map, rejecting duplicate decoded keys.
    #[cfg(feature = "alloc")]
    pub fn map<K: ComDeserialize + Ord, V: ComDeserialize>(&mut self) -> Result<alloc::collections::BTreeMap<K, V>, NcStatus> {
        let count = self.interface.read_map().into_result()?;
        let count = self.count(count)?;
        let mut result = alloc::collections::BTreeMap::new();
        for _ in 0..count {
            let key = self.read()?;
            let value = self.read()?;
            if result.insert(key, value).is_some() {
                return Err(self.error("duplicate map key"));
            }
        }
        Ok(result)
    }
}

/// Reads named fields from one schema-selected record through the parent cursor.
/// This is a call-scoped reader, not an owned collection of fields.
pub struct RecordFieldReader<'a, 's> {
    /// Parent cursor, exclusively borrowed through field construction.
    reader: &'a mut Deserializer<'s>,
    /// Actual encoded fields not yet acquired; unknown fields cannot disappear.
    remaining: usize,
}
impl RecordFieldReader<'_, '_> {
    /// Requests one named field, returning None only for genuine absence.
    pub fn read_field<T: ComDeserialize>(&mut self, name: &str) -> Result<Option<T>, NcStatus> {
        if self.reader.interface.field(text(name)).into_result()? {
            if self.remaining == 0 {
                return Err(self.error("unknown record fields"));
            }
            self.remaining -= 1;
            self.reader.read().map(Some)
        } else {
            Ok(None)
        }
    }
    /// Marks a field-construction failure at the implementation's current position.
    pub fn error(&mut self, message: &str) -> NcStatus {
        self.reader.error(message)
    }
}
/// Reads one bounded ordered collection through the borrowed parent cursor.
/// The remaining count tracks encoded elements, without owning a value tree.
pub struct SequenceReader<'a, 's> {
    /// Parent cursor borrowed until all elements have been acquired.
    reader: &'a mut Deserializer<'s>,
    /// Elements still present in the bounded source.
    remaining: usize,
}
/// Collects an admitted sequence with at most 4 KiB of eager allocation.
/// Each callback returns one element. All initialized elements drop on error.
#[cfg(feature = "alloc")]
#[doc(hidden)]
pub fn collect_sequence<T>(
    count: usize,
    mut read: impl FnMut() -> Result<T, NcStatus>,
    mut allocation_failed: impl FnMut() -> NcStatus,
) -> Result<alloc::vec::Vec<T>, NcStatus> {
    let eager = 4_096 / core::mem::size_of::<T>().max(1);
    let mut values = alloc::vec::Vec::new();
    values.try_reserve_exact(count.min(eager)).map_err(|_| allocation_failed())?;
    for _ in 0..count {
        let value = read()?;
        if values.len() == values.capacity() {
            values.try_reserve(1).map_err(|_| allocation_failed())?;
        }
        values.push(value);
    }
    Ok(values)
}

impl SequenceReader<'_, '_> {
    /// Collects admitted values fallibly, with at most 4 KiB of eager capacity.
    /// The callback identifies a local reservation refusal separately from a
    /// format implementation returning the same status while reading an element.
    #[cfg(feature = "alloc")]
    pub(crate) fn read_vec<T: ComDeserialize>(&mut self, allocation_failed: impl FnMut() -> NcStatus) -> Result<alloc::vec::Vec<T>, NcStatus> {
        collect_sequence(
            self.remaining,
            || {
                self.remaining -= 1;
                self.reader.read()
            },
            allocation_failed,
        )
    }
    /// Acquires the next typed element, or None at a genuine collection end.
    pub fn read_next<T: ComDeserialize>(&mut self) -> Result<Option<T>, NcStatus> {
        if self.remaining == 0 {
            Ok(None)
        } else {
            self.remaining -= 1;
            self.reader.read().map(Some)
        }
    }
    /// Gives a bounded count for conservative preallocation.
    pub fn remaining(&self) -> usize {
        self.remaining
    }
    /// Marks a collection-construction failure at the current position.
    pub fn error(&mut self, message: &str) -> NcStatus {
        self.reader.error(message)
    }
}

impl Serializer<'_> {
    /// Writes a unit through the COM implementation.
    pub fn serialize_unit(&mut self) -> Result<(), NcStatus> {
        self.claim()?;
        self.call_writer(ISerializerWrapper::serialize_unit)
    }
    /// Writes one typed bool through the COM implementation.
    pub fn serialize_bool(&mut self, value: bool) -> Result<(), NcStatus> {
        self.claim()?;
        self.call_writer(|writer| writer.serialize_bool(value))
    }
    /// Writes one typed u8 through the COM implementation.
    pub fn serialize_u8(&mut self, value: u8) -> Result<(), NcStatus> {
        self.claim()?;
        self.call_writer(|writer| writer.serialize_u8(value))
    }
    /// Writes one typed u16 through the COM implementation.
    pub fn serialize_u16(&mut self, value: u16) -> Result<(), NcStatus> {
        self.claim()?;
        self.call_writer(|writer| writer.serialize_u16(value))
    }
    /// Writes one typed u32 through the COM implementation.
    pub fn serialize_u32(&mut self, value: u32) -> Result<(), NcStatus> {
        self.claim()?;
        self.call_writer(|writer| writer.serialize_u32(value))
    }
    /// Writes one typed u64 through the COM implementation.
    pub fn serialize_u64(&mut self, value: u64) -> Result<(), NcStatus> {
        self.claim()?;
        self.call_writer(|writer| writer.serialize_u64(value))
    }
    /// Writes one typed i8 through the COM implementation.
    pub fn serialize_i8(&mut self, value: i8) -> Result<(), NcStatus> {
        self.claim()?;
        self.call_writer(|writer| writer.serialize_i8(value))
    }
    /// Writes one typed i16 through the COM implementation.
    pub fn serialize_i16(&mut self, value: i16) -> Result<(), NcStatus> {
        self.claim()?;
        self.call_writer(|writer| writer.serialize_i16(value))
    }
    /// Writes one typed i32 through the COM implementation.
    pub fn serialize_i32(&mut self, value: i32) -> Result<(), NcStatus> {
        self.claim()?;
        self.call_writer(|writer| writer.serialize_i32(value))
    }
    /// Writes one typed i64 through the COM implementation.
    pub fn serialize_i64(&mut self, value: i64) -> Result<(), NcStatus> {
        self.claim()?;
        self.call_writer(|writer| writer.serialize_i64(value))
    }
    /// Writes one typed f32 through the COM implementation.
    pub fn serialize_f32(&mut self, value: f32) -> Result<(), NcStatus> {
        self.claim()?;
        self.call_writer(|writer| writer.serialize_f32(value))
    }
    /// Writes one typed f64 through the COM implementation.
    pub fn serialize_f64(&mut self, value: f64) -> Result<(), NcStatus> {
        self.claim()?;
        self.call_writer(|writer| writer.serialize_f64(value))
    }
    /// Forwards the format-neutral serialize_string operation.
    pub fn serialize_string(&mut self, value: &str) -> Result<(), NcStatus> {
        self.claim()?;
        self.call_writer(|writer| writer.serialize_string(text(value)))
    }
    /// Selects and writes one typed member in the current record.
    pub fn write_field<T: ComSerialize + ?Sized>(&mut self, name: &str, value: &T) -> Result<(), NcStatus> {
        self.require_active()?;
        if self.remaining == 0 {
            return Err(self.reject(NC_E_INVALID_ARG, "unexpected child value"));
        }
        self.call_writer(|writer| writer.field(text(name)))?;
        self.write(value)
    }
}
impl Deserializer<'_> {
    /// Reads a unit through the COM implementation.
    pub fn deserialize_unit(&mut self) -> Result<(), NcStatus> {
        self.interface.deserialize_unit().into_result()
    }
    /// Reads one typed bool through the COM implementation.
    pub fn deserialize_bool(&mut self) -> Result<bool, NcStatus> {
        self.interface.deserialize_bool().into_result()
    }
    /// Reads one typed u8 through the COM implementation.
    pub fn deserialize_u8(&mut self) -> Result<u8, NcStatus> {
        self.interface.deserialize_u8().into_result()
    }
    /// Reads one typed u16 through the COM implementation.
    pub fn deserialize_u16(&mut self) -> Result<u16, NcStatus> {
        self.interface.deserialize_u16().into_result()
    }
    /// Reads one typed u32 through the COM implementation.
    pub fn deserialize_u32(&mut self) -> Result<u32, NcStatus> {
        self.interface.deserialize_u32().into_result()
    }
    /// Reads one typed u64 through the COM implementation.
    pub fn deserialize_u64(&mut self) -> Result<u64, NcStatus> {
        self.interface.deserialize_u64().into_result()
    }
    /// Reads one typed i8 through the COM implementation.
    pub fn deserialize_i8(&mut self) -> Result<i8, NcStatus> {
        self.interface.deserialize_i8().into_result()
    }
    /// Reads one typed i16 through the COM implementation.
    pub fn deserialize_i16(&mut self) -> Result<i16, NcStatus> {
        self.interface.deserialize_i16().into_result()
    }
    /// Reads one typed i32 through the COM implementation.
    pub fn deserialize_i32(&mut self) -> Result<i32, NcStatus> {
        self.interface.deserialize_i32().into_result()
    }
    /// Reads one typed i64 through the COM implementation.
    pub fn deserialize_i64(&mut self) -> Result<i64, NcStatus> {
        self.interface.deserialize_i64().into_result()
    }
    /// Reads one typed f32 through the COM implementation.
    pub fn deserialize_f32(&mut self) -> Result<f32, NcStatus> {
        self.interface.deserialize_f32().into_result()
    }
    /// Reads one typed f64 through the COM implementation.
    pub fn deserialize_f64(&mut self) -> Result<f64, NcStatus> {
        self.interface.deserialize_f64().into_result()
    }
}

/// Borrows complete UTF-8 text through the canonical readable-buffer argument.
fn text(value: &str) -> crate::NcCopyFromBufferOffset<'_, u8> {
    crate::NcCopyFromBufferOffset::new(0, value.as_bytes())
}
