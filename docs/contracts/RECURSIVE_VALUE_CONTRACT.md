# Recursive IDL values and COM transport

## Normative model

IDL records and enums describe application data. There is no separate message
category. A message is an ordinary value used by an application's delivery
interface. Whether a field owns data follows its type, not an annotation on its
containing declaration. `ComArc<I>` explicitly stores an owned COM capability;
`I` alone is an object contract, not a field representation. The same constructor
spells owned method results, while `&I` remains a call-scoped borrowed input.
`String` means text data; use `ComArc<INcString>` for an owned COM string object.
`ComWeak<I>` retains shared lifetime bookkeeping without keeping the value
alive. A generated direct result transfers the typed weak owner.
Borrowed aggregates carry `NcSharedWeakBorrow`. Raw token import checks
presence and the exact interface before constructing the typed borrow. Decoding
takes one independent weak credit without promotion. Expired typed
tokens remain valid transport values.
See the [raw pointer conversions and ownership](COM_RAW_CONVERSIONS.md) for the backing rule.
Weak fields have distinct design metadata and do not
acquire copied-buffer or persistence capability. See [development ABI](../abi.md#shared-weak-result-and-value-transport).

A value consists of scalar leaves or recursively composed aggregates: records,
tagged enum alternatives, fixed arrays, and sequences. `ComOption<T>` is a bundled
ordinary generic enum, not another aggregate category. Text is
UTF-8 byte storage. A sequence is a collection of values, including a sequence
of bytes; it is not implicitly an opaque binary blob.

Checked conversions follow these rules:

* Booleans use raw bytes, and only 0 and 1 decode successfully.
* Nested unit `()` uses one raw byte; only zero decodes successfully. It is
  eligible in copied records, enum payloads, ordinary ComOption, arrays and buffers.
  Native unit is zero-sized, so unit and unit arrays never borrow wire storage
  directly. Converting a nonempty readable buffer of unit requires allocation
  support. In a bounded traversal, each unit still consumes one logical value.
* An enum uses an integer tag and raw payload storage. Decode matches the tag
  before reading the selected payload. Inactive payloads are never read.
* Records, arrays, options, and sequence elements recursively use these rules.
* Strings validate UTF-8 before acquiring owned text.
* A `ComArc<I>` field carries a live object/table pair for exactly `I`.
  A `ComWeak<I>` field carries one retained control pointer for `I`, even after
  the target expires. Decoding acquires one strong or weak reference,
  respectively, while the producer's borrow is live.

An ordinary native slot returns void. Omitted and plain `-> ()` results need
no return pointer. Every other ordinary result uses caller-provided storage,
including the unit byte in the success arm of `ComResult<(), Status>`. Bare
unit method parameters remain excluded.

The raw wire types describe the C records used at call boundaries. A direct
readable buffer can borrow Rust values whose layout and initialized active
fields satisfy that raw representation. The synchronous call guard retains the source borrow
and typed temporary storage for converted indirect elements. No `Any` registry,
erased allocation list, or shared mutable parent object is involved.

Decoding borrows its raw input: `ComValue::decode_value` and
`decode_prechecked` accept `&Self::AbiRepr`, and `decode_inline` accepts `&T::AbiRepr`.
Record fields, selected enum/option payloads, arrays and sequence elements are
borrowed recursively rather than copied into another whole raw record at each
decoder boundary. Validate a tag before borrowing its active payload. Borrowing
raw bytes never establishes that a native boolean or enum is already valid.

The wire record and text/element regions borrowed through shared references must
remain live and immutable for the conversion, including reentrant acquisition
callbacks, subject to normal `UnsafeCell` rules. Referenced COM objects retain
their own mutable-state and lifecycle contracts. Decoded owners acquire their
own contents before the borrowed wire expires. `NcValueRef` retains its existing
wire snapshot and backing owners; `to_owned()` borrows that snapshot. Passing
or forwarding that guard requires no independent deep copy.

Fixed-array conversion uses storage with the actual element layout and one
initialized-prefix owner. Encoding keeps `AbiRepr` slots separate from
`KeepAlive` slots, so their independent alignments cannot introduce per-element
tuple padding. Only `KeepAlive` slots need partial destruction. The raw
representation is `Copy` and published only when the complete array succeeds. Decoding borrows raw
elements and acquires each native element once. No per-element Option completion
tag, allocator or Default bound is introduced by array construction.

The prefix guard cleans successful children on failure or ordinary unwinding;
children clean their own unfinished fields. Completed arrays use normal Rust
destruction. This removes avoidable scratch overhead and recursive input copies,
not the storage required by actual large native results or the retained wire
snapshot. Rust does not guarantee elimination of all return-place copies.

Rust compiler proof recursion is separate from runtime depth admission. Deliberately
deep wire types can need a crate `recursion_limit` large enough for the standard
library's private wrapper types and their trait proofs. Raising that compiler
budget has no effect on explicitly bounded runtime conversions.

```mermaid
flowchart LR
    A[Application value] --> E[Recursive checked encoding]
    E --> G[Call guard: raw record and typed storage]
    G --> C[Synchronous COM call]
    C --> D[Recursive checked decoding]
    D --> O[Independent owned value]
```

## Native copied enums

The Core type `ComOption<T>` uses the ordinary tagged ABI record.
`ValueOption` carries an `i64` tag and a C union. Tag zero selects the unit
arm and tag one selects the initialized child. Typed standalone NCB uses the
four-byte variant index. JSON uses `{"$case":"None"}` or
`{"$case":"Some","$value":...}`. The explicit low-level format option
operations still provide the one-byte NCB presence tag and the JSON
`null` or `{"$some":...}` representation.

Core uses `ValueResult` for both copied `ComResult<T, E>` and typed results
that transfer a credit. The `i64` tag selects `Ok` at zero and `Err` at one.
Only the selected member of the C union is initialized. Its Rust
`ManuallyDrop` storage has no automatic cleanup. A transferred owner must
be extracted exactly once. Both copied arms remain values, including an
`Err` carrying `NcStatus`. The outer bundled `ComResult<T, Status>` also
controls output publication. Preserve every declared error code. The typed
NCB codec uses the corresponding variant indices and JSON uses the names.

Generated Rust code uses `Choice`, `[Choice; N]` and borrowed slices.
A copied authored enum uses `#[repr(C, R)]` with the declared integer tag.
The raw `<Choice as ComValue>::AbiRepr` stores the same tag and a C union
of the lowered alternatives. Only the selected case's fields are active.
A payload-free case guarantees only its tag. A stored unit field still
requires a zero byte. Copied records use C layout in declaration order.
The generator checks each case's fields, offsets, size and alignment
before permitting direct borrowing. Fixed arrays inherit their element
proof and keep the single-field C wrapper for by-value slots.
Interface markers such as `IWidgetAbi` remain a separate object contract.

Copied capability means the codec's wire is self-contained. `AbiType` supplies
nominal metadata and `ComInlineValue` proves the codec's copied capability.
Layout and validity proofs govern direct storage access. Equal sizes alone
supply neither proof. `BORROW_ABI_REPR` permits direct access to any initialized
bit pattern. `BORROW_MATCHED_ABI_REPR` permits borrowing producer-valid inputs
and publishing producer-valid output after checking the reported count.
Explicit raw imports still check restricted fields. Types with differing
layouts still convert.

Checked raw imports reject unknown payload-enum tags before reading a payload. Unit/integer enum newtypes retain their separate
open-integer policy. Semantic checks, such as nonnegative Grid extents, still
run after wire decoding. Changing the layout rule changes signatures for
authored payload declarations, their modules and their dependents.

## Synchronous borrowed parameters

IDL emits anonymous call-scoped lifetimes for borrowed COM inputs in generated
Rust declarations. A producer guard may borrow longer-lived native storage, but
the receiving method cannot retain its temporary wire or backing storage.

| Parameter | What the receiver borrows | Retention beyond the call |
| --- | --- | --- |
| `NcValueRef<'_, T>` | A checked value's raw record and producer-owned backing storage | Acquire `T` with `to_owned()` before returning. |
| `ComRef<'_, I>` | A live interface borrow for shared dispatch | The borrow ends at method completion. |
| `ComMut<'_, I>` | A live interface borrow permitting mutable dispatch | The borrow ends at method completion. |
| `NcCopyFromBufferOffset<'_, T>` | Readable elements for this call | Copy needed contents into owned application storage during the call. |
| `NcOutputWriter<'_, T>` | Fresh copied output on the implementation | Encode directly into raw slots. Callers supply `PreparedOutput` for plain calls and `NcOutput` for fallible calls. |

For example, a receiver may store an owned message, but never the borrowed guard:

```rust,ignore
// Part of a generated COM interface implementation; saved: Option<Message>.
fn retain(&mut self, value: NcValueRef<'_, Message>) -> ComResult<(), NcStatus> {
    value.to_owned().map(|message| self.saved = Some(message)).into()
}
```

`Message { entries: Vec<String> }` needs a temporary array of raw string records
when encoded. Even if the original `Message` lives forever, that array belongs
to the producer's `NcValueRef` guard and can be freed when the call returns.
A producer guard created from a static source may therefore have a static source
lifetime, but the receiver must still borrow its encoding only for the call.
The receiver's `to_owned()` validates and acquires independent contents before
those temporary records expire. The same rule applies before enqueueing a value.
No extra runtime lifetime registry or C ABI change is involved.

## Layout and recursive ownership

Every inline dependency cycle is invalid, including cycles through `ComOption` or
fixed arrays. Mutual recursion follows the same rule as direct recursion. The
compiler must report this in IDL, rather than emitting infinitely sized Rust.
It must never insert hidden boxes to make such a declaration compile.

An explicitly indirect sequence can close a cycle. The resulting application
value is a finite owned tree. A raw producer can physically create a cyclic
pointer graph, but decoding it must exhaust the shared nesting/work budget and
return an error. Shared object identity and cycles belong to explicit COM object
references, not to copied aggregate ownership.

## Resource and memory obligations

Inline arguments, ordinary results, scoped payloads and typed buffers have
no SDK-local byte, count or depth cap. Every accepted closed type must have
a finite checked codec for every active alternative. `ComValue::INLINE`
promises prechecked encoding and decoding that validate contents without
allocation, credit acquisition or a traversal budget. Plain calls additionally
require `INFALLIBLE_INLINE`, which guarantees success for every valid declared
value. A fallible codec can report a domain error where a bundled root
`ComResult<_, Status>` can deliver it. Invalid proposals still require
rejection. A custom binding must implement both prechecked converters and
supply the applicable unsafe proofs. The generator checks these requirements
after substitution, including imported fields.

For a fully inline named record, `NcValueRef::new` and `to_owned` use the
same checks as copied values. Dynamic or credit-bearing trees use one
mutable `ValueBudget` through all children. The SDK defaults to 8 MiB, one
million logical values and 64 levels for these local operations. Use
`NcValueRef::new_with_budget` or `to_owned_with_budget` to select different
limits or charge several operations to one budget. These explicit methods
also bound inline values on request. `ComValue::encode_value` and
`decode_value` always use the supplied budget.

Empty aggregates and zero-sized elements still consume traversal work.
Sequence allocation sizes are checked before fallible reservation. Encoding
charges raw storage and child guards. Decoding charges acquired native
storage. A deep copy can therefore fail locally even when another peer can
make its own copy. Passing a prepared live reference across the ABI does not
perform that acquisition. Persistence uses its own structural limits.

Raw callers of checked decoders supply initialized, aligned, readable, live active storage and
valid COM headers. A checked decoder cannot prove arbitrary address readability.
Before a typed read, each active strong field supplies its exact object/table
pair and each active weak field supplies its control pointer. The source borrow
covers acquisition. The selected table, table array and method code stay live for
each acquired strong owner. A weak reference keeps the control and its cleanup
code live through final weak release. Decoding a weak field never upgrades it.
These obligations do not require a boolean byte or enum tag already to be valid;
the decoder checks those contents before constructing restricted Rust values.
The decoder must not inspect an optional or enum payload before validating that
its tag selects that payload.

A copied output slot may contain only a self-contained wire value. A wire that
borrows temporary storage cannot be returned after its guard is destroyed.
Unsupported ownership/use-site combinations must be rejected during IDL
resolution with source diagnostics, rather than during downstream Rust compilation.

## Counting work without repeating checks for every field

In a bounded traversal, generated code can combine checks when it proves the same
value count and nesting depth ahead of time. Checked decoding must still
validate every active boolean, tag, and other restricted field.

For example, `Flags { enabled: bool, visible: bool }` contains three logical
values: the record and its two fields. Its maximum depth is two. The compiler
records those numbers in `ComValue::FIXED_COST`. Conversion checks that three
values and two levels remain, then validates both raw boolean bytes. A byte of
`7` still fails. Successful accounting cannot establish valid field contents.

A record with a `String` or `Vec<T>` field has no single fixed cost. The generated
converter counts its root and fixed fields together, then passes the same mutable
budget to each dynamic field. Those fields still check their actual lengths,
reserve memory fallibly, and validate their contents. During actual-value traversal,
an enum counts the fields of its selected alternative rather than inactive alternatives. Sibling
fields share the value/byte counters, and depth is restored when a child finishes.

Only exact costs may be prepaid in this shared traversal. An upper bound
would charge inactive payloads and could consume the allowance a later
sibling needs. Permuting siblings with the same actual count, depth and
storage cannot change acceptance. Numeric costs are independent of the
inline proof. A variable or overflowing count cannot make a representable
inline value fail conversion on a matched call.

A borrowed `Vec<T>` producer reuses its original element region when the recursive
`BORROW_ABI_REPR` layout proof and an exact element cost both hold. The source remains
borrowed by `NcValueRef`; wire/storage alone are not an independently owned
encoding. Shared count/depth and element-region byte checks still apply. Other
elements retain a converted wire vector and concrete child guards. Receiver
`to_owned()` independently allocates and validates its own native sequence.

```mermaid
flowchart TD
    V["Convert with a shared budget"] --> F{"Exact allocation-free count known?"}
    F -->|Yes| P["Check count and depth once"]
    F -->|No| A["Count selected root and fixed fields; share budget with dynamic fields"]
    P --> C["Validate active tags, boolean bytes, and fields"]
    A --> C
    C --> R["Construct application value or return an error"]
```

Tests cover exact counts and depths, mixed fixed and dynamic records, enum
alternatives with different costs and a fully present option chain beyond
the default depth. They also verify forwarded inline references, pointer
identity for matching readable arrays and checked acquisition of restricted
values at the end of large buffers.

## Closed types and inferred persistence

Structs, enums, and interfaces share one closed specialization pass. Parameters
are substituted before checking field ownership, layout cycles, copied method
positions, or persistence availability. Classes and factories stay concrete. An
interface can be a type argument, but it still cannot become stored data without
an explicit `ComArc<I>` constructor. There are no implicit boxes, erased generic
values, or runtime generic vtables.

```rust
struct Handle<I> { value: ComArc<I> }

struct Node<T> { value: T, children: Vec<Node<T>> }

struct ApplicationData {
    object: Handle<IUnknown>, // Transport is valid; automatic restoration is not.
    tree: Node<String>,      // Transport and both persistence traits are supported.
}
```

The resolved graph propagates unsupported operations to their dependents.
Copied and persistence eligibility follow separate dependency edges. An
unsupported live-reference field disables both persistence directions throughout
its recursive component. A finite recursive tree of data values gains both
codecs without opt-in attributes. No runtime type registry or COM object factory
is involved in these static Rust trait implementations.

| Field type | Checked COM transport | Automatic persistence |
| --- | --- | --- |
| Numeric scalar, bool, unit, text | Supported | Supported |
| Named record | Recursively supported | Both codecs when every field supports them |
| Array, ordinary option, sequence | Recursively supported | Both codecs when the element supports them |
| Payload enum | Recursively supported | Ordinal tag plus the active typed payload |
| Fieldless enum, bit set | Validates declared tags/bits | Declared raw integer, preserving unknown values for later validation |
| `Guid`, `Status` | Supported | Canonical 16-byte UUID sequence / raw signed 32-bit status |
| `ComArc<I>` | Retain one credit from the typed `NcSharedBorrow` | Neither trait: no automatic object reconstruction contract |

These capabilities are separate from copied-position eligibility. `Node<String>`
is valid through `&Node<String>` and has both persistence traits, but cannot be
returned as a copied method result. `Node<ComArc<IUnknown>>` remains transportable;
Rust rejects calls requiring either persistence trait. The compiler does not skip
or fabricate fields. The old `#[deserialize]` and `if_supported` IDL modes are
removed.

NCB encoding and decoding are always positional. `#[persistence(sequence)]` is
rejected. Ordinary records require every field; `#[persistence(default)]` retains
an omitted trailing suffix from a host-authored Rust `Default` in the owning
contract crate. Present malformed fields remain errors and encoding still writes
every field. The compiler proves that every field supports both directions for
the explicit record-only default policy, or reports `EIDL064`
before generation. Handwritten Rust implementations cannot silently override the
IDL capability proof. Authored policy changes participate in the shared template/concrete fingerprint
and change exact compatibility automatically.

```mermaid
flowchart TD
    T[Template plus concrete arguments] --> S[Substitute one concrete definition]
    S --> G[Finite resolved value graph]
    G --> L[Validate field ownership and inline layout]
    G --> C[Compute copied ABI eligibility]
    G --> D[Infer symmetric persistence availability]
    D --> Q{Every reachable field supports persistence?}
    Q -->|Yes| R[Generate both static persistence traits]
    Q -->|No| P{Explicit record format requested?}
    P -->|Yes| E[Source diagnostic before Rust generation]
    P -->|No| V[Generate live transport without persistence traits]
    L --> V
    C --> V
```

[Permanent operation tests](../../crates/idl/tests/capabilities.rs) reject the
unsupported explicit format requests containing COM references, including their
optional, array, sequence, recursive and generic forms. They also compile accepted generated code and reconstruct a
recursive `Node<String>` with optional records, boolean arrays, positional generic
records, and an explicit custom-default policy. The
[generated persistence tests](../../crates/idl/tests/enum_decoders.rs) additionally
round-trip generated encoders and decoders and verify that live-reference
specializations fail Rust persistence trait bounds. The
[generic contract tests](../../crates/idl/tests/generics.rs) independently compile
producer/consumer bindings with different generic parameter names, pass copied
values through COM, and deliver recursive generic enum events to the peer's sink.
A third binding changes parameter positions while retaining identical concrete
field types and must fail signature negotiation. The
[parameter-position contract](IDL_GENERIC_VALUES.md#parameter-positions-and-contract-signatures)
and [focused tests](../../crates/idl/tests/generic_parameter_positions.rs) cover
fingerprints, lexical scope, nested types, and retained source names.

## Collection constructors and borrows

`Vec<T>` is owned variable-length storage. `[T]` describes an
unsized sequence referent. `&[T]` borrows readable elements and
`&mut [T]` is output-only. Implementations receive `NcOutputWriter`.
Only a successfully reported initialized prefix becomes native values.
The writer never reads old destination contents.
A record field cannot store either a slice or a borrowed slice. The old field
spelling `items: &[T]` no longer implicitly creates an owned vector; write
`items: Vec<T>` instead. Method buffers retain their call-scoped ownership.

`[T; N]` describes the inline type used for signatures,
specialization, metadata and code generation. `N` is a literal nonnegative u32
count, not a runtime value or an arbitrary const expression. Generic element
parameters are supported; const parameters on user-defined templates are not
introduced by this intrinsic. Array aliases have identical ABI fingerprints.
Normalization does not by itself change method-slot eligibility; the supported
positions below remain a separate recursively checked capability.

A zero-length fixed array is valid in local Rust data and stored values.
Live NCIDL callable value slots require positive fixed-array lengths wherever
their wire representation reaches an array. Resolution checks this after
substitution, including fields of copied or borrowed values and the elements
of readable and writable buffers. It follows record, enum, array, and sequence
fields. An unused type argument creates no wire field. NCB retains the ordinary
zero-count sequence encoding for stored arrays.

A generic method borrowing `&T` may be closed with `T = [u32]`; it then uses
the same buffer contract as `&[u32]`. A slice type argument does not grant storage
ownership or make an unsized record field valid. Owned vectors break recursive
layout cycles; arrays and optional inline payloads do not.

## Metadata

Resolved structural definitions are the source for conversion, layout checks,
and inspection metadata. Named references retain identity instead of infinitely
expanding recursive definitions. The [inspection graph](#com-inspection-graph)
describes these local Rust definitions and the boundary for application-defined
transport.

## Method and buffer positions

Copied arguments and copied results use `ComInlineValue`: their recursively
converted wire is self-contained. Generated wrappers encode before calling the
vtable; generated thunks decode before invoking application methods. A successful
foreign result is recursively validated before the wrapper returns it.

A matched readable buffer borrows live, aligned, producer-valid elements for
the call. The producer supplies valid Boolean values, enum tags and active
fields. A recursively proven matching layout allows direct borrowing, including
Boolean and eligible `ComOption` and `ComResult` elements. Plain calls
require this direct-borrow proof on both peers. A converted readable slice
such as `&[ComOption<()>]` needs a root `ComResult<_, Status>` because
the caller and provider may each need a fallible reservation. Empty inputs
need no allocation or pointer access and retain their logical offset.
Direct borrowing keeps the source immutable and live throughout the call.

Outputs use fresh write-only slots and a separate initialized-prefix count.
The caller never supplies old destination contents as input. For matching
layouts, `push` and `extend_from_slice` copy valid values directly.
The producer guarantees valid active fields in the prefix. The matched
caller checks each count without scanning shared storage. An explicit raw
import recursively checks arrays, records and selected payloads without
constructing temporary native aggregates. Callers acquire successful owned
COM results before buffer acquisition so a late failure drops the owner. See the authoritative
[directional buffer contract](COM_OUTPUT_BUFFERS.md) and
[prepared completion contract](COM_OUTPUT_COMPLETION.md).

For plain calls, obtain a `PreparedOutput` with `NcOutput::prepare` before
dispatch. Fallible calls take `NcOutput` directly and prepare it in the
wrapper. Preparation reserves the requested capacity for every local layout.
Completion allocates no additional storage.

External native adapters supply the values and storage required by the declared
call. Use checked raw import to test raw proposals before forwarding them to a
matched readable buffer or publishing them as typed output. IDL owns no native packing, alignment, or external-field mode. See the
[current ABI entrypoint](../abi.md) for binary versions.

## Current IDL spelling and supported use sites

```rust
struct Flags { enabled: bool }

struct Node {
    flags: Flags,
    children: Vec<Node>, // Explicit owned indirection in both IDL and Rust.
    selected: ComOption<Flags>,
    mask: [bool; 3],
}

interface ITreeSink {
    fn accept(&mut self, value: &Node);
}
```

The receiver implements `accept(NcValueRef<'_, Node>)` and calls `to_owned()`
before retaining the tree. The producer passes `NcValueRef::new(&node)?`.
`struct StillInvalid { child: ComOption<StillInvalid> }` is rejected: optional
presence does not introduce layout indirection.

Scalars, finite copied records/enums/bit sets, and recursively copied arrays
support copied method and buffer positions. `ComOption<T>` follows the same rule as
any enum: it is copied when all payloads are copied. Values containing sequences,
text, or COM references use the borrowed named-value form. Owning aggregate
returns remain rejected. A live copied array requires a positive length and a
copied element type.

An application declares ordinary interfaces for message delivery and commands.
The owning [IDL reference](IDL_MODULES.md#contract-changes)
tracks the current canonical encoding independently of the native COM ABI.

## COM inspection graph

`neocogi_com_sdk::idl_metadata::ValueType` describes scalar, text, named, shared
object, weak object, sequence and array fields. Named references carry a
declaration GUID. An optional field points to its closed enum definition, and
each alternative records its exact tag. A recursive field can refer back to its
own definition by GUID. `IDL_INTERFACE.value(guid)` finds a definition reached
through the interface's ordinary methods and required projections.

Shared and weak object fields carry the target IID. The generated module's
`IDL_NAMES` resolves these IIDs to exact callable identities and names. It also
provides names for value GUIDs. Each callable target has its own method metadata.

The runtime's [plugin inspection](../abi.md#runtime-and-global-registry)
reads plugin and root-factory descriptors. Source-level value definitions remain
local static metadata. An application that transports an introspection graph
must define its own COM contract and validate the received graph.

The [IDL source-map tests](../../crates/idl/tests/source_maps.rs) compile generated
bindings and verify that interface metadata and real COM calls agree. Generated
fixtures also cover recursive metadata and the distinction between shared,
exclusive and weak object capabilities.

## Regression evidence

| Contract | Executed proof |
| --- | --- |
| Checked paths reject invalid Boolean bytes | [By-value and input checks](../../tests/com/integration-tests/checked_values.rs) and [explicit raw output imports](../../tests/com/integration-tests/output_buffers.rs) reject invalid bytes. Fresh writers ignore old contents. |
| Only the selected enum/optional payload is read | [Core value tests](../../crates/core/tests/recursive_values.rs) cover uninitialized absent payloads; copied enum tests cover unknown tags. |
| Recursion is explicit and bounded | [IDL resolution tests](../../crates/idl/tests/resolution.rs) reject inline cycles; compiled generated bindings round-trip recursive trees and reject cyclic raw pointers. |
| Sibling fields share resource limits | Core and generated-binding tests exceed cumulative text/storage or depth budgets; zero-sized elements still consume work. |
| Matched read-only buffers preserve the source address | The no-default consumer and independent C test cover direct input, checked import, and zero-count admission. |
| Borrowed values cannot escape the call | [IDL resolution](../../crates/idl/tests/resolution.rs) checks source ownership positions; [compile-fail fixtures](../../tests/com/integration-tests/ui.rs) check receiver and source-guard lifetimes. |
| Acquired values survive producer storage | [Generated COM calls](../../tests/com/integration-tests/borrowed_values.rs) retain nested strings after source mutation/drop, accept static producer data without a static receiver borrow, and replace empty/repeated messages. |
| Failed buffer acquisition does not leak an owned result | [Foreign-style lifecycle test](../../tests/com/integration-tests/borrowed_calls.rs) transfers a real reference alongside an excessive count and checks that the reference is released and both buffers remain empty. |
| Generated metadata agrees with the callable contract | [Source-map integration tests](../../crates/idl/tests/source_maps.rs) compile matching metadata and execute the generated interface. |
| Core's built-in contracts use current lowering without allocation | The persistence regeneration test checks both committed binding halves; core also checks with default features disabled. |

These proofs exercise generated calls and independently compiled bindings, in
addition to converter unit tests. They do not claim to make unreadable foreign
addresses safe; the raw memory obligations above remain part of every call.

### Copied arrays

`[T; N]` arrays are copied values when `T` is recursively copied.
Within a live callable value slot, each fixed array has a positive length.
These arrays can occur directly in arguments and results, inside copied
records and enums, and as readable or writable buffer elements. The checked
`ValueArray<T::AbiRepr, N>`
codec validates every element on the checked path. A matched read-only buffer
can borrow fixed-array elements directly when the producer and recursive
layout proof establish the validity of the Rust array. Owning elements still
require borrowing a named aggregate.

Intrinsic array ABI identity is SHA-256 of the 16 ASCII bytes `neocogi.array:v1`, a little-endian
u32 element ABI tag, a little-endian u64 length, and a 32-byte element aggregate
digest (all zero for a scalar). Nested arrays contribute their existing digest.
This small const calculation shares SHA-256 with the IDL compiler; it does not
walk or retain declaration schemas. The fixed array element codes are
`0x01` for Boolean, `0x02` through `0x06` for u8, u16, u32, u64 and usize,
`0x07` through `0x0b` for i8, i16, i32, i64 and isize, `0x0c` and `0x0d` for
f32 and f64, `0x0e` for GUID, `0x0f` for status and `0x11` for aggregates.
Unit and nested arrays use the aggregate code. IDL inspection retains the
actual array element shape and count separately.

The [generic value guide](IDL_GENERIC_VALUES.md) specifies bundled library lookup,
`ComOption` ownership, conditional decoding, exact supported spellings, and the
migration from nullable optional inputs and implicit owned slice fields.

Value persistence traverses the [COM format interfaces](SERIALIZATION_FORMATS.md).
Named records supply field names and payload enums supply case names and ordinals.
NCB remains positional; named formats may select fields independently of encoded
order. The explicit default policy retains genuinely absent fields. The value
traits use format-neutral borrowed facades, while live COM wire validation and
object reconstruction retain their separate contracts.
