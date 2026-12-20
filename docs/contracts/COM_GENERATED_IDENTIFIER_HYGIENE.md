# Generated COM identifiers

Legal authored names identify public fields, methods, types and metadata
entries. They must not become implementation-local variables in generated
conversions. A growing blacklist of names such as `budget` or `raw_0` cannot
establish this contract.

## Contract ownership

IDL is the only callable/value declaration frontend. Its resolver binds each
reference once, retains the supplying Rust projection separately from canonical
identity, and passes typed ownership plans to `neocogi_idl::codegen`. This compiler-owned backend
emits complete Rust. It never parses generated Rust wrappers to rediscover a
contract and accepts no optional author-assigned identity/signature modes.

`com_object` and `plugin` still accept ordinary Rust implementation syntax.
`ComSerialize` and `ComDeserialize` remain standalone persistence derives. Their
Rust input may contain private names, const expressions, application `Self` and
opaque type macros that IDL deliberately does not admit. Their lexical and
support-lookup obligations remain independently tested.

## Compiler-owned names

The compiler reserves `__nc_` for generated Rust value bindings. An
application must keep constants, statics, unit and tuple struct constructors
and enum variants with this prefix out of unqualified lookup at the expansion
site. The rule covers explicit and glob imports, including raw identifiers.
It applies to generated NCIDL files and Rust SDK macros. Fields, associated
items and names in unrelated modules occupy separate scopes. The ordinary
spellings `value`, `pointer`, `VALUE`, `nc_value` and `NC_VALUE` remain available.

For example, a Rust file can place `include!(...)` inside a dedicated
module. Import only the dependencies the bindings require. A blanket
`use super::*` can bring a conflicting name back into scope.

## Three naming rules

1. Support operations name their actual trait, type, variant or macro owner.
2. Private implementation definitions live in private lexical or trait scopes.
3. Deliberate public generated names share explicit admission and emission policy.

Printed Rust loses procedural syntax context. In a scope that respects the
reservation, generated output must preserve the same behavior after printing
and reparsing. The compiler still allocates distinct names within each expansion.

## Values, methods and native fields

Authored field/parameter names remain only in application members, trait
signatures and descriptions. Conversion bodies use separate positional bindings.
For example, `first: bool` and `raw_0: u8` cannot accidentally encode the converted
boolean into the second field. Actual ABI calls assert independent sentinel
values, including copied/owning records, enums, nested arrays and buffers.

`PrivateNames` owns each emitting scope. Seed it with the supplied syntax
and paths. Use `fresh` for private items and type parameters. For executable
patterns, `binding("pointer")` supplies `__nc_pointer` and chooses a fresh
ordinal when that spelling is occupied. `binding_family` reserves a buffer
argument and all of its derived locals together. The compiler no longer
imports functions under local variable names to change pattern lookup.

The imported generic checks assign `::core::convert::identity` directly
to two function pointer types, one for each direction of type equality.
These checks introduce no local names and make no runtime calls.

ABI representations, payloads and keep-alive declarations live in anonymous scopes. The
public raw integration boundary is `<Value as ComValue>::AbiRepr` and `::KeepAlive`;
private helper spellings are not APIs. Converters explicitly select `ComValue`
operations and constants, even when a native type has same-named inherent members
with plausible wrong values. Layout identity additionally proves recursive size,
alignment, field offsets and absence of content checks or ownership.

Standalone persistence constructs actual native fields with destination-inferred
reads. A field's type is never copied into a generated helper scope: Rust's actual
constructor or defaulted-field assignment owns `Self`, recursive `Vec<Self>`,
private types, const expressions and opaque macros. This requires no live COM
value contract. Public native records may retain private field types.

Live value emission is compiler-private. Its field types are already bound by
IDL lowering and name core, the supplying module or the owning dependency directly.
Those same types supply `AbiRepr`, `KeepAlive`, validation, costs and layout proofs;
there is no native field-projection trait or second field-resolution layer.
`codegen::emit_value` and `ValueCase` are internal compiler operations, not a Rust
value-declaration frontend. Public persistence/procedural expanders remain callable
by the separate macros crate. The shared IDL fixture denies private-interface
leaks where generated definitions compile, and a separate integration crate names
associated types, accesses valid raw fields and retains converted data through
checked decoding.

## Public method and companion admission

Core owns `NC_COM_HANDLE_METHOD_NAMES` and `is_reserved_com_method`. IDL rejects
callable names shadowed by actual handle operations and physical vtable prefixes.
Parameters with those spellings remain legal. A source audit compares the real
public handle receiver methods, including helper traits, to this inventory.
An accepted implementation method cannot silently dispatch to a same-typed handle
helper such as `downgrade`; use a name such as `weak_capability`.

Interface companions and dense-enum public members also share core inventories
between admission and emission. Beyond the `__nc_` prefix, private
implementation bindings impose no further naming restriction on applications.
The compiler allocates wrapper and implementation bindings against the typed
plan. Rust object generics retain their authored names, defaults and where clauses.
Construction takes complete native values; weak wiring follows ordinary
allocation, so there is no cyclic-constructor binder or promotion state.

## Support lookup and plugins

