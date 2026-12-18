//! Caller-owned constructor registry and format-independent graph persistence.

use neocogi_com_sdk::{NC_E_INVALID_ARG, NcCopyFromBufferOffset, NcStatus};

mod constructor_registry;
mod graph_limits;
mod graph_paths;
mod graph_restore;
mod graph_save;

pub(crate) use constructor_registry::ConstructorRegistry;
pub(crate) use graph_limits::GraphBudget;
pub(crate) use graph_restore::{RestoredRoot, restore};
pub(crate) use graph_save::{SaveRoot, save};

/// File-local allocation identity, distinct from a concrete class's TypeId.
#[repr(transparent)]
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
struct ObjectId(neocogi_com_sdk::NcGuid);

/// Borrows one complete text argument for the duration of a scoped graph call.
/// The buffer carries a separate logical offset, which must be zero even for
/// an empty string. Callers account for string payload limits separately.
fn checked_text(value: NcCopyFromBufferOffset<'_, u8>) -> Result<&str, NcStatus> {
    if value.offset() != 0 {
        return Err(NC_E_INVALID_ARG);
    }
    core::str::from_utf8(value.as_slice()).map_err(|_| NC_E_INVALID_ARG)
}
