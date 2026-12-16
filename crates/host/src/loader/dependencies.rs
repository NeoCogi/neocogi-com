//! Ranked plugin dependencies shared by inspected plans and live batches.
//!
//! The caller assigns ranks in its tie-break order and bounds their number by
//! the Core plugin limit before constructing the matrix. Each row belongs to
//! one prerequisite. Its set bits identify the plugins waiting on it.

use std::collections::TryReserveError;

use neocogi_com::NC_COM_MAX_PLUGINS;

/// Each rank occupies one bit. Rows start on word boundaries.
const WORD_BITS: usize = u64::BITS as usize;

/// Sets a rank in one row and reports whether it was previously absent.
fn insert(words: &mut [u64], rank: usize) -> bool {
    let word = &mut words[rank / WORD_BITS];
    let mask = 1 << (rank % WORD_BITS);
    let fresh = *word & mask == 0;
    *word |= mask;
    fresh
}

/// Removes the lowest rank in a word, accounting for its position in the row.
fn take_first(index: usize, word: &mut u64) -> Option<usize> {
    if *word == 0 {
        return None;
    }
    let rank = index * WORD_BITS + word.trailing_zeros() as usize;
    *word &= *word - 1;
    Some(rank)
}

/// Plugins with no outstanding prerequisites. The lowest available rank wins.
pub(super) struct ReadyPlugins {
    /// A single bounded row covers the complete catalog without allocation.
    words: [u64; NC_COM_MAX_PLUGINS.div_ceil(WORD_BITS)],
}

impl ReadyPlugins {
    /// Starts with no ready plugins.
    pub(super) fn new() -> Self {
        Self {
            words: [0; NC_COM_MAX_PLUGINS.div_ceil(WORD_BITS)],
        }
    }

    /// Marks a plugin ready once all its prerequisites have been satisfied.
    pub(super) fn insert(&mut self, rank: usize) {
        insert(&mut self.words, rank);
    }

    /// Reconsiders low ranks on every call because a later rank can unlock them.
    pub(super) fn pop_first(&mut self) -> Option<usize> {
        self.words.iter_mut().enumerate().find_map(|(index, word)| take_first(index, word))
    }
}

/// Reverse adjacency for the selected plugins, indexed by prerequisite rank.
pub(super) struct DependencyMatrix {
    /// All rows in rank order. Unused high bits in each last word stay zero.
    words: Vec<u64>,
    /// Number of words per row, zero for an empty selection.
    stride: usize,
}

impl DependencyMatrix {
    /// Computes the row width and total word count from the actual selection.
    /// Both planners have already bounded the number of distinct ranks.
    fn dimensions(count: usize) -> (usize, usize) {
        debug_assert!(count <= NC_COM_MAX_PLUGINS);
        let stride = count.div_ceil(WORD_BITS);
        (stride, count * stride)
    }

    /// Creates the inspected planner's matrix with the same allocation policy
    /// as its result vector.
    pub(super) fn new(count: usize) -> Self {
        let (stride, len) = Self::dimensions(count);
        Self { words: vec![0; len], stride }
    }

    /// Reserves the complete live batch matrix before the catalog can change.
    pub(super) fn try_new(count: usize) -> Result<Self, TryReserveError> {
        let (stride, len) = Self::dimensions(count);
        let mut words = Vec::new();
        words.try_reserve_exact(len)?;
        words.resize(len, 0);
        Ok(Self { words, stride })
    }

    /// Records an edge. Only a new bit adds to the dependent's prerequisite count.
    pub(super) fn insert(&mut self, prerequisite: usize, dependent: usize) -> bool {
        let start = prerequisite * self.stride;
        insert(&mut self.words[start..start + self.stride], dependent)
    }

    /// Scans the row once in rank order, clearing set bits in a local copy.
    pub(super) fn dependents(&self, prerequisite: usize) -> impl Iterator<Item = usize> + '_ {
        let start = prerequisite * self.stride;
        self.words[start..start + self.stride]
            .iter()
            .copied()
            .enumerate()
            .flat_map(|(index, mut word)| std::iter::from_fn(move || take_first(index, &mut word)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both allocation paths pack each row independently, including its last partial word.
    #[test]
    fn rows_cover_only_the_selected_ranks_and_do_not_overlap() {
        let max = NC_COM_MAX_PLUGINS;
        for n in [0, 1, 63, 64, 65, max - 1, max].into_iter().filter(|&n| n <= max) {
            for mut edges in [DependencyMatrix::new(n), DependencyMatrix::try_new(n).unwrap()] {
                assert_eq!(edges.words.len(), n * n.div_ceil(64));
                if n == 0 {
                    assert_eq!(edges.words.capacity(), 0);
                    continue;
                }
                for dependent in (0..n).rev() {
                    assert!(edges.insert(n - 1, dependent));
                    assert!(!edges.insert(n - 1, dependent));
                }
                assert!(edges.dependents(n - 1).eq(0..n));
                if n > 1 {
                    assert!(edges.dependents(n - 2).next().is_none());
                    assert!(edges.insert(n - 2, n - 1));
                    assert!(edges.dependents(n - 2).eq([n - 1]));
                    assert!(edges.dependents(n - 1).eq(0..n));
                }
            }
        }
    }
}
