# Generic values, collection ownership, and standard enums

This is the current contract. It replaces the former standard Rust aliases in NCIDL and
the context-dependent interpretation of `&[T]` fields. Backward compatibility
with those spellings/encodings is not provided; regenerate contracts and rebuild
all consumers.

## Which types the compiler understands directly

| Spelling | Meaning | Storage and use |
| --- | --- | --- |
| `ComArc<I>` | Owned reference to a closed interface | Retains the implementation through a shared owner |
| `ComWeak<I>` | Shared weak reference to a closed interface | Used in record and enum fields and method results. Keeps the allocation header live after value destruction. |
| `ComBox<I>` | Exclusive object owner | By-value method input or explicit owned result |
| `Vec<T>` | Owned collection of values | Record/enum fields; explicitly indirect, including recursive trees |
| `[T]` | Unsized sequence referent | Cannot be stored in a record; must be borrowed for a call |
| `&[T]` | Readable call-scoped buffer | Elements must support recursively checked copied transport |
| `&mut [T]` | Fresh output-only call-scoped storage | Writers supply valid elements. The caller checks the count and converts only differing layouts. Old values are never input. |
| `[T; N]` | Inline fixed-length collection | Copied fields when `T` is recursively copied. Live copied slots and buffers also require positive lengths throughout the reachable value. |
| `ComOption<T>` | An ordinary enum from `neocogi.lang` | The value uses the Core-owned Rust `ComOption<T>` and the tagged C representation. An optional interface borrow uses a signed tag and a borrowed pair in the present case. A shared-owner result uses the tagged enum transfer contract. |
| `ComResult<T, E>` | An ordinary enum from `neocogi.lang` | The value uses the Core-owned Rust `ComResult<T, E>` and the tagged C representation. |

`N` is a nonnegative integer literal fitting u32. This does not introduce user
const parameters or arbitrary const expressions. A generic
`fn consume(&self, values: &T)` closed with `T = [u32]` has the same input
buffer contract as an explicitly written `&[u32]`.

Ownership does not change with context: `values: &[u32]` is rejected as a record
field; `values: Vec<u32>` owns the collection. Arrays do not make an owning
element transferable as a copied result. For example, `[String; 2]` may
be stored in a named value borrowed during a call, but cannot be returned through
a copied output slot whose temporary text storage dies when the call returns.

`ComWeak<I>` can be nested in `ComOption`, vectors, arrays and generic values.
Borrow a named record to pass such an aggregate during a call. A required
`&ComWeak<I>` input also borrows an existing weak credit directly. The thunk
checks its shared control pointer and declared signed interface. By-value weak
method inputs, copied weak aggregates and implicit weak persistence are
unsupported. An expired weak token remains valid in a borrow, field or result.
Its promotion returns `None`.

## Standard enums are library source

Core derives the Rust types and the two ordinary NCIDL enums from the [same enum definitions](../../crates/core/schemas/neocogi/lang.rs).

```ncidl
enum ComOption<T> { None, Some(T) }
enum ComResult<T, E> { Ok(T), Err(E) }
```

The prelude supplies both names. Explicit imports and qualified paths such as
`neocogi::lang::ComResult<u32, Status>` select the same declarations. Local
declarations, explicit imports, and template parameters take precedence over
unqualified prelude names. The compiler owns the module path `neocogi.lang`.

The library's source revision participates in fingerprints. Closed instances are
created by the ordinary specialization worklist, with the same depth/instance
bounds as application templates. Independent consumers agree on identity and
signature. Core defines the shared Rust types once, and the SDK re-exports them. Cargo and module tooling
recognize bundled source dependencies; no `neocogi-lang-contracts` package or
`DEP_*` graph is required.

Each closed instance has a declaration GUID, an ABI signature, and the
reflected enum variants. Any generated alias designates the actual Core type
with the resolved payload types. Local method metadata uses the resolved declaration
even when multiple IDL names share a Rust type. The Rust binding proof records
the selected constructor and its payload bindings.

```mermaid
flowchart TD
    A[ComOption with concrete argument] --> B[Normal lexical lookup]
    B --> C[Bundled generic enum declaration]
    C --> D[Ordinary specialization]
    D --> E[One finite resolved value graph]
    E --> F[Layout and ownership checks]
    E --> G[Copied eligibility and decoder availability]
    E --> H[Named enum inspection metadata]
    F --> I[Checked recursive wire codec]
    G --> I
    H --> J[Local Rust metadata consumers]
```

