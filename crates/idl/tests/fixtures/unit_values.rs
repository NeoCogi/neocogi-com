// Real generated-code fixture, included by the active compiler's downstream test.
#[cfg(test)]
mod unit_tests {
    use super::*;
    use std::cell::Cell;
    use neocogi_com_sdk::*;
    use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};

    /// Concrete state counts dispatch after validation and returned owner cleanup.
    #[com_object(IUnits)]
    struct Units {
        #[com_persist(skip)]
        accepted: std::rc::Rc<Cell<usize>>,
        #[com_persist(skip)]
        drops: Arc<AtomicUsize>,
    }
    /// A real returned owner must be released if another output is malformed.
    #[com_object]
    struct Item {
        #[com_persist(skip)]
        drops: Arc<AtomicUsize>,
    }
    impl Drop for Item { fn drop(&mut self) { self.drops.fetch_add(1,Ordering::SeqCst); } }
    impl IUnits for Units {
        fn status(&self) { }
        fn completion(&self,value:Completion)->Completion { self.accepted.set(self.accepted.get() + 1); value }
        fn optional(&self,value:Maybe)->Maybe { value }
        fn mixed(&self,value:Mixed)->Mixed { self.accepted.set(self.accepted.get() + 1); value }
        fn arrays(&self,value:Arrays)->Arrays { value }
        fn direct(&self,value:[();2])->[();2] { value }
        fn buffers(&self,input:NcCopyFromBufferOffset<'_,()>,mut output:NcOutputWriter<'_,()>) -> ComResult<(), NcStatus> {
            self.accepted.set(self.accepted.get() + 1); output.extend_from_slice(input.as_slice()).into()
        }
        fn finish(&self,mut output:NcOutputWriter<'_,Completion>)->ComResult<ComArc<IUnknown>, NcStatus> {
            ComResult::from_fn(|| {
                output.push(Completion::Done(()))?;
                Ok(::neocogi_com_sdk::ComArc::<::neocogi_com_sdk::IUnknown>::new(Item { drops:self.drops.clone() }))
            })
        }
    }

    /// Forwards a successful real implementation call, then overstates the
    /// written count. The returned owner observes cleanup in its destructor.
    unsafe extern "C" fn malformed_finish(this:*mut core::ffi::c_void,offset:u64,count:u64,
        output:*mut <Completion as ComValue>::AbiRepr,written:*mut u64,out:*mut NcMethodResult<NcRawSharedOwner<IUnknown>>)->NcStatus {
        // SAFETY: this table is paired only with Units; all storage is the
        // generated wrapper's real prepared output and return slots.
        let status=unsafe { (IUnitsVtblFor::<Units>::VTABLE.finish)(this,offset,count,output,written,out) };
        if status==NC_OK {
            // SAFETY: Successful finish initialized one Done wire.
            unsafe { *written=count+1; }
        }
        status
    }
    /// Only the reported count differs from the exact generated contract.
    static MALFORMED:IUnitsVTable=IUnitsVTable { finish:malformed_finish,..IUnitsVtblFor::<Units>::VTABLE };

    /// Both the generated codec and the actual implementation gate participate.
    #[test]
    fn unit_calls_and_malformed_storage() {
        const { assert!(!<()>::BORROW_ABI_REPR); assert!(!<[();2]>::BORROW_ABI_REPR); assert!(!Mixed::BORROW_ABI_REPR); }
        let drops=Arc::new(AtomicUsize::new(0));
        let calls = std::rc::Rc::new(Cell::new(0));
        let owner = ::neocogi_com_sdk::ComArc::<IUnitsAbi>::new(Units { accepted: calls.clone(),drops:drops.clone() });
        owner.status();
        assert_eq!(owner.completion(Completion::Done(())),Completion::Done(()));
        assert_eq!(owner.optional(Maybe::Some(())),Maybe::Some(()));
        assert_eq!(owner.optional(Maybe::None),Maybe::None);
        let mixed=Mixed { before:3,unit:(),enabled:true,after:7 };
        assert_eq!(owner.mixed(mixed),mixed);
        let arrays=Arrays { nested:[[();2];2] };
        assert_eq!(owner.arrays(arrays),arrays);
        assert_eq!(owner.direct([();2]),[();2]);
        let input=[();3];
        let encoded=EncodedInput::new(NcCopyFromBufferOffset::new(0,&input)).unwrap();
        assert_ne!(encoded.as_ptr().cast::<()>(), input.as_ptr());
        let mut output=NcOutputBuffer::new();
        assert_eq!(owner.buffers(NcCopyFromBufferOffset::new(0,&input),output.output(0,3)), ComResult::Ok(()));
        assert_eq!(output.as_slice(),input);
        let accepted=calls.get();
        let raw=owner.as_raw();
        let mut result=core::mem::MaybeUninit::uninit();
        let mut bad=encode_inline(&Completion::Done(())).unwrap();
        bad.payload.case_0.field_0=1;
        // SAFETY: initialized, live raw storage; no inactive member is read.
        unsafe {
            assert_eq!(((*raw.vtable).completion)(raw.object,bad,result.as_mut_ptr()),NC_E_INVALID_ARG);
            bad.tag=99;
            assert_eq!(((*raw.vtable).completion)(raw.object,bad,result.as_mut_ptr()),NC_E_INVALID_TAG);
        }
        for invalid_unit in [false,true] {
            let mut bad=encode_inline(&mixed).unwrap();
            if invalid_unit { bad.unit=2; } else { bad.enabled=2; }
            let mut result=core::mem::MaybeUninit::uninit();
            // SAFETY: only legal u8 storage contains a semantically bad leaf.
            assert_eq!(unsafe { ((*raw.vtable).mixed)(raw.object,bad,result.as_mut_ptr()) },NC_E_INVALID_ARG);
        }
        assert_eq!(calls.get(),accepted);
        let invalid=[0u8,4,0];
        // SAFETY: all three raw unit elements are readable u8 storage.
        assert!(matches!(unsafe { DecodedInput::<()>::from_raw(invalid.as_ptr(),3) },Err(NC_E_INVALID_ARG)));
        let (_,guard)=mixed.encode_value(&mut ValueBudget::new(0,5,2)).unwrap();
        let _=guard;
        assert!(matches!(mixed.encode_value(&mut ValueBudget::new(0,4,2)),Err(NC_E_OUT_OF_RANGE)));
        assert!(matches!([();2].encode_value(&mut ValueBudget::new(0,2,2)),Err(NC_E_OUT_OF_RANGE)));
        assert_eq!(core::mem::size_of::<<() as ComValue>::AbiRepr>(),1);
        assert_eq!(core::mem::size_of::<()>(),0);
        let table=&IUnitsVtblFor::<Units>::VTABLE;
        let _:unsafe extern "C" fn(*mut core::ffi::c_void)->NcStatus=table.status;
        let _:unsafe extern "C" fn(*mut core::ffi::c_void,<Completion as ComValue>::AbiRepr,*mut <Completion as ComValue>::AbiRepr)->NcStatus=table.completion;
        assert!(matches!(Completion::ABI_TYPE,NcAbiType::Aggregate(_)));
        assert_eq!(Mixed::IDL_TYPE.shape, neocogi_com_sdk::idl_metadata::TypeShape::Struct(&[
            neocogi_com_sdk::idl_metadata::FieldMetadata { name:"before",ty:neocogi_com_sdk::idl_metadata::ValueType::Scalar(neocogi_com_sdk::idl_metadata::ScalarType::U32) },
            neocogi_com_sdk::idl_metadata::FieldMetadata { name:"unit",ty:neocogi_com_sdk::idl_metadata::ValueType::Unit },
            neocogi_com_sdk::idl_metadata::FieldMetadata { name:"enabled",ty:neocogi_com_sdk::idl_metadata::ValueType::Scalar(neocogi_com_sdk::idl_metadata::ScalarType::Bool) },
            neocogi_com_sdk::idl_metadata::FieldMetadata { name:"after",ty:neocogi_com_sdk::idl_metadata::ValueType::Scalar(neocogi_com_sdk::idl_metadata::ScalarType::U32) },
        ]));
        // Only the raw import receives a malformed active unit byte.
        let mut raw_buffer=NcOutputBuffer::<Completion>::new();
        let mut prepared=raw_buffer.output(0,1).prepare().unwrap();
        let mut proposal=encode_inline(&Completion::Done(())).unwrap();
        proposal.payload.case_0.field_0=7;
        // SAFETY: all active fields are initialized and may be checked as raw values.
        unsafe {
            prepared.as_mut_ptr().write(proposal);
            *prepared.written_ptr()=1;
            assert_eq!(prepared.convert_output().err(),Some(NC_E_INVALID_ARG));
        }
        assert!(raw_buffer.is_empty());
        let mut transfer=owner.into_raw();
        transfer.view.vtable=&MALFORMED;
        // SAFETY: exact same object/identity/thunks, with an excessive count
        // reported after successful dispatch. The call consumes the owner token.
        let malformed=unsafe { ComArc::<IUnitsAbi>::from_raw(transfer) };
        let mut destination=NcOutputBuffer::new();
        let returned=malformed.finish(destination.output(0,1));
        assert_eq!(returned.into_result().err(),Some(NC_E_OUT_OF_RANGE));
        assert!(destination.is_empty());
        assert_eq!(drops.load(Ordering::SeqCst),1);
    }

    /// Stored zero-length arrays retain their local type and positional NCB encoding.
    #[test]
    fn stored_empty_array_round_trips_ncb_v1() {
        use neocogi_com_serialization::ncb;

        let value = StoredEmpty { empty: [] };
        let mut bytes = [0; 16];
        let len = ncb::to_slice(&value, &mut bytes).unwrap();
        let document = &bytes[..len];
        assert_eq!(document, b"NCB\x01\x01\0\0\0\0\0\0\0");
        assert_eq!(ncb::from_slice::<StoredEmpty>(document).unwrap(), value);
    }

    /// Exercises every scalar through generated metadata and the value codec.
    #[test]
    fn built_in_scalars_have_typed_metadata_and_round_trip() {
        use neocogi_com_sdk::idl_metadata::{ScalarType, TypeShape, ValueType};
        use neocogi_com_serialization::ncb;

        let TypeShape::Struct(fields) = Scalars::IDL_TYPE.shape else { panic!("struct metadata") };
        let scalars = [
            ScalarType::Bool,
            ScalarType::I8, ScalarType::I16, ScalarType::I32, ScalarType::I64,
            ScalarType::U8, ScalarType::U16, ScalarType::U32, ScalarType::U64,
            ScalarType::F32, ScalarType::F64, ScalarType::Guid, ScalarType::Status,
        ];
        assert!(fields.iter().map(|field| field.ty).eq(scalars.map(ValueType::Scalar)));
        let TypeShape::Struct(observer) = NamedObserver::IDL_TYPE.shape else { panic!("struct metadata") };
        assert!(matches!(observer[0].ty, ValueType::WeakObject(identity) if identity.iid == IUnknown::INTERFACE_ID.iid));
        assert_eq!(IDL_NAMES.value_name(IUnknown::INTERFACE_ID.iid), Some("proof.units.NamedObserver"));
        let (identity, name) = IDL_NAMES.interface(IUnknown::INTERFACE_ID.iid).unwrap();
        assert_eq!(name, "IUnknown");
        assert_eq!(NcAbiDigest::from_static(identity.abi_signature), <IUnknown as ComInterface>::INTERFACE_ID.abi_signature);
        let TypeShape::Struct(owners) = IntrinsicOwners::IDL_TYPE.shape else { panic!("struct metadata") };
        for (field, id, name) in [
            (&owners[0], INcBytesAbi::INTERFACE_ID, QUALIFIED_NAME_INC_BYTES),
            (&owners[1], INcStringAbi::INTERFACE_ID, QUALIFIED_NAME_INC_STRING),
        ] {
            let (identity, actual_name) = IDL_NAMES.interface(id.iid).unwrap();
            assert_eq!(field.ty, ValueType::Object(identity));
            assert_eq!(actual_name, name);
            assert_eq!(NcAbiDigest::from_static(identity.abi_signature), id.abi_signature);
        }
        let metadata = IUnitsAbi::IDL_INTERFACE;
        let method = |name| metadata.methods.iter().find(|method| method.name == name).unwrap();
        use neocogi_com_sdk::idl_metadata::MethodType;
        assert_eq!(method("buffers").parameters[0].ty, MethodType::InputBuffer(ValueType::Unit));
        assert!(matches!(method("finish").returns, MethodType::Value(ValueType::Object(identity)) if identity.iid == IUnknown::INTERFACE_ID.iid));
        let value = Scalars {
            boolean: true,
            i8_value: -2, i16_value: -4, i32_value: -8, i64_value: -16,
            u8_value: 2, u16_value: 4, u32_value: 8, u64_value: 16,
            f32_value: 0.5, f64_value: 0.25,
            guid: NcGuid::from_fields(1, 2, 3, [4; 8]),
            status: NC_E_INVALID_ARG,
        };
        let mut bytes = [0; 128];
        let len = ncb::to_slice(&value, &mut bytes).unwrap();
        assert_eq!(ncb::from_slice::<Scalars>(&bytes[..len]).unwrap(), value);
    }
}
