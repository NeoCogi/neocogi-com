#[allow(unused_imports, unused_macros)]
mod test_contracts {
    include!(concat!(env!("OUT_DIR"), "/test_contracts.rs"));
}
use neocogi_com_sdk::{
    ComInterface, ComArc, NC_OK, NcAbiDigest, NcPluginDescriptor, NcStatus, com_object, format_abi_signature, format_method_signature,
    guid_from_qualified_name, validate_plugin_descriptor,
};

mod external_fields {
    use neocogi_com_sdk::{ComArc, NcCopyFromBufferOffset, NcStatus, com_object};

    // Models a C-layout dependency type with no neocogi-com-sdk traits.
    #[repr(C)]
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Pair {
        x: f32,
        y: f32,
    }

    // SAFETY: this external C record contains only unrestricted f32 leaves.
    // External layout alone is insufficient; the adapter explicitly provides
    // the same checked conversion contract required of every other field.
    unsafe impl neocogi_com_sdk::ComValue for Pair {
        type AbiRepr = <ContractPair as neocogi_com_sdk::ComValue>::AbiRepr;
        type KeepAlive = ();
        fn encode_value(&self, budget: &mut neocogi_com_sdk::ValueBudget) -> Result<(Self::AbiRepr, ()), NcStatus> {
            neocogi_com_sdk::ComValue::encode_value(&ContractPair { x: self.x, y: self.y }, budget)
        }
        unsafe fn decode_value(wire: &Self::AbiRepr, budget: &mut neocogi_com_sdk::ValueBudget) -> Result<Self, NcStatus> {
            // SAFETY: the caller supplies the explicit generated ContractPair wire.
            let pair = unsafe { <ContractPair as neocogi_com_sdk::ComValue>::decode_value(wire, budget) }?;
            Ok(Self { x: pair.x, y: pair.y })
        }
    }
    // SAFETY: Pair has no pointer or ownership-bearing field.
    unsafe impl neocogi_com_sdk::ComInlineValue for Pair {}

    #[allow(unused_imports)]
    pub use fixture_abi_policy::{ExternalFieldsContractPair as ContractPair};

    #[allow(unused_imports)]
    pub use fixture_abi_policy::{ExternalFieldsSample as Sample};

    #[allow(unused_imports)]
    pub use fixture_abi_policy::{
        ExternalFieldsIExternalFieldsAbi as IExternalFieldsAbi, ExternalFieldsIExternalFieldsVTable as IExternalFieldsVTable,
        ExternalFieldsIExternalFieldsVtblFor as IExternalFieldsVtblFor, ExternalFieldsIExternalFieldsWrapper as IExternalFieldsWrapper,
        ExternalFieldsIExternalFields as IExternalFields,
    };

    #[com_object(interfaces(IExternalFields))]
    struct ExternalFields;

    impl IExternalFields for ExternalFields {
        fn echo(&self, value: Sample) -> Result<Sample, NcStatus> {
            Ok(value)
        }
        fn sum(&self, values: NcCopyFromBufferOffset<'_, Sample>) -> Result<f32, NcStatus> {
            Ok(values.as_slice().iter().flat_map(|value| value.pairs).map(|pair| pair.x + pair.y).sum())
        }
    }

    #[test]
    fn external_c_fields_require_an_explicit_checked_codec() {
        let interface: ComArc<IExternalFieldsAbi> = ComArc::new(ExternalFields);
        let value = Sample {
            pairs: [ContractPair { x: 1.25, y: -2.5 }, ContractPair { x: 4.0, y: 0.125 }],
        };
        assert_eq!(interface.echo(value).unwrap(), value);
        assert_eq!(interface.sum(NcCopyFromBufferOffset::new(0, &[value, value])).unwrap(), 5.75);
    }

    #[test]
    fn native_adapter_uses_the_generated_contract_wire() {
        use neocogi_com_sdk::ComValue;
        let interface: ComArc<IExternalFieldsAbi> = ComArc::new(ExternalFields);
        let native = Pair { x: 1.25, y: -2.5 };
        let (pair_wire, _storage) = native.encode_value(&mut Default::default()).unwrap();
        let contract_pair = unsafe { ContractPair::decode_value(&pair_wire, &mut Default::default()) }.unwrap();
        let (input, _storage) = Sample { pairs: [contract_pair; 2] }.encode_value(&mut Default::default()).unwrap();
        let raw = interface.as_raw();
        let mut output = core::mem::MaybeUninit::uninit();
        // SAFETY: real checked input wire, live owned implementation and writable exact output.
        assert_eq!(unsafe { ((*raw.vtable).echo)(raw.object, input, output.as_mut_ptr()) }, neocogi_com_sdk::NC_OK);
        let decoded = unsafe { Sample::decode_value(output.assume_init_ref(), &mut Default::default()) }.unwrap();
        let (returned, _) = decoded.pairs[0].encode_value(&mut Default::default()).unwrap();
        let result = unsafe { Pair::decode_value(&returned, &mut Default::default()) }.unwrap();
        assert_eq!(result, native);
    }
}

