//! Portable ABI contracts and typed interface pointers for NeoCogi COM.
//!
//! This crate contains the small C-shaped binary contract shared by hosts and
//! plugins: status codes, GUIDs, `IUnknown`, descriptor metadata, host service
//! tables, read-only byte/string interfaces, and one native ABI version.
//! Allocation-backed objects live in `neocogi-com-sdk`. Process-global loading
//! and registry state live in `neocogi-com-host`.
//!
//! Plugin inspection exposes identity and dependency information. Interface discovery
//! compares the IID and precomputed digest. Method declarations stay in the local
//! bindings of the host and each implementation.
//!
//! [`ComDeserialize`] constructs local typed values through COM format objects.
//! [`serialization`] owns their checked interfaces and traversal facades;
//! Concrete codecs and owning document-session implementations live in the
//! explicit `neocogi-com-serialization` crate. Wire layouts and application
//! storage remain separate.
//!
//! SDK 0.5.0-wip-alpha.1 uses ABI v4, which is WORK IN PROGRESS (WIP).
//! Keep the native version at 4 through WIP, including incompatible changes.
//! Rebuild all participants from the same revision. Change or freeze the ABI
//! version only on explicit maintainer direction.

#![no_std]
#![deny(missing_docs)]

mod abi;
mod abi_hash;
mod array;
#[doc(hidden)]
pub use array::try_from_fn as __nc_try_array_from_fn;
#[doc(hidden)]
pub use abi_hash::__nc_abi_digest;
mod buffer;
mod method_names;
mod rust_interface;
pub mod serialization;
pub use method_names::{NC_COM_HANDLE_METHOD_NAMES, is_reserved_com_method};
mod generated_names;
pub use generated_names::{NcComDenseEnumMember, NcComInterfaceCompanion};
mod data;
mod deserialize;
mod factory_result;
mod guid;
mod lang;
mod method_result;
#[doc(hidden)]
pub use method_result::NcMethodResult;
mod plugin_descriptor;
mod serialize;
mod value;
mod value_cost;
pub use value_cost::ValueCost;
mod arc;
mod boxed;
mod metadata;
mod object;
mod owner_borrow;
pub use owner_borrow::{BoxBorrow, NcRawBoxedBorrow, SharedBorrow, WeakBorrow};
pub use lang::{ComOption, ComResult};
#[doc(hidden)]
pub use lang::{ComOptionTag, ComResultTag, NcInlineEnumSchema, __NC_LANG_BINDINGS, __NC_LANG_IDL_SOURCE};
/// Authoritative built-in object persistence source for the NCIDL compiler.
#[doc(hidden)]
pub const __NC_PERSISTENCE_IDL_SOURCE: &str = include_str!("../schemas/neocogi/com/persistence/objects.ncidl");

/// Authoritative built-in format source for the NCIDL compiler.
#[doc(hidden)]
pub const __NC_SERIALIZATION_IDL_SOURCE: &str = include_str!("../schemas/neocogi/com/serialization/formats.ncidl");

pub mod persistence;
pub use boxed::ComBox;
#[doc(hidden)]
pub use boxed::__NcBoxConstructor;
/// Common allocation header and non-generic strong/weak lifetime operations.
pub mod lifetime;
mod raw_handle;
mod scoped_result;
mod weak;
pub use weak::{ComWeak, NcSharedWeakBorrow, NcSharedWeakRaw};
mod output;
mod value_buffer;
pub use output::{AcquiredOutput, NcOutput, NcOutputWriter, PreparedOutput};
#[cfg(feature = "alloc")]
pub use output::NcOutputBuffer;
#[doc(hidden)]
mod abi_digest;
pub mod runtime_abi;
mod scalar_type;
mod status;

#[cfg(feature = "alloc")]
extern crate alloc;
#[cfg(any(test, feature = "std"))]
extern crate std;

