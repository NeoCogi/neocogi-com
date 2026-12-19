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
//!     fn value(&self) -> u32;
//!     fn replace(&mut self, value: u32);
//! }
//! ```
//!
//! Its consuming crate runs `neocogi_idl::cargo::SharedSources`
//! from `build.rs` and includes its own generated module. The IDL module guide and
//! checkout `calculator` example in `tests/com` document a complete source/build/implementation flow.
//!
//! Concrete Rust state uses `com_object` with those generated interfaces.
//! An object can expose only the implicit `IUnknown` interface:
//!
//! ```
//! use neocogi_com_sdk::{com_object, ComBox, IUnknown};
//!
//! #[com_object(ownership = exclusive)]
//! struct Token;
//!
//! let owner = ComBox::<IUnknown>::new(Token);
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
//! NCIDL records and enums share their ABI layout when every field supports
//! it. [`ComValue`] supplies an explicit `AbiRepr` and typed backing `KeepAlive`.
//! Copied positions require self-contained [`ComInlineValue`] wires. Owning
//! records use [`NcValueRef`] for synchronous borrowing. A receiver explicitly
//! acquires owned fields with `to_owned()` to keep them beyond that call.
//! Identity borrowing requires a recursive layout and validity proof.
//!
//! Readable buffers use [`NcCopyFromBufferOffset`]. Write-only outputs use
//! `NcOutputBuffer` or [`NcOutput::from_slots`]; generated implementations receive an
//! [`NcOutputWriter`]. Old destination bytes are never input. Producers
//! guarantee valid elements on success. Callers check each reported count
//! and publish shared layouts without rescanning the prefix. Plain methods
//! consume a [`PreparedOutput`] reserved before dispatch. Fallible wrappers
//! take [`NcOutput`] and perform reservation before transferring owners.
//! Matched inline values have no private traversal limit. Explicit acquisition
//! of indirect data can still use a shared [`ValueBudget`].
//!
//! Ordinary native methods return void. A non-unit method initializes a
//! caller-supplied wire result on every normal return. Only a bundled outer
//! [`ComResult`] with [`NcStatus`] as its error reports recoverable failure.
//! Scoped getters deliver their value synchronously by callback.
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
pub use idl_metadata::NcAbiReceiver;
mod object;
mod runtime_handle;
pub use runtime_handle::RuntimeHandle;
pub mod persistence;
#[cfg(feature = "alloc")]
pub use persistence::Persisted;
#[cfg(all(feature = "alloc", feature = "macros"))]
pub use neocogi_com_macros::Persisted;
#[cfg(feature = "runtime")]
mod runtime;

#[cfg(all(test, feature = "std"))]
mod tests;

