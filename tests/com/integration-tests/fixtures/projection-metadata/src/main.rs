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
    let metadata = black_box(ITopAbi::IDL_INTERFACE);
    assert_eq!(metadata.chain.len(), ITopAbi::INTERFACE_CHAIN.len());
    for (identity, entry) in metadata.chain.iter().zip(ITopAbi::INTERFACE_CHAIN) {
        let (named, name) = metadata.names.interface(entry.iid).unwrap();
        assert_eq!(named, *identity);
        assert_eq!(entry.abi_signature, neocogi_com_sdk::NcAbiDigest::from_static(identity.abi_signature));
        println!("{name}");
    }
    for method in metadata.methods {
        println!("{}", method.name);
    }
}

/// Check direct and tagged borrow directions in the local, base-first method list.
#[cfg(feature = "inspect")]
fn check_borrow_metadata() {
    use neocogi_com_sdk::idl_metadata::{MethodType, NamedValue, TypeShape, ValueType};
    use neocogi_com_sdk::{
        NcAbiReceiver::{Mutable, Shared},
        NcAbiThreadingMode,
    };
    use MethodType::*;
    let loan = ILoanAbi::IDL_INTERFACE.identity;
    let transfer = ITransferLoanAbi::IDL_INTERFACE.identity;
    assert_eq!(ILoanAbi::THREADING, NcAbiThreadingMode::SyncOnly);
    assert_eq!(ITransferLoanAbi::THREADING, NcAbiThreadingMode::SendOnly);
    assert_eq!(ILoanMethodsAbi::THREADING, NcAbiThreadingMode::Shared);
    let rust = black_box(ILoanMethodsAbi::IDL_INTERFACE);
    println!("{}", rust.qualified_name);
    let value_id = black_box(NameTableRetentionValue::IDL_TYPE.id);
    assert!(rust.value(value_id).is_none());
    println!("{}", rust.names.value_name(value_id).unwrap());
    assert_eq!(rust.names.interface(loan.iid), Some((loan, "test.projection.ILoan")));
    assert_eq!(rust.names.interface(transfer.iid), Some((transfer, "test.projection.ITransferLoan")));

    // Select each closed option by the exact identity and access of its active field.
    let option = |interface, mutable| {
        let expected = ValueType::BorrowedObject { interface, mutable };
        let definition = rust
            .values
            .iter()
            .find(|value| {
                let TypeShape::Enum([none, some]) = value.shape else { return false };
                none.fields.is_empty() && matches!(some.fields, [field] if field.ty == expected)
            })
            .expect("missing closed borrow option");
        ValueType::Named(NamedValue::for_inspection(definition.id, definition.abi_signature))
    };
    let shared = option(loan, false);
    let exclusive = option(loan, true);
    let transferred = option(transfer, false);
    let expected = [
        ("loan_optional_mut", Mutable, Some(TaggedBorrow(exclusive)), TaggedBorrowResult(exclusive)),
        ("loan_read", Shared, None, BorrowedInterfaceResult(loan.iid)),
        ("loan_find", Shared, Some(BorrowedInterface(loan.iid)), TaggedBorrowResult(shared)),
        (
            "loan_write",
            Mutable,
            Some(MutableBorrowedInterface(loan.iid)),
            MutableBorrowedInterfaceResult(loan.iid),
        ),
        ("loan_visit", Shared, Some(TaggedBorrow(shared)), ScopedTaggedBorrow(shared)),
        ("loan_visit_mut", Shared, None, ScopedTaggedBorrow(exclusive)),
        ("transfer_read", Shared, None, BorrowedInterfaceResult(transfer.iid)),
        ("transfer_visit", Shared, None, ScopedTaggedBorrow(transferred)),
    ];
    assert_eq!(rust.methods.len(), expected.len());
    let [derived, base] = ILoanMethodsAbi::INTERFACE_CHAIN;
    for (index, (method, (name, receiver, input, result))) in rust.methods.iter().zip(expected).enumerate() {
        assert_eq!(method.declaring_iid, if index == 0 { base.iid } else { derived.iid });
        assert_eq!(method.declaration_ordinal as usize, index.saturating_sub(1));
        assert_eq!((method.name, method.receiver, method.returns), (name, receiver, result));
        assert_eq!(method.parameters.len(), usize::from(input.is_some()));
        if let Some(ty) = input {
            assert_eq!((method.parameters[0].name, method.parameters[0].ty), ("arg", ty));
        }
    }
}