pub use abi::{AbiPlainValue, AbiType};
pub use value::{
    encode_inline, decode_inline, check_buffer_output, ComValue, ComValueType, ComInlineValue, NcValueRef, ValueBudget, ValueArray, ValueOption, ValueOptionPayload, ValueResult,
    ValueResultPayload, ValueSlice, MAX_VALUE_BYTES, MAX_VALUE_COUNT, MAX_VALUE_DEPTH,
};
#[cfg(feature = "alloc")]
pub use value::{ValueSequenceKeepAlive, encode_value_buffer, decode_value_buffer};
pub use buffer::{NcCopyFromBufferOffset};
pub use rust_interface::{ComRustInterface, ComInterfacePointer, __NcScopedPrefix};
pub use data::{IID_INC_BYTES, IID_INC_STRING, INcBytesAbi, INcBytesVTable, INcStringAbi, INcStringVTable, QUALIFIED_NAME_INC_BYTES, QUALIFIED_NAME_INC_STRING};
pub use serialize::ComSerialize;
pub use deserialize::ComDeserialize;
pub use guid::{NC_COM_GUID_NAMESPACE, NC_GUID_NIL, NcGuid, ParseGuidError, guid_from_name, guid_from_qualified_name};
pub use abi_digest::NcAbiDigest;
pub use scalar_type::ScalarType;
#[cfg(feature = "alloc")]
pub use metadata::format_abi_signature;
pub use metadata::{
    NC_COM_ABI_MAGIC, NC_COM_ABI_VERSION, NC_DESCRIPTOR_QUALIFIED_NAME_MAX_LEN, NC_DESCRIPTOR_VERSION_MAX_LEN, NC_DESCRIPTOR_RUST_PATH_MAX_LEN,
    NcRustPathError, validate_rust_path, NcAbiThreadingMode, NcAbiType, NcInterfaceId, NcPluginDependencyDescriptor, NcQualifiedNameError, NcStaticUtf8,
    NcVersionTextError, validate_qualified_name, validate_version_text,
};
pub use object::{
    __nc_find_interface, __NcSupportedBy, ComInterface, ComObject, IID_IUNKNOWN, IUNKNOWN_INTERFACE_ID, IUNKNOWN_QUALIFIED_NAME, IUnknown, IUnknownVTable,
    NcObjectUnknownVTable, TypeId,
};
pub use raw_handle::{ComRaw, NcRawSharedBorrow, NcRawSharedOwner};
#[doc(hidden)]
pub use arc::__NcSharedConstructor;
pub use arc::{ComMut, ComArc, ComRef, NcSharedBorrow};
pub(crate) use arc::raw;

#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub mod testing;
pub use runtime_abi::{
    NcPersistenceApi, NcPersistenceContext, NcPersistenceLimits, NC_COM_RUNTIME_MAX_ACTIVE_DEBUG_MESSENGERS, NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS,
    NC_DEBUG_SEVERITY_ALL, NC_DEBUG_SEVERITY_ERROR, NC_DEBUG_SEVERITY_INFO, NC_DEBUG_SEVERITY_WARNING, NC_DEBUG_TYPE_ALL, NC_DEBUG_TYPE_PLUGIN,
    NC_DEBUG_TYPE_RUNTIME, NC_DEBUG_TYPE_VALIDATION, NcDebugApi, NcDebugCallback, NcDebugMessage, NcDebugMessengerCreateInfo,
    NcInspectPluginDescriptorCallback, NcBoundFactory, NcFactoryInfo, NcPluginInfo, NcPluginRegistration, NcPluginApi, NcUtf8View, NcHostApi,
    validate_host_api,
};
pub use status::{
    NC_E_ABI_VERSION, NC_E_BUSY, NC_E_CLOSED, NC_E_DROPPED, NC_E_INSUFFICIENT_BUFFER, NC_E_INVALID_ARG, NC_E_INVALID_TAG, NC_E_LOAD_FAILED, NC_E_NOINTERFACE,
    NC_E_NOT_FOUND, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE, NC_E_POINTER, NC_OK, NcStatus,
};

#[doc(hidden)]
pub use metadata::{ComInterfaceTableEntry, __nc_count_object_interfaces, __nc_object_interface_vtables};
pub use factory_result::NcFactoryResult;

/// Shared limit for plugin registrations, planned artifacts and dependency
/// rows per descriptor. Each operation counts its own inputs independently.
pub const NC_COM_MAX_PLUGINS: usize = 1_024;

pub use plugin_descriptor::{
    NC_COM_MAX_PLUGIN_DEPENDENCIES, NC_GET_PLUGIN_DESCRIPTOR_SYMBOL, NcAcquirePluginFactory, NcPluginDescriptor, NcGetPluginDescriptor,
    __nc_check_plugin_contract, return_plugin_descriptor, validate_plugin_descriptor,
};

pub use value_buffer::{EncodedInput, DecodedInput};

#[doc(hidden)]
pub use scoped_result::{
    NcScopedCallback, __NcScopedCall, __NcScopedCallbackState, __NcScopedCompletion, __nc_run_scoped_callback, __nc_scoped_implementation,
};
