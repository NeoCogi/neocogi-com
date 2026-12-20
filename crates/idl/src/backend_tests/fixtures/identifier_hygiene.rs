//! Executable proof: accepted names remain data through codecs and ABI calls.
#![deny(private_interfaces)]
mod arguments;
mod shadow;
mod values;

// Integration children name public representations through their actual value owner.
pub use values::{Choice, Owned, Record};

#[cfg(test)]
mod keyword_dispatch {
    //! Weak keywords remain unchanged through generated value codecs and calls.
    use super::values::*;
    use neocogi_com_sdk::*;

    /// Bool fields force checked conversion on both sides of the COM call.
    #[com_object(IKeywordNames)]
    struct Keywords;

    impl IKeywordNames for Keywords {
        fn raw(&self, macro_rules: KeywordRecord, union: KeywordChoice) -> KeywordRecord {
            assert!(macro_rules.union);
            assert_eq!((macro_rules.generation, macro_rules.gen_value), (11, 101));
            let KeywordChoice::Named { safe, raw } = union;
            assert!(safe);
            assert_eq!(raw, 1009);
            KeywordRecord { union: safe, generation: macro_rules.generation + raw, gen_value: macro_rules.gen_value + 1 }
        }
    }

    /// Distinct sentinels prove fields, enum payload, method and parameter survived.
    #[test]
    fn weak_and_near_keyword_members_execute() {
        let implementation = ::neocogi_com_sdk::ComArc::<IKeywordNamesAbi>::new(Keywords);
        let result = implementation.raw(
            KeywordRecord { union: true, generation: 11, gen_value: 101 },
            KeywordChoice::Named { safe: true, raw: 1009 },
        );
        assert!(result.union);
        assert_eq!((result.generation, result.gen_value), (1020, 102));
    }
}

#[cfg(test)]
mod capability_dispatch {
    //! Ordinary handle syntax must enter each legal generated implementation method.
    use super::values::*;
    use neocogi_com_sdk::*;
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    /// Shared implementation with externally observable ABI-entry instrumentation.
    #[com_object(ICapability)]
    struct Capability {
        #[com_persist(skip)]
        calls: Arc<AtomicUsize>,
    }
    /// Exclusive implementation uses the same legal callable contract.
    #[com_object(ICapability, ownership = exclusive)]
    struct ExclusiveCapability {
        #[com_persist(skip)]
        calls: Arc<AtomicUsize>,
    }

    /// Equal semantic checks apply to both ownership policies without adapters.
    macro_rules! implement {
        ($implementation:ty) => {
            impl ICapability for $implementation {
                fn weak_capability(&self) -> neocogi_com_sdk::ComResult<ComWeak<ICapabilityAbi>, NcStatus> {
                    self.calls.fetch_add(1, Ordering::Relaxed);
                    neocogi_com_sdk::ComResult::Err(NC_E_CLOSED)
                }
                fn clone_value(&self) -> u32 {
                    self.calls.fetch_add(1, Ordering::Relaxed);
                    42
                }
                fn raw_value(&self) -> u32 {
                    self.calls.fetch_add(1, Ordering::Relaxed);
                    64
                }
                fn helper_names(&self, clone: u32, downgrade: u32, query: u32) -> u32 {
                    self.calls.fetch_add(1, Ordering::Relaxed);
                    clone + downgrade + query
                }
            }
        };
    }
    implement!(Capability);
    implement!(ExclusiveCapability);

