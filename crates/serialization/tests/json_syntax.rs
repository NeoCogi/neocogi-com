//! Strict custom JSON grammar, Unicode, numeric precision and error coordinates.
#![cfg(feature = "json")]
use neocogi_com_sdk::{ComBox, NcCopyFromBufferOffset, NcOutputBuffer, NcStatus, NC_E_INVALID_ARG, NC_E_OUT_OF_RANGE};
use neocogi_com_sdk::serialization::{Error, Format, Limits, ISerializationDiagnosticsAbi, ISerializationOutputAbi, ISerializerAbi};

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
        assert!(details.metadata().is_err(), "rejected {bytes:?}");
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
        let metadata = details.metadata().unwrap_or_else(|_| panic!("accepted {bytes:?}"));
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
    let metadata = source.query_ref::<ISerializationDiagnosticsAbi>().unwrap().metadata().unwrap();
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
        (1, 2, "begin_record", |w| {
            w.begin_sequence(0)?;
            w.end_sequence()?;
            w.begin_record(0)
        }),
        (1, 4, "begin_option", |w| {
            w.begin_option(false)?;
            w.begin_option(true)
        }),
        (2, 6, "serialize_bool", |w| {
            w.begin_option(false)?;
            w.serialize_bool(true)
        }),
        (2, 11, "serialize_bool", |w| {
            w.begin_option(true)?;
            w.serialize_u8(0)?;
            w.serialize_bool(true)
        }),
        (2, 3, "begin_option", |w| {
            w.begin_sequence(1)?;
            w.serialize_u8(0)?;
            w.begin_option(false)
        }),
        (3, 16, "begin_sequence", |w| {
            w.begin_map(1)?;
            w.serialize_u8(0)?;
            w.serialize_u8(0)?;
            w.begin_sequence(0)
        }),
        (2, 2, "begin_variant", |w| {
            w.begin_record(1)?;
            w.begin_variant(0, utf8("case"))
        }),
        (3, 11, "field", |w| {
            w.begin_record(2)?;
            w.field(utf8("a"))?;
            w.serialize_bool(true)?;
            w.field(utf8("a"))
        }),
        (2, 6, "field", |w| {
            w.begin_record(1)?;
            w.field(utf8("a"))?;
            w.field(utf8("b"))
        }),
        (1, 2, "field", |w| {
            w.begin_record(0)?;
            w.field(utf8("a"))
        }),
        (2, 23, "serialize_string", |w| {
            w.begin_variant(0, utf8(""))?;
            w.serialize_u8(0)?;
            w.serialize_string(utf8("extra"))
        }),
    ];
    for (case, (values, bytes, operation, write)) in cases.into_iter().enumerate() {
        let mut writer = writer(Limits { values, bytes, ..Limits::default() });
        assert_eq!(write(&mut writer), Err(NC_E_INVALID_ARG), "case {case}");
        let failure = Error::capture(NC_E_INVALID_ARG, &writer);
        assert_eq!(failure.message, operation, "case {case}");
        assert_eq!(writer.finish(), Err(NC_E_INVALID_ARG));
        assert_eq!(Error::capture(NC_E_INVALID_ARG, &writer), failure);
        assert_eq!(writer.query_ref::<ISerializationOutputAbi>().unwrap().byte_len(), Err(NC_E_INVALID_ARG));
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
        |w| w.serialize_string(NcCopyFromBufferOffset::new(0, b"\xff")),
        |w| w.begin_variant(0, NcCopyFromBufferOffset::new(1, b"name")),
        |w| w.serialize_f32(f32::NAN),
        |w| w.serialize_f64(f64::INFINITY),
    ];
    for write in cases {
        let mut writer = writer(limits);
        assert_eq!(write(&mut writer), Err(NC_E_INVALID_ARG));
    }
    assert_eq!(writer(limits).serialize_bool(false), Err(NC_E_OUT_OF_RANGE));
}

