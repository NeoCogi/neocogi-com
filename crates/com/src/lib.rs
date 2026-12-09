//! Typed COM ownership, local implementation support and supplied runtime API wrappers.
//!
//! Cross-component contracts are `.ncidl` sources compiled by `neocogi-idl`.
//! The resolver binds names and computes identities and signatures. A shared
//! typed backend emits complete Rust traits, explicit C wires, codecs, interface-wrapper
//! views, implementation thunks and inspection metadata. No Rust declaration attribute
//! accepts another contract schema or an author-assigned signature.
//!
//! A contract source can declare:
//!
//! ```text
//!
//! interface ICounter {
//!     fn value(&self) -> Result<u32>;
//!     fn replace(&mut self, value: u32) -> Result<()>;
//! }
//! ```
//!
//! Its consuming crate runs `neocogi_idl::cargo::SharedSources`
//! from `build.rs` and includes its own generated module. The IDL module guide and
//! checkout `calculator` example in `tests/com` document a complete source/build/implementation flow.
//!
//! Concrete Rust state uses `com_object` with those generated interfaces.
//! The following runnable example uses the ordinary object-children contract:
//!
//! ```
//! use neocogi_com_sdk::{com_object, ComBox, ComArc, IUnknown, NcStatus, NC_E_OUT_OF_RANGE};
//! use neocogi_com_sdk::persistence::{IObjectChildren, IObjectChildrenAbi};
//!
//! #[com_object(neocogi_com_sdk::persistence::IObjectChildren, ownership = exclusive)]
//! struct EmptyChildren;
//! impl IObjectChildren for EmptyChildren {
//!     fn count(&self) -> Result<u32, NcStatus> { Ok(0) }
//!     fn get(&self, _: u32) -> Result<ComArc<IUnknown>, NcStatus> { Err(NC_E_OUT_OF_RANGE) }
//! }
//!
//! let owner: ComBox<IObjectChildrenAbi> = ComBox::new(EmptyChildren);
//! let children = owner.as_com_ref();
//! assert_eq!(children.count().unwrap(), 0);
//! drop(owner);
//! ```
//!
//! `ComArc::new` and `ComBox::new` construct the selected signed interface
//! from an initialized Rust value.
//! Interface projections share the allocation's object address and use static tables.
//!
//! [`ComArc`] owns a shared reference; [`ComBox`] owns the sole exclusive token.
//! [`ComRef`] provides shared target access. [`ComMut`] provides exclusive target access
//! for mutable receiver methods. A [`ComWeak`] promotes to shared ownership
//! while the value remains alive. A boxed target is accessed through the sole
//! owner or its live borrows.
//!
//! Generated callers use the same `handle.method()` syntax for owned and borrowed
//! handles, including inherited methods. Querying a projection compares its
//! exact identity and signature. Public method names occupied by handle helpers
//! are rejected by IDL using the core-owned member inventory.
//!
//! Application records and enums have ordinary native Rust layout. [`ComValue`]
//! supplies a separate explicit associated `AbiRepr` and typed backing `KeepAlive`.
//! Copied positions require self-contained [`ComInlineValue`] wires; owning
//! records use [`NcValueRef`] for synchronous borrowing. A receiver explicitly
//! acquires owned fields with `to_owned()` to keep them beyond that call.
//! Identity borrowing requires the codec's recursive layout and validity proof;
//! equal size alone does not make a native value a wire representation.
//!
//! Readable buffers use [`NcCopyFromBufferOffset`]. Write-only outputs use
//! `NcOutputBuffer` or [`NcOutput::from_slots`]; generated implementations receive an
//! [`NcOutputWriter`]. Old destination bytes are never input. Only a successful,
//! fully validated initialized prefix is published. Shared traversal budgets
//! charge actual selected fields; isolated consuming-output admission reserves
//! the declared maximum before any exclusive owner is accepted.
//!
//! [`ComSerialize`] and [`ComDeserialize`] traverse statically typed values through
//! [`serialization::ISerializerAbi`] and [`serialization::IDeserializerAbi`] COM
//! objects. `serialization::Format` selects a runtime format factory; NCB is
//! supplied by default. Derives send record field names and enum names/ordinals.
//! Packed records require an explicit aligned-field codec; live ABI layout is separate.
//!
//! A caller dispatches through an interface. The concrete Rust type defines its methods. Both
//! use this shared SDK. A host is the final assembly that additionally selects
//! `neocogi-com-host` to own its runtime services. Hosts can provide callbacks,
//! and plugins can call other implementations: caller/implementation roles describe calls.
//! This crate's normal dependencies are core and optional implementation macros.
//! The `runtime` feature adds API wrappers for supplied runtime tables, not a host.
//!
//! The host explicitly links `neocogi-com-host` and initializes its one catalog
//! through `#[com_main]`. A copyable [`RuntimeHandle`] provides access to that host's immutable
//! C operation tables. Plugin acquisition and reusable libraries receive it from
//! their caller; the facade selects no implementation or named-symbol discovery.
//! Caller-owned persistence registries and UI event queues retain their separate
//! ownership and do not replace the process-global plugin catalog.
//!
//! Default features are `std` and `macros`. `alloc` enables owned values and
//! output buffers; `macros` exports implementation/persistence procedures.
//! `runtime` enables runtime API wrappers and implies `std`; the handle itself needs neither.
//! With all defaults disabled, raw ABI types, persistence contracts and
//! allocation-free pointer/wrapper support remain available.