    /// The exact weak-return type retains implementation failure; raw/clone-like names
    /// return distinct sentinels. Private helper-name arguments remain legal.
    #[test]
    fn legal_names_dispatch_through_owned_borrowed_and_exclusive_handles() {
        macro_rules! check {
            ($receiver:expr) => {{
                let receiver = $receiver;
                assert_eq!(receiver.weak_capability().into_result().unwrap_err(), NC_E_CLOSED);
                assert_eq!(receiver.clone_value(), 42);
                assert_eq!(receiver.raw_value(), 64);
                assert_eq!(receiver.helper_names(1, 20, 300), 321);
            }};
        }
        let calls = Arc::new(AtomicUsize::new(0));
        let shared = ::neocogi_com_sdk::ComArc::<ICapabilityAbi>::new(Capability { calls: calls.clone() });
        check!(&shared);
        check!(shared.as_com_ref());
        let exclusive = ::neocogi_com_sdk::ComBox::<ICapabilityAbi>::new(ExclusiveCapability { calls: calls.clone() });
        check!(&exclusive);
        check!(exclusive.as_com_ref());
        assert_eq!(calls.load(Ordering::Relaxed), 16);
    }
}

#[cfg(test)]
mod tests {
    use super::values::*;
    use neocogi_com_sdk::*;

    #[com_object(IValues)]
    /// Echoes copied values and inspects an owned value received through COM.
    struct Echo;
    impl IValues for Echo {
        fn record(&self, value: Record) -> Record {
            value
        }
        fn choice(&self, value: Choice) -> Choice {
            value
        }
        fn owned(&self, value: NcValueRef<'_, Owned>) -> u32 {
            let value = value.to_owned().unwrap();
            assert_eq!(value.budget, "budget is application data");
            assert_eq!(value.storage[0].raw_0, 73);
            value.raw_0 as u32
        }
    }

    /// Distinct sentinels expose capture even when the replacement has the same type.
    fn record() -> Record {
        Record {
            first: true,
            raw_0: 73,
            budget: 101,
            storage: 102,
            wire: 103,
            result: 104,
        }
    }

    /// Compare fields explicitly without requiring optional generated derives.
    fn check(value: Record) {
        assert!(value.first);
        assert_eq!((value.raw_0, value.budget, value.storage, value.wire, value.result), (73, 101, 102, 103, 104));
    }

    #[test]
    fn copied_fields_and_enum_alternatives_round_trip() {
        let echo = ::neocogi_com_sdk::ComArc::<IValuesAbi>::new(Echo);
        check(echo.record(record()));
        for source in [Choice::Named { first: true, raw_0: 73, budget: 109 }, Choice::Tuple(record()), Choice::Empty] {
            match echo.choice(source) {
                Choice::Named { first, raw_0, budget } => {
                    assert!(first);
                    assert_eq!((raw_0, budget), (73, 109));
                }
                Choice::Tuple(value) => check(value),
                Choice::Empty => {}
            }
        }
        // SAFETY: the default budgets admit this fixed, allocation-free record.
        // Raw data came from the matching encoder and stays initialized and live.
        let (wire, _) = unsafe { record().encode_prechecked() }.unwrap();
        check(unsafe { Record::decode_prechecked(&wire) }.unwrap());
        let (wire, _) = record().encode_value(&mut ValueBudget::default()).unwrap();
        check(unsafe { Record::decode_value(&wire, &mut ValueBudget::default()) }.unwrap());
    }

    #[test]
    fn owned_fields_keep_data_and_shared_budget() {
        let value = Owned {
            first: true,
            raw_0: 73,
            budget: "budget is application data".into(),
            storage: vec![record()],
        };
        let echo = ::neocogi_com_sdk::ComArc::<IValuesAbi>::new(Echo);
        assert_eq!(echo.owned(NcValueRef::new(&value).unwrap()), 73);
        let decoded = NcValueRef::new(&value).unwrap().to_owned().unwrap();
        assert!(decoded.first);
        assert_eq!(decoded.raw_0, 73);
        assert_eq!(decoded.budget, value.budget);
        check(decoded.storage[0]);
        assert!(matches!(value.encode_value(&mut ValueBudget::new(0, 100, 64)), Err(NC_E_OUT_OF_RANGE)));
        for value in [
            OwnedChoice::Named {
                first: true,
                raw_0: 73,
                budget: "owned enum".into(),
            },
            OwnedChoice::Empty,
        ] {
            match NcValueRef::new(&value).unwrap().to_owned().unwrap() {
                OwnedChoice::Named { first, raw_0, budget } => {
                    assert!(first);
                    assert_eq!(raw_0, 73);
                    assert_eq!(budget, "owned enum");
                }
                OwnedChoice::Empty => {}
            }
        }
    }