pub use neocogi_com::lifetime;
#[cfg(feature = "test-support")]
#[doc(hidden)]
pub use neocogi_com::testing;
pub use neocogi_com::ComBox;
pub use neocogi_com::{ComOption, ComResult};
pub use neocogi_com::{NcCopyFromBufferOffset, ComWeak, NcSharedWeakBorrow, NcSharedWeakRaw};
pub use neocogi_com::{NcHostApi, validate_host_api};
#[cfg(feature = "alloc")]
pub use data::{ComBytesExt, ComStringExt, NC_COM_DEFAULT_OWNED_COPY_MAX_BYTES, NcBytes, NcString};
#[cfg(feature = "macros")]
pub use neocogi_com_macros::{ComDeserialize, ComSerialize, com_object, com_main, plugin};
#[cfg(feature = "alloc")]
pub use neocogi_com::format_abi_signature;
pub use neocogi_com::NC_COM_MAX_PLUGINS;
pub use neocogi_com::{
    AbiPlainValue, AbiType, ComRustInterface, ComDeserialize, ComSerialize, ComInterface, ComMut, ComArc, ComRaw, ComRef, ComInterfacePointer, IID_INC_BYTES,
    IID_INC_STRING, IID_IUNKNOWN, INcBytesAbi, INcBytesVTable, INcStringAbi, INcStringVTable, IUNKNOWN_INTERFACE_ID, IUNKNOWN_QUALIFIED_NAME, IUnknown,
    IUnknownVTable, NC_COM_ABI_MAGIC, NC_COM_ABI_VERSION, NC_COM_GUID_NAMESPACE, NC_COM_MAX_PLUGIN_DEPENDENCIES, NC_COM_RUNTIME_MAX_ACTIVE_DEBUG_MESSENGERS,
    NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS, NC_DEBUG_SEVERITY_ALL, NC_DEBUG_SEVERITY_ERROR, NC_DEBUG_SEVERITY_INFO, NC_DEBUG_SEVERITY_WARNING,
    NC_DEBUG_TYPE_ALL, NC_DEBUG_TYPE_PLUGIN, NC_DEBUG_TYPE_RUNTIME, NC_DEBUG_TYPE_VALIDATION, NC_DESCRIPTOR_QUALIFIED_NAME_MAX_LEN,
    NC_DESCRIPTOR_VERSION_MAX_LEN, NC_E_ABI_VERSION, NC_E_BUSY, NC_E_CLOSED, NC_E_DROPPED, NC_E_INSUFFICIENT_BUFFER, NC_E_INVALID_ARG, NC_E_INVALID_TAG,
    NC_E_LOAD_FAILED, NC_E_NOINTERFACE, NC_E_NOT_FOUND, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE, NC_E_POINTER, NC_GET_PLUGIN_DESCRIPTOR_SYMBOL, NC_GUID_NIL,
    NC_OK, NcAbiDigest, NcAbiThreadingMode, NcAbiType, NcAcquirePluginFactory, NcDebugApi, NcDebugCallback, NcDebugMessage, NcDebugMessengerCreateInfo,
    NcPluginDescriptor, NcGetPluginDescriptor, NcGuid, NcInspectPluginDescriptorCallback, NcInterfaceId, NcPersistenceApi, NcPersistenceContext,
    NcPersistenceLimits, NcPluginDependencyDescriptor, NcFactoryInfo, NcFactoryResult, NcBoundFactory, NcPluginInfo, NcPluginRegistration,
    NcQualifiedNameError, NcPluginApi, NcStaticUtf8, NcStatus, NcUtf8View, NcVersionTextError, ParseGuidError, QUALIFIED_NAME_INC_BYTES,
    QUALIFIED_NAME_INC_STRING, guid_from_qualified_name, __nc_check_plugin_contract, return_plugin_descriptor, validate_plugin_descriptor,
    validate_qualified_name, validate_version_text, validate_rust_path, NcRustPathError, NC_DESCRIPTOR_RUST_PATH_MAX_LEN,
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
    ComValue, ComValueType, ComInlineValue, NcValueRef, ValueBudget, ValueCost, ValueArray, ValueOption, ValueOptionPayload, ValueResult, ValueResultPayload,
    ValueSlice, encode_inline, decode_inline, write_inline, check_buffer_output, MAX_VALUE_BYTES, MAX_VALUE_COUNT, MAX_VALUE_DEPTH,
};
#[cfg(feature = "alloc")]
pub use neocogi_com::{ValueSequenceKeepAlive, encode_value_buffer, decode_value_buffer};

#[doc(hidden)]
pub use neocogi_com::{EncodedInput, DecodedInput};
pub use neocogi_com::{AcquiredOutput, NcOutput, NcOutputWriter, PreparedOutput};
#[cfg(feature = "alloc")]
pub use neocogi_com::NcOutputBuffer;

#[doc(hidden)]
pub use neocogi_com::{NcScopedCallback, __NcScopedCall, __NcScopedCallbackState, __NcScopedCompletion, __nc_run_scoped_callback, __nc_scoped_implementation};

/// Compile-time physical-prefix witnesses for generated scoped getter helpers.
#[doc(hidden)]
pub use neocogi_com::__NcScopedPrefix;

pub use neocogi_com::{NcRawSharedBorrow, NcRawSharedOwner, NcSharedBorrow};
