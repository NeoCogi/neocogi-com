//! Built-in opt-in persistence contracts shared by implementations and the runtime.
//!
//! Static constructor records and scoped reader/writer contracts are shared
//! by all codecs. The host owns the operation-local registry and graph.

#[rustfmt::skip]
mod interfaces;
pub use interfaces::*;
#[rustfmt::skip]
mod scoped;
#[doc(hidden)]
pub use scoped::{IObjectReaderVtblFor as ScopedObjectReader, IObjectWriterVtblFor as ScopedObjectWriter};

#[cfg(test)]
mod scope_tests;

/// Receiver-free constructor transferring one shared owner on success.
///
/// The provider preserves decoded owning fields, keeps the reconstructed
/// objects and weak assignments private, and creates no undeclared strong
/// links between restored objects. The host publishes the final root.
pub type NcReadArc = unsafe extern "C" fn(crate::ComRaw<IObjectReaderAbi>, *mut crate::NcRawSharedOwner<crate::IUnknown>) -> crate::NcStatus;

/// Receiver-free constructor transferring the unique boxed owner on success,
/// with the same graph privacy and ownership obligations as `NcReadArc`.
pub type NcReadBox = unsafe extern "C" fn(crate::ComRaw<IObjectReaderAbi>, *mut crate::ComRaw<crate::IUnknown>) -> crate::NcStatus;

/// One registered receiver-free reader for a class backed by shared ownership.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NcArcReadEntry {
    /// Permanent exact type info used for the constructor's result.
    pub type_info: *const crate::lifetime::NcObjectTypeInfo,
    /// Nil registers the class's current GUID. A different GUID is load-only.
    pub saved_alias: crate::NcGuid,
    /// Immutable historical schema for a changed input shape. For a load-only
    /// alias this must hash to `saved_alias`. Null selects the current shape.
    /// Keep the backing bytes live for the full registration lifetime.
    pub input_schema: *const u8,
    /// Byte count of the historical schema, zero exactly when the pointer is null.
    pub input_schema_len: usize,
    /// Required native callback. Success transfers one complete strong owner.
    pub read: Option<NcReadArc>,
}

// SAFETY: rows are immutable data. Using a pointer requires the provider's ABI contract.
unsafe impl Sync for NcArcReadEntry {}

/// One registered receiver-free reader for a class backed by exclusive ownership.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NcBoxReadEntry {
    /// Permanent exact type info used for the constructor's result.
    pub type_info: *const crate::lifetime::NcObjectTypeInfo,
    /// Nil registers the class's current GUID. A different GUID is load-only.
    pub saved_alias: crate::NcGuid,
    /// Immutable historical schema for a changed input shape. For a load-only
    /// alias this must hash to `saved_alias`. Null selects the current shape.
    /// Keep the backing bytes live for the full registration lifetime.
    pub input_schema: *const u8,
    /// Byte count of the historical schema, zero exactly when the pointer is null.
    pub input_schema_len: usize,
    /// Required native callback. Success transfers the complete unique owner.
    pub read: Option<NcReadBox>,
}

// SAFETY: rows are immutable data. Using a pointer requires the provider's ABI contract.
unsafe impl Sync for NcBoxReadEntry {}

/// Sized table published by an explicitly enrolled native provider.
#[repr(C)]
pub struct NcPersistenceConstructors {
    /// Readable bytes of this table, starting at this size word.
    pub size: usize,
    /// Exact plugin identity checked when importing a loaded provider's table.
    pub plugin_id: crate::NcGuid,
    /// Shared constructor records, readable through import. May be null for zero count.
    pub arcs: *const NcArcReadEntry,
    /// Shared constructor records readable at `arcs`.
    pub arc_count: usize,
    /// Boxed constructor records, readable through import. May be null for zero count.
    pub boxes: *const NcBoxReadEntry,
    /// Boxed constructor records readable at `boxes`.
    pub box_count: usize,
}

// SAFETY: publishing the immutable table itself grants no access to its pointees.
unsafe impl Sync for NcPersistenceConstructors {}

/// Native name of the optional receiver-free constructor getter.
pub const NC_GET_PERSISTENCE_CONSTRUCTORS_SYMBOL: &str = "nc_get_persistence_constructors";

/// Optional `nc_get_persistence_constructors` plugin export.
/// On success initializes `out` with a permanent table. The table, entries,
/// metadata and callbacks remain usable for the registration's lifetime.
pub type NcGetPersistenceConstructors = unsafe extern "C" fn(out: *mut *const NcPersistenceConstructors) -> crate::NcStatus;

/// Bounds applied to one persisted object graph.
#[derive(Clone, Copy, Debug)]
pub struct GraphLimits {
    /// Maximum entries in the document's type table.
    pub types: usize,
    /// Maximum shared definitions and inline boxes, including the root.
    pub objects: usize,
    /// Maximum objects on one owning path.
    pub object_depth: usize,
    /// Maximum owning and weak reference occurrences.
    pub references: usize,
    /// Maximum deferred assignments retained during construction.
    pub pending_weaks: usize,
    /// Maximum total UTF-8 bytes in text values per save pass or restore.
    /// This bounds decoded text even when a format compresses its input.
    pub decoded_text_bytes: usize,
}

impl Default for GraphLimits {
    fn default() -> Self {
        Self {
            types: 1024,
            objects: 65_536,
            object_depth: 48,
            references: 262_144,
            pending_weaks: 65_536,
            decoded_text_bytes: 16 * 1024 * 1024,
        }
    }
}
