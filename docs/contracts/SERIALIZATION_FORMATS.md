# COM serialization formats

Serialization formats are ordinary COM implementations. The canonical interfaces live
in [formats.ncidl](../../crates/core/schemas/neocogi/com/serialization/formats.ncidl).
Core owns their checked-in ABI, wrappers and scoped adapters; the SDK facade owns
ordinary implementation thunks and the runtime-selectable `Format` convenience API.
The bootstrap freshness test derives these halves from the single NCIDL source.
The reusable `neocogi-com-serialization` rlib owns every codec. The separate
`nc-serialization` crate only exports its native descriptor entry
point, following the platform implementation/shim split. Applications can
use a format factory directly or acquire one from a registered plugin.
Graph persistence borrows the application-selected format and supplies
typed operations to its exclusive sessions. Constructors and format calls
run outside catalog locks. See the host's [graph save output contract](../../crates/host/PERSISTENCE.md)
for ownership of a completed document.

This supersedes the 0.1.0 constraint that value traits accept concrete NCB cursors.
The retired generic Rust serializer/access traits are not restored. The new
format boundary consists of explicit C-compatible COM calls.

## Contracts and ownership

| Interface | Responsibility | Lifetime |
| --- | --- | --- |
| `ISerializationPlugin` | Select `ncb`, `json` or `json-graph`. NCB is always the default. | Shared static or dynamic plugin root |
| `ISerializationSequenceAssembly` | Optional assembly of codec-owned values with final ordering and late-bound unsigned integers | Exclusive projection of the selected serializer session |
| `ISerializationDiagnostics` | Read the first failure and copy its message/path | Borrowed projection of a failed owning session |
| `ISerializationFormat` | Create bounded document sessions | Shared COM factory; suitable for a plugin root |
| `ISerializer` | Accept typed scalars, named fields and container operations; finish one document | Exclusive `ComBox` for owned implementations |
| `IDeserializer` | Supply typed scalars and named/ordered children; require complete input | Exclusive `ComBox` owning its input |
| `ISerializationOutput` | Copy committed output into fresh caller storage | Borrowed projection of a completed serializer |

`ComSerialize` and `ComDeserialize` remain local, statically typed value traits.
Their arguments are `serialization::Serializer` and `Deserializer`, which hold
borrowed COM capabilities. Each operation invokes the selected implementation's vtable.
The application constructs its own Rust values; format implementations never receive
Rust trait objects, `String`, `Vec`, native field offsets or private object memory.

An assembly session captures complete values with the ordinary serializer
operations. It can also capture an index through `serialize_deferred_u32`.
`end_sequence_assembly` takes the permutation of sequence elements and a
separate array of final integers. Each deferred index selects one integer in
that array. Ordinary integers retain their original values. An optional
trailing sibling is collected first and emitted after the sequence. An invalid
permutation or unresolved index fails the session before it publishes output.
Direct clients may request last-member-first ordering for the enclosing
sequence. Graph save always discovers the entire graph before opening the
serializer. It supplies final counts and type indices in the second pass,
including when the selected codec offers this optional interface.

Text arguments use the ordinary readable byte-buffer ABI. They must have offset
zero and valid UTF-8. Names and text are copied or consumed before the call
returns. Source strings use a length-admission call followed by copying into a
fresh output buffer; the caller checks the exact reported and written lengths
and validates UTF-8 before constructing its own `String`.

The format factory acquires borrowed input before returning an owning source.
NCB owns its input bytes; JSON owns a parsed syntax tree, with no retained
caller pointers. A syntax failure produces a failed source with queryable details,
rather than discarding the explanation during factory creation.
The NCB objects retain concrete codec state in ordinary fields. The document
owner provides exclusive access to those fields through generated mutable calls.
Native callers supply that access under the boxed receiver contract.

## Session and container states

An owned session transitions from **Active** to either **Finished** or
**Failed**. `finish` requires exactly one complete root and balanced scopes;
a source also rejects trailing input. Successful finish freezes output and
rejects further format operations, including a second finish. A format or schema
failure retains the first implementation diagnostic and rejects all later operations. Discard the
session on failure. ABI validation rejects malformed arguments before implementation
entry; such rejected calls do not consume the document. A call with exclusive
access cannot be reentered on the same session while its borrow remains live.

