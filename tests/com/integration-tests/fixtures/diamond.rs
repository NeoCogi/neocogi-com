//! Repeated diamonds exercise physical storage, all-pairs queries, and one owner.
#[allow(unused_imports, unused_macros)]
mod test_contracts {
    include!(concat!(env!("OUT_DIR"), "/test_contracts.rs"));
}
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use neocogi_com_sdk::{com_object, ComInterface, ComArc, IUnknown, NcInterfaceId, NcStatus, NC_E_ABI_VERSION, NC_E_BUSY, NC_E_NOINTERFACE, NC_OK};

extern crate self as fixture_diamond;
test_contracts::diamond!();

impl<T: 'static> IA1 for Diamond<T> {}

impl<T: 'static> IB1 for Diamond<T> {}

impl<T: 'static> IA2 for Diamond<T> {}

impl<T: 'static> IB2 for Diamond<T> {}

impl<T: 'static> IA3 for Diamond<T> {}

impl<T: 'static> IB3 for Diamond<T> {}

impl<T: 'static> IA4 for Diamond<T> {}

impl<T: 'static> IB4 for Diamond<T> {}

impl<T: 'static> IA5 for Diamond<T> {}

impl<T: 'static> IB5 for Diamond<T> {}

impl<T: 'static> IA6 for Diamond<T> {}

impl<T: 'static> IB6 for Diamond<T> {}

#[com_object(ITop)]
/// Generic application storage proves interface storage is independent of Rust state type.
struct Diamond<T: 'static> {
    /// One ordinary mutable counter, shared by all inherited capabilities.
    value: Rc<RefCell<u32>>,
    /// Arbitrary owned state destroyed exactly once by final Release.
    _lifetime: T,
}
impl<T: 'static> ITop for Diamond<T> {}
impl<T: 'static> IA0 for Diamond<T> {
    /// Reads through the allocation's shared lease.
    fn value(&self) -> Result<u32, NcStatus> {
        Ok(*self.value.try_borrow().map_err(|_| NC_E_BUSY)?)
    }
}
impl<T: 'static> IB0 for Diamond<T> {
    /// Updates directly through the allocation's exclusive lease.
    fn set_value(&self, value: u32) -> Result<(), NcStatus> {
        *self.value.try_borrow_mut().map_err(|_| NC_E_BUSY)? = value;
        Ok(())
    }
}

/// Shared instrumentation observes destruction after every COM handle is gone.
struct Lifetime {
    /// An atomic observation outlives the concrete value without retaining it.
    drops: Arc<AtomicUsize>,
}
impl Drop for Lifetime {
    /// Counts one concrete destructor, independent of the number of interfaces.
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}

/// Measures real allocated payload placement without naming generated storage.
fn payload_offset<T: neocogi_com_sdk::ComObject + neocogi_com_sdk::__NcSharedConstructor>(value: T) -> usize {
    let root = ComArc::<IUnknown>::new(value);
    // SAFETY: this test allocated T immediately above and keeps its exact owner live.
    let value = unsafe { T::borrow_abi_ref(root.as_raw().object) }.unwrap();
    (value as *const T) as usize - root.as_raw().object as usize
}

/// Interface count adds no payload storage; the common control header size is fixed.
#[test]
fn repeated_diamond_adds_no_per_object_interface_storage() {
    assert_eq!(ITopAbi::INTERFACE_CHAIN.len(), 15);
    assert_eq!(Diamond::<()>::COM_INTERFACE_COUNT, 16); // Includes canonical IUnknown.
    assert_eq!(
        payload_offset(Diamond {
            value: Rc::new(RefCell::new(0)),
            _lifetime: ()
        }),
        core::mem::size_of::<neocogi_com_sdk::lifetime::NcSharedLifetimeState>()
    );
    // A second state specialization must use exactly the same contract set.
    assert_eq!(
        payload_offset(Diamond {
            value: Rc::new(RefCell::new(0)),
            _lifetime: Lifetime { drops: Arc::new(AtomicUsize::new(0)) }
        }),
        core::mem::size_of::<neocogi_com_sdk::lifetime::NcSharedLifetimeState>()
    );
    let object = ::neocogi_com_sdk::ComArc::<::neocogi_com_sdk::IUnknown>::new(Diamond {
        value: Rc::new(RefCell::new(7)),
        _lifetime: (),
    });
    let top = object.query::<ITopAbi>().unwrap();
    assert_eq!(top.value(), Ok(7)); // Calls the inherited physical vtable prefix.
}

