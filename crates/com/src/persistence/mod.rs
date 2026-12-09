//! Saving and restoring COM object trees through caller-owned factory registries.
//!
//! Implementations opt in by implementing `IPersistable` and `ObjectFactory`.
//! The core owns their ABI identities; this module supplies the object thunks
//! used by `com_object` without introducing a dependency back into the facade.
//!
//! With `runtime`, `ObjectFactoryRegistry` and `save_object_tree` use caller-supplied `RuntimeHandle`
//! access to the host owner. Every registry retains its creation table through
//! Drop; contracts need no runtime feature or implementation dependency.
//!
//! Saving and restoring require the application to explicitly register or load
//! `nc.serialization` in the supplied host. The host requests named `ncb`, not
//! the plugin's default format. A missing plugin returns `NC_E_NOT_FOUND`;
//! there is no implicit codec fallback. Creating a registry and registering its
//! recipes remain independent of codec availability.

pub use neocogi_com::persistence::*;
#[rustfmt::skip]
mod implementations;
#[doc(hidden)]
pub use implementations::*;

#[cfg(feature = "runtime")]
mod runtime_api;
#[cfg(feature = "runtime")]
pub use runtime_api::{ObjectFactoryRegistry, restore_arc, restore_arc_with_context, restore_box, restore_box_with_context, save_arc, save_box, save_object_tree, save_object_tree_with_limits};

#[cfg(feature = "alloc")]
mod fields;
#[cfg(feature = "alloc")]
#[doc(hidden)]
pub use fields::{PersistField, __NcWeakField};

#[cfg(feature = "alloc")]
mod object_stream;
#[cfg(feature = "alloc")]
pub use object_stream::{ObjectReader, ObjectWriter, ReadObject, read_arc_for, read_box_for};
#[cfg(feature = "alloc")]
mod weak_slot;
#[cfg(feature = "alloc")]
pub use weak_slot::WeakSlot;

#[doc(hidden)]
pub mod schema;