    #[derive(neocogi_com_sdk::ComSerialize, neocogi_com_sdk::ComDeserialize)]
    /// Handwritten Rust permits names outside IDL's snake-case spelling policy.
    struct PrivateSpelling {
        /// Forces conversion of restricted bits.
        first: bool,
        /// Must not capture the first private input binding.
        __nc_field_0: u8,
        /// Must not capture the first private output binding.
        __nc_wire_field_0: u8,
        /// Must not capture the first private storage binding.
        __nc_storage_field_0: u8,
    }

    #[test]
    fn private_spelling_does_not_reserve_source_fields() {
        let source = PrivateSpelling {
            first: true,
            __nc_field_0: 71,
            __nc_wire_field_0: 72,
            __nc_storage_field_0: 73,
        };
        let bytes = neocogi_com_serialization::ncb::to_vec(&source).unwrap();
        let value: PrivateSpelling = neocogi_com_serialization::ncb::from_slice(&bytes).unwrap();
        assert!(value.first);
        assert_eq!((value.__nc_field_0, value.__nc_wire_field_0, value.__nc_storage_field_0), (71, 72, 73));
    }

    #[com_object(super::shadow::IShadow)]
    /// A local Option remains an application type in the implementation signature.
    struct Shadow;
    impl super::shadow::IShadow for Shadow {
        fn echo(&self, value: u32, other: super::shadow::Option) -> u32 {
            assert!(other.enabled);
            value
        }
        fn flags(&self, value: super::shadow::Flags) -> neocogi_com_sdk::ComResult<u8, NcStatus> {
            neocogi_com_sdk::ComResult::Ok(value.raw())
        }
        fn typed(&self, input: super::shadow::T, other: super::shadow::M) -> super::shadow::T {
            assert_eq!(other.value, 91);
            input
        }
    }

    #[test]
    fn authored_option_is_not_a_generated_support_type() {
        let value = super::shadow::Envelope {
            value: super::shadow::Option { enabled: true },
        };
        assert!(NcValueRef::new(&value).unwrap().to_owned().unwrap().value.enabled);
        let shadow = ::neocogi_com_sdk::ComArc::<super::shadow::IShadowAbi>::new(Shadow);
        assert_eq!(shadow.echo(73, value.value), 73);
        let flags = super::shadow::Flags::ENABLED | super::shadow::Flags::VISIBLE;
        assert_eq!(flags, super::shadow::Flags::KNOWN_BITS);
        assert_eq!(shadow.flags(flags).into_result().unwrap(), 3);
        assert_eq!(shadow.flags(super::shadow::Flags::from_raw(4)), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_TAG));
        assert_eq!(shadow.typed(super::shadow::T { value: 73 }, super::shadow::M { value: 91 }).value, 73);
        assert_eq!(NcValueRef::new(&flags).unwrap().to_owned().unwrap(), flags);
        assert_eq!(super::shadow::State::Ready.canonical_name(), Some("ready"));
        assert_eq!(super::shadow::State::from_raw(255).canonical_name(), None);
    }
    #[com_object(IArguments)]
    /// Exercises output completion after the generated status/result locals exist.
    struct Arguments;
    impl IArguments for Arguments {
        fn buffers(
            &self,
            mut status: NcOutputWriter<'_, Record>,
            mut result: NcOutputWriter<'_, Record>,
            this: NcCopyFromBufferOffset<'_, Record>,
            object: u32,
        ) -> ComResult<u32, NcStatus> {
            check(this.as_slice()[0]);
            assert_eq!((status.offset(), result.offset(), this.offset()), (3, 5, 7));
            ComResult::from_fn(|| {
                status.push(this.as_slice()[0])?;
                result.push(this.as_slice()[0])?;
                Ok(object)
            })
        }
        fn scalars(&self, this: u32, object: u32, result: u32, status: u32) -> u32 {
            this + 10 * object + 100 * result + 1000 * status
        }
    }

    #[test]
    fn positional_arguments_keep_outputs_and_metadata() {
        let object = ::neocogi_com_sdk::ComArc::<IArgumentsAbi>::new(Arguments);
        assert_eq!(object.scalars(1, 2, 3, 4), 4321);
        let mut status = neocogi_com_sdk::NcOutputBuffer::new();
        let mut result = neocogi_com_sdk::NcOutputBuffer::new();
        assert_eq!(
            object
                .buffers(status.output(3, 1), result.output(5, 1), NcCopyFromBufferOffset::new(7, &[record()]), 89),
            ComResult::Ok(89)
        );
        check(status[0]);
        check(result[0]);
        use neocogi_com_sdk::idl_metadata::{MethodType, ScalarType, ValueType};
        let scalars = IArgumentsAbi::IDL_INTERFACE.methods[1];
        assert_eq!(scalars.name, "scalars");
        let word = MethodType::Value(ValueType::Scalar(ScalarType::U32));
        assert_eq!(scalars.returns, word);
        assert_eq!(scalars.parameters.len(), 4);
        for (parameter, name) in scalars.parameters.iter().zip(["this", "object", "result", "status"]) {
            assert_eq!((parameter.name, parameter.ty), (name, word));
        }
    }
}

