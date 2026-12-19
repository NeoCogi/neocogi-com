//! Ordinary Option specializations exercise all ownership and raw validation paths.
pub mod contract;
#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use super::contract::*;
    use neocogi_com_sdk::{com_object, ComArc, ComOption, ComResult, ComValue, DecodedInput, NcValueRef, NcStatus, NcCopyFromBufferOffset, NC_E_INVALID_TAG, NC_E_INVALID_ARG};

    /// An independently owned live capability used to check receiver retention.
    #[com_object(IToken)]
    struct Token;
    impl IToken for Token {
        /// Returns a value after the producer has released its handle.
        fn value(&self) -> u32 { 42 }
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
        fn number(&self, value: ComOption<u32>) -> ComOption<u32> { value }
        /// Acquires text only from the selected payload, with ordinary value budgets.
        fn text(&self, value: NcValueRef<'_, MaybeText>) {
            match value.to_owned().unwrap() { MaybeText::None => {}, MaybeText::Some(text) => self.text.borrow_mut().push(text) }
        }
        /// Retains the supplied object through the explicit owned payload codec.
        fn capability(&self, value: NcValueRef<'_, MaybeToken>) -> u32 {
            match value.to_owned().unwrap() {
                MaybeToken::None => 0,
                MaybeToken::Some(token) => { let result = token.value(); self.tokens.borrow_mut().push(token); result },
            }
        }
        /// Receives typed input buffer elements from a matched caller.
        fn flags(&self, values: NcCopyFromBufferOffset<'_, MaybeFlag>) -> u32 { values.len() as u32 }
        fn outcome(&self, reply: ComResult<ComOption<u32>, NcStatus>) -> ComResult<ComOption<u32>, NcStatus> {
            if reply == ComResult::Ok(ComOption::Some(99)) {
                return ComResult::Err(neocogi_com_sdk::NC_E_CLOSED);
            }
            reply
        }
        fn outcomes(&self, values: NcCopyFromBufferOffset<'_, [ComResult<ComOption<u32>, NcStatus>; 2]>) -> u32 {
            assert_eq!(values.as_slice(), &[[ComResult::Ok(ComOption::None), ComResult::Err(neocogi_com_sdk::NC_OK)]]);
            values.len() as u32
        }
        fn select(&self, mode: u32) -> Selection {
            match mode {
                0 => Selection::Absent,
                1 => Selection::Selected(ComArc::new(Token)),
                _ => Selection::Details { count: mode, valid: true },
            }
        }
        fn select_again(&self, mode: u32) -> Selection {
            <Self as IValues>::select(self, mode)
        }
        fn outcome_owner(&self, selected: bool) -> ComResult<ComArc<ITokenAbi>, bool> {
            if selected { ComResult::Ok(ComArc::new(Token)) } else { ComResult::Err(true) }
        }
    }

    /// Keeps a direct borrow live only during synchronous delivery.
    #[com_object(IDerivedVisit, persist = false)]
    struct Visitor(ComArc<ITokenAbi>);
    impl IDerivedVisit for Visitor {}
    impl IVisit for Visitor {
        fn visit<R>(
            &self,
            available: bool,
            callback: impl for<'a> FnOnce(ComResult<neocogi_com_sdk::ComRef<'a, ITokenAbi>, NcStatus>) -> R,
        ) -> R {
            callback(if available { ComResult::Ok(self.0.as_com_ref()) } else { ComResult::Err(neocogi_com_sdk::NC_OK) })
        }
    }

    #[test]
    fn inherited_scoped_result_only_calls_the_user_for_a_borrow() {
        let owner = ComArc::<IDerivedVisitAbi>::new(Visitor(ComArc::new(Token)));
        assert_eq!(IVisitAbi::with_visit(owner.as_com_ref(), true, |token| token.value()), ComResult::Ok(42));
        assert_eq!(
            IVisitAbi::with_visit(owner.as_com_ref(), false, |_| -> u32 { panic!("no borrow") }),
            ComResult::Err(neocogi_com_sdk::NC_OK)
        );
    }

    /// Both absence and presence survive copied results, owned snapshots, and typed COM storage.
    #[test]
    fn ordinary_option_calls_preserve_values_and_receiver_ownership() {
        let tokens = std::rc::Rc::default();
        let text = std::rc::Rc::default();
        let interface = ::neocogi_com_sdk::ComArc::<IValuesAbi>::new(Values { tokens: std::rc::Rc::clone(&tokens), text: std::rc::Rc::clone(&text) });
        for input in [ComOption::None, ComOption::Some(7)] {
            let returned: ComOption<u32> = interface.number(input);
            assert_eq!(returned, input);
        }
        let supplied_text = MaybeText::Some("retained".into());
        interface.text(NcValueRef::new(&supplied_text).unwrap());
        drop(supplied_text);
        let token = MaybeToken::Some(::neocogi_com_sdk::ComArc::new(Token));
        assert_eq!(interface.capability(NcValueRef::new(&token).unwrap()), 42);
        drop(token);
        assert_eq!(interface.capability(NcValueRef::new(&MaybeToken::None).unwrap()), 0);
        let flags = [MaybeFlag::None, MaybeFlag::Some(true)];
        assert_eq!(interface.flags(NcCopyFromBufferOffset::new(0, &flags)), 2);
        assert_eq!(tokens.borrow()[0].value(), 42);
        assert_eq!(*text.borrow(), ["retained"]);
    }

    /// The generated interface uses core COM enums in fields, calls, and arrays.
    #[test]
    fn explicit_result_preserves_the_application_tag_and_payload() {
        use neocogi_com_sdk::{NC_E_CLOSED, NC_OK};
        let values = OptionalValues {
            count: ComOption::Some(7), text: ComOption::None, capability: ComOption::None, flag: ComOption::Some(true),
            reply: ComResult::Err(NC_OK), selected: Selection::Absent,
        };
        let interface = ComArc::<IValuesAbi>::new(Values { tokens: Default::default(), text: Default::default() });
        assert_eq!(interface.outcome(values.reply), ComResult::Err(NC_OK));
        assert_eq!(interface.outcome(ComResult::Ok(values.count)), ComResult::Ok(ComOption::Some(7)));
        assert_eq!(interface.outcome(ComResult::Ok(ComOption::Some(99))), ComResult::Err(NC_E_CLOSED));
        let reply: ComResult<ComOption<u32>, NcStatus> = interface.outcome(Ok(ComOption::Some(7)).into());
        assert_eq!(Result::from(reply), Ok(ComOption::Some(7)));
        let replies = [[Ok(ComOption::None).into(), Err(NC_OK).into()]];
        assert_eq!(interface.outcomes(NcCopyFromBufferOffset::new(0, &replies)), 1);
        let idl = IValuesAbi::IDL_INTERFACE;
        let result = idl.values.iter().find(|value| matches!(
            value.inline_schema,
            Some(neocogi_com_sdk::idl_metadata::ValueType::Result(_, failure))
            if matches!(failure, neocogi_com_sdk::idl_metadata::ValueType::Scalar(neocogi_com_sdk::idl_metadata::ScalarType::Status))
        )).unwrap();
        let neocogi_com_sdk::idl_metadata::TypeShape::Enum(variants) = result.shape else { panic!("enum declaration expected") };
        assert_eq!((variants[0].name, variants[0].tag), ("Ok", 0));
        assert_eq!((variants[1].name, variants[1].tag), ("Err", 1));
        use neocogi_com_sdk::idl_metadata::{MethodType, NamedValue, ValueType};
        let expected = ValueType::Named(NamedValue::for_inspection(result.id, result.abi_signature));
        let by_name = |name: &str| idl.methods.iter().find(|method| method.name == name).unwrap();
        let outcome = by_name("outcome");
        assert!(outcome.fallible);
        assert_eq!(outcome.returns, by_name("number").returns);
        assert_eq!(outcome.parameters[0].ty, MethodType::Value(expected));
        let MethodType::InputBuffer(ValueType::Array(element, 2)) = by_name("outcomes").parameters[0].ty else {
            panic!("expected a buffer of fixed-size result arrays");
        };
        assert_eq!(*element, expected);
    }

    /// Authored and standard enums share case-driven ownership transfer.
    #[test]
    fn tagged_enum_results_transfer_the_active_owner_only() {
        let interface = ComArc::<IValuesAbi>::new(Values { tokens: Default::default(), text: Default::default() });
        assert!(matches!(interface.select(0), Selection::Absent));
        assert!(matches!(interface.select_again(7), Selection::Details { count: 7, valid: true }));
        let Selection::Selected(owned) = interface.select(1) else { panic!("owning case expected") };
        assert!(matches!(interface.outcome_owner(false), ComResult::Err(true)));
        let result = Result::from(interface.outcome_owner(true)).unwrap();
        drop(interface);
        assert_eq!(owned.value(), 42);
        assert_eq!(result.value(), 42);
    }

    /// By-value thunks and explicit raw imports check tags and active payloads.
    #[test]
    fn invalid_optional_values_are_rejected_by_checked_imports() {
        let tokens = std::rc::Rc::default();
        let text = std::rc::Rc::default();
        let interface = ::neocogi_com_sdk::ComArc::<IValuesAbi>::new(Values { tokens: std::rc::Rc::clone(&tokens), text: std::rc::Rc::clone(&text) });
        let mut raw = MaybeCount::None.encode_value(&mut Default::default()).unwrap().0;
        raw.tag = 9;
        let view = interface.as_raw();
        let mut out = core::mem::MaybeUninit::uninit();
        // SAFETY: initialized raw tag storage and live object/table are valid;
        // the inactive None payload need not be inspected for this invalid tag.
        assert_eq!(unsafe { neocogi_com_sdk::decode_inline::<MaybeCount>(&raw) }, Err(NC_E_INVALID_TAG));
        let (mut raw, _storage) = MaybeFlag::None.encode_value(&mut Default::default()).unwrap();
        raw.tag = 9;
        // SAFETY: one initialized raw enum element is readable for the import.
        assert!(matches!(unsafe { DecodedInput::<MaybeFlag>::from_raw(&raw, 1) }, Err(NC_E_INVALID_TAG)));
        let (mut raw, _storage) = MaybeFlag::Some(true).encode_value(&mut Default::default()).unwrap();
        raw.payload.some = 2;
        // SAFETY: Some's raw payload is an initialized u8 that the importer checks.
        assert!(matches!(unsafe { DecodedInput::<MaybeFlag>::from_raw(&raw, 1) }, Err(NC_E_INVALID_ARG)));
        // A unit variant has no active payload at all. The union may therefore
        // remain uninitialized; only the integer tag is initialized and read.
        let mut absent = core::mem::MaybeUninit::<<MaybeCount as ComValue>::AbiRepr>::uninit();
        unsafe {
            core::ptr::addr_of_mut!((*absent.as_mut_ptr()).tag).write(0);
            // SAFETY: the tag is valid i64 storage and an uninspected union has
            // no field-validity invariant. The None decoder must not read it.
            let absent = absent.assume_init();
            ((*view.vtable).number)(view.object, absent, out.as_mut_ptr());
            assert_eq!(neocogi_com_sdk::decode_inline::<MaybeCount>(out.assume_init_ref()), Ok(ComOption::None));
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
