# COM object persistence

Applications select a format and create one `ObjectFactoryRegistry` from the
host's `RuntimeHandle`. A host can use a linked format factory or select a
format from a loaded serialization plugin. NCB and JSON both support this
contract. Their codec framing follows the
[serialization specification](../../docs/contracts/SERIALIZATION_FORMATS.md).

A concrete `#[com_object]` struct declares its saved fields. The macro adds
the paired `Persisted` implementation, exposes its writer through
`IPersistable::write`, and writes the saved type
GUID in the allocation's class metadata. `#[com_persist(skip)]` excludes fields
the constructor initializes from live services, such as an observer.
Unit structs write an empty record. Tuple fields use their zero-based Rust
positions as field names, including gaps left by skipped fields. A field
that is conditional across Cargo builds must be skipped. Conditional tuple
fields follow all saved fields so their positions stay stable.

Use `#[com_object(persist = false)]` for live resources such as a channel
endpoint or an active serializer. This disables both directions. The object
keeps its ordinary COM identity and has no saved schema or `IPersistable`
interface. Leave field annotations off these types. A unit class with
automatic persistence still saves and reads an empty record.

`persist = "app.Class"` gives the concrete class a saved name that survives
moving or renaming the Rust type. An open Rust generic remains a live COM class.
To save different specializations, give each a concrete COM struct with an
explicit stable name and register its reader. For example, `Counter7` and
`Counter9` can both declare a `value: u32` and use the same generic Rust
implementation with different const arguments. Each generated class has a
different saved GUID and selects its own constructor.

Import `ComObject` to read a concrete class's GUID before construction.
For a live owner, `com_typeid()` returns that class identity through any
selected interface. Both operations also work for ordinary classes, so
the GUID alone does not tell you whether an object supports persistence.

```rust,ignore
use neocogi_com_sdk::{ComArc, ComObject, IUnknown, com_object};
use neocogi_com_sdk::persistence::{
    GraphLimits, ObjectFactoryRegistry, restore_arc, save_arc,
};
use neocogi_com_sdk::serialization::Limits;

#[com_object(persist = "app.Gain")]
struct Gain {
    value: u16,
}

let format = neocogi_com_serialization::ncb::format(Limits::default());
let mut registry = ObjectFactoryRegistry::new(&runtime)?;
registry.register_arc::<Gain>()?;
let class_id = Gain::com_typeid();
let root = ComArc::<IUnknown>::try_new(Gain { value: 42 })?;
assert_eq!(root.com_typeid(), class_id);
let limits = GraphLimits::default();
let bytes = save_arc(&format, &registry, &root, limits)?;
let restored = restore_arc::<IUnknown>(&format, &registry, &bytes, limits)?;
assert_eq!(root.com_typeid(), restored.com_typeid());
```

The generated reader decodes each saved field and initializes skipped fields
with `Default`. Add `after_deserialize = Self::rebuild` for a fallible cache
update on the private value before allocation. A provider can attach a live
service from `reader.construction_context()` after `reader.read_value::<T>()`.

An inline Rust struct or enum can use `#[derive(Persisted)]` in its
defining crate. Its metadata, writer and reader use the same fields. Use
`WeakSlot<I>` for deferred assignment. Rust checks all nested types, even
empty vectors or inactive variants. A missing implementation fails at build
time. Inline values need no object ID or registration. See the
[SDK example](../com/README.md) and [construction rules](../../docs/contracts/COM_OBJECT_CONSTRUCTION.md).

