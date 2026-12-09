//! Resource accounting shared by graph save and restore.

use neocogi_com_sdk::{NC_E_OUT_OF_RANGE, NcStatus};

/// Absolute bounds on native callback and recursive owner destruction paths.
pub(super) const MAX_OBJECT_CALL_DEPTH: usize = 48;
pub(super) const MAX_OWNING_DEPTH: usize = 48;
pub(super) const MAX_ACTIVE_DEPTH: usize = 64;
pub(super) const MAX_RELEASE_DEPTH: usize = 64;

/// Longest paths through one completed object's declared ownership.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) struct OwningPaths {
    /// Object hops, including this object's own level.
    pub(super) objects: usize,
    /// Object hops and enclosing persisted aggregate levels.
    pub(super) release: usize,
}

/// Active object's remaining bounds and greatest measured paths.
pub(super) struct OwningFrame {
    limits: OwningPaths,
    longest: OwningPaths,
}

impl OwningFrame {
    /// Admits one object before entering its provider or creating its storage.
    pub(super) fn new(limits: OwningPaths) -> Result<Self, NcStatus> {
        if limits.objects == 0 || limits.release == 0 {
            return Err(NC_E_OUT_OF_RANGE);
        }
        Ok(Self {
            limits,
            longest: OwningPaths { objects: 1, release: 1 },
        })
    }

    /// Checks a local aggregate release path even when there are no owning fields.
    pub(super) fn aggregates(&mut self, depth: usize) -> Result<(), NcStatus> {
        let release = depth.checked_add(1).ok_or(NC_E_OUT_OF_RANGE)?;
        if release > self.limits.release {
            return Err(NC_E_OUT_OF_RANGE);
        }
        self.longest.release = self.longest.release.max(release);
        Ok(())
    }

    /// Computes available owning and release levels before making an inline child call.
    pub(super) fn for_child(&self, aggregate_depth: usize) -> Result<OwningPaths, NcStatus> {
        let enclosing = aggregate_depth.checked_add(1).ok_or(NC_E_OUT_OF_RANGE)?;
        let remaining = OwningPaths {
            objects: self.limits.objects.checked_sub(1).ok_or(NC_E_OUT_OF_RANGE)?,
            release: self.limits.release.checked_sub(enclosing).ok_or(NC_E_OUT_OF_RANGE)?,
        };
        if remaining.objects == 0 || remaining.release == 0 {
            return Err(NC_E_OUT_OF_RANGE);
        }
        Ok(remaining)
    }

    /// Checks both lengths before an owning credit can reach the parent constructor.
    pub(super) fn include_child(&mut self, aggregate_depth: usize, child: OwningPaths) -> Result<(), NcStatus> {
        let available = self.for_child(aggregate_depth)?;
        if child.objects > available.objects || child.release > available.release {
            return Err(NC_E_OUT_OF_RANGE);
        }
        self.longest.objects = self.longest.objects.max(child.objects + 1);
        self.longest.release = self.longest.release.max(child.release + aggregate_depth + 1);
        Ok(())
    }

    /// Returns the lengths measured after the body completes.
    pub(super) fn finish(self) -> OwningPaths {
        self.longest
    }
}
