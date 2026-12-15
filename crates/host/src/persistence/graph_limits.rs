//! Session-wide checked charges for the graph and codec frames.

use neocogi_com_sdk::{NC_E_OUT_OF_RANGE, NcStatus};
use neocogi_com_sdk::persistence::GraphLimits;
use neocogi_com_sdk::serialization::Limits;
use super::graph_paths::{MAX_ACTIVE_DEPTH, MAX_OBJECT_CALL_DEPTH, MAX_OWNING_DEPTH, MAX_RELEASE_DEPTH, OwningPaths};

/// Counters owned by a single discovery, emission or restore run.
pub(crate) struct GraphBudget {
    pub(crate) codec: Limits,
    pub(super) limits: GraphLimits,
    objects: usize,
    references: usize,
    pending_weaks: usize,
    /// Total logical UTF-8 payload across every object and field in this pass.
    text_bytes: usize,
    values: usize,
    providers: usize,
    active_depth: usize,
    value_depth: usize,
}

impl GraphBudget {
    /// Clamps codec nesting before a native codec creates its session.
    pub(crate) fn new(mut codec: Limits, limits: GraphLimits) -> Self {
        codec.depth = codec.depth.min(MAX_ACTIVE_DEPTH);
        codec.elements = codec.elements.min(u32::MAX as usize);
        Self {
            codec,
            limits,
            objects: 0,
            references: 0,
            pending_weaks: 0,
            text_bytes: 0,
            values: 0,
            providers: 0,
            active_depth: 0,
            value_depth: 0,
        }
    }

    /// Requires at least one class and one owning object before opening a format.
    pub(crate) fn check_root(&self) -> Result<(), NcStatus> {
        if self.limits.types == 0 || self.limits.objects == 0 || self.limits.object_depth == 0 || self.codec.depth == 0 {
            return Err(NC_E_OUT_OF_RANGE);
        }
        Ok(())
    }

    /// Gives one independent shared definition or the root its full path allowance.
    pub(super) fn paths(&self) -> OwningPaths {
        OwningPaths {
            objects: self.limits.object_depth.min(MAX_OWNING_DEPTH),
            release: MAX_RELEASE_DEPTH,
        }
    }

    /// Admits an announced count before reserving or exposing its children.
    /// Envelope callers pass the known minimum levels for their element types.
    pub(super) fn container(&self, count: usize, values_per_item: usize, child_levels: usize) -> Result<(), NcStatus> {
        if count > self.codec.elements
            || count
                .checked_mul(values_per_item)
                .is_none_or(|minimum| minimum > self.codec.values - self.values)
            || (count != 0 && (child_levels > self.codec.depth - self.value_depth || child_levels > MAX_ACTIVE_DEPTH - self.active_depth))
        {
            Err(NC_E_OUT_OF_RANGE)
        } else {
            Ok(())
        }
    }

    pub(super) fn object(&mut self) -> Result<(), NcStatus> {
        charge(&mut self.objects, self.limits.objects)
    }

    /// Reserves the shared definitions and any required boxed root together.
    pub(super) fn reserve_objects(&mut self, count: usize) -> Result<(), NcStatus> {
        if count > self.limits.objects - self.objects {
            return Err(NC_E_OUT_OF_RANGE);
        }
        self.objects += count;
        Ok(())
    }
    pub(super) fn reference(&mut self) -> Result<(), NcStatus> {
        charge(&mut self.references, self.limits.references)
    }
    pub(super) fn weak(&mut self) -> Result<(), NcStatus> {
        charge(&mut self.pending_weaks, self.limits.pending_weaks)
    }
    /// Bound decoded storage independently of compact format framing. Names
    /// come from the class schema and do not count as application text.
    pub(super) fn text(&mut self, len: usize) -> Result<(), NcStatus> {
        if len > self.codec.bytes || len > self.limits.decoded_text_bytes - self.text_bytes {
            return Err(NC_E_OUT_OF_RANGE);
        }
        self.text_bytes += len;
        Ok(())
    }
    pub(super) fn value(&mut self) -> Result<(), NcStatus> {
        self.reserve_values(1)
    }

    /// Charges a fixed number of values before claiming the associated storage.
    pub(super) fn reserve_values(&mut self, count: usize) -> Result<(), NcStatus> {
        if count > self.codec.values - self.values {
            return Err(NC_E_OUT_OF_RANGE);
        }
        self.values += count;
        Ok(())
    }

    /// Charges both kinds of stack depth before entering a provider.
    pub(super) fn enter_provider(&mut self) -> Result<(), NcStatus> {
        if self.active_depth >= MAX_ACTIVE_DEPTH {
            return Err(NC_E_OUT_OF_RANGE);
        }
        charge(&mut self.providers, self.limits.object_depth.min(MAX_OBJECT_CALL_DEPTH))?;
        self.active_depth += 1;
        Ok(())
    }
    pub(super) fn leave_provider(&mut self) {
        self.providers -= 1;
        self.active_depth -= 1;
    }

    /// Charges one active provider value scope and its logical value count.
    pub(super) fn enter_value(&mut self) -> Result<(), NcStatus> {
        if self.active_depth >= MAX_ACTIVE_DEPTH || self.value_depth >= self.codec.depth {
            return Err(NC_E_OUT_OF_RANGE);
        }
        self.value()?;
        self.active_depth += 1;
        self.value_depth += 1;
        Ok(())
    }
    pub(super) fn leave_value(&mut self) {
        self.active_depth -= 1;
        self.value_depth -= 1;
    }

    /// Records an open writer container. Discovery accounts for wire depth
    /// separately because a child Arc begins a separate wire definition.
    pub(super) fn enter_write_level(&mut self) -> Result<(), NcStatus> {
        if self.active_depth >= MAX_ACTIVE_DEPTH {
            return Err(NC_E_OUT_OF_RANGE);
        }
        self.value()?;
        self.active_depth += 1;
        Ok(())
    }

    /// Completes an open writer container.
    pub(super) fn leave_write_level(&mut self) {
        self.active_depth -= 1;
    }

    /// Accounts for the host's open envelope frames while a writer runs.
    pub(super) fn enter_write_envelope(&mut self, levels: usize) -> Result<(), NcStatus> {
        if levels > MAX_ACTIVE_DEPTH - self.active_depth {
            return Err(NC_E_OUT_OF_RANGE);
        }
        self.active_depth += levels;
        Ok(())
    }

    /// Releases the envelope frames after their body returns.
    pub(super) fn leave_write_envelope(&mut self, levels: usize) {
        self.active_depth -= levels;
    }
}

/// Charges one use without wrapping a permissive usize ceiling.
fn charge(count: &mut usize, limit: usize) -> Result<(), NcStatus> {
    if *count >= limit {
        return Err(NC_E_OUT_OF_RANGE);
    }
    *count += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn announced_children_must_fit_before_the_count_is_exposed() {
        let mut budget = GraphBudget::new(Limits { depth: 3, ..Limits::default() }, GraphLimits::default());
        budget.enter_value().unwrap();
        budget.enter_value().unwrap();
        assert_eq!(budget.container(1, 17, 2), Err(NC_E_OUT_OF_RANGE));
        assert_eq!(budget.container(1, 1, 1), Ok(()));
        budget.enter_value().unwrap();
        assert_eq!(budget.container(0, 1, 1), Ok(()));
        assert_eq!(budget.container(1, 1, 1), Err(NC_E_OUT_OF_RANGE));
    }
}
