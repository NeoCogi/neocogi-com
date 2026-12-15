//! Safe Rust ownership over the supplied host's persistence operation table.

use core::{
    mem::MaybeUninit,
    ptr::{self, NonNull},
};
use std::vec::Vec;
use neocogi_com::{NcPersistenceApi, NcPersistenceContext};
use crate::{ComArc, IUnknown, NcStatus, RegisteredPlugin, RuntimeHandle, NC_E_POINTER};
use super::{IPersistable, NcArcReadEntry, NcBoxReadEntry, NcPersistenceConstructors, ReadObject, read_arc_for, read_box_for};
use super::GraphLimits;
use crate::{
    BoxBorrow, ComBox, ComInterface, ComRaw, NcRawSharedBorrow, NcRawSharedOwner, SharedBorrow, __NcSupportedBy,
    serialization::{Format, ISerializationOutputAbi},
};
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
        let row = NcArcReadEntry {
            type_info: crate::__ComSharedInner::<T>::type_info(),
            saved_alias: crate::NC_GUID_NIL,
            input_schema: ptr::null(),
            input_schema_len: 0,
            read: Some(read_arc_for::<T>),
        };
        // SAFETY: the generated storage and reader have the same shared construction contract.
        let status = unsafe { (self.api.register_arc)(self.context.as_ptr(), &row) };
        if status.is_ok() { Ok(()) } else { Err(status) }
    }

    /// Registers the current schema and receiver-free constructor of a boxed class.
    pub fn register_box<T: ReadObject + IPersistable + crate::ComObject + crate::__NcBoxConstructor>(&mut self) -> Result<(), NcStatus> {
        let row = NcBoxReadEntry {
            type_info: crate::__ComBoxedInner::<T>::type_info(),
            saved_alias: crate::NC_GUID_NIL,
            input_schema: ptr::null(),
            input_schema_len: 0,
            read: Some(read_box_for::<T>),
        };
        // SAFETY: the generated storage and reader have the same boxed construction contract.
        let status = unsafe { (self.api.register_box)(self.context.as_ptr(), &row) };
        if status.is_ok() { Ok(()) } else { Err(status) }
    }

    /// Imports all the shared, boxed, and historical entries from one linked provider.
    ///
    /// # Safety
    /// The table and its arrays describe real class type info and callback code.
    /// The provider keeps read, cleanup, schema and metadata storage live as required
    /// by the native registry contract.
    pub unsafe fn import_static(&mut self, provider: *const NcPersistenceConstructors) -> Result<(), NcStatus> {
        let status = unsafe { (self.api.import_static)(self.context.as_ptr(), provider) };
        if status.is_ok() { Ok(()) } else { Err(status) }
    }

    /// Imports the complete constructor table exported by a loaded plugin.
    /// The plugin and registry must use the same host. A static registration
    /// or an ordinary native missing-symbol result returns `NC_E_NOT_FOUND`.
    /// A rejected symbol origin, failed pin, or mismatched host returns
    /// `NC_E_INVALID_ARG`. An explicit Windows export forward is accepted
    /// when its supplying image can be pinned. Any failure preserves entries.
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
    format: &Format,
    registry: &ObjectFactoryRegistry,
    input: &[u8],
    limits: GraphLimits,
) -> Result<ComArc<I>, NcStatus> {
    restore_arc_with_context(format, registry, input, None, limits)
}

/// Restores a shared root with one optional local service available to every reader.
pub fn restore_arc_with_context<I: ComInterface + __NcSupportedBy<IUnknown>>(
    format: &Format,
    registry: &ObjectFactoryRegistry,
    input: &[u8],
    context: Option<&ComArc<IUnknown>>,
    limits: GraphLimits,
) -> Result<ComArc<I>, NcStatus> {
    let mut owner = NcRawSharedOwner::null();
    // SAFETY: the selected format, registry, optional context and bytes are live
    // for the synchronous call. The host writes the fresh slot only on success.
    let status = unsafe {
        (registry.api.restore_arc)(
            registry.context.as_ptr(),
            format.native_borrow(),
            construction_context(context),
            input.as_ptr(),
            input.len(),
            neocogi_com::NcPersistenceLimits::for_graph(format.limits(), limits),
            &mut owner,
        )
    };
    if status.is_err() {
        return Err(status);
    }
    // SAFETY: Success transferred one genuine exact IUnknown shared owner.
    unsafe { ComArc::<IUnknown>::try_from_raw(owner) }?.into_interface()
}