Serialization names the next record field before writing its value. The
`write_record`, `write_sequence` and `write_map` calls declare exact counts.
Maps alternate typed keys and values. An option declares its presence, and
a variant declares its ordinal, name and payload arity. Each aggregate
completes as soon as its last child completes. A zero-child value completes
at its declaration. A completed nested aggregate supplies one child to its
parent. The standalone Rust `Serializer` checks exactly one value per delegated
`ComSerialize` write. In object persistence, each `Persisted::write`
implementation must supply one complete value. The host and codec check
aggregate counts across the stream. They cannot identify which Rust call
produced each element of a sequence. For
`[[1, 2], [3]]`, the codec receives three sequence declarations and three
scalar writes before document finish.

Deserialization enters a typed value before constructing it and validates
complete consumption when it leaves. The `read_record`, `read_sequence`
and `read_map` calls admit counts before typed allocation. All selected
containers complete at the existing value-leave boundary. Record constructors
request declared field names using the selected format's
[field-order rules](#record-field-order). A `false` result means the field is
absent. Malformed or truncated input returns an error. Completion rejects unknown
or unconsumed fields. Missing required fields fail construction.

To allow missing fields in a Rust derive, place `#[com_deserialize(default)]`
once on a struct with named fields. The decoder starts with
`<Self as Default>::default()` and replaces each field present in the
document. JSON may omit any field. Positional NCB can omit only a trailing
suffix. The serializer still writes every field, including values equal to
their defaults.

Both `ComSerialize` and `ComDeserialize` check this placement independently.
The helper is invalid on tuple structs, unit structs, enums, variants and
individual fields, including variant payload fields. The derives reject
`rename` and `rename_all`. Field and variant names follow their declarations.

A reader selects a representation only inside an entered, unread value.
Read-side NCB checks that state before advancing the byte cursor. A pending
variant admits further probes of the same tag until selection. A pending
string admits its one output copy. Neither state can complete or admit a child
while pending. A failure still ends the session and retains its first diagnostic.

Payload cases are probed by declaration ordinal and authored name and declare
whether a payload follows. NCB takes that shape from the matched declaration
without adding a wire byte. JSON checks the actual payload member. Numeric IDL enums and flags retain
their declared raw integer representation. Decoded maps reject duplicate keys.
A format that cannot represent a value must return an error; successful encoding
must preserve that value's semantics.

Fixed-array decoding requires the admitted sequence count to equal the target
array length before constructing any element. Existing implementation/facade count
failures retain precedence over the typed length check. Construction uses the
actual element layout and one initialized-prefix count, with no per-element
completion tag or allocator requirement. On error or ordinary Rust unwinding,
only completed elements are destroyed; a child owns its own unfinished fields.
Once all elements exist, ordinary array ownership takes over. A later sequence
value leave or document finish error drops that completed value normally.

This bounds avoidable construction metadata, not total native stack usage.
Returned arrays, containing records, element temporaries and alignment can still
require substantial space, and Rust does not guarantee elimination of all return
copies. Applications needing heap collection storage can use existing `Vec<T>`
or `Box<[T]>` decoding. Logical document limits are not a native-stack allocator.

JSON length and duplicate-key failures identify the enclosing container, without
inventing a next child index. Selected or missing record fields retain their
field name. A failure while entering a child identifies the attempted child;
failed entry does not advance that cursor. The first diagnostic stays immutable.

## Record field order

Each format's serializer and deserializer define how record fields are written
and selected. During graph output and input, the host passes field operations to
the selected format. During restore the host requests fields in schema
order, and the format resolves those requests against its own encoding.
After the format has consumed the document and finished, application
constructors read the validated fields in declaration order. This includes
objects read from JSON whose encoded keys were in a different order.
The host checks graph structure and the order of shared
object definitions according to the [graph contract](../../crates/host/PERSISTENCE.md#object-order-and-ownership).

- JSON identifies object members by name. `{"first":12,"second":34}` and
  `{"second":34,"first":12}` represent the same record. The reader can request
  those members in either order.
- NCB stores record values in the order of the write calls and reads them by
  position. Writers and readers use field declaration order for this format.

Elements in a sequence have positions, including in JSON arrays. `[12,34]`
and `[34,12]` represent different sequences.

## Limits and NCB

Defaults bound a complete document to 16 MiB, each container to 65,536 entries,
root-to-leaf construction to 64 values, and total values to 1,000,000. Every
implementation owns format-specific syntax/framing limits. The typed facade also
bounds foreign collection counts and string-allocation requests before reserving
storage. Initial sequence reservation remains capped at 4 KiB.

NCB uses its independent format version 1, the `NCB\x01` prefix,
little-endian scalars, u32 counts and ordinals, declaration-order record fields and
8-byte pointer-sized integers. Names are available to format implementations but do
not enter NCB output. No COM pointer, native padding or ABI signature is saved.
Typed `Option<T>` and `ComOption<T>` use the ordinary u32 variant index for
`None` and `Some`. `Result<T, E>` and `ComResult<T, E>` use that index for
`Ok` and `Err`. The explicit option operation uses a one-byte presence flag.
The NCB protocol stack supplies the open depth for both configured limits and
its fixed ceiling of 128 values. Closing a value reduces the open depth without
refunding cumulative value charges. The fixed stack keeps fixed-buffer
operations allocation-free.

`neocogi_com_serialization::ncb::{to_vec,to_slice,from_slice}` and measurement are NCB conveniences
using the same COM protocol. Borrowed input and fixed output use nonretainable
scoped COM objects. `ScopedSerializer::borrow_mut` and
`ScopedDeserializer::borrow_mut` return a `ComMut` from the enclosing scope to
the serializer or deserializer facade. A required `UnsafeCell` and busy flag
admit one mutable foreign call at a time. The state reborrow ends before
the gate releases. The enclosing scope keeps the value live and the method
view grants access only for that borrow.

NCB conveniences preserve detailed local byte-offset errors. COM format methods
return `NcStatus`; no Rust error representation crosses an artifact boundary.
An owning NCB factory returns `NC_E_OUT_OF_RANGE` when its byte limit cannot
hold the header. A refused output-buffer reservation returns
`NC_E_OUT_OF_MEMORY`, both during creation and during a write. Creation failures
precede session diagnostics. Once writing has begun, the session retains its
first failure status and byte offset.
`ncb::NcbSerializer::create` and `ncb::NcbDeserializer::create` construct ordinary
owning objects. The strict native source constructor returns a native NCB error
on failed admission. `ncb::format` selects NCB; `Format::new` selects any compatible
COM factory supplied by an application or acquired from a plugin.

## Feature selection and JSON grammar

NCB is unconditional, including with `--no-default-features`; there is no `ncb`
feature to disable. The rlib defaults enable allocation and its static `plugin_descriptor`; neither
NCB nor optional JSON requires standard-library support. The rlib's `json` feature
adds the custom JSON codec for static users. The dylib always links both NCB and
JSON, including with `--no-default-features`; it has no format feature switches.
The built-in plugin validates names before allocating. A nonzero offset or
invalid UTF-8 returns `NC_E_INVALID_ARG`. Unknown names return
`NC_E_NOINTERFACE`, as do `json` and `json-graph` when JSON is disabled.
`default_format()` and `format("ncb")` select the same NCB implementation.
Fixed-buffer NCB also works in a `no_std` consumer without default features.

JSON uses our own bounded UTF-8 parser and compact writer. It has no external
runtime parser/serialization dependencies. The private finite syntax enum stores
only JSON syntax; application payloads and dynamic Rust value traits never enter
it. Parsing is single-pass after UTF-8 admission. Unescaped strings and output
text runs are copied in bulk. Error coordinates/path strings are constructed only
on failure. Rust's standard numeric conversion/formatting preserves finite floats.

| Value or operation | JSON representation |
| --- | --- |
| Unit | `null` |
| Boolean, integer, finite float, string | Ordinary scalar syntax |
| Record | Object/mapping using authored field names |
| Tuple or sequence | Array/sequence |
| Explicit option operation | `null` for absence or `{"$some": value}` for presence |
| Enum case | `{"$case": "Name"}` plus optional `"$value"` payload |
| Map with arbitrary typed keys | `{"$map": [[key, value], ...]}` |

Typed `Option<T>` and `ComOption<T>` use the ordinary enum row with cases
`None` and `Some`. Both result types use the `Ok` and `Err` cases.
Nested options preserve `None`, `Some(None)` and `Some(Some(value))` distinctly.
Non-finite floats are rejected by the text formats. Signed/unsigned integer
endpoints and finite float bits, including negative zero/subnormals, round-trip.
JSON validates number grammar before converting: no leading zeros, incomplete
fractions/exponents or non-finite values. Integral syntax must fit i64/u64;
floating syntax must fit finite f64. An accepted number requested as f32 or f64
converts directly to that width with correctly rounded conversion, without an
intermediate f64 rounding for f32. `-0`, `-0.0` and `-0e0` preserve floating sign;
integer `-0` still acquires as zero. Correctly rounded underflow to signed zero
is permitted. Requested-width overflow fails that typed acquisition with
`NC_E_OUT_OF_RANGE`; finite f64 syntax beyond f32 range remains a valid source.
Integer acquisition requires integral syntax even for spellings such as `1.0`.
These external-input rules supplement the own-writer bit-round-trip guarantee.
The JSON source retains concrete numeric values for both floating widths and no
caller input borrow or per-number allocation; finite f64 and optional f32 are
parsed directly while the validated token is available. The parser preserves
signed versus unsigned integral spelling so typed floating acquisition can
retain integral negative zero. String parsing validates every escape and
surrogate pair, rejects lone surrogates/raw ASCII controls, and preserves Unicode.
Duplicate object keys, trailing commas and trailing data are rejected. Decoded
maps also reject duplicate typed keys.

The writer checks that a value has a valid destination before applying resource
limits. Invalid UTF-8, nonzero text offsets and non-finite numbers also fail
before resource accounting. At each start it charges the minimum JSON bytes
required by the value, including delimiters and declared separators, before
staging syntax. Record selection checks for a vacant field before charging and
copying the field name. Finishing checks the exact byte length after escaping
and numeric formatting. A failed writer retains its first error and exposes
no output.

Text syntax has a separate maximum depth of 128 and bounded overhead for explicit
map/case framing: syntax depth is at most `min(3*depth+4,128)`, total syntax nodes
at most `3*values+16`, and syntax containers at most `max(elements,2)`. Writers
check the same bounds before emission. Logical budgets remain exact and retain
encoder/decoder symmetry. Output bytes, including escaping/framing, are bounded
before each append. NCB remains the direct byte codec; it builds no syntax tree.

## Failure diagnostics

The Rust `Serializer` records the first error it observes from a write
operation or a delegated `ComSerialize` implementation. Later operations
through that facade return the stored status before invoking application code
or a COM writer method. A closure that catches the error and returns success
still fails serialization. The owning SDK driver drops a failed writer and
copies bytes only after a successful finish. A caller retaining a lower-level
session can inspect its diagnostic before discarding it.

For a Rust-detected write failure, `Format::serialize` and the borrowed
`Serializer::new` report the first error to the format once.
`Format::serialize_status` discards its own writer with zero automatic reports
and omits diagnostic queries. An explicit `Serializer::error` sends one report
in either mode when the writer is active. Forwarded write and finish failures
preserve the status and any diagnostic already recorded by the codec. The
host's scoped object writer preserves its first recorded status across borrows.

On reads, `Deserializer::record` and `sequence` return the callback's result
to the decoder. The decoder may handle a local application error there.
For example, after reading every field, a decoder may substitute a default
for a gain outside its preferred range. The codec still checks complete
consumption when the enclosing value ends. Recovery never rewinds the input.

An error escaping a `Deserializer::value` callback, including a child decoded
through `read`, is reported to the session. Calling `reader.error`,
`fields.error` or `items.error` explicitly reports a failure too. Once the
codec records a failure, returning a fallback value cannot make the document
succeed.

When typed construction detects a failure, `ISerializer::fail` and
`IDeserializer::fail` carry its `Status` separately from the diagnostic text.
Caller-side bounds report `NC_E_OUT_OF_RANGE`. A typed application error
keeps its negative status when it is the first failure. A nonnegative report normalizes to
`NC_E_INVALID_ARG`. A valid report on an active session records that failure and
returns its status. A failed session returns its first recorded status, and a
finished session rejects a failure report with `NC_E_INVALID_ARG`. The active
session records `NC_E_INVALID_ARG` for invalid UTF-8 or a nonzero text offset.
Raw buffer admission precedes implementation entry. Restore discards a failed source
without requesting implementation diagnostics.

The Rust `Deserializer` uses the failure status returned by `IDeserializer::fail`
for both a format reader and a borrowed object reader. For example, if a
Boolean read fails with `NC_E_INVALID_ARG` and a decoder translates it to
`NC_E_CLOSED`, the caller receives `NC_E_INVALID_ARG`. This keeps the
original diagnostic available to `Format::deserialize`.

Owning supplied sessions expose `ISerializationDiagnostics`. Its read-only
`metadata()` returns the first failure's status, source coordinates and both
UTF-8 byte lengths in a copied `DiagnosticInfo`. Message and path bytes use
separate copy calls. Short output storage publishes no prefix. The SDK admits
each text length independently up to 65,536 bytes and verifies the advertised
length against both the returned count and the copied buffer length. Each
copied buffer must be valid UTF-8. Queries preserve the original failure.
Active or successfully finished sessions report that no failure exists.

For both static registration and native loading, the built-in serialization
plugin reports `NC_E_OUT_OF_MEMORY` if allocation of the root or a selected
format is refused. Root acquisition returns the failure as the bootstrap
status. `default_format()` and `format(name)` deliver it in the declared
`ComResult::Err` arm. Neither failure transfers an owner. Callers can retry
on the same binding or root. This guarantee starts after registration.
The direct Rust helpers `factory()`, `ncb::factory()`, `ncb::format()`,
`json::factory()` and `json::graph_factory()` use Rust's infallible allocation
policy and can abort on refusal.

Built-in NCB and JSON status-returning slots report `NC_E_OUT_OF_MEMORY`
when required codec-owned storage is refused. This covers owning session
creation, input, syntax and cursor storage, and construction and finish of
the output. JSON can refuse source creation when parsing runs out of storage.
Ordinary invalid input supplies a rejected source with its first diagnostic
when the source object can be allocated. If allocation of optional diagnostic
text or a path is refused, the codec preserves the original status and any
known coordinates and supplies static text or a root path. The status-only
graph calls propagate codec failures. Application values, caller-side SDK
diagnostic enrichment and other codec implementations have their own
allocation contracts.

NCB supplies its exact failure cursor and native diagnostic. JSON syntax
errors include an exact zero-based byte offset and one-based line/column. Columns
count Unicode scalars, and lines count LF separators. Typed text failures report the expected type and a field/index path,
for example `$.items[0].count`. JSON uses dot notation for field identifiers made
of ASCII letters, digits and underscores, with a letter or underscore first.
Other literal keys use bracketed JSON string syntax, such as `$["a.b"]` for a
single dotted name. A semantic path does not fabricate a source coordinate
after parsing. Unavailable offsets use `u64::MAX`, and unavailable
line/column use zero in COM. The native NCB helpers retain their existing error
representation and allocation-free diagnostics.

`Format::serialize` and `deserialize` return a caller-owned `serialization::Error`
with `status`, `message`, `path` and optional coordinates. They copy the diagnostic
before releasing the failed COM session. Low-level creation/traversal methods
still return `NcStatus`; callers retaining a session can query details themselves.
Diagnostic details accompany the returned operation only if the implementation reports
the same failure status. Otherwise the original operation status uses a generic
diagnostic. Diagnostic copies are bounded to 64 KiB each in the
convenience API. A selected JSON field uses its stable index in the parent
record. Present field acquisition copies no name. The reader formats a path
only on failure.

After typed field construction succeeds, the deserializer asks the implementation to
complete the record so it can diagnose unconsumed fields at the enclosing record.
The facade also rejects an inconsistent remaining count if the implementation reports
successful completion. Required-field and invalid-value errors arise during
field construction and keep their field diagnostics.

## Usage and object persistence

```rust,ignore
use neocogi_com_sdk::serialization::{Format, Limits};
let format = neocogi_com_serialization::ncb::format(Limits::default());
let bytes = format.serialize(&state)?;
let restored: State = format.deserialize(&bytes)?;
```

The format is selected at runtime; the same value implementations work with a
different factory. Callers can also use the interfaces and typed facades directly
for document sessions and output-copy control.

Handwritten value codecs accept `Serializer` or `Deserializer` and return
`NcStatus`. A writer uses `record` with `write_field`, or `sequence` with
`write` for each element. Each method verifies completion of the supplied
body. A decoder runs inside a value scope and uses `read` for each child.
A transparent scalar wrapper delegates in the current scope, and an
anonymous aggregate enum payload gets its own scope.

Application values and persisted object fields use the same format interfaces.
A persistence call supplies an explicit `Format` and a caller-owned registry
of class readers. `IPersistable::write` emits a field record, including
typed ownership references. The host handles shared definition order, weak
assignment and the allocation identities in the document. The format
interfaces control the encoding. See the
[graph document and constructor contract](../../crates/host/PERSISTENCE.md).

Published `0.3.0` uses ABI v2 discovery. This branch uses unreleased ABI v4, documented in the [development ABI
specification](../abi.md). NCB documents continue to use format version 1.

## Verification

The [size and throughput report](../SERIALIZATION_COSTS.md) records the deployed
shared library, static feature choices and historical configurable-shim results,
including profile choices and reproduction commands. The current dylib always
contains both formats.

The binary persistence suite retains golden bytes, exact resource boundaries,
allocation-free measurement, malformed input and partial-construction cleanup.
Format tests exercise independently implemented named JSON record/case implementations and
a separately built native plugin, using the same typed values through COM.
An independent JSON fixture also verifies that implementations need not share
the supplied codecs' Rust storage or parser. Production JSON tests cover all
value shapes, numeric endpoints, finite floating bits, limits and diagnostics. Scoped tests reject retention, invalid raw scalar storage
and reentrant mutation. Core and facade reduced-feature builds remain required.

Archive qualification checks the extracted NCB library without default features,
executes fixed-buffer NCB in that feature selection, and verifies that the
default static plugin omits JSON. The all-features lane exercises JSON support.
