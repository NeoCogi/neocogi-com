//! Typed persistence for shared and boxed COM objects.
//!
//! Concrete Rust classes receive `IPersistable::write` from `com_object`.
//! Applications opt into generated construction with `restore` or implement
//! the associated `ReadObject::read` for custom setup.
//! Runtime operations accept an explicit format and constructor registry.

pub use neocogi_com::persistence::*;
#[rustfmt::skip]
mod implementations;
#[doc(hidden)]
pub use implementations::*;

#[cfg(feature = "runtime")]
mod runtime_api;
#[cfg(feature = "runtime")]
pub use runtime_api::{ObjectFactoryRegistry, restore_arc, restore_arc_with_context, restore_box, restore_box_with_context, save_arc, save_box};

#[cfg(feature = "alloc")]
mod fields;
#[cfg(feature = "alloc")]
pub use fields::PersistField;
#[cfg(feature = "alloc")]
#[doc(hidden)]
pub use fields::__NcWeakField;

#[cfg(feature = "alloc")]
mod object_stream;
#[cfg(feature = "alloc")]
pub use object_stream::{ObjectReader, ObjectWriter, ReadObject, read_arc_for, read_box_for};
#[cfg(feature = "alloc")]
mod weak_slot;
#[cfg(feature = "alloc")]
pub use weak_slot::WeakSlot;

#[cfg(all(feature = "alloc", feature = "test-support"))]
#[doc(hidden)]
pub mod test_support;

#[doc(hidden)]
pub mod schema;
