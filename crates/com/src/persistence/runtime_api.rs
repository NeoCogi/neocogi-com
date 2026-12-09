//! Safe Rust ownership over the supplied host's persistence operation table.

use core::{
    ffi::c_void,
    mem::MaybeUninit,
    ptr::{self, NonNull},
    slice,
};
use std::vec::Vec;
use neocogi_com::{NcPersistenceApi, NcPersistenceContext};
use crate::{ComArc, IUnknown, NcGuid, NcStatus, RuntimeHandle, NC_E_INVALID_ARG, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE, NC_E_POINTER, NC_OK};
use super::{IPersistable, Limits, NcPersistenceConstructors, ObjectFactoryAbi, ReadObject, read_arc_for, read_box_for};

/// A caller-owned, thread-local registry of object factories keyed by recipe ID.
///
/// Storage lives in the supplied host and is released by that same runtime.
/// Registration requires `&mut self`; restore only borrows the registry. The
/// opaque non-null pointer deliberately makes this owner neither Send nor Sync,
/// matching the thread-local persistence implementation contracts. Creating one does
/// not modify the process-global plugin registry or load any plugin libraries.
pub struct ObjectFactoryRegistry {
    /// Unique context owner, never exposed as a dereferenceable Rust value.
    context: NonNull<NcPersistenceContext>,
    /// Checked immutable table retained for the context's complete lifetime.
    api: &'static NcPersistenceApi,
}

impl ObjectFactoryRegistry {
    /// Registers the current schema and receiver-free constructor of a shared class.
    pub fn register_arc<T: ReadObject + IPersistable + crate::ComObject + crate::__NcSharedConstructor>(&mut self) -> Result<(), NcStatus> {
        let info = crate::__ComSharedInner::<T>::type_info();
        // SAFETY: the generated storage and reader have the same shared construction contract.
        let status = unsafe { (self.api.register_arc)(self.context.as_ptr(), info, crate::NC_GUID_NIL, Some(read_arc_for::<T>)) };
        if status.is_ok() { Ok(()) } else { Err(status) }
    }

    /// Registers the current schema and receiver-free constructor of a boxed class.
    pub fn register_box<T: ReadObject + IPersistable + crate::ComObject + crate::__NcBoxConstructor>(&mut self) -> Result<(), NcStatus> {
        let info = crate::__ComBoxedInner::<T>::type_info();
        // SAFETY: the generated storage and reader have the same boxed construction contract.
        let status = unsafe { (self.api.register_box)(self.context.as_ptr(), info, crate::NC_GUID_NIL, Some(read_box_for::<T>)) };
        if status.is_ok() { Ok(()) } else { Err(status) }
    }

    /// Imports all the shared, boxed, and historical entries from one linked provider.
    ///
    /// # Safety
    /// The table and its arrays describe real class type info and callback code.
    /// The provider keeps read, cleanup, and metadata storage live as required
    /// by the native registry contract.
    pub unsafe fn import_static(&mut self, provider: *const NcPersistenceConstructors) -> Result<(), NcStatus> {
        let status = unsafe { (self.api.import_static)(self.context.as_ptr(), provider) };
        if status.is_ok() { Ok(()) } else { Err(status) }
    }

    /// Creates an empty context in the admitted host, retaining its table for Drop.
    /// No serialization plugin is required or registered by this operation.
    pub fn new(runtime: &RuntimeHandle) -> Result<Self, NcStatus> {
        let api = runtime.persistence;
        let mut context = ptr::null_mut();
        // SAFETY: The checked table receives a valid local output slot.
        let status = unsafe { (api.create_context)(&mut context) };
        if status.is_err() {
            return Err(status);
        }
        let context = NonNull::new(context).ok_or(NC_E_POINTER)?;
        Ok(Self { context, api })
    }

    /// Registers a factory under a new recipe ID. A duplicate keeps the first entry
    /// and returns `NC_E_INVALID_ARG`. This method consumes the supplied owner in both cases.
    pub fn register(&mut self, id: NcGuid, factory: ComArc<ObjectFactoryAbi>) -> Result<(), NcStatus> {
        // SAFETY: &mut self excludes competing operations, and factory provides a
        // live interface throughout the call. Only a new entry takes a reference.
        let status = unsafe { (self.api.register_object_factory)(self.context.as_ptr(), id, &factory) };
        if status.is_ok() { Ok(()) } else { Err(status) }
    }

    /// Restores a complete owned tree using the default finite resource policy.
    /// Requires an explicitly supplied `nc.serialization` plugin offering `ncb`.
    /// If missing, returns `NC_E_NOT_FOUND`; the context remains usable for retry.
    pub fn restore_object_tree(&self, bytes: &[u8]) -> Result<ComArc<IUnknown>, NcStatus> {
        self.restore_object_tree_with_limits(bytes, Limits::default())
    }

