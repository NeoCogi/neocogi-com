# NeoCogi COM component design

A contract describes values, callable interfaces and required projections at
compile time. Rust owns concrete object fields and method bodies through
`#[com_object]`. `#[plugin]` publishes a typed acquisition function receiving host runtime access;
its root can be a finished service or an ordinary construction implementation. Applications
can define typed receiver interfaces for their own notifications.

## Responsibilities

```text
.ncidl + imported source graphs
  -> build-time resolution and transitive signatures
  -> generated Rust layouts, checked codecs, vtables and fixed signatures
  -> compiled independently into each host/plugin that uses the contract

plugin: private implementations + one typed root descriptor
COM runtime: plugin registry + loaded-library lifetime + checked root acquisition
             + caller-owned persistence contexts
host: supplies paths/dependency order, calls typed factories, owns application state
```

Contracts live in shared `.ncidl` sources. Consumers generate bindings in their
own crates through `cargo::SharedSources`; no contract package or `links` owner is
required. Existing Rust helper APIs may expose their local bindings for direct
Rust calls. Neither generation nor importing those definitions creates runtime
state. IDL parsing and macros run on the build machine; runtime calls compare the
already-computed identities and signatures.

COM responsibilities have concrete owners: `core` supplies ABI and value support;
`idl` owns parsing through Cargo integration, including its shared `codegen` module;
`macros` supplies thin Rust implementation/persistence entrypoints; `com` supplies
object helpers, static IDL metadata and runtime API wrappers; `host` owns loading, the
plugin catalog and persistence execution. The application links the host rlib
and initializes it through `#[com_main]`. The linked host owns runtime state and
passes its service tables to plugins during acquisition. Contracts and SDK helpers compile into
their consumers. Ordinary Cargo builds the host runtime and plugin libraries;
[the native guide](../guides/COM_NATIVE.md) explains static and dynamic linking.
The [standalone sample](../../examples/com-plugin/README.md) also demonstrates the raw
shared-library boundary and monolithic linking.

## Construction and interface storage

`interface` is the only callable IDL declaration. In
`interface Service: IReadable + IWritable`, the first required interface provides
the physical vtable prefix; the others provide queryable sibling projections.
Requirements are transitive and acyclic. IDL rejects weakening an inherited shared
threading promise.

A method view carries the object address and selected static method table.
A shared owner carries the same two addresses and owns one strong reference.
Retain and release use the common shared lifetime header at the object address.
The header's `NcObjectTypeInfo` supplies the interface list and cleanup callbacks.
An owning query selects the exact interface for the same allocation and retains
one reference through that header. The compiler deduplicates inherited
projections. The [ABI layout](../abi.md#interface-identity-and-calls) shows the C
declarations, and the [storage guide](../contracts/COM_INTERFACE_STORAGE.md)
explains the interface table layout.

`#[com_object(Interface)]` associates private Rust state with any closed contract.
A shared implementation uses `ComArc::new`. An exclusive implementation uses
`ComBox::new` to select the owning interface directly. Both accept fully
initialized Rust values. `#[plugin]` wraps one typed Rust acquisition function in the fixed
root ABI; it needs no bootstrap role or implementation trait. Subsequent object
construction uses ordinary typed methods and explicit returned owners.

An exclusive owner can provide `&mut self` to a generated interface method. Rust
checks this borrow, and a native caller must supply the same exclusive access
for the call and any receiver-bound result. Shared owners expose `&self`
methods. A shared implementation synchronizes whichever fields it needs to mutate and
decides how to handle conflicting operations. A scoped callback lets the implementation
keep a field guard alive during a short borrow. Stack-backed protocol adapters
also check admission before dispatch. The [current ABI](../abi.md) defines
the layouts, ownership transfer and borrow lifetimes.

## Independent-build compatibility

The [IDL reference](../contracts/IDL_MODULES.md) owns canonical fingerprint encoding and
name-derived identities and contract-change rules. Each exact declaration signature includes the module's
transitive revision. Generic binder spelling is normalized by parameter position;
authored members and policies remain contract inputs. Interface identity alone
does not establish compatibility with a different revision.

Plugin metadata publishes identity/version, hard dependencies, the signed
factory IID and signature, and a bootstrap pointer. Registration validates
and publishes the metadata atomically and returns a `RegisteredPlugin`.
Binding uses that registration and checks the complete factory identity
before bootstrap. A wrong IID returns `NC_E_NOINTERFACE`. A wrong signature
returns `NC_E_ABI_VERSION`.
General interface discovery and checked raw imports validate exact identity.
Matched generated slots move owners and borrow live interfaces directly.

Unconnected revisions can coexist in one process. Plugin dependencies define
registration order; the host supplies paths. Library loading, getters, bootstrap
and diagnostics run outside the catalog write lock. Required live-load failures
are diagnosed and fatal; typed acquisition mismatches return statuses. Successfully
loaded libraries stay mapped for process lifetime, including retained weak storage.

Dynamic and static assemblies use the same typed acquisition. Dynamic builds export
`nc_get_plugin_descriptor`; monoliths register the same implementation's Rust
descriptor and link the runtime statically. Independent compiler versions and
build flags are supported when the target C ABI, native ABI version, and exact
contract signatures agree. During WIP, build hosts, plugins, and generated
consumers from the same SDK source revision. The [compatibility matrix](../abi.md#independent-build-compatibility)
records actual cross-build verification. The [ABI specification](../abi.md)
defines the native ABI version and the independent IDL hash encoding.

Inspection exposes plugin identity, dependencies and the exact signed root
factory contract. `neocogi-inspect` reads implementation metadata without acquiring a
root object. Generated `idl_metadata` describes interfaces and reachable values;
[recursive inspection](../contracts/RECURSIVE_VALUE_CONTRACT.md#com-inspection-graph)
defines the supported value graph.

## Executable documentation

The COM/IDL documentation test generates the marked language examples and
executes the factory bootstrap from the [component guide](../COM.md).
ABI doctests compile the normative examples against the current SDK. The
quality gate also checks documentation links and the supported feature selections.
