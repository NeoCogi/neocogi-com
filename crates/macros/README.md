# neocogi-com-macros

`neocogi-com-macros` implements the procedural macros re-exported by
`neocogi-com-sdk`. Application and plugin crates should use those re-exports rather
than depend on this implementation crate directly.

Public contracts are written in `.ncidl` files. `neocogi-idl` passes bound typed
plans to its `codegen` module, which emits their complete Rust ABI. This thin
`proc-macro` crate calls the same library for `com_object`, `plugin`, `com_main`,
`ComSerialize`, and `ComDeserialize`. It owns no second emitter; IDL does not
depend on this crate. Macro expansion compiles the compiler library on the build
machine and adds no runtime compiler dependency.

## Object implementations

`#[com_object(Interface)]` implements one generated interface contract:

```rust,ignore
#[com_object(my_contracts::Button)]
struct ButtonObject {
    label: String,
}
```

An interface imported by another IDL module can be implemented through that
module's path, for example `#[com_object(consumer::Button)]` with
`impl consumer::Button for ButtonObject`. Generated IDL imports reexport the
original trait and its complete `Abi`/`VTable`/`VtblFor`/`Wrapper` family; typed
queries and borrowed calls can use `consumer::ButtonAbi`. A handwritten Rust
trait-only alias does not provide those siblings automatically: an object macro
derives its marker/implementation names beside the supplied trait path. Custom Rust
routes supplying IDL imports must expose the complete family.

The interface supplies the public identity, threading capability, callable
surface, and required interfaces. The implementation supplies private
state and method bodies. Typed facade storage contains one Rust value and its
policy-specific lifetime header. Shared storage counts strong and weak owners.
Boxed storage has a single owner and uses Rust borrows for access.
`ComObject` supplies the single implementation proof; the macro emits no private
storage companion or per-implementation lifecycle bodies. Static tables implement signature-checked
`QueryInterface`; handles carry the allocation and selected table, so interfaces
add no per-object fields. The compiler resolves distinct inherited contracts,
including diamonds, without retaining full inspection metadata in dispatch.
See the [storage decision](../../docs/contracts/COM_INTERFACE_STORAGE.md) for the
history of the reverted metadata-heavy version and the deliberate handle-size
tradeoff in the current representation.
Shared implementations use `ComArc::new(initialized_value)` and exclusive
implementations use `ComBox::new(initialized_value)`. The expected owner type
selects a signed interface. `downgrade()` on a shared interface owner creates
a weak observer of that interface. Rust implementations and plugin acquisition
own construction. Unit objects also take explicit initialized values.

`#[com_object(interfaces(IFoo, IBar))]` remains available for local or built-in
objects that are not implementations of a single interface contract. All externally
constructible component objects should instead be returned by a generated
interface method.

Mutable interface methods require an exclusive borrow of the target. Shared implementations use
`&self` and choose field-level synchronization for the state they need to change.

### Saved objects

By default a concrete `#[com_object]` supplies `Persisted` and
`IPersistable::write`. The COM method delegates to the Rust writer.
One field list determines the schema and both stream operations.
Use `persist = false` to disable both for a live resource.
Named fields keep their
names and tuple fields use their zero-based source positions as decimal names.
A unit struct or an object with no saved fields writes an empty record. Mark
runtime-only fields with `#[com_persist(skip)]`. A conditional field must be
skipped, and a conditional tuple field must follow all saved fields so Rust
cannot move a saved field to another position.

The default class identity comes from the exact Rust module and struct path
and the saved field schema. Moving or renaming the declaration changes this
identity. Use `persist = "example.Button"` for a stable qualified name shared
with another implementation or preserved across a Rust move or rename. Use
distinct explicit names for same-named local declarations with different
restore behavior. An open Rust generic keeps its ordinary COM identity. A
persisted specialization is a named concrete COM struct.

Derive `Persisted` on concrete Rust structs and enums nested in a saved
object. The derive emits both graph operations and a local value description.
It uses the fields enabled by the current Rust configuration. Use
`#[com_persist(name = "example.Size")]` for a stable explicit value name.
A type alias uses the underlying implementation. Give generic specializations
concrete wrappers or implement the trait for the closed types. The compiler
generates the corresponding implementations for supported NCIDL values.

The reader initializes skipped fields with `Default`. An optional
`after_deserialize = Self::rebuild` takes `&mut self` and returns
`Result<(), NcStatus>`. It runs before allocation and weak binding on a
private value already safe to drop. Preserve all saved fields in the hook.

The application selects and registers constructors. For custom setup, a
registered native callback can call `reader.read_value::<T>()`, attach a
caller-provided service, and finish any setup that needs the allocated
owner before transferring it to the host.

## Factory implementations and plugin roots

A plugin root is an ordinary interface. `#[com_object(Interface)]` owns the Rust
implementation's storage and lifetime; the acquisition function owns initialization.

```rust,ignore
#[com_object(my_contracts::UiFactory)]
struct UiFactoryObject;

#[neocogi_com_sdk::plugin(name = "example.ui")]
fn acquire_root(_runtime: neocogi_com_sdk::RuntimeHandle) -> Result<neocogi_com_sdk::ComArc<my_contracts::UiFactoryAbi>, neocogi_com_sdk::NcStatus> {
    Ok(ComArc::new(UiFactoryObject))
}
```

