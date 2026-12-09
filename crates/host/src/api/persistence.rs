//! C entry points for saving and restoring object trees through the linked host.
//!
//! These adapters validate pointers before creating Rust borrows. Algorithms
//! and registry ownership remain in `crate::persistence`; no global handle map,
//! erased Rust value, or interior-mutable registry is introduced.

use core::{alloc::Layout, ffi::c_void, mem, ptr, slice};
use neocogi_com::{
    ComArc, IUnknown, NcGuid, NcPersistenceApi, NcPersistenceContext, NcPersistenceLimits, NcPersistenceWriteBytes, NcPluginApi, NcPluginRegistration, NcStatus, NC_E_INVALID_ARG, NC_E_NOT_FOUND, NC_E_POINTER,
    NC_E_OUT_OF_MEMORY, NC_OK, persistence::ObjectFactoryAbi,
};
use neocogi_com::{lifetime::NcObjectTypeInfo, persistence::{NcPersistenceConstructors, NcReadArc, NcReadBox}};
use neocogi_com::{BoxBorrow, ComRaw, NcRawBoxedBorrow, NcRawSharedBorrow, NcRawSharedOwner, SharedBorrow, NC_E_OUT_OF_RANGE, persistence::IPersistableAbi};
use neocogi_com_sdk::serialization::ISerializationFormatAbi;
use crate::{plugin_registry::PluginOrigin, state::RuntimeState};
use crate::persistence::{GraphBudget, ObjectFactoryRegistry, RegisteredFactory, RestoredRoot, SaveRoot, restore, save, save_object_tree_with_limits};

/// Immutable operation table; a getter provides it for the runtime's entire lifetime.
pub(super) static PERSISTENCE_API: NcPersistenceApi = NcPersistenceApi {
    size: mem::size_of::<NcPersistenceApi>(),
    create_context,
    destroy_context,
    register_object_factory,
    save_object_tree,
    restore_object_tree,
    register_arc,
    register_box,
    import_static,
    restore_arc,
    restore_box,
    save_arc,
    register_plugin,
    save_box,
};

/// Writes one fully accepted graph through an exact shared-owner borrow.
///
/// # Safety
/// The registry, live owner borrows and sink satisfy the native save contract.
unsafe extern "C" fn save_arc(
    registry: *const NcPersistenceContext, format: NcRawSharedBorrow<ISerializationFormatAbi>, root: NcRawSharedBorrow<IUnknown>,
    limits: NcPersistenceLimits, sink: Option<NcPersistenceWriteBytes>, user: *mut c_void,
) -> NcStatus {
    let Some(sink) = sink else { return NC_E_POINTER; };
    // SAFETY: the input supplies a genuine shared owner with a live native borrow.
    let root = match unsafe { SharedBorrow::try_from_raw(root) } {
        Ok(root) => SaveRoot::Arc(root),
        Err(status) => return status.normalize_error(),
    };
    unsafe { save_graph(registry, format, root, limits, sink, user) }
}

/// Writes a boxed graph through the caller's exact boxed-owner borrow.
///
/// # Safety
/// The registry, live owner borrows and sink satisfy the native save contract.
unsafe extern "C" fn save_box(
    registry: *const NcPersistenceContext, format: NcRawSharedBorrow<ISerializationFormatAbi>, root: NcRawBoxedBorrow<IPersistableAbi>,
    limits: NcPersistenceLimits, sink: Option<NcPersistenceWriteBytes>, user: *mut c_void,
) -> NcStatus {
    let Some(sink) = sink else { return NC_E_POINTER; };
    // SAFETY: the input supplies a genuine boxed owner with a live native borrow.
    let root = match unsafe { BoxBorrow::try_from_raw(root) } {
        Ok(root) => SaveRoot::Box(root),
        Err(status) => return status.normalize_error(),
    };
    unsafe { save_graph(registry, format, root, limits, sink, user) }
}