/// Restores a boxed root through the caller's selected codec.
pub fn restore_box<I: ComInterface + __NcSupportedBy<IUnknown>>(
    format: &Format,
    registry: &ObjectFactoryRegistry,
    input: &[u8],
    limits: GraphLimits,
) -> Result<ComBox<I>, NcStatus> {
    restore_box_with_context(format, registry, input, None, limits)
}

/// Restores a boxed root with one optional local service available to every reader.
pub fn restore_box_with_context<I: ComInterface + __NcSupportedBy<IUnknown>>(
    format: &Format,
    registry: &ObjectFactoryRegistry,
    input: &[u8],
    context: Option<&ComArc<IUnknown>>,
    limits: GraphLimits,
) -> Result<ComBox<I>, NcStatus> {
    let mut owner = ComRaw::null();
    // SAFETY: all borrows stay live through the call, and success initializes one transfer.
    let status = unsafe {
        (registry.api.restore_box)(
            registry.context.as_ptr(),
            format.native_borrow(),
            construction_context(context),
            input.as_ptr(),
            input.len(),
            neocogi_com::NcPersistenceLimits::for_graph(format.limits(), limits),
            &mut owner,
        )
    };
    if status.is_err() {
        return Err(status);
    }
    // SAFETY: Success transferred the entire exact IUnknown box.
    unsafe { ComBox::<IUnknown>::try_from_raw(owner) }?.query().map_err(|(status, _owner)| status)
}

/// Encodes absence as the two null words of the native optional borrow.
fn construction_context(context: Option<&ComArc<IUnknown>>) -> NcRawSharedBorrow<IUnknown> {
    context.map_or(NcRawSharedBorrow { view: ComRaw::null() }, |owner| SharedBorrow::from_arc(owner).as_raw())
}

/// Saves a shared root through the supplied codec. Its saved values must stay
/// stable through discovery, emission and any reentry from provider code.
pub fn save_arc<I: ComInterface>(format: &Format, registry: &ObjectFactoryRegistry, root: &ComArc<I>, limits: GraphLimits) -> Result<Vec<u8>, NcStatus> {
    let borrow = SharedBorrow::from_arc(root);
    let root = borrow.project::<IUnknown>()?;
    let mut output = MaybeUninit::uninit();
    // SAFETY: the borrows and exclusive output slot remain live through the call.
    let status = unsafe {
        (registry.api.save_arc)(
            registry.context.as_ptr(),
            format.native_borrow(),
            root.as_raw(),
            neocogi_com::NcPersistenceLimits::for_graph(format.limits(), limits),
            output.as_mut_ptr(),
        )
    };
    // SAFETY: success writes one owned boxed output pair and failure leaves it inactive.
    unsafe { copy_saved_output(status, output, format.limits().bytes) }
}

/// Saves an inline boxed root through the supplied codec with the same stability
/// requirement as shared graph save.
pub fn save_box<I: ComInterface>(format: &Format, registry: &ObjectFactoryRegistry, root: &ComBox<I>, limits: GraphLimits) -> Result<Vec<u8>, NcStatus>
where
    IPersistableAbi: __NcSupportedBy<I>,
{
    let borrow = BoxBorrow::from_box(root);
    let root = borrow.project::<IPersistableAbi>()?;
    let mut output = MaybeUninit::uninit();
    // SAFETY: the borrows and exclusive output slot remain live through the call.
    let status = unsafe {
        (registry.api.save_box)(
            registry.context.as_ptr(),
            format.native_borrow(),
            root.as_raw(),
            neocogi_com::NcPersistenceLimits::for_graph(format.limits(), limits),
            output.as_mut_ptr(),
        )
    };
    // SAFETY: success writes one owned boxed output pair and failure leaves it inactive.
    unsafe { copy_saved_output(status, output, format.limits().bytes) }
}

/// Checks and consumes the codec's result, then copies its committed bytes once.
///
/// # Safety
/// A successful status initializes one genuine boxed output transfer.
unsafe fn copy_saved_output(status: NcStatus, output: MaybeUninit<ComRaw<ISerializationOutputAbi>>, maximum: usize) -> Result<Vec<u8>, NcStatus> {
    if status.is_err() {
        return Err(status);
    }
    // SAFETY: the successful native call initializes the exact output transfer slot.
    let owner = unsafe { ComBox::try_from_raw(output.assume_init()) }?;
    Format::copy_output(owner.as_com_ref(), maximum)
}
