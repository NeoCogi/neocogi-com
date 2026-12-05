//! Plain C calls the linked host's actual persistence service table.

use core::{cell::Cell, mem::MaybeUninit};
use std::rc::Rc;
use neocogi_com_sdk::{
    ComArc, ComBytesExt, ComInterface, ComRaw, ComRef, INcBytesAbi, IUnknown, NC_E_INVALID_ARG, NC_E_OUT_OF_RANGE, NC_OK, NcBytes, NcCopyFromBufferOffset,
    NcGuid, NcHostApi, NcRawSharedOwner, NcStatus, com_object, guid_from_qualified_name,
    persistence::{IObjectChildrenAbi, IPersistable, IPersistableAbi, IPersistenceFactory, IPersistenceFactoryAbi, SavedObject},
};

/// Nominal recipe ID shared by all nodes in the fixture.
const KIND: NcGuid = guid_from_qualified_name("nc.tests.native_c_persistence.node");

/// Destruction and restore counts observed by the Rust test.
#[derive(Default)]
struct Observations {
    nodes_dropped: Cell<u32>,
    factories_dropped: Cell<u32>,
    nodes_restored: Cell<u32>,
    restore_calls: Cell<u32>,
}

/// Minimal persistent node with one state byte and at most one child.
#[com_object(interfaces(neocogi_com_sdk::persistence::IPersistable))]
struct Node {
    state: u8,
    child: Option<ComArc<IUnknown>>,
    observations: Rc<Observations>,
}

impl Drop for Node {
    fn drop(&mut self) {
        self.observations.nodes_dropped.set(self.observations.nodes_dropped.get() + 1);
    }
}

impl IPersistable for Node {
    fn type_id(&self) -> Result<NcGuid, NcStatus> {
        Ok(KIND)
    }

    fn schema_version(&self) -> Result<u32, NcStatus> {
        Ok(1)
    }

    fn save_state(&self) -> Result<ComArc<INcBytesAbi>, NcStatus> {
        Ok(NcBytes::from_vec(vec![self.state]))
    }

    fn child_count(&self) -> Result<u32, NcStatus> {
        Ok(u32::from(self.child.is_some()))
    }

    fn child(&self, index: u32) -> Result<ComArc<IUnknown>, NcStatus> {
        match (index, &self.child) {
            (0, Some(child)) => Ok(child.clone()),
            _ => Err(NC_E_OUT_OF_RANGE),
        }
    }
}

/// Context-retained recipe that creates new owned nodes from the saved tree.
#[com_object(interfaces(neocogi_com_sdk::persistence::IPersistenceFactory))]
struct Factory(Rc<Observations>);

impl Drop for Factory {
    fn drop(&mut self) {
        self.0.factories_dropped.set(self.0.factories_dropped.get() + 1);
    }
}

impl IPersistenceFactory for Factory {
    fn validate(&self, version: u32, state: NcCopyFromBufferOffset<'_, u8>, child_count: u32) -> Result<(), NcStatus> {
        if version == 1 && state.offset() == 0 && state.as_slice().len() == 1 && child_count <= 1 {
            Ok(())
        } else {
            Err(NC_E_INVALID_ARG)
        }
    }

    fn restore(&self, version: u32, state: NcCopyFromBufferOffset<'_, u8>, children: ComRef<'_, IObjectChildrenAbi>) -> Result<ComArc<IUnknown>, NcStatus> {
        self.0.restore_calls.set(self.0.restore_calls.get() + 1);
        let child_count = children.count()?;
        self.validate(version, state, child_count)?;
        let child = if child_count == 0 {
            if children.get(0).err() != Some(NC_E_OUT_OF_RANGE) {
                return Err(NC_E_INVALID_ARG);
            }
            None
        } else {
            Some(children.get(0)?)
        };
        self.0.nodes_restored.set(self.0.nodes_restored.get() + 1);
        Ok(ComArc::new(Node {
            state: state.as_slice()[0],
            child,
            observations: Rc::clone(&self.0),
        }))
    }
}