/// Calls the native selector independently of the Rust typed query path.
unsafe fn select(source: neocogi_com_sdk::NcRawSharedLender<IUnknown>, identity: &NcInterfaceId) -> Result<neocogi_com_sdk::ComRaw<IUnknown>, NcStatus> {
    let mut table = source.view.vtable;
    // SAFETY: the fixture supplies live backing and separate valid argument slots.
    let status = unsafe { ((*source.ownership).select)(source.view.object, identity, &mut table) };
    match status {
        NC_OK => {
            assert!(!table.is_null());
            Ok(neocogi_com_sdk::ComRaw {
                object: source.view.object,
                vtable: table,
            })
        }
        status => {
            assert!(table.is_null(), "failed selection must clear its output");
            Err(status)
        }
    }
}

/// Every pair selects the same canonical addresses and one reference-count identity.
#[test]
fn all_projection_pairs_share_addresses_state_and_lifetime() {
    let drops = Arc::new(AtomicUsize::new(0));
    let object = ::neocogi_com_sdk::ComArc::<::neocogi_com_sdk::IUnknown>::new(Diamond {
        value: Rc::new(RefCell::new(5)),
        _lifetime: Lifetime { drops: drops.clone() },
    });
    let identities = core::iter::once(IUnknown::INTERFACE_ID)
        .chain(
            ITopAbi::INTERFACE_CHAIN
                .iter()
                .map(|descriptor| NcInterfaceId::new(descriptor.interface_id, descriptor.abi_signature)),
        )
        .collect::<Vec<_>>();
    let mut canonical = Vec::new();
    // SAFETY: object owns the allocation throughout all native selections.
    unsafe {
        for identity in &identities {
            let projection = select(object.as_raw_lender(), identity).unwrap();
            canonical.push(projection);
        }
        for source in &identities {
            let lender = object.as_raw_lender();
            let source = neocogi_com_sdk::NcRawSharedLender {
                view: select(lender, source).unwrap(),
                ..lender
            };
            for (index, target) in identities.iter().enumerate() {
                let target = select(source, target).unwrap();
                assert_eq!(target, canonical[index]);
                let unknown = select(neocogi_com_sdk::NcRawSharedLender { view: target, ..source }, &IUnknown::INTERFACE_ID).unwrap();
                assert_eq!(unknown, object.as_raw());
            }
            // Failure must transfer no reference and must clear its output.
            let incompatible = NcInterfaceId::new(IA0Abi::IID, neocogi_com_sdk::NcAbiDigest::from_static(b"99999999999999999999999999999999"));
            assert_eq!(select(source, &incompatible), Err(NC_E_ABI_VERSION));
            let absent = NcInterfaceId::new(neocogi_com_sdk::guid_from_qualified_name("test.diamond.Absent:v1"), IA0Abi::ABI_SIGNATURE);
            assert_eq!(select(source, &absent), Err(NC_E_NOINTERFACE));
        }
    }
    let writer = object.query::<IB0Abi>().unwrap();
    let reader = object.query::<IA0Abi>().unwrap();
    assert_ne!(writer.as_raw().vtable.cast::<neocogi_com_sdk::IUnknownVTable>(), reader.as_raw().vtable.cast());
    assert!(reader.as_com_ref().same_object(writer.as_com_ref()));
    assert_eq!(writer.as_raw_lender().ownership, object.as_raw_lender().ownership);
    assert_eq!(reader.as_raw_lender().ownership, object.as_raw_lender().ownership);
    let weak = reader.downgrade().unwrap();
    writer.set_value(42).unwrap();
    assert_eq!(reader.value(), Ok(42));
    drop((object, writer));
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    assert_eq!(reader.value(), Ok(42));
    drop(reader);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    assert!(weak.upgrade().unwrap().is_none());
    assert!(weak.query::<IB0Abi>().unwrap().upgrade().unwrap().is_none());

    let object = ComArc::<IUnknown>::new(Diamond {
        value: Rc::new(RefCell::new(5)),
        _lifetime: Lifetime { drops: drops.clone() },
    });
    let writer = object.query::<IB0Abi>().unwrap();
    let reader = object.query::<IA0Abi>().unwrap();
    drop((object, reader));
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    writer.set_value(53).unwrap();
    drop(writer);
    assert_eq!(drops.load(Ordering::SeqCst), 2);
}

