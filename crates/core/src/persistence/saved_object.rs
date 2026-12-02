//! Portable initialization values, independent of runtime allocation ownership.

use alloc::vec::Vec;
use crate::{serialization, ComBox, ComDeserialize, ComSerialize, NC_E_INVALID_ARG, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE, NcStatus};
use serialization::{Deserializer, Serializer};

/// Recipe, initialization bytes, and child records needed to rebuild one object.
///
/// Authoring tools can construct this value and serialize it without a runtime.
/// Serializes as four positional values in NCB-v1 order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedObject {
    /// Recipe UUID in canonical byte order, independent of object identity.
    pub type_id: [u8; 16],
    /// Implementation-owned persistent schema revision.
    pub schema_version: u32,
    /// Explicit initialization bytes, excluding process-local resources.
    pub state: Vec<u8>,
    /// Owned children in the order expected by the parent's factory.
    pub children: Vec<SavedObject>,
}

impl SavedObject {
    /// Number of positional values in an object record.
    const FIELD_COUNT: usize = 4;
    /// Number of bytes in the canonical recipe UUID.
    const RECIPE_ID_LEN: usize = 16;
    /// Creates a virtual leaf value for format-specific measurement before allocating state.
    /// UUID/revision contents have fixed widths, so zero placeholders give the
    /// exact shape for any recipe. State remains a sequence of byte values; it
    /// consumes the same element/value budgets as an actual `Vec<u8>`. This helper
    /// covers only records with no persistent children, not arbitrary trees.
    pub fn leaf_size(state_bytes: usize) -> LeafSize {
        LeafSize { state_bytes }
    }

    /// Opens the object and recipe UUID sequences before acquiring live data.
    #[doc(hidden)]
    pub fn begin_write(writer: &mut Serializer<'_>) -> Result<(), NcStatus> {
        writer.begin_sequence(Self::FIELD_COUNT)?;
        writer.begin_sequence(Self::RECIPE_ID_LEN)
    }

