# NeoCogi COM

NeoCogi's component layer lets separately built Rust artifacts communicate
through an explicit C-shaped ABI. Rust-like IDL is the source of public contract
truth; generated COM interfaces carry calls, and plugins expose one typed root
factory.

SDK 0.5.0-wip-alpha.1 uses **WIP [ABI v4](abi.md)** with the
[current ABI specification](abi.md#abi-identities-and-versions). Its layouts and
callbacks are provisional. Published 0.3.0 uses ABI v2. Rebuild hosts, plugins,
and generated bindings from the same revision during WIP.
Follow the [plugin migration guide](guides/ABI_MIGRATION.md) for discovery and persistence changes.

For applications pinned to `0.4.0`, see the
[Rust names in the 0.4.0 release guide](https://github.com/NeoCogi/neocogi-com/blob/v0.4.0/docs/COM.md#rust-names-in-040).

## Component model

```text
IDL module -> generated Rust types + exact transitive signatures
plugin     -> private implementations + descriptor for one typed root factory
host       -> compiles contract types and requests the exact factory
runtime    -> registers plugins, checks factories, retains loaded libraries
```

Contract sources are resolved at build time; generated interfaces, vtables,
metadata, and signatures remain in their consumers.
`interface` describes callable behavior and required projections. Implementations
own private Rust state through `#[com_object]`; `#[plugin]` publishes a typed
acquisition function. Ordinary methods construct parameterized objects. A domain
may define its own observer contracts using the same callable interfaces.

The [plain-Cargo sample](../examples/com-plugin/README.md) builds the same
plugin as a shared library and as an rlib statically linked into a monolith.

See [IDL contract modules](contracts/IDL_MODULES.md) for authoring and native
builds, [component design](architecture/COM_DESIGN.md) for responsibility
boundaries, and [the current ABI specification](abi.md) for the binary model.

## Hosts, callers and implementations

A **host** is the final native executable or browser/Wasm assembly that selects
and initializes a linked `neocogi-com-host` implementation. Its Rust rlib,
`neocogi_com_host`, owns the plugin catalog, loading policy and host services.

An **interface caller** is any code that calls a COM
interface through a generated Rust interface wrapper, `ComArc`, `ComRef` or another
appropriate handle. It can live in the host, a plugin, or an ordinary library.
Calling an object directly requires its
interface contract and handle, not plugin registration or a runtime lookup on
each call.

A **implementation** implements interfaces and owns concrete object state. A **plugin**
packages an implementation behind a descriptor and typed root acquisition function. A
plugin may be dynamically loaded or statically linked into the host. The same
implementation can call another implementation, so it is a caller during those calls. A host
that implements an observer callback is an implementation of that callback interface.
These are roles in an interaction, not mutually exclusive kinds of Rust crate.

`neocogi-com` is the **portable base**. It defines the ABI records, typed
interface pointers, lifetime rules, value representations and serialization
traits. It can be used directly for ABI and fixed-buffer code.

`neocogi-com-sdk` is the **shared SDK** used by ordinary callers and implementations.
It reexports those same types and adds concrete object helpers, owned bytes and
strings, optional macros and wrappers over host services. Its
`RuntimeHandle` copies access to the linked host's immutable C service tables.

### Dependencies

Solid arrows show Cargo dependencies. The dashed arrows mark optional macro
support and a consumer's build dependency.

```mermaid
flowchart TD
    App[Host application] --> Host[neocogi-com-host]
    App --> SDK[neocogi-com-sdk]
    Implementation[Plugin or implementation] --> SDK
    Host --> SDK
    Host --> Base[neocogi-com]
    SDK --> Base
    SDK -.->|macros| Macros[neocogi-com-macros]
    Macros --> IDL[neocogi-idl]
    IDL --> Base
    Implementation -.->|build| IDL
```

| Assembly or package | Dependencies and purpose |
| --- | --- |
| Host application | `neocogi-com-sdk` with `runtime` and `macros` for runtime API wrappers and `com_main`, plus `neocogi-com-host` for the selected implementation. Static composition also adds the implementation's rlib. |
| Plugin/plugin | `neocogi-com-sdk` with the features needed for its objects and values. `macros` exposes `com_object` and `plugin`; `runtime` is needed only when it calls the supplied runtime API wrappers. It receives `RuntimeHandle` from bootstrap. |
| Ordinary interface caller | `neocogi-com-sdk` and its generated contract bindings, with `alloc`/`std` as its values require. Local interface calls do not need the host package or SDK `runtime` feature. |
| `neocogi-com-host` | `neocogi-com-sdk` with `default-features = false, features = ["std", "runtime"]` for ownership and host-facing wrappers; `neocogi-com` with `std` for raw service tables and validation. These dependencies identify one set of shared ABI types. |
| `neocogi-com-sdk` | `neocogi-com`, plus optional `neocogi-com-macros`. It has no host dependency, including when `runtime` is enabled or its unit tests run. Host-dependent integration tests live in the unpublished `tests/com` package. |
| Contract generation | A crate that generates bindings uses `neocogi-idl` in `[build-dependencies]`. The compiler itself depends on `neocogi-com`. Generated Rust uses `::neocogi_com_sdk`, so the consumer needs only the SDK as its normal COM dependency. |

The shared SDK remains usable with reduced features; all defaults disabled retain
its `no_std` interface/ownership surface. The host implementation requires `std`.
The Rust import roots are `neocogi_com`, `neocogi_com_sdk` and `neocogi_com_host`.

### Startup and calls

1. The final host explicitly depends on `neocogi-com-host` and uses
   `#[neocogi_com_sdk::com_main]`. The generated entry calls
   `neocogi_com_host::initialize_runtime()`, obtains an admitted `RuntimeHandle` and
   passes a `neocogi_com_sdk::RuntimeHandle` to the authored main body. Explicit
   `neocogi_com = path` selects an aliased SDK dependency.
   `neocogi_com_host = path` selects an aliased host or an initializer module.
2. The host registers a statically linked descriptor or loads an
   application-selected plugin library. Registration checks the descriptor and
   dependencies before publishing the plugin in that host's catalog.
3. The host binds the registered plugin to the requested factory IID and digest.
   Each acquisition through that binding invokes the plugin's bootstrap with
   the issuing host's API bundle. The implementation receives its `RuntimeHandle`
   and transfers one owning root interface reference on success.
4. The caller uses factory methods to create objects and calls their interfaces
   directly through generated method wrappers. Implementations can retain supplied runtime
   access when they need host services or nested plugin acquisition; those calls
   return to the same host-owned tables.
5. COM handles govern object lifetime independently of catalog registration.
   Dropping a typed interface handle releases its ownership as defined by its interface
   handle. Dynamically opened implementation code remains pinned for process lifetime,
   and the host's service tables remain valid after main returns.

For example, the [sample host](../examples/com-host) acquires the
[extent implementation](../examples/com-plugin), calls its factory, and supplies an
observer. The host is the caller of the extent object; the extent object is the
caller of the host's observer. Both use `neocogi-com-sdk`. Only the final application
selects `neocogi-com-host`. Inspection tools may also depend on the host package
for its descriptor/loader utilities without initializing a second catalog.

## IDL

The COM-owned [IDL compiler](../crates/idl) generates checked ABIs for ordinary values
and callable interfaces. Domains can define their own observer contracts, as in
the [standalone example](../examples/com-plugin/README.md).

IDL declares public values and interfaces; the [language reference](contracts/IDL_MODULES.md)
owns the accepted syntax. Construction surfaces are ordinary interfaces. Concrete
classes and plugin acquisition are Rust implementation concerns. All IDL
declarations and members are public by definition:

<!-- checked-example: idl -->
```ncidl
struct Extent {
    width: u32,
    height: u32,
}

interface IMeasured {
    fn extent(&self) -> Extent;
}

interface ExampleObject: IMeasured {
    fn resize(&self, extent: Extent);
}

interface ExampleFactory {
    fn create(&self, extent: Extent) -> ComArc<ExampleObject>;
}
```

The file path supplies the dotted module name. Declaration names preserve exact
casing, so `IWidget` in `neocogi/ui.ncidl` is `neocogi.ui.IWidget`.
Qualified names derive nominal identity without attributes; `#[id("UUID")]`
supplies an explicit one. Exact SHA-256 signatures detect contract changes.
An enum may select `u8`, `u16`, `u32`, `i8`, `i16`, or `i32` after its name;
the default is `u32`.

Each consumer is an ordinary Cargo crate with `build.rs`. The build helper tracks
the `.ncidl` source and transitive module graph, generates Rust bindings into
`OUT_DIR`, and publishes the graph through Cargo metadata. Ordinary Cargo
regenerates bindings after an IDL edit; no separate native artifact is built.

`neocogi_com_sdk::idl_metadata` supplies static descriptions that tools can read
without depending on the compiler. `InterfaceAbi::IDL_INTERFACE` describes
methods and their argument and result types. `Value::IDL_TYPE` provides the
declaration GUID, signature and shape. Each generated module exposes
`IDL_NAMES` for looking up canonical names and exact callable identities.
These records stay local to their defining binary. Applications define the
format and policy for any metadata they transport.
[Generated IDL metadata](contracts/IDL_MODULES.md#generated-idl-metadata)

## Implementing interfaces

`#[com_object(contract::Interface)]` associates private Rust storage with one
interface contract, including an interface whose methods create other objects:

<!-- checked-example: implementation -->
```rust,ignore
use neocogi_com_sdk::{ComArc, NcStatus, com_object};
use example_contracts::*;

/// Private state; shared COM ownership protects its allocation.
#[com_object(example_contracts::ExampleObject)]
struct ExampleObjectImpl {
    /// Current dimensions read through IMeasured.
    extent: core::cell::Cell<Extent>,
}

impl IMeasured for ExampleObjectImpl {
    /// Copies the current dimensions through the declared value codec.
    fn extent(&self) -> Extent {
        self.extent.get()
    }
}

impl ExampleObject for ExampleObjectImpl {
    /// Changes this shared field through its Rust Cell.
    fn resize(&self, extent: Extent) {
        self.extent.set(extent);
    }
}

/// Stateless root with the generated supplied-host bootstrap.
#[com_object(example_contracts::ExampleFactory)]
struct ExampleFactoryImpl;

impl ExampleFactory for ExampleFactoryImpl {
    /// Publishes one explicitly owned interface with initialized private state.
    fn create(&self, extent: Extent) -> ComArc<ExampleObjectAbi> {
        ComArc::new(ExampleObjectImpl { extent: extent.into() })
    }
}
```

Interfaces own public identity, threading, callable methods, and required
projections. Implementations own fields and method bodies; factory methods are the only public construction path.

Objects exposing several independent projections may use
`#[com_object(interfaces(IFoo, IBar))]`. Generated storage supplies `IUnknown`,
reference counting, exact interface selection, and call-access checks. All
shared facets own references to the same allocation. Its last shared release
destroys the concrete object regardless of the released facet. Use `&mut self`
for exclusive mutation. Shared `&self` methods get any field write permission
from the implementation's own cell or lock.

## Publishing a plugin

<!-- checked-example: plugin -->
```rust,ignore
/// Acquires one initialized implementation; returns its exact interface projection.
#[neocogi_com_sdk::plugin(name = "example.component", version = "1.0.0")]
fn acquire_root(_runtime: neocogi_com_sdk::RuntimeHandle) -> Result<neocogi_com_sdk::ComArc<example_contracts::ExampleFactoryAbi>, neocogi_com_sdk::NcStatus> {
    Ok(ComArc::new(ExampleFactoryImpl))
}
```

The plugin exports `nc_get_plugin_descriptor`. The descriptor includes the
native ABI version, plugin identity/version, hard dependencies, the signed factory
IID and signature, and one bootstrap pointer. Static assemblies call
`plugin_descriptor()` directly. Both paths borrow the plugin-authored
`NcPluginDescriptor`; neither acquires a factory. The runtime later returns
`PluginInfo` for inspection, adding registration origin and omitting bootstrap
code. Shared objects use `ComArc::new(initialized_value)`. The supplied-host
Rust acquisition function owns initialization and transfers one reference. A root
may be a finished service or an ordinary implementation with typed creation methods.

## Host acquisition

For a monolith, enable `neocogi-com-sdk/runtime`, directly depend on
`neocogi-com-host`, and retain that implementation in the final assembly.
Register the linked implementation before requesting its exact factory. The following complete function
accepts access supplied by the host entry and uses the declarations above:

<!-- checked-example: static-host -->
```rust,ignore
/// Executes bootstrap, construction, inherited reads and a mutable COM call.
fn static_example(runtime: neocogi_com_sdk::RuntimeHandle) -> Result<(), NcStatus> {
    let descriptor = plugin_descriptor();
    // SAFETY: linked plugin code and macro-generated static metadata remain
    // available for the process lifetime, including every returned COM handle.
    let plugin = unsafe { runtime.register_plugin_descriptor(descriptor) }?;
    let info = runtime.plugin_info(plugin.plugin_id())?
        .ok_or(neocogi_com_sdk::NC_E_NOT_FOUND)?;
    assert_eq!(info.factory.interface, descriptor.root_factory);
    assert_eq!(info.origin, neocogi_com_sdk::PluginOrigin::Static);
    let factory = plugin.acquire_root::<ExampleFactoryAbi>()?;
    let object = factory.create(Extent { width: 10, height: 20 });
    assert_eq!(object.extent(), Extent { width: 10, height: 20 });
    object.resize(Extent { width: 44, height: 31 });
    assert_eq!(object.extent(), Extent { width: 44, height: 31 });
    Ok(())
}
```

These four marked blocks are extracted verbatim by the IDL documentation test:
IDL resolution and Rust generation feed compilation of the implementation, plugin
export, bootstrap and actual calls. The `ignore` fence here avoids pretending
that one Rust block can run without its preceding generated contract.

```sh
cargo test -p neocogi-tooling-tests --test documentation
```

Native hosts use `runtime.load_plugin_library(path)` for an application-selected
trusted library, then call `acquire_root` on the returned `RegisteredPlugin`.
Applications starting from a GUID call `runtime.find_plugin(id)` first. Loading
is unsafe because the library contains native code. The
[plain-Cargo example](../examples/com-plugin/README.md) covers full shared
and monolithic builds rather than leaving that deployment setup implicit.

Loading validates the factory descriptor and hard dependencies before one
atomic registration. Plugin dependencies must already be registered; the
runtime never discovers or recursively loads their paths. Required live-load
failure is diagnosed and aborts rather than exposing partial state. Successful
libraries remain mapped until process exit.

The runtime supplies one complete plugin-operation table, plus debug and
caller-scoped persistence tables. Lookup and enumeration return the same complete
plugin description, including its exact factory contract, dependency GUIDs and
first static or dynamic origin. [Runtime contract](abi.md#runtime-and-global-registry)
For repeated acquisitions, call `bind_root::<FactoryAbi>()` once and
`acquire()` on the binding each time. Incompatible factory revisions fail
at binding, before bootstrap runs.
`neocogi-inspect` emits schema 14 with plugin/dependency/root-factory metadata,
without constructing objects. IDL tools retain build-time source inventories.

## Rust pointer equivalents

| Rust | COM | What it grants |
| --- | --- | --- |
| `&'a T` | `ComRef<'a, I>` | Shared method access for the borrow lifetime |
| `&'a mut T` | `ComMut<'a, I>` | Exclusive method access, with shorter shared or mutable reborrows |
| `Box<T>` | `ComBox<I>` | Sole ownership, with shared and exclusive borrows |
| `Arc<T>` and `std::sync::Weak<T>` | `ComArc<I>` and `ComWeak<I>` | Counted strong ownership and weak observation |

`I` names the interface used to call the implementation. The Arc analogy describes
ownership. `ComArc<I>` provides shared access, with no equivalent of `Arc::get_mut`.
Interior mutability belongs to the implementation. It can use `RefCell` for local
state or synchronization such as `Mutex` for shared state. Use `&self` for
shared storage and take the needed field access inside the implementation. Use
`&mut self` for whole-value exclusive access through a box or its mutable borrow.

## ABI rules

- Ordinary `extern "C"` vtable slots return void. The caller supplies
  a destination for every non-unit result. Scoped getters use a synchronous
  callback and return a native status.
- Compatibility requires both generated interface ID and exact ABI signature.
- Borrowed interface parameters provide access for the duration of the call.
- Owners and borrows use the same generated Rust method wrapper. Derived
  wrappers provide inherited lookup without generating another calling trait.
  These views are unsized, with private core storage: mutable lookup permits
  declared mutable calls but cannot replace the borrow source's object/table pair.
  Borrowing a view adds no lifecycle traffic. Wrapper references carry zero-length
  slice metadata. Method views and shared owners each take two words. The
  allocation header manages shared lifetime. Inherited views keep the original
  pair and use the checked base interface's wrapper and signed permissions. A shared query or a consuming boxed upcast selects
  an owning view with the exact base table.
- Plain methods expose the declared value directly. Plain unit requires no result slot. To report recoverable failures, declare
  `ComResult<T, Status>` and use `ComResult<T, NcStatus>` in Rust.
- A scoped getter returning `ComOption<&I>` gives the synchronous callback
  a `ComOption<ComRef<'_, IAbi>>`, including `ComOption::None` for absence.
- Copied records and payload enums use generated checked wire layouts.
- Variable-size values use call-scoped checked views that the receiver acquires;
  shared byte/string services can also cross as explicit COM owners.
- Borrowed bulk data uses explicit bounded pointer/count wrappers.
- Rust trait objects, `String`, `Vec<T>`, arbitrary references, allocator
  ownership, unwinding, and `Any` do not cross the ABI.

The signed interface determines each pointer's Rust `Send` and `Sync` bounds.
Rust checks those bounds and the lifetime of any borrow sent to a scoped worker.

`neocogi-idl` computes one SHA-256 fingerprint from the canonical typed
module graph, derives a distinct signature for each declaration, and embeds
the final 32-byte values. rustc compiles those constants and the complete typed
descriptors; it does not serialize or hash contracts. Dynamic and monolithic
assemblies therefore perform the same exact identity and signature checks
without a validation-mode build setting.

## Scoped borrows and explicit errors

A scoped provider keeps the borrowed value live while it calls its continuation.
Here the provider must report a conflicting mutable borrow, so the interface
declares `ComResult`.

<!-- checked-example: scoped-contract -->
```ncidl
interface IItem {}
interface IShelf {
    #[scoped]
    fn item(&self) -> ComResult<ComOption<&IItem>, Status>;
}
```

The provider passes the declared result to its continuation. The generated
`with_item` helper gives the caller's closure the complete `ComOption`,
including successful absence. Only `Some` grants a new borrow. A busy provider
returns `ComResult::Err(NC_E_BUSY)` and the caller's closure never runs.

<!-- checked-example: scoped-provider -->
```rust,ignore
use neocogi_com_sdk::{ComArc, ComOption, ComRef, ComResult, NcStatus, NC_E_BUSY, com_object};
use std::{cell::RefCell, rc::Rc};

#[com_object(IItem)]
struct Item;
impl IItem for Item {}

#[com_object(IShelf, persist = false)]
struct Shelf(Rc<RefCell<Option<ComArc<IItemAbi>>>>);

impl IShelf for Shelf {
    fn item<R>(
        &self,
        deliver: impl for<'a> FnOnce(ComResult<ComOption<ComRef<'a, IItemAbi>>, NcStatus>) -> R,
    ) -> R {
        let Ok(guard) = self.0.try_borrow() else {
            return deliver(ComResult::Err(NC_E_BUSY));
        };
        deliver(ComResult::Ok(guard.as_ref().map(ComArc::as_com_ref).into()))
    }
}
```

The closure returns a value independent of the borrow. The helper reports
the outcome through `ComResult<bool, NcStatus>`.

<!-- checked-example: scoped-caller -->
```rust,ignore
#[test]
fn check_shelf() {
    let slot = Rc::new(RefCell::new(None));
    let shelf = ComArc::<IShelfAbi>::new(Shelf(slot.clone()));
    let occupied = || IShelfAbi::with_item(shelf.as_com_ref(), |item| matches!(item, ComOption::Some(_)));
    assert_eq!(occupied(), ComResult::Ok(false));
    *slot.borrow_mut() = Some(ComArc::new(Item));
    assert_eq!(occupied(), ComResult::Ok(true));

    let _writer = slot.borrow_mut();
    assert_eq!(IShelfAbi::with_item(shelf.as_com_ref(), |_| -> bool { panic!("busy") }), ComResult::Err(NC_E_BUSY));
}
```

## Typed value serialization

`ComSerialize` and `ComDeserialize` traverse local typed values through COM
`ISerializer` and `IDeserializer` objects. A shared `ISerializationFormat` factory
creates exclusive document sessions; `Format::new` selects an application or
plugin implementation. `neocogi_com_serialization::ncb::format` selects the supplied
NCB implementation; the implementation rlib and thin dylib shim bundle optional
the optional `json` feature with unconditional NCB.
Generated records supply field names, and enum cases supply names and ordinals.
The same typed implementations support positional and named formats.

NCB conveniences preserve bounded, allocation-free fixed-buffer operations and
existing version-1 bytes. Owned cursors keep buffers behind COM ownership;
output and decoded strings use fresh caller-owned copies. The
[format contract](contracts/SERIALIZATION_FORMATS.md) owns lifecycle, limits,
errors and extensibility. [Object persistence](../crates/host/PERSISTENCE.md)
uses the caller's selected format and one receiver-free constructor per registered class.

## Crates

- `neocogi-com`: raw ABI layouts and traits (`no_std` by default).
- `neocogi-com-macros`: thin procedural entrypoints over IDL's shared backend.
- `neocogi-com-sdk`: typed object/data helpers and optional supplied runtime API wrappers.
- `neocogi-com-serialization`: reusable NCB/JSON codecs and static plugin descriptor.
- `nc-serialization`: thin native entry point for that rlib.
- `neocogi-com-host`: plugin catalog, loader, and persistence implementation;
  its Rust library target is `neocogi_com_host`.
- `neocogi-idl` under `crates/idl`: IDL parser/resolver, the shared `codegen`
  backend for contracts and Rust implementation macros, and Cargo build integration
  used directly by consuming libraries and applications.

The facade's defaults (`std`, `macros`) support local objects without linking a
runtime. `runtime` enables runtime API wrappers; every final native/browser host
explicitly links the `neocogi_com_host` rlib and supplies access to reusable libraries/plugins.
See the [feature and deployment table](../crates/com/README.md#features-and-scope).
The [core data guide](../crates/core/README.md#text-bytes-and-borrowed-storage) distinguishes
unsafe descriptor borrows such as `NcStaticUtf8::as_str` from owned string copies.

This runtime is trusted same-process native code, not a sandbox or plugin
marketplace. Applications own installation, trust, signatures, and path policy.

## Object persistence

`save_arc` and `save_box` write typed class fields through the caller's format.
`restore_arc` and `restore_box` select registered constructors by saved type
GUID. Shared references retain identity, weak references are assigned after
construction, and boxes are read inline. The host/plugin example supplies
the observer queue as a construction context.
[Persistence API](../crates/host/PERSISTENCE.md) · [Host/plugin example](../examples/com-plugin/README.md)

## Executed compatibility checks

The [compatibility matrix](abi.md#independent-build-compatibility) defines independent host/runtime and
plugin builds, mixed compiler/profile policies, relocated execution,
and the separate Miri/sanitizer checks. One unpublished Rust
[`xtask`](../tools/xtask/README.md) owns these checks on Linux, macOS and Windows;
CI invokes the same Cargo commands. An ordinary
`cargo build -p neocogi-com-host` produces its ordinary host rlib.
`#[com_main]` initializes that implementation; dynamic and static plugins share
its registry through supplied C service tables. See the [native guide](guides/COM_NATIVE.md) for shared-implementation and
monolithic builds.

## Checking the documentation

The complete maintained quality gate is `cargo xtask quality`.
It checks workspace formatting, all SDK targets/features with strict Clippy,
supported allocation modes, ABI snippets, local links and strict rustdoc. The COM
CI job runs that same task without dropping dependency lint coverage. Native
backend and cross-platform driver checks retain their separate CI rows.

Run these commands from the workspace root:

```sh
cargo test -p neocogi-com -p neocogi-com-sdk --doc --all-features
cargo xtask markdown
cargo xtask quality
```

The facade's runnable README examples participate in doctests. Examples marked
`ignore` are integration sketches requiring application-specific contracts or
plugin paths. `--all-features` leaves implementation selection with each final test owner;
the [plain-Cargo fixture](../examples/com-plugin/README.md) separately checks
real shared and monolithic deployments.
