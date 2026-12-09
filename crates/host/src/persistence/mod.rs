//! Caller-owned constructor registry and format-independent graph persistence.

mod constructor_registry;
mod graph_limits;
mod graph_paths;
mod graph_restore;
mod graph_save;

pub(crate) use constructor_registry::{ConstructorRegistry, RegisteredFactory};
pub(crate) use graph_limits::GraphBudget;
pub(crate) use graph_restore::{RestoredRoot, restore};
pub(crate) use graph_save::{SaveRoot, save};

/// File-local allocation identity, distinct from a concrete class's TypeId.
#[repr(transparent)]
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
struct ObjectId(neocogi_com_sdk::NcGuid);