extern crate self as fixture_abi_policy;
test_contracts::abi_policy!();

#[com_object(DescribedValue)]
/// Private state implementing a class that can only be obtained from a factory.
struct DescribedValueObject {
    /// Current integer returned by both implemented projections.
    value: std::cell::Cell<i32>,
}

impl IPolicyValue for DescribedValueObject {
    /// Reads the class's current integer through its required interface.
    fn value(&self) -> Result<i32, NcStatus> {
        Ok(self.value.get())
    }
}

impl DescribedValue for DescribedValueObject {
    /// Updates the private value through its shared receiver.
    fn replace(&self, value: i32) -> Result<(), NcStatus> {
        self.value.set(value);
        Ok(())
    }
}

#[com_object(ValueFactory)]
/// Stateless factory implementation used by the constructor-free path.
struct ValueFactoryObject;

impl ValueFactory for ValueFactoryObject {
    /// Allocates the concrete value directly and returns its typed projection.
    fn create(&self, value: i32) -> Result<ComArc<DescribedValueAbi>, NcStatus> {
        Ok(ComArc::new(DescribedValueObject { value: std::cell::Cell::new(value) }))
    }
}

/// Acquires one owned root; object construction remains on its typed methods.
#[neocogi_com_sdk::plugin(name = "nc.tests.factory_plugin", version = "1.0.0")]
fn acquire_root(_runtime: ::neocogi_com_sdk::RuntimeHandle) -> Result<neocogi_com_sdk::ComArc<ValueFactoryAbi>, neocogi_com_sdk::NcStatus> {
    Ok(ComArc::new(ValueFactoryObject))
}

/// Confirms factories create described objects without runtime construction.
#[test]
fn idl_descriptions_separate_shape_from_construction() {
    let factory: ComArc<ValueFactoryAbi> = ComArc::new(ValueFactoryObject);
    let value = factory.create(11).unwrap();
    assert_eq!(value.value().unwrap(), 11);
    value.replace(29).unwrap();
    assert_eq!(value.value().unwrap(), 29);
    // Identity has one authoritative interface descriptor, without object aliases.
    assert_eq!(
        unsafe { DescribedValueAbi::INTERFACE_DESCRIPTOR.qualified_name.as_str() }.unwrap(),
        "nc.tests.abi_policy.DescribedValue"
    );
}

/// Confirms factory implementation metadata and typed bootstrap agree.
#[test]
fn factory_bootstrap_transfers_the_exact_typed_root() {
    let bootstrap = plugin_descriptor().acquire.unwrap();
    // SAFETY: The linked host tables and implementation are live, and the exact factory
    // identity applies to the one reference the generated bootstrap transfers.
    let unknown = unsafe { bootstrap(neocogi_com_host::initialize_process()).try_into_raw_owner(ValueFactoryAbi::INTERFACE_ID) }.unwrap();
    // SAFETY: Successful acquisition transferred exactly one live reference.
    let factory = unsafe { neocogi_com_sdk::testing::try_shared_from_raw::<ValueFactoryAbi>(unknown.cast()) }
        .expect("acquisition did not return the exact declared factory table");
    let value = factory.create(41).expect("interface method failed");
    assert_eq!(value.value().expect("value method failed"), 41);
}

/// Confirms plugin metadata derives the signed root identity from IDL.
#[test]
fn factory_plugin_metadata_has_no_repeated_root_contract() {
    let description = plugin_descriptor();
    assert_eq!(description.abi_version, neocogi_com_sdk::NC_COM_ABI_VERSION);
    assert_eq!(description.root_factory, ValueFactoryAbi::INTERFACE_ID);
    // SAFETY: The macro-generated root and child tables are immutable statics.
    assert_eq!(unsafe { validate_plugin_descriptor(description) }, NC_OK);

    let mut exported = core::ptr::null::<NcPluginDescriptor>();
    // SAFETY: `exported` supplies one writable pointer slot to the generated
    // dynamic-library entrypoint.
    assert_eq!(unsafe { neocogi_com_sdk::return_plugin_descriptor(&mut exported, plugin_descriptor()) }, NC_OK);
    assert!(core::ptr::eq(exported, description));
    // The renamed C export preserves the null-output error contract.
    assert_eq!(
        unsafe { neocogi_com_sdk::return_plugin_descriptor(core::ptr::null_mut(), plugin_descriptor()) },
        neocogi_com_sdk::NC_E_POINTER
    );
}

