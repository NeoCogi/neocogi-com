# neocogi-com-host

The runtime owns plugin registration, trusted library loading, checked
root-factory acquisition, plugin provenance, diagnostics, and the
implementation of caller-owned persistence contexts. It contains
no contract-module registry, native contract descriptions, or event seeding.
Applications use `neocogi_com_sdk::RuntimeHandle`.

Version `0.5.0-wip-alpha.1` uses **provisional ABI v4**.
Version `0.3.0` uses ABI v2. Deploy matching hosts and plugins.

## Host implementation and shared SDK

A host is the final application that selects this implementation. The package
name is `neocogi-com-host` and the Rust library path is `neocogi_com_host`.
The `neocogi-com-sdk` crate supports both calling an interface and implementing its methods. A host or plugin can do both. `neocogi_com_sdk::RuntimeHandle` is supplied access to this implementation's
service tables; it does not own or initialize another runtime.

This package depends on the SDK with defaults disabled and `std` enabled for
shared ownership, persistence contracts and codecs, plus core for raw service
tables and validation. The SDK has no dependency back to the host; host-dependent
integration tests live in the unpublished `tests/com` package.
Plugins link the SDK and receive host access during bootstrap. The final
application links this implementation. Host-side inspection tools can reuse its
loader and metadata utilities without initializing the plugin catalog.