/// Selects the caller's format and sends only completed bytes to its callback.
///
/// # Safety
/// The context and native format borrow are live for this call. The callback
/// can read its synchronous byte range and never unwinds into the host.
unsafe fn save_graph(
    registry: *const NcPersistenceContext, format: NcRawSharedBorrow<ISerializationFormatAbi>, root: SaveRoot<'_>,
    limits: NcPersistenceLimits, sink: NcPersistenceWriteBytes, user: *mut c_void,
) -> NcStatus {
    if registry.is_null() || !registry.cast::<ObjectFactoryRegistry>().is_aligned() {
        return NC_E_POINTER;
    }
    // SAFETY: the table borrows its live originating registry for this operation.
    let registry = unsafe { &*registry.cast::<ObjectFactoryRegistry>() };
    // SAFETY: the caller supplies an exact borrow from live shared format backing.
    let format = match unsafe { SharedBorrow::try_from_raw(format) } {
        Ok(format) => format,
        Err(status) => return status.normalize_error(),
    };
    match format.query_ref().and_then(|view| save(&registry.constructors, view, root, limits.codec(), limits.graph())) {
        // SAFETY: the private vector stays alive for the one authorized callback.
        Ok(bytes) => unsafe { sink(user, bytes.as_ptr(), bytes.len()) },
        Err(status) => status.normalize_error(),
    }
}

/// Transfers the shared root of an admitted graph into the supplied raw result.
///
/// # Safety
/// The registry, format, context, input and result satisfy the native restore slot.
unsafe extern "C" fn restore_arc(
    registry: *const NcPersistenceContext, format: NcRawSharedBorrow<ISerializationFormatAbi>, context: NcRawSharedBorrow<IUnknown>,
    bytes: *const u8, length: usize, limits: NcPersistenceLimits, output: *mut NcRawSharedOwner<IUnknown>,
) -> NcStatus {
    if output.is_null() || !output.is_aligned() {
        return NC_E_POINTER;
    }
    // SAFETY: all native input borrows are live for the complete call.
    match unsafe { restore_graph(registry, format, context, bytes, length, limits, false) } {
        Ok(RestoredRoot::Arc(owner)) => {
            // SAFETY: success alone initializes one caller-owned transfer.
            unsafe { output.write(owner.into_raw()) };
            NC_OK
        }
        Ok(RestoredRoot::Box(_)) => unreachable!("shared restore selects the shared root"),
        Err(status) => status.normalize_error(),
    }
}

/// Transfers the unique boxed root of an admitted graph.
///
/// # Safety
/// The registry, format, context, input and result satisfy the native restore slot.
unsafe extern "C" fn restore_box(
    registry: *const NcPersistenceContext, format: NcRawSharedBorrow<ISerializationFormatAbi>, context: NcRawSharedBorrow<IUnknown>,
    bytes: *const u8, length: usize, limits: NcPersistenceLimits, output: *mut ComRaw<IUnknown>,
) -> NcStatus {
    if output.is_null() || !output.is_aligned() {
        return NC_E_POINTER;
    }
    // SAFETY: all native input borrows are live for the complete call.
    match unsafe { restore_graph(registry, format, context, bytes, length, limits, true) } {
        Ok(RestoredRoot::Box(owner)) => {
            // SAFETY: success alone initializes one caller-owned transfer.
            unsafe { output.write(owner.into_raw()) };
            NC_OK
        }
        Ok(RestoredRoot::Arc(_)) => unreachable!("boxed restore selects the boxed root"),
        Err(status) => status.normalize_error(),
    }
}