/// Duplicate ancestry must not create a second authority for borrowing application state.
#[test]
fn every_projection_uses_the_same_provider_field() {
    let value = Rc::new(RefCell::new(8));
    let top = ComArc::<ITopAbi>::new(Diamond { value: value.clone(), _lifetime: () });
    let reader = top.query::<IA0Abi>().unwrap();
    let writer = top.query::<IB0Abi>().unwrap();
    {
        let mut lease = value.borrow_mut();
        *lease = 17;
        assert_eq!(top.value(), Err(NC_E_BUSY));
        assert_eq!(reader.value(), Err(NC_E_BUSY));
        assert_eq!(writer.set_value(19), Err(NC_E_BUSY));
    }
    {
        let lease = value.borrow();
        assert_eq!(reader.value(), Ok(*lease));
        assert_eq!(writer.set_value(19), Err(NC_E_BUSY));
    }
    writer.set_value(19).unwrap();
    assert_eq!(top.value(), Ok(19));
}

/// Different modules can use the same local trait spelling with distinct identities.
mod first {
    #[allow(unused_imports)]
    pub use super::{
        FirstIValueAbi as IValueAbi, FirstIValueVTable as IValueVTable, FirstIValueVtblFor as IValueVtblFor, FirstIValueWrapper as IValueWrapper,
        FirstIValue as IValue,
    };
}
/// The second spelling must not collide through an invented storage field name.
mod second {
    #[allow(unused_imports)]
    pub use super::{
        SecondIValueAbi as IValueAbi, SecondIValueVTable as IValueVTable, SecondIValueVtblFor as IValueVtblFor, SecondIValueWrapper as IValueWrapper,
        SecondIValue as IValue,
    };
}
#[com_object(interfaces(first::IValue, second::IValue))]
/// A flat object uses identities instead of derived per-interface field names.
struct Namespaced;
impl first::IValue for Namespaced {}
impl second::IValue for Namespaced {}

/// Same-named interface paths no longer require an artificial authoring restriction.
#[test]
fn distinct_qualified_interfaces_can_share_a_final_name() {
    let object = ::neocogi_com_sdk::ComArc::<::neocogi_com_sdk::IUnknown>::new(Namespaced);
    let first = object.query::<first::IValueAbi>().unwrap();
    let second = first.query::<second::IValueAbi>().unwrap();
    assert_eq!(second.query::<IUnknown>().unwrap().as_raw(), object.as_raw());
    assert_eq!(Namespaced::COM_INTERFACE_COUNT, 3);
}

/// The ABI conflict must be diagnosed by compilation before publication is possible.
#[test]
fn conflicting_diamond_cannot_construct_an_object() {
    trybuild::TestCases::new().compile_fail("integration-tests/ui/interface_conflicting_diamond.rs");
}

#[com_object(interfaces())]
/// An owner with no public capabilities still has a canonical IUnknown projection.
struct UnknownOnly<T: 'static> {
    /// Generic local state must not be needed to infer the absent provider list.
    value: T,
}

