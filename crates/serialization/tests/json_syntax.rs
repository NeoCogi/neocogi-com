//! Strict custom JSON grammar, Unicode, numeric precision and error coordinates.
#![cfg(feature = "json")]
use neocogi_com_sdk::{ComBox, NcCopyFromBufferOffset, NcOutputBuffer, NcStatus, NC_E_INVALID_ARG, NC_E_OUT_OF_RANGE};
use neocogi_com_sdk::serialization::{
    Error, Format, Limits, ISerializationDiagnosticsAbi, ISerializationOutputAbi, ISerializationSequenceAssemblyAbi, ISerializerAbi,
};

#[path = "support/json_numbers.rs"]
mod json_numbers;

/// Direct-width external conversion is independent from own-writer round trips.
#[test]
fn external_numbers_round_directly_and_preserve_owned_terminal_state() {
    json_numbers::assert_json_numbers(&format());
}

/// Exercises the normal owning COM factory rather than a private parser shortcut.
fn format() -> Format {
    Format::new(neocogi_com_serialization::json::factory(), Limits::default())
}

/// Parsing completes before a source is returned; an active source has no failure
/// even before a caller chooses which concrete application type to construct.
#[test]
fn valid_json_grammar_is_accepted_without_a_type_assumption() {
    let format = format();
    for bytes in [
        "null",
        "true",
        "false",
        "0",
        "-0",
        "-0.5",
        "1E+3",
        "1e-3",
        "[]",
        "{}",
        " \r\n\t[true, null, {\"é\":\"x\"}] \n",
    ] {
        let source = format.deserializer(bytes.as_bytes()).unwrap();
        let details = source.query_ref::<ISerializationDiagnosticsAbi>().unwrap();
        assert!(details.metadata().into_result().is_err(), "rejected {bytes:?}");
    }
}
/// Each malformed document fails during syntax admission, independently of any
/// typed-value mismatch that might otherwise mask acceptance of invalid JSON.
#[test]
fn malformed_json_is_rejected_before_typed_construction() {
    let format = format();
    for bytes in [
        "",
        " ",
        "True",
        "undefined",
        "NaN",
        "Infinity",
        "+1",
        "01",
        "-01",
        "-",
        "--1",
        ".1",
        "1.",
        "1.e2",
        "1e",
        "1e+",
        "1e-",
        "1e9999",
        "18446744073709551616",
        "-9223372036854775809",
        "[1,]",
        "[,1]",
        "[1 2]",
        "[",
        "{",
        "{x:1}",
        "{\"x\" 1}",
        "{\"x\":1,}",
        "{\"x\":1 \"y\":2}",
        "{\"x\":1,\"x\":2}",
        "true false",
        "nullX",
        "\u{b}0",
        "\u{a0}0",
        "\u{feff}{}",
        "\"unterminated",
        "\"a\nb\"",
        r#""\x20""#,
        r#""\u0""#,
        r#""\u00xz""#,
        r#""\ud800""#,
        r#""\udfff""#,
        r#""\ud800\u0041""#,
        r#""\ud800x\udc00""#,
    ] {
        let source = format.deserializer(bytes.as_bytes()).unwrap();
        let details = source.query_ref::<ISerializationDiagnosticsAbi>().unwrap();
        let metadata = details.metadata().into_result().unwrap_or_else(|_| panic!("accepted {bytes:?}"));
        assert!(metadata.status.is_err() && metadata.message_len > 0);
    }
}
/// Escapes decode to scalar values, including surrogate pairs and NUL; the writer
/// preserves every ASCII control and copies ordinary Unicode as UTF-8 in bulk.
#[test]
fn strings_preserve_unicode_and_escape_semantics() {
    let format = format();
    for (source, expected) in [
        (r#""\"\\\/\b\f\n\r\t""#, "\"\\/\u{8}\u{c}\n\r\t"),
        (r#""\u0000\u0041\u00e9""#, "\0Aé"),
        (r#""\ud83d\ude03""#, "😃"),
        (r#""\udbff\udfff""#, "\u{10ffff}"),
        ("\"é\u{85}\u{2028}\u{2029}\"", "é\u{85}\u{2028}\u{2029}"),
    ] {
        assert_eq!(format.deserialize::<String>(source.as_bytes()).unwrap(), expected);
    }
    let all_ascii: String = (0u8..=127).map(char::from).collect();
    let encoded = format.serialize(&all_ascii).unwrap();
    assert_eq!(format.deserialize::<String>(&encoded).unwrap(), all_ascii);
    assert_eq!(format.serialize(&"\0\u{8}\u{c}\n\r\t\"\\").unwrap(), br#""\u0000\b\f\n\r\t\"\\""#);
}
/// Shortest standard-library float formatting and parsing retain finite bits,
/// including generated exponent/mantissa combinations across the entire range.
#[test]
fn generated_finite_floats_round_trip_bit_for_bit() {
    let format = format();
    let mut bits = 0x123456789abcdef0u64;
    for _ in 0..2048 {
        bits = bits.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let value = f64::from_bits(bits);
        if value.is_finite() {
            let bytes = format.serialize(&value).unwrap();
            assert_eq!(
                format.deserialize::<f64>(&bytes).unwrap().to_bits(),
                bits,
                "{}",
                String::from_utf8_lossy(&bytes)
            );
        }
        let value = f32::from_bits(bits as u32);
        if value.is_finite() {
            let bytes = format.serialize(&value).unwrap();
            assert_eq!(format.deserialize::<f32>(&bytes).unwrap().to_bits(), value.to_bits());
        }
    }
}
/// Coordinates count UTF-8 bytes for offsets and Unicode scalars for columns.
#[test]
fn syntax_errors_identify_the_exact_byte_line_and_column() {
    let bytes = "{\n \"name\": \"é\",\n \"bad\": ]\n}".as_bytes();
    let source = format().deserializer(bytes).unwrap();
    let metadata = source.query_ref::<ISerializationDiagnosticsAbi>().unwrap().metadata().into_result().unwrap();
    assert_eq!((metadata.byte_offset, metadata.line, metadata.column), (25, 3, 9));
    let error = format().deserialize::<String>(b"\"a\xff\"").unwrap_err();
    assert_eq!(error.byte_offset, Some(2));
    assert_eq!((error.line, error.column), (Some(1), Some(3)));
}
/// Syntax's minimum two framing slots do not permit parsing an extra subtree.
#[test]
fn collection_admission_stops_before_the_next_subtree() {
    let format = Format::new(neocogi_com_serialization::json::factory(), Limits { elements: 0, ..Limits::default() });
    let error = format.deserialize::<Vec<()>>(b"[null,null,INVALID]").unwrap_err();
    assert_eq!(error.status, neocogi_com_sdk::NC_E_OUT_OF_RANGE);
    assert_eq!(error.byte_offset, Some(11));
}

type WriteValue = fn(&mut ComBox<ISerializerAbi>) -> Result<(), NcStatus>;

fn writer(limits: Limits) -> ComBox<ISerializerAbi> {
    Format::new(neocogi_com_serialization::json::factory(), limits).serializer().unwrap()
}

fn utf8(value: &str) -> NcCopyFromBufferOffset<'_, u8> {
    NcCopyFromBufferOffset::new(0, value.as_bytes())
}

/// Every start must find a destination even when it has no resources left.
#[test]
fn json_writer_rejects_impossible_destinations_before_charging_budget() {
    let cases: [(usize, usize, &str, WriteValue); 11] = [
        (1, 2, "write_record", |w| {
            w.write_sequence(0).into_result()?;
            w.write_record(0).into_result()
        }),
        (1, 4, "write_option", |w| {
            w.write_option(false).into_result()?;
            w.write_option(true).into_result()
        }),
        (2, 6, "serialize_bool", |w| {
            w.write_option(false).into_result()?;
            w.serialize_bool(true).into_result()
        }),
        (2, 11, "serialize_bool", |w| {
            w.write_option(true).into_result()?;
            w.serialize_u8(0).into_result()?;
            w.serialize_bool(true).into_result()
        }),
        (2, 3, "write_option", |w| {
            w.write_sequence(1).into_result()?;
            w.serialize_u8(0).into_result()?;
            w.write_option(false).into_result()
        }),
        (3, 16, "write_sequence", |w| {
            w.write_map(1).into_result()?;
            w.serialize_u8(0).into_result()?;
            w.serialize_u8(0).into_result()?;
            w.write_sequence(0).into_result()
        }),
        (2, 2, "write_variant", |w| {
            w.write_record(1).into_result()?;
            w.write_variant(0, utf8("case"), false).into_result()
        }),
        (3, 11, "field", |w| {
            w.write_record(2).into_result()?;
            w.field(utf8("a")).into_result()?;
            w.serialize_bool(true).into_result()?;
            w.field(utf8("a")).into_result()
        }),
        (2, 6, "field", |w| {
            w.write_record(1).into_result()?;
            w.field(utf8("a")).into_result()?;
            w.field(utf8("b")).into_result()
        }),
        (1, 2, "field", |w| {
            w.write_record(0).into_result()?;
            w.field(utf8("a")).into_result()
        }),
        (2, 23, "serialize_string", |w| {
            w.write_variant(0, utf8(""), true).into_result()?;
            w.serialize_u8(0).into_result()?;
            w.serialize_string(utf8("extra")).into_result()
        }),
    ];
    for (case, (values, bytes, operation, write)) in cases.into_iter().enumerate() {
        let mut writer = writer(Limits { values, bytes, ..Limits::default() });
        assert_eq!(write(&mut writer), Err(NC_E_INVALID_ARG), "case {case}");
        let failure = Error::capture(NC_E_INVALID_ARG, &writer);
        assert_eq!(failure.message, operation, "case {case}");
        assert_eq!(writer.finish(), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
        assert_eq!(Error::capture(NC_E_INVALID_ARG, &writer), failure);
        assert_eq!(
            writer.query_ref::<ISerializationOutputAbi>().unwrap().byte_len(),
            neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG)
        );
    }
}

/// Invalid input at an empty root still fails as malformed when limits are zero.
#[test]
fn json_writer_rejects_malformed_inputs_before_charging_budget() {
    let limits = Limits {
        values: 0,
        depth: 0,
        bytes: 0,
        ..Limits::default()
    };
    let cases: [WriteValue; 4] = [
        |w| w.serialize_string(NcCopyFromBufferOffset::new(0, b"\xff")).into_result(),
        |w| w.write_variant(0, NcCopyFromBufferOffset::new(1, b"name"), false).into_result(),
        |w| w.serialize_f32(f32::NAN).into_result(),
        |w| w.serialize_f64(f64::INFINITY).into_result(),
    ];
    for write in cases {
        let mut writer = writer(limits);
        assert_eq!(write(&mut writer), Err(NC_E_INVALID_ARG));
    }
    assert_eq!(writer(limits).serialize_bool(false), neocogi_com_sdk::ComResult::Err(NC_E_OUT_OF_RANGE));
}

/// The staging bound includes compulsory syntax. For these unescaped,
/// single-digit examples, it is also the final encoded length.
#[test]
fn json_writer_admits_mandatory_bytes_before_staging() {
    let openings: [(usize, WriteValue); 6] = [
        (2, |w| w.write_sequence(2).into_result()),
        (2, |w| w.write_record(2).into_result()),
        (17, |w| w.write_map(2).into_result()),
        (9, |w| w.write_option(true).into_result()),
        (12, |w| w.write_variant(0, utf8("A"), false).into_result()),
        (5, |w| {
            w.write_record(1).into_result()?;
            w.field(utf8("a")).into_result()
        }),
    ];
    for (bytes, begin) in openings {
        let mut writer = writer(Limits { bytes, ..Limits::default() });
        assert_eq!(begin(&mut writer), Err(NC_E_OUT_OF_RANGE), "{bytes} bytes");
    }

    let cases: [(&str, WriteValue); 13] = [
        ("null", |w| w.serialize_unit().into_result()),
        ("true", |w| w.serialize_bool(true).into_result()),
        ("false", |w| w.serialize_bool(false).into_result()),
        ("0", |w| w.serialize_u8(0).into_result()),
        (r#""é""#, |w| w.serialize_string(utf8("é")).into_result()),
        ("[]", |w| w.write_sequence(0).into_result()),
        ("[1,2]", |w| {
            w.write_sequence(2).into_result()?;
            w.serialize_u8(1).into_result()?;
            w.serialize_u8(2).into_result()
        }),
        (r#"{"a":1,"b":2}"#, |w| {
            w.write_record(2).into_result()?;
            w.field(utf8("a")).into_result()?;
            w.serialize_u8(1).into_result()?;
            w.field(utf8("b")).into_result()?;
            w.serialize_u8(2).into_result()
        }),
        (r#"{"$map":[[1,2],[3,4]]}"#, |w| {
            w.write_map(2).into_result()?;
            for n in 1..=4 {
                w.serialize_u8(n).into_result()?;
            }
            Ok(())
        }),
        ("null", |w| w.write_option(false).into_result()),
        (r#"{"$some":1}"#, |w| {
            w.write_option(true).into_result()?;
            w.serialize_u8(1).into_result()
        }),
        (r#"{"$case":"A"}"#, |w| w.write_variant(0, utf8("A"), false).into_result()),
        (r#"{"$case":"A","$value":1}"#, |w| {
            w.write_variant(0, utf8("A"), true).into_result()?;
            w.serialize_u8(1).into_result()
        }),
    ];
    for (expected, write) in cases {
        let bytes = expected.len();
        let mut exact = writer(Limits { bytes, ..Limits::default() });
        assert_eq!(write(&mut exact), Ok(()), "{expected}");
        exact.finish().into_result().unwrap();
        let output = exact.query_ref::<ISerializationOutputAbi>().unwrap();
        assert_eq!(output.byte_len(), neocogi_com_sdk::ComResult::Ok(bytes as u64));
        let mut copied = NcOutputBuffer::<u8>::new();
        assert_eq!(output.copy_to(copied.output(0, bytes)), neocogi_com_sdk::ComResult::Ok(bytes as u64));
        assert_eq!(copied.as_slice(), expected.as_bytes());

        let mut short = writer(Limits { bytes: bytes - 1, ..Limits::default() });
        assert_eq!(write(&mut short), Err(NC_E_OUT_OF_RANGE), "{expected}");
        assert_eq!(short.finish(), neocogi_com_sdk::ComResult::Err(NC_E_OUT_OF_RANGE));
    }
}

#[test]
fn json_writer_checks_escaped_size_at_finish_without_publishing_output() {
    let mut writer = writer(Limits { bytes: 3, ..Limits::default() });
    writer.serialize_string(utf8("\n")).into_result().unwrap();
    assert_eq!(writer.finish(), neocogi_com_sdk::ComResult::Err(NC_E_OUT_OF_RANGE));
    let output = writer.query_ref::<ISerializationOutputAbi>().unwrap();
    assert_eq!(output.byte_len(), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
}

/// Entered, selected and missing fields share the unambiguous name rendering.
#[test]
fn logical_paths_quote_ambiguous_literal_field_names() {
    use neocogi_com_sdk::{ComDeserialize, NC_E_INVALID_ARG, NcCopyFromBufferOffset, NcStatus};
    use neocogi_com_sdk::serialization::{Deserializer, Error};

    #[derive(Debug, ComDeserialize)]
    #[allow(dead_code)]
    struct Nested {
        a: Inner,
    }
    #[derive(Debug, ComDeserialize)]
    #[allow(dead_code)]
    struct Inner {
        b: bool,
    }

    let format = format();
    let nested = format.deserialize::<Nested>(br#"{"a":{"b":7}}"#).unwrap_err();
    assert_eq!(nested.path, "$.a.b");
    let option = format.deserialize::<Option<bool>>(br#"{"$case":"Some","$value":7}"#).unwrap_err();
    assert_eq!(option.path, "$.$value");

    /// Reads a single literal dotted name through the typed record facade.
    #[derive(Debug)]
    struct Dotted;
    impl ComDeserialize for Dotted {
        fn com_deserialize(reader: &mut Deserializer<'_>) -> Result<Self, NcStatus> {
            reader.record(1, |fields| {
                fields.read_field::<bool>("a.b")?.map(|_| Self).ok_or_else(|| fields.error("missing field"))
            })
        }
    }
    let literal = format.deserialize::<Dotted>(br#"{"a.b":7}"#).unwrap_err();
    assert_eq!(literal.path, r#"$["a.b"]"#);

    for (name, document, path) in [
        ("a.b", r#"{"a.b":7}"#, r#"$["a.b"]"#),
        ("a\"b", r#"{"a\"b":7}"#, r#"$["a\"b"]"#),
        ("a\\b", r#"{"a\\b":7}"#, r#"$["a\\b"]"#),
        ("a[0]", r#"{"a[0]":7}"#, r#"$["a[0]"]"#),
        ("", r#"{"":7}"#, r#"$[""]"#),
        ("a\x01\n", r#"{"a\u0001\n":7}"#, r#"$["a\u0001\n"]"#),
        ("é", r#"{"é":7}"#, r#"$["é"]"#),
        ("$some", r#"{"$some":7}"#, r#"$["$some"]"#),
    ] {
        let key = NcCopyFromBufferOffset::new(0, name.as_bytes());
        for present in [false, true] {
            let limits = Limits { depth: 1, ..Limits::default() };
            let bounded = Format::new(neocogi_com_serialization::json::factory(), limits);
            let mut source = bounded.deserializer(if present { document.as_bytes() } else { b"{}" }).unwrap();
            let mut view = source.as_com_mut();
            view.enter_value().into_result().unwrap();
            assert_eq!(view.read_record(1), neocogi_com_sdk::ComResult::Ok(u32::from(present)));
            assert_eq!(view.field(key), neocogi_com_sdk::ComResult::Ok(present));
            let error = if present {
                view.enter_value().into_result().unwrap_err()
            } else {
                view.fail(NC_E_INVALID_ARG, NcCopyFromBufferOffset::new(0, b"missing field"))
                    .into_result()
                    .unwrap_err()
            };
            assert_eq!(error, if present { neocogi_com_sdk::NC_E_OUT_OF_RANGE } else { NC_E_INVALID_ARG });
            let first = Error::capture(error, &source);
            assert_eq!(first.path, path);
            assert_eq!(source.finish(), neocogi_com_sdk::ComResult::Err(error));
            assert_eq!(Error::capture(error, &source), first);
        }
    }
}

/// Collects the complete bytes published by a successful document finish.
fn finish(mut writer: ComBox<ISerializerAbi>) -> Vec<u8> {
    writer.finish().into_result().unwrap();
    let output = writer.query_ref::<ISerializationOutputAbi>().unwrap();
    let len = output.byte_len().into_result().unwrap() as usize;
    let mut buffer = NcOutputBuffer::new();
    assert_eq!(output.copy_to(buffer.output(0, len)).into_result().unwrap() as usize, len);
    buffer.into_vec()
}

#[test]
fn counted_children_complete_each_ordinary_parent() {
    let mut writer = format().serializer().unwrap();
    writer.write_sequence(5).into_result().unwrap();
    writer.write_sequence(0).into_result().unwrap();
    writer.write_record(1).into_result().unwrap();
    writer.field(utf8("empty")).into_result().unwrap();
    writer.write_map(0).into_result().unwrap();
    writer.write_option(false).into_result().unwrap();
    writer.write_variant(0, utf8("Unit"), false).into_result().unwrap();
    writer.write_variant(1, utf8("Payload"), true).into_result().unwrap();
    writer.write_option(true).into_result().unwrap();
    writer.serialize_u32(9).into_result().unwrap();
    assert_eq!(
        finish(writer),
        br#"[[],{"empty":{"$map":[]}},null,{"$case":"Unit"},{"$case":"Payload","$value":{"$some":9}}]"#
    );
}

#[test]
fn incomplete_map_and_excess_root_value_poison_the_writer() {
    let format = format();
    let mut writer = format.serializer().unwrap();
    writer.write_map(1).into_result().unwrap();
    writer.serialize_u32(1).into_result().unwrap();
    assert_eq!(writer.finish(), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
    assert_eq!(writer.serialize_u32(2), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
    assert!(writer.query_ref::<ISerializationOutputAbi>().unwrap().byte_len().into_result().is_err());

    let mut writer = format.serializer().unwrap();
    writer.write_record(0).into_result().unwrap();
    assert_eq!(writer.serialize_unit(), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
    assert_eq!(writer.finish(), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
}

#[test]
fn typed_record_can_probe_absence_after_its_last_child() {
    let format = format();
    let mut reader = format.deserializer(br#"{"present":{"$case":"Payload","$value":[]}}"#).unwrap();
    reader.enter_value().into_result().unwrap();
    assert_eq!(reader.read_record(2), neocogi_com_sdk::ComResult::Ok(1));
    assert_eq!(reader.field(utf8("present")), neocogi_com_sdk::ComResult::Ok(true));
    reader.enter_value().into_result().unwrap();
    assert_eq!(reader.variant_is(0, utf8("Unit"), false), neocogi_com_sdk::ComResult::Ok(false));
    assert_eq!(reader.variant_is(1, utf8("Payload"), true), neocogi_com_sdk::ComResult::Ok(true));
    reader.enter_value().into_result().unwrap();
    assert_eq!(reader.read_sequence(), neocogi_com_sdk::ComResult::Ok(0));
    reader.leave_value().into_result().unwrap();
    reader.leave_value().into_result().unwrap();
    assert_eq!(reader.field(utf8("missing_default")), neocogi_com_sdk::ComResult::Ok(false));
    reader.leave_value().into_result().unwrap();
    reader.finish().into_result().unwrap();
}

#[test]
fn selected_record_fields_and_pending_strings_require_consumption() {
    let format = format();
    let mut reader = format.deserializer(br#"{"kept":1}"#).unwrap();
    reader.enter_value().into_result().unwrap();
    assert_eq!(reader.read_record(1), neocogi_com_sdk::ComResult::Ok(1));
    assert_eq!(reader.field(utf8("kept")), neocogi_com_sdk::ComResult::Ok(true));
    assert_eq!(reader.leave_value(), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
    assert_eq!(reader.finish(), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));

    let mut reader = format.deserializer(br#""text""#).unwrap();
    reader.enter_value().into_result().unwrap();
    assert_eq!(reader.string_len(), neocogi_com_sdk::ComResult::Ok(4));
    assert_eq!(reader.leave_value(), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
    let mut buffer = NcOutputBuffer::new();
    assert_eq!(reader.copy_string(buffer.output(0, 4)), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
    assert!(buffer.is_empty());
}

#[test]
fn matching_cases_require_the_declared_payload_arity() {
    let format = format();
    for (input, has_payload) in [(&br#"{"$case":"Case"}"#[..], true), (&br#"{"$case":"Case","$value":null}"#[..], false)] {
        let mut reader = format.deserializer(input).unwrap();
        reader.enter_value().into_result().unwrap();
        assert_eq!(
            reader.variant_is(1, utf8("Case"), has_payload),
            neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG)
        );
        assert_eq!(reader.leave_value(), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
    }
}

#[test]
fn only_accepted_graph_assembly_rotates_the_pristine_document_sequence() {
    let mut counted = format().serializer().unwrap();
    counted.write_sequence(3).into_result().unwrap();
    assert_eq!(
        counted
            .query_mut::<ISerializationSequenceAssemblyAbi>()
            .unwrap()
            .begin_sequence_assembly(false, true),
        neocogi_com_sdk::ComResult::Ok(false)
    );
    for value in [10, 20, 30] {
        counted.serialize_u32(value).into_result().unwrap();
    }
    assert_eq!(finish(counted), b"[10,20,30]");

    let format = Format::new(neocogi_com_serialization::json::graph_factory(), Limits::default());
    for (nested, trailing_first, last_first, expected) in [
        (false, false, true, b"[10,[30,40],20]".as_slice()),
        (false, true, true, b"[10,[30,40],20]".as_slice()),
        (false, false, false, b"[[30,40],20,10]".as_slice()),
        (true, false, false, b"[[[30,40],20,10]]".as_slice()),
    ] {
        let mut writer = format.serializer().unwrap();
        if nested {
            writer.write_sequence(1).into_result().unwrap();
        }
        writer.write_sequence(3).into_result().unwrap();
        assert_eq!(
            writer
                .query_mut::<ISerializationSequenceAssemblyAbi>()
                .unwrap()
                .begin_sequence_assembly(trailing_first, last_first),
            neocogi_com_sdk::ComResult::Ok(true)
        );
        if trailing_first {
            writer.serialize_u32(20).into_result().unwrap();
        }
        writer
            .query_mut::<ISerializationSequenceAssemblyAbi>()
            .unwrap()
            .serialize_deferred_u32(0)
            .into_result()
            .unwrap();
        writer.serialize_u32(30).into_result().unwrap();
        writer
            .query_mut::<ISerializationSequenceAssemblyAbi>()
            .unwrap()
            .end_sequence_assembly(NcCopyFromBufferOffset::new(0, &[1, 0]), NcCopyFromBufferOffset::new(0, &[40]))
            .into_result()
            .unwrap();
        if !trailing_first {
            writer.serialize_u32(20).into_result().unwrap();
        }
        writer.serialize_u32(10).into_result().unwrap();
        assert_eq!(finish(writer), expected);
    }
}

#[test]
fn last_first_assembly_requires_an_unstarted_three_member_document() {
    let format = Format::new(neocogi_com_serialization::json::graph_factory(), Limits::default());
    for (count, write_first) in [(2, false), (3, true)] {
        let mut writer = format.serializer().unwrap();
        writer.write_sequence(count).into_result().unwrap();
        if write_first {
            writer.serialize_unit().into_result().unwrap();
        }
        assert_eq!(
            writer
                .query_mut::<ISerializationSequenceAssemblyAbi>()
                .unwrap()
                .begin_sequence_assembly(false, true),
            neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG)
        );
        assert_eq!(writer.finish(), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
    }
}
