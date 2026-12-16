#[cfg(test)]
mod exclusive_tests {
    use super::*;
    use neocogi_com_sdk::{com_object, ComBox, ComMut, ComOption, ComRef, NcStatus};

    #[com_object(IValue, ownership = exclusive)]
    /// Concrete payload whose owner travels through generated method signatures.
    struct Value(u32);
    impl IValue for Value {
        /// Read succeeds only while the exclusive owner still exists.
        fn value(&self) -> u32 {
            self.0
        }
        fn set(&mut self, value: u32) {
            self.0 = value;
        }
    }
    /// Private forwarding observation prevents aliasing identical promoted tables.
    static COPIED_CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    /// Forwards the same generated checked method with observable copied dispatch.
    unsafe extern "C" fn copied_value_call(object: *mut core::ffi::c_void, output: *mut u32) -> NcStatus {
        COPIED_CALLS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        // SAFETY: only the matching Value allocation and valid raw output reach this table.
        unsafe { (IValueVtblFor::<Value>::VTABLE.value)(object, output) }
    }
    /// Factory results deliberately use a distinct valid table to test typed transfers.
    static COPIED_VALUE_TABLE: IValueVTable = IValueVTable {
        value: copied_value_call,
        ..IValueVtblFor::<Value>::VTABLE
    };
    #[com_object(Factory)]
    /// Shared service creates exclusive widget-like values.
    struct Creator;
    impl Factory for Creator {
        /// Selects the result projection by consuming the freshly allocated owner.
        fn create(&self) -> ComBox<IValueAbi> {
            let raw = ComBox::<IValueAbi>::new(Value(42)).into_raw();
            // SAFETY: copied metadata has the exact generated identity/thunks for
            // this concrete Value. Transfer the sole owner, without retaining it.
            unsafe { ComBox::from_raw(neocogi_com_sdk::ComRaw { object: raw.object, vtable: &COPIED_VALUE_TABLE }) }
        }
    }
    #[com_object(IContainer, ownership = exclusive)]
    /// Sole child ownership lives in one ordinary field.
    struct Container {
        child: Option<ComBox<IValueAbi>>,
    }
    impl IContainer for Container {
        /// Replaces ownership without exposing a detached previous child.
        fn insert(&mut self, child: ComBox<IValueAbi>) {
            self.child = Some(child);
        }
        fn child(&self) -> ComOption<ComRef<'_, IValueAbi>> {
            self.child.as_ref().map(ComBox::as_com_ref).into()
        }
        fn child_mut(&mut self) -> ComOption<ComMut<'_, IValueAbi>> {
            self.child.as_mut().map(ComBox::as_com_mut).into()
        }
        fn edit(&self, child: ComOption<ComMut<'_, IValueAbi>>) {
            if let ComOption::Some(mut child) = child {
                child.set(57);
            }
        }
        /// Ordinary destruction replaces fallible domain closure.
        fn remove(&mut self) {
            self.child = None;
        }
    }
    /// No Rust-only shortcut participates in factory creation, insertion, or lookup.
    #[test]
    fn factory_container_and_inspection_agree_on_ownership() {
        let factory = ::neocogi_com_sdk::ComArc::<FactoryAbi>::new(Creator);
        let mut parent = ::neocogi_com_sdk::ComBox::<IContainerAbi>::new(Container { child: None });
        let copied_calls = COPIED_CALLS.load(std::sync::atomic::Ordering::SeqCst);
        let child = factory.create();
        assert_eq!(child.as_raw().vtable, &COPIED_VALUE_TABLE as *const _);
        let selected = child.as_raw();
        let canonical = ComBox::<IValueAbi>::new(Value(0));
        assert_ne!(selected.vtable, canonical.as_raw().vtable);
        let projection = child.query_ref::<IValueAbi>().unwrap();
        assert_eq!(projection.as_raw(), selected);
        assert_eq!(projection.value(), 42);
        assert_eq!(COPIED_CALLS.load(std::sync::atomic::Ordering::SeqCst), copied_calls + 1);
        parent.insert(child);
        let borrow = Option::<ComRef<'_, IValueAbi>>::from(parent.child()).unwrap();
        assert_eq!(borrow.as_raw(), selected);
        assert_eq!(borrow.value(), 42);
        let mut borrow = Option::<ComMut<'_, IValueAbi>>::from(parent.child_mut()).unwrap();
        assert_eq!(borrow.as_raw(), selected);
        borrow.set(62);
        assert_eq!(Option::<ComRef<'_, IValueAbi>>::from(parent.child()).unwrap().value(), 62);
        let mut other = factory.create();
        parent.edit(ComOption::None);
        parent.edit(ComOption::Some(other.as_com_mut()));
        assert_eq!(other.value(), 57);
        parent.remove();
        assert!(matches!(parent.child(), ComOption::None));
        use neocogi_com_sdk::idl_metadata::MethodType;
        let owner = MethodType::ExclusiveObject(IValueAbi::IDL_INTERFACE.identity.iid);
        assert_eq!(FactoryAbi::IDL_INTERFACE.methods[0].returns, owner);
        let methods = IContainerAbi::IDL_INTERFACE.methods;
        assert_eq!(methods[0].parameters[0].ty, owner);
        assert!(matches!(methods[1].returns, MethodType::TaggedBorrowResult(_)));
        assert!(matches!(methods[2].returns, MethodType::TaggedBorrowResult(_)));
        assert!(matches!(methods[3].parameters[0].ty, MethodType::TaggedBorrow(_)));
    }

    /// The generated owned aggregate contains each box directly and keeps its
    /// nominal metadata without acquiring a repeatable wire representation.
    #[test]
    fn boxed_fields_move_through_generated_values() {
        use neocogi_com_sdk::idl_metadata::{TypeShape, ValueType};
        let bundle = Bundle {
            layouts: [Layout { part: ComBox::<IValueAbi>::new(Value(7)) }],
            parts: vec![Part::Owned(ComBox::<IValueAbi>::new(Value(11)))],
        };
        let Bundle { mut parts, layouts: [Layout { part }] } = bundle;
        assert_eq!(part.value(), 7);
        let Some(Part::Owned(boxed)) = parts.pop() else { panic!("owned variant") };
        assert_eq!(boxed.value(), 11);
        let TypeShape::Struct(fields) = Layout::IDL_TYPE.shape else { panic!("layout metadata") };
        assert_eq!(fields[0].ty, ValueType::BoxedObject(IValueAbi::IDL_INTERFACE.identity));
    }
}