/// Empty authored interface lists must compile and retain ordinary local access.
#[test]
fn unknown_only_generic_owner_has_no_interface_storage() {
    let value = UnknownOnly { value: 42_u32 };
    assert_eq!(value.value, 42);
    let unknown = ComArc::<IUnknown>::new(UnknownOnly { value: 42_u32 });
    assert_eq!(UnknownOnly::<u32>::COM_INTERFACE_COUNT, 1);
    assert!(matches!(unknown.query::<IA0Abi>(), Err(NC_E_NOINTERFACE)));
    assert_eq!(payload_offset(value), core::mem::size_of::<neocogi_com_sdk::lifetime::NcSharedLifetimeState>());
}

#[com_object(interfaces(IA0, IB0, IA1))]
/// Explicit roots can overlap ancestors of another explicitly listed interface.
struct OverlappingRoots {
    /// Shared counter proves the selected providers use this exact implementation.
    value: std::cell::RefCell<u32>,
}
impl IA0 for OverlappingRoots {
    /// Reads the counter through either the explicit root or inherited prefix.
    fn value(&self) -> Result<u32, NcStatus> {
        Ok(*self.value.try_borrow().map_err(|_| NC_E_BUSY)?)
    }
}
impl IB0 for OverlappingRoots {
    /// Mutates the same state without a per-projection receiver object.
    fn set_value(&self, value: u32) -> Result<(), NcStatus> {
        *self.value.try_borrow_mut().map_err(|_| NC_E_BUSY)? = value;
        Ok(())
    }
}
impl IA1 for OverlappingRoots {}

/// Deduplication applies across authored roots as well as inside a single diamond.
#[test]
fn explicit_roots_reuse_their_inherited_contracts() {
    let object = ::neocogi_com_sdk::ComArc::<::neocogi_com_sdk::IUnknown>::new(OverlappingRoots { value: std::cell::RefCell::new(7) });
    let root = object.query::<IA0Abi>().unwrap();
    let child = object.query::<IA1Abi>().unwrap();
    assert_eq!(child.query::<IA0Abi>().unwrap().as_raw(), root.as_raw());
    assert_eq!(child.value(), Ok(7));
    assert_eq!(OverlappingRoots::COM_INTERFACE_COUNT, 4);
    assert_eq!(
        payload_offset(OverlappingRoots { value: std::cell::RefCell::new(0) }),
        core::mem::size_of::<neocogi_com_sdk::lifetime::NcSharedLifetimeState>()
    );
}

/// Forces extra padding before concrete state; interface count must not affect
/// the allocation address or its required alignment.
#[repr(align(64))]
struct AlignedState {
    /// Application state remains directly accessible through the local owner.
    marker: Rc<Cell<u64>>,
}

/// Direct object addresses must preserve alignment without assuming the state offset.
#[test]
fn generic_aligned_state_keeps_direct_object_access_correct() {
    let value = Rc::new(RefCell::new(17));
    let marker = Rc::new(Cell::new(5));
    let provider = Diamond {
        value: value.clone(),
        _lifetime: AlignedState { marker: marker.clone() },
    };
    provider._lifetime.marker.set(11);
    let top = ComArc::<ITopAbi>::new(provider);
    let base = top.query::<IA0Abi>().unwrap();
    let unknown = top.query::<IUnknown>().unwrap();
    // Every queried view carries the aligned allocation address unchanged.
    let owner = unknown.as_raw().object;
    assert_eq!(top.as_raw().object, owner);
    assert_eq!(base.as_raw().object, owner);
    assert_eq!(
        owner as usize % core::mem::align_of::<neocogi_com_sdk::__ComSharedInner<Diamond<AlignedState>>>(),
        0
    );
    *value.borrow_mut() = 29;
    assert_eq!(top.value(), Ok(29));
    assert_eq!(marker.get(), 11);
}
