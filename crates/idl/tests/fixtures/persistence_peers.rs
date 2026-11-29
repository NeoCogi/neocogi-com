//! Identical providers use freshly generated or checked-in contracts without sharing declarations.
#[allow(dead_code)]
mod peer;
use neocogi_com_sdk::{com_object, ComPtr, ComRef, IUnknown, INcBytesAbi, NcBytes, NcCopyFromBufferOffset, NcGuid, NcStatus, NC_E_INVALID_ARG, NC_E_OUT_OF_RANGE};
use neocogi_com_sdk::persistence as builtin;

/// One exact initialization value passed through both interface representations.
const STATE: &[u8] = b"current persistence peer";
/// Persistent recipe identity, independent of the COM contract identities.
const KIND: NcGuid = neocogi_com_sdk::guid_from_qualified_name("test.persistence.peers");

/// Supplies the same behavior through each module's independently defined vtables.
macro_rules! provider {
    ($name:ident, $api:ident) => {
        #[com_object(interfaces($api::IObjectChildren, $api::IPersistable, $api::IPersistenceFactory))]
        /// The copied count selects a test child list independently of the leaf recipe.
        struct $name(u32);
        impl $api::IObjectChildren for $name {
            fn count(&self) -> Result<u32, NcStatus> {
                Ok(self.0)
            }
            /// Out-of-range errors remain ordinary errors after exact negotiation.
            fn get(&self, index: u32) -> Result<ComPtr<IUnknown>, NcStatus> {
                if index < self.0 { Ok(ComPtr::new(Self(0))) } else { Err(NC_E_OUT_OF_RANGE) }
            }
        }
        impl $api::IPersistable for $name {
            /// Recipe identity is application policy rather than interface identity.
            fn type_id(&self) -> Result<NcGuid, NcStatus> {
                Ok(KIND)
            }
            /// Both peers observe the same explicit initialization revision.
            fn schema_version(&self) -> Result<u32, NcStatus> {
                Ok(7)
            }
            /// Returned state owns bytes through the ordinary core buffer capability.
            fn save_state(&self) -> Result<ComPtr<INcBytesAbi>, NcStatus> {
                Ok(NcBytes::from_slice(STATE))
            }
            /// This fixture has no owned descendants.
            fn child_count(&self) -> Result<u32, NcStatus> {
                Ok(0)
            }
            /// No index can select a descendant in an empty tree.
            fn child(&self, _: u32) -> Result<ComPtr<IUnknown>, NcStatus> {
                Err(NC_E_OUT_OF_RANGE)
            }
        }
        impl $api::IPersistenceFactory for $name {
            /// Validate actual transported byte contents and copied arguments.
            fn validate(&self, version: u32, state: NcCopyFromBufferOffset<'_, u8>, children: u32) -> Result<(), NcStatus> {
                if version != 7 || state.offset() != 0 || state.as_slice() != STATE || children > 1 {
                    return Err(NC_E_INVALID_ARG);
                }
                Ok(())
            }
            /// Dispatches both presence states through the borrowed peer contract.
            fn restore(
                &self,
                version: u32,
                state: NcCopyFromBufferOffset<'_, u8>,
                children: Option<ComRef<'_, $api::IObjectChildrenAbi>>,
            ) -> Result<ComPtr<IUnknown>, NcStatus> {
                let count = children.as_ref().map_or(Ok(0), |list| list.count())?;
                self.validate(version, state, count)?;
                if let Some(list) = children {
                    if count == 0 {
                        return Err(NC_E_INVALID_ARG);
                    }
                    drop(list.get(0)?);
                }
                Ok(ComPtr::new(Self(0)))
            }
        }
    };
}
provider!(Builtin, builtin);
provider!(Fresh, peer);

/// Tests both identity negotiation and real getter/buffer/borrowed-result ABI operations.
macro_rules! exercise {
    ($provider:ident, $api:ident) => {{
        let root = ComPtr::<IUnknown>::new($provider(0));
        let children = root.query::<$api::IObjectChildrenAbi>().unwrap();
        assert_eq!(children.count().unwrap(), 0);
        assert_eq!(children.get(0).err(), Some(NC_E_OUT_OF_RANGE));
        let persistent = root.query::<$api::IPersistableAbi>().unwrap();
        assert_eq!(persistent.type_id().unwrap(), KIND);
        assert_eq!(persistent.schema_version().unwrap(), 7);
        assert_eq!(persistent.child_count().unwrap(), 0);
        assert_eq!(persistent.child(0).err(), Some(NC_E_OUT_OF_RANGE));
        use neocogi_com_sdk::ComBytesExt;
        assert_eq!(persistent.save_state().unwrap().to_vec().unwrap(), STATE);
        let factory = root.query::<$api::IPersistenceFactoryAbi>().unwrap();
        assert_eq!(factory.validate(7, NcCopyFromBufferOffset::new(0, STATE), 0), Ok(()));
        assert_eq!(factory.validate(8, NcCopyFromBufferOffset::new(0, STATE), 0), Err(NC_E_INVALID_ARG));
        let input = NcCopyFromBufferOffset::new(0, STATE);
        assert_eq!(factory.restore(7, input, Some(children.as_com_ref())).unwrap_err(), NC_E_INVALID_ARG);
        assert_eq!(children.count(), Ok(0), "rejected optional loan leaves the owner live");
        let one = ComPtr::<IUnknown>::new($provider(1)).query::<$api::IObjectChildrenAbi>().unwrap();
        for list in [None, Some(one.as_com_ref())] {
            let restored = factory.restore(7, input, list).unwrap();
            assert_eq!(restored.query::<$api::IPersistableAbi>().unwrap().schema_version().unwrap(), 7);
        }
    }};
}

/// Handles using freshly generated bindings must query every checked-in provider contract successfully.
#[test]
fn fresh_wrappers_call_builtin_providers() {
    exercise!(Builtin, peer);
}
/// Handles using checked-in bindings must likewise query and call providers implementing fresh declarations.
#[test]
fn builtin_wrappers_call_fresh_providers() {
    exercise!(Fresh, builtin);
}
