//! Process-global runtime implementation for `neocogi-com-sdk`.
//!
//! One append-only plugin catalog owns validated descriptors, borrowed hard
//! dependencies and registration provenance. Dynamic records retain their first
//! diagnostic path and borrow metadata/code from process-pinned native mappings. Static
//! records borrow process-lifetime code and metadata. No module identity,
//! module registry, class registry or runtime contract graph exists.
//! Registration validates metadata before the catalog write lock, then checks
//! dependencies, identity and capacity before publishing complete records.
//! Repeated descriptors reuse the first registration; distinct descriptors
//! claiming the same plugin GUID are rejected. Plugin code never runs under
//! the catalog lock. Inspection derives views from the authoritative records.
//!
//! Loading returns the issued plugin registration. Catalog inspection reports
//! plugin identity and origin paths. The host permits up to
//! [`neocogi_com::NC_COM_MAX_PLUGINS`] distinct registrations across both
//! origins and 64 simultaneous debug messengers. Live-load
//! failures diagnose and abort; static registration and debug capacity failures
//! return statuses. Caller-owned persistence contexts stay outside the catalog.
//!
//! The host role belongs to the final application that selects this package.
//! Interface callers and implementations share the separate `neocogi-com-sdk` SDK. A
//! implementation can call other implementations, and a host can implement callbacks. This
//! implementation uses SDK ownership/contracts with `std` and core raw
//! service records. The SDK's normal dependencies do not select this host.
//!
//! The Cargo package is `neocogi-com-host`; the Rust target is `neocogi_com_host`.
//! Native and browser applications link this rlib. The linked host provides immutable
//! C tables to every implementation, including during nested acquisition.
//! Pure ABI records remain in core; importing them creates no runtime state.
//! Graph persistence uses the format selected by the application and the
//! class constructors registered in its local context.

#![deny(missing_docs)]
#![deny(unsafe_op_in_unsafe_fn)]
// Rust 1.85 checks nested Vec storage recursively in the graph depth test.
#![cfg_attr(test, recursion_limit = "256")]

mod api;
mod debug;
mod descriptor;
mod factory_acquisition;
mod factory_registration;
mod inspection;
mod loader;
mod native_library;
mod persistence;
mod plugin_registry;
mod state;

pub use loader::{
    FactoryInspection, NC_COM_MAX_PLUGIN_PLAN_ARTIFACTS, PluginDependencyPlanError, PluginInspection, PluginLoadError, PluginLoadErrorKind,
    inspect_plugin_library, load_plugin_libraries, plan_plugin_load_order,
};

/// Initializes this linked host image and returns admitted, copyable service access.
///
/// The host owns the immutable tables, callback code and synchronized state for
/// the process/Wasm-instance lifetime. Repeated calls select that same owner,
/// invoke no implementation and load no library. Returning a typed handle keeps proof
/// of the complete service graph here; safe callers need not adopt raw pointers.
/// This implementation constructs its own typed tables with their current layouts.
pub fn initialize_runtime() -> neocogi_com_sdk::RuntimeHandle {
    let host = initialize_process();
    // SAFETY: this host owns HOST_API and every reachable table and callback as
    // immutable linked statics. RuntimeState is process-lived; shared catalog
    // and debug callbacks synchronize access. Persistence contexts retain their
    // explicit caller-owned, thread-local and exclusive-operation contract.
    unsafe { neocogi_com_sdk::RuntimeHandle::__from_validated_host_api(host) }
}

/// Initializes the selected host implementation and provides its canonical C API.
///
/// Initialization is empty, infallible and idempotent. It invokes no implementation,
/// loads no library and seeds no contract registry. State, immutable tables and
/// callback code remain valid for the process/Wasm-instance lifetime, including
/// after the application entry returns. Copies of the supplied access do not
/// create additional owners. Reusable libraries/plugins receive that access;
/// they do not select or initialize another implementation. Host catalog/debug
/// entrypoints synchronize concurrent calls; caller-owned persistence contexts
/// retain their thread-local and exclusive-operation requirements.
/// Ordinary Rust startup uses [`initialize_runtime`]; this raw description is
/// for code that explicitly works with the service ABI.
pub fn initialize_process() -> &'static neocogi_com_sdk::NcHostApi {
    let _ = state::RuntimeState::global();
    &api::HOST_API
}
