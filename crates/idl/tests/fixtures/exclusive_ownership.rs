#[cfg(test)]
mod exclusive_tests {
    use super::*;
    use neocogi_com_sdk::{com_object, ComBox, ComMut, ComOption, ComRef, NcStatus};

    #[com_object(IValue, ownership = exclusive)]
    /// Concrete payload whose owner travels through generated method signatures.
    struct Value(u32);
    impl IValue for Value {
        /// Read succeeds only while the exclusive owner still exists.
        fn value(&self) -> Result<u32, NcStatus> {
            Ok(self.0)
        }
        fn set(&mut self, value: u32) -> Result<(), NcStatus> {
            self.0 = value;
            Ok(())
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
        fn create(&self) -> Result<ComBox<IValueAbi>, NcStatus> {
            let raw = ComBox::<IValueAbi>::new(Value(42)).into_raw();
            // SAFETY: copied metadata has the exact generated identity/thunks for
            // this concrete Value. Transfer the sole owner, without retaining it.
            Ok(unsafe { ComBox::from_raw(neocogi_com_sdk::ComRaw { object: raw.object, vtable: &COPIED_VALUE_TABLE }) })
        }
    }
    #[com_object(IContainer, ownership = exclusive)]
    /// Sole child ownership lives in one ordinary field.
    struct Container {
        child: Option<ComBox<IValueAbi>>,
    }
    impl IContainer for Container {
        /// Replaces ownership without exposing a detached previous child.
        fn insert(&mut self, child: ComBox<IValueAbi>) -> Result<(), NcStatus> {
            self.child = Some(child);
            Ok(())
        }
        fn child(&self) -> Result<ComOption<ComRef<'_, IValueAbi>>, NcStatus> {
            Ok(self.child.as_ref().map(ComBox::as_com_ref).into())
        }
        fn child_mut(&mut self) -> Result<ComOption<ComMut<'_, IValueAbi>>, NcStatus> {
            Ok(self.child.as_mut().map(ComBox::as_com_mut).into())
        }
        fn edit(&self, child: ComOption<ComMut<'_, IValueAbi>>) -> Result<(), NcStatus> {
            if let ComOption::Some(mut child) = child {
                child.set(57)?;
            }
            Ok(())
        }
        /// Ordinary destruction replaces fallible domain closure.
        fn remove(&mut self) -> Result<(), NcStatus> {
            self.child = None;
            Ok(())
        }
    }
    /// No Rust-only shortcut participates in factory creation, insertion, or lookup.
    #[test]
    fn factory_container_and_inspection_agree_on_ownership() {
        let factory = ::neocogi_com_sdk::ComArc::<FactoryAbi>::new(Creator);
        let mut parent = ::neocogi_com_sdk::ComBox::<IContainerAbi>::new(Container { child: None });
        let copied_calls = COPIED_CALLS.load(std::sync::atomic::Ordering::SeqCst);
        let child = factory.create().unwrap();
        assert_eq!(child.as_raw().vtable, &COPIED_VALUE_TABLE as *const _);
        let selected = child.as_raw();
        let canonical = ComBox::<IValueAbi>::new(Value(0));
        assert_ne!(selected.vtable, canonical.as_raw().vtable);
        let projection = child.query_ref::<IValueAbi>().unwrap();
        assert_eq!(projection.as_raw(), selected);
        assert_eq!(projection.value(), Ok(42));
        assert_eq!(COPIED_CALLS.load(std::sync::atomic::Ordering::SeqCst), copied_calls + 1);
        parent.insert(child).unwrap();
        let borrow = Option::<ComRef<'_, IValueAbi>>::from(parent.child().unwrap()).unwrap();
        assert_eq!(borrow.as_raw(), selected);
        assert_eq!(borrow.value(), Ok(42));
        let mut borrow = Option::<ComMut<'_, IValueAbi>>::from(parent.child_mut().unwrap()).unwrap();
        assert_eq!(borrow.as_raw(), selected);
        borrow.set(62).unwrap();
        assert_eq!(Option::<ComRef<'_, IValueAbi>>::from(parent.child().unwrap()).unwrap().value(), Ok(62));
        let mut other = factory.create().unwrap();
        parent.edit(ComOption::None).unwrap();
        parent.edit(ComOption::Some(other.as_com_mut())).unwrap();
        assert_eq!(other.value(), Ok(57));
        parent.remove().unwrap();
        assert!(matches!(parent.child(), Ok(ComOption::None)));
        for (descriptor, expected) in [
            (&FactoryAbi::METHOD_DESCRIPTORS[0], "com_box_out"),
            (&IContainerAbi::METHOD_DESCRIPTORS[0], "com_box_in"),
            (&IContainerAbi::METHOD_DESCRIPTORS[1], "tagged_borrow_out"),
            (&IContainerAbi::METHOD_DESCRIPTORS[2], "tagged_borrow_out"),
            (&IContainerAbi::METHOD_DESCRIPTORS[3], "tagged_borrow_in"),
        ] {
            // SAFETY: generated static descriptors have readable nested metadata.
            let printed = unsafe { neocogi_com_sdk::format_method_signature(descriptor) }.unwrap();
            assert!(printed.contains(expected), "{printed}");
        }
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
        assert_eq!(part.value(), Ok(7));
        let Some(Part::Owned(boxed)) = parts.pop() else { panic!("owned variant") };
        assert_eq!(boxed.value(), Ok(11));
        let TypeShape::Struct(fields) = Layout::IDL_TYPE.shape else { panic!("layout metadata") };
        assert_eq!(fields[0].ty, ValueType::BoxedObject(IValueAbi::IDL_INTERFACE.identity));
    }
}