/// Establishes the checked native borrows before opening any selected codec session.
///
/// # Safety
/// Present inputs provide the registry, shared backing and readable bytes required by the ABI.
unsafe fn restore_graph(
    registry: *const NcPersistenceContext, format: NcRawSharedBorrow<ISerializationFormatAbi>, context: NcRawSharedBorrow<IUnknown>,
    bytes: *const u8, length: usize, limits: NcPersistenceLimits, boxed: bool,
) -> Result<RestoredRoot, NcStatus> {
    if registry.is_null() || !registry.cast::<ObjectFactoryRegistry>().is_aligned() || (bytes.is_null() && length != 0) {
        return Err(NC_E_POINTER);
    }
    if length > limits.bytes || length > isize::MAX as usize || bytes.addr().checked_add(length).is_none() {
        return Err(NC_E_OUT_OF_RANGE);
    }
    let budget = GraphBudget::new(limits.codec(), limits.graph());
    budget.check_root()?;
    // SAFETY: context storage belongs to this host and stays shared-borrowed during restore.
    let registry = unsafe { &*registry.cast::<ObjectFactoryRegistry>() };
    // SAFETY: the native arguments promise genuine shared backing for complete pairs.
    let source = unsafe { SharedBorrow::try_from_raw(format) }?;
    let context = if context.view.object.is_null() && context.view.vtable.is_null() {
        None
    } else {
        Some(unsafe { SharedBorrow::try_from_raw(context) }?)
    };
    let bytes = if length == 0 { &[] } else {
        // SAFETY: the input's shape and extent are checked and its producer keeps it live.
        unsafe { slice::from_raw_parts(bytes, length) }
    };
    restore(&registry.constructors, source.query_ref()?, bytes, context, budget, boxed)
}

/// Admits one shared reader from linked code.
///
/// # Safety
/// The context and provider satisfy the lifetime contract of this native slot.
unsafe extern "C" fn register_arc(context: *mut NcPersistenceContext, info: *const NcObjectTypeInfo, alias: NcGuid, read: Option<NcReadArc>) -> NcStatus {
    let Some(read) = read else { return NC_E_POINTER };
    unsafe { register_class(context, info, alias, RegisteredFactory::Arc(read)) }
}

/// Admits one boxed reader from linked code.
///
/// # Safety
/// The context and provider satisfy the lifetime contract of this native slot.
unsafe extern "C" fn register_box(context: *mut NcPersistenceContext, info: *const NcObjectTypeInfo, alias: NcGuid, read: Option<NcReadBox>) -> NcStatus {
    let Some(read) = read else { return NC_E_POINTER };
    unsafe { register_class(context, info, alias, RegisteredFactory::Box(read)) }
}

/// Borrows the context exclusively through one class admission.
///
/// # Safety
/// A present context belongs to this table and the provider keeps its inputs live.
unsafe fn register_class(context: *mut NcPersistenceContext, info: *const NcObjectTypeInfo, alias: NcGuid, constructor: RegisteredFactory) -> NcStatus {
    if context.is_null() || !context.cast::<ObjectFactoryRegistry>().is_aligned() {
        return NC_E_POINTER;
    }
    // SAFETY: the native call promises an exact exclusive borrow for this operation.
    let registry = unsafe { &mut *context.cast::<ObjectFactoryRegistry>() };
    unsafe { registry.constructors.register(info, alias, constructor) }.map_or_else(NcStatus::normalize_error, |()| NC_OK)
}

/// Admits the linked provider's complete table before publishing any entry.
///
/// # Safety
/// The context and provider satisfy the lifetime contract of this native slot.
unsafe extern "C" fn import_static(context: *mut NcPersistenceContext, provider: *const NcPersistenceConstructors) -> NcStatus {
    if context.is_null() || !context.cast::<ObjectFactoryRegistry>().is_aligned() {
        return NC_E_POINTER;
    }
    // SAFETY: the native call promises an exact exclusive borrow for this operation.
    let registry = unsafe { &mut *context.cast::<ObjectFactoryRegistry>() };
    unsafe { registry.constructors.import(provider, None) }.map_or_else(NcStatus::normalize_error, |()| NC_OK)
}

