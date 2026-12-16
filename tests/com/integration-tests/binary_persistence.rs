//! Persistent values are portable, deterministic, and reject malformed inputs.

use neocogi_com_serialization::ncb::{self as binary, Limits};
#[path = "support/allocation_probe.rs"]
mod allocation_probe;

use neocogi_com_sdk::{ComDeserialize, ComSerialize};
use std::collections::BTreeMap;

/// Representative recursive construction data, independent from live objects.
#[derive(Debug, PartialEq, ComSerialize, ComDeserialize)]
enum Node {
    /// No child content.
    Empty,
    /// One owned label.
    Label(String),
    /// Positional heterogeneous payload.
    Size(i32, u64),
    /// Named properties and recursively owned children.
    Group { enabled: bool, children: Vec<Node> },
}

/// Values combine records, options, fixed arrays and deterministic maps.
#[derive(Debug, PartialEq, ComSerialize, ComDeserialize)]
struct Document {
    /// Source-schema revision is independent from the binary codec marker.
    version: u32,
    /// Optional user-authored title.
    title: Option<String>,
    /// Application-chosen portable identifier bytes.
    kind: [u8; 16],
    /// Root construction tree.
    root: Node,
    /// Named external resource references.
    resources: BTreeMap<String, String>,
}

/// The fixture has every owned enum payload shape and non-ASCII strings.
fn document() -> Document {
    Document {
        version: 1,
        title: Some("Réglages".into()),
        kind: [7; 16],
        root: Node::Group {
            enabled: true,
            children: vec![Node::Empty, Node::Label("Save".into()), Node::Size(-3, u64::MAX)],
        },
        resources: BTreeMap::from([("icon".into(), "assets/save.png".into())]),
    }
}

/// Serialization preserves semantic values and produces deterministic bytes.
#[test]
fn nested_values_round_trip_and_reencode_identically() {
    let original = document();
    let encoded = binary::to_vec(&original).unwrap();
    let decoded: Document = binary::from_slice(&encoded).unwrap();
    assert_eq!(decoded, original);
    assert_eq!(binary::to_vec(&decoded).unwrap(), encoded);
}

/// A golden scalar encoding catches native-endian or native-usize regressions.
#[test]
fn golden_portable_widths_and_strict_tags() {
    assert_eq!(binary::to_vec(&0x01020304_u32).unwrap(), b"NCB\x01\x04\x03\x02\x01");
    assert_eq!(binary::to_vec(&1_usize).unwrap().len(), 12);
    assert!(binary::from_slice::<bool>(b"NCB\x01\x02").is_err());
    assert!(binary::from_slice::<Node>(b"NCB\x01\xff\xff\xff\xff").is_err());
    assert!(binary::from_slice::<String>(b"NCB\x01\x01\0\0\0\xff").is_err());
    assert!(binary::from_slice::<u32>(b"NCB\x02\0\0\0\0").is_err());
}

/// No truncated prefix of a complete document may be accepted.
#[test]
fn truncation_and_trailing_data_fail() {
    let encoded = binary::to_vec(&document()).unwrap();
    for end in 0..encoded.len() {
        assert!(binary::from_slice::<Document>(&encoded[..end]).is_err(), "accepted prefix {end}");
    }
    let mut trailing = encoded;
    trailing.push(0);
    assert!(binary::from_slice::<Document>(&trailing).is_err());
}

/// Limits cover recursive and zero-sized data before unbounded allocations.
#[test]
fn decoder_limits_and_fixed_lengths_are_enforced() {
    let encoded = binary::to_vec(&document()).unwrap();
    for limits in [
        Limits { bytes: 4, ..Limits::default() },
        Limits { depth: 2, ..Limits::default() },
        Limits { values: 3, ..Limits::default() },
    ] {
        assert!(binary::from_slice_with_limits::<Document>(&encoded, limits).is_err());
    }
    assert!(binary::from_slice::<Vec<()>>(b"NCB\x01\xff\xff\xff\xff").is_err());
    let three = binary::to_vec(&[1_u8, 2, 3]).unwrap();
    assert!(binary::from_slice::<[u8; 2]>(&three).is_err());
    assert!(binary::from_slice::<[u8; 4]>(&three).is_err());
    assert!(binary::to_vec_with_limits(&document(), Limits { bytes: 8, ..Limits::default() }).is_err());
}

