//! Caller-scoped persistence operations supplied by the host runtime.
//!
//! Contexts belong to their creating runtime and thread. Foreign callers must
//! keep them alive for each call, exclusively borrow them for registration and
//! destruction. Save and restore hold a shared context borrow through the entire
//! synchronous call, including codec and provider callbacks.
//! No Rust container layout or allocator ownership crosses this boundary.

use crate::{
    ComRaw, NcRawBoxedBorrow, NcRawSharedBorrow, NcRawSharedOwner,
    persistence::{GraphLimits, IPersistableAbi},
    serialization::{ISerializationFormatAbi, ISerializationOutputAbi, Limits as FormatLimits},
};
use crate::{
    IUnknown, NcPluginApi, NcPluginRegistration, NcStatus,
    persistence::{NcArcReadEntry, NcBoxReadEntry, NcPersistenceConstructors},
};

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
    /// Maximum decoded UTF-8 bytes across all text values in one pass.
    pub decoded_text_bytes: usize,
}

impl NcPersistenceLimits {
    /// Copies the selected format limits and graph limits into their native representation.
    pub const fn for_graph(codec: FormatLimits, graph: GraphLimits) -> Self {
        Self {
            bytes: codec.bytes,
            elements: codec.elements,
            value_depth: codec.depth,
            values: codec.values,
            objects: graph.objects,
            object_depth: graph.object_depth,
            types: graph.types,
            references: graph.references,
            pending_weaks: graph.pending_weaks,
            decoded_text_bytes: graph.decoded_text_bytes,
        }
    }

    /// Returns the codec portion of the native operation's limits.
    pub const fn codec(self) -> FormatLimits {
        FormatLimits {
            bytes: self.bytes,
            elements: self.elements,
            depth: self.value_depth,
            values: self.values,
        }
    }

    /// Returns the typed graph portion of the native operation's limits.
    pub const fn graph(self) -> GraphLimits {
        GraphLimits {
            types: self.types,
            objects: self.objects,
            object_depth: self.object_depth,
            references: self.references,
            pending_weaks: self.pending_weaks,
            decoded_text_bytes: self.decoded_text_bytes,
        }
    }
}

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
    /// Reads one shared row during the call. Its type information, schema
    /// backing and callback remain usable for the registry's lifetime.
    pub register_arc: unsafe extern "C" fn(*mut NcPersistenceContext, *const NcArcReadEntry) -> NcStatus,
    /// Registers one exclusive class reader under the same admission contract.
    pub register_box: unsafe extern "C" fn(*mut NcPersistenceContext, *const NcBoxReadEntry) -> NcStatus,
    /// Admits a linked provider's full static table atomically. The caller supplies
    /// readable table storage, exact native type info and permanent callback code.
    pub import_static: unsafe extern "C" fn(*mut NcPersistenceContext, *const NcPersistenceConstructors) -> NcStatus,
    /// Restores a graph using the borrowed format factory. The optional
    /// construction capability is absent when both words are null. On success
    /// transfers one exact shared owner into the writable output. The format,
    /// registry, context and document remain live through the synchronous call.
    pub restore_arc: unsafe extern "C" fn(
        *const NcPersistenceContext,
        NcRawSharedBorrow<ISerializationFormatAbi>,
        NcRawSharedBorrow<IUnknown>,
        *const u8,
        usize,
        NcPersistenceLimits,
        *mut NcRawSharedOwner<IUnknown>,
    ) -> NcStatus,
    /// Same restore contract, transferring the unique boxed owner on success.
    pub restore_box: unsafe extern "C" fn(
        *const NcPersistenceContext,
        NcRawSharedBorrow<ISerializationFormatAbi>,
        NcRawSharedBorrow<IUnknown>,
        *const u8,
        usize,
        NcPersistenceLimits,
        *mut ComRaw<IUnknown>,
    ) -> NcStatus,
    /// Saves a graph rooted at the exact borrowed shared owner. The caller
    /// keeps all saved values stable across both counted provider traversals.
    /// Success initializes a writable slot with the exact boxed output owner.
    /// Its bytes live until the caller releases that owner through the codec.
    /// Failure leaves the slot untouched.
    pub save_arc: unsafe extern "C" fn(
        *const NcPersistenceContext,
        NcRawSharedBorrow<ISerializationFormatAbi>,
        NcRawSharedBorrow<IUnknown>,
        NcPersistenceLimits,
        *mut ComRaw<ISerializationOutputAbi>,
    ) -> NcStatus,
    /// Imports all entries published by an admitted pinned plugin. The issuer
    /// must identify the runtime table that issued the ordinal, and this call
    /// requires exclusive access to the context. The getter runs without the
    /// catalog lock. A failed import leaves the context unchanged.
    pub register_plugin: unsafe extern "C" fn(*mut NcPersistenceContext, *const NcPluginApi, NcPluginRegistration) -> NcStatus,
    /// Saves an inline boxed root with the same output ownership contract.
    pub save_box: unsafe extern "C" fn(
        *const NcPersistenceContext,
        NcRawSharedBorrow<ISerializationFormatAbi>,
        NcRawBoxedBorrow<IPersistableAbi>,
        NcPersistenceLimits,
        *mut ComRaw<ISerializationOutputAbi>,
    ) -> NcStatus,
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};

    #[test]
    fn registration_rows_and_limits_match_the_native_call_layout() {
        let word = size_of::<usize>();
        let guid = size_of::<crate::NcGuid>();
        for (size, schema, len, read) in [
            (
                size_of::<NcArcReadEntry>(),
                offset_of!(NcArcReadEntry, input_schema),
                offset_of!(NcArcReadEntry, input_schema_len),
                offset_of!(NcArcReadEntry, read),
            ),
            (
                size_of::<NcBoxReadEntry>(),
                offset_of!(NcBoxReadEntry, input_schema),
                offset_of!(NcBoxReadEntry, input_schema_len),
                offset_of!(NcBoxReadEntry, read),
            ),
        ] {
            assert_eq!((size, schema, len, read), (guid + 4 * word, guid + word, guid + 2 * word, guid + 3 * word));
        }
        assert_eq!(size_of::<NcPersistenceLimits>(), 10 * word);
        assert_eq!(offset_of!(NcPersistenceLimits, decoded_text_bytes), 9 * word);
        let mut graph = GraphLimits::default();
        assert_eq!(graph.decoded_text_bytes, 16 * 1024 * 1024);
        graph.decoded_text_bytes = 97;
        let limits = NcPersistenceLimits::for_graph(FormatLimits::default(), graph);
        assert_eq!(limits.decoded_text_bytes, 97);
        assert_eq!(limits.graph().decoded_text_bytes, 97);
        assert_eq!(limits.codec().bytes, FormatLimits::default().bytes);
    }
}