`#[plugin]` requires a safe Rust function taking one host-supplied `RuntimeHandle`
argument, with an explicit
`Result<ComArc<RootAbi>, NcStatus>` return.
A local root can omit the mode.
Its generated C adapter accepts the host API pointer and returns a
`NcFactoryResult` by value. The implementation uses the supplied host's registry.
The macro derives metadata from that
interface, defaults version to the Cargo package version, and optionally accepts
`version = "..."`, `plugin_id(...)`, `dependencies = [ID, ...]` and
`neocogi_com = facade_path`. A generated root uses shared storage and shared
receivers, including inherited methods. Its methods can return boxed products.
A negative status transfers no owner. Success transfers exactly one reference.
The implementation can retain an existing service or construct a factory for the call.

`plugin_descriptor()` provides static metadata without acquiring an object. The
implementation declares a `dynamic-plugin = []` feature to enable the generated
`nc_get_plugin_descriptor` export in a DLL. Static compositions leave that
feature disabled and register the accessor directly. Define one root per plugin
crate. Implementation methods perform parameterized construction with ordinary typed
arguments.

## Contract and persistence ownership

IDL owns interface identity, signatures, required projections and copied/owning
value classification. The typed backend generates explicit C wires, one borrowed
Rust method wrapper and checked implementation thunks without parsing Rust wrappers to recover
that information. Native records/enums have ordinary Rust application layout;
associated `ComValue::AbiRepr` and `KeepAlive` are their raw integration boundary.
The recursive identity-borrow proof checks size, alignment, field offsets and
content validity. There are no COM packing/alignment/external-field modes.
External native adapters explicitly convert to a generated contract's wire.

`ComSerialize` and `ComDeserialize` generate typed calls into the selected
serialization format. Fields are visited in declaration order using their
authored names. Enum cases supply names and ordinals. JSON uses names to look
up fields. NCB uses declaration order and numeric case ordinals.
To allow missing fields, put `#[com_deserialize(default)]` on a struct with
named fields and implement or derive `Default`. The policy applies to the
whole record. JSON can omit an earlier field and supply a later one.
NCB can omit only a trailing suffix. Malformed present data is an error.
Both derives reject the helper on fields and variants. They also reject
`rename` and `rename_all`. A writer always emits every field, including
any values the reader supplied from `Default`.

Packed native records cannot derive field-borrowing serialization: implement an
explicit codec that copies chosen fields into aligned local values instead.
IDL emits the same codec machinery directly for eligible declaration graphs.

This example reads a shorter NCB record. To run its JSON checks, add this line
under `[features]` in the example package's `Cargo.toml` and run with
`--features json`. The checks read a named field after an omission and reject
an invalid present field.

<!-- checked-example: format-json-feature -->
```toml
json = ["neocogi-com-serialization/json"]
```

<!-- checked-example: format-defaults -->
```rust
use neocogi_com_sdk::{ComDeserialize, ComSerialize, serialization::Limits};

#[derive(Default, ComSerialize, ComDeserialize)]
#[com_deserialize(default)]
struct Settings {
    first: bool,
    count: u32,
}

#[derive(ComSerialize)]
struct EarlierSettings {
    first: bool,
}

fn verify_defaults() {
    let ncb = neocogi_com_serialization::ncb::format(Limits::default());
    let bytes = ncb.serialize(&EarlierSettings { first: true }).unwrap();
    let decoded: Settings = ncb.deserialize(&bytes).unwrap();
    assert_eq!((decoded.first, decoded.count), (true, 0));

    #[cfg(feature = "json")]
    {
        use neocogi_com_sdk::serialization::Format;
        let json = Format::new(neocogi_com_serialization::json::factory(), Limits::default());
        let decoded: Settings = json.deserialize(br#"{"count":7}"#).unwrap();
        assert_eq!((decoded.first, decoded.count), (false, 7));
        assert_eq!(json.serialize(&decoded).unwrap(), br#"{"count":7,"first":false}"#);
        assert!(json.deserialize::<Settings>(br#"{"first":7,"count":7}"#).is_err());
    }
}
```

Canonical typed ABI signatures are SHA-256 digests computed by IDL. Callable
identity is the generated IID plus that signature; names serve inspection.
Rust implementation macros never choose an interface revision. Saved field
metadata contributes only to the saved class identity.

Generated value codecs and method adapters keep authored members/parameters
separate from positional private bindings, qualify their support types/macros,
and select required trait operations explicitly. Plugin support lookup and default
decoding have independent normal/printed semantic controls. See [generated identifier hygiene](../../docs/contracts/COM_GENERATED_IDENTIFIER_HYGIENE.md)
for the contract, the corruption it prevents, and executable regression coverage.

Value wire/payload/storage definitions live in anonymous implementation scopes.
Use `<Value as neocogi_com_sdk::ComValue>::AbiRepr` or `::KeepAlive` for explicit raw-slot
integration; private sibling helper spellings are no longer generated APIs.
Codec proofs and conversions select their trait explicitly, independently of
same-named application methods/constants. Signature literals need no sibling static.
Implementation/wrapper generics and executable bindings are allocated against authored
syntax. Anonymous implementation scopes protect pattern lookup from ambient
constants even after printing. Plugin helper items stay behind `plugin_descriptor()`;
object tables live directly in `ComObject::VTABLES`. Intentional public companion
and dense-enum names share one core admission/emission policy.
Private lexical field projections preserve application `Self`, opaque type macros
and private native fields; no public field-resolution API is added.

Executable package tests own their fixtures and ask Cargo for the actual core
and facade package locations. They also run against extracted SDK archives;
`cargo xtask packages` supplies the matching SDK offline and
checks all shipped test targets. Checkout-only integration suites remain in
repository CI. See [archive validation](../../docs/abi.md#published-archive-validation).