/// A manual map writer exercises duplicate-key rejection in the actual decoder.
#[test]
fn repeated_keys_do_not_silently_overwrite() {
    let bytes = b"NCB\x01\x02\0\0\0\x01\x02\x01\x03";
    assert!(binary::from_slice::<BTreeMap<u8, u8>>(bytes).is_err());
}

/// A record makes the value budget span independent sibling collections.
#[derive(Debug, PartialEq, ComSerialize, ComDeserialize)]
struct BudgetRecord {
    /// First collection consumes part of the shared cumulative allowance.
    first: Vec<()>,
    /// Second collection must use what remains, rather than a fresh allowance.
    second: Vec<()>,
}

/// Fieldless and payload enums share one ordinal decoder without synthetic unit payloads.
#[derive(Debug, PartialEq, ComSerialize, ComDeserialize)]
enum BudgetChoice {
    /// No payload value follows this discriminant.
    First,
    /// A different ordinal must have the same structural accounting.
    Second,
}

/// Checks independently specified minimum structural budgets in both directions.
/// The golden bytes supply the exact byte boundary; lowering any other bound by
/// one must reject the same schema during writing and reading, including leaves.
fn assert_accounting<T: ComSerialize + ComDeserialize + std::fmt::Debug + PartialEq>(value: &T, values: usize, depth: usize, elements: usize) {
    let encoded = binary::to_vec(value).unwrap();
    let exact = Limits {
        bytes: encoded.len(),
        elements,
        depth,
        values,
    };
    assert_eq!(binary::encoded_len_with_limits(value, exact).unwrap(), encoded.len());
    assert_eq!(binary::to_vec_with_limits(value, exact).unwrap(), encoded);
    assert_eq!(&binary::from_slice_with_limits::<T>(&encoded, exact).unwrap(), value);

    // Internal length prefixes and tags must not consume extra values. Each
    // expected boundary is stated by the fixture's schema, not by codec state.
    let mut insufficient = vec![
        Limits { bytes: exact.bytes - 1, ..exact },
        Limits { values: exact.values - 1, ..exact },
        Limits { depth: exact.depth - 1, ..exact },
    ];
    if exact.elements != 0 {
        insufficient.push(Limits { elements: exact.elements - 1, ..exact });
    }
    for limits in insufficient {
        let written = binary::to_vec_with_limits(value, limits).unwrap_err();
        assert_eq!(
            binary::encoded_len_with_limits(value, limits).unwrap_err(),
            written,
            "measurement diverged from writer for {value:?} under {limits:?}"
        );
        assert!(
            binary::from_slice_with_limits::<T>(&encoded, limits).is_err(),
            "reader accepted {value:?} under {limits:?}"
        );
    }
}

/// Scalars are one value at depth one, even when they occupy no payload bytes.
#[test]
fn scalar_and_text_limits_count_values_instead_of_encoding_operations() {
    assert_accounting(&(), 1, 1, 0);
    assert_accounting(&true, 1, 1, 0);
    assert_accounting(&7u8, 1, 1, 0);
    assert_accounting(&7u16, 1, 1, 0);
    assert_accounting(&7u32, 1, 1, 0);
    assert_accounting(&7u64, 1, 1, 0);
    assert_accounting(&7usize, 1, 1, 0);
    assert_accounting(&-7i8, 1, 1, 0);
    assert_accounting(&-7i16, 1, 1, 0);
    assert_accounting(&-7i32, 1, 1, 0);
    assert_accounting(&-7i64, 1, 1, 0);
    assert_accounting(&-7isize, 1, 1, 0);
    assert_accounting(&1.25f32, 1, 1, 0);
    assert_accounting(&1.25f64, 1, 1, 0);
    // Text has explicit string semantics: its length prefix and UTF-8 bytes do
    // not behave like a vector's individual elements or values.
    assert_accounting(&String::new(), 1, 1, 0);
    assert_accounting(&"several UTF-8 bytes: é".to_owned(), 1, 1, 0);
}