#![cfg_attr(not(feature = "std"), no_std)]
#![deny(missing_docs)]
#![deny(unsafe_op_in_unsafe_fn)]

#[cfg(feature = "alloc")]
#[doc(hidden)]
pub extern crate alloc as __alloc;

/// Emits generated stream helpers when this SDK provides allocation support.
#[cfg(feature = "alloc")]
#[doc(hidden)]
#[macro_export]
macro_rules! __nc_with_alloc {
    ($($item:item)*) => { $($item)* };
}

/// Leaves allocation-free generated contracts available to SDK consumers.
#[cfg(not(feature = "alloc"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __nc_with_alloc {
    ($($item:item)*) => {};
}

#[cfg(feature = "alloc")]
mod data;
/// Static descriptions of generated IDL interfaces, methods and value types.
pub mod idl_metadata;
mod object;
mod runtime_handle;
pub use runtime_handle::RuntimeHandle;
pub mod persistence;
#[cfg(feature = "runtime")]
mod runtime;

#[cfg(all(test, feature = "std"))]
mod tests;

pub use neocogi_com::lifetime;
#[cfg(feature = "test-support")]
#[doc(hidden)]
pub use neocogi_com::testing;
pub use neocogi_com::ComBox;
pub use neocogi_com::{NcCopyFromBufferOffset, ComWeak, NcSharedWeakBorrow, NcSharedWeakRaw};
pub use neocogi_com::{NcHostApi, validate_host_api};
#[cfg(feature = "alloc")]
pub use data::{ComBytesExt, ComStringExt, NC_COM_DEFAULT_OWNED_COPY_MAX_BYTES, NcBytes, NcString};
#[cfg(feature = "macros")]
pub use neocogi_com_macros::{ComDeserialize, ComSerialize, com_object, com_main, plugin};
#[cfg(feature = "alloc")]
pub use neocogi_com::{format_abi_signature, format_method_signature};
pub use neocogi_com::{
    __nc_abi_plain_type, __nc_abi_type, AbiPlainValue, AbiType, ComRustInterface, ComDeserialize, ComSerialize, ComInterface, ComMut, ComArc, ComRaw, ComRef,
    ComInterfacePointer, IID_INC_BYTES, IID_INC_STRING, IID_IUNKNOWN, INcBytesAbi, INcBytesVTable, INcStringAbi, INcStringVTable, IUNKNOWN_INTERFACE_ID,
    IUNKNOWN_QUALIFIED_NAME, IUnknown, IUnknownVTable, NC_ABI_PASSING_COM_REF_OUT, NC_ABI_PASSING_OPTIONAL_COM_REF_OUT, NC_ABI_PASSING_COM_MUT_OUT,
    NC_ABI_PASSING_OPTIONAL_COM_MUT_OUT, NC_ABI_PASSING_OPTIONAL_COM_MUT, NC_ABI_PASSING_SCOPED_COM_MUT_OUT, NC_ABI_PASSING_COM_ARC_OUT,
    NC_ABI_PASSING_SHARED_OWNER_BORROW, NC_ABI_PASSING_WEAK_OWNER_BORROW, NC_ABI_PASSING_BOXED_OWNER_BORROW, NC_ABI_PASSING_COM_BOX_IN,
    NC_ABI_PASSING_COM_BOX_OUT, NC_ABI_PASSING_COM_MUT, NC_ABI_PASSING_OPTIONAL_COM_ARC_OUT, NC_ABI_PASSING_OPTIONAL_COM_REF,
    NC_ABI_PASSING_SCOPED_COM_REF_OUT, NC_ABI_PASSING_COM_WEAK_OUT, NC_ABI_PASSING_COM_REF, NC_ABI_PASSING_COPY_FROM_BUFFER_OFFSET,
    NC_ABI_PASSING_COPY_TO_BUFFER_OFFSET, NC_ABI_PASSING_OUTPUT_BUFFER, NC_ABI_PASSING_OUT, NC_ABI_PASSING_BORROWED_VALUE, NC_ABI_PASSING_VALUE,
    NC_ABI_PASSING_VOID, NC_ABI_RECEIVER_MUTABLE, NC_ABI_RECEIVER_SHARED, NC_ABI_THREADING_THREAD_LOCAL, NC_ABI_THREADING_THREAD_SAFE,
    NC_ABI_THREADING_THREAD_SEND, NC_ABI_THREADING_THREAD_SYNC, NC_ABI_TYPE_AGGREGATE, NC_ABI_TYPE_BOOL, NC_ABI_TYPE_F32, NC_ABI_TYPE_F64, NC_ABI_TYPE_I8,
    NC_ABI_TYPE_I16, NC_ABI_TYPE_I32, NC_ABI_TYPE_I64, NC_ABI_TYPE_INTERFACE, NC_ABI_TYPE_ISIZE, NC_ABI_TYPE_NC_GUID, NC_ABI_TYPE_NC_STATUS, NC_ABI_TYPE_U8,
    NC_ABI_TYPE_U16, NC_ABI_TYPE_U32, NC_ABI_TYPE_U64, NC_ABI_TYPE_USIZE, NC_ABI_TYPE_VOID, NC_COM_ABI_MAGIC, NC_COM_ABI_VERSION, NC_COM_GUID_NAMESPACE,
    NC_COM_RUNTIME_MAX_ACTIVE_DEBUG_MESSENGERS, NC_COM_RUNTIME_MAX_DYNAMIC_PLUGINS, NC_DEBUG_SEVERITY_ALL, NC_DEBUG_SEVERITY_ERROR, NC_DEBUG_SEVERITY_INFO,
    NC_DEBUG_SEVERITY_WARNING, NC_DEBUG_TYPE_ALL, NC_DEBUG_TYPE_PLUGIN, NC_DEBUG_TYPE_RUNTIME, NC_DEBUG_TYPE_VALIDATION, NC_DESCRIPTOR_QUALIFIED_NAME_MAX_LEN,
    NC_DESCRIPTOR_VERSION_MAX_LEN, NC_E_ABI_VERSION, NC_E_BUSY, NC_E_CLOSED, NC_E_DROPPED, NC_E_INSUFFICIENT_BUFFER, NC_E_INVALID_ARG, NC_E_INVALID_TAG,
    NC_E_LOAD_FAILED, NC_E_NOINTERFACE, NC_E_NOT_FOUND, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE, NC_E_POINTER, NC_GET_PLUGIN_DESCRIPTOR_SYMBOL, NC_GUID_NIL,
    NC_OK, NcAbiDigest, NcAbiPassing, NcAbiPassingDescriptor, NcAbiReceiver, NcAbiThreadingMode, NcAbiType, NcAbiTypeDescriptor, NcAcquirePluginFactory,
    NcDebugApi, NcDebugCallback, NcDebugMessage, NcDebugMessengerCreateInfo, NcPluginDescriptor, NcGetPluginDescriptor, NcGuid,
    NcInspectPluginDescriptorCallback, NcInterfaceDescriptor, NcInterfaceId, NcMethodDescriptor, NcMethodParamDescriptor, NcPersistenceApi,
    NcPersistenceContext, NcPersistenceLimits, NcPersistenceWriteBytes, NcMethodReturnDescriptor, NcPluginDependencyDescriptor, NcFactoryInfo, NcFactoryResult,
    NcBoundFactory, NcPluginInfo, NcPluginRegistration, NcQualifiedNameError, NcPluginApi, NcStaticUtf8, NcStatus, NcUtf8View, NcVersionTextError,
    ParseGuidError, QUALIFIED_NAME_INC_BYTES, QUALIFIED_NAME_INC_STRING, guid_from_qualified_name, __nc_check_plugin_contract, return_plugin_descriptor,
    validate_plugin_descriptor, validate_qualified_name, validate_version_text, validate_rust_path, NcRustPathError, NC_DESCRIPTOR_RUST_PATH_MAX_LEN,
};
pub use object::ComExclusiveObject;
pub use neocogi_com::{BoxBorrow, ComObject, NcObjectUnknownVTable, NcRawBoxedBorrow, SharedBorrow, TypeId, WeakBorrow};
#[cfg(feature = "alloc")]
#[doc(hidden)]
pub use object::{__ComBoxedInner, __ComSharedInner};
#[doc(hidden)]
pub use neocogi_com::{__NcSupportedBy, __NcBoxConstructor, __NcSharedConstructor};
#[cfg(feature = "runtime")]
pub use runtime::{
    RuntimeDiagnostics, DebugMessenger, NC_COM_RUNTIME_MAX_ENUMERATION_ITEMS, NC_COM_RUNTIME_MAX_ENUMERATION_RETRIES, NC_COM_RUNTIME_MAX_INSPECTION_TEXT_BYTES,
    BoundRoot, FactoryInfo, PluginInfo, PluginOrigin, RegisteredPlugin,
};

