//! Ordinary Option specializations exercise all ownership and raw validation paths.
pub mod contract;
#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use super::contract::*;
    use neocogi_com_sdk::{com_object, ComArc, ComOption, ComResult, ComValue, NcValueRef, NcStatus, NcCopyFromBufferOffset, NC_E_INVALID_TAG, NC_E_INVALID_ARG};

    /// An independently owned live capability used to check receiver retention.
    #[com_object(IToken)]
    struct Token;
    impl IToken for Token {
        /// Returns a value after the producer has released its handle.
        fn value(&self) -> Result<u32, NcStatus> { Ok(42) }
    }
    /// Shared receiver methods retain owned fields under their own mutation rules.
    #[com_object(IValues)]
    struct Values {
        /// Independently retained optional capabilities, surviving the producer call.
        #[com_persist(skip)]
        tokens: std::rc::Rc<RefCell<Vec<ComArc<ITokenAbi>>>>,
        /// Complete text snapshots decoded from ordinary active variants.
        #[com_persist(skip)]
        text: std::rc::Rc<RefCell<Vec<String>>>,
    }
    impl IValues for Values {
        /// Copied results use the same checked enum wire as copied arguments.
        fn number(&self, value: ComOption<u32>) -> Result<ComOption<u32>, NcStatus> { Ok(value) }
        /// Acquires text only from the selected payload, with ordinary value budgets.
        fn text(&self, value: NcValueRef<'_, MaybeText>) -> Result<(), NcStatus> {
            match value.to_owned()? { MaybeText::None => {}, MaybeText::Some(text) => self.text.borrow_mut().push(text) }
            Ok(())
        }
        /// Retains the supplied object through the explicit owned payload codec.
        fn capability(&self, value: NcValueRef<'_, MaybeToken>) -> Result<u32, NcStatus> {
            match value.to_owned()? {
                MaybeToken::None => Ok(0),
                MaybeToken::Some(token) => { let result = token.value()?; self.tokens.borrow_mut().push(token); Ok(result) },
            }
        }
        /// Input buffer elements have already passed the copied enum decoder.
        fn flags(&self, values: NcCopyFromBufferOffset<'_, MaybeFlag>) -> Result<u32, NcStatus> { Ok(values.len() as u32) }
        fn outcome(&self, reply: ComResult<ComOption<u32>, NcStatus>) -> Result<ComResult<ComOption<u32>, NcStatus>, NcStatus> {
            if reply == ComResult::Ok(ComOption::Some(99)) {
                return Err(neocogi_com_sdk::NC_E_CLOSED);
            }
            Ok(reply)
        }
        fn outcomes(&self, values: NcCopyFromBufferOffset<'_, [ComResult<ComOption<u32>, NcStatus>; 2]>) -> Result<u32, NcStatus> {
            assert_eq!(values.as_slice(), &[[ComResult::Ok(ComOption::None), ComResult::Err(neocogi_com_sdk::NC_OK)]]);
            Ok(values.len() as u32)
        }
        fn select(&self, mode: u32) -> Result<Selection, NcStatus> {
            Ok(match mode {
                0 => Selection::Absent,
                1 => Selection::Selected(ComArc::new(Token)),
                _ => Selection::Details { count: mode, valid: true },
            })
        }
        fn select_again(&self, mode: u32) -> Result<Selection, NcStatus> {
            <Self as IValues>::select(self, mode)
        }
        fn outcome_owner(&self, selected: bool) -> Result<ComResult<ComArc<ITokenAbi>, bool>, NcStatus> {
            Ok(if selected { ComResult::Ok(ComArc::new(Token)) } else { ComResult::Err(true) })
        }
    }

    /// Both absence and presence survive copied results, owned snapshots, and typed COM storage.
    #[test]
    fn ordinary_option_calls_preserve_values_and_receiver_ownership() {
        let tokens = std::rc::Rc::default();
        let text = std::rc::Rc::default();
        let interface = ::neocogi_com_sdk::ComArc::<IValuesAbi>::new(Values { tokens: std::rc::Rc::clone(&tokens), text: std::rc::Rc::clone(&text) });
        for input in [ComOption::None, ComOption::Some(7)] {
            let returned: ComOption<u32> = interface.number(input).unwrap();
            assert_eq!(returned, input);
        }
        let supplied_text = MaybeText::Some("retained".into());
        interface.text(NcValueRef::new(&supplied_text).unwrap()).unwrap();
        drop(supplied_text);
        let token = MaybeToken::Some(::neocogi_com_sdk::ComArc::new(Token));
        assert_eq!(interface.capability(NcValueRef::new(&token).unwrap()).unwrap(), 42);
        drop(token);
        assert_eq!(interface.capability(NcValueRef::new(&MaybeToken::None).unwrap()).unwrap(), 0);
        let flags = [MaybeFlag::None, MaybeFlag::Some(true)];
        assert_eq!(interface.flags(NcCopyFromBufferOffset::new(0, &flags)).unwrap(), 2);
        assert_eq!(tokens.borrow()[0].value().unwrap(), 42);
        assert_eq!(*text.borrow(), ["retained"]);
    }

    /// The generated interface uses core COM enums in fields, calls, and arrays.
    #[test]
    fn rust_result_round_trips_independently_of_outer_call_status() {
        use neocogi_com_sdk::{NC_E_CLOSED, NC_OK};
        let values = OptionalValues {
            count: ComOption::Some(7), text: ComOption::None, capability: ComOption::None, flag: ComOption::Some(true),
            reply: ComResult::Err(NC_OK), selected: Selection::Absent,
        };
        let interface = ComArc::<IValuesAbi>::new(Values { tokens: Default::default(), text: Default::default() });
        assert_eq!(interface.outcome(values.reply), Ok(ComResult::Err(NC_OK)));
        assert_eq!(interface.outcome(ComResult::Ok(values.count)), Ok(ComResult::Ok(ComOption::Some(7))));
        assert_eq!(interface.outcome(ComResult::Ok(ComOption::Some(99))), Err(NC_E_CLOSED));
        let reply: ComResult<ComOption<u32>, NcStatus> = interface.outcome(Ok(ComOption::Some(7)).into()).unwrap();
        assert_eq!(Result::from(reply), Ok(ComOption::Some(7)));
        let replies = [[Ok(ComOption::None).into(), Err(NC_OK).into()]];
        assert_eq!(interface.outcomes(NcCopyFromBufferOffset::new(0, &replies)), Ok(1));
        let idl = IValuesAbi::IDL_INTERFACE;
        let result = idl.values.iter().find(|value| matches!(
            value.inline_schema,
            Some(neocogi_com_sdk::idl_metadata::ValueType::Result(_, failure))
            if matches!(failure, neocogi_com_sdk::idl_metadata::ValueType::Scalar(neocogi_com_sdk::idl_metadata::ScalarType::Status))
        )).unwrap();
        let neocogi_com_sdk::idl_metadata::TypeShape::Enum(variants) = result.shape else { panic!("enum declaration expected") };
        assert_eq!((variants[0].name, variants[0].tag), ("Ok", 0));
        assert_eq!((variants[1].name, variants[1].tag), ("Err", 1));
        use neocogi_com_sdk::{NcAbiDigest, NcAbiType, NcAbiTypeDescriptor};
        let expected = NcAbiType::Aggregate(NcAbiDigest::from_static(result.abi_signature));
        let native = IValuesAbi::METHOD_DESCRIPTORS;
        let by_name = |name| native.iter().find(|method| {
            // SAFETY: generated descriptor names have static backing.
            (unsafe { method.name.as_str().unwrap() }) == name
        }).unwrap();
        let outcome = by_name("outcome");
        assert_eq!(outcome.returns.ty, NcAbiTypeDescriptor::from_abi_type(expected));
        // SAFETY: each generated method below has exactly one static parameter.
        assert_eq!(unsafe { &*outcome.params }.ty, NcAbiTypeDescriptor::from_abi_type(expected));
        let digest = neocogi_com_sdk::__nc_abi_array_signature(expected, 2);
        // SAFETY: The generated parameter and its ABI signature have static backing.
        let array = unsafe { &*by_name("outcomes").params }.ty;
        assert_eq!(array.tag, neocogi_com_sdk::NC_ABI_TYPE_AGGREGATE);
        assert_eq!(unsafe { array.aggregate_signature.as_digest().unwrap() }, &digest);
    }

    /// Authored and standard enums share case-driven ownership transfer.
    #[test]
    fn tagged_enum_results_transfer_the_active_owner_only() {
        let interface = ComArc::<IValuesAbi>::new(Values { tokens: Default::default(), text: Default::default() });
        assert!(matches!(interface.select(0), Ok(Selection::Absent)));
        assert!(matches!(interface.select_again(7), Ok(Selection::Details { count: 7, valid: true })));
        let Selection::Selected(owned) = interface.select(1).unwrap() else { panic!("owning case expected") };
        assert!(matches!(interface.outcome_owner(false), Ok(ComResult::Err(true))));
        let result = Result::from(interface.outcome_owner(true).unwrap()).unwrap();
        drop(interface);
        assert_eq!(owned.value(), Ok(42));
        assert_eq!(result.value(), Ok(42));
    }

    /// No nullable-pointer shortcut or unchecked active enum payload survives lowering.
    #[test]
    fn invalid_optional_tags_are_rejected_by_generated_thunks() {
        let tokens = std::rc::Rc::default();
        let text = std::rc::Rc::default();
        let interface = ::neocogi_com_sdk::ComArc::<IValuesAbi>::new(Values { tokens: std::rc::Rc::clone(&tokens), text: std::rc::Rc::clone(&text) });
        let mut raw = MaybeCount::None.encode_value(&mut Default::default()).unwrap().0;
        raw.tag = 9;
        let view = interface.as_raw();
        let mut out = core::mem::MaybeUninit::uninit();
        // SAFETY: initialized raw tag storage and live object/table are valid;
        // the inactive None payload need not be inspected for this invalid tag.
        assert_eq!(unsafe { ((*view.vtable).number)(view.object, raw, out.as_mut_ptr()) }, NC_E_INVALID_TAG);
        let (mut raw, _storage) = MaybeFlag::None.encode_value(&mut Default::default()).unwrap();
        raw.tag = 9;
        let mut count = 0;
        // SAFETY: one initialized raw enum element is readable for this call.
        assert_eq!(unsafe { ((*view.vtable).flags)(view.object, 0, 1, &raw, &mut count) }, NC_E_INVALID_TAG);
        let (mut raw, _storage) = MaybeFlag::Some(true).encode_value(&mut Default::default()).unwrap();
        // A valid Some tag must still validate its recursively lowered boolean.
        raw.payload.some = 2;
        assert_eq!(unsafe { ((*view.vtable).flags)(view.object, 0, 1, &raw, &mut count) }, NC_E_INVALID_ARG);
        // A unit variant has no active payload at all. The union may therefore
        // remain uninitialized; only the integer tag is initialized and read.
        let mut absent = core::mem::MaybeUninit::<<MaybeCount as ComValue>::AbiRepr>::uninit();
        unsafe {
            core::ptr::addr_of_mut!((*absent.as_mut_ptr()).tag).write(0);
            // SAFETY: the tag is valid i64 storage and an uninspected union has
            // no field-validity invariant. The None decoder must not read it.
            let absent = absent.assume_init();
            assert_eq!(((*view.vtable).number)(view.object, absent, out.as_mut_ptr()), neocogi_com_sdk::NC_OK);
        }
    }

    /// COM authoring metadata reaches the ordinary enum and its payload references.
    #[test]
    fn inspection_exposes_option_as_an_enum_definition() {
        use neocogi_com_sdk::idl_metadata::{TypeShape, ValueType};
        let description = IValuesAbi::IDL_INTERFACE;
        let options = description.values.iter().filter(|value| value.qualified_name.starts_with("neocogi.lang.ComOptionInstance")).collect::<Vec<_>>();
        assert_eq!(options.len(), 4);
        for definition in options {
            let TypeShape::Enum(variants) = definition.shape else { panic!("ordinary enum metadata expected") };
            assert_eq!(variants[0].name, "None");
            assert!(variants[0].fields.is_empty());
            assert_eq!(variants[1].name, "Some");
            assert!(matches!(variants[1].fields[0].ty, ValueType::Scalar(_) | ValueType::Text | ValueType::Object(_)));
        }
    }
}