/// Containers consume their own value, then share the remaining budget with children.
#[test]
fn collections_records_options_and_variants_have_symmetric_boundaries() {
    assert_accounting(&Vec::<u8>::new(), 1, 1, 0);
    assert_accounting(&vec![10u8, 20, 30], 4, 2, 3);
    assert_accounting(&vec![(); 3], 4, 2, 3);
    assert_accounting(&[10u8, 20, 30], 4, 2, 3);
    assert_accounting(&vec![vec![1u8, 2], vec![3]], 6, 3, 2);
    assert_accounting(&BudgetRecord { first: vec![(); 2], second: vec![(); 2] }, 7, 3, 2);
    assert_accounting(&BTreeMap::<u8, u8>::new(), 1, 1, 0);
    assert_accounting(&BTreeMap::from([(true, ())]), 3, 2, 1);
    assert_accounting(&BTreeMap::from([(7u8, vec![1u8, 2, 3])]), 6, 3, 3);
    assert_accounting(&Option::<u8>::None, 1, 1, 0);
    assert_accounting(&Some(7u8), 2, 2, 0);
    assert_accounting(&Some(Some(7u8)), 3, 3, 0);
    assert_accounting(&vec![None, Some(7u8)], 4, 3, 2);
    // Unit cases have no synthetic child; tuple and record payloads do have a
    // structural container in addition to the enclosing enum value.
    assert_accounting(&BudgetChoice::First, 1, 1, 0);
    assert_accounting(&BudgetChoice::Second, 1, 1, 0);
    assert_accounting(&Node::Empty, 1, 1, 0);
    assert_accounting(&Node::Label("label".into()), 2, 2, 0);
    assert_accounting(&Node::Size(7, 9), 4, 3, 2);
    assert_accounting(&Node::Group { enabled: true, children: vec![] }, 4, 3, 2);
}

/// An oversized byte collection exceeds the same value budget in both directions.
#[test]
fn oversized_byte_collection_is_rejected_by_both_directions() {
    let value = vec![42u8; 1_048_576];
    let limits = Limits {
        bytes: 16 * 1024 * 1024,
        elements: 16 * 1024 * 1024,
        depth: 192,
        values: 1_000_000,
    };
    assert!(binary::to_vec_with_limits(&value, limits).is_err());
    let permissive = Limits { values: 2_000_000, ..limits };
    let encoded = binary::to_vec_with_limits(&value, permissive).unwrap();
    assert_eq!(encoded.len(), 1_048_584);
    assert!(binary::from_slice_with_limits::<Vec<u8>>(&encoded, limits).is_err());
    assert_eq!(binary::from_slice_with_limits::<Vec<u8>>(&encoded, permissive).unwrap(), value);
}

/// Admission visits borrowed payloads without allocating their encoded copies;
/// actual encoding reports reservation failure instead of aborting the process.
#[test]
fn measurement_needs_no_output_allocation_and_encoding_failure_is_recoverable() {
    use allocation_probe::Probe;
    let text = "x".repeat(2 * 1024 * 1024);
    let probe = Probe::start(Some(0));
    let measured = binary::encoded_len_with_limits(&text, Limits::default());
    let report = probe.finish();
    assert_eq!(measured.unwrap(), text.len() + 8);
    assert_eq!(report.attempts, 0);
    assert_eq!(report.denied, 0);

    let probe = Probe::start(Some(0));
    let failed = binary::to_vec(&text);
    let report = probe.finish();
    assert_eq!(failed.unwrap_err().message, "output allocation failed");
    assert_eq!(report.denied, 1);
}

/// Generated owning format calls preserve allocation status at creation and during writes.
#[test]
fn owning_ncb_reports_output_allocation_refusal() {
    use allocation_probe::Probe;
    use neocogi_com_sdk::{NC_E_INVALID_ARG, NC_E_OUT_OF_MEMORY, NcOutputBuffer};
    use neocogi_com_sdk::serialization::{ISerializationDiagnosticsAbi, ISerializationOutputAbi};

    let format = binary::factory();
    let bytes = binary::to_vec(&8u64).unwrap();
    for ordinal in [1, 2] {
        // The first allocation owns the header buffer or input bytes.
        // The second owns the session after that storage already exists.
        let probe = Probe::start(Some(ordinal));
        let creation = format.create_serializer(64, 16, 8, 32);
        let report = probe.finish();
        assert_eq!(creation.into_result().err(), Some(NC_E_OUT_OF_MEMORY));
        assert_eq!(report.denied, 1);

        let probe = Probe::start(Some(ordinal));
        let creation = format.create_deserializer(neocogi_com_sdk::NcCopyFromBufferOffset::new(0, &bytes), 64, 16, 8, 32);
        let report = probe.finish();
        assert_eq!(creation.into_result().err(), Some(NC_E_OUT_OF_MEMORY));
        assert_eq!(report.denied, 1);
    }

    let mut writer = format.create_serializer(64, 16, 8, 32).into_result().unwrap();
    let probe = Probe::start(Some(1));
    let write = writer.serialize_u64(8);
    let report = probe.finish();
    assert_eq!(write, neocogi_com_sdk::ComResult::Err(NC_E_OUT_OF_MEMORY));
    assert_eq!(report.denied, 1);
    assert_eq!(writer.finish(), neocogi_com_sdk::ComResult::Err(NC_E_OUT_OF_MEMORY));

    let diagnostic = writer.query_ref::<ISerializationDiagnosticsAbi>().unwrap();
    let metadata = diagnostic.metadata().into_result().unwrap();
    assert_eq!(metadata.status, NC_E_OUT_OF_MEMORY);
    assert_eq!(metadata.byte_offset, 4);
    let mut message = NcOutputBuffer::<u8>::new();
    let len = metadata.message_len as usize;
    diagnostic.copy_message(message.output(0, len)).into_result().unwrap();
    assert_eq!(message.into_vec(), b"output allocation failed");
    assert_eq!(
        writer.query_ref::<ISerializationOutputAbi>().unwrap().byte_len(),
        neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG)
    );
}

