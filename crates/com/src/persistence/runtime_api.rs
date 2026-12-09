//! Safe Rust ownership over the supplied host's persistence operation table.

use core::{
    ffi::c_void,
    ptr::{self, NonNull},
    slice,
};
use std::vec::Vec;
use neocogi_com::{NcPersistenceApi, NcPersistenceContext};
use crate::{ComArc, IUnknown, NcStatus, RegisteredPlugin, RuntimeHandle, NC_E_INVALID_ARG, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE, NC_E_POINTER, NC_OK};
use super::{IPersistable, NcPersistenceConstructors, ReadObject, read_arc_for, read_box_for};
use super::GraphLimits;
use crate::{BoxBorrow, ComBox, ComInterface, ComRaw, NcRawSharedBorrow, NcRawSharedOwner, SharedBorrow, __NcSupportedBy, serialization::Format};
use super::IPersistableAbi;

/// A caller-owned, thread-local registry of constructors keyed by saved type GUID.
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

    /// Imports the complete constructor table exported by a loaded plugin.
    /// The plugin and this registry must use the same host. An absent export
    /// returns `NC_E_NOT_FOUND`. Any failure preserves existing entries.
    pub fn register_plugin(&mut self, plugin: &RegisteredPlugin) -> Result<(), NcStatus> {
        let (issuer, ordinal) = plugin.issuer_and_ordinal();
        // SAFETY: the issued identity and exclusive context are live for the call.
        let status = unsafe { (self.api.register_plugin)(self.context.as_ptr(), issuer, ordinal) };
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

}

impl Drop for ObjectFactoryRegistry {
    /// Returns the exclusive context to its allocating runtime.
    fn drop(&mut self) {
        // SAFETY: This non-Clone owner is exclusive at destruction, and its
        // non-Send pointer keeps release on the context's creating thread.
        unsafe { (self.api.destroy_context)(self.context.as_ptr()) };
    }
}

/// Restores a shared root through the caller's selected codec.
pub fn restore_arc<I: ComInterface + __NcSupportedBy<IUnknown>>(
    format: &Format, registry: &ObjectFactoryRegistry, input: &[u8], limits: GraphLimits,
) -> Result<ComArc<I>, NcStatus> {
    restore_arc_with_context(format, registry, input, None, limits)
}

/// Restores a shared root with one optional local service available to every reader.
pub fn restore_arc_with_context<I: ComInterface + __NcSupportedBy<IUnknown>>(
    format: &Format, registry: &ObjectFactoryRegistry, input: &[u8], context: Option<&ComArc<IUnknown>>, limits: GraphLimits,
) -> Result<ComArc<I>, NcStatus> {
    let mut owner = NcRawSharedOwner::null();
    // SAFETY: the selected format, registry, optional context and bytes are live
    // for the synchronous call. The host writes the fresh slot only on success.
    let status = unsafe { (registry.api.restore_arc)(
        registry.context.as_ptr(), format.native_borrow(), construction_context(context), input.as_ptr(), input.len(),
        neocogi_com::NcPersistenceLimits::for_graph(format.limits(), limits), &mut owner,
    ) };
    if status.is_err() { return Err(status); }
    // SAFETY: Success transferred one genuine exact IUnknown shared owner.
    unsafe { ComArc::<IUnknown>::try_from_raw(owner) }?.into_interface()
}

/// Restores a boxed root through the caller's selected codec.
pub fn restore_box<I: ComInterface + __NcSupportedBy<IUnknown>>(
    format: &Format, registry: &ObjectFactoryRegistry, input: &[u8], limits: GraphLimits,
) -> Result<ComBox<I>, NcStatus> {
    restore_box_with_context(format, registry, input, None, limits)
}

/// Restores a boxed root with one optional local service available to every reader.
pub fn restore_box_with_context<I: ComInterface + __NcSupportedBy<IUnknown>>(
    format: &Format, registry: &ObjectFactoryRegistry, input: &[u8], context: Option<&ComArc<IUnknown>>, limits: GraphLimits,
) -> Result<ComBox<I>, NcStatus> {
    let mut owner = ComRaw::null();
    // SAFETY: all borrows stay live through the call, and success initializes one transfer.
    let status = unsafe { (registry.api.restore_box)(
        registry.context.as_ptr(), format.native_borrow(), construction_context(context), input.as_ptr(), input.len(),
        neocogi_com::NcPersistenceLimits::for_graph(format.limits(), limits), &mut owner,
    ) };
    if status.is_err() { return Err(status); }
    // SAFETY: Success transferred the entire exact IUnknown box.
    unsafe { ComBox::<IUnknown>::try_from_raw(owner) }?.query().map_err(|(status, _owner)| status)
}

/// Encodes absence as the two null words of the native optional borrow.
fn construction_context(context: Option<&ComArc<IUnknown>>) -> NcRawSharedBorrow<IUnknown> {
    context.map_or(NcRawSharedBorrow { view: ComRaw::null() }, |owner| SharedBorrow::from_arc(owner).as_raw())
}

/// Saves a shared root through the supplied codec. Its saved values must stay
/// stable through discovery, emission and any reentry from provider code.
pub fn save_arc<I: ComInterface>(
    format: &Format, registry: &ObjectFactoryRegistry, root: &ComArc<I>, limits: GraphLimits,
) -> Result<Vec<u8>, NcStatus> {
    let borrow = SharedBorrow::from_arc(root);
    let root = borrow.project::<IUnknown>()?;
    let mut destination = SaveOutput { maximum: format.limits().bytes, bytes: None };
    // SAFETY: the root, format, registry and private byte sink live throughout the call.
    let status = unsafe { (registry.api.save_arc)(
        registry.context.as_ptr(), format.native_borrow(), root.as_raw(),
        neocogi_com::NcPersistenceLimits::for_graph(format.limits(), limits),
        Some(receive_saved_document), ptr::from_mut(&mut destination).cast(),
    ) };
    if status.is_err() { return Err(status); }
    destination.bytes.ok_or(NC_E_INVALID_ARG)
}

/// Saves an inline boxed root through the supplied codec with the same stability
/// requirement as shared graph save.
pub fn save_box<I: ComInterface>(
    format: &Format, registry: &ObjectFactoryRegistry, root: &ComBox<I>, limits: GraphLimits,
) -> Result<Vec<u8>, NcStatus>
where
    IPersistableAbi: __NcSupportedBy<I>,
{
    let borrow = BoxBorrow::from_box(root);
    let root = borrow.project::<IPersistableAbi>()?;
    let mut destination = SaveOutput { maximum: format.limits().bytes, bytes: None };
    // SAFETY: the root, format, registry and private byte sink live throughout the call.
    let status = unsafe { (registry.api.save_box)(
        registry.context.as_ptr(), format.native_borrow(), root.as_raw(),
        neocogi_com::NcPersistenceLimits::for_graph(format.limits(), limits),
        Some(receive_saved_document), ptr::from_mut(&mut destination).cast(),
    ) };
    if status.is_err() { return Err(status); }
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
/// `user_data` points to the live exclusive `SaveOutput` in the save call.
/// Nonempty input is readable for `len` bytes and does not overlap that destination.
unsafe extern "C" fn receive_saved_document(user_data: *mut c_void, bytes: *const u8, len: usize) -> NcStatus {
    if user_data.is_null() || (len != 0 && bytes.is_null()) {
        return NC_E_POINTER;
    }
    // SAFETY: Only the graph save operations install this callback/data pair.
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