    /// Writes the recipe, version and state, then opens the ordered child list.
    #[doc(hidden)]
    pub fn write_fields(
        writer: &mut Serializer<'_>,
        type_id: &[u8; Self::RECIPE_ID_LEN],
        schema_version: u32,
        write_state: impl FnOnce(&mut Serializer<'_>) -> Result<(), NcStatus>,
        child_count: usize,
    ) -> Result<(), NcStatus> {
        for &byte in type_id {
            writer.serialize_u8(byte)?;
        }
        writer.end_sequence()?;
        writer.serialize_u32(schema_version)?;
        write_state(writer)?;
        writer.begin_sequence(child_count)
    }

    /// Completes the child list and its enclosing object record.
    #[doc(hidden)]
    pub fn end_write(writer: &mut Serializer<'_>) -> Result<(), NcStatus> {
        writer.end_sequence()?;
        writer.end_sequence()
    }

    /// Uses the same writer as the live tree for owned values and measurements.
    fn serialize_fields<T: ComSerialize + ?Sized>(
        writer: &mut Serializer<'_>,
        type_id: &[u8; Self::RECIPE_ID_LEN],
        schema_version: u32,
        state: &T,
        children: &[Self],
    ) -> Result<(), crate::NcStatus> {
        Self::begin_write(writer)?;
        Self::write_fields(writer, type_id, schema_version, |writer| state.com_serialize(writer), children.len())?;
        for child in children {
            child.com_serialize(writer)?;
        }
        Self::end_write(writer)
    }
}

impl ComSerialize for SavedObject {
    /// Preserves the positional schema and exact field order used before relocation.
    fn com_serialize(&self, serializer: &mut crate::serialization::Serializer<'_>) -> Result<(), crate::NcStatus> {
        Self::serialize_fields(serializer, &self.type_id, self.schema_version, &self.state, &self.children)
    }
}

/// Counting-only leaf record; no placeholder byte allocation accompanies its length.
pub struct LeafSize {
    /// Number of state bytes which will become individual sequence values.
    state_bytes: usize,
}
impl ComSerialize for LeafSize {
    /// Uses the same envelope fields as a real owned record with empty children.
    fn com_serialize(&self, serializer: &mut crate::serialization::Serializer<'_>) -> Result<(), crate::NcStatus> {
        SavedObject::serialize_fields(serializer, &[0; 16], 0, &ByteCount(self.state_bytes), &[])
    }
}

/// A virtual sequence used only for measurement; byte contents cannot affect NCB size.
struct ByteCount(usize);
impl ComSerialize for ByteCount {
    /// Collection admission happens before visiting any elements, exactly as for
    /// Vec<u8>. Each zero still consumes one scalar value: this is not a blob.
    fn com_serialize(&self, serializer: &mut crate::serialization::Serializer<'_>) -> Result<(), crate::NcStatus> {
        serializer.begin_sequence(self.0)?;
        for _ in 0..self.0 {
            serializer.serialize_u8(0)?;
        }
        serializer.end_sequence()
    }
}

impl ComDeserialize for SavedObject {
    /// Authoring tools use the selected format's binary limits alone.
    fn com_deserialize(reader: &mut Deserializer<'_>) -> Result<Self, NcStatus> {
        reader.sequence(|fields| {
            if fields.remaining() != Self::FIELD_COUNT {
                return Err(fields.error("invalid sequence length"));
            }
            let type_id = fields.read_next()?.ok_or(NC_E_INVALID_ARG)?;
            let schema_version = fields.read_next()?.ok_or(NC_E_INVALID_ARG)?;
            let state = fields.read_next()?.ok_or(NC_E_INVALID_ARG)?;
            let children = fields.read_next()?.ok_or(NC_E_INVALID_ARG)?;
            Ok(Self { type_id, schema_version, state, children })
        })
    }
}

/// Flat initialization records read by the host's two restore passes.
#[doc(hidden)]
pub struct RestoreDocument {
    root: RestoreNode,
    descendants: Vec<IndexedRecord>,
}

/// Recipe and admitted child count in a restore document's preorder view.
#[doc(hidden)]
pub struct RestoreNode {
    pub type_id: [u8; 16],
    pub schema_version: u32,
    pub state: Vec<u8>,
    pub child_count: u32,
}

struct IndexedRecord {
    /// Destination in the descendant vector after all scopes have closed.
    preorder: usize,
    node: RestoreNode,
}

struct DecodeFrame {
    node: RestoreNode,
    /// The root lives separately from descendants and has no ordinal.
    preorder: Option<usize>,
    remaining_children: u32,
}

impl RestoreDocument {
    /// Reads a complete document and releases its exclusive format source.
    pub fn decode(mut source: ComBox<serialization::IDeserializerAbi>, limits: Limits) -> Result<Self, NcStatus> {
        let mut reader = Deserializer::for_restore(source.as_com_mut(), limits.binary);
        let mut budget = RestoreBudget {
            remaining: limits.objects,
            depth: limits.depth,
            rejected: None,
        };
        let mut document = Self::read(&mut reader, &mut budget).map_err(|_| budget.rejected.unwrap_or(NC_E_INVALID_ARG))?;
        drop(source);

        // Each swap sends one postorder entry to its unique preorder slot.
        for i in 0..document.descendants.len() {
            while document.descendants[i].preorder != i {
                let destination = document.descendants[i].preorder;
                document.descendants.swap(i, destination);
            }
        }
        Ok(document)
    }

    /// Provides the same parent-first, left-to-right view for both host passes.
    pub fn records(&self) -> impl Iterator<Item = &RestoreNode> {
        core::iter::once(&self.root).chain(self.descendants.iter().map(|record| &record.node))
    }