/// Imports the optional table of one plugin issued by this host.
unsafe extern "C" fn register_plugin(context: *mut NcPersistenceContext, issuer: *const NcPluginApi, ordinal: NcPluginRegistration) -> NcStatus {
    if context.is_null() || !context.cast::<ObjectFactoryRegistry>().is_aligned() {
        return NC_E_POINTER;
    }
    if !ptr::eq(issuer, &super::RUNTIME_API) {
        return NC_E_INVALID_ARG;
    }
    let (id, get) = {
        let catalog = RuntimeState::global().read_catalog();
        let Some(plugin) = catalog.plugin_at(ordinal) else { return NC_E_NOT_FOUND; };
        let get = match plugin.origin {
            PluginOrigin::Static | PluginOrigin::Dynamic { constructors: Ok(None), .. } => return NC_E_NOT_FOUND,
            PluginOrigin::Dynamic { constructors: Ok(Some(get)), .. } => get,
            PluginOrigin::Dynamic { constructors: Err(status), .. } => return status.normalize_error(),
        };
        (plugin.descriptor.id(), get)
    }; // The pinned function is called outside the catalog guard.
    let mut provider = ptr::null();
    // SAFETY: the selected namespace and catalog provenance supply this exact getter.
    let status = unsafe { get(&mut provider) };
    if status.is_err() {
        return status.normalize_error();
    }
    // SAFETY: the caller grants exclusive access, and success grants the table
    // and its referenced lifetime according to the native provider contract.
    let registry = unsafe { &mut *context.cast::<ObjectFactoryRegistry>() };
    unsafe { registry.constructors.import(provider, Some(id)) }.map_or_else(NcStatus::normalize_error, |()| NC_OK)
}

/// Allocates an empty registry in this runtime and transfers its opaque ownership.
///
/// # Safety
/// Non-null `out` must be writable for one context pointer and not alias live runtime data.
unsafe extern "C" fn create_context(out: *mut *mut NcPersistenceContext) -> NcStatus {
    if out.is_null() || !out.is_aligned() {
        return NC_E_POINTER;
    }
    // SAFETY: The output is writable even if allocation is refused.
    unsafe { out.write(ptr::null_mut()) };
    let layout = Layout::new::<ObjectFactoryRegistry>();
    // SAFETY: The context owns nonzero-sized registry fields with this exact layout.
    let storage = unsafe { std::alloc::alloc(layout) }.cast::<ObjectFactoryRegistry>();
    if storage.is_null() {
        return NC_E_OUT_OF_MEMORY;
    }
    // SAFETY: The returned allocation is writable and the context is initialized once.
    unsafe {
        storage.write(ObjectFactoryRegistry::new());
        out.write(storage.cast());
    }
    NC_OK
}

/// Consumes the unique context owner and releases all retained factories locally.
///
/// # Safety
/// Non-null `context` must be a live allocation from this table, with no active
/// calls or aliases that will be used again. It must be on its creating thread.
unsafe extern "C" fn destroy_context(context: *mut NcPersistenceContext) {
    if !context.is_null() {
        // SAFETY: Context ownership returns the original Box to its allocator.
        unsafe { drop(Box::from_raw(context.cast::<ObjectFactoryRegistry>())) };
    }
}

/// Registers a borrowed factory. The registry retains it when the recipe is vacant.
///
/// # Safety
/// Context is exclusively borrowed on its creating thread. The caller provides
/// the typed factory owner for the call. Reentry preserves both borrows.
unsafe extern "C" fn register_object_factory(context: *mut NcPersistenceContext, id: NcGuid, factory: &ComArc<ObjectFactoryAbi>) -> NcStatus {
    if context.is_null() {
        return NC_E_POINTER;
    }
    // SAFETY: The ABI requires exclusive context access for this operation.
    let registry = unsafe { &mut *context.cast::<ObjectFactoryRegistry>() };
    match registry.register(id, factory) {
        Ok(()) => NC_OK,
        Err(status) => status.normalize_error(),
    }
}