Support types/variants are qualified through `::core` and the explicit COM facade.
Compiler-selected primitives also name their owner: IDL `u32` emits
`::core::primitive::u32`, and generated counts use `::core::primitive::usize`.
This applies to scalar/enum representations, wire bytes/tags, buffer counts,
casts, predicates and module/dense metadata helpers. A primitive-looking Rust
alias or generic binder must not change those types or their physical ABI while
the canonical IDL identity stays fixed. Per-expansion imports and type aliases do
not establish this ownership because inner application generics can shadow them.

Application-authored Rust types retain their original resolution. For example,
under `type u32 = ::core::primitive::u64`, a native persistence field declared as
`u32` remains a 64-bit field. The compiler qualifies types it selects itself;
it does not rewrite supplied field syntax, `Self`, generics or opaque type macros.
The shared identifier fixture checks every scalar's local IDL metadata and
executes calls under hostile aliases. It also exercises representation, buffer
and dense metadata helpers.
The existing object/native-field consumers check primitive-named generics and
native alias preservation in ordinary and printed/reparsed expansions. Their
parents require the actual child cases to execute, including shipped archives.

`Option`, `Some` and `None` remain legal IDL type names. Generated standard derives,
assertions and other macros name their actual owner. Direct scalar enum/flag emission
selects `ComValue` operations explicitly and inlines the declared flag-bit union
rather than inventing a private inherent `KNOWN_BITS` member.

Plugin acquisition uses `::core::option::Option::Some`. An omitted version uses
`::core::env!`. These are separate namespace obligations: qualifying an Option
variant does not protect a macro invocation. Neither is related to the exact
hexadecimal Cargo-owner encoding in [IDL modules](IDL_MODULES.md).

The `plugin_descriptor()` accessor lexically owns descriptor/dependency statics
and its C acquisition adapter. Allocate their names against acquisition, interface,
GUID and dependency expressions before introducing implementation scope. A fixed
name inside a function could otherwise capture the function's own inputs.
Metadata stays process-lived; the descriptor introduces no second global registry.

The missing-field default policy invokes
`<Self as ::core::default::Default>::default()`. An inherent `Self::default`, even
with the same return type and a plausible different result, cannot substitute.
Defaults apply to fields the selected format reports absent. NCB permits a
missing trailing suffix. JSON also permits earlier named fields to be absent.
Malformed or truncated present data fails.

## Regression responsibilities

The backend's executable consumers exercise ordinary and printed object/plugin/
persistence expansions, generated IDL codecs, same-typed wrong-value traps,
wrong-return-type traps, application constants and actual C acquisition calls.
The tests inspect executable patterns in complete emitted files, including
the built-in stack adapters and allocation-gated persistence code. They check
that generated names carry the prefix and that the old shadowing imports
stay absent. Bodyless trait parameters keep their authored names.
Identifier fixtures execute owner rejection/retry, output publication and inherited
interface calls. The backend tests check the checked-in persistence bindings in
`neocogi-com` and `neocogi-com-sdk`. Executable consumers compile and call the
plugin bootstrap generated in each implementation crate.

Rust declaration-attribute fixtures were retired with their frontend. They are
not a supported route around IDL admission. Their supported runtime assertions
now use actual IDL sources; ordinary Rust scope assertions remain on the surviving
implementation/persistence procedures. Run the compiler-owned backend regressions with
`cargo test -p neocogi-idl --lib -- --test-threads=1`.

## Contextual public-name admission

The physical prefix is selected by `InterfaceVTablePrefix` in codegen. Root
interfaces reject a local `unknown` slot; derived interfaces reject a local
`base` slot. The converse names and parameter spellings remain legal. IDL checks
authored declarations before specialization and closed declarations afterward;
removing a frontend requires moving both its admission rule and behavioral tests.

IDL owns the module-level `IDL_NAMES` spelling and the associated `IDL_TYPE`
and `IDL_INTERFACE` spellings. A bit flag cannot occupy its
value's inherent `IDL_TYPE` metadata namespace. Standalone value reflection and
interface-owned reachable metadata remain separate supported access scopes.
The plugin procedure owns `plugin_descriptor`; ordinary and raw acquisition
identifiers with that identity reject at the input. The C discovery export's
anonymous scope leaves its ordinary Rust spelling legal for acquisition.

Core's receiver inventory includes the supported standard-prelude blanket
operations (`into`, `try_into`, `to_owned`, `clone_into`). Source audits cover
local impls; executable generated consumers cover prelude lookup and implementation
entry/status. Recheck that surface when changing compiler or edition. Arbitrarily
imported extension traits can require qualified generated-interface calls.

## Backend-created documentation and bootstrap roots

Backend-created descriptions are literal doc attributes, formatted from typed
names at generation time. Authored attrs and source origins are retained
separately in their original order; source maps describe final formatted output.
Poison-macro consumers must assert actual descriptions and ABI calls, since a
substituted but valid doc string can compile successfully.

The IDL emitter selects one typed support path at the start of generation.
Ordinary bindings and macro expansions use the SDK dependency. Built-in
bootstrap halves and scoped adapters use `crate::` to reach the exports of
the crate that includes them. The same path reaches executable proof macros
and generated doc links. Authored paths and documentation keep their spelling.