#[cfg(test)]
mod private_arguments {
    use neocogi_com_sdk::*;

    use super::arguments::*;
    #[com_object(interfaces(IToken), ownership = exclusive)]
    /// Single owner returned on rejection and destroyed on successful consumption.
    struct Token;
    impl IToken for Token {
        fn value(&self) -> u32 {
            73
        }
    }
    #[com_object(IParameters)]
    /// Stateless implementation so capture cannot be hidden by application bookkeeping.
    struct Parameters;
    impl IParameters for Parameters {
        fn buffers(
            &self,
            data: NcCopyFromBufferOffset<'_, bool>,
            __nc_data_values: u32,
            __nc_data_offset: u32,
            __nc_data_len: u32,
            __nc_data_ptr: u32,
            __nc_arg_0: u32,
            __nc_arg_0_values: u32,
            __nc_arg_0_offset: u32,
            __nc_arg_0_len: u32,
            __nc_arg_0_ptr: u32,
        ) -> u32 {
            assert_eq!(data.offset(), 9);
            assert_eq!(data.as_slice(), &[true, false]);
            assert_eq!((__nc_data_values, __nc_data_offset, __nc_data_len, __nc_data_ptr), (1, 2, 3, 4));
            assert_eq!(
                (__nc_arg_0, __nc_arg_0_values, __nc_arg_0_offset, __nc_arg_0_len, __nc_arg_0_ptr),
                (5, 6, 7, 8, 9)
            );
            73
        }
        fn owner(&self, status: neocogi_com_sdk::ComBox<ITokenAbi>, result: bool) -> neocogi_com_sdk::ComResult<u32, NcStatus> {
            match result {
                true => neocogi_com_sdk::ComResult::Ok(status.value()),
                false => neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG),
            }
        }
    }
    #[test]
    fn buffer_helpers_and_owning_rejection_are_independent_of_parameter_names() {
        let implementation = ::neocogi_com_sdk::ComArc::<IParametersAbi>::new(Parameters);
        assert_eq!(
            implementation.buffers(NcCopyFromBufferOffset::new(9, &[true, false]), 1, 2, 3, 4, 5, 6, 7, 8, 9), 73
        );
        let token = || ::neocogi_com_sdk::ComBox::<ITokenAbi>::new(Token);
        assert_eq!(implementation.owner(token(), false), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
        assert_eq!(implementation.owner(token(), true).into_result().unwrap(), 73);
    }
}