/// Delivers one completed document through a synchronous caller-owned byte sink.
///
/// # Safety
/// The root and byte sink satisfy the stable-view and lifetime requirements of
/// [`NcPersistenceApi::save_object_tree`]. The sink must not unwind across the ABI.
unsafe extern "C" fn save_object_tree(
    object: &ComArc<IUnknown>,
    limits: NcPersistenceLimits,
    write: Option<NcPersistenceWriteBytes>,
    user_data: *mut c_void,
) -> NcStatus {
    let write = match write {
        Some(write) => write,
        None => return NC_E_POINTER,
    };
    match save_object_tree_with_limits(object, limits.into()) {
        Ok(bytes) => {
            // SAFETY: The vector remains live for this single synchronous copy;
            // ownership stays in the runtime even if the receiver reports failure.
            unsafe { write(user_data, bytes.as_ptr(), bytes.len()) }
        }
        Err(status) => status.normalize_error(),
    }
}

/// Validates a bounded byte view, reconstructs a full tree and transfers its root.
///
/// # Safety
/// Context is shared-borrowed on its creating thread for the complete call.
/// Input is readable for len bytes and output accepts one distinct pointer write.
unsafe extern "C" fn restore_object_tree(
    context: *const NcPersistenceContext,
    bytes: *const u8,
    len: usize,
    limits: NcPersistenceLimits,
    out: *mut ComArc<IUnknown>,
) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    if context.is_null() || (len != 0 && bytes.is_null()) {
        return NC_E_POINTER;
    }
    // Reject impossible slice sizes before constructing a Rust reference. The
    // document budget is checked here as well as by the binary decoder.
    if len > isize::MAX as usize || len > limits.bytes {
        return NC_E_INVALID_ARG;
    }
    let bytes = match len {
        0 => &[],
        // SAFETY: The input contract and bounds check establish a valid slice.
        _ => unsafe { slice::from_raw_parts(bytes, len) },
    };
    // SAFETY: The ABI caller provides this exact runtime allocation immutably.
    let registry = unsafe { &*context.cast::<ObjectFactoryRegistry>() };
    match registry.restore_object_tree_with_limits(bytes, limits.into()) {
        Ok(root) => {
            // SAFETY: The writable slot receives ownership of this root owner.
            unsafe { out.write(root) };
            NC_OK
        }
        Err(status) => status.normalize_error(),
    }
}

#[cfg(test)]
mod tests {
    //! Raw callers receive deterministic failures before invalid inputs are read.

    use super::*;
    use neocogi_com::persistence::Limits;

    /// Rejects invalid arguments without modifying restore output storage.
    #[test]
    fn invalid_arguments_never_publish_a_context_or_root() {
        let limits = Limits::default().into();
        let mut context = ptr::null_mut();
        let sentinel = neocogi_com::ComRaw::<IUnknown> {
            object: ptr::dangling_mut(),
            vtable: ptr::null(),
        };
        let mut root = sentinel;
        let output = ptr::from_mut(&mut root).cast();
        // SAFETY: Null arguments deliberately exercise defensive rejection; all
        // non-null output slots and the allocated context remain valid here.
        unsafe {
            assert_eq!(create_context(ptr::null_mut()), NC_E_POINTER);
            assert_eq!(create_context(&mut context), NC_OK);
            assert!(!context.is_null());
            assert_eq!(restore_object_tree(context, ptr::null(), 1, limits, output), NC_E_POINTER);
            assert_eq!(root, sentinel);
            assert_eq!(restore_object_tree(ptr::null(), ptr::null(), 0, limits, output), NC_E_POINTER);
            assert_eq!(root, sentinel);
            assert_eq!(restore_object_tree(context, ptr::dangling(), usize::MAX, limits, output), NC_E_INVALID_ARG);
            assert_eq!(root, sentinel);
            destroy_context(context);
            destroy_context(ptr::null_mut());
        }
    }
}
