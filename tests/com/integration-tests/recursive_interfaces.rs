//! Recursive contracts and independently compiled contract revisions must remain
//! usable without permitting calls through an incompatible projected interface.

#[allow(unused_imports, unused_macros)]
mod test_contracts {
    include!(concat!(env!("OUT_DIR"), "/test_contracts.rs"));
}
use neocogi_com_sdk::{ComResult, ComArc, ComInterface, ComOption, ComRef, IUnknown, NcStatus, NcValueRef, NC_E_ABI_VERSION, com_object};
use std::{cell::Cell, rc::Rc};

/// First revision as understood by the consumer binary.
pub mod consumer {
    use super::*;

    #[allow(unused_imports)]
    pub use fixture_recursive_consumer::{
        ConsumerIBaseValueAbi as IBaseValueAbi, ConsumerIBaseValueVTable as IBaseValueVTable, ConsumerIBaseValueVtblFor as IBaseValueVtblFor,
        ConsumerIBaseValueWrapper as IBaseValueWrapper, ConsumerIBaseValue as IBaseValue,
    };

    #[allow(unused_imports)]
    pub use fixture_recursive_consumer::{
        ConsumerIValueAbi as IValueAbi, ConsumerIValueVTable as IValueVTable, ConsumerIValueVtblFor as IValueVtblFor, ConsumerIValueWrapper as IValueWrapper,
        ConsumerIValue as IValue,
    };
    impl IValue for Value {}

    #[allow(unused_imports)]
    pub use fixture_recursive_consumer::{
        ConsumerIExchangeAbi as IExchangeAbi, ConsumerIExchangeVTable as IExchangeVTable, ConsumerIExchangeVtblFor as IExchangeVtblFor,
        ConsumerIExchangeWrapper as IExchangeWrapper, ConsumerIExchange as IExchange,
    };

    #[com_object(interfaces(IValue))]
    /// Valid consumer-side value object used as a borrowed argument.
    pub struct Value;

    impl IBaseValue for Value {
        /// A mismatched receiver must never reach this method.
        fn value(&self) -> u32 {
            42
        }
    }
}

/// Producer revision deliberately reuses the IID with an incompatible value ABI.
pub mod producer {
    use super::*;

    #[allow(unused_imports)]
    pub use fixture_recursive_producer::{
        ProducerIBaseValueAbi as IBaseValueAbi, ProducerIBaseValueVTable as IBaseValueVTable, ProducerIBaseValueVtblFor as IBaseValueVtblFor,
        ProducerIBaseValueWrapper as IBaseValueWrapper, ProducerIBaseValue as IBaseValue,
    };

    #[allow(unused_imports)]
    pub use fixture_recursive_producer::{
        ProducerIValueAbi as IValueAbi, ProducerIValueVTable as IValueVTable, ProducerIValueVtblFor as IValueVtblFor, ProducerIValueWrapper as IValueWrapper,
        ProducerIValue as IValue,
    };
    impl IValue for Value {}

    #[allow(unused_imports)]
    pub use fixture_recursive_producer::{
        ProducerIExchangeAbi as IExchangeAbi, ProducerIExchangeVTable as IExchangeVTable, ProducerIExchangeVtblFor as IExchangeVtblFor,
        ProducerIExchangeWrapper as IExchangeWrapper, ProducerIExchange as IExchange,
    };

    #[com_object(interfaces(IValue))]
    /// Tracks exactly-once final release of an incompatible owned return.
    pub struct Value {
        /// Shared test observation; stays inside this binary.
        #[com_persist(skip)]
        pub drops: Rc<Cell<u32>>,
    }

    impl IBaseValue for Value {
        /// Never called by the consumer after its pointer check fails.
        fn value(&self) -> u64 {
            42
        }
    }

    impl Drop for Value {
        /// Records final allocation destruction.
        fn drop(&mut self) {
            self.drops.set(self.drops.get() + 1);
        }
    }