    fn read(reader: &mut Deserializer<'_>, budget: &mut RestoreBudget) -> Result<Self, NcStatus> {
        let mut parents = Vec::new();
        let mut descendants = Vec::new();
        let mut next_preorder = 0;
        let mut current = DecodeFrame::open(reader, budget, None, 0)?;
        loop {
            if current.remaining_children != 0 {
                current.remaining_children -= 1;
                parents.try_reserve(1).map_err(|_| budget.reject(NC_E_OUT_OF_MEMORY))?;
                parents.push(current);
                current = DecodeFrame::open(reader, budget, Some(next_preorder), parents.len())?;
                next_preorder += 1;
                continue;
            }

            reader.end_sequence()?;
            reader.leave_value()?;
            reader.end_sequence()?;
            reader.leave_value()?;
            let Some(preorder) = current.preorder else {
                reader.finish()?;
                return Ok(Self { root: current.node, descendants });
            };
            descendants.try_reserve(1).map_err(|_| budget.reject(NC_E_OUT_OF_MEMORY))?;
            descendants.push(IndexedRecord { preorder, node: current.node });
            current = parents.pop().expect("a descendant has an open parent");
        }
    }
}

impl DecodeFrame {
    fn open(reader: &mut Deserializer<'_>, budget: &mut RestoreBudget, preorder: Option<usize>, parent_depth: usize) -> Result<Self, NcStatus> {
        reader.enter_value()?;
        if reader.begin_sequence()? != SavedObject::FIELD_COUNT {
            return Err(reader.error("invalid sequence length"));
        }
        if preorder.is_none() {
            budget.charge(1, 0)?;
        }
        let type_id = reader.read()?;
        let schema_version = reader.read()?;
        let state = reader.value(|reader| reader.sequence(|sequence| sequence.read_vec(|| budget.reject(NC_E_OUT_OF_MEMORY))))?;
        reader.enter_value()?;
        let child_count = reader.begin_sequence()?;
        budget.charge(child_count, parent_depth + 1)?;
        // The admitted sequence count came from the implementation's u32 output.
        let child_count = child_count as u32;
        Ok(Self {
            node: RestoreNode {
                type_id,
                schema_version,
                state,
                child_count,
            },
            preorder,
            remaining_children: child_count,
        })
    }
}

/// One restore operation's allowance for decoded and already declared object slots.
struct RestoreBudget {
    /// Unclaimed slots after accounting for every admitted child count.
    remaining: usize,
    /// Maximum number of object records on one root-to-leaf path.
    depth: usize,
    /// A local rejection whose status must survive the codec error translation.
    rejected: Option<NcStatus>,
}

impl RestoreBudget {
    /// Applies the budget after binary count admission, before entering the next level.
    fn charge(&mut self, count: usize, parent_depth: usize) -> Result<(), NcStatus> {
        if count != 0 && (count > self.remaining || parent_depth >= self.depth) {
            return Err(self.reject(NC_E_OUT_OF_RANGE));
        }
        self.remaining -= count;
        Ok(())
    }

    /// Preserves the host failure separately from any selected implementation status.
    fn reject(&mut self, status: NcStatus) -> NcStatus {
        self.rejected = Some(status);
        status
    }
}

#[cfg(test)]
#[test]
fn restore_allocation_layouts_match_integration_probes() {
    use core::alloc::Layout;

    assert_eq!(Layout::new::<IndexedRecord>(), Layout::new::<(usize, RestoreNode)>());
    assert_eq!(Layout::new::<DecodeFrame>(), Layout::new::<(RestoreNode, Option<usize>, u32)>());
}

/// Resource limits for saving and restoring object trees.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Binary encoding/decoding budget, including state bytes and value counts.
    pub binary: serialization::Limits,
    /// Maximum object count across the complete tree.
    pub objects: usize,
    /// Maximum objects along one root-to-leaf path.
    pub depth: usize,
}

impl Default for Limits {
    /// Retains the previous persistence limits for ordinary initialization trees.
    fn default() -> Self {
        Self {
            binary: serialization::Limits::default(),
            objects: 4096,
            depth: 48,
        }
    }
}
