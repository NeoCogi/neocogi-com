//! Linked-binary proof that using COM does not implicitly retain inspection schemas.
use neocogi_com_sdk::{com_object, ComInterface, NcStatus};
use std::hint::black_box;

#[allow(dead_code, unused_imports)]
mod bindings {
    include!(concat!(env!("OUT_DIR"), "/contracts.rs"));
}
use bindings::*;
use bindings::{
    MetadataRetentionSentinelBase as IBase, MetadataRetentionSentinelBaseAbi as IBaseAbi, MetadataRetentionSentinelLeft as ILeft,
    MetadataRetentionSentinelRight as IRight, MetadataRetentionSentinelTop as ITop, MetadataRetentionSentinelTopAbi as ITopAbi,
    MetadataRetentionSentinelTopVtblFor as ITopVtblFor,
};

#[com_object(interfaces(ITop))]
/// Concrete behavior reached through generated typed vtables.
struct Probe;
impl IBase for Probe {
    /// Returns an observable value so the executable exercises real COM dispatch.
    fn metadata_retention_sentinel_method(&self) -> Result<u32, NcStatus> {
        Ok(black_box(42))
    }
}
impl ILeft for Probe {}
impl IRight for Probe {}
impl ITop for Probe {}

/// Exercises construction, identity negotiation, method dispatch and final release.
fn main() {
    let object = ::neocogi_com_sdk::ComArc::<::neocogi_com_sdk::IUnknown>::new(Probe);
    let top = black_box(object).query::<ITopAbi>().unwrap();
    let base = top.query::<IBaseAbi>().unwrap();
    println!("value={}", base.metadata_retention_sentinel_method().unwrap());
    // Checking only compact identity information must not retain schema strings.
    black_box(IBaseAbi::INTERFACE_ID);
    #[cfg(feature = "inspect")]
    {
        print_inspection();
        check_borrow_metadata();
    }
}

/// Explicit inspection must retain every unique contract and its method descriptions.
#[cfg(feature = "inspect")]
fn print_inspection() {
    // Hiding the table from constant propagation exercises actual runtime reads.
    for descriptor in black_box(&ITopAbi::INTERFACE_CHAIN) {
        // SAFETY: descriptors and their method/text views are generated static data.
        unsafe {
            println!("{}", descriptor.qualified_name.as_str().unwrap());
            for index in 0..descriptor.method_count as usize {
                let method = &*descriptor.methods.add(index);
                println!("{}", method.name.as_str().unwrap());
            }
        }
    }
}

