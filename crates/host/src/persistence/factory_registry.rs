//! Caller-owned recipe registration and two-pass object reconstruction.

use std::collections::BTreeMap;
use neocogi_com_sdk::{ComArc, IUnknown, NcCopyFromBufferOffset, NcGuid, NcStatus, NC_E_INVALID_ARG, NC_E_NOT_FOUND, NC_E_OUT_OF_MEMORY};
use neocogi_com_sdk::persistence::{IPersistenceFactoryAbi, Limits, RestoreDocument, RestoreNode};

/// An explicit set of context-bound factories selected by the application.
#[derive(Default)]
pub(crate) struct FactoryRegistry {
    /// Recipe identity maps to one provider; replacement is never implicit.
    factories: BTreeMap<[u8; 16], ComArc<IPersistenceFactoryAbi>>,
}
impl FactoryRegistry {
    /// Creates an empty loader with no dynamically discovered providers.
    pub(crate) fn new() -> Self {
        Self::default()
    }
    /// Registers one recipe exactly once; duplicate IDs preserve the prior entry.
    pub(crate) fn register(&mut self, id: NcGuid, factory: ComArc<IPersistenceFactoryAbi>) -> Result<(), NcStatus> {
        // Entry matching prevents replacement and releases rejected factory owners.
        match self.factories.entry(id.to_uuid_bytes()) {
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(factory);
                Ok(())
            }
            std::collections::btree_map::Entry::Occupied(_) => Err(NC_E_INVALID_ARG),
        }
    }
    /// Uses bounded decoding and preflight before invoking any constructors.
    pub(crate) fn restore_object_tree_with_limits(&self, bytes: &[u8], limits: Limits) -> Result<ComArc<IUnknown>, NcStatus> {
        let codec = super::ncb_format(limits.binary)?;
        let source = codec.format.deserializer(bytes).map_err(|_| NC_E_INVALID_ARG)?;
        let document = RestoreDocument::decode(source, limits)?;
        // The exclusive reader has finished and dropped. The format and its
        // provider remain live through both factory passes.
        // Complete preflight must succeed before the first constructor runs.
        for record in document.records() {
            self.validate(record)?;
        }
        self.construct(&document)
    }
    /// Preflight traverses the complete tree, including children of known parents.
    fn validate(&self, record: &RestoreNode) -> Result<(), NcStatus> {
        // Providers inspect immutable initialization state; they must not publish
        // resources during validation. Their constructor validates again on direct use.
        let factory = self.factories.get(&record.type_id).ok_or(NC_E_NOT_FOUND)?;
        factory.validate(record.schema_version, NcCopyFromBufferOffset::new(0, &record.state), record.child_count)
    }
    /// Children are ordinary owning COM references until the parent adopts them.
    fn construct(&self, document: &RestoreDocument) -> Result<ComArc<IUnknown>, NcStatus> {
        let mut records = document.records();
        let mut parents = Vec::new();
        let mut current = BuildFrame::new(records.next().expect("a restore document has a root"));
        let result = (|| loop {
            if current.remaining_children != 0 {
                current.remaining_children -= 1;
                parents.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
                parents.push(current);
                current = BuildFrame::new(records.next().expect("decoded child counts match their records"));
                continue;
            }

            let child = current.complete(self)?;
            let Some(parent) = parents.pop() else {
                return Ok(child);
            };
            current = parent;
            current.children.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
            current.children.push(child);
        })();
        // The current frame and any unappended child have already dropped.
        // Unwind the remaining parents from the failed branch to the root.
        while parents.pop().is_some() {}
        result
    }
}

struct BuildFrame<'a> {
    node: &'a RestoreNode,
    remaining_children: u32,
    children: Vec<ComArc<IUnknown>>,
}

impl<'a> BuildFrame<'a> {
    fn new(node: &'a RestoreNode) -> Self {
        Self {
            node,
            remaining_children: node.child_count,
            children: Vec::new(),
        }
    }

    fn complete(self, registry: &FactoryRegistry) -> Result<ComArc<IUnknown>, NcStatus> {
        let children = if self.children.is_empty() {
            None
        } else {
            Some(super::children::create(self.children)?)
        };
        registry.factories.get(&self.node.type_id).ok_or(NC_E_NOT_FOUND)?.restore(
            self.node.schema_version,
            NcCopyFromBufferOffset::new(0, &self.node.state),
            children.as_ref().map(ComArc::as_com_ref),
        )
    }
}

#[cfg(test)]
#[test]
fn build_allocation_layout_matches_integration_probe() {
    use core::alloc::Layout;

    assert_eq!(Layout::new::<BuildFrame<'_>>(), Layout::new::<(&RestoreNode, u32, Vec<ComArc<IUnknown>>)>());
}