For a boxed class use `ownership = exclusive`, `register_box`, `save_box`
and `restore_box`. `Persisted::read` builds the private Rust value.
A current or historical native constructor can also
complete private setup that needs the allocated owner, such as installing a
weak pointer to itself. A linked provider can import a native constructor table.
A loaded provider can expose the optional `nc_get_persistence_constructors`
function described in the [native ABI](../../docs/abi.md#class-constructor-admission).
Import is explicit and is atomic for the complete table. Each registration
key selects one constructor and ownership policy. A load-only alias can select
an older schema's reader that constructs the current class. It does not join
the saved type table for new files. A changed input shape requires the old
canonical schema bytes in `input_schema` and `input_schema_len`. A same-shape
alias uses null and zero. Registration validates supplied bytes against
the historical GUID. The reader consumes those old fields and must return
the current class and its exact signed interfaces.

## Document representation

The logical document is a sequence of three values. The codec receives field
names, and its writer and reader define
[record field order and lookup](../../docs/contracts/SERIALIZATION_FORMATS.md#record-field-order).
GUIDs are arrays of 16 canonical UUID bytes.

```text
[
  [TypeId, ...],
  [{ id: ObjectId, type_index: u32, fields: record }, ...],
  ArcRef(ObjectId) | InlineBox({ type_index: u32, fields: record })
]
```

The type list is nonempty, sorted by UUID bytes, unique and contains no nil
GUIDs. Each ID identifies a concrete class contract. A `type_index` is a
zero-based index into that list. Each object ID is nonnil, unique within
the document and identifies one shared allocation. A boxed value is inline.

| Variant | Ordinal | Payload |
| --- | --- | --- |
| `ArcRef` | 0 | Shared allocation's `ObjectId` |
| `WeakRef` | 1 | Shared allocation's `ObjectId` |
| `InlineBox` | 2 | Record with `type_index` and `fields` |

The class schema contract derives the saved type GUID from the class's
qualified name and canonical field declarations. The canonical bytes include
scalar kinds, named value GUIDs and their reachable definitions, reference
ownership, and exact signed interface identities. A declared field type and
its transitive dependencies are part of the schema even when the value is
absent. For example, `Option<PanelSettings>` requires `PanelSettings` and
`Option<ComArc<IWidget>>` requires the signed `IWidget` contract, including
when those fields hold `None`. The host checks the class schema and GUID when
admitting native constructor metadata. See the
[schema definitions](../com/src/persistence/schema.rs) and
[native admission](src/persistence/constructor_registry.rs).

The type table contains one GUID per concrete class of an object saved in
the document, including the root and inline boxes. For a live Arc or box
behind an interface, the host reads the class GUID from the allocation's
type information, in the extended `IUnknown` vtable at entry zero. It uses
that GUID to check the exact class registration. For example, when a saved
`ComArc<IWidget>` points to a `Panel`, include `Panel`. A registered `Button`
implementation contributes nothing unless an object of that class is also
saved. Unused registrations do not change document bytes, readers required
at restore, or the type count charged to the graph limit. Weak fields alone
add no classes. See the [ABI v4 graph
contract](../../docs/abi.md#graph-save-and-restore).

The type GUID describes the saved schema. A registry row also requires its
exact signed interface catalog. During save the live class must match the
current reader's catalog, including facets unused by the document. During
restore a returned owner must match the selected row's current class and
catalog. Independently compiled providers can supply the same contracts with
different native table addresses and orders.

### Canonical class schema

An explicit class name consists of at least two dot-separated ASCII
identifiers. An identifier starts with a letter or underscore and may then
include digits. Its nominal GUID is UUIDv5 in `NC_COM_GUID_NAMESPACE` over
`neocogi.persisted-class.v1`, one zero byte, and the class name as bytes.

The default Rust class name is the exact UTF-8 module path followed by
`::` and the struct identifier with any `r#` prefix removed. Its namespace is
UUIDv5 in `NC_COM_GUID_NAMESPACE` over `neocogi.persisted-rust-class.v1`.
Its nominal GUID is UUIDv5 in that derived namespace over the default name.
Same-named function-local structs in one module need distinct explicit names
when they represent different saved classes.

Derived Rust value names have their own UUIDv5 namespaces. Derive each
namespace from `NC_COM_GUID_NAMESPACE` and the ASCII bytes of
`neocogi.rust-value.v1` for `#[com_persist(name = "app.Extent")]` or
`neocogi.rust-path.v1` for the default Rust path. Hash the exact UTF-8 name
in that namespace using UUIDv5. Both use the existing named-value tag.
NCIDL values retain their signed definitions. The implementation verifies
distinct local Rust declarations sharing a name, including their reachable
definitions, on entry to the class writer or `ObjectReader::read_value`. Static
addresses serve only to terminate local recursion.

The saved type GUID is UUIDv5 in that nominal GUID over the 32 SHA-256 digest
bytes of the canonical schema.

The canonical schema starts with the ASCII string `neocogi.persisted-stream.v1`,
one zero byte, a definition count and the definitions. Counts, array lengths, tagged enum ordinals and
UTF-8 byte lengths are big-endian `u32`. Each definition starts with its
canonical UUID bytes and a one-byte shape tag. The class's record comes first
with a nonnil nominal GUID. Exactly its reachable named value definitions
follow in lexicographic UUID byte order. Each appears once and uses a GUID
distinct from the root. Recursive references use the same nominal definition.
Repeated definitions from different providers must agree through their
dependencies. Member names are nonempty, length-prefixed UTF-8 and unique
within their record, enum or named payload.

Admission allows up to 1 MiB of schema bytes, 256 named definitions plus the
root and 64 levels of inline type descriptors. It rejects an incomplete or
unreachable named definition, reserved or unknown tags, malformed fields and
trailing bytes. A sequence such as `Vec<Node>` can refer back to the
containing definition. A cycle through only records, enum payloads,
arrays, options and results would require an infinite inline layout.
Registration rejects such cycles with `NC_E_INVALID_ARG`.

The host can index an admitted schema once per file row. Field types point
into the checked bytes, named references resolve to their definitions,
and Result stores the position of its second type. This lets a reader use
the same index for every occurrence without expanding recursive definitions.

Shape tag `0x05` is reserved.

The schema compiler caps expansion and equality checks of structural Result
payloads at 1,048,576 type occurrences each. Repeated references to the same
payload count at each occurrence. The encoded byte, nesting and named
definition limits also apply.

| Shape tag | Encoding after the tag |
| --- | --- |
| `0x01` Record | Field count, then each field's length-prefixed name and type in declaration order |
| `0x02` Numeric enum, `0x04` flags | One width byte (8, 16, 32 or 64 bits), one signedness byte (0 for unsigned, 1 for signed), member count, then each name and big-endian 64-bit value. Each value fits the declared storage width. Signed values use two's complement. Flags use signedness 0. |
| `0x03` Tagged enum | Case count, then each zero-based `u32` index, name and payload tag. Tags 0, 1 and 2 are unit, tuple and named payloads. Tuple and named payloads carry a field count. Tuple fields omit names. |

| Type tag | Encoding after the tag |
| --- | --- |
| `0x10` Unit, `0x12` text | Empty |
| `0x11` Scalar | One code from 0 through 12 in order `Bool, I8, I16, I32, I64, U8, U16, U32, U64, F32, F64, Guid, Status` |
| `0x13` Named | The referenced definition's nominal UUID bytes |
| `0x14` Sequence, `0x19` standard option | Element or payload type |
| `0x15` Array | Length and element type |
| `0x16` Arc, `0x17` weak, `0x18` box | Interface IID followed by the 32-byte ABI signature |
| `0x1a` Result | Success payload type followed by error payload type |

A saved `Result<T, E>` or `ComResult<T, E>` includes both declared payload
types in its class schema. Its record data contains the selected `Ok` or
`Err` variant and that variant's payload.

`example.Gain` with the field `gain: u16` has nominal GUID
`08633bb3-438a-551f-88e6-1c122534b12c` and saved GUID
`a349b056-6571-58ba-bdb2-4e156142b33e`. The
[independent C fixture](../../tests/com/integration-tests/fixtures/native-c-abi/native/caller.c)
checks the canonical bytes and saved GUID against a generated Rust class.

## Object order and ownership

All formats use two passes. During traversal the host uses
one allocation-address map to index its shared definitions and weak pins. The
first strong encounter retains one credit for the original `IUnknown` pair.
Repeated Arc fields refer to the same definition. The host borrows
`IPersistable` from the retained owner for its writer call. Each discovery
call for a shared definition or boxed root records Arc targets and paths,
weak targets and inline box classes in encounter order from
its writer and all its inline box writers. The host visits the recorded
shared children in depth-first order after the enclosing writer returns.
An inline box runs its provider synchronously at the field, within its
owner borrow.

A provider writes one counted body record. Each aggregate completes when its
last child succeeds, and an empty aggregate completes when declared. Counted
discovery applies those rules through the host's writer scope. The provider
must complete its body before returning success.

The SDK generates direct calls such as `writer.write_record(1)?` and
`writer.write_field("value", &self.value)?`. An explicit implementation of
`Persisted::write` must write exactly one value matching `Self::TYPE`.
For example, two calls writing two elements and then zero elements can
satisfy a sequence's declared length of two while violating that rule.
The host checks the total counts and the placement of record field names.
It cannot observe the boundaries of the individual Rust calls.

On restore, `reader.read_record(1)?` checks the count before
`reader.read_field("value")?` decodes the required field. Rust infers the
field type from its use in the constructor. The reader checks complete
consumption of each field and sequence element. An enum payload containing
a record or a sequence occupies one nested value, even when empty.
The first failed read prevents all subsequent field constructors from running.

In an object body, `Option<T>` and `ComOption<T>` share the graph's tagged representation.
`None` is variant 0 with no payload. `Some` is variant 1 with one payload that
uses the graph representation of `T`, including when `T` is another option.
A declared option field is required in the record even when its value is
`None`. Rust callers of `ObjectWriter::write_value` and
`ObjectReader::read_value` use this representation, just as generated field
operations do. The format encodes the tag and any payload using its normal
variant operations. Standalone value serialization has separate option
operations.

A weak-first reference can reserve a file ID and keep a temporary weak credit
for address stability without promoting the target. The host releases this pin
after retaining the same allocation strongly. Every weak target must have a
strong definition. Owning cycles return `NC_E_INVALID_ARG`. The host opens the
selected serializer only after traversal succeeds. It writes the sorted
class GUIDs, the shared definitions after their owning dependencies and
the root. Each body must repeat the recorded references exactly, including
inline boxes within nested records. Replacing two box classes A and B with
two occurrences of B fails with `NC_E_INVALID_ARG` before publication.
This keeps the file table equal to the set of actual emitted classes.
File IDs are deterministic for the same discovery order and identify
allocations within one document. A different discovery order may assign
different IDs. Callers preserve the saved view throughout save, including
callback reentry.

The host supplies the final sequence lengths and class indices to every
format, including NCB and JSON. Every field, including scalars, must stay
stable through callback reentry. The host checks pointer operations and
does not buffer scalar values for comparison.
Providers must use the typed object reference methods for all pointers.

The first error recorded by a scoped writer takes precedence over the status
returned by that provider. After Rust `ObjectWriter` observes a write error,
later operations on that Rust writer return the first status before calling
another field implementation or a native writer method. Enclosing write operations
return that same status even if an implementation catches it and returns success
or a different error. The host retains its first recorded status across
separate Rust borrows.

When the current provider returns an error after queuing a new shared child,
save stops before calling that child's provider. If a later shared child
call fails, save returns that failure. Inline box failures propagate through
the field operation in the active writer.

## Validation and reconstruction

Restore decodes the selected format once. Before calling any application
reader the host checks every file class and its registered input schema,
decodes all fields and calls the format's `finish()`. The registry may
contain extra classes. Every listed row must occur in a definition or a
box, including a boxed root. A historical alias accounts for its own row.
References require the exact signed interface in the target's current
catalog. Each owning Arc refers to a previous definition. The final
definition is the shared root, or the root is an inline box. Every shared
definition must have an incoming owner. Because owners always refer
backwards, this also establishes reachability. Weak references alone
cannot keep disconnected definitions in the document.

The host keeps the checked fields as a flat sequence of typed values
with subtree bounds. Names borrow the input schema. Text bytes share one
buffer. This allows construction from a one-shot source after trailing
data, unresolved weak targets and unused classes have been ruled out.

The same scoped `IObjectReader` now reads each validated record in its
declaration order. Every field must be read exactly once. An Arc retrieves
a strong credit for a completed definition. A box is constructed inline.
The host adopts each returned owner under its declared policy, then checks
the current class and exact catalog. Each shared definition must yield a
distinct allocation. A `WeakSlot<I>` stays empty until every owner exists.
The host retains the assignment object and binds it once, even if the Rust
field moves during construction. A failure keeps the root private.
Application readers must preserve owning fields and avoid publishing side
effects during construction. The optional Local service supplied through
`restore_arc_with_context` or `restore_box_with_context` remains available.

Native save transfers one finished boxed `ISerializationOutput` owner after
checking its byte length and buffer extent. The caller can copy the bytes and
release the owner independently of the registry, format and root borrows.
The Rust convenience calls copy once into a caller-owned vector. Restore stays
private until the document, owning references and deferred assignments all
succeed. On failure, the host releases every owner acquired by the operation
and returns the original error. A native output slot stays untouched on
failure.

## Reporting a failure

`IObjectWriter` and `IObjectReader` inherit the [format failure
rules](../../docs/contracts/SERIALIZATION_FORMATS.md#failure-diagnostics).
Call `fail(status, message)` with a negative status and a complete UTF-8
message at offset zero. An empty message is valid. On an active scope,
invalid UTF-8, a nonzero offset or a nonnegative status causes the host to
record and return `NC_E_INVALID_ARG`.

The host validates the borrowed message without copying it or charging the
graph's decoded text budget. It retains only the first failure status.
Subsequent reports return that status even if their messages are malformed.
For example, a valid `NC_E_CLOSED` report followed by invalid UTF-8 leaves
the scope failed with `NC_E_CLOSED`.

## Resource limits

The caller chooses codec limits for bytes, values, container counts and
value depth. The byte limit applies to the complete encoded document.
The host validates field and variant names as text. The codec accounts for
their encoded bytes when its format writes those names.
The graph limits bound type IDs, objects, owning depth,
references, pending weak assignments and decoded text. The aggregate
`decoded_text_bytes` limit defaults to 16 MiB for each save pass and for
validation. A compact format can decode more text than it stores. Empty
text costs zero. Each string also fits the codec byte limit. The value
count bounds the number of typed nodes. For example, on x86-64 Linux
a node currently takes 32 bytes. A million nodes use about 30.5 MiB
before spare capacity, text, indexes, format storage and rebuilt owners.
This is a Rust implementation detail. A large sequence of small integers
can therefore need considerably more memory to restore than its file size.
The host caps active codec and native callback nesting at 64 levels, simultaneously active object callbacks
and owning paths at 48 levels, and the combined object and stored aggregate
release path at 64 levels.

Save checks a shared definition's wire framing at its own position under the
document and shared-definitions sequence. It charges that framing once per
pass, including when the shared definition is reached from a boxed root.
Each shared provider runs within the scopes for its own definition. Inline
box providers also count against the active scopes of their caller. The
host tracks owning and release paths through inline boxes and enclosing
aggregates. Before entering a new shared provider, the host checks that the
remaining allowance admits at least one more object level and release level.
It checks a completed child's measured paths against the allowance at each
reference.

The host checks counts and required framing before allocating their storage
or passing them into providers. Formats keep their own limits and allocation
behavior. Unknown type IDs return `NC_E_NOT_FOUND`. Unused type rows and
invalid object references return `NC_E_INVALID_ARG`. Exceeded limits return
`NC_E_OUT_OF_RANGE`.
A refused host reservation returns `NC_E_OUT_OF_MEMORY`. A failure reported
by a format unwinds the private graph and propagates its status.
