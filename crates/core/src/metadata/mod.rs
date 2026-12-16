//! Interface identities, plugin metadata and validation of names and paths.
//! Generated bindings supply complete interface signatures for comparison.

mod contract;
mod descriptor;
mod interface_table;
mod rust_path;
#[cfg(feature = "alloc")]
mod signature;
mod text;

pub use contract::*;
pub use descriptor::*;
pub use interface_table::*;
pub use rust_path::*;
#[cfg(feature = "alloc")]
pub use signature::format_abi_signature;
pub use text::*;