/// User item names must not capture generated core support types or variants.
#[cfg(test)]
#[allow(dead_code)]
mod support_shadow {
    pub type Result = u32;
    pub type Option = bool;
    pub struct Some;
    pub struct None;
    pub struct Ok;
    pub struct Err;
    pub struct InterfaceIdentity;

    include!("support.rs");

    /// Normal and printed metadata must resolve support through the facade.
    #[test]
    fn local_metadata_keeps_its_identity_type_out_of_application_scope() {
        let identity: ::neocogi_com_sdk::idl_metadata::InterfaceIdentity = IShadowAbi::IDL_INTERFACE.identity;
        assert_eq!(identity.iid, <IShadowAbi as ::neocogi_com_sdk::ComInterface>::INTERFACE_ID.iid);
        assert_eq!(IShadowAbi::IDL_INTERFACE.chain, &[identity]);
    }
}

/// The IDL u32 contract keeps the same physical ABI beside a Rust u32 alias.
#[cfg(test)]
#[allow(dead_code, non_camel_case_types)]
mod semantic_primitive_shadow {
    type u32 = ::core::primitive::u64;
    include!("support.rs");

    #[neocogi_com_sdk::com_object(IShadow)]
    struct Echo;
    impl IShadow for Echo {
        fn echo(&self, value: ::core::primitive::u32, other: ::core::primitive::bool)
            -> ::core::primitive::u32 {
            assert!(other);
            value + 17
        }
    }

    /// Independent primitive expectations accompany an actual generated ABI call.
    #[test]
    fn idl_u32_keeps_identity_and_physical_abi() {
        use neocogi_com_sdk::{ComInterface, idl_metadata::{MethodType, ScalarType, ValueType}};
        assert_eq!(IShadowAbi::INTERFACE_ID, super::support_shadow::IShadowAbi::INTERFACE_ID);
        assert_eq!(ABI_FINGERPRINT, super::support_shadow::ABI_FINGERPRINT);
        assert_eq!(IShadowAbi::IDL_INTERFACE.methods[0].returns, MethodType::Value(ValueType::Scalar(ScalarType::U32)));
        let echo = ::neocogi_com_sdk::ComArc::<IShadowAbi>::new(Echo);
        let result: ::core::primitive::u32 = echo.echo(0xf000_0049, true);
        assert_eq!(result, 0xf000_005a);
    }
}

