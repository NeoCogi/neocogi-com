//! Built-in opt-in persistence contracts shared by implementations and the runtime.
//!
//! Interface identity, vtable layouts and wrappers require no allocation. Owned
//! initialization records are enabled with `alloc`; no runtime implementation
//! or process registry is linked by depending on these contracts.

#[rustfmt::skip]
mod interfaces;
pub use interfaces::*;
#[rustfmt::skip]
mod scoped;
#[doc(hidden)]
pub use scoped::{IObjectReaderVtblFor as ScopedObjectReader, IObjectWriterVtblFor as ScopedObjectWriter};

#[cfg(feature = "alloc")]
mod saved_object;
#[cfg(test)]
mod scope_tests;
#[cfg(feature = "alloc")]
pub use saved_object::{Limits, SavedObject, LeafSize};
#[cfg(feature = "alloc")]
#[doc(hidden)]
pub use saved_object::{RestoreDocument, RestoreNode};

/// Receiver-free constructor transferring one shared owner on success.
pub type NcReadArc = unsafe extern "C" fn(crate::ComRaw<IObjectReaderAbi>, *mut crate::NcRawSharedOwner<crate::IUnknown>) -> crate::NcStatus;

/// Receiver-free constructor transferring the unique boxed owner on success.
pub type NcReadBox = unsafe extern "C" fn(crate::ComRaw<IObjectReaderAbi>, *mut crate::ComRaw<crate::IUnknown>) -> crate::NcStatus;
