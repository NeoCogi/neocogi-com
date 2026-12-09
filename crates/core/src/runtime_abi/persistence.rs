//! Caller-scoped persistence operations supplied by the host runtime.
//!
//! Contexts belong to their creating runtime and thread. Foreign callers must
//! keep them alive for each call, exclusively borrow them for registration and
//! destruction, and never destroy or mutate them during a restore callback.
//! No Rust container layout or allocator ownership crosses this boundary.

use core::ffi::c_void;
use crate::{IUnknown, NcGuid, NcStatus, lifetime::NcObjectTypeInfo, persistence::{NcPersistenceConstructors, NcReadArc, NcReadBox, ObjectFactoryAbi}};

/// Opaque, runtime-owned recipe registry; callers may only pass its pointer back.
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
    /// Maximum binary elements or fields in an individual container.
    pub elements: usize,
    /// Maximum binary value/container nesting.
    pub value_depth: usize,
    /// Maximum total encoded or decoded binary values.
    pub values: usize,
    /// Maximum objects across the complete initialization tree.
    pub objects: usize,
    /// Maximum objects along one ownership path.
    pub object_depth: usize,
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
/// table's size. Callers still owe the host API's backing and lifetime
/// guarantees. The application must explicitly
/// register or load `nc.serialization` in this host's catalog before saving
/// or restoring. Each operation acquires its root and requests named `ncb`;
/// the plugin's default format is irrelevant. No codec is registered or loaded
/// implicitly, and no embedded codec is used as a fallback.
///
/// A missing plugin returns [`crate::NC_E_NOT_FOUND`]. Root acquisition and
/// named-format selection errors propagate. Save returns the first failing
/// operation's status. Codec failures during restore map to
/// [`crate::NC_E_INVALID_ARG`]. Restore's own object count and depth
/// checks return [`crate::NC_E_OUT_OF_RANGE`], and refusal of its decoded-state,
/// child-record, build-frame, or child-owner storage returns [`crate::NC_E_OUT_OF_MEMORY`]. Neither plugin absence nor a
/// failed selection poisons a context: once the cause is resolved, the caller
/// may retry with the same live context. This does not authorize replacing a
/// registered plugin descriptor. NCB-v1 bytes and the table layout do
/// not depend on how the application supplies that plugin.
#[repr(C)]
pub struct NcPersistenceApi {
    /// Available table bytes, including this prefix.
    pub size: usize,
    /// Creates one empty, thread-local context; `out` must be writable.
    /// Failure clears the output. Successful ownership ends at `destroy_context`.
    /// Does not require or register a serialization plugin.
    pub create_context: unsafe extern "C" fn(out: *mut *mut NcPersistenceContext) -> NcStatus,
    /// Releases every retained factory and frees the context in its own runtime.
    /// Null is accepted; non-null must be exclusively owned with no active calls.
    pub destroy_context: unsafe extern "C" fn(context: *mut NcPersistenceContext),
    /// Borrows the caller's shared factory and retains one reference on success.
    /// The native argument points to an unchanged, live two-word owner record
    /// of the exact factory interface. Requires exclusive context access.
    /// The selected vtable, the factory's interface tables, and its method code stay live for the
    /// lifetime of the registry's retained owner.
    /// A duplicate ID returns `NC_E_INVALID_ARG` before retaining the candidate or changing the entry.
    /// Does not require or register a serialization plugin.
    pub register_object_factory: unsafe extern "C" fn(context: *mut NcPersistenceContext, id: NcGuid, factory: &crate::ComArc<ObjectFactoryAbi>) -> NcStatus,
    /// Borrows the caller's `ComArc<IUnknown>` and emits one complete document.
    /// The native argument points to a readable, aligned two-word owner record
    /// with both pointers present and the exact `IUnknown` identity. The record
    /// stays unchanged through callbacks and reentry. Its owner remains live
    /// through the call and transfers no credit to the entry point.
    /// The callback and its data must remain valid until this synchronous call ends.
    /// The caller supplies a stable view of the complete tree throughout the call,
    /// including through reentry and chunked state-buffer copies.
    /// The caller establishes shape and exact identity before invoking this slot.
    /// The host checks the root budget before selecting the codec. The writer
    /// opens before the host queries the persistence facet and reads object data.
    /// Failures before delivery leave the byte callback untouched.
    pub save_object_tree: unsafe extern "C" fn(
        object: &crate::ComArc<IUnknown>,
        limits: NcPersistenceLimits,
        write: Option<NcPersistenceWriteBytes>,
        user_data: *mut c_void,
    ) -> NcStatus,
    /// Restores a complete tree using a shared borrow of a live context.
    /// `bytes` must be readable for `len` bytes (null is valid only for zero).
    /// `out` must be writable. Success moves one `ComArc<IUnknown>`
    /// into it. Failure leaves the slot untouched. The host checks arguments
    /// and input-byte bounds before selecting NCB.
    /// Restore admits the root object and each advertised child count during
    /// decoding before reading descendants or reserving their storage. An earlier
    /// shape or codec failure stops decoding. Recipe validation begins only after
    /// complete document acceptance, and construction follows full validation.
    pub restore_object_tree: unsafe extern "C" fn(
        context: *const NcPersistenceContext,
        bytes: *const u8,
        len: usize,
        limits: NcPersistenceLimits,
        out: *mut crate::ComArc<IUnknown>,
    ) -> NcStatus,
    /// Registers one shared class reader. Registration borrows its exact type info
    /// and callback for the registry's lifetime. A different nonnil GUID is load-only.
    pub register_arc: unsafe extern "C" fn(*mut NcPersistenceContext, *const NcObjectTypeInfo, NcGuid, Option<NcReadArc>) -> NcStatus,
    /// Registers one exclusive class reader under the same admission contract.
    pub register_box: unsafe extern "C" fn(*mut NcPersistenceContext, *const NcObjectTypeInfo, NcGuid, Option<NcReadBox>) -> NcStatus,
    /// Admits a linked provider's full static table atomically. The caller supplies
    /// readable table storage, exact native type info and permanent callback code.
    pub import_static: unsafe extern "C" fn(*mut NcPersistenceContext, *const NcPersistenceConstructors) -> NcStatus,
}

#[cfg(feature = "alloc")]
impl From<crate::persistence::Limits> for NcPersistenceLimits {
    /// Lowers every local limit explicitly instead of depending on Rust layout.
    fn from(limits: crate::persistence::Limits) -> Self {
        Self {
            bytes: limits.binary.bytes,
            elements: limits.binary.elements,
            value_depth: limits.binary.depth,
            values: limits.binary.values,
            objects: limits.objects,
            object_depth: limits.depth,
        }
    }
}

#[cfg(feature = "alloc")]
impl From<NcPersistenceLimits> for crate::persistence::Limits {
    /// Reconstructs the local policy without changing any caller-selected budget.
    fn from(limits: NcPersistenceLimits) -> Self {
        Self {
            binary: crate::serialization::Limits {
                bytes: limits.bytes,
                elements: limits.elements,
                depth: limits.value_depth,
                values: limits.values,
            },
            objects: limits.objects,
            depth: limits.object_depth,
        }
    }
}