fn signature_text(signature: NcAbiDigest) -> String {
    // SAFETY: Macro-generated signatures reference immutable static storage in
    // this test component for the duration of the process.
    unsafe { format_abi_signature(signature) }
}

#[test]
fn generated_interface_iids_and_signatures_are_stable() {
    assert_eq!(IPolicyValueAbi::INTERFACE_ID.iid, guid_from_qualified_name("nc.tests.abi_policy.Value:v1"));
    assert_eq!(
        unsafe { IPolicyValueAbi::INTERFACE_DESCRIPTOR.qualified_name.as_str() }.unwrap(),
        "nc.tests.abi_policy.IPolicyValue"
    );
    assert_eq!(IPolicyValueAbi::INTERFACE_ID.iid.to_string(), "be3b63c2-5ea1-5ddd-aa6e-803343b38af3");
    assert_eq!(IPolicyServiceAbi::INTERFACE_ID.iid.to_string(), "e68a0ddb-0d68-5e76-9d03-4186119e1c45");
    assert_eq!(IPolicyServiceAbi::INTERFACE_ID.iid, guid_from_qualified_name("nc.tests.abi_policy.Service:v1"));
    assert!(signature_text(IPolicyServiceAbi::INTERFACE_ID.abi_signature).starts_with("sha-256:"));
}

#[test]
fn generated_method_order_and_signatures_are_stable() {
    let value_methods = IPolicyValueAbi::METHOD_DESCRIPTORS;
    assert_eq!(value_methods.len(), 1);
    assert_eq!(unsafe { value_methods[0].name.as_str() }.unwrap(), "value");

    let service_methods = IPolicyServiceAbi::METHOD_DESCRIPTORS;
    assert_eq!(service_methods.len(), 3);

    assert_eq!(unsafe { service_methods[0].name.as_str() }.unwrap(), "add");
    assert_eq!(
        // SAFETY: Macro-generated method descriptors and their transitive
        // metadata are immutable static values.
        unsafe { format_method_signature(&service_methods[0]) }.unwrap(),
        "add(a: value<i32>, b: value<i32>) -> out<i32> status"
    );

    assert_eq!(unsafe { service_methods[1].name.as_str() }.unwrap(), "flush");
    assert_eq!(
        // SAFETY: Macro-generated method descriptors and their transitive
        // metadata are immutable static values.
        unsafe { format_method_signature(&service_methods[1]) }.unwrap(),
        "flush() -> void status"
    );

    assert_eq!(unsafe { service_methods[2].name.as_str() }.unwrap(), "retain");
    assert_eq!(
        // SAFETY: Macro-generated method descriptors and their transitive
        // metadata are immutable static values.
        unsafe { format_method_signature(&service_methods[2]) }.unwrap(),
        format!(
            "retain(value: com_ref<interface<{}, {}>>) -> com_arc_out<interface<{}, {}>> status",
            IPolicyValueAbi::INTERFACE_ID.iid,
            signature_text(IPolicyValueAbi::INTERFACE_ID.abi_signature),
            IPolicyValueAbi::INTERFACE_ID.iid,
            signature_text(IPolicyValueAbi::INTERFACE_ID.abi_signature)
        )
    );
}

/// A malformed tag or missing signature stays a checked descriptor error.
#[test]
fn method_format_rejects_invalid_passing_and_interface_descriptors() {
    use neocogi_com_sdk::{NC_ABI_PASSING_VALUE, NC_E_INVALID_ARG, NcAbiPassingDescriptor, NcAbiTypeDescriptor};

    let retain = IPolicyServiceAbi::METHOD_DESCRIPTORS[2];
    // SAFETY: The generator provides the complete immutable descriptor graph.
    let [value] = (unsafe { retain.params().unwrap() }) else {
        panic!("expected the retain parameter");
    };
    let mut invalid = *value;
    let check = |param| {
        let method = neocogi_com_sdk::NcMethodDescriptor { params: &param, ..retain };
        // SAFETY: The local parameter and its names and digests remain live.
        assert_eq!(unsafe { format_method_signature(&method) }, Err(NC_E_INVALID_ARG));
    };
    invalid.passing = NcAbiPassingDescriptor { tag: u32::MAX };
    check(invalid);
    invalid.passing = NcAbiPassingDescriptor { tag: NC_ABI_PASSING_VALUE };
    check(invalid);
    invalid.passing = value.passing;
    invalid.ty = NcAbiTypeDescriptor::from_interface(neocogi_com_sdk::NcInterfaceId::new(value.ty.interface.iid, NcAbiDigest::EMPTY));
    check(invalid);
}
