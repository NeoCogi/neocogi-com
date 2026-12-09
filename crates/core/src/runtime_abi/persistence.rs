//! Caller-scoped persistence operations supplied by the host runtime.
//!
//! Contexts belong to their creating runtime and thread. Foreign callers must
//! keep them alive for each call, exclusively borrow them for registration and
//! destruction. Save and restore hold a shared context borrow through the entire
//! synchronous call, including codec, provider and byte-sink callbacks.
//! No Rust container layout or allocator ownership crosses this boundary.

use core::ffi::c_void;
use crate::{ComRaw, NcRawBoxedBorrow, NcRawSharedBorrow, NcRawSharedOwner, persistence::{GraphLimits, IPersistableAbi}, serialization::{ISerializationFormatAbi, Limits as FormatLimits}};
use crate::{IUnknown, NcGuid, NcPluginApi, NcPluginRegistration, NcStatus, lifetime::NcObjectTypeInfo, persistence::{NcPersistenceConstructors, NcReadArc, NcReadBox}};

/// Opaque, runtime-owned constructor registry; callers may only pass its pointer back.
#[repr(C)]
pub struct NcPersistenceContext {
    /// Prevents consumers from inspecting or constructing runtime storage.
    _private: [u8; 0],
}

/// Fixed C representation of the complete persistence resource policy.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct NcPersistenceLimits {
    /// Maximum encoded document bytes, including framing.
    pub bytes: usize,
    /// Maximum codec elements or fields in an individual container.
    pub elements: usize,
    /// Maximum codec value/container nesting.
    pub value_depth: usize,
    /// Maximum total encoded or decoded codec values.
    pub values: usize,
    /// Maximum objects across the complete object graph.
    pub objects: usize,
    /// Maximum objects along one ownership path.
    pub object_depth: usize,
    /// Maximum saved type GUIDs in a graph document.
    pub types: usize,
    /// Maximum shared and weak reference occurrences.
    pub references: usize,
    /// Maximum weak assignments retained during graph restore.
    pub pending_weaks: usize,
}

impl NcPersistenceLimits {
    /// Copies the selected format limits and graph limits into their native representation.
    pub const fn for_graph(codec: FormatLimits, graph: GraphLimits) -> Self {
        Self { bytes: codec.bytes, elements: codec.elements, value_depth: codec.depth, values: codec.values,
            objects: graph.objects, object_depth: graph.object_depth, types: graph.types, references: graph.references, pending_weaks: graph.pending_weaks }
    }

    /// Returns the codec portion of the native operation's limits.
    pub const fn codec(self) -> FormatLimits {
        FormatLimits { bytes: self.bytes, elements: self.elements, depth: self.value_depth, values: self.values }
    }

    /// Returns the typed graph portion of the native operation's limits.
    pub const fn graph(self) -> GraphLimits {
        GraphLimits { types: self.types, objects: self.objects, object_depth: self.object_depth,
            references: self.references, pending_weaks: self.pending_weaks }
    }
}

/// Receives one complete saved document synchronously after successful encoding.
///
/// The byte range is borrowed until this callback returns. The callback may copy
/// it into its own allocator, must not unwind, and returns a failure status if
/// it cannot accept the document. The runtime calls it once after successful
/// encoding and output copy and never retains `user_data`.
pub type NcPersistenceWriteBytes = unsafe extern "C" fn(user_data: *mut c_void, bytes: *const u8, len: usize) -> NcStatus;

/// Size-prefixed persistence table admitted through the host API description.
///
/// The host bundle supplies the native ABI version and admission checks this
/// table's size. The caller supplies the host table's backing and lifetime
/// guarantees and the exact borrowed format for each save or restore call.
/// Failures leave previously registered constructors intact. The caller may
/// retry operations after resolving the error.
#[repr(C)]
pub struct NcPersistenceApi {
    /// Available table bytes, including this prefix.
    pub size: usize,
    /// Creates one empty, thread-local context; `out` must be writable.
    /// Failure clears the output. Successful ownership ends at `destroy_context`.
    /// Does not require or register a serialization plugin.
    pub create_context: unsafe extern "C" fn(out: *mut *mut NcPersistenceContext) -> NcStatus,
    /// Frees the caller's constructor context in its own runtime.
    /// Null is accepted; non-null must be exclusively owned with no active calls.
    pub destroy_context: unsafe extern "C" fn(context: *mut NcPersistenceContext),
    /// Registers one shared class reader. Registration borrows its exact type info
    /// and callback for the registry's lifetime. A different nonnil GUID is load-only.
    pub register_arc: unsafe extern "C" fn(*mut NcPersistenceContext, *const NcObjectTypeInfo, NcGuid, Option<NcReadArc>) -> NcStatus,
    /// Registers one exclusive class reader under the same admission contract.
    pub register_box: unsafe extern "C" fn(*mut NcPersistenceContext, *const NcObjectTypeInfo, NcGuid, Option<NcReadBox>) -> NcStatus,
    /// Admits a linked provider's full static table atomically. The caller supplies
    /// readable table storage, exact native type info and permanent callback code.
    pub import_static: unsafe extern "C" fn(*mut NcPersistenceContext, *const NcPersistenceConstructors) -> NcStatus,
    /// Restores a graph using the borrowed format factory. The optional
    /// construction capability is absent when both words are null. On success
    /// transfers one exact shared owner into the writable output. The format,
    /// registry, context and document remain live through the synchronous call.
    pub restore_arc: unsafe extern "C" fn(
        *const NcPersistenceContext, NcRawSharedBorrow<ISerializationFormatAbi>, NcRawSharedBorrow<IUnknown>,
        *const u8, usize, NcPersistenceLimits, *mut NcRawSharedOwner<IUnknown>,
    ) -> NcStatus,
    /// Same restore contract, transferring the unique boxed owner on success.
    pub restore_box: unsafe extern "C" fn(
        *const NcPersistenceContext, NcRawSharedBorrow<ISerializationFormatAbi>, NcRawSharedBorrow<IUnknown>,
        *const u8, usize, NcPersistenceLimits, *mut ComRaw<IUnknown>,
    ) -> NcStatus,
    /// Saves a graph rooted at the exact borrowed shared owner. The caller
    /// keeps all saved values stable across both counted provider traversals.
    /// On success, delivers one completed byte range to the synchronous sink.
    pub save_arc: unsafe extern "C" fn(
        *const NcPersistenceContext, NcRawSharedBorrow<ISerializationFormatAbi>, NcRawSharedBorrow<IUnknown>,
        NcPersistenceLimits, Option<NcPersistenceWriteBytes>, *mut c_void,
    ) -> NcStatus,
    /// Imports all entries published by an admitted pinned plugin. The issuer
    /// must identify the runtime table that issued the ordinal, and this call
    /// requires exclusive access to the context. The getter runs without the
    /// catalog lock. A failed import leaves the context unchanged.
    pub register_plugin: unsafe extern "C" fn(*mut NcPersistenceContext, *const NcPluginApi, NcPluginRegistration) -> NcStatus,
    /// Saves an inline boxed root in the same document framing.
    pub save_box: unsafe extern "C" fn(
        *const NcPersistenceContext, NcRawSharedBorrow<ISerializationFormatAbi>, NcRawBoxedBorrow<IPersistableAbi>,
        NcPersistenceLimits, Option<NcPersistenceWriteBytes>, *mut c_void,
    ) -> NcStatus,
}
