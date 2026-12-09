# COM object persistence

Applications select a format and create one `ObjectFactoryRegistry` from the
host's `RuntimeHandle`. A host can use a linked format factory or select a
format from a loaded serialization plugin. NCB and JSON both support this
contract. Their codec framing follows the
[serialization specification](../../docs/contracts/SERIALIZATION_FORMATS.md).

A class declares its saved fields through the concrete Rust struct and its
NCIDL field types. The `persist = "app.Class"` option attaches the built-in
`IPersistable` interface, generates `write_fields` and `read_fields`, and
writes the saved type GUID in the allocation's class metadata. Generic fields
use their resolved concrete field types. `#[com_persist(skip)]` excludes fields
the constructor initializes from live services, such as an observer.

```rust,ignore
use neocogi_com_sdk::{ComArc, ComMut, IUnknown, NcStatus, com_object};
use neocogi_com_sdk::persistence::{
    GraphLimits, IObjectWriterAbi, IPersistable, ObjectFactoryRegistry,
    ObjectReader, ObjectWriter, ReadObject, restore_arc, save_arc,
};
use neocogi_com_sdk::serialization::Limits;

#[com_object(persist = "app.Gain")]
struct Gain {
    value: u16,
}

impl IPersistable for Gain {
    fn write(&self, writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus> {
        self.write_fields(&mut ObjectWriter::new(writer))
    }
}

impl ReadObject for Gain {
    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        let (value,) = Self::read_fields(reader)?;
        Ok(Self { value })
    }
}

let format = neocogi_com_serialization::ncb::format(Limits::default());
let mut registry = ObjectFactoryRegistry::new(&runtime)?;
registry.register_arc::<Gain>()?;
let root = ComArc::<IUnknown>::try_new(Gain { value: 42 })?;
let limits = GraphLimits::default();
let bytes = save_arc(&format, &registry, &root, limits)?;
let restored = restore_arc::<IUnknown>(&format, &registry, &bytes, limits)?;
assert_eq!(root.com_typeid(), restored.com_typeid());
```

For a boxed class use `ownership = exclusive`, `register_box`, `save_box`
and `restore_box`. A linked provider can import a native constructor table.
A loaded provider can expose the optional `nc_get_persistence_constructors`
function described in the [native ABI](../../docs/abi.md#class-constructor-admission).
Import is explicit and is atomic for the complete table. Each registration
key selects one constructor and ownership policy. A load-only alias can select
an older schema's reader that constructs the current class. It does not join
the saved type table for new files.

## Document representation

The logical document is a sequence of three values. Field names are supplied
to the codec. GUIDs are arrays of 16 canonical UUID bytes.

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
ownership, and exact signed interface identities. The host checks the class
schema and its GUID when admitting native constructor metadata. It walks the
reachable class types before visiting objects, following owning Arc and box
field declarations. For an owning interface field it includes every matching
current class registered under that ownership policy. Weak fields alone add
no classes. See the [schema definitions](../com/src/persistence/schema.rs)
and [native admission](src/persistence/constructor_registry.rs).

## Object order and ownership

A counted writer traverses live objects twice. During discovery it assigns
one file ID per shared allocation, follows owning references, and records the
definition after discovering its dependencies. It retains shared owners for
the save. A weak-first reference can reserve an ID and a temporary weak
credit for address stability. A strong definition must be discovered for
every weak target. Adopted boxes are written inline where encountered. The
second pass emits definitions from leaves to root and checks the same
owning references occur in the same order. Callers preserve the saved view
across both passes and callback reentry. A repeated Arc field references the
same definition. Owning cycles fail before the sink receives bytes.

Restore admits the full type table before invoking a reader. It constructs
each shared definition in file order. An Arc field retrieves one strong
credit for an earlier definition and a box is constructed at its field.
Every shared definition must be used by an owning field or the root; a
shared root selects the last definition. Rust and native constructors
preserve the decoded owning fields and keep the restored graph and its
weak assignments private until the host returns success. The decoded
owning fields establish the strong links between restored objects.
The host checks the raw output's shape, exact interface and saved class
identity. Backing and cleanup follow the constructor's declared ownership
contract. A `WeakSlot<I>` is empty during construction. The reader
registers it for assignment to the decoded ID after the codec accepts the
document. An optional Local COM capability passed through
`restore_arc_with_context` or `restore_box_with_context` allows all readers
to acquire the same application service.

Save delivers one complete byte range after the codec finishes. Restore stays
private until the document, owning references and deferred assignments all
succeed. On failure, the host releases every owner acquired by the operation
and returns the original error. A native output slot stays untouched on
failure.

## Resource limits

The caller chooses codec limits for bytes, values, container counts and
value depth. The graph limits bound type IDs, objects, owning depth,
references and pending weak assignments. The host additionally caps active
codec and native callback nesting at 64 levels, object callbacks and owning
paths at 48 levels, and the combined object and stored aggregate release
path at 64 levels. These path bounds cover ownership and aggregates in
the stream. The host checks counts and required framing before
allocating their storage or passing them into providers. Formats keep
their own limits. Unknown type IDs return `NC_E_NOT_FOUND`, invalid object
references return `NC_E_INVALID_ARG`, exceeded limits return
`NC_E_OUT_OF_RANGE`, and allocation refusal returns `NC_E_OUT_OF_MEMORY`.
