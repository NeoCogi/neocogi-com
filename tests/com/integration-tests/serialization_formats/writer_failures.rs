//! Observes calls on a real COM writer, before the inner codec can reject them.

use neocogi_com_sdk::serialization::{
    DiagnosticInfo, Format, IDeserializerAbi, ISerializationDiagnostics, ISerializationDiagnosticsAbi, ISerializationDiagnosticsVtblFor, ISerializationFormat,
    ISerializationFormatAbi, ISerializationFormatVtblFor, ISerializationOutput, ISerializationOutputAbi, ISerializationOutputVtblFor, ISerializer,
    ISerializerAbi, ISerializerVtblFor, ISerializerWrapper, Limits, Serializer,
};
use neocogi_com_sdk::{
    ComResult, ComArc, ComBox, ComSerialize, NC_E_CLOSED, NC_E_INVALID_ARG, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE, NcCopyFromBufferOffset, NcOutputWriter,
    NcStatus, com_object,
};
use std::{cell::RefCell, rc::Rc};

/// Calls admitted by the generated COM thunk, recorded before forwarding.
#[derive(Clone, Debug, Eq, PartialEq)]
enum Call {
    Byte(u8),
    Sequence(u32),
    Record(u32),
    Field,
    Write(&'static str),
    Fail(NcStatus, String),
    Finish,
    Metadata,
    Message,
    Path,
    ByteLen,
    CopyOutput,
    Drop,
}

/// One response configurable independently of the Rust serializer.
#[derive(Clone, Copy)]
enum Refusal {
    None,
    Byte,
    Field,
    Sequence,
    Finish,
    DifferentReport,
}

type Calls = Rc<RefCell<Vec<Call>>>;

/// Wraps the real NCB writer without sharing its storage with the SDK caller.
#[com_object(interfaces(ISerializer, ISerializationOutput, ISerializationDiagnostics), ownership = exclusive, persist = false)]
struct ObservedWriter {
    inner: ComBox<ISerializerAbi>,
    calls: Calls,
    refusal: Refusal,
}

impl ObservedWriter {
    /// Records entry before forwarding or supplying a format-owned diagnostic.
    fn write(&mut self, call: Call, dispatch: impl FnOnce(&mut ISerializerWrapper) -> ComResult<(), NcStatus>) -> ComResult<(), NcStatus> {
        let status = match (self.refusal, &call) {
            (Refusal::Byte, Call::Byte(_)) | (Refusal::Field, Call::Field) | (Refusal::Sequence, Call::Sequence(_)) => Some(NC_E_CLOSED),
            (Refusal::Finish, Call::Finish) => Some(NC_E_OUT_OF_MEMORY),
            _ => None,
        };
        self.calls.borrow_mut().push(call);
        let mut inner = self.inner.as_com_mut();
        if let Some(status) = status {
            return inner.fail(status, NcCopyFromBufferOffset::new(0, b"format refused"));
        }
        dispatch(&mut inner)
    }
}

/// Keeps the unused scalar and aggregate slots wired to the same format.
macro_rules! forward_writes {
    ($(fn $method:ident($($arg:ident: $ty:ty),*);)*) => {
        $(fn $method(&mut self, $($arg: $ty),*) -> ComResult<(), NcStatus> {
            self.write(Call::Write(stringify!($method)), |inner| inner.$method($($arg),*))
        })*
    };
}

impl ISerializer for ObservedWriter {
    forward_writes! {
        fn serialize_unit();
        fn serialize_bool(value: bool);
        fn serialize_u16(value: u16);
        fn serialize_u32(value: u32);
        fn serialize_u64(value: u64);
        fn serialize_i8(value: i8);
        fn serialize_i16(value: i16);
        fn serialize_i32(value: i32);
        fn serialize_i64(value: i64);
        fn serialize_f32(value: f32);
        fn serialize_f64(value: f64);
        fn serialize_string(value: NcCopyFromBufferOffset<'_, u8>);
        fn write_map(count: u32);
        fn write_option(present: bool);
        fn write_variant(index: u32, name: NcCopyFromBufferOffset<'_, u8>, has_payload: bool);
    }

    fn serialize_u8(&mut self, value: u8) -> ComResult<(), NcStatus> {
        self.write(Call::Byte(value), |inner| inner.serialize_u8(value))
    }

    fn write_sequence(&mut self, count: u32) -> ComResult<(), NcStatus> {
        self.write(Call::Sequence(count), |inner| inner.write_sequence(count))
    }

    fn write_record(&mut self, count: u32) -> ComResult<(), NcStatus> {
        self.write(Call::Record(count), |inner| inner.write_record(count))
    }

    fn field(&mut self, name: NcCopyFromBufferOffset<'_, u8>) -> ComResult<(), NcStatus> {
        self.write(Call::Field, |inner| inner.field(name))
    }

    fn fail(&mut self, status: NcStatus, message: NcCopyFromBufferOffset<'_, u8>) -> ComResult<(), NcStatus> {
        let text = std::str::from_utf8(message.as_slice()).unwrap();
        self.calls.borrow_mut().push(Call::Fail(status, text.to_owned()));
        let status = if matches!(self.refusal, Refusal::DifferentReport) {
            NC_E_CLOSED
        } else {
            status
        };
        self.inner.as_com_mut().fail(status, message)
    }

    fn finish(&mut self) -> ComResult<(), NcStatus> {
        self.write(Call::Finish, ISerializerWrapper::finish)
    }
}

impl ISerializationDiagnostics for ObservedWriter {
    fn metadata(&self) -> ComResult<DiagnosticInfo, NcStatus> {
        ComResult::from_fn(|| {
            self.calls.borrow_mut().push(Call::Metadata);
            self.inner.query_ref::<ISerializationDiagnosticsAbi>()?.metadata().into_result()
        })
    }

    fn copy_message(&self, output: NcOutputWriter<'_, u8>) -> ComResult<u32, NcStatus> {
        ComResult::from_fn(|| {
            self.calls.borrow_mut().push(Call::Message);
            self.inner
                .query_ref::<ISerializationDiagnosticsAbi>()?
                .copy_message(output.forward()?)
                .into_result()
        })
    }

    fn copy_path(&self, output: NcOutputWriter<'_, u8>) -> ComResult<u32, NcStatus> {
        ComResult::from_fn(|| {
            self.calls.borrow_mut().push(Call::Path);
            self.inner
                .query_ref::<ISerializationDiagnosticsAbi>()?
                .copy_path(output.forward()?)
                .into_result()
        })
    }
}

impl ISerializationOutput for ObservedWriter {
    fn byte_len(&self) -> ComResult<u64, NcStatus> {
        ComResult::from_fn(|| {
            self.calls.borrow_mut().push(Call::ByteLen);
            self.inner.query_ref::<ISerializationOutputAbi>()?.byte_len().into_result()
        })
    }

    fn copy_to(&self, output: NcOutputWriter<'_, u8>) -> ComResult<u64, NcStatus> {
        ComResult::from_fn(|| {
            self.calls.borrow_mut().push(Call::CopyOutput);
            self.inner.query_ref::<ISerializationOutputAbi>()?.copy_to(output.forward()?).into_result()
        })
    }
}

impl Drop for ObservedWriter {
    fn drop(&mut self) {
        self.calls.borrow_mut().push(Call::Drop);
    }
}

/// Keeps the observation log alive after any individual writer is dropped.
#[com_object(ISerializationFormat, persist = false)]
struct ObservedFormat {
    calls: Calls,
    refusal: Refusal,
}

impl ISerializationFormat for ObservedFormat {
    fn create_serializer(&self, bytes: u64, elements: u32, depth: u32, values: u64) -> ComResult<ComBox<ISerializerAbi>, NcStatus> {
        ComResult::from_fn(|| {
            let inner = neocogi_com_serialization::ncb::factory()
                .create_serializer(bytes, elements, depth, values)
                .into_result()?;
            ComBox::try_new(ObservedWriter {
                inner,
                calls: self.calls.clone(),
                refusal: self.refusal,
            })
        })
    }

    fn create_deserializer(&self, _: NcCopyFromBufferOffset<'_, u8>, _: u64, _: u32, _: u32, _: u64) -> ComResult<ComBox<IDeserializerAbi>, NcStatus> {
        ComResult::Err(NC_E_INVALID_ARG)
    }
}

fn observed(refusal: Refusal) -> (Format, Calls) {
    let calls = Calls::default();
    let format = Format::new(ComArc::new(ObservedFormat { calls: calls.clone(), refusal }), Limits::default());
    (format, calls)
}

/// Supplies a typed body without a separate fixture type for each case.
struct Value<F>(F);

impl<F> ComSerialize for Value<F>
where
    F: Fn(&mut Serializer<'_>) -> Result<(), NcStatus>,
{
    fn com_serialize(&self, writer: &mut Serializer<'_>) -> Result<(), NcStatus> {
        (self.0)(writer)
    }
}

fn reported(status: NcStatus, message: &str) -> Call {
    Call::Fail(status, message.to_owned())
}

/// Runs both owning entry points. Full call traces include finish, output and drop.
fn failures(refusal: Refusal, value: &impl ComSerialize, status: NcStatus, writes: Vec<Call>, report: Option<&str>, diagnostic: &str) {
    let (format, calls) = observed(refusal);
    assert_eq!(format.serialize_status(value), Err(status));
    let error = format.serialize(value).unwrap_err();
    assert_eq!(error.status, status);
    assert_eq!(error.message, diagnostic);
    let mut expected = Vec::new();
    for rich in [false, true] {
        expected.extend(writes.iter().cloned());
        if let Some(message) = report.filter(|_| rich) {
            expected.push(reported(status, message));
        }
        if rich {
            expected.extend([Call::Metadata, Call::Message, Call::Path]);
        }
        expected.push(Call::Drop);
    }
    assert_eq!(calls.take(), expected);
}

#[test]
fn first_child_error_blocks_rust_callbacks_and_com_writes() {
    let root = Value(|_: &mut Serializer<'_>| Err(NC_E_OUT_OF_RANGE));
    failures(
        Refusal::None,
        &root,
        NC_E_OUT_OF_RANGE,
        Vec::new(),
        Some("invalid persistent value"),
        "invalid persistent value",
    );

    let child = Value(|w: &mut Serializer<'_>| {
        w.serialize_u8(7)?;
        Err(NC_E_OUT_OF_RANGE)
    });
    failures(
        Refusal::None,
        &child,
        NC_E_OUT_OF_RANGE,
        vec![Call::Byte(7)],
        Some("invalid persistent value"),
        "invalid persistent value",
    );

    for parent_result in [Ok(()), Err(NC_E_INVALID_ARG)] {
        let parent = Value(|w: &mut Serializer<'_>| {
            w.sequence(2, |w| {
                assert_eq!(w.write(&child), Err(NC_E_OUT_OF_RANGE));
                assert_eq!(w.serialize_u8(9), Err(NC_E_OUT_OF_RANGE));
                let sibling = Value(|_: &mut Serializer<'_>| panic!("a failed writer entered another Rust value"));
                assert_eq!(w.write(&sibling), Err(NC_E_OUT_OF_RANGE));
                assert_eq!(w.error("later error"), NC_E_OUT_OF_RANGE);
                parent_result
            })
        });
        failures(
            Refusal::None,
            &parent,
            NC_E_OUT_OF_RANGE,
            vec![Call::Sequence(2), Call::Byte(7)],
            Some("invalid persistent value"),
            "invalid persistent value",
        );
    }
}

#[test]
fn explicit_report_is_sent_once_and_keeps_its_text() {
    let (format, calls) = observed(Refusal::None);
    let value = Value(|w: &mut Serializer<'_>| {
        assert_eq!(w.error("first refusal"), NC_E_INVALID_ARG);
        assert_eq!(w.error("later refusal"), NC_E_INVALID_ARG);
        Err(NC_E_OUT_OF_RANGE)
    });
    assert_eq!(format.serialize_status(&value), Err(NC_E_INVALID_ARG));
    assert_eq!(calls.take(), [reported(NC_E_INVALID_ARG, "first refusal"), Call::Drop]);

    let error = format.serialize(&value).unwrap_err();
    assert_eq!(error.status, NC_E_INVALID_ARG);
    assert_eq!(error.message, "first refusal");
    assert_eq!(
        calls.take(),
        [
            reported(NC_E_INVALID_ARG, "first refusal"),
            Call::Metadata,
            Call::Message,
            Call::Path,
            Call::Drop
        ]
    );
}

#[test]
fn native_write_and_finish_errors_keep_the_codec_diagnostic() {
    let scalar = Value(|w: &mut Serializer<'_>| {
        w.sequence(2, |w| {
            assert_eq!(w.serialize_u8(7), Err(NC_E_CLOSED));
            assert_eq!(w.serialize_u8(9), Err(NC_E_CLOSED));
            Ok(())
        })
    });
    failures(
        Refusal::Byte,
        &scalar,
        NC_E_CLOSED,
        vec![Call::Sequence(2), Call::Byte(7)],
        None,
        "format refused",
    );

    let field = Value(|w: &mut Serializer<'_>| {
        w.record(2, |w| {
            assert_eq!(w.write_field("first", &7u8), Err(NC_E_CLOSED));
            assert_eq!(w.write_field("second", &9u8), Err(NC_E_CLOSED));
            Ok(())
        })
    });
    failures(Refusal::Field, &field, NC_E_CLOSED, vec![Call::Record(2), Call::Field], None, "format refused");