    #[com_object(interfaces(IExchange))]
    /// Exchange tracks dispatch and transferred-object destruction separately.
    pub struct Exchange {
        /// Number of calls entering the implementation after pointer validation.
        #[com_persist(skip)]
        pub calls: Rc<Cell<u32>>,
        /// Number of returned value allocations finally released.
        #[com_persist(skip)]
        pub drops: Rc<Cell<u32>>,
    }

    impl IExchange for Exchange {
        /// The generated thunk must reject the mismatch before reaching here.
        fn accept(&self, _value: ComRef<'_, IValueAbi>) -> ComResult<(), NcStatus> {
            self.calls.set(self.calls.get() + 1);
            ComResult::Ok(())
        }

        /// Constructs a fresh producer value and transfers one reference.
        fn produce(&self) -> ComResult<ComArc<IValueAbi>, NcStatus> {
            ComResult::Ok(ComArc::new(Value { drops: self.drops.clone() }))
        }
    }
}

extern crate self as fixture_recursive_interfaces;
test_contracts::recursive_interfaces!();
extern crate self as fixture_recursive_consumer;
test_contracts::recursive_consumer!();
extern crate self as fixture_recursive_producer;
test_contracts::recursive_producer!();

#[com_object(interfaces(INode))]
/// Stateless echo node, sufficient to exercise recursion and ownership.
pub struct Node;

impl INode for Node {
    /// Transfers the shared owner acquired when decoding the input value.
    fn echo(&self, input: NcValueRef<'_, NodeInput>) -> ComResult<ComArc<INodeAbi>, NcStatus> {
        ComResult::from_fn(|| Ok(input.to_owned()?.node))
    }
}

#[com_object(interfaces(ILeft, IRight))]
/// Both vtables support the recursive contract without storing an ownership cycle.
pub struct Pair {
    right: Option<ComArc<IRightAbi>>,
}

impl ILeft for Pair {
    fn right(&self) -> ComResult<ComOption<ComArc<IRightAbi>>, NcStatus> {
        ComResult::Ok(self.right.clone().into())
    }
}

impl IRight for Pair {
    /// Leaves ownership acyclic while exercising the second thunk.
    fn left(&self) -> ComResult<ComOption<ComArc<ILeftAbi>>, NcStatus> {
        ComResult::Ok(ComOption::None)
    }
}

#[test]
fn self_and_mutual_references_compile_and_preserve_identity() {
    let node: ComArc<INodeAbi> = ComArc::new(Node);
    let input = NodeInput { node: node.clone() };
    let echoed = node.echo(NcValueRef::new(&input).unwrap());
    assert_eq!(
        node.query::<IUnknown>().unwrap().as_raw(),
        echoed.into_result().unwrap().query::<IUnknown>().unwrap().as_raw()
    );
    let right = ComArc::<IRightAbi>::new(Pair { right: None });
    let left = ComArc::<ILeftAbi>::new(Pair { right: Some(right.clone()) });
    assert!(matches!(right.query::<ILeftAbi>().unwrap().right(), ComResult::Ok(ComOption::None)));
    let returned = Option::<ComArc<IRightAbi>>::from(left.right().into_result().unwrap()).unwrap();
    drop(left);
    assert_eq!(returned.as_raw(), right.as_raw());
    assert!(matches!(returned.left(), ComResult::Ok(ComOption::None)));
}

/// Deliberately inconsistent dependency metadata exercises the raw boundary
/// which the ordinary IDL compiler will not synthesize with equal signatures.
static FOREIGN_EXCHANGE: consumer::IExchangeVTable = consumer::IExchangeVTable {
    unknown: neocogi_com_sdk::IUnknownVTable {
        interface_id: &<consumer::IExchangeAbi as neocogi_com_sdk::ComInterface>::INTERFACE_ID,
    },
    accept: foreign_accept,
    produce: foreign_produce,
};