#[doc(hidden)]
pub use neocogi_com::{ComInterfaceTableEntry, __nc_count_object_interfaces, __nc_object_interface_vtables, __nc_find_interface};

pub mod serialization;

/// Compile the runnable README examples against this crate's real public API.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme_examples {}

// Recursive value transport is independent of whether a value is used as a message.
pub use neocogi_com::{
    ComValue, ComValueType, ComInlineValue, NcValueRef, ValueBudget, ValueCost, ValueArray, ValueOption, ValueSlice, encode_inline, decode_inline,
    check_buffer_output, MAX_VALUE_BYTES, MAX_VALUE_COUNT, MAX_VALUE_DEPTH,
};
#[cfg(feature = "alloc")]
pub use neocogi_com::{ValueSequenceKeepAlive, encode_value_buffer, decode_value_buffer};

#[doc(hidden)]
pub use neocogi_com::{EncodedInput, DecodedInput};
pub use neocogi_com::{AcquiredOutput, NcOutput, NcOutputWriter, PreparedOutput};
#[cfg(feature = "alloc")]
pub use neocogi_com::NcOutputBuffer;

#[doc(hidden)]
pub use neocogi_com::{
    NcScopedResultCallback, __NcScopedCall, __NcScopedCompletion, __nc_scoped_implementation, __nc_with_scoped_mut_result, __nc_with_scoped_result,
};

/// Compile-time physical-prefix witnesses for generated scoped getter helpers.
#[doc(hidden)]
pub use neocogi_com::__NcScopedPrefix;

pub use neocogi_com::{NcRawSharedBorrow, NcRawSharedOwner, NcSharedBorrow};