    let aggregate = Value(|w: &mut Serializer<'_>| {
        assert_eq!(w.sequence(1, |_| panic!("the format refused to start the sequence")), Err(NC_E_CLOSED));
        assert_eq!(w.serialize_u8(9), Err(NC_E_CLOSED));
        Ok(())
    });
    failures(Refusal::Sequence, &aggregate, NC_E_CLOSED, vec![Call::Sequence(1)], None, "format refused");
    failures(
        Refusal::Finish,
        &7u8,
        NC_E_OUT_OF_MEMORY,
        vec![Call::Byte(7), Call::Finish],
        None,
        "format refused",
    );
}

#[test]
fn local_count_and_nested_finish_errors_obey_the_reporting_policy() {
    let incomplete = Value(|w: &mut Serializer<'_>| w.sequence(1, |_| Ok(())));
    failures(
        Refusal::None,
        &incomplete,
        NC_E_INVALID_ARG,
        vec![Call::Sequence(1)],
        Some("incomplete value"),
        "incomplete value",
    );

    let overrun = Value(|w: &mut Serializer<'_>| {
        w.sequence(1, |w| {
            w.serialize_u8(7)?;
            assert_eq!(w.serialize_u8(9), Err(NC_E_INVALID_ARG));
            Ok(())
        })
    });
    failures(
        Refusal::None,
        &overrun,
        NC_E_INVALID_ARG,
        vec![Call::Sequence(1), Call::Byte(7)],
        Some("unexpected child value"),
        "unexpected child value",
    );

    let nested_finish = Value(|w: &mut Serializer<'_>| {
        let child = Value(|w: &mut Serializer<'_>| {
            w.serialize_u8(7)?;
            assert_eq!(w.serialize(&9u8), Err(NC_E_INVALID_ARG));
            Ok(())
        });
        w.sequence(1, |w| w.write(&child))
    });
    failures(
        Refusal::None,
        &nested_finish,
        NC_E_INVALID_ARG,
        vec![Call::Sequence(1), Call::Byte(7)],
        Some("document finish inside a typed value"),
        "document finish inside a typed value",
    );

    if let Ok(too_large) = usize::try_from(u64::from(u32::MAX) + 1) {
        let oversized = Value(|w: &mut Serializer<'_>| w.sequence(too_large, |_| panic!("the count was rejected")));
        failures(
            Refusal::None,
            &oversized,
            NC_E_OUT_OF_RANGE,
            vec![],
            Some("length exceeds u32"),
            "length exceeds u32",
        );
    }
}

