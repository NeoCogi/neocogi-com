//! Production codecs share typed values, bounded sessions and static registration.
#![cfg(feature = "plugin")]
use std::collections::BTreeMap;
use neocogi_com_sdk::{ComSerialize, ComDeserialize, NcCopyFromBufferOffset, NC_E_NOINTERFACE};
use neocogi_com_sdk::serialization::{Format, Limits};

/// Exercises all derived payload shapes and named case probing.
#[derive(Debug, PartialEq, ComSerialize, ComDeserialize)]
enum Case {
    Empty,
    One(u64),
    Pair(bool, String),
    Named { r#type: i32, values: Vec<u16> },
}
/// Representative nested document with integer endpoints and nontrivial UTF-8.
#[derive(Debug, PartialEq, ComSerialize, ComDeserialize)]
struct Document {
    label: String,
    flag: bool,
    unit: (),
    unsigned: u64,
    signed: i64,
    small: u8,
    short: i16,
    word: u32,
    real: f64,
    single: f32,
    choices: Vec<Case>,
    entries: BTreeMap<i32, String>,
    option: Option<Option<u8>>,
}
/// Includes both escaped control characters and Unicode line separators.
fn document() -> Document {
    Document {
        label: "é\n\"\\\0\u{85}\u{2028}\u{2029}".into(),
        flag: true,
        unit: (),
        unsigned: u64::MAX,
        signed: i64::MIN,
        small: u8::MAX,
        short: i16::MIN,
        word: u32::MAX,
        real: -0.0,
        single: 0.125,
        choices: vec![
            Case::Empty,
            Case::One(u64::MAX),
            Case::Pair(false, "true".into()),
            Case::Named { r#type: -42, values: vec![0, u16::MAX] },
        ],
        entries: BTreeMap::from([(-9, "left".into()), (17, "right".into())]),
        option: Some(None),
    }
}
/// Iterates only factories actually compiled into this one plugin.
fn formats() -> Vec<(&'static str, Format)> {
    let root = neocogi_com_serialization::factory();
    let mut result = Vec::new();
    for (name, present) in [("ncb", true), ("json", cfg!(feature = "json"))] {
        let factory = root.format(NcCopyFromBufferOffset::new(0, name.as_bytes()));
        if present {
            result.push((name, Format::new(factory.into_result().unwrap(), Limits::default())));
        } else {
            assert_eq!(factory.into_result().unwrap_err(), NC_E_NOINTERFACE);
        }
    }
    result
}
/// The default never changes when optional codecs are enabled or disabled.
#[test]
fn ncb_is_unconditional_and_default() {
    let root = neocogi_com_serialization::factory();
    let format = Format::new(root.default_format().into_result().unwrap(), Limits::default());
    assert_eq!(format.serialize(&42u32).unwrap(), b"NCB\x01\x2a\0\0\0");
    assert_eq!(
        root.format(NcCopyFromBufferOffset::new(0, b"unknown")).into_result().unwrap_err(),
        NC_E_NOINTERFACE
    );
    assert_eq!(
        neocogi_com_serialization::ncb::format(Limits::default()).serialize(&42u32).unwrap(),
        b"NCB\x01\x2a\0\0\0"
    );
}
/// Both JSON selectors are unavailable without the optional codec. NCB remains usable.
#[cfg(not(feature = "json"))]
#[test]
fn default_static_plugin_omits_json() {
    let root = neocogi_com_serialization::factory();
    for name in ["json", "json-graph"] {
        assert_eq!(
            root.format(NcCopyFromBufferOffset::new(0, name.as_bytes())).into_result().unwrap_err(),
            NC_E_NOINTERFACE
        );
    }
    let format = Format::new(root.default_format().into_result().unwrap(), Limits::default());
    assert_eq!(format.serialize(&()).unwrap(), b"NCB\x01");
}

/// Both names select JSON, but only the graph selector opts into sequence assembly.
#[cfg(feature = "json")]
#[test]
fn json_selectors_preserve_their_assembly_modes() {
    use neocogi_com_sdk::serialization::ISerializationSequenceAssemblyAbi;
    let root = neocogi_com_serialization::factory();
    for (name, enabled) in [("json", false), ("json-graph", true)] {
        let factory = root.format(NcCopyFromBufferOffset::new(0, name.as_bytes())).into_result().unwrap();
        let format = Format::new(factory, Limits::default());
        assert_eq!(format.serialize(&[30u32, 40]).unwrap(), b"[30,40]");
        let mut writer = format.serializer().unwrap();
        let mut assembly = writer.query_mut::<ISerializationSequenceAssemblyAbi>().unwrap();
        assert_eq!(assembly.begin_sequence_assembly(false, false).into_result(), Ok(enabled));
    }
}

/// Integer endpoints, nested options, arbitrary map keys and every payload shape
/// survive actual COM calls through every enabled production implementation.
#[test]
fn all_enabled_formats_preserve_the_same_typed_values() {
    let value = document();
    for (name, format) in formats() {
        let bytes = format.serialize(&value).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let decoded: Document = format
            .deserialize(&bytes)
            .unwrap_or_else(|e| panic!("{name}: {e:?}\n{}", String::from_utf8_lossy(&bytes)));
        assert_eq!(decoded, value, "{name}");
        assert_eq!(decoded.real.to_bits(), value.real.to_bits(), "negative zero: {name}");
        for option in [None, Some(None), Some(Some(7u8))] {
            assert_eq!(format.deserialize::<Option<Option<u8>>>(&format.serialize(&option).unwrap()).unwrap(), option);
        }
        let bytes = format.serialize(&Vec::<u32>::new()).unwrap();
        assert!(format.deserialize::<Vec<u32>>(&bytes).unwrap().is_empty());
    }
}

/// Rust enums follow the format's ordinary variant convention.
#[test]
fn rust_option_and_result_serialize_as_ordinary_enums() {
    for (name, format) in formats() {
        for (value, ncb, json) in [
            (Ok(7u8), &b"NCB\x01\0\0\0\0\x07"[..], &br#"{"$case":"Ok","$value":7}"#[..]),
            (Err(9u8), &b"NCB\x01\x01\0\0\0\x09"[..], &br#"{"$case":"Err","$value":9}"#[..]),
        ] {
            let bytes = format.serialize(&value).unwrap();
            let expected = if name == "ncb" { ncb } else { json };
            assert_eq!(bytes, expected, "{name}");
            assert_eq!(format.deserialize::<Result<u8, u8>>(&bytes).unwrap(), value, "{name}");
        }
        for (value, ncb, json) in [
            (None, &b"NCB\x01\0\0\0\0"[..], &br#"{"$case":"None"}"#[..]),
            (Some(9u8), &b"NCB\x01\x01\0\0\0\x09"[..], &br#"{"$case":"Some","$value":9}"#[..]),
        ] {
            let bytes = format.serialize(&value).unwrap();
            let expected = if name == "ncb" { ncb } else { json };
            assert_eq!(bytes, expected, "{name}");
            assert_eq!(format.deserialize::<Option<u8>>(&bytes).unwrap(), value, "{name}");
        }
    }
}
/// Exact encoded bytes and logical budgets apply independently of text framing.
#[test]
fn byte_value_container_and_depth_limits_are_enforced() {
    for (name, full) in formats() {
        let value = vec![1u32, 2, 3];
        let bytes = full.serialize(&value).unwrap();
        let factory = neocogi_com_serialization::factory()
            .format(NcCopyFromBufferOffset::new(0, name.as_bytes()))
            .into_result()
            .unwrap();
        let exact = Limits {
            bytes: bytes.len(),
            elements: 3,
            depth: 2,
            values: 4,
        };
        let format = Format::new(factory.clone(), exact);
        assert_eq!(format.serialize(&value).unwrap(), bytes, "{name}");
        assert_eq!(format.deserialize::<Vec<u32>>(&bytes).unwrap(), value, "{name}");
        for limited in [
            Limits { bytes: exact.bytes - 1, ..exact },
            Limits { elements: 2, ..exact },
            Limits { depth: 1, ..exact },
            Limits { values: 3, ..exact },
        ] {
            let format = Format::new(factory.clone(), limited);
            assert!(format.serialize(&value).is_err(), "{name}: {limited:?}");
            assert!(format.deserialize::<Vec<u32>>(&bytes).is_err(), "{name}: {limited:?}");
        }
    }
}

/// A counted sequence with children must admit their next level when it opens.
#[test]
fn nonempty_sequence_preflights_its_next_depth() {
    use neocogi_com_sdk::NC_E_OUT_OF_RANGE;
    let root = neocogi_com_serialization::factory();
    for (name, _) in formats() {
        let factory = root.format(NcCopyFromBufferOffset::new(0, name.as_bytes())).into_result().unwrap();
        for depth in [2, 129] {
            let format = Format::new(factory.clone(), Limits { depth, ..Limits::default() });
            let ceiling = depth.min(128);
            for count in [0, 1] {
                let mut writer = format.serializer().unwrap();
                let mut view = writer.as_com_mut();
                for _ in 1..ceiling {
                    view.write_sequence(1).into_result().unwrap();
                }
                if count == 0 {
                    view.write_sequence(0).into_result().unwrap();
                    view.finish().into_result().unwrap();
                } else {
                    assert_eq!(view.write_sequence(1), neocogi_com_sdk::ComResult::Err(NC_E_OUT_OF_RANGE), "{name} at {depth}");
                    assert_eq!(view.finish(), neocogi_com_sdk::ComResult::Err(NC_E_OUT_OF_RANGE), "{name} is terminal");
                }
            }
        }
    }
}

/// A malformed nested writer stops before an extra value can fill a sibling slot.
#[test]
fn typed_nested_writers_cannot_fill_their_parents_next_slot() {
    use neocogi_com_sdk::{NC_E_INVALID_ARG, NcStatus};
    use neocogi_com_sdk::serialization::Serializer;

    fn two_values(writer: &mut Serializer<'_>) -> Result<(), NcStatus> {
        writer.write(&7u8)?;
        writer.write(&8u8)
    }

    struct Twice;
    impl ComSerialize for Twice {
        fn com_serialize(&self, writer: &mut Serializer<'_>) -> Result<(), NcStatus> {
            two_values(writer)
        }
    }

    struct Parent {
        delegated: bool,
    }
    impl ComSerialize for Parent {
        fn com_serialize(&self, writer: &mut Serializer<'_>) -> Result<(), NcStatus> {
            writer.sequence(2, |writer| {
                let overrun = if self.delegated {
                    writer.write(&Twice)
                } else {
                    writer.sequence(1, two_values)
                };
                assert_eq!(overrun, Err(NC_E_INVALID_ARG));
                // The parent still has a slot, but the first failure is terminal.
                writer.write(&9u8)
            })
        }
    }

    for (name, format) in formats() {
        for delegated in [false, true] {
            assert_eq!(format.serialize_status(&Parent { delegated }), Err(NC_E_INVALID_ARG), "{name}");
        }
        let nested = [vec![7u8], vec![9u8]];
        let bytes = format.serialize(&nested).unwrap();
        assert_eq!(format.deserialize::<[Vec<u8>; 2]>(&bytes).unwrap(), nested);
    }
}

/// The last typed child can supply its value, but only the document driver can publish it.
#[test]
fn last_typed_child_cannot_finish_the_document() {
    use neocogi_com_sdk::{NC_E_INVALID_ARG, NcStatus};
    use neocogi_com_sdk::serialization::{ISerializationOutputAbi, Serializer};

    struct CommitFromChild;
    impl ComSerialize for CommitFromChild {
        fn com_serialize(&self, writer: &mut Serializer<'_>) -> Result<(), NcStatus> {
            writer.serialize(&1u32)
        }
    }

    struct Parent;
    impl ComSerialize for Parent {
        fn com_serialize(&self, writer: &mut Serializer<'_>) -> Result<(), NcStatus> {
            writer.sequence(2, |writer| {
                writer.write(&0u32)?;
                writer.write(&CommitFromChild)
            })
        }
    }

    for (name, format) in formats() {
        let mut session = format.serializer().unwrap();
        assert_eq!(Serializer::new(session.as_com_mut()).serialize(&Parent), Err(NC_E_INVALID_ARG), "{name}");
        assert!(
            session.query_ref::<ISerializationOutputAbi>().unwrap().byte_len().into_result().is_err(),
            "{name}"
        );
    }
}

/// Local typed defaults are applied only to genuinely absent fields.
#[derive(Debug, Default, PartialEq, ComSerialize, ComDeserialize)]
#[com_deserialize(default)]
struct Defaults {
    first: bool,
    count: u32,
}

/// Only decoding requires Default. Both writers must include the default-valued field.
#[test]
fn record_defaults_preserve_declared_names_and_positional_bytes() {
    #[derive(ComSerialize)]
    #[com_deserialize(default)]
    struct WriteOnly {
        first: bool,
        count: u32,
    }

    #[derive(Default, ComDeserialize)]
    #[r#com_deserialize(default)]
    struct ReadOnly {
        first: bool,
        count: u32,
    }

    for (name, format) in formats() {
        let (partial, full): (&[u8], &[u8]) = match name {
            "ncb" => (b"NCB\x01\x01\0\0\0\x01", b"NCB\x01\x02\0\0\0\x01\0\0\0\0"),
            "json" => (br#"{"first":true}"#, br#"{"count":0,"first":true}"#),
            _ => unreachable!(),
        };
        let value = format.deserialize::<Defaults>(partial).unwrap();
        assert_eq!(value, Defaults { first: true, count: 0 });
        let raw = format.deserialize::<ReadOnly>(partial).unwrap();
        assert_eq!((raw.first, raw.count), (value.first, value.count));
        assert_eq!(format.serialize(&value).unwrap(), full);
        assert_eq!(format.serialize(&WriteOnly { first: true, count: 0 }).unwrap(), full);
    }
}

/// Named formats accept authored field order independently of encoded order and
/// reject duplicate/unknown fields, malformed syntax and extra documents.
#[test]
fn named_formats_validate_syntax_and_schema() {
    for (name, format) in formats().into_iter().filter(|(name, _)| *name != "ncb") {
        let good = br#"{"count":7}"#;
        assert_eq!(format.deserialize::<Defaults>(good).unwrap(), Defaults { first: false, count: 7 });
        assert_eq!(
            format.deserialize::<Defaults>(br#"{"first":true}"#).unwrap(),
            Defaults { first: true, count: 0 }
        );
        let invalid: Vec<&[u8]> = vec![
            br#"{"count":7,"count":8}"#,
            br#"{"count":7,"extra":0}"#,
            br#"{"count":true}"#,
            b"{} {}",
            b"[",
            b"\xff",
        ];
        for bytes in invalid {
            assert!(format.deserialize::<Defaults>(bytes).is_err(), "{name}: {:?}", bytes);
        }
        assert!(format.deserialize::<u8>(b"256").is_err());
        assert!(format.deserialize::<bool>(b"2").is_err());
        assert!(format.deserialize::<f32>(b"1e100").is_err());
        assert!(format.serialize(&f64::NAN).is_err());
        assert!(format.serialize(&f64::INFINITY).is_err());
        assert!(format.deserialize::<BTreeMap<u32, u32>>(br#"{"$map":[[1,2],[1,3]]}"#).is_err());
    }
}
/// An application can handle a local callback error before the enclosing
/// value returns. Leaving a field or element unread still fails that value.
#[test]
fn local_callback_recovery_requires_complete_consumption() {
    use neocogi_com_sdk::serialization::Deserializer;
    use neocogi_com_sdk::{NC_E_CLOSED, NC_E_INVALID_ARG, NcStatus};

    #[derive(ComSerialize)]
    struct Gain {
        gain: u8,
    }

    /// The callback rejects the decoded field locally, without calling fields.error.
    #[derive(Debug)]
    struct Record;
    impl ComDeserialize for Record {
        fn com_deserialize(reader: &mut Deserializer<'_>) -> Result<Self, NcStatus> {
            let result = reader.record::<()>(2, |fields| {
                assert_eq!(fields.read_field::<u8>("gain")?, Some(7));
                Err(NC_E_CLOSED)
            });
            assert_eq!(result, Err(NC_E_CLOSED));
            Ok(Self)
        }
    }

    /// Reject the sequence before consuming any elements.
    #[derive(Debug)]
    struct Sequence;
    impl ComDeserialize for Sequence {
        fn com_deserialize(reader: &mut Deserializer<'_>) -> Result<Self, NcStatus> {
            let result = reader.sequence::<()>(|_| Err(NC_E_CLOSED));
            assert_eq!(result, Err(NC_E_CLOSED));
            Ok(Self)
        }
    }

    #[derive(ComSerialize)]
    struct ExtraField {
        gain: u8,
        extra: u8,
    }

    for (name, format) in formats() {
        let complete = format.serialize(&Gain { gain: 7 }).unwrap();
        let extra = format.serialize(&ExtraField { gain: 7, extra: 8 }).unwrap();
        format.deserialize::<Record>(&complete).unwrap();
        assert_eq!(format.deserialize::<Record>(&extra).unwrap_err().status, NC_E_INVALID_ARG, "{name}");

        let empty = format.serialize(&Vec::<u8>::new()).unwrap();
        let nonempty = format.serialize(&[7u8]).unwrap();
        format.deserialize::<Sequence>(&empty).unwrap();
        assert_eq!(format.deserialize::<Sequence>(&nonempty).unwrap_err().status, NC_E_INVALID_ARG, "{name}");
    }
}

/// A fallback cannot clear a failed codec operation or an explicit report,
/// even when the decoder returns a complete Rust value.
#[test]
fn returning_a_fallback_cannot_clear_a_session_failure() {
    use neocogi_com_sdk::serialization::Deserializer;
    use neocogi_com_sdk::{NC_E_INVALID_ARG, NcStatus};

    #[derive(Debug)]
    struct CatchCodec;
    impl ComDeserialize for CatchCodec {
        fn com_deserialize(reader: &mut Deserializer<'_>) -> Result<Self, NcStatus> {
            assert_eq!(reader.deserialize_bool(), Err(NC_E_INVALID_ARG));
            Ok(Self)
        }
    }

    #[derive(Debug)]
    struct CatchReport;
    impl ComDeserialize for CatchReport {
        fn com_deserialize(reader: &mut Deserializer<'_>) -> Result<Self, NcStatus> {
            assert_eq!(reader.deserialize_u8()?, 7);
            assert_eq!(reader.error("rejected gain"), NC_E_INVALID_ARG);
            Ok(Self)
        }
    }

    for (name, format) in formats() {
        let bytes = format.serialize(&7u8).unwrap();
        let original = format.deserialize::<bool>(&bytes).unwrap_err();
        assert_eq!(format.deserialize::<CatchCodec>(&bytes).unwrap_err(), original, "{name}");
        let reported = format.deserialize::<CatchReport>(&bytes).unwrap_err();
        assert_eq!(reported.status, NC_E_INVALID_ARG, "{name}");
        assert_eq!(reported.message, "rejected gain", "{name}");
    }
}

/// Diagnostics survive destruction of the source object through the convenience
/// API, and remain queryable directly through the read-only COM projection.
#[test]
fn failures_report_their_message_and_location() {
    use neocogi_com_sdk::serialization::{ISerializationDiagnosticsAbi, Deserializer};
    for (name, format) in formats() {
        let broken: &[u8] = match name {
            "ncb" => b"bad!",
            "json" => b"{\n \"count\": ]\n}",
            _ => unreachable!(),
        };
        let mut source = format.deserializer(broken).unwrap();
        assert!(Deserializer::new(source.as_com_mut()).deserialize::<Defaults>().is_err());
        let details = source.query_ref::<ISerializationDiagnosticsAbi>().unwrap();
        let metadata = details.metadata().into_result().unwrap();
        let status = metadata.status;
        assert!(status.is_err());
        assert!(metadata.message_len > 0);
        let mut short = neocogi_com_sdk::NcOutputBuffer::<u8>::new();
        assert!(details.copy_message(short.output(0, 0)).into_result().is_err());
        assert!(short.is_empty());
        let error = format.deserialize::<Defaults>(broken).unwrap_err();
        assert_eq!(error.status, status);
        assert!(!error.message.is_empty());
        if name == "ncb" {
            assert!(error.byte_offset.is_some());
        } else {
            assert!(error.line.is_some());
            assert!(error.column.is_some());
        }
        assert_eq!(details.metadata().into_result().unwrap(), metadata);
        assert!(source.finish().into_result().is_err());
        assert_eq!(
            source.query_ref::<ISerializationDiagnosticsAbi>().unwrap().metadata().into_result().unwrap(),
            metadata
        );
    }
}

/// Translating an error after the codec has failed must preserve the first
/// status and the matching diagnostic, even across enclosing value scopes.
#[test]
fn translated_read_error_preserves_the_codec_diagnostic() {
    use neocogi_com_sdk::serialization::Deserializer;
    use neocogi_com_sdk::{NC_E_CLOSED, NC_E_INVALID_ARG, NcStatus};

    #[derive(Debug)]
    struct Translate;
    impl ComDeserialize for Translate {
        fn com_deserialize(reader: &mut Deserializer<'_>) -> Result<Self, NcStatus> {
            assert_eq!(reader.deserialize_bool(), Err(NC_E_INVALID_ARG));
            Err(NC_E_CLOSED)
        }
    }

    for (name, format) in formats() {
        let scalar = format.serialize(&7u8).unwrap();
        let original = format.deserialize::<bool>(&scalar).unwrap_err();
        assert_eq!(format.deserialize::<Translate>(&scalar).unwrap_err(), original, "{name}");

        let bytes = format.serialize(&[7u8]).unwrap();
        let original = format.deserialize::<Vec<bool>>(&bytes).unwrap_err();
        assert_eq!(original.status, NC_E_INVALID_ARG, "{name}");
        match name {
            "ncb" => assert!(original.byte_offset.is_some()),
            "json" => assert_eq!(original.path, "$[0]"),
            _ => unreachable!(),
        }
        assert_eq!(format.deserialize::<Vec<Translate>>(&bytes).unwrap_err(), original, "{name}");
    }
}

/// Failure metadata and the two independent UTF-8 copies have separate admission.
#[test]
fn foreign_diagnostic_text_and_coordinates_are_checked_independently() {
    use neocogi_com_sdk::{ComBox, NcOutputWriter, NcStatus, NC_E_INVALID_ARG, NC_E_OUT_OF_RANGE};
    use neocogi_com_sdk::serialization::*;

    #[neocogi_com_sdk::com_object(ISerializationDiagnostics, ownership = exclusive, persist = false)]
    struct Foreign {
        info: Result<DiagnosticInfo, NcStatus>,
        message: (&'static [u8], u32),
    }
    impl ISerializationDiagnostics for Foreign {
        fn metadata(&self) -> neocogi_com_sdk::ComResult<DiagnosticInfo, NcStatus> {
            self.info.into()
        }
        fn copy_message(&self, mut output: NcOutputWriter<'_, u8>) -> neocogi_com_sdk::ComResult<u32, NcStatus> {
            output.extend_from_slice(self.message.0).map(|()| self.message.1).into()
        }
        fn copy_path(&self, mut output: NcOutputWriter<'_, u8>) -> neocogi_com_sdk::ComResult<u32, NcStatus> {
            output.extend_from_slice(b"$.a").map(|()| 3).into()
        }
    }

    #[neocogi_com_sdk::com_object(ISerializationOutput, ownership = exclusive)]
    struct WithoutDiagnostic;
    impl ISerializationOutput for WithoutDiagnostic {
        fn byte_len(&self) -> neocogi_com_sdk::ComResult<u64, NcStatus> {
            neocogi_com_sdk::ComResult::Ok(0)
        }
        fn copy_to(&self, _: NcOutputWriter<'_, u8>) -> neocogi_com_sdk::ComResult<u64, NcStatus> {
            neocogi_com_sdk::ComResult::Ok(0)
        }
    }

    let status = NC_E_INVALID_ARG;
    let fallback = Error::from(status);
    let metadata = DiagnosticInfo {
        status,
        byte_offset: 12,
        line: 0,
        column: 7,
        message_len: 2,
        path_len: 3,
    };
    for (info, message, expected_message, expected_path) in [
        (
            DiagnosticInfo { message_len: (1 << 32) + 2, ..metadata },
            (b"no".as_slice(), 2),
            fallback.message.as_str(),
            "$.a",
        ),
        (metadata, (b"no".as_slice(), 1), fallback.message.as_str(), "$.a"),
        (metadata, (b"n".as_slice(), 2), fallback.message.as_str(), "$.a"),
        (metadata, (b"\xffx".as_slice(), 2), fallback.message.as_str(), "$.a"),
        (DiagnosticInfo { path_len: u64::MAX, ..metadata }, (b"no".as_slice(), 2), "no", "$"),
    ] {
        let session = ComBox::<ISerializationDiagnosticsAbi>::new(Foreign { info: Ok(info), message });
        let error = Error::capture(status, &session);
        assert_eq!(
            (error.status, error.message.as_str(), error.path.as_str()),
            (status, expected_message, expected_path)
        );
        assert_eq!((error.byte_offset, error.line, error.column), (Some(12), None, Some(7)));
    }
    for info in [Ok(DiagnosticInfo { status: NC_E_OUT_OF_RANGE, ..metadata }), Err(NC_E_OUT_OF_RANGE)] {
        let session = ComBox::<ISerializationDiagnosticsAbi>::new(Foreign { info, message: (b"no", 2) });
        assert_eq!(Error::capture(status, &session), fallback);
    }
    assert_eq!(Error::capture(status, &ComBox::<ISerializationOutputAbi>::new(WithoutDiagnostic)), fallback);
}

/// Explicit failure reporting preserves the first status and location across
/// owning serializer and source calls, even when the later diagnostic is invalid.
#[test]
fn owning_sessions_keep_the_first_origin_status() {
    use neocogi_com_sdk::{NC_E_INVALID_ARG, NC_E_NOT_FOUND, NC_E_OUT_OF_RANGE, NC_OK, NcStatus};
    use neocogi_com_sdk::serialization::{Deserializer, Error, ISerializationDiagnosticsAbi, ISerializationOutputAbi, Serializer};

    let custom = NcStatus::from_code(-731);
    let malformed = NcCopyFromBufferOffset::new(1, b"\xff");
    for (name, format) in formats() {
        let bytes = format.serialize(&17_u8).unwrap();
        for (status, message, expected) in [
            (custom, NcCopyFromBufferOffset::new(0, b"application failure"), custom),
            (NC_OK, NcCopyFromBufferOffset::new(0, b"application failure"), NC_E_INVALID_ARG),
            (NC_E_OUT_OF_RANGE, NcCopyFromBufferOffset::new(1, b"valid text"), NC_E_INVALID_ARG),
            (NC_E_NOT_FOUND, NcCopyFromBufferOffset::new(0, b"\xff"), NC_E_INVALID_ARG),
        ] {
            let mut writer = format.serializer().unwrap();
            assert_eq!(writer.fail(status, message), neocogi_com_sdk::ComResult::Err(expected), "{name}");
            let first = Error::capture(expected, &writer);
            assert_eq!(
                writer
                    .query_ref::<ISerializationDiagnosticsAbi>()
                    .unwrap()
                    .metadata()
                    .into_result()
                    .unwrap()
                    .status,
                expected
            );
            assert_eq!(writer.fail(NC_E_NOT_FOUND, malformed), neocogi_com_sdk::ComResult::Err(expected));
            assert_eq!(writer.finish(), neocogi_com_sdk::ComResult::Err(expected));
            assert_eq!(Error::capture(expected, &writer), first);
            assert_eq!(
                writer.query_ref::<ISerializationOutputAbi>().unwrap().byte_len(),
                neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG)
            );

            let mut reader = format.deserializer(&bytes).unwrap();
            assert_eq!(reader.fail(status, message), neocogi_com_sdk::ComResult::Err(expected), "{name}");
            let first = Error::capture(expected, &reader);
            assert_eq!(
                reader
                    .query_ref::<ISerializationDiagnosticsAbi>()
                    .unwrap()
                    .metadata()
                    .into_result()
                    .unwrap()
                    .status,
                expected
            );
            assert_eq!(reader.fail(NC_E_NOT_FOUND, malformed), neocogi_com_sdk::ComResult::Err(expected));
            assert_eq!(reader.finish(), neocogi_com_sdk::ComResult::Err(expected));
            assert_eq!(Error::capture(expected, &reader), first);
            if status == custom {
                assert_eq!(first.message, "application failure");
                assert_eq!(first.path, "$");
            }
        }

        let mut writer = format.serializer().unwrap();
        Serializer::new(writer.as_com_mut()).serialize(&17_u8).unwrap();
        assert_eq!(writer.fail(custom, malformed), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
        assert_eq!(
            writer.query_ref::<ISerializationDiagnosticsAbi>().unwrap().metadata(),
            neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG)
        );
        assert_eq!(
            writer.query_ref::<ISerializationOutputAbi>().unwrap().byte_len(),
            neocogi_com_sdk::ComResult::Ok(bytes.len() as u64)
        );

        let mut reader = format.deserializer(&bytes).unwrap();
        assert_eq!(Deserializer::new(reader.as_com_mut()).deserialize::<u8>(), Ok(17));
        assert_eq!(reader.fail(custom, malformed), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
        assert_eq!(
            reader.query_ref::<ISerializationDiagnosticsAbi>().unwrap().metadata(),
            neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG)
        );

        let mut writer = format.serializer().unwrap();
        let status = writer.finish().into_result().unwrap_err();
        let first = Error::capture(status, &writer);
        assert_eq!(writer.fail(custom, malformed), neocogi_com_sdk::ComResult::Err(status));
        assert_eq!(Error::capture(status, &writer), first);

        let mut reader = format.deserializer(&bytes).unwrap();
        reader.enter_value().into_result().unwrap();
        let status = reader.deserialize_bool().into_result().unwrap_err();
        let first = Error::capture(status, &reader);
        assert_eq!(reader.fail(custom, malformed), neocogi_com_sdk::ComResult::Err(status));
        assert_eq!(Error::capture(status, &reader), first);
    }
}

/// The typed caller's resource and application errors have the same status as
/// terminal diagnostics from either built-in format.
#[test]
fn typed_failures_agree_with_both_codec_diagnostics() {
    use neocogi_com_sdk::{NC_E_OUT_OF_RANGE, NcStatus};
    use neocogi_com_sdk::serialization::{Deserializer, Error, ISerializationDiagnosticsAbi, Serializer};

    const CUSTOM: NcStatus = NcStatus::from_code(-731);
    #[derive(Debug)]
    struct Fails;
    impl ComSerialize for Fails {
        fn com_serialize(&self, _: &mut Serializer<'_>) -> Result<(), NcStatus> {
            Err(CUSTOM)
        }
    }
    impl ComDeserialize for Fails {
        fn com_deserialize(_: &mut Deserializer<'_>) -> Result<Self, NcStatus> {
            Err(CUSTOM)
        }
    }

    for (_, format) in formats() {
        let bytes = format.serialize(&[1_u8, 2]).unwrap();
        let mut reader = format.deserializer(&bytes).unwrap();
        let limits = Limits { elements: 1, ..Limits::default() };
        assert_eq!(
            Deserializer::with_limits(reader.as_com_mut(), limits).deserialize::<Vec<u8>>(),
            Err(NC_E_OUT_OF_RANGE)
        );
        assert_eq!(
            reader
                .query_ref::<ISerializationDiagnosticsAbi>()
                .unwrap()
                .metadata()
                .into_result()
                .unwrap()
                .status,
            NC_E_OUT_OF_RANGE
        );
        assert_eq!(Error::capture(NC_E_OUT_OF_RANGE, &reader).message, "collection element limit");
        // A later report through a new borrow must observe the same failure.
        assert_eq!(Deserializer::new(reader.as_com_mut()).error("later error"), NC_E_OUT_OF_RANGE);

        let bytes = format.serialize("bound").unwrap();
        let mut reader = format.deserializer(&bytes).unwrap();
        let limits = Limits { bytes: 4, ..Limits::default() };
        assert_eq!(
            Deserializer::with_limits(reader.as_com_mut(), limits).deserialize::<String>(),
            Err(NC_E_OUT_OF_RANGE)
        );
        assert_eq!(
            reader
                .query_ref::<ISerializationDiagnosticsAbi>()
                .unwrap()
                .metadata()
                .into_result()
                .unwrap()
                .status,
            NC_E_OUT_OF_RANGE
        );
        assert_eq!(Error::capture(NC_E_OUT_OF_RANGE, &reader).message, "document byte limit");

        let bytes = format.serialize(&17_u8).unwrap();
        let error = format.deserialize::<Fails>(&bytes).unwrap_err();
        assert_eq!(error.status, CUSTOM);
        assert_eq!(error.message, "invalid persistent value");
        let error = format.serialize(&Fails).unwrap_err();
        assert_eq!(error.status, CUSTOM);
        assert_eq!(error.message, "invalid persistent value");
    }
}
/// Schema failures identify the actual nested field/index without formatting or
/// allocating a path string for successful scalar operations.
#[derive(Debug, ComDeserialize)]
#[allow(dead_code)]
struct Outer {
    items: Vec<Defaults>,
}

#[test]
fn named_schema_errors_report_the_field_path_and_expected_type() {
    for (name, format) in formats().into_iter().filter(|(name, _)| *name != "ncb") {
        let bytes: &[u8] = if name == "json" {
            br#"{"items":[{"count":true}]}"#
        } else {
            b"items:\n  - count: true\n"
        };
        let error = format.deserialize::<Outer>(bytes).unwrap_err();
        assert_eq!(error.path, "$.items[0].count", "{name}: {error}");
        assert!(error.message.contains("u32"), "{name}: {error}");
        assert!(error.message.contains("boolean"), "{name}: {error}");
    }
}

/// Floating serialization is lossless, including subnormals and negative zero.
#[test]
fn finite_float_bits_round_trip() {
    for (name, format) in formats() {
        for bits in [0, 1, 0x8000000000000000, 0x0010000000000000, 0x3fd5555555555555, 0x7fefffffffffffff] {
            let value = f64::from_bits(bits);
            let bytes = format.serialize(&value).unwrap();
            assert_eq!(format.deserialize::<f64>(&bytes).unwrap().to_bits(), bits, "{name}");
        }
    }
}