/// The same fresh IDL output executes under ordinary and hostile type lookup.
#[cfg(test)]
#[allow(dead_code)]
mod primitive_shadow {
    macro_rules! body {
        () => {
            use ::core::primitive as p;
            use ::neocogi_com_sdk::*;
            include!("support.rs");

            /// All implementation types are independent expectations of the IDL contract.
            #[com_object(IPrimitives)]
            struct Echo;
            macro_rules! echo {
                ($method:ident, $ty:ty) => {
                    fn $method(&self, value: $ty) -> $ty { value }
                };
            }
            impl IPrimitives for Echo {
                echo!(boolean, p::bool);
                echo!(signed_byte, p::i8);
                echo!(signed_short, p::i16);
                echo!(signed_word, p::i32);
                echo!(signed_wide, p::i64);
                echo!(unsigned_byte, p::u8);
                echo!(unsigned_short, p::u16);
                echo!(unsigned_word, p::u32);
                echo!(unsigned_wide, p::u64);
                echo!(float_word, p::f32);
                echo!(float_wide, p::f64);
                echo!(identifier, NcGuid);
                echo!(status, NcStatus);
                fn buffers(&self, text: NcCopyFromBufferOffset<'_, p::u8>, input: NcCopyFromBufferOffset<'_, p::bool>,
                    mut output: NcOutputWriter<'_, p::bool>) -> neocogi_com_sdk::ComResult<p::u32, NcStatus> {
                    assert_eq!(text.offset(), 7);
                    assert_eq!(text.as_slice(), b"COM");
                    assert_eq!(input.offset(), 11);
                    assert_eq!(output.offset(), 0);
                    output.extend_from_slice(input.as_slice()).map(|()| 0xf000_0049).into()
                }
                fn record(&self, value: PrimitiveRecord) -> PrimitiveRecord { value }
                fn choice(&self, value: PrimitiveChoice) -> PrimitiveChoice { value }
            }

            /// Metadata, widths and real dispatch all select compiler-owned types.
            pub(super) fn exercise() {
                let _: [p::u8; 32] = ABI_FINGERPRINT;
                let _: &p::str = MODULE_NAME;
                let empty = encode_inline(&PrimitiveChoice::Empty).unwrap();
                // SAFETY: encoding Empty initialized its active third alternative.
                // Access public wire fields through ComValue, without a private type name.
                let empty = unsafe { empty.payload.case_2 };
                let byte: p::u8 = empty.empty;
                assert_eq!(byte, 0);
                assert_eq!(::core::mem::size_of_val(&empty), 1);
                use neocogi_com_sdk::idl_metadata::{MethodType, ScalarType as S, ValueType};
                let methods = IPrimitivesAbi::IDL_INTERFACE.methods;
                assert_eq!(methods.len(), 16);
                let scalars = [S::Bool, S::I8, S::I16, S::I32, S::I64, S::U8, S::U16, S::U32, S::U64, S::F32, S::F64, S::Guid, S::Status];
                for (method, scalar) in methods.iter().zip(scalars) {
                    let [parameter] = method.parameters else { panic!("one scalar") };
                    let expected = MethodType::Value(ValueType::Scalar(scalar));
                    assert_eq!((parameter.ty, method.returns), (expected, expected));
                }
                let [text, input, output] = methods[scalars.len()].parameters else { panic!("expected three buffers") };
                assert_eq!(text.ty, MethodType::BorrowedText);
                assert_eq!(input.ty, MethodType::InputBuffer(ValueType::Scalar(S::Bool)));
                assert_eq!(output.ty, MethodType::OutputBuffer(ValueType::Scalar(S::Bool)));
                let echo = ::neocogi_com_sdk::ComArc::<IPrimitivesAbi>::new(Echo);
                assert!(echo.boolean(true));
                assert_eq!(echo.signed_byte(-101), -101);
                assert_eq!(echo.signed_short(-30001), -30001);
                assert_eq!(echo.signed_word(-2_000_000_001), -2_000_000_001);
                assert_eq!(echo.signed_wide(-9_000_000_000_000_001), -9_000_000_000_000_001);
                assert_eq!(echo.unsigned_byte(201), 201);
                assert_eq!(echo.unsigned_short(60001), 60001);
                assert_eq!(echo.unsigned_word(0xf000_0049), 0xf000_0049);
                assert_eq!(echo.unsigned_wide(0xf000_0000_0000_0049), 0xf000_0000_0000_0049);
                assert_eq!(echo.float_word(1.25), 1.25);
                assert_eq!(echo.float_wide(-9.5), -9.5);
                assert_eq!(echo.float_word(p::f32::from_bits(0x7fc0_1234)).to_bits(), 0x7fc0_1234);
                assert_eq!(echo.float_wide(-0.0).to_bits(), (-0.0_f64).to_bits());
                let guid = NcGuid::from_fields(0x12345678, 0x9abc, 0xdef0, [8, 7, 6, 5, 4, 3, 2, 1]);
                assert_eq!(echo.identifier(guid), guid);
                for status in [NC_E_INVALID_ARG, NC_OK, NcStatus::from_code(1)] {
                    assert_eq!(echo.status(status), status);
                }
                let input = [true, false, true];
                let mut output = NcOutputBuffer::new();
                assert_eq!(echo.buffers(NcCopyFromBufferOffset::new(7, b"COM"),
                    NcCopyFromBufferOffset::new(11, &input), output.output(0, 3)), neocogi_com_sdk::ComResult::Ok(0xf000_0049));
                assert_eq!(output.as_slice(), input);
                let record = echo.record(PrimitiveRecord { enabled: true, value: 0xf000_0049 });
                assert!(record.enabled);
                assert_eq!(record.value, 0xf000_0049);
                let choices = [PrimitiveChoice::Named { value: 73 },
                    PrimitiveChoice::Tuple(PrimitiveRecord { enabled: true, value: 91 }), PrimitiveChoice::Empty];
                for (index, choice) in choices.into_iter().enumerate() {
                    let wire = encode_inline(&choice).unwrap();
                    let tag: p::u32 = wire.tag;
                    assert_eq!(tag, index as p::u32);
                    match echo.choice(choice) {
                        PrimitiveChoice::Named { value } => assert_eq!(value, 73),
                        PrimitiveChoice::Tuple(value) => { assert!(value.enabled); assert_eq!(value.value, 91); }
                        PrimitiveChoice::Empty => assert_eq!(index, 2),
                    }
                }
                macro_rules! representation {
                    ($ty:ident, $member:ident, $repr:ty, $value:expr) => {
                        let raw: $repr = $ty::$member.raw();
                        let wire: $repr = encode_inline(&$ty::$member).unwrap();
                        assert_eq!(raw, $value);
                        assert_eq!(wire, $value);
                    };
                }
                representation!(UnsignedByte, High, p::u8, 255);
                representation!(UnsignedShort, High, p::u16, 65535);
                representation!(UnsignedWord, High, p::u32, 4294967295);
                representation!(SignedByte, Low, p::i8, -128);
                representation!(SignedShort, Low, p::i16, -32768);
                representation!(SignedWord, Low, p::i32, -2147483648);
                let count: p::usize = Dense::COUNT;
                let names: &[&p::str] = &Dense::NAMES;
                assert_eq!(count, 2);
                assert_eq!(Dense::ALL, [Dense::First, Dense::Second]);
                assert_eq!(names, ["first", "second"]);
                assert_eq!(Dense::Second.canonical_name(), Some("second"));
                assert_eq!(Dense::from_raw(2).canonical_name(), None);
                assert!(Dense::from_raw(2).is_unknown());
                assert_eq!(encode_inline(&Dense::from_raw(2)), Err(NC_E_INVALID_TAG));
                let flags = Bits::LOW | Bits::HIGH;
                assert!(flags.contains(Bits::LOW));
                assert!(flags.intersects(Bits::HIGH));
                assert!(!flags.is_empty());
                assert_eq!(encode_inline(&flags), Ok(32769));
                assert!(!Bits::from_raw(2).is_valid());
            }
        };
    }
    mod ordinary { body!(); }
    #[allow(dead_code, non_camel_case_types)]
    mod hostile {
        type bool = ::core::primitive::u8;
        type i8 = ::core::primitive::u8;
        type i16 = ::core::primitive::u16;
        type i32 = ::core::primitive::u32;
        type i64 = ::core::primitive::u64;
        type u8 = ::core::primitive::u16;
        type u16 = ::core::primitive::u32;
        type u32 = ::core::primitive::u64;
        type u64 = ::core::primitive::u32;
        type f32 = ::core::primitive::u32;
        type f64 = ::core::primitive::u64;
        type usize = ::core::primitive::u8;
        type str = ::core::primitive::u8;
        body!();
    }

    /// Both environments execute independently through their own compatible tables.
    #[test]
    fn primitives_and_helpers_keep_owned_types() {
        use neocogi_com_sdk::ComInterface;
        assert_eq!(ordinary::IPrimitivesAbi::INTERFACE_ID, hostile::IPrimitivesAbi::INTERFACE_ID);
        assert_eq!(ordinary::ABI_FINGERPRINT, hostile::ABI_FINGERPRINT);
        ordinary::exercise();
        hostile::exercise();
    }
}