## Copied and owned optional values

```rust
interface IExample {
    fn exchange(&mut self, value: ComOption<u32>) -> ComOption<u32>;
    fn inspect_text(&self, value: &ComOption<String>);
    fn inspect_object(&self, value: &ComOption<ComArc<IUnknown>>);
}
```

The first method copies a self-contained tagged value in both directions. The
other methods borrow the complete enum through `NcValueRef` for the synchronous
call. `to_owned()` validates the selected payload and acquires its independent
storage/reference before the producer's guard expires.

A stored option holds an owned value such as `ComOption<ComArc<I>>`. In
`&ComOption<ComArc<I>>`, the outer borrow provides the complete tagged enum for the
call. `None` is the enum's absence tag. A malformed tag is rejected before
reading a payload, and `Some` requires a valid present capability.

At a method root, `ComOption<&I>`, `ComResult<&I, E>`, and authored enums can
select a shared or mutable interface borrow in a variant with one positional
field. Pass the complete enum as an input, ordinary result, or scoped result. An ordinary result borrows the receiver
after the call. An ordinary mutable result requires `&mut self`. A `#[scoped]`
result is delivered to a synchronous callback, so the implementation can keep a
local owner or guard alive while the callback uses the borrow. In all three
positions, the tag is the variant ordinal. For `ComOption<&I>` it selects
`None` (zero) or `Some` (one).

<!-- checked-example: optional-interface-results -->
```ncidl
interface IItem {}
interface ICatalog {
    fn item(&self) -> ComOption<&IItem>;
    fn item_mut(&mut self) -> ComOption<&mut IItem>;
    #[scoped]
    fn visit_item(&self) -> ComOption<&IItem>;
}
```