/// Both compiled descriptor formats must describe each authored borrow.
#[cfg(feature = "inspect")]
fn check_borrow_metadata() {
    use neocogi_com_sdk::idl_metadata::{MethodType, TypeShape, ValueType};
    use neocogi_com_sdk::{
        NcAbiDigest, NcAbiPassingDescriptor, NcAbiReceiver, NcAbiType, NcAbiTypeDescriptor, NcInterfaceDescriptor, NC_ABI_PASSING_COM_MUT, NC_ABI_PASSING_COM_MUT_OUT,
        NC_ABI_PASSING_COM_REF, NC_ABI_PASSING_COM_REF_OUT, NC_ABI_PASSING_TAGGED_BORROW_IN, NC_ABI_PASSING_TAGGED_BORROW_OUT, NC_ABI_PASSING_SCOPED_TAGGED_BORROW,
        NC_ABI_THREADING_THREAD_SAFE, NC_ABI_THREADING_THREAD_SEND, NC_ABI_THREADING_THREAD_SYNC, NC_ABI_THREADING_THREAD_LOCAL,
    };

    let sync_slot = (NC_ABI_THREADING_THREAD_SYNC, NcAbiTypeDescriptor::from_interface(ILoanAbi::INTERFACE_ID));
    let send_slot = (
        NC_ABI_THREADING_THREAD_SEND,
        NcAbiTypeDescriptor::from_interface(ITransferLoanAbi::INTERFACE_ID),
    );
    let borrow = ILoanAbi::INTERFACE_ID.iid;
    let transfer = ITransferLoanAbi::INTERFACE_ID.iid;
    assert_eq!(ILoanMethodsAbi::THREADING.as_raw(), NC_ABI_THREADING_THREAD_SAFE);
    // Native descriptors keep own slots. Rust inspection lists the inherited
    // specialization first, then the methods declared on the derived interface.
    let expected = [
        (
            "loan_optional_mut",
            NcAbiReceiver::Mutable,
            Some((NC_ABI_PASSING_TAGGED_BORROW_IN, Err((borrow, true)))),
            NC_ABI_PASSING_TAGGED_BORROW_OUT,
            Err((borrow, true)),
            sync_slot,
        ),
        (
            "loan_read",
            NcAbiReceiver::Shared,
            None,
            NC_ABI_PASSING_COM_REF_OUT,
            Ok(MethodType::BorrowedInterfaceResult(borrow)),
            sync_slot,
        ),
        (
            "loan_find",
            NcAbiReceiver::Shared,
            Some((NC_ABI_PASSING_COM_REF, Ok(MethodType::BorrowedInterface(borrow)))),
            NC_ABI_PASSING_TAGGED_BORROW_OUT,
            Err((borrow, false)),
            sync_slot,
        ),
        (
            "loan_write",
            NcAbiReceiver::Mutable,
            Some((NC_ABI_PASSING_COM_MUT, Ok(MethodType::MutableBorrowedInterface(borrow)))),
            NC_ABI_PASSING_COM_MUT_OUT,
            Ok(MethodType::MutableBorrowedInterfaceResult(borrow)),
            sync_slot,
        ),
        (
            "loan_visit",
            NcAbiReceiver::Shared,
            Some((NC_ABI_PASSING_TAGGED_BORROW_IN, Err((borrow, false)))),
            NC_ABI_PASSING_SCOPED_TAGGED_BORROW,
            Err((borrow, false)),
            sync_slot,
        ),
        (
            "loan_visit_mut",
            NcAbiReceiver::Shared,
            None,
            NC_ABI_PASSING_SCOPED_TAGGED_BORROW,
            Err((borrow, true)),
            sync_slot,
        ),
        (
            "transfer_read",
            NcAbiReceiver::Shared,
            None,
            NC_ABI_PASSING_COM_REF_OUT,
            Ok(MethodType::BorrowedInterfaceResult(transfer)),
            send_slot,
        ),
        (
            "transfer_visit",
            NcAbiReceiver::Shared,
            None,
            NC_ABI_PASSING_SCOPED_TAGGED_BORROW,
            Err((transfer, false)),
            send_slot,
        ),
    ];
    let [derived, base] = black_box(&ILoanMethodsAbi::INTERFACE_CHAIN);
    let own_methods = |descriptor: &'static NcInterfaceDescriptor, count: usize| {
        assert_eq!(descriptor.method_count as usize, count);
        assert!(!descriptor.methods.is_null());
        // SAFETY: The generated static descriptor supplies the own-method array.
        unsafe { std::slice::from_raw_parts(descriptor.methods, count) }
    };
    let inherited = own_methods(base, 1);
    let own = own_methods(derived, expected.len() - inherited.len());
    let rust = black_box(&ILoanMethodsAbi::IDL_INTERFACE);
    println!("{}", rust.qualified_name);
    let value_id = black_box(NameTableRetentionValue::IDL_TYPE.id);
    assert!(rust.value(value_id).is_none());
    println!("{}", rust.names.value_name(value_id).unwrap());
    assert_eq!(rust.methods.len(), expected.len());
    assert_eq!(rust.names.interface(borrow), Some((ILoanAbi::IDL_INTERFACE.identity, "test.projection.ILoan")));
    assert_eq!(rust.names.interface(transfer), Some((ITransferLoanAbi::IDL_INTERFACE.identity, "test.projection.ITransferLoan")));

    let check_slot = |ty, abi, tag, (threading, identity), expected| match expected {
        Ok(expected) => {
            assert_eq!(ty, expected);
            assert_eq!(abi, identity);
            NcAbiPassingDescriptor { tag, threading }
        }
        Err((iid, exclusive)) => {
            let reference = match (tag, ty) {
                (NC_ABI_PASSING_TAGGED_BORROW_IN, MethodType::TaggedBorrow(ValueType::Named(reference)))
                | (NC_ABI_PASSING_TAGGED_BORROW_OUT, MethodType::TaggedBorrowResult(ValueType::Named(reference)))
                | (NC_ABI_PASSING_SCOPED_TAGGED_BORROW, MethodType::ScopedTaggedBorrow(ValueType::Named(reference))) => reference,
                _ => panic!("unexpected tagged enum reflection {ty:?}"),
            };
            assert_eq!(abi, NcAbiTypeDescriptor::from_abi_type(NcAbiType::Aggregate(NcAbiDigest::from_static(reference.abi_signature))));
            let TypeShape::Enum(cases) = rust.value(reference.id).unwrap().shape else { panic!("enum reflection") };
            assert!(cases[0].fields.is_empty());
            let [loan] = cases[1].fields else { panic!("one field in borrow case") };
            let ValueType::BorrowedObject { interface, mutable } = loan.ty else { panic!("borrow field reflection") };
            assert_eq!(interface.iid, iid);
            assert_eq!(mutable, exclusive);
            NcAbiPassingDescriptor { tag, threading: NC_ABI_THREADING_THREAD_LOCAL }
        }
    };
    for ((native, rust), (name, receiver, input, native_result, rust_result, direct_slot)) in
        inherited.iter().chain(own).zip(rust.methods).zip(expected)
    {
        // SAFETY: Names are backed by the generated static descriptors.
        assert_eq!(unsafe { native.name.as_str() }.unwrap(), name);
        assert_eq!(native.receiver, receiver.as_raw(), "{name}");
        assert_eq!(native.returns.passing, check_slot(rust.returns, native.returns.ty, native_result, direct_slot, rust_result), "{name}");
        assert_eq!(rust.name, name);
        assert_eq!(rust.receiver, receiver, "{name}");
        let count = usize::from(input.is_some());
        assert_eq!(native.param_count as usize, count, "{name}");
        assert_eq!(rust.parameters.len(), count, "{name}");
        if let Some((native_input, rust_input)) = input {
            assert!(!native.params.is_null(), "{name}");
            // SAFETY: This generated descriptor has one static parameter.
            let parameter = unsafe { &*native.params };
            // SAFETY: The parameter name has permanent generated backing.
            assert_eq!(unsafe { parameter.name.as_str() }.unwrap(), "arg", "{name}");
            assert_eq!(parameter.passing, check_slot(rust.parameters[0].ty, parameter.ty, native_input, direct_slot, rust_input), "{name}");
            assert_eq!(rust.parameters[0].name, "arg", "{name}");
        }
    }
}