/// Converts a consumer argument to the producer's exact revision before forwarding.
unsafe extern "C" fn foreign_accept(
    object: *mut core::ffi::c_void,
    value: neocogi_com_sdk::ComRaw<consumer::IValueAbi>,
    output: *mut neocogi_com_sdk::NcMethodResult<u8>,
) -> NcStatus {
    // SAFETY: the caller provides a live pair with a readable table. The adapter
    // must establish the producer's signed revision before entering its thunk.
    let value = match unsafe { ComRef::<producer::IValueAbi>::try_from_raw(value.cast()) } {
        Ok(value) => value,
        Err(status) => return status,
    };
    unsafe { (producer::IExchangeVtblFor::<producer::Exchange>::VTABLE.accept)(object, value.as_raw(), output) }
}

/// Publishes one owned, readable value with deliberately incompatible metadata.
unsafe extern "C" fn foreign_produce(
    object: *mut core::ffi::c_void,
    output: *mut neocogi_com_sdk::NcMethodResult<neocogi_com_sdk::NcRawSharedOwner<consumer::IValueAbi>>,
) -> NcStatus {
    let mut value = core::mem::MaybeUninit::uninit();
    // SAFETY: The fixture retains the source and provides a fresh typed output.
    let status = unsafe { (producer::IExchangeVtblFor::<producer::Exchange>::VTABLE.produce)(object, value.as_mut_ptr()) };
    if status.is_err() {
        return status;
    }
    // SAFETY: the producer delivered one complete tagged result. Transfer it
    // once. The consumer validates the selected owner's exact interface.
    let result = match unsafe { value.assume_init().take() } {
        Ok(owner) => neocogi_com_sdk::NcMethodResult::ok(owner.cast()),
        Err(status) => neocogi_com_sdk::NcMethodResult::err(status),
    };
    unsafe { output.write(result) };
    status
}

#[test]
fn raw_adapter_rejects_incompatible_borrows_and_releases_rejected_owners() {
    // Genuine dependency revisions change the complete surrounding contract.
    assert_ne!(
        consumer::IExchangeAbi::INTERFACE_ID.abi_signature,
        producer::IExchangeAbi::INTERFACE_ID.abi_signature
    );
    assert_ne!(consumer::IValueAbi::INTERFACE_ID.abi_signature, producer::IValueAbi::INTERFACE_ID.abi_signature);
    let calls = Rc::new(Cell::new(0));
    let drops = Rc::new(Cell::new(0));
    let exchange_owner: ComArc<producer::IExchangeAbi> = ComArc::new(producer::Exchange {
        calls: calls.clone(),
        drops: drops.clone(),
    });
    assert!(matches!(exchange_owner.query::<consumer::IExchangeAbi>(), Err(NC_E_ABI_VERSION)));
    assert_eq!(calls.get(), 0);
    // The raw fixture deliberately advertises the consumer exchange while
    // checking the argument and result against the receiving revision. Storage
    // and shared lifetime remain the real producer's.
    let raw = exchange_owner.as_raw();
    let exchange = unsafe {
        ComRef::<consumer::IExchangeAbi>::try_from_raw(neocogi_com_sdk::ComRaw {
            object: raw.object,
            vtable: &FOREIGN_EXCHANGE,
        })
    }
    .unwrap();
    let value: ComArc<consumer::IValueAbi> = ComArc::new(consumer::Value);
    assert_eq!(exchange.accept(value.as_com_ref()), ComResult::Err(NC_E_ABI_VERSION));
    assert_eq!(calls.get(), 0, "rejected arguments must not enter the implementation");
    // The failed borrowed call must leave its owner's reference alive.
    assert_eq!(value.value(), 42);
    for expected in 1..=3 {
        assert_eq!(exchange.produce().into_result().unwrap_err(), NC_E_ABI_VERSION);
        assert_eq!(drops.get(), expected, "each rejected transfer is released exactly once");
    }
}