#[test]
fn json_opens_a_parsed_sequence_without_replacing_its_storage() {
    use allocation_probe::Probe;
    use neocogi_com_serialization::json;
    use neocogi_com_sdk::NcCopyFromBufferOffset;

    let factory = json::factory();
    let mut reader = factory
        .create_deserializer(NcCopyFromBufferOffset::new(0, b"[1,2,3]"), 128, 16, 8, 32)
        .into_result()
        .unwrap();
    reader.enter_value().into_result().unwrap();
    let probe = Probe::start(Some(0));
    let count = reader.read_sequence();
    let report = probe.finish();
    assert_eq!(count, neocogi_com_sdk::ComResult::Ok(3));
    assert_eq!(report.attempts, 0);
}

/// Sweeps every successful JSON writer and reader allocation through native slots.
#[test]
fn json_recovers_from_allocation_refusal_during_document_traversal() {
    use allocation_probe::Probe;
    use neocogi_com_sdk::{NC_E_INVALID_ARG, NC_E_OUT_OF_MEMORY, NcOutputBuffer, NcStatus, serialization::Format};

    /// Traverses real codec state with fixed caller storage, including every
    /// kind of ordered scope and records selected out of lexical order.
    fn read(format: &Format) -> Result<(u16, u16), NcStatus> {
        let bytes = br#"{"z":{"$map":[["line\n\uD834\uDD1E",{"$case":"Ready","$value":{"$some":[7]}}]]},"a":42}"#;
        let text = |name: &'static str| neocogi_com_sdk::NcCopyFromBufferOffset::new(0, name.as_bytes());
        let mut reader = format.deserializer(bytes)?;
        reader.enter_value().into_result()?;
        if reader.read_record(2).into_result()? != 2 || !reader.field(text("z")).into_result()? {
            return Err(NC_E_INVALID_ARG);
        }
        reader.enter_value().into_result()?;
        if reader.read_map().into_result()? != 1 {
            return Err(NC_E_INVALID_ARG);
        }
        reader.enter_value().into_result()?;
        let width = reader.string_len().into_result()? as usize;
        let mut slots = [core::mem::MaybeUninit::uninit(); 24];
        let mut copied = 0;
        if width > slots.len() {
            return Err(NC_E_INVALID_ARG);
        }
        reader
            .copy_string(neocogi_com_sdk::NcOutput::from_slots(0, &mut slots[..width], &mut copied)?)
            .into_result()?;
        if copied != width {
            return Err(NC_E_INVALID_ARG);
        }
        reader.leave_value().into_result()?;
        reader.enter_value().into_result()?;
        if !reader.variant_is(0, text("Ready"), true).into_result()? {
            return Err(NC_E_INVALID_ARG);
        }
        reader.enter_value().into_result()?;
        if !reader.read_option().into_result()? {
            return Err(NC_E_INVALID_ARG);
        }
        reader.enter_value().into_result()?;
        if reader.read_sequence().into_result()? != 1 {
            return Err(NC_E_INVALID_ARG);
        }
        reader.enter_value().into_result()?;
        let mapped = reader.deserialize_u16().into_result()?;
        reader.leave_value().into_result()?;
        reader.leave_value().into_result()?; // sequence
        reader.leave_value().into_result()?; // option
        reader.leave_value().into_result()?; // variant
        reader.leave_value().into_result()?; // map
        if !reader.field(text("a")).into_result()? {
            return Err(NC_E_INVALID_ARG);
        }
        reader.enter_value().into_result()?;
        let scalar = reader.deserialize_u16().into_result()?;
        reader.leave_value().into_result()?;
        reader.leave_value().into_result()?; // record
        reader.finish().into_result()?;
        Ok((mapped, scalar))
    }

    let format = Format::new(neocogi_com_serialization::json::factory(), Limits::default());
    let mut fixture = document();
    fixture.title = Some("Réglages\n\"\\".into());

    let probe = Probe::start(None);
    let encoded = format.serialize_status(&fixture);
    let writes = probe.finish().attempts;
    let encoded = encoded.unwrap();
    assert!(writes > 10);
    for ordinal in 1..=writes {
        let probe = Probe::start(Some(ordinal));
        let result = format.serialize_status(&fixture);
        assert_eq!(probe.finish().denied, 1, "writer request {ordinal}");
        assert_eq!(result, Err(NC_E_OUT_OF_MEMORY), "writer request {ordinal}");
    }
    assert_eq!(format.serialize_status(&fixture).unwrap(), encoded);

    let probe = Probe::start(None);
    let result = read(&format);
    let reads = probe.finish().attempts;
    assert_eq!(result, Ok((7, 42)));
    assert!(reads > 10);
    for ordinal in 1..=reads {
        let probe = Probe::start(Some(ordinal));
        let result = read(&format);
        assert_eq!(probe.finish().denied, 1, "reader request {ordinal}");
        assert_eq!(result, Err(NC_E_OUT_OF_MEMORY), "reader request {ordinal}");
    }
    assert_eq!(read(&format), Ok((7, 42)));

    // An invalid duplicate payload must not displace the earlier duplicate-key diagnostic.
    let duplicate = br#"{"x":0,"x":[}"#;
    let error = format.deserialize::<()>(duplicate).unwrap_err();
    assert_eq!(error.status, NC_E_INVALID_ARG);
    assert_eq!(error.message, "duplicate JSON object key");
    assert_eq!((error.byte_offset, error.line, error.column), (Some(10), Some(1), Some(11)));

    // A present name is kept in the parent members, even while its value is consumed.
    let mut reader = format.deserializer(br#"{"a.b":7}"#).unwrap();
    reader.enter_value().into_result().unwrap();
    reader.read_record(1).into_result().unwrap();
    let probe = Probe::start(Some(0));
    let selected = reader.field(neocogi_com_sdk::NcCopyFromBufferOffset::new(0, b"a.b"));
    assert_eq!(probe.finish().attempts, 0);
    assert_eq!(selected, neocogi_com_sdk::ComResult::Ok(true));
    reader.enter_value().into_result().unwrap();
    assert_eq!(reader.deserialize_bool(), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
    let diagnostic = reader.query_ref::<neocogi_com_sdk::serialization::ISerializationDiagnosticsAbi>().unwrap();
    let mut path = NcOutputBuffer::<u8>::new();
    let length = diagnostic.metadata().into_result().unwrap().path_len as usize;
    diagnostic.copy_path(path.output(0, length)).into_result().unwrap();
    assert_eq!(path.into_vec(), br#"$["a.b"]"#);

    let mut writer = format.serializer().unwrap();
    writer.write_record(2).into_result().unwrap();
    let key = neocogi_com_sdk::NcCopyFromBufferOffset::new(0, b"x");
    writer.field(key).into_result().unwrap();
    writer.serialize_u16(7).into_result().unwrap();
    let probe = Probe::start(Some(0));
    let duplicate = writer.field(key);
    assert_eq!(probe.finish().attempts, 0);
    assert_eq!(duplicate, neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
    assert_eq!(writer.finish(), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));

    let mut reader = format.deserializer(br#"{"a.b":7}"#).unwrap();
    reader.enter_value().into_result().unwrap();
    reader.read_record(1).into_result().unwrap();
    assert!(reader.field(neocogi_com_sdk::NcCopyFromBufferOffset::new(0, b"a.b")).into_result().unwrap());
    reader.enter_value().into_result().unwrap();
    let mut path = NcOutputBuffer::from_vec(Vec::with_capacity(24));
    let probe = Probe::start(Some(0));
    let type_error = reader.deserialize_bool();
    let copied = reader
        .query_ref::<neocogi_com_sdk::serialization::ISerializationDiagnosticsAbi>()
        .and_then(|diagnostic| diagnostic.copy_path(path.output(0, 24)).into_result());
    assert!(probe.finish().denied >= 2);
    assert_eq!(type_error, neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
    assert_eq!(copied, Ok(1));
    assert_eq!(path.as_slice(), b"$");
}

/// Both codecs preserve a known status through persistent diagnostic allocation refusal.
#[test]
fn codec_diagnostics_use_static_fallback_after_continued_refusal() {
    use allocation_probe::Probe;
    use neocogi_com_sdk::{
        ComBox, ComInterface, NC_E_CLOSED, NcOutputBuffer, NcStatus,
        serialization::{DiagnosticInfo, Format, ISerializationDiagnosticsAbi},
    };

    fn details<I: ComInterface>(source: &ComBox<I>, message: &mut NcOutputBuffer<u8>) -> Result<DiagnosticInfo, NcStatus> {
        let diagnostics = source.query_ref::<ISerializationDiagnosticsAbi>()?;
        let info = diagnostics.metadata().into_result()?;
        diagnostics.copy_message(message.output(0, 64)).into_result()?;
        Ok(info)
    }

    for (format, bytes, offset) in [
        (binary::format(Limits::default()), b"NCB\x01\x07\x00".as_slice(), 6),
        (
            Format::new(neocogi_com_serialization::json::factory(), Limits::default()),
            b"7".as_slice(),
            u64::MAX,
        ),
    ] {
        let mut writer = format.serializer().unwrap();
        writer.serialize_u16(7).into_result().unwrap();
        let mut reader = format.deserializer(bytes).unwrap();
        reader.enter_value().into_result().unwrap();
        reader.deserialize_u16().into_result().unwrap();
        let mut write_message = NcOutputBuffer::from_vec(Vec::with_capacity(64));
        let mut read_message = NcOutputBuffer::from_vec(Vec::with_capacity(64));
        let text = neocogi_com_sdk::NcCopyFromBufferOffset::new(0, b"optional rich application detail");
        let probe = Probe::start(Some(0));
        let writer_status = writer.fail(NC_E_CLOSED, text);
        let reader_status = reader.fail(NC_E_CLOSED, text);
        let writer_details = details(&writer, &mut write_message);
        let reader_details = details(&reader, &mut read_message);
        assert!(probe.finish().denied >= 2);
        assert_eq!(writer_status, neocogi_com_sdk::ComResult::Err(NC_E_CLOSED));
        assert_eq!(reader_status, neocogi_com_sdk::ComResult::Err(NC_E_CLOSED));
        for (detail, message) in [(writer_details, write_message), (reader_details, read_message)] {
            let detail = detail.unwrap();
            assert_eq!(detail.status, NC_E_CLOSED);
            assert_eq!(detail.byte_offset, offset);
            assert_eq!(message.as_slice(), b"invalid persistent value");
        }
        assert_eq!(writer.finish(), neocogi_com_sdk::ComResult::Err(NC_E_CLOSED));
        assert_eq!(reader.finish(), neocogi_com_sdk::ComResult::Err(NC_E_CLOSED));
    }
}

/// A caller-supplied diagnostic retains both its text and its independent status.
#[test]
fn ncb_schema_messages_use_explicit_statuses() {
    use neocogi_com_sdk::{NC_E_INVALID_ARG, NC_E_NOT_FOUND, NC_E_OUT_OF_RANGE, NcCopyFromBufferOffset, NcOutputBuffer};
    use neocogi_com_sdk::serialization::ISerializationDiagnosticsAbi;

    let format = binary::factory();
    for (message, status) in [
        ("collection element limit", NC_E_NOT_FOUND),
        ("document byte limit", NC_E_OUT_OF_RANGE),
        ("length exceeds u32", NC_E_INVALID_ARG),
        ("custom limit diagnostic", NC_E_INVALID_ARG),
    ] {
        let mut writer = format.create_serializer(64, 16, 8, 32).into_result().unwrap();
        assert_eq!(
            writer.fail(status, NcCopyFromBufferOffset::new(0, message.as_bytes())),
            neocogi_com_sdk::ComResult::Err(status)
        );
        let diagnostic = writer.query_ref::<ISerializationDiagnosticsAbi>().unwrap();
        assert_eq!(diagnostic.metadata().into_result().unwrap().status, status);
        let mut copied = NcOutputBuffer::<u8>::new();
        diagnostic.copy_message(copied.output(0, message.len())).into_result().unwrap();
        assert_eq!(copied.into_vec(), message.as_bytes());
    }
}

/// The convenience API copies diagnostics for the failure actually returned to the caller.
#[test]
fn replaced_application_status_does_not_inherit_implementation_diagnostics() {
    use neocogi_com_sdk::{
        NC_E_INVALID_ARG, NC_E_NOT_FOUND, NcStatus,
        serialization::{Deserializer, Error, Format},
    };

    /// The typed reader reports its own error after seeing the implementation reject a bool.
    #[derive(Debug)]
    struct ReplacesFailure;
    impl ComDeserialize for ReplacesFailure {
        fn com_deserialize(reader: &mut Deserializer<'_>) -> Result<Self, NcStatus> {
            assert_eq!(reader.deserialize_bool(), Err(NC_E_INVALID_ARG));
            Err(NC_E_NOT_FOUND)
        }
    }

    let format = Format::new(binary::factory(), Limits::default());
    let bytes = format.serialize(&42u8).unwrap();
    let original = format.deserialize::<bool>(&bytes).unwrap_err();
    assert_eq!(original.status, NC_E_INVALID_ARG);
    assert_eq!(original.message, "invalid boolean");
    assert_eq!(format.deserialize::<ReplacesFailure>(&bytes).unwrap_err(), Error::from(NC_E_NOT_FOUND));
}

/// Ordinary ordered fields must be required unless trailing defaults are explicit.
#[derive(Debug, PartialEq, ComSerialize, ComDeserialize)]
struct OrderedState {
    /// First payload also checks that text remains one value rather than a byte sequence.
    label: String,
    /// Restricted scalar must remain checked even after acquiring the preceding field.
    enabled: bool,
}

/// Defaults apply only to missing trailing fields, never malformed present fields.
#[derive(Debug, PartialEq, ComSerialize, ComDeserialize)]
#[com_deserialize(default)]
struct DefaultState {
    /// Retained when the encoded record has no fields.
    label: String,
    /// Retained when the encoded record contains only its label.
    enabled: bool,
}
impl Default for DefaultState {
    /// Uses nonzero defaults so omitted values cannot be confused with fabricated zeros.
    fn default() -> Self {
        Self { label: "untitled".into(), enabled: true }
    }
}

/// Literal bytes are independent of both generated codecs and their helpers.
#[test]
fn positional_records_preserve_golden_bytes_defaults_and_error_offsets() {
    let full = b"NCB\x01\x02\0\0\0\x04\0\0\0Save\x01";
    let value = OrderedState { label: "Save".into(), enabled: true };
    assert_eq!(binary::to_vec(&value).unwrap(), full);
    assert_eq!(binary::from_slice::<OrderedState>(full).unwrap(), value);
    let mut fixed = [0; 32];
    let len = binary::to_slice(&value, &mut fixed).unwrap();
    assert_eq!(&fixed[..len], full);

    let prefix = b"NCB\x01\x01\0\0\0\x04\0\0\0Save";
    let error = binary::from_slice::<OrderedState>(prefix).unwrap_err();
    assert_eq!(error, binary::Error { offset: 16, message: "missing field" });
    assert_eq!(
        binary::from_slice::<DefaultState>(prefix).unwrap(),
        DefaultState { label: "Save".into(), enabled: true }
    );
    assert_eq!(binary::from_slice::<DefaultState>(b"NCB\x01\0\0\0\0").unwrap(), DefaultState::default());

    // Encoded field count two promises a bool. Its absence is truncation, not
    // permission to substitute Default; invalid present data also stays invalid.
    assert_eq!(
        binary::from_slice::<DefaultState>(&full[..16]).unwrap_err(),
        binary::Error { offset: 16, message: "truncated value" }
    );
    let mut invalid = *full;
    invalid[16] = 2;
    assert_eq!(
        binary::from_slice::<DefaultState>(&invalid).unwrap_err(),
        binary::Error { offset: 17, message: "invalid boolean" }
    );
    invalid[8] = 5;
    assert_eq!(
        binary::from_slice::<OrderedState>(&invalid[..16]).unwrap_err(),
        binary::Error { offset: 12, message: "truncated value" }
    );
    invalid[4] = 3;
    assert_eq!(
        binary::from_slice::<DefaultState>(&invalid).unwrap_err(),
        binary::Error {
            offset: 8,
            message: "unknown record fields"
        }
    );
}

/// Counts currently live values in the sole partial-construction resource test.
static ACQUIRED_FIELDS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Monotonic acquisitions prove each failure occurs after acquiring prior fields.
static TOTAL_ACQUIRED_FIELDS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// A decoded field with observable destruction and no serialized owner pointer.
#[derive(Debug)]
struct Acquired;
impl ComDeserialize for Acquired {
    /// Reads one byte inside the current value scope before publishing this test resource.
    fn com_deserialize(reader: &mut neocogi_com_sdk::serialization::Deserializer<'_>) -> Result<Self, neocogi_com_sdk::NcStatus> {
        u8::com_deserialize(reader)?;
        ACQUIRED_FIELDS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        TOTAL_ACQUIRED_FIELDS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(Self)
    }
}
impl Drop for Acquired {
    /// Every acquired field must be destroyed on a later field's decoding failure.
    fn drop(&mut self) {
        ACQUIRED_FIELDS.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    }
}

/// Uses direct named-field construction with a fallible final scalar.
#[derive(Debug, ComDeserialize)]
struct PartialRecord {
    /// Resource acquired before a later failure.
    _first: Acquired,
    /// A second resource proves cleanup is not limited to one temporary.
    _second: Acquired,
    /// Invalid tags force construction to unwind through ordinary Result propagation.
    _flag: bool,
}

/// Both multi-field payload forms must release acquired values without helper structs.
#[derive(Debug, ComDeserialize)]
#[allow(dead_code)] // The failure cases never publish a completed enum to inspect.
enum PartialChoice {
    /// Positional variant with one acquired resource and a failing scalar.
    Pair(Acquired, bool),
    /// Named variant with the same resource ownership but record diagnostics.
    Record {
        /// Resource acquired before the invalid tag.
        _first: Acquired,
        /// Restricted scalar rejected before constructing the variant.
        _flag: bool,
    },
}

/// Typed locals, arrays and enum constructor arguments must all clean up on error.
#[test]
fn partial_ordered_construction_drops_every_acquired_field() {
    assert_eq!(ACQUIRED_FIELDS.load(std::sync::atomic::Ordering::SeqCst), 0);
    let before = TOTAL_ACQUIRED_FIELDS.load(std::sync::atomic::Ordering::SeqCst);
    assert_eq!(
        binary::from_slice::<PartialRecord>(b"NCB\x01\x03\0\0\0\x01\x01\x02").unwrap_err(),
        binary::Error { offset: 11, message: "invalid boolean" }
    );
    assert_eq!(TOTAL_ACQUIRED_FIELDS.load(std::sync::atomic::Ordering::SeqCst) - before, 2);
    assert_eq!(ACQUIRED_FIELDS.load(std::sync::atomic::Ordering::SeqCst), 0);
    let before = TOTAL_ACQUIRED_FIELDS.load(std::sync::atomic::Ordering::SeqCst);
    assert_eq!(
        binary::from_slice::<[Acquired; 3]>(b"NCB\x01\x03\0\0\0\x01\x01").unwrap_err(),
        binary::Error { offset: 10, message: "truncated value" }
    );
    assert_eq!(TOTAL_ACQUIRED_FIELDS.load(std::sync::atomic::Ordering::SeqCst) - before, 2);
    assert_eq!(ACQUIRED_FIELDS.load(std::sync::atomic::Ordering::SeqCst), 0);
    for ordinal in [0u8, 1] {
        let mut bytes = *b"NCB\x01\0\0\0\0\x02\0\0\0\x01\x02";
        bytes[4] = ordinal;
        let before = TOTAL_ACQUIRED_FIELDS.load(std::sync::atomic::Ordering::SeqCst);
        assert_eq!(
            binary::from_slice::<PartialChoice>(&bytes).unwrap_err(),
            binary::Error { offset: 14, message: "invalid boolean" }
        );
        assert_eq!(TOTAL_ACQUIRED_FIELDS.load(std::sync::atomic::Ordering::SeqCst) - before, 1);
        assert_eq!(ACQUIRED_FIELDS.load(std::sync::atomic::Ordering::SeqCst), 0);
    }
}