See [the role and dependency guide](https://github.com/NeoCogi/neocogi-com/blob/v0.4.0/docs/COM.md#hosts-callers-and-implementations)
for the complete graph and startup/call sequence.

An implementation dynamic library exports `nc_get_plugin_descriptor`, providing an
immutable descriptor with plugin metadata, hard dependencies, the signed root
factory IID and signature, and bootstrap. The selected image must export the
getter, which can be an explicit Apple reexport or Windows export forwarder.
An ordinary native import alone does not supply the selected image's export.
Registration validates the metadata and
publishes one plugin atomically. Dependencies must already be registered;
registration never invokes bootstrap or discovers plugin paths.

`RegisteredPlugin::bind_root::<T>()` compares the requested IID and full
signature, including its threading requirements, with the registered root.
A signature mismatch returns `NC_E_ABI_VERSION` before implementation code runs.
Each `BoundRoot<T>::acquire()` uses the issuing host's pinned context. The host
forwards the bootstrap's native status and exact selected owner unchanged.
A handwritten implementation that accepts a raw proposal must check it before returning success.
Parameterized construction happens through typed factory methods. Different
unconnected contract revisions may coexist in the process.

Library loading, getters, factory calls, and debug callbacks run outside the
catalog write lock. Every application plugin load is mandatory.
Load failure diagnoses and aborts the process;
there is no recoverable loading facade. The internal loader's `Result` carries
diagnostics and lets it pin an opened library before the host aborts.
The Rust entry points also abort on invalid paths and failed raw argument
validation.

The executable calls `neocogi_com_host::load_plugin_libraries` to load a batch.
The function takes nonempty UTF-8 paths without NUL bytes and opens them in input
order. Initializers and descriptor getters can use previously registered
plugins. Factory acquisition can use the completed batch. The host admits all
new entries under one catalog guard in dependency order and uses first input
order among ready plugins. A rejected batch publishes no entries, and opened
mappings remain pinned. The returned registrations follow input order, including
repeated paths that reuse the original registration. The single-path
`RuntimeHandle::load_plugin_library` operation uses the same publication boundary.

Opened libraries remain pinned for process lifetime. Inspection separately
validates and borrows metadata without registration or acquisition and can return
errors. It exposes plugin/factory data, not a runtime inventory of contract
declarations. Static registration and later factory calls retain their existing
status-returning contracts; they are separate operations from live loading.
Loader errors retain their phase, caller path, platform/validation detail and
optional symbolic/raw status in all profiles, including min-size. Their Display
contract is independent of optional Debug formatting.

On Windows, all three loading/inspection paths resolve the caller's filesystem
path once and use `LoadLibraryExW` with
`LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32`. Deploy private
ordinary import dependencies beside the selected DLL. This open excludes
application, user-added, CWD and PATH search directories, without changing global
process policy or retrying with broader flags. Windows module reuse/redirection
still applies. Forward targets use the native Windows loader policy, and the
host pins the image supplying the getter address. Later plugin-issued loads
and delay loads retain their own policy. Bare names select CWD-relative files.
The caller's original path remains in errors and first-registration provenance.
Native inspection accepts UTF-16 paths; SDK path adapters require UTF-8. Paths
and ABI identities do not authenticate native code: implementations and their native
dependencies must be trusted. See the
[native loading contract](../../docs/abi.md#runtime-and-global-registry).

[Runtime ABI v4](../../docs/abi.md#runtime-and-global-registry) has three C tables:
complete plugin operations, diagnostics and persistence. Plugin lookup and
enumeration share the registered view with identity, factory and dependencies.
Loading and static registration return a `RegisteredPlugin` bound to the issuing
table. GUID discovery returns an optional registration. Inspection reports static origin or the first
library path; native handles remain private. The same descriptor reuses its
registration, while conflicting descriptors are rejected. There is no module
ID, module registry or module-to-plugin join. Core defines `NC_COM_MAX_PLUGINS` once.
The host applies it to distinct static and dynamic registrations combined.
Descriptor validation applies it to hard dependencies per plugin. Repeated registrations
reuse their existing slot. See the [ABI v4 capacity contract](../../docs/abi.md#publication-provenance-and-repeated-loading).
The separate diagnostics limit is 64 active messengers.
The plugin descriptor and host bundle use the same
[native ABI version](../../docs/abi.md#abi-identities-and-versions).

## Build and link

Native and browser applications can link the `neocogi_com_host` Rust rlib and use
`#[neocogi_com_sdk::com_main]` to obtain a copyable runtime handle. It supplies the
host's tables to implementations and their nested acquisitions. The host requires
`std`. Core and the access handle retain reduced-feature support. See the
[native build guide](https://github.com/NeoCogi/neocogi-com/blob/v0.4.0/docs/guides/COM_NATIVE.md#linked-host-with-a-shared-implementation).

For linked startup, `initialize_runtime()` admits the host service graph and
returns a safe `neocogi_com_sdk::RuntimeHandle`. It invokes no plugin, and repeated
calls use the same host. `com_main` calls this typed constructor, including with
an explicit dependency/module path.
`initialize_process()` provides the raw C description for service ABI callers. Its
immutable `NcHostApi`, child tables, state and code remain process/instance-lived
even after application main returns. The three existing C tables remain separate
services. Callbacks execute here and reach this host's one private registry;
nested implementation acquisition forwards this canonical bundle.

Persistence operations are available through `neocogi_com_sdk::persistence` with
the facade's `runtime` feature. `ObjectFactoryRegistry::new(&runtime)` owns a
thread-local registry of admitted class constructors. Registration requires
exclusive access. Save and restore borrow the registry and the selected codec.
During restore the host validates the type table, constructs shared objects
from leaves to root, constructs boxes inline and assigns weak fields after
the document is accepted.

See [graph format, limits, construction and save output ownership](PERSISTENCE.md).

The public Rust API of `neocogi_com_host` also includes `inspect_plugin_library` and
`plan_plugin_load_order`, used by the build and inspection tools. Inspection
returns owned metadata without registering or acquiring a plugin root, but it pins
every successfully opened library for the inspector process lifetime. A
short-lived process bounds that retention. Inspection does not add plugin
catalog records, so its pinned handles are outside the registration limit.
The diagnostic planner applies the shared limit to its input descriptions
and sorts only the supplied artifacts. Applications supply their selected paths to the
issuing host, which orders live batch registrations against its own catalog.

Both planners store reverse dependencies in a single packed matrix. For
`n` inspected artifacts or distinct new registrations, each of the `n` rows
uses `ceil(n / 64)` words of 64 bits. At the current limit the matrix uses
128 KiB. Its size depends on the number of selected plugins, so a sparse
graph can use more space than a list of edges. Inspection uses GUID order
to break ties. Live registration uses the first input position.

Native loading, owned inspection and synchronous descriptor callbacks share one
open-and-admit boundary returning the existing validated descriptor wrapper.
Inspection borrows its admitted text, signature and dependency table without
revalidating those fields; only the public owned result copies them. Malformed
metadata returns the shared validation status before projection or callbacks.
Registration separately checks dependency availability, identity conflicts and
capacity at publication. Inspection neither performs those catalog checks nor
registers a plugin or invokes its factory. All metadata/code remains process-pinned.

## Persistence implementation

Supply a linked or loaded format factory to each graph operation. The host
uses the same constructor context for NCB, JSON and other compatible codecs.
See [the persistence contract](PERSISTENCE.md) for callback ordering, limits
and error semantics.