    /// Acquires named NCB, then checks object count and depth while decoding.
    /// Restore can reject a declared child count before reading child records.
    /// Every recipe and state is validated before invoking any constructor.
    /// Selection errors propagate and the context remains usable after failure.
    pub fn restore_object_tree_with_limits(&self, bytes: &[u8], limits: Limits) -> Result<ComArc<IUnknown>, NcStatus> {
        let mut root = MaybeUninit::<ComArc<IUnknown>>::uninit();
        // SAFETY: The context, input slice and output slot all live through the
        // synchronous call. The returned root transfers one COM reference.
        let status = unsafe { (self.api.restore_object_tree)(self.context.as_ptr(), bytes.as_ptr(), bytes.len(), limits.into(), root.as_mut_ptr()) };
        if status.is_err() {
            return Err(status);
        }
        // SAFETY: Successful restoration initialized the typed root owner.
        Ok(unsafe { root.assume_init() })
    }
}

impl Drop for ObjectFactoryRegistry {
    /// Returns the context and retained factories to their allocating runtime.
    fn drop(&mut self) {
        // SAFETY: This non-Clone owner is exclusive at destruction, and its
        // non-Send pointer keeps release on the context's creating thread.
        unsafe { (self.api.destroy_context)(self.context.as_ptr()) };
    }
}

/// Saves a shared opt-in object tree to NCB bytes with the default limits.
/// The caller provides an existing shared owner throughout the operation.
/// The application supplies a stable view of the full tree for the call,
/// including recipe IDs, schema versions, state bytes and ordered children.
/// Reentrant calls must preserve that view too.
/// Requires an explicitly supplied `nc.serialization` plugin offering `ncb`;
/// implementation absence returns `NC_E_NOT_FOUND`, without implicit loading/fallback.
///
/// The root must have shared ownership.
///
/// ```compile_fail
/// use neocogi_com_sdk::{ComBox, IUnknown, RuntimeHandle, persistence::save_object_tree};
///
/// fn capture(runtime: &RuntimeHandle, root: &ComBox<IUnknown>) {
///     let _ = save_object_tree(runtime, root);
/// }
/// ```
pub fn save_object_tree(runtime: &RuntimeHandle, object: &ComArc<IUnknown>) -> Result<Vec<u8>, NcStatus> {
    save_object_tree_with_limits(runtime, object, Limits::default())
}

/// Saves a shared object tree to caller-owned NCB bytes under the supplied limits.
/// The stable-view requirements of [`save_object_tree`] apply. The admitted
/// root is borrowed and object limits are checked before selecting NCB. The
/// writer opens before any object getters, and the first failure determines the status.
pub fn save_object_tree_with_limits(runtime: &RuntimeHandle, object: &ComArc<IUnknown>, limits: Limits) -> Result<Vec<u8>, NcStatus> {
    let api = runtime.persistence;
    let mut destination = SaveOutput {
        maximum: limits.binary.bytes,
        bytes: None,
    };
    // SAFETY: The shared owner retains the root and the destination stays at this
    // address for the entire synchronous operation.
    let status = unsafe { (api.save_object_tree)(object, limits.into(), Some(receive_saved_document), ptr::from_mut(&mut destination).cast()) };
    if status.is_err() {
        return Err(status);
    }
    destination.bytes.ok_or(NC_E_INVALID_ARG)
}

/// Typed state for a single synchronous byte-delivery callback.
struct SaveOutput {
    /// Maximum complete document size accepted by this caller.
    maximum: usize,
    /// None until the one successful delivery; Some rejects repeated delivery.
    bytes: Option<Vec<u8>>,
}

/// Copies borrowed runtime bytes using the caller's allocator exactly once.
///
/// # Safety
/// `user_data` points to the live exclusive `SaveOutput` in `save_object_tree_with_limits`.
/// Nonempty input is readable for `len` bytes and does not overlap that destination.
unsafe extern "C" fn receive_saved_document(user_data: *mut c_void, bytes: *const u8, len: usize) -> NcStatus {
    if user_data.is_null() || (len != 0 && bytes.is_null()) {
        return NC_E_POINTER;
    }
    // SAFETY: Only save_object_tree_with_limits installs this callback/data pair.
    let destination = unsafe { &mut *user_data.cast::<SaveOutput>() };
    // Model delivery as a one-way transition: an existing result is immutable.
    match destination.bytes {
        Some(_) => NC_E_INVALID_ARG,
        None => {
            if len > destination.maximum || len > isize::MAX as usize {
                return NC_E_OUT_OF_RANGE;
            }
            let mut output = Vec::new();
            if output.try_reserve_exact(len).is_err() {
                return NC_E_OUT_OF_MEMORY;
            }
            let input = match len {
                0 => &[],
                // SAFETY: The runtime provides readable bytes and the length was checked.
                _ => unsafe { slice::from_raw_parts(bytes, len) },
            };
            // Publish the completed copy only after all fallible allocation has finished.
            output.extend_from_slice(input);
            destination.bytes = Some(output);
            NC_OK
        }
    }
}
