# Migrate an implementation to frozen ABI v4

SDK `0.5.0-wip-alpha.1` uses [ABI v4](../abi.md). The
[0.4.0 release](https://github.com/NeoCogi/neocogi-com/blob/v0.4.0/docs/abi-v3.md)
uses ABI v3. SDK `0.3.0` uses ABI v2.

| Boundary | SDK 0.4.0 | SDK 0.5 alpha |
| --- | --- | --- |
| Native ABI | v3 | v4 |
| Plugin discovery | `nc_get_plugin_descriptor_v3` | `nc_get_plugin_descriptor` |
| Service and metadata records | `NcHostApiV3`, `NcPluginApiV3`, other `V3` records | `NcHostApi`, `NcPluginApi`, and other unsuffixed records |

### Migrating earlier v4 WIP bindings

Earlier v4 drafts share the frozen version number. A successful header
check cannot establish compatibility with those drafts. Regenerate all NCIDL bindings, including serialization
and persistence, and rebuild the host, every plugin, provider and caller
together. Keep ABI version 4, the descriptor getter, the `NCBA` prefix and
four-word type information. Reject stale signatures before calling any slot.

1. Remove the native `NcStatus` return from every ordinary generated method
   and handwritten peer. For plain unit omit the result pointer. Otherwise
   keep a final `*mut W` and initialize its active value on every normal
   return. `fn get(&self) -> T` remains a direct Rust return. Even a negative
   plain `Status` is data. Keep the dedicated status protocols for runtime
   services and factory acquisition.
2. Replace `NcMethodResult<W>` with `ValueResult<W, NcStatus>`.
   Use `ValueResult::ok` and `ValueResult::err` to initialize the tag and
   one union arm. Take owner transfers once. Preserve declared Err codes.
   Zero all written counts before validation and publish counts only with
   the completed success. Implementations that can refuse need a bundled
   outer `ComResult<T, Status>`, including when using custom receiver hooks.
3. Prepare writable storage before calling a plain Rust wrapper, for example
   `service.fill(buffer.output(0, 256).prepare()?)`. Fallible wrappers
   still take `NcOutput`. Use a status result for converted input slices.
   Check custom codecs for `INLINE` and plain copied values for
   `INFALLIBLE_INLINE`. Implement the allocation-free checked operations
   before asserting these promises. Remove `ComValue::MAX_COST` overrides
   and calls to `ValueCost::maximum`. Reserve `FIXED_COST` for exact costs
   in bounded traversals. Keep explicit limits for acquisition of indirect
   data through `NcValueRef::new_with_budget` and `to_owned_with_budget`.
4. Remove `#[scoped]`. Migrate each former callback slot to the same void
   return and result pointer as other NCIDL methods. Remove the context and
   callback parameters and call the generated method directly. A returned
   borrow must last for the receiver borrow. For replaceable fields behind
   temporary guards, return an owned value or copy the data. For example,
   `ExampleObject.caption` now returns an optional `ComArc<INcString>`.
   Callers can retain the previous caption across replacement. Rebuild
   users of the removed `with_...` helpers, method metadata and callback types.
5. Refresh interface fingerprints and downstream schemas. Modes 6 and 8
   retain their encodings. Modes 7 and 9 and tag 35 are retired.
   Class GUIDs incorporating changed
   signatures also change. Register readers for historical classes that must
   remain loadable. Data-only files require no general format migration.

See [the result contract](../abi.md#explicit-method-results) for caller and
provider obligations.

Select `json` for both standalone values and object graphs. The retired
`json-graph` name returns `NC_E_NOINTERFACE`. Replace `json::graph_factory()`
with `json::factory()` in Rust. The host already discovers graphs before
writing them, so the [graph save procedure](../../crates/host/PERSISTENCE.md)
and the JSON encoding stay the same.

Remove queries for `ISerializationSequenceAssembly` and calls to
`begin_sequence_assembly`, `serialize_deferred_u32` and `end_sequence_assembly`.
Determine the final count, element order and integer values before writing.
Call `write_sequence(count)`, write elements in order and use `serialize_u32`
for each resolved integer.

Regenerate serialization, persistence and dependent bindings. Their ABI
signatures have changed. Rebuild all participants together.

The JSON factory itself now saves an empty record. Removing its Boolean mode
field changes the factory's class GUID returned by `com_typeid()`. A class
that stores a reference with a changed interface signature can also get a
new GUID. Register historical readers if you need to load those older classes.

Regenerate every consumer that uses `INTERFACE_DESCRIPTOR` or
`METHOD_DESCRIPTORS`. Native method, parameter, return, type and passing
descriptions and their public tags have been removed. Native clients must
know their own method declarations. The plugin getter and host inspection
API still expose the root factory's exact identity.

In Rust, read `ComInterface::INTERFACE_ID` for one interface and
`INTERFACE_CHAIN` for its ordered `NcInterfaceId` values. Use `IDL_INTERFACE`
and `IDL_TYPE` for local inspection where generated. Read method names and
types directly instead of calling `format_method_signature`. The SDK still
exports `NcAbiReceiver` for local inspection. Its Core export and integer
conversions are gone. `NcAbiType` describes copied values only. Unit retains
its aggregate identity. Use `AbiType::ABI_TYPE` for fixed array identities.

### Rebuild and load

Rebuild the host, plugins, compiler and generated bindings from the same SDK
revision. The plugin descriptor and host bundle both carry `abi_magic` followed
by `abi_version`. Initialize them with `NC_COM_ABI_MAGIC` and
`NC_COM_ABI_VERSION`. The permanent `NCBA` marker lets the runtime locate the
version before reading implementation metadata. The ABI version alone versions
the native layouts. NCIDL hashes that same ABI version and the declared
contract to produce interface signatures. Validate an independently supplied
host graph once. A bound factory receives that validated graph on every
acquisition. Exact IID and signature checks still apply.

Keep the `RegisteredPlugin` returned by load or static registration and call
`plugin.acquire_root::<RootAbi>()`. Call `runtime.find_plugin(id)` when starting
with a GUID. The signed root interface supplies the factory's threading
contract. A handwritten bootstrap now returns `NcFactoryResult` by value. Its
status selects either the `NcRawSharedOwner` or the error arm. The generated
`#[plugin]` adapter converts the authored Rust `Result` automatically.

Use `ComBox` as a sole owner with owner-dependent borrows. Replace former
boxed observers with an owner-mediated lookup or a shared owner with a weak
observer, depending on when the application must destroy the value. Shared
implementations use shared receivers and synchronize mutable fields explicitly.
A borrowed output uses the receiver lifetime, including a borrow inside
a returned enum.

A boxed argument moves at the call. Rust implementations take `ComBox<IAbi>` in
declaration order and can forward it through an ordinary call. A native
implementation receives the two-word `NcRawInterface` by value. Update manual vtables
to the [current boxed argument contract](../abi.md#by-value-boxed-arguments).

Classes declared with `persist = false` use the
ordinary class GUID, advertise no `IPersistable` interface and carry no
schema. This includes the JSON and NCB sessions. Rebuild all providers
and consumers together. Native signatures and layouts are unchanged.

Concrete `#[com_object]` declarations now generate both directions by default.
Remove the `restore` flag and any `ReadObject` implementation. Replace
`PersistField` with `Persisted` on inline values. In a custom writer use
`write_record(count)` followed by `write_field(name, &value)`. For sequences
use `write_sequence(count)` followed by one `write_value(&element)` per
element. Each implementation is responsible for writing exactly one value.
In a custom reader use `read_record(count)` followed by `read_field(name)`.
Use `read_element()` to read a single nested sequence element or payload.
In provider callbacks use `reader.read_value::<T>()` to obtain the complete private value, then
attach any caller-provided services. Use `after_deserialize` for cache setup.
Keep `persist = "app.Class"` for stable class names across Rust refactors.
Regenerate Rust bindings and register the constructor using
`ObjectFactoryRegistry::register_arc`, `register_box`, or an explicit provider
table. Supply the same selected format to `save_arc` or `save_box` and the
corresponding restore function. Native callers pass the format and live owner
borrows as two words. The raw result transfers one owner on success.
The graph document starts with its type GUID table and requires the graph
reader. Existing files with earlier application envelopes require a reader for
their original schema.

Native `register_arc` and `register_box` take a
context and a pointer to the corresponding `NcArcReadEntry` or
`NcBoxReadEntry`. Both rows now include `input_schema` and
`input_schema_len` before the callback. Supply null and zero for the
current shape, including aliases with identical fields. For a changed
historical shape supply immutable canonical bytes whose saved GUID matches
the alias. Keep those bytes alive with the class metadata and callback.
The row itself only needs to remain readable through registration.

Append `size_t decoded_text_bytes` to `NcPersistenceLimits` in native callers.
The SDK default is 16 MiB per pass. All four graph calls pass this structure
by value. Regenerate affected bindings and rebuild the host, all plugins,
implementations, native fixtures and generated consumers together from the
same revision. See [constructor admission](../abi.md#class-constructor-admission).

Both serialization session `fail` slots take the originating `Status` before the
text buffer. A format implementation records that
status with the first failure and keeps it for subsequent operations.

Link `neocogi-com-host` and forward its supplied `RuntimeHandle` to nested
plugins. Choose each operation's format through a linked format factory or a loaded serialization plugin.

## Compose a native interface prefix

A handwritten method table starts with the exact identity of the interface it
implements. The prefix has one field.

<!-- checked-example: lifetime-prefix -->
```rust
use neocogi_com_sdk::{IUnknownVTable, NcInterfaceId};

pub const fn interface_prefix(id: &'static NcInterfaceId) -> IUnknownVTable {
    IUnknownVTable { interface_id: id }
}
```

Pair the complete table with its matching allocation. `ComArc::as_raw()`
borrows the two-word method view. `as_raw_shared_borrow()` supplies a borrow
the callee can retain. `into_raw()` transfers one two-word owner record.
Use `from_raw` when the caller already establishes the owner's invariants.
Generated boxed inputs and successful bound factory results transfer typed owners
with their original tables. An explicit checked raw import validates shape and
exact identity before publishing an owner. Generated borrowed calls pass
the already-typed borrow under its declared contract. Checkout fixtures use
`neocogi_com_sdk::testing` for standalone raw checks and counter observations.
The `test-support` Cargo feature makes those adapters available to integration
tests that compile the SDK as a dependency.
Generated methods and native restore each transfer an owner on success.
The host puts a raw owner in the native restore output slot and the SDK adopts
and projects it to the requested interface. A shared-owner enum result writes the enum tag and the active case. An
owning case contains the two-word owner.
Borrowed enum inputs and outputs use
the signed ordinal tag and the active union case of the declared enum. Bind the factory once with `bind_root::<T>()`
and call `acquire()` on that handle for each independent factory reference.
Shared fields in borrowed aggregate wires use `NcSharedBorrow` from an exact
owner. The fixtures can also check explicitly authored `NcRawSharedBorrow`
records. A complete shared record refers to a common
`NcSharedLifetimeState` at the original allocation address, including when the
incoming table will fail identity validation.

Selection reads the original allocation's interface tables. It takes no reference.
An owning query retains once after successful exact selection. Clone and drop
operate directly on the shared header. Boxed drop uses the boxed metadata after
dependent borrows end. A method borrow grants dispatch for its
declared lifetime.

Several facets of one concrete object carry the same original allocation
address. Each shared owner carries one credit. Final strong release destroys the
value independently of its last selected table, and the final weak release frees
the common allocation. Use `owner.downgrade()` to obtain a weak observer.

## Borrow stack-backed serialization adapters

SDK `0.4.0` exposes the low-level storage type
`neocogi_com::serialization::scope::ScopedComProvider<T>`. In ABI v4, use
`ScopedComObject<T>`, also available through the SDK facade.

<!-- checked-example: scoped-storage -->
```rust
use neocogi_com_sdk::serialization::scope::ScopedComObject;

let storage = ScopedComObject::new(42u32);
assert_eq!(storage.into_inner(), 42);
```

Call `ScopedSerializer::borrow_mut` or `ScopedDeserializer::borrow_mut` for
exclusive access to a stack-backed serialization interface.