unsafe extern "C" {
    /// Calls the generated restore slot with an independent C stack borrow.
    fn nc_c_call_persistence_restore(
        factory: ComRaw<IPersistenceFactoryAbi>,
        children_id: *const neocogi_com_sdk::NcInterfaceId,
        output: *mut ComArc<IUnknown>,
    ) -> i32;

    /// Moves the two existing owners to C and transfers a restored root on success.
    fn nc_c_exercise_persistence(
        host: *const NcHostApi,
        kind: NcGuid,
        factory: NcRawSharedOwner<IPersistenceFactoryAbi>,
        root: NcRawSharedOwner<IUnknown>,
        expected: *const u8,
        expected_len: usize,
        output: *mut ComArc<IUnknown>,
    ) -> NcStatus;
}

/// C provides a complete child-list view even for a leaf. The generated restore
/// method uses that required borrow directly and returns an independently owned root.
#[test]
fn plain_c_calls_required_restore_children_slot() {
    let observations = Rc::new(Observations::default());
    let factory = ComArc::<IPersistenceFactoryAbi>::new(Factory(Rc::clone(&observations)));
    let mut output = MaybeUninit::uninit();
    // SAFETY: The factory provides its live table. The child identity is static and
    // C keeps its list live synchronously and initializes output on success.
    let passed = unsafe { nc_c_call_persistence_restore(factory.as_raw(), &IObjectChildrenAbi::INTERFACE_ID, output.as_mut_ptr()) };
    assert_eq!(passed, 1);
    assert_eq!(observations.restore_calls.get(), 1);
    // SAFETY: C succeeded and forwarded the generated slot's root owner.
    let root = unsafe { output.assume_init() };
    let node = root.query::<IPersistableAbi>().unwrap();
    assert_eq!(node.child_count().unwrap(), 0);
    assert_eq!(node.save_state().unwrap().to_vec().unwrap(), [42]);
}

/// C provides live pairs to the host, then consumes and forwards the restored ownership.
#[test]
fn plain_c_saves_and_restores_through_the_linked_host() {
    let runtime = neocogi_com_host::initialize_runtime();
    // SAFETY: The linked implementation provides permanent immutable metadata and code.
    unsafe { runtime.register_plugin_descriptor(neocogi_com_serialization::plugin_descriptor()) }.unwrap();
    let observations = Rc::new(Observations::default());
    let leaf = ComArc::new(Node {
        state: 42,
        child: None,
        observations: Rc::clone(&observations),
    });
    let root = ComArc::<IUnknown>::new(Node {
        state: 23,
        child: Some(leaf),
        observations: Rc::clone(&observations),
    });
    let factory = ComArc::<IPersistenceFactoryAbi>::new(Factory(Rc::clone(&observations)));
    let expected = neocogi_com_serialization::ncb::to_vec(&SavedObject {
        type_id: KIND.to_uuid_bytes(),
        schema_version: 1,
        state: vec![23],
        children: vec![SavedObject {
            type_id: KIND.to_uuid_bytes(),
            schema_version: 1,
            state: vec![42],
            children: Vec::new(),
        }],
    })
    .unwrap();
    let mut restored = MaybeUninit::uninit();
    // SAFETY: The linked host owns the table. C consumes the two original
    // owners and uses the document bytes and writable output synchronously.
    let result = unsafe {
        nc_c_exercise_persistence(
            neocogi_com_host::initialize_process(),
            KIND,
            factory.into_raw(),
            root.into_raw(),
            expected.as_ptr(),
            expected.len(),
            restored.as_mut_ptr(),
        )
    };
    assert_eq!(result, NC_OK);
    assert_eq!(observations.factories_dropped.get(), 1);
    assert_eq!(observations.nodes_restored.get(), 2);
    assert_eq!(observations.nodes_dropped.get(), 2);
    // SAFETY: The successful C call transfers the original complete host result.
    let root = unsafe { restored.assume_init() };
    let node = root.query::<IPersistableAbi>().unwrap();
    assert_eq!(node.save_state().unwrap().to_vec().unwrap(), [23]);
    let leaf = node.child(0).unwrap().query::<IPersistableAbi>().unwrap();
    assert_eq!(leaf.save_state().unwrap().to_vec().unwrap(), [42]);
    drop(leaf);
    drop(node);
    drop(root);
    assert_eq!(observations.nodes_dropped.get(), 4);
}
