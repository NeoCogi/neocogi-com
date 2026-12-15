//! Implementation and persistence procedures for NeoCogi COM.
//!
//! IDL compiles callable and value contracts to complete Rust through the typed
//! backend. This crate adds concrete object allocation, typed plugin acquisition
//! and format-independent persistence derives to ordinary Rust application types.

use proc_macro::TokenStream;
use syn::{DeriveInput, ItemStruct, parse_macro_input};

/// Derives statically typed decoding through the selected format.
///
/// The decoder requests struct fields by their authored names in declaration
/// order and probes enums by case name and ordinal. On a named struct,
/// `#[com_deserialize(default)]` retains `Default` values for fields the format
/// reports absent. JSON looks up named fields, while NCB can omit only a
/// trailing suffix. Malformed present data is an error.
/// IDL records receive their codecs directly from the resolved declaration.
/// These derives apply to ordinary Rust persistence values.
#[proc_macro_derive(ComDeserialize, attributes(com_deserialize))]
pub fn derive_com_deserialize(item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as DeriveInput);
    match neocogi_idl::codegen::expand_com_deserialize_derive(input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

/// Derives field-by-field serialization for owned initialization records and enums.
/// Supplies counted fields and named, ordinal cases to the selected format.
#[proc_macro_derive(ComSerialize, attributes(com_deserialize))]
pub fn derive_com_serialize(item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as DeriveInput);
    match neocogi_idl::codegen::expand_com_serialize_derive(input) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}

/// Derives one typed graph field codec for a concrete Rust struct or enum.
/// Each saved field must implement PersistField. Skipped fields use Default
/// during reconstruction. Use `#[com_persist(skip)]` on those fields and
/// `#[com_persist(name = "app.Value")]` for a stable nominal identity.
/// A renamed SDK dependency can use `#[com_persist(neocogi_com = path)]`.
#[proc_macro_derive(PersistField, attributes(com_persist))]
pub fn derive_persist_field(item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as DeriveInput);
    match neocogi_idl::codegen::expand_persist_field_derive(input) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}

/// Defines concrete COM object storage for a Rust implementation struct.
///
/// A bare `Interface` path implements one IDL interface without
/// repeating its identity, threading, or required protocol list.
/// `interfaces(...)` exposes multiple implemented interfaces on the same
/// object. The implementation must satisfy each interface's signed `Send` and
/// `Sync` requirements. Each handle uses the requirements of its own interface.
///
/// ```text
/// #[com_object(Calculator)]
/// pub struct CalculatorObject {
///     value: i32,
/// }
///
/// #[com_object(interfaces(IProcessor))]
/// struct Processor {
///     pending: bool,
/// }
/// ```
///
/// The generated allocation owns the Rust value and its lifetime header.
/// Queryable interfaces use static tables. Shared implementations use `ComArc::new`.
/// Implementations declared with `ownership = exclusive` use `ComBox::new`.
/// The storage policy controls ownership and method admission. Each interface
/// defines its own ABI signature and thread permissions.
///
/// Use `persist = false` for a live resource such as a channel or codec session.
/// This keeps ordinary class identity and omits both the persistence interface
/// and the saved schema. Its fields need no persistence attributes or bounds.
///
/// By default concrete structs supply `IPersistable::write` and `read_fields` for their
/// declared saved state. Named fields use their Rust names, tuple fields use
/// their original decimal positions, and a unit struct writes an empty record.
/// Mark runtime-only fields with `#[com_persist(skip)]`. Conditional tuple
/// fields must follow all saved fields. Application constructors use the tuple
/// from `read_fields` to rebuild the value and initialize skipped state.
/// Use `restore` to generate ReadObject with default skipped fields. The optional
/// `after_deserialize = Self::rebuild` hook accepts `&mut self` and returns
/// `Result<(), NcStatus>` before allocation or weak assignment. The value must
/// already be safe to drop on failure. Retain custom readers for private setup.
///
/// The Rust module and struct path supplies the implicit saved class name. Use
/// `persist = "example.Class"` to give the class a stable qualified name across
/// a Rust move or rename, and to distinguish same-named local declarations.
/// An open generic object keeps its ordinary COM identity. Declare a named
/// concrete object for a specialization that will be registered for restore.
#[proc_macro_attribute]
pub fn com_object(attr: TokenStream, item: TokenStream) -> TokenStream {
    let args = parse_macro_input!(attr as neocogi_idl::codegen::ObjectArgs);
    let input = parse_macro_input!(item as ItemStruct);
    neocogi_idl::codegen::expand_com_object(args, input).into()
}

/// Describes one plugin using a safe typed acquisition function.
/// The function takes one supplied `RuntimeHandle` argument and explicitly returns
/// `Result<ComArc<RootAbi>, NcStatus>`.
/// The signed interface supplies the root identity,
/// ABI signature and threading. `name` derives the plugin ID;
/// optional `version` defaults to the Cargo package version. Explicit
/// `dependencies = [PLUGIN_ID, ...]` lists up to 1,024 hard registration dependencies.
///
/// Generates `plugin_descriptor()` for static registration and, under the
/// implementation's `dynamic-plugin` feature, `nc_get_plugin_descriptor` for a DLL.
/// The implementation owns initialized storage; acquisition transfers one owner and
/// may return a retained instance. No singleton or object-construction policy
/// is imposed on ordinary interface methods.
#[proc_macro_attribute]
pub fn plugin(attr: TokenStream, item: TokenStream) -> TokenStream {
    let args = parse_macro_input!(attr as neocogi_idl::codegen::PluginArgs);
    let input = parse_macro_input!(item as syn::ItemFn);
    match neocogi_idl::codegen::expand_plugin(args, input) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}

/// Initializes the selected host implementation and supplies `RuntimeHandle` to main.
///
/// Apply to a safe synchronous `fn main(runtime: RuntimeHandle)` with the ordinary
/// Rust return type (`()`, `ExitCode` or a supported `Result`). The generated
/// entry calls `initialize_runtime() -> RuntimeHandle` on the explicit
/// `neocogi_com_host` dependency; facade features never select
/// that implementation. Services survive main's return for scheduled callbacks.
/// Reusable libraries and plugins receive access rather than using this macro.
/// `neocogi_com = path` selects a renamed `neocogi-com-sdk` dependency.
/// `neocogi_com_host = path` selects a renamed `neocogi-com-host` dependency.
/// A selected module must return an already admitted handle; the macro never
/// adopts raw service pointers on behalf of that module.
#[proc_macro_attribute]
pub fn com_main(attr: TokenStream, item: TokenStream) -> TokenStream {
    let args = parse_macro_input!(attr as neocogi_idl::codegen::MainArgs);
    let input = parse_macro_input!(item as syn::ItemFn);
    match neocogi_idl::codegen::expand_com_main(args, input) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}