/// The staging bound includes compulsory syntax. For these unescaped,
/// single-digit examples, it is also the final encoded length.
#[test]
fn json_writer_admits_mandatory_bytes_before_staging() {
    let openings: [(usize, WriteValue); 6] = [
        (2, |w| w.begin_sequence(2)),
        (2, |w| w.begin_record(2)),
        (17, |w| w.begin_map(2)),
        (9, |w| w.begin_option(true)),
        (12, |w| w.begin_variant(0, utf8("A"))),
        (5, |w| {
            w.begin_record(1)?;
            w.field(utf8("a"))
        }),
    ];
    for (bytes, begin) in openings {
        let mut writer = writer(Limits { bytes, ..Limits::default() });
        assert_eq!(begin(&mut writer), Err(NC_E_OUT_OF_RANGE), "{bytes} bytes");
    }

    let cases: [(&str, WriteValue); 13] = [
        ("null", |w| w.serialize_unit()),
        ("true", |w| w.serialize_bool(true)),
        ("false", |w| w.serialize_bool(false)),
        ("0", |w| w.serialize_u8(0)),
        (r#""é""#, |w| w.serialize_string(utf8("é"))),
        ("[]", |w| {
            w.begin_sequence(0)?;
            w.end_sequence()
        }),
        ("[1,2]", |w| {
            w.begin_sequence(2)?;
            w.serialize_u8(1)?;
            w.serialize_u8(2)?;
            w.end_sequence()
        }),
        (r#"{"a":1,"b":2}"#, |w| {
            w.begin_record(2)?;
            w.field(utf8("a"))?;
            w.serialize_u8(1)?;
            w.field(utf8("b"))?;
            w.serialize_u8(2)?;
            w.end_record()
        }),
        (r#"{"$map":[[1,2],[3,4]]}"#, |w| {
            w.begin_map(2)?;
            for n in 1..=4 {
                w.serialize_u8(n)?;
            }
            w.end_map()
        }),
        ("null", |w| {
            w.begin_option(false)?;
            w.end_option()
        }),
        (r#"{"$some":1}"#, |w| {
            w.begin_option(true)?;
            w.serialize_u8(1)?;
            w.end_option()
        }),
        (r#"{"$case":"A"}"#, |w| {
            w.begin_variant(0, utf8("A"))?;
            w.end_variant()
        }),
        (r#"{"$case":"A","$value":1}"#, |w| {
            w.begin_variant(0, utf8("A"))?;
            w.serialize_u8(1)?;
            w.end_variant()
        }),
    ];
    for (expected, write) in cases {
        let bytes = expected.len();
        let mut exact = writer(Limits { bytes, ..Limits::default() });
        assert_eq!(write(&mut exact), Ok(()), "{expected}");
        exact.finish().unwrap();
        let output = exact.query_ref::<ISerializationOutputAbi>().unwrap();
        assert_eq!(output.byte_len(), Ok(bytes as u64));
        let mut copied = NcOutputBuffer::<u8>::new();
        assert_eq!(output.copy_to(copied.output(0, bytes)), Ok(bytes as u64));
        assert_eq!(copied.as_slice(), expected.as_bytes());

        let mut short = writer(Limits { bytes: bytes - 1, ..Limits::default() });
        assert_eq!(write(&mut short), Err(NC_E_OUT_OF_RANGE), "{expected}");
        assert_eq!(short.finish(), Err(NC_E_OUT_OF_RANGE));
    }
}

#[test]
fn json_writer_checks_escaped_size_at_finish_without_publishing_output() {
    let mut writer = writer(Limits { bytes: 3, ..Limits::default() });
    writer.serialize_string(utf8("\n")).unwrap();
    assert_eq!(writer.finish(), Err(NC_E_OUT_OF_RANGE));
    let output = writer.query_ref::<ISerializationOutputAbi>().unwrap();
    assert_eq!(output.byte_len(), Err(NC_E_INVALID_ARG));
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
    let option = format.deserialize::<Option<bool>>(br#"{"$some":7}"#).unwrap_err();
    assert_eq!(option.path, "$.$some");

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
            view.enter_value().unwrap();
            assert_eq!(view.begin_record(1), Ok(u32::from(present)));
            assert_eq!(view.field(key), Ok(present));
            let error = if present {
                view.enter_value().unwrap_err()
            } else {
                view.fail(NC_E_INVALID_ARG, NcCopyFromBufferOffset::new(0, b"missing field")).unwrap_err()
            };
            assert_eq!(error, if present { neocogi_com_sdk::NC_E_OUT_OF_RANGE } else { NC_E_INVALID_ARG });
            let first = Error::capture(error, &source);
            assert_eq!(first.path, path);
            assert_eq!(source.finish(), Err(error));
            assert_eq!(Error::capture(error, &source), first);
        }
    }
}
