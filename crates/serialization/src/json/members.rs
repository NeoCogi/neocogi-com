//! Fallible named JSON storage. Construction and reading own the same entries.

use alloc::{string::String, vec::Vec};
use neocogi_com_sdk::{NcStatus, NC_E_OUT_OF_MEMORY};

use super::grammar::Node;

type Entry = (String, Option<Node>);

/// Runs have lengths given by the set bits of the entry count, largest first.
/// Appending a field combines the affected tail runs in the existing storage.
#[derive(Default)]
pub(super) struct PendingMembers(Vec<Entry>);

impl PendingMembers {
    /// Count of complete unique fields.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Checks a new key before admitting its value.
    pub fn contains(&self, key: &str) -> bool {
        let mut end = self.0.len();
        while end != 0 {
            let start = end - (1usize << end.trailing_zeros());
            let run = &self.0[start..end];
            if self.0[start].0.as_str() <= key && key <= self.0[end - 1].0.as_str() && run.binary_search_by(|(name, _)| name.as_str().cmp(key)).is_ok() {
                return true;
            }
            end = start;
        }
        false
    }

    /// Adds a key already checked for uniqueness or supplied by fixed framing.
    pub fn insert_unique(&mut self, name: String, value: Node) -> Result<(), NcStatus> {
        self.0.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        self.0.push((name, Some(value)));
        let end = self.0.len();
        let width = 1usize << end.trailing_zeros();
        self.0[end - width..].sort_unstable_by(|a, b| a.0.cmp(&b.0));
        Ok(())
    }

    /// Finishes lexical order in place before rendering or selecting fields.
    pub fn finish(mut self) -> Members {
        let remaining = self.0.len();
        if !remaining.is_power_of_two() {
            self.0.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        }
        Members { entries: self.0, remaining }
    }
}

/// Complete lexical members. A typed read takes a value without moving its key,
/// so nested diagnostics can refer to a field by its index in the parent.
#[derive(Debug)]
pub(super) struct Members {
    entries: Vec<Entry>,
    remaining: usize,
}

impl Members {
    /// Number of fields whose values have not been acquired.
    pub fn len(&self) -> usize {
        self.remaining
    }

    /// Whether a typed reader acquired every field.
    pub fn is_empty(&self) -> bool {
        self.remaining == 0
    }

    /// Searches the completed lexical order for a still available value.
    pub fn available(&self, key: &str) -> Option<usize> {
        let index = self.entries.binary_search_by(|(name, _)| name.as_str().cmp(key)).ok()?;
        self.entries[index].1.as_ref()?;
        Some(index)
    }

    /// Moves the node into the current reader scope and keeps its name live.
    pub fn take(&mut self, index: usize) -> Option<Node> {
        let node = self.entries.get_mut(index)?.1.take()?;
        self.remaining -= 1;
        Some(node)
    }

    /// Selects and acquires one known framing key.
    pub fn remove(&mut self, key: &str) -> Option<Node> {
        self.take(self.available(key)?)
    }

    /// Names a field at its stable position for diagnostic path rendering.
    pub fn name(&self, index: usize) -> &str {
        &self.entries[index].0
    }

    /// Iterates the remaining syntax in its canonical lexical order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Node)> {
        self.entries.iter().filter_map(|(name, node)| Some((name.as_str(), node.as_ref()?)))
    }

    /// Mutates complete member values during serializer assembly without changing keys.
    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut Node> {
        self.entries.iter_mut().filter_map(|(_, node)| node.as_mut())
    }
}