The same slot rules apply after substituting `&I` for `T` in a parameter
`ComOption<T>` or a result declared as `-> ComOption<T>`. Passing the whole `ComOption<&I>` as a
generic value argument uses the ordinary enum rules, which require an owned
payload even in phantom arguments. See the [interface borrow contract](IDL_MODULES.md#interface-borrows-and-method-results).

A returned shared owner may occupy the only tuple field of an enum case.
For example, `ComResult<ComArc<IItem>, Status>` transfers one owner for
`ComResult::Ok(owner)` and writes the raw application status for `ComResult::Err(status)`.
Authored enums follow the same rule. The native out record has a signed
tag and a union with one record per case. Every normal ordinary return
initializes the tag and active fields, including an early error.

Generated aliases and authored enum specializations retain deterministic
specialization names. In ordinary value slots, the C record is
`ComValue::AbiRepr`, with an integer tag and a payload union. A copied
specialization of an authored template uses the declared representation
(default `u32`). A repeatable noncopied specialization and the supplied
`ComOption` and `ComResult` keep their `i64` tags. The decoder
checks the tag before reading the active payload. The same rule applies to
elements in fixed arrays and call buffers.

For `fn read(&self) -> ComResult<u32, Status>`, Rust receives
`ComResult<u32, NcStatus>` directly. Both variants arrive in the tagged
output. A delivered `ComResult::Err(NC_OK)` remains an error. The ordinary
slot returns void. A provider rejection writes an error into that same
`ValueResult<u32, NcStatus>` record. A local caller failure produces Err
without reading an uninitialized result.
A nested result or a result with another error type remains ordinary data.
A plain method has no generated error wrapper.

Core supplies conversions to and from the standard Rust enums. In a Rust
function returning `Result`, use `let value = service.read().into_result()?`.
A provider can use `ComResult::from_fn` to run a closure that uses Rust's
`?` operator. Ignoring a `ComResult` triggers Rust's unused-result warning.

The [compiled example](../../crates/idl/examples/generic_values.ncidl) covers
copied optional results, optional text, optional live capabilities, and
application results in copied slots and readable buffers.

## Parameter positions and contract signatures

Parameter names are local source names. The compiler fingerprints a reference
by its zero-based position in the template declaration, including references
inside nested generic arguments, arrays, collections, COM handles, enum payloads,
interface bases, and method types. The source model retains the authored names
and locations for diagnostics and substitution; fingerprinting does not rename
AST nodes or invent identifiers in the IDL language.

These alternative source revisions of the same declaration have identical
fingerprints. They are compiled separately, not placed together in one module:

```rust
// Before
struct Pair<T, U> { first: T, second: U }
```

```rust
// After: same module, declaration name and dependency revisions
struct Pair<Left, Right> { first: Left, second: Right }
```

Both descriptions encode `first` as parameter 0 and `second` as parameter 1.
Changing the latter declaration to `first: Right, second: Left` encodes the
opposite positions and changes the signature. This remains true for
`Pair<bool, bool>`: identical concrete field layouts do not erase a change to
the template contract. Unused parameters still contribute their count. Each
template has its own scope, and `library::T` remains a qualified free type even
when a template also declares an unqualified parameter named `T`.

| Change | Nominal identity / revision behavior |
| --- | --- |
| Rename a parameter and all its bound uses | Same IDs, module fingerprints, and closed signatures |
| Change which parameter a field, base, or method type refers to | Same closed nominal ID for unchanged template/argument IDs, different revision signature |
| Change a field/variant name, member order, or array length | Remains contract data; parameter normalization does not erase it |
| Change an unrelated declaration in the defining module | Still changes the module revision and dependent signatures |
| Change Rust output paths or parameter source locations | Does not enter the canonical contract identity |

The table distinguishes nominal identity from exact compatibility. Contract
changes automatically produce different signatures under the
[contract-change rule](IDL_MODULES.md#contract-changes). Parameter-binder renames
preserve signatures because their binding positions and uses are unchanged.
Semantic distinctions that the IDL does not express require distinct named types.

Templates and concrete declarations share the
[canonical binary declaration encoder](IDL_MODULES.md#canonical-signatures);
there is no separate template string
serializer or Debug-based policy encoding. Regenerate and rebuild consumers when
adopting this encoding. Nominal type IDs remain independent of the encoding
revision. Parameter-only renames preserve the resulting signatures. Direct generic
bases follow the same binding rule as type expressions. Base references frame
their bound/free alternatives; bound parameters have a type-expression tag
distinct from output buffers.
Invalid closed substitutions
remain source-level validation errors rather than internal fingerprint failures.

Both integer-enum paths encode whether a value was explicitly assigned, as well
as its resolved integer. An implicit-to-explicit edit therefore changes the
fingerprint even when every resolved integer remains unchanged. No manual
declaration version or historical release comparison is required. Payload enums reject all explicit assignments before specialization.
Authored persistent-format, dense-domain and naming policies use the same explicit tags
for templates and concrete declarations. Matching physical layouts never erase
these contract distinctions.

[Parameter-position tests](../../crates/idl/tests/generic_parameter_positions.rs)
compare independently resolved modules and signatures, exercise nested and
recursive values and interface positions, and verify that free names and source
binders are preserved. The [generated COM regression](../../crates/idl/tests/generics.rs)
compiles a producer with the original names and a consumer with renamed binders.
It negotiates an interface, round-trips a copied boolean record, and sends a
recursive enum event to the independently generated consumer sink. A third
binding changes parameter positions while keeping concrete fields identical;
COM negotiation must reject its revision with `NC_E_ABI_VERSION`.

## Recursion and deserialization

`ComOption<Node>` stores its selected payload inline. Therefore this is invalid:

```rust
struct Node { child: ComOption<Node> }
```

`Vec<Node>` provides explicit indirection, including inside `ComOption<Vec<Node>>`.
The compiler must not invent a box or another hidden indirection to repair an
infinite inline layout.

Persistence is automatic for every value whose reachable fields support both
`ComSerialize` and `ComDeserialize`. The same finite graph handles nested records,
arrays, vectors and recursive generic specializations. There is no decoder opt-in,
`if_supported` mode or separate “not requested” state. The old `#[deserialize]`
IDL attributes are rejected rather than retained as compatibility aliases.

- Records use named fields, all required by default.
- Payload enums use declaration-order tags and the active typed payload; unit,
  newtype, tuple and named cases share that variant protocol.
- Fieldless integer enums and bit sets use their declared integer width and
  preserve unknown raw values. They are numeric constants, not payload sums.
  Operation-specific validity checks still apply after reconstruction.
- `Guid` persists an exact 16-element sequence of canonical UUID bytes, never
  native struct memory. `Status` persists its raw signed 32-bit code, including
  extension codes. These representations are symmetric and available without allocation.

Thus `ComOption<u32>` gains both persistence traits automatically, while
`ComOption<ComArc<I>>` remains transportable but has neither persistence trait.
Recreating an implementation object requires an application reconstruction
contract. Rust rejects an attempted persistence call on such a specialization;
no field is skipped, fabricated or encoded as a process address.

Records may explicitly select `#[persistence(default)]` to retain Rust `Default`
values for fields the selected format reports absent. JSON can omit an earlier
named field and supply a later one. NCB reads fields in declaration order and
can omit only a trailing suffix. A present field with invalid data is an error.
The [format contract](SERIALIZATION_FORMATS.md) describes both encodings.
`#[persistence(sequence)]` is rejected. The default
policy requires supported fields or IDL reports `EIDL064` at the field/closed use.
It applies only to records and enters the common contract fingerprint. Changing
an authored persistence policy changes the exact signature automatically.

These implementations are ordinary static Rust traits, not COM object classes,
vtables or factories. Automatic codec generation does not alter value ownership.
Object restoration, arbitrary const generics, borrowed stored fields, and ownership
transfer for returned vectors/text remain outside the supported value contract.

## Inspection and verification

Generated local metadata describes optional values through ordinary named enum
definitions. The compiler checks complete definitions, tags and inline cycles
using the same resolved graph as other values. The
[inspection contract](RECURSIVE_VALUE_CONTRACT.md#com-inspection-graph) distinguishes
these local descriptions from plugin inspection and application-defined transport.

Permanent regressions are in [intrinsic tests](../../crates/idl/tests/intrinsics.rs),
[enum decoder tests](../../crates/idl/tests/enum_decoders.rs), and
[standard library tests](../../crates/idl/tests/standard_library.rs). They compile
generated Rust, call actual COM thunks, check malformed booleans/tags, exercise
both copied and borrowed ownership, build through Cargo with an explicit standard
import, and inspect the generated enum graph. The
[recursive value contract](RECURSIVE_VALUE_CONTRACT.md) defines wire memory
obligations, resource budgets, and the intrinsic array identity encoding.

## Reading generated specialization names

A generated `NameInstance<hex>` Rust identifier represents one **closed IDL type**,
including its template and type arguments. The suffix is the closed type's
nominal UUID in hexadecimal, derived from the template and argument identities.
It is not a reversible encoding of source text: demangling the hex yields UUID
bytes, not the argument list. Generated documentation therefore names the full
closed IDL type beside the Rust declaration. Use that comment or the generated
typed IDL metadata to interpret the name. This differs from Cargo `links` names,
whose hex suffix directly encodes the exact dotted module name and is reversible.
Both presentation rules preserve the native ABI v4 contract.

A canonical name denotes one semantic contract in a resolved graph. Authored
declarations cannot impersonate a closed specialization's canonical name, even
when their consumer-local Rust names differ. Repeated closed projections are
permitted only for the same bound template and ordered argument meanings with
the same nominal ID. Explicit IDs remain supported; matching a scalar or
constructor's UUID does not make an authored type equivalent to that argument.
The compiler checks these finite origins before specialization-cache reuse and
again before capability analysis, reporting both conflicting source locations.
Valid recursive and repeated projections retain their existing names and ABI
bytes. The origin proof stops at nominal references rather than unfolding fields.

`ComOption<()>` and other unit-containing closed values use the ordinary checked
unit byte codec. They can occupy copied method positions when every other field
is copied. This data identity is distinct from a plain method's void unit return;
see the [recursive value rules](RECURSIVE_VALUE_CONTRACT.md).

## Free types across Cargo dependencies

A template's nongeneric references keep their lexical owner. If a bridge template
uses `leaf::Fixed`, closing that template in a consumer keeps the original leaf
Rust type even when the consumer depends only on bridge. Cargo generation selects
a typed re-export route through the direct implementation, including for qualified free
names without `use`, and does not duplicate the leaf declaration. The
[Cargo dependency contract](IDL_MODULES.md#separately-distributed-source-dependencies) describes implementation
selection and the generated dependency namespace. Public owner metadata and
canonical signatures are independent of these consumer access routes.

Value persistence traverses the [COM format interfaces](SERIALIZATION_FORMATS.md).
Named records supply field names and payload enums supply case names and ordinals.
NCB remains positional; named formats may select fields independently of encoded
order. The explicit default policy retains genuinely absent fields. The value
traits use format-neutral borrowed facades, while live COM wire validation and
object reconstruction retain their separate contracts.
