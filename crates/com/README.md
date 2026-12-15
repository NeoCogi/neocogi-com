# neocogi-com-sdk

`neocogi-com-sdk` is the user-facing Rust facade for NeoCogi's explicit C-shaped
component ABI. It provides typed COM pointers, generated interface/object
support, typed plugin roots, and optional API wrappers for
host-supplied runtime services.

The `0.5.0-wip-alpha.1` SDK uses **provisional ABI v4**.
Published 0.3.0 uses ABI v2.

The [standalone walkthrough](https://github.com/NeoCogi/neocogi-com/blob/v0.4.0/examples/getting-started/README.md)
includes both dependency manifests, the shared IDL source, build script, implementation
and host, and the commands to run and inspect them. For ABI v2, use the
[0.3.0 walkthrough](https://github.com/NeoCogi/neocogi-com/blob/v0.3.0/examples/getting-started/README.md).
The SDK enables `std` and implementation macros by default. A final host also
selects `neocogi-com-host` and enables SDK `runtime` API wrappers; an implementation uses the
SDK and the host access supplied during acquisition.

## Hosts, callers and implementations

A caller invokes interface methods on an object. Its concrete Rust type defines the methods. A
plugin can be both, and a host can provide callback objects. This package is the
shared SDK for all of them. The final host application additionally selects
`neocogi-com-host`, whose Rust crate is `neocogi_com_host`, to own registration,
loading and host services.

The SDK depends normally on core and optional implementation macros. Its
`runtime` feature enables API wrappers for supplied runtime tables; it creates no
host state and adds no implementation dependency. An implementation receives a copyable
`RuntimeHandle` during bootstrap and uses that access for any service calls. The host
implementation uses the SDK's shared ownership/contracts/codecs with `std`, while
calling its own raw service implementation stays inside the host package.

See [roles, dependencies and startup](https://github.com/NeoCogi/neocogi-com/blob/v0.4.0/docs/COM.md#hosts-callers-and-implementations)
for the complete dependency graph. A local object and its interface callers need
only their shared contract and SDK features, independently of plugin deployment.

Public cross-library contracts should be authored as Rust-like `.ncidl`
modules. See [IDL contract modules](https://github.com/NeoCogi/neocogi-com/blob/v0.4.0/docs/contracts/IDL_MODULES.md) for their
source, crate, signature, and tooling model. The
[current native ABI specification](../../docs/abi.md) defines the binary boundary.

## Contracts and concrete objects

Write the contract in shared `.ncidl` sources; each consumer can generate its
own bindings during its ordinary Cargo build:

```text
interface ICalculator {
    fn add(&self, a: i32, b: i32) -> i32;
}
```

`neocogi-idl` binds references, computes canonical identity/signature bytes, and
passes typed method/value plans to its own `codegen` module. That shared backend emits the
complete trait, C vtable, checked codecs, method wrappers and implementation thunks directly.
There are no handwritten interface/value declaration attributes or signature
options. The checkout [calculator example](https://github.com/NeoCogi/neocogi-com/blob/v0.4.0/tests/com/examples/calculator.rs) and its
[contract source](https://github.com/NeoCogi/neocogi-com/blob/v0.4.0/tests/com/examples/schemas/nc/examples/calculator.ncidl) show the complete path.

Tools can read generated contracts through `neocogi_com_sdk::idl_metadata` without
depending on the compiler. `InterfaceAbi::IDL_INTERFACE` contains an
`InterfaceMetadata` with methods, argument/result ownership and reachable value
definitions. Its name, complete signature and ancestry use lifetime-bearing static
Rust references; safe readers need no raw descriptor borrowing. Physical ABI
descriptors remain separate and use the same resolved identities.
`Value::IDL_TYPE` contains a `TypeMetadata` with the value GUID, exact signature,
and record fields, enum cases or bit flags. Scalar leaves use `ScalarType`.
Named values and interface references carry a GUID or IID. Use the generated
module's `IDL_NAMES` to find their names and exact callable identities, and
`InterfaceAbi::IDL_INTERFACE.value(guid)` to inspect a reachable value definition.
These static Rust records stay inside their defining binary. Applications that
copy a description across COM define their own data contracts.

Concrete Rust state implements generated traits and uses `com_object`.
An exclusive class with only the implicit `IUnknown` interface is enough to
allocate a box through the same constructor:

```rust
use neocogi_com_sdk::{com_object, ComBox, IUnknown};

#[com_object(ownership = exclusive)]
struct Token;

let owner = ComBox::<IUnknown>::new(Token);
drop(owner);
```

Owners and borrows use one generated `IFooWrapper` method view. A live owner's
`as_com_ref()` provides shared access. A unique box's `as_com_mut()` provides
exclusive access to the target.
Both use `pointer.method()` without an interface-specific trait import.
Derived wrappers provide their physical base wrapper for inherited lookup. Owned
base projections use exact interface selection.

IDL rejects method names occupied by handle operations, such as `clone`, `as_raw`
and `downgrade`, using the core-owned member inventory. Legal data names cannot
capture implementation support or positional locals. See the
[identifier policy](https://github.com/NeoCogi/neocogi-com/blob/v0.4.0/docs/contracts/COM_GENERATED_IDENTIFIER_HYGIENE.md).

`com_object` generates typed storage and an array of vtables for the interfaces the object implements. A factory
publishes initialized objects through its typed methods. Handwritten helpers such as `ComStringExt::to_string` remain
separate because they add bounded copying, allocation, and UTF-8 validation
rather than duplicate a generated interface method.
Shared objects contain their state and a common strong/weak header. Method
views and shared owners each carry `{object, interface_vtable}` (16 bytes on
64-bit targets). Queries compare exact interface identities and keep the original
object address. The final strong release destroys the value once, regardless
of the last owner's selected facet.
Shared ancestors occur once in the compiler's contract set; conflicting
signatures fail compilation. Runtime queries scan static vtable pointers whose
compact identities are separate from full inspection schemas. Inherited table
prefixes remain; this change does not deduplicate their function entries.
See [interface storage](https://github.com/NeoCogi/neocogi-com/blob/v0.4.0/docs/contracts/COM_INTERFACE_STORAGE.md) and `ComArc`
rustdoc for the architectural rationale, ownership rules, and cost tradeoff.

Construct the interface you intend to use with `ComArc::<I>::new(value)`.
A shared implementation's weak observer is obtained with `owner.downgrade()`.
`weak.upgrade()?` acquires a new `ComArc<I>` while the allocation is live and
returns `None` after its final strong release. Implementations prepare concrete
state as ordinary Rust values before construction and can share specific
fields with application code using Rust ownership.

## Strings and byte buffers

With `alloc` (also enabled by the default `std` feature), `NcString` and
`NcBytes` are constructor namespaces. They return owning COM pointers; they
are not Rust string/vector wrappers that expose their implementation's allocation.

```rust
use neocogi_com_sdk::{ComStringExt, NcStatus, NcString};

let value = NcString::from_utf8_str("hello");
let owned = value.to_string()?;
assert_eq!(owned.as_str(), "hello");

let mut prefix = [0; 2];
value.copy_to(0, &mut prefix)?;
assert_eq!(&prefix, b"he");
# Ok::<(), NcStatus>(())
```

`ComStringExt` works on both `ComArc<INcStringAbi>` and
`ComRef<'_, INcStringAbi>`. Its `to_string(&self) -> Result<String, NcStatus>`
copies through the ABI and validates UTF-8; `to_bytes` returns owned bytes.
`ComBytesExt::to_vec` and `to_i8_vec` copy byte objects. These helpers
default to a 64 MiB allocation ceiling; `_bounded(max_len)` variants select a
different maximum. `copy_to(offset, &mut [u8])` copies the requested range into
caller storage without allocating a complete result. The COM string contract
offers no borrowed `as_str` or implementation-storage pointer.

Metadata is different: `NcStaticUtf8::as_str` is an **unsafe**, fallible borrow
with a caller-chosen lifetime, and `NcUtf8View` has no conversion methods.
Neither raw descriptor retains its backing library. See the
[core conversion table](https://github.com/NeoCogi/neocogi-com/blob/v0.4.0/crates/core/README.md#text-bytes-and-borrowed-storage).
Runtime inspection returns owned `PluginInfo` strings and `PluginOrigin` paths.
These values remain usable independently of subsequent catalog lookups.

## Boundary rules

- Checked methods use `Result<T, NcStatus>`. Unit uses a status-only native slot.
- Whole-value mutation requires an exclusive receiver. Shared receivers can use Rust interior mutability.
- Use fixed-width ABI values and generated records/enums.
- Use `ComRef<'_, IFooAbi>` for shared borrows, `ComMut<'_, IFooAbi>` for mutable
  borrows, and `ComArc<IFooAbi>` for shared-owner returns.
- Use bounded copy views for call-scoped buffers and COM objects such as
  `INcStringAbi` or `INcBytesAbi` for owned variable-size data.
- Never expose Rust trait objects, `String`, `Vec<T>`, slices, arbitrary
  references, allocator ownership, panics, or `Any` across the ABI.
- Interface compatibility requires both the generated IID and exact ABI
  signature. Declaration names/versions are inputs to IDL identity and
  signature generation; plugin release-version text is diagnostic.

Objects are thread-local by default. NCIDL supports send-only, sync-only
and combined evidence. The generated implementation must satisfy the matching
Rust trait bounds. Shared ownership crosses threads only with both
guarantees. Shared references require `Sync` to cross threads.

## IDL implementation and factory plugin

Given locally generated bindings, implementation code has this shape:

```rust,ignore
use my_contracts::{Button, ButtonAbi, UiFactory};
use neocogi_com_sdk::{ComBox, NcStatus, com_object};

#[com_object(my_contracts::Button, ownership = exclusive)]
struct ButtonObject {
    label: String,
}

impl Button for ButtonObject {
    // IDL methods are implemented with ordinary typed Rust signatures.
}

#[com_object(my_contracts::UiFactory)]
struct UiFactoryObject;

impl UiFactory for UiFactoryObject {
    fn create_button(&self) -> Result<ComBox<ButtonAbi>, NcStatus> {
        Ok(ComBox::new(ButtonObject { label: String::new() }))
    }
}

#[neocogi_com_sdk::plugin(name = "my.ui")]
fn acquire_root(_runtime: neocogi_com_sdk::RuntimeHandle) -> Result<neocogi_com_sdk::ComArc<my_contracts::UiFactoryAbi>, neocogi_com_sdk::NcStatus> {
    Ok(ComArc::new(UiFactoryObject))
}
```

`#[com_object(Interface)]` connects private storage to any closed interface contract. The plugin
acquisition function owns initialization and its return supplies the root identity.

`#[plugin]` produces `plugin_descriptor() -> &'static NcPluginDescriptor` and
exports `nc_get_plugin_descriptor` when the implementation's `dynamic-plugin` feature
is enabled. A root can be any closed interface; no IDL construction role is required.

| Value | Producer and use | Ownership |
| --- | --- | --- |
| `NcPluginDescriptor` | Plugin input to validation, registration or unregistered inspection. Includes the bootstrap function. | Borrows immutable assembly metadata and code; copying it does not retain the library. |
| `NcPluginInfo` / `PluginInfo` | Runtime output from registered lookup/enumeration. Includes first registration origin. | Raw views live for the process; the facade owns text, paths and GUID copies while retaining the process-lived signature view. |
| `RegisteredPlugin` | Result of loading, static registration, or a successful `find_plugin` lookup. | Copyable access to a registration in the issuing runtime. |
| `ComArc<FactoryAbi>` | Result of typed `RegisteredPlugin::acquire_root`. Used to call product construction methods. | Owns one COM reference, released when dropped. |

Reading either metadata record does not acquire a factory. Registration retains
the plugin descriptor; it does not convert an inspection copy into a plugin.

## Runtime flow

With the `runtime` feature, hosts loading native implementations use:

```rust,ignore
// runtime is supplied to #[com_main] and passed through application helpers.
let plugin = unsafe { runtime.load_plugin_library(path) };
let factory = plugin.acquire_root::<my_contracts::UiFactoryAbi>()?;
let button = factory.create_button()?;
```

`load_plugin_library` requires `nc_get_plugin_descriptor`, validates
plugin metadata and hard dependencies, and registers the plugin atomically.
For repeated calls, `plugin.bind_root::<MyFactoryAbi>()?` checks the full
interface identity once. Call `acquire()?` on the resulting binding for each
independent owner. It retains access to the host that issued the registration.
Custom hosts can check their raw service graph at first ingress with
`RuntimeHandle::try_from_host_api`. The issuing host supplies that same
process-lived graph to each bound bootstrap, including nested acquisitions.
Unconnected contract revisions can coexist; incompatible calls fail with
`NC_E_ABI_VERSION`. Every live plugin load is mandatory: path conversion,
loading, metadata validation, dependency and registration
failures diagnose and abort the entire application.
Batch loading uses the same policy for each library. Loaded libraries remain
mapped until process exit. A caller starting from a GUID can use
`RuntimeHandle::find_plugin(plugin_id)` to discover a `RegisteredPlugin`.
`RuntimeHandle::plugin_info(plugin_id)` returns the plugin's identity,
release version, static/dynamic origin, single `FactoryInfo` and hard dependency
GUIDs. `RuntimeHandle::plugins()` returns these complete owned records in registration
order, without separate factory or dependency queries. Repeated implementation loads reuse the
first registration and origin; conflicting implementations are rejected. See
[runtime ABI v4](../../docs/abi.md#runtime-and-global-registry).

Inspection is a separate operation that can report errors without registering
or acquiring a plugin factory. Its fallible result does not make live loading optional.

With `neocogi-com-host` on Windows, supply an explicit filesystem path. Relative
paths are resolved once; bare names do not request PATH discovery. Ordinary
imports for this open search the selected DLL directory and System32, subject to
Windows module reuse/redirection. Deploy private dependencies beside the DLL.
Later plugin-issued loads and delay loads have their own search policy.
The SDK requires UTF-8 paths and preserves the original spelling as provenance.
Both the implementation and its native dependencies remain trusted code; see the
[loading contract](../../docs/abi.md#runtime-and-global-registry).

For static assemblies, register the descriptor before using the same typed
acquisition method:

```rust,ignore
// SAFETY: The linked descriptor and all its code/data live for the process lifetime.
let plugin = unsafe { runtime.register_plugin_descriptor(plugin_descriptor()) }?;
let factory = plugin.acquire_root::<my_contracts::UiFactoryAbi>()?;
```

This is unsafe even when the outer descriptor reference is `&'static`: all
reachable metadata pointers and bootstrap code must also remain valid, and the
producer must honor its threading promise. Plugin dependency IDs affect
load order but never trigger path discovery or recursive loading.

Offline inspection uses the unsafe
`runtime.with_plugin_library_descriptor(path, callback)` method.
The path must identify trusted code. The callback must return without unwinding
across the ABI. It borrows the validated `NcPluginDescriptor` for the duration of
the call. Inspection is read-only with respect to the process registry.
The inspection artifact records the exact factory IID
and signed signature and the plugin's hard dependencies.
The [sample plugin](https://github.com/NeoCogi/neocogi-com/blob/v0.4.0/examples/com-plugin/README.md) demonstrates both
linkage modes with ordinary Cargo.

## Object persistence

On a concrete struct, `#[com_object]` supplies the `IPersistable` interface,
its writer, the saved class GUID, and `read_fields`. Use `restore` to generate
`ReadObject::read` from the same declaration. Skipped fields then require
`Default`. The optional `after_deserialize` function runs on the complete
private value before allocation and weak binding. It may rebuild a cache or
reject a value that is already safe to drop. Keep all saved ownership links
intact. Use a manual `ReadObject` instead for services, non-default skipped
state or checks that must precede construction.

```rust
use neocogi_com_sdk::{PersistField, NcStatus, com_object};

#[derive(PersistField)]
#[com_persist(name = "app.Extent")]
struct Extent { width: u32, height: u32 }

#[com_object(persist = "app.Panel", restore, after_deserialize = Self::rebuild)]
struct Panel {
    sizes: Vec<Option<Extent>>,
    #[com_persist(skip)]
    count: usize,
}

impl Panel {
    fn rebuild(&mut self) -> Result<(), NcStatus> {
        self.count = self.sizes.iter().flatten().count();
        Ok(())
    }
}
```

An ordinary concrete Rust struct or enum used as a saved field needs
`PersistField`. Its derive emits typed reads and writes and contributes
the value's declaration to the enclosing class identity. The default nominal
name includes the Rust module and type. An explicit name preserves identity
across moves and renames. Every included type must implement the trait,
including inactive cases and elements of empty containers. For deferred weak
fields use `WeakSlot<I>`. Only shared allocations receive file object IDs.
The SDK provides the trait with `alloc` and its derive with `alloc` and `macros`.

Use `persist = "app.Class"` for an identity independent of the Rust path,
including named concrete wrappers for generic specializations. With
`runtime`, register the class reader and save or restore with an explicit format.

```rust,ignore
use neocogi_com_sdk::{IUnknown, persistence::{
    GraphLimits, ObjectFactoryRegistry, restore_arc, save_arc,
}, serialization::Limits};

let format = neocogi_com_serialization::ncb::format(Limits::default());
let limits = GraphLimits::default();
let mut registry = ObjectFactoryRegistry::new(&runtime)?;
registry.register_arc::<Panel>()?;
let bytes = save_arc(&format, &registry, &panel, limits)?;
let restored = restore_arc::<IUnknown>(&format, &registry, &bytes, limits)?;
```

A registry lives on its creating thread and releases its context through the
allocating runtime. A linked provider can import its table with `import_static`;
a loaded plugin can supply the same table through `register_plugin`. Pass an
application service through `restore_arc_with_context` or
`restore_box_with_context`. See the [host persistence contract](../host/PERSISTENCE.md).

## Features and scope

| Selection | Available behavior |
| --- | --- |
| `default-features = false` | `no_std` COM ABI types, pointer/method-wrapper support, persistence contracts, and serialization traits; no runtime linkage |
| `alloc` | Heap-backed object helpers, owned text/bytes, and typed persistence fields |
| `macros` | Implementation macro/derive re-exports |
| `std` | `alloc` plus standard-library integrations; no runtime linkage by itself |
| Defaults: `std`, `macros` | Local objects, owned data, and implementation macros; no runtime linkage |
| `runtime` | Implies `std`; enables runtime and persistence API wrappers. The host supplies admitted access. |

The final native/browser executable directly depends on `neocogi-com-host`
and initializes it through `#[neocogi_com_sdk::com_main]`. The facade has no
implementation dependency. Reusable helpers accept `RuntimeHandle`; plugin acquisition
receives it from the host. Tests may explicitly initialize their selected owner.
`neocogi_com_host::initialize_runtime()` returns the admitted handle safely;
the selected host owns proof of its service tables' backing and lifetime.
There is no COM runtime DSO, import bridge, named getter or fallback discovery.
Dynamic and static plugins reach the same host registry through immutable C
service tables. Applications can define domain observer interfaces directly; the
[SDK example](https://github.com/NeoCogi/neocogi-com/blob/v0.4.0/examples/com-plugin/README.md) demonstrates this.


Concrete implementations select one ownership policy. Shared ownership is the default;
`#[com_object(..., ownership = exclusive)]` and
`#[com_object(Contract, ownership = exclusive)]` select exclusive ownership.
Shared classes use `ComArc::new`. Exclusive classes use `ComBox::new`. Both
construct the interface selected by the expected type.
Every constructor takes a fully initialized Rust value. Factories obtain weak
identities afterward and finish private event wiring before exposing an object;
there are no cyclic constructors or unpublished-value promotion states. See
[the construction contract](https://github.com/NeoCogi/neocogi-com/blob/v0.4.0/docs/contracts/COM_OBJECT_CONSTRUCTION.md).
Factories always remain shared.

An exclusive implementation constructs the selected `ComBox<I>` directly. It provides
shared or exclusive interface access while its owner remains borrowed.
Dropping the owner destroys the value and releases its storage in the implementation.

## Lifetime failure categories

`NC_E_DROPPED` reports lost object ownership. `NC_E_CLOSED` reports a closed
service or channel whose COM object can still exist. A method can propagate
either from a dependency, so neither status identifies receiver lifetime. See the
[precise lifetime error contract](https://github.com/NeoCogi/neocogi-com/blob/v0.4.0/docs/contracts/COM_LIFETIME_ERRORS.md).

## Serialization formats

`neocogi_com_serialization::ncb::format(Limits::default())` selects the supplied NCB COM
factory. `Format::new(factory, limits)` selects another `ISerializationFormatAbi`
implementation, including a plugin-supplied factory.
`neocogi-com-serialization` is the reusable implementation rlib; the separate
`nc-serialization` crate is its thin native shim. NCB is always
included and selected by default; `json` is optional. `serialize` and `deserialize` use the same local
`ComSerialize`/`ComDeserialize` implementations through mutable COM document
sessions. Those sessions own their buffers; values remain caller-owned Rust types.
The [format contract](https://github.com/NeoCogi/neocogi-com/blob/v0.4.0/docs/contracts/SERIALIZATION_FORMATS.md)
specifies names, ownership, limits and failure behavior. Binary conveniences
retain NCB v1 bytes and allocation-free fixed-buffer support.