#[test]
fn a_different_native_report_cannot_replace_a_standalone_status() {
    let (format, calls) = observed(Refusal::DifferentReport);
    let value = Value(|_: &mut Serializer<'_>| Err(NC_E_OUT_OF_RANGE));
    let error = format.serialize(&value).unwrap_err();
    assert_eq!(error.status, NC_E_OUT_OF_RANGE);
    assert_eq!(error.message, "serialization operation failed");
    assert_eq!(
        calls.take(),
        [reported(NC_E_OUT_OF_RANGE, "invalid persistent value"), Call::Metadata, Call::Drop]
    );
}

#[test]
fn successful_finish_commits_once_and_failed_borrowed_writer_stays_failed() {
    let (format, calls) = observed(Refusal::None);
    let bytes = neocogi_com_serialization::ncb::to_vec(&7u8).unwrap();
    assert_eq!(format.serialize_status(&7u8), Ok(bytes.clone()));
    assert_eq!(calls.take(), [Call::Byte(7), Call::Finish, Call::ByteLen, Call::CopyOutput, Call::Drop]);
    assert_eq!(format.serialize(&7u8), Ok(bytes.clone()));
    assert_eq!(calls.take(), [Call::Byte(7), Call::Finish, Call::ByteLen, Call::CopyOutput, Call::Drop]);

    let mut writer = format.serializer().unwrap();
    {
        let mut serializer = Serializer::new(writer.as_com_mut());
        serializer.serialize(&7u8).unwrap();
        assert_eq!(serializer.serialize(&9u8), Err(NC_E_INVALID_ARG));
        assert_eq!(serializer.write(&9u8), Err(NC_E_INVALID_ARG));
        assert_eq!(serializer.error("already finished"), NC_E_INVALID_ARG);
    }
    assert_eq!(
        writer.query_ref::<ISerializationOutputAbi>().unwrap().byte_len(),
        ComResult::Ok(bytes.len() as u64)
    );
    drop(writer);
    assert_eq!(calls.take(), [Call::Byte(7), Call::Finish, Call::ByteLen, Call::Drop]);

    let mut writer = format.serializer().unwrap();
    let child = Value(|w: &mut Serializer<'_>| {
        w.serialize_u8(7)?;
        Err(NC_E_OUT_OF_RANGE)
    });
    assert_eq!(Serializer::new(writer.as_com_mut()).serialize(&child), Err(NC_E_OUT_OF_RANGE));
    assert_eq!(writer.as_com_mut().serialize_u8(9), ComResult::Err(NC_E_OUT_OF_RANGE));
    assert_eq!(writer.as_com_mut().finish(), ComResult::Err(NC_E_OUT_OF_RANGE));
    assert!(writer.query_ref::<ISerializationOutputAbi>().unwrap().byte_len().into_result().is_err());
    drop(writer);
    assert_eq!(
        calls.take(),
        [
            Call::Byte(7),
            reported(NC_E_OUT_OF_RANGE, "invalid persistent value"),
            Call::Byte(9),
            Call::Finish,
            Call::ByteLen,
            Call::Drop
        ]
    );
}
