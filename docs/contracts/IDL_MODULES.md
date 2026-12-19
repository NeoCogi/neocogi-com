# NeoCogi IDL modules

Contracts are build-time definitions. Authoritative `.ncidl` sources live under
each subsystem's `schemas/` tree. Consumers generate Rust layouts, typed wrappers
and fixed signatures in their own crates, or import bindings exposed by an
existing ordinary library when exchanging its concrete Rust helper types.
Logical modules require no dedicated Cargo package. No contract shared library,
native description archive, getter, runtime graph or contract registration step
is produced.

`interface` is the only callable contract declaration. It describes public
methods, threading, required projections and source metadata. Rust owns
concrete storage (`#[com_object]`) and plugin acquisition (`#[plugin]`). Ordinary
typed interface methods handle parameterized construction.

Methods begin with ordinary `&self` or `&mut self` receivers. Explicit receiver
lifetimes (including `'static` and `'_`), typed-self syntax and method lifetime
parameters are rejected during parsing, even in unused generic declarations.
Methods and fields accept documentation attributes at their own declaration.
Receivers, parameters and integer expressions accept no attributes, including
documentation or Rust `cfg`; unsupported annotations are rejected before lowering.
Type paths are module-relative without a leading `::`, including built-in types. Plain integer spelling and equivalent collection/type punctuation
normalize without adding Rust attribute semantics.

A suffix such as `interface Button: IWidget + IActions` gives one physical vtable
prefix (the first entry) and required sibling projections (later entries). All
are queryable on the same object; requirements are transitive and acyclic.
Handles carry an object address and a selected static interface table. Interfaces
add no fields to each object allocation; inherited projections are deduplicated at
compile time. The [object/table storage guide](COM_INTERFACE_STORAGE.md) explains
this settled representation and the earlier reverted experiments. Interfaces
default to local threading. `builtins::Send` permits transfer and `builtins::Sync`
permits cross-thread shared access. Write them in the interface bound list, for
example `interface Button: IWidget + builtins::Send + builtins::Sync`. The first
actual interface remains the vtable prefix. The built-in bounds can appear
anywhere in the list and leave the relative order of the real bases intact.

The compiler supplies the exact logical module `builtins`. Use qualified names
directly in interface bounds. `extern` and `use` are unavailable for this module.
It reserves no bare names and contributes no dependency or COM interface. An
authored module named `builtins` must be renamed. Nested logical modules such
as `builtins.other` remain ordinary modules.

An omitted permission is withheld. Write `!builtins::Send` or `!builtins::Sync`
to say so explicitly. A bound can appear once, and a derived interface must
explicitly include all permissions required by its bases. Use the bare qualified
path after `!`. The generated Rust interface marker has the corresponding auto
traits. Generated implementation traits require the positive guarantees from
concrete implementations, which can also implement more auto traits.
To migrate the former threading attribute, use no permission bounds for
`local`, `builtins::Send` for `send`, `builtins::Sync` for `sync`, and both
for `shared`.
Ownership and borrowing are separate from those permissions. An implementation can
expose a Local facet alongside a Shared facet. A Local interface allows
non-Send/non-Sync state when the implementation's other contracts allow it.

See [component design](../architecture/COM_DESIGN.md) for ownership and historical rationale,
and the [plain-Cargo sample](../../examples/com-plugin/README.md) for dynamic and
monolithic builds.

## NCIDL attributes

| Attribute | Where | Effect |
| --- | --- | --- |
| `/// text` or `#[doc = "text"]` | Declarations, methods, named fields, enum variants and bit flags | Keeps documentation with its item in generated bindings. Does not change identity. |
| `#[id("9be73186-f123-47bc-8140-4a57825eeb21")]` | Struct, enum, bitenum or interface declaration | Overrides the name-derived GUID. The exact ABI signature is still checked. |
| `#[persistence(default)]` | Struct | Keeps the Rust `Default` value for absent fields. JSON can omit any named field. NCB can omit only a trailing suffix. Present fields must be valid. |
| `#[dense]` | Fieldless enum with unsigned representation | Requires consecutive discriminants starting at zero and generates `COUNT` and `ALL`. |
| `#[names(snake_case)]` | Dense enum | Also generates `NAMES` and `canonical_name()`. Labels need not be unique. |
| `#[scoped]` | Method with a direct or tagged interface borrow | Delivers through a synchronous callback so an implementation can keep a temporary guard alive during use. Supports a declared status result. |

The parser still accepts `#[version(N)]` and `#[id(N, "UUID")]` on
declarations. Both emit `WIDL001` and ignore the number. Keep just the UUID
for an explicit ID. Thread guarantees use `builtins::Send` and
`builtins::Sync` bounds. `#[threading]` is rejected. Rust implementation
macros such as `#[com_object]` and `#[plugin]` belong in Rust files.
See [method results](#interface-borrows-and-method-results) for an example
with a callback and [the source grammar](#source-language) for enum examples.

## Generated source provenance

Cargo writes a `.rs.map` JSON sidecar beside each generated Rust file and inserts
readable IDL-origin documentation on declarations and authored members. The map
covers final formatted ranges, including closed generic and message helpers, while
ABI identity remains independent of paths and locations. Bindings and maps use a
bounded UUID-based name. A packaged contract crate includes `ncidl.include.rs` in
its `OUT_DIR`. A shared-source consumer uses its returned per-module include path.
Build scripts obtain the exact map path from `BuildOutput::source_map`. The
repository exposes include paths in Cargo’s build-script JSON. The
[source mapping guide](../guides/IDL_SOURCE_MAPS.md) defines the format and lookup rules.

Authored text is tokenized once before Syn admission. The existing iterative
`proc_macro2` fallback lexer owns comments/literals and token cleanup; actual token
groups are limited to 128 levels before Syn builds its buffer. The frontend then
parses the supported IDL grammar directly, never an unrestricted Rust type,
expression, method body or attribute expression merely to reject it afterward.
The dependency floor is the audited `proc-macro2` 1.0.107 implementation.

Normalized inline types have a maximum height of 96: a leaf has height one, a
constructor adds one, and generic siblings contribute their maximum, not their
sum. Nominal declaration edges are not unfolded. Slices and fixed arrays use bracket syntax. Named generic enums use ordinary type arguments.
Excessive nesting returns an owned `EIDL068` diagnostic at its actual source part
and location. These are compiler complexity limits, independent of runtime COM
value budgets and specialization work/materialization limits. They preserve the
existing 65-level output-type regression and do not impose a nominal graph cap.

`Module` is the parser's output and the input to `resolve_modules`.
`ResolvedModule` owns bound declarations, retained templates and their identity
rows. Its `declarations()`, `templates()` and `declaration_identities()` methods
return immutable slices. The resolved value graph is also available by shared
borrow. To resolve a new batch, reuse the original parsed inputs or reparse the
original source parts with the same file or directory module root. A retained
source part supplies its exact path and text, including for a directory module
with just one source file. Binding indexes belong to one compilation.

Use `Method::is_scoped()` to read the authored delivery annotation.
`Method::return_passing()` and `Parameter::passing()` return the normalized
slot rules for validated closed methods. Parsed declarations and retained open
templates return `None` from those passing queries. For example, a resolved
`ComOption<&IItem>` resolves to its closed enum declaration in `Method::output`.
Its cases retain their fields and `ReturnPassing::TaggedBorrow` describes how the
method delivers the complete value. For a closed method, `Method::is_fallible()` identifies
an explicit status result and `Method::output` gives its success payload.

Generated copied-value layout proofs use shallow sequential constant statements.
Each predicate retains left-to-right short-circuit evaluation, including field,
size/alignment and offset checks; field breadth does not become a linear binary
expression tree. Nominal generator traversals and total input/output allocation
are separate costs, so this is not an arbitrary-graph or process-memory bound.

Text parsing/generation runs in ordinary native compiler/build-script processes.
Rust procedural macro entry points consume rustc-supplied Rust syntax separately;
calling the text APIs in a warmed procedural-macro process is not a supported
context. Worker creation does not reset proc-macro2's process-wide backend state,
and the compiler does not force that state globally.

IDL source parsing and complete Rust generation use one explicit eight-MiB
syntax-worker stack policy on every host. Deep valid
output-buffer types therefore do not depend on a build-script main thread's
platform default, including MSVC's one-MiB executable stack. Single-file and
multipart parsers return owned module models and diagnostics with stable source
coordinates. Generation owns lowering, formatting, mapping and syntax destruction
inside one worker per module or bootstrap call. Rust module paths retain validated
identifier spellings and create token syntax only where needed. Original parser
spans exist only during syntax admission; syntax trees and process-local spans
never cross workers. Failure to start an IDL parser worker returns
`ParseError::Worker`. Rust binding, bootstrap, and scoped adapter generation
report their phase in `GenerateError`. Both error types expose the original
`std::io::Error` through `Error::source()`. Both Cargo builders wrap a generator
failure in `BuildError::Generation` with the logical module name and the
original generator error. These failures precede artifact publication.
The public `resolve_modules`
operation first admits the ordinary bundled `neocogi.lang` source. Its
`ModuleGraphError::BundledSource { module, source }` identifies the compiler-owned
module and retains parser or worker failures, including their operating-system
cause. The subsequent semantic algorithm starts
no syntax worker and retains `ResolutionError` diagnostics through
`ModuleGraphError::Resolution`. Cargo preserves this typed graph failure in
`BuildError::Resolve` before generation, artifact writes or success metadata.
Empty input still fails before bundled admission; the reserved-library-name
check follows bundled parsing. Internal worker panics retain their payloads.

Inline-layout/projection cycle validation and module dependency fingerprinting
walk named graph edges with explicit heap-backed frames. Long chains of shallow
authored declarations therefore do not consume one native call frame per edge.
The frames also retain cycle ancestry: inline/projection cycles keep source-located
`EIDL063` errors, and module cycles keep their deterministic dependency path.
Dependency completion retains canonical module-name order and identical digest
bytes. The traversal uses native call depth independent of dependency-chain
length. Syntax nesting and generated-specialization budgets remain separate
policies.

### Nominal traversal and bounded expression ownership

Traversal of the already admitted/materialized nominal graph must use native
call depth independent of its named-edge path length. This includes semantic
diagnostics and metadata discovery, not just successful layout/fingerprint
resolution. A visited set prevents repeated work or cycles; it does not bound
native call depth along a finite chain. Traversal scratch borrows declarations
and expressions rather than recursively copying their definitions.

This rule is distinct from three existing ownership/admission domains:

- Inline expressions stop at named identities and have admitted height 96.
  Sealed `Module`/`ResolvedModules` ownership cannot install unchecked replacements;
  detached public models and their ordinary Rust traits have no such guarantee.
- New generic materialization retains combined descent, instance, work, storage
  and prospective-height admission before reads/copies. It is not an arbitrary
  walk through an already materialized graph.
- Syntax parsing, token/AST construction, printing, mapping and destruction keep
  their existing syntax-worker owner. A larger worker is not a nominal graph cap.

The operation contracts are deliberately separate:

| Consumer | Ordering, identity and scope obligation |
| --- | --- |
| Layout/projection and module fingerprints | Explicit ancestry/completion frames; source-located cycles and canonical digest order |
| Persistence failure explanation | Per-request visited canonical value names; first unsupported leaf in field/variant DFS order; prune supported subgraphs |
| Interface ancestry | Derived-first, authored base order; compare full signature before IID dedup |
| Inherited methods | Base-first DFS completion order; mark IID on entry; keep each supplying type scope |
| Reachable metadata | Interface visits use concrete supplying module-qualified declaration names; data uses canonical names after requesting-module local projection; resolve children lazily in authored order; emit canonical-name-sorted definitions |

The executable diamond regression independently generates both peers, checks
preorder identities versus postorder methods and sorted reachable definitions,
and makes real inherited/value COM calls. Existing graph regressions freeze
fingerprint bytes and finite/cyclic resolver behavior. Persistence explanations now use borrowed field-iterator frames and a per-query
visited-name set; unary public capability predicates use loops even for detached
inputs. The first unsupported leaf and requested field labels remain unchanged.
Interface ancestry and inherited-method collection likewise retain borrowed heap
frames with their distinct preorder/completion and IID rules. A watchdog-isolated
2,049-interface regression exercises both production collectors on a 1 MiB test
thread; token creation, inspection and destruction stay on that thread with
shallow inline syntax. Reachable-value discovery uses a borrowed request frontier
and canonical output map; scheduling can scale with sibling width and does not
claim O(depth) scratch. Names resolve only when visited. The completed graph
looks up bound rows in its sorted module and declaration tables. A local
projection must match the full canonical name in the requesting module.
Discovery gives the actual bound declarations to syntax emission, which reads
their shapes directly.

### Traversal inventory and remaining boundaries

Every new consumer of an admitted nominal edge must preserve this contract on
success, rejection and cleanup of its own traversal state. Either use concrete
heap work or identify an existing bound checked before descent; a cycle set or
later codec limit is not such a bound. The current owner/check inventory is:

| Operation / edge | Responsible owner or stopping rule | Qualification / limit |
| --- | --- | --- |
| Persistence explanation follows named fields | Borrowed field iterators and per-call canonical-name membership; wrappers peel locally | Real 64-record ×95-wrapper EIDL064 regression, cycle-plus-later-sibling/root-specific reasons, imported specialization labels |
| Interface ancestry follows bases | Borrowed lazy base iterators; full32-before-IID-dedup | Production 2,049-interface small-stack collector, independent diamond metadata/COM baseline |
| Method descriptions follow bases | Borrowed completion frames; IID-on-entry | Same depth and diamond baseline, imported/generic supplying-scope consumer |
| Reachable interface/data definitions | Concrete borrowed request frontier; concrete supplying-name interface visits, canonical data visits after local projection | Deep and mixed discovery, recursive siblings, enum and phantom arguments, preferred/supplying projection and public-generation consumers |
| Layout/projection and module fingerprints | Existing explicit ancestry/postorder frames | Finite/late-cycle small-stack and frozen fingerprint regressions |
| Public capability predicates and inline array references | Unary loops; cached facts/names stop at nominal leaves | Constructor rules and detached 32K borrowed-query regression; detached fixture teardown is explicitly separate |
| Bound field conversion, field/copy validation, canonical encoding, internal type display | Admitted inline height96, no unfolding of named declaration bodies | Existing resolution/identity/maximum-height tests; verify that stopping rule when adding a constructor |
| Binding and retained semantic origins | Bound declaration keys / nominal identities stop ownership; retained inline arguments admitted | Canonical-origin/parameter-position and actual supplying-projection tests |
| New specialization materialization | Combined descent256, new-materialization64, instances4096, monotone work/storage and prospective inline96 admission before copies; exact active reuse checked first | Existing growth/cache/pre-copy/composed-height/partial-failure tests; these limits are distinct from arbitrary nominal graph length |
| Source syntax before admission | Token groups128 and parser descent192 before recursive structural assembly; normalized inline height96 | Existing malformed/max-height admission and source-part diagnostics |
| Generated syntax, token/AST clone/format/map/drop | Existing syntax worker, bounded inline construction; flat field breadth does not manufacture deep proof ASTs | Maximum-inline, broad-field real-call and worker-start/publication-failure tests; no arbitrary total output/heap promise |
| Admitted Module/ResolvedModules clone/Debug/drop | Owned inline trees are admitted; names/keys do not recursively own other declarations | Maximum-expression success/error ownership tests, with streamed formatting and no retained duplicate model |
| Public detached model spelling and ordinary Rust traits; direct Rust macro inputs | Caller-owned inputs do not inherit sealed IDL admission | Outside the nominal-graph guarantee; no arbitrary-depth Clone/Debug/Drop or host Rust compiler stack promise |
| Core COM value conversion | Shared ValueBudget charged before descent; exact/max-cost preflight proofs retain active validation and typed partial owners | Existing value/buffer/recursive consumer tests; defaults depth64, 8MiB, 1M values; permissive custom budgets remain caller policy |
| NCB protocol | Fixed128 open values checked on entry, in addition to configured limits | Existing fixed-buffer and format tests; no compiler graph state or allocation added |
| JSON | Logical entry bounded before another frame; parser syntax budget before child parse; writer completed syntax checked before byte emission | Existing numeric/path/format tests; writer tagged framing may temporarily exceed syntax128 but is bounded by logical depth and fixed framing overhead |
| Host persistence | Save discovers concrete classes while traversing live objects. Restore admits the recorded type table before constructors. See the [graph persistence contract](../../crates/host/PERSISTENCE.md). | Safe Rust and native C graph tests cover the scoped call contracts and resource limits. |
| Host dependency planner and runtime query | Iterative dependency ordering; flat distinct contract sets and compact tables | Existing planner/query tests; no runtime schema retention or shared compiler graph |
| Generated application values, implementation callbacks, trusted tool source-tree copying | Ordinary application ownership/caller policy and trusted fixture traversal | No universal arbitrary-depth destructor/callback/filesystem guarantee is implied |

The inventory is a maintained ownership/validation map, not a proof from a text
search that every possible Rust call graph is bounded. Runtime logical budgets,
format framing, compiler expression height, nominal graph length and rustc trait
proof recursion are separate. This traversal preserves canonical fingerprints,
NCB framing, callback ordering and caller limits. Windows CI runs the native
small-caller selections explicitly.

## Closed generic values and interfaces

Structs, enums, and interfaces can declare type parameters. Each use must supply all arguments:

<!-- checked-example: generic-stream -->
```ncidl
struct Snapshot<T> { value: T }
interface IValue<T> {
    fn get(&self) -> Snapshot<T>;
}
interface Counter: IValue<u32> {}
interface Counters {
    fn create(&self) -> ComBox<Counter>;
}
```

A template is a source-level contract, not an open COM vtable. The compiler
substitutes each closed use into an ordinary concrete declaration, then applies
the same field ownership, finite-layout, copied-position, inheritance, threading,
and value-transport checks used for declarations without parameters. Thus
a generic method taking `&T` cannot instantiate T as a scalar; `IValue<u32>`
with scalar-valued `get`/`set` methods is valid. Methods do not declare their
own type parameters. Concrete classes and plugin acquisition live in Rust,
while construction interfaces follow the ordinary interface rules. Type argument bounds
are checked at instantiation; Rust trait bounds, lifetimes, const arguments,
and specialization rules are outside this grammar.

A closed declaration's identity derives from its template identity and ordered argument
identities. Its signature includes the template's exact module revision and
argument ABI signatures. The consuming module and backend Rust import paths are
excluded, so separately built consumers can negotiate the same specialization.
Generated concrete Rust names contain a deterministic identity suffix. They are
compiler names; metadata retains the original template and arguments. Recursive
instantiation is bounded by one generated-work allowance for the complete module
batch, in addition to materialization-depth and instance limits.

Template parameter names are local binders. Fingerprints encode their zero-based
positions, so `Pair<T> { value: T }` and `Pair<Item> { value: Item }` have the same
signature when authored under the same qualified name. This applies through
nested arguments, recursive values, enum payloads, direct interface bases,
and method inputs/results. Parameter count and order remain significant: exchanging which
parameter a field uses changes the template signature, even if a particular use
supplies the same concrete type for both arguments. Qualified free types, field
names, variant names, and method parameter names are not generic binders and
retain their existing contract meaning. Authored binder names and source spans
remain available for diagnostics; hashing does not rewrite the source model.

Semantic binding runs once for every authored declaration, including unused
templates. Bare parameters bind to their zero-based positions; other names bind
to exact declarations or language intrinsics. A fully qualified reference to the
current module needs no `extern`; an explicit self-`extern` remains invalid.
Missing names, missing external dependencies and invalid stored borrows retain
the same source-aware diagnostics whether the graph contains generics or not.
Specialization, capability analysis, encoding and Rust generation consume those
bindings instead of interpreting source spelling again.

A closed generic use carries both its canonical template/argument identity and
its concrete supplying Rust projection. Inherited interface methods and their
value metadata follow that supplying declaration, including nested values. A projection
already materialized in the requesting module may be used locally; an unrelated
module with the same canonical specialization never supplies metadata or creates
a new dependency. Rust paths and compiler-local declaration keys do not enter ABI
signatures.

Callable interfaces, including unused templates with explicit IDs, reject the
nil UUID with `EIDL074` and the reserved `IUnknown`, `INcBytes`, and `INcString`
IIDs with `EIDL075`. A value declaration may explicitly use nil or an intrinsic IID.

Explicit bases name generated interfaces or closed specializations of them.
`IUnknown`, `INcBytes`, and `INcString` are valid in their supported method input
and result positions. Using an intrinsic as an explicit base reports `EIDL050`
at its source occurrence, including when a type argument supplies the base.
Object construction supplies `IUnknown` implicitly for every owned COM object.

### Interface borrows and method results

```rust,ignore
interface Catalog {
    fn find(&self, id: u64) -> ComOption<ComArc<IItem>>;
    fn item(&self) -> ComOption<&IItem>;
    fn item_mut(&mut self) -> ComOption<&mut IItem>;
    fn use_item(&self, item: ComOption<&mut IItem>);
    #[scoped]
    fn tooltip(&self) -> ComOption<&INcString>;
}
```

Shared `&I` and exclusive `&mut I` lower to `ComRef` and `ComMut` in
generated Rust. A borrowed enum case contains one positional interface
borrow. The signed tag selects the case's complete payload. An ordinary
borrowed return carries the borrow of its receiver after native return. A
mutable receiver that returns a shared borrow still stays mutably borrowed.
Any ordinary result with a mutable case requires a mutable receiver.

A `#[scoped]` method delivers its result through a synchronous callback.
The implementation invokes a lifetime-generic `FnOnce` with the declared
result while the borrow source and any guard are live. For a plain return,
the declaring marker's `with_...` helper passes the whole value to the user
callback and returns its output `R`. For `ComResult<T, Status>`, the helper
passes only the `Ok` payload and returns `ComResult<R, NcStatus>`. Either
kind of error skips the user callback. The callback's output cannot contain
the borrow it receives. First-base prefix witnesses preserve the original
physical view.

An open interface template checks the result shape even when unused. A
bound parameter can supply the complete result or a sole tuple field after
substitution. The closed method checks the selected interfaces and access.
For example, `ISource<T>` with `fn get(&self) -> T;` accepts
`ISource<ComResult<ComOption<&IItem>, Status>>` with the same result rules
as a direct declaration. This also works with `#[scoped]`. Inspection
retains the complete argument and its declaration identity. Its Rust alias
binds the borrow lifetime and has no inline storage schema. Each actual use
is checked independently. A field or phantom value argument still cannot
store that borrowed result.
Receiver-bound and scoped borrowed results can accompany boxed inputs. The
receiver borrow bounds use of an ordinary result. The actual borrow source keeps the
target live and supplies the signed access and threading permissions for that
lifetime. It can be a field of the receiver or other storage that lives long
enough. A scoped callback can borrow from an implementation-local box during synchronous
delivery. A borrowed result requires a method without writable output buffers.

A required `ComArc<I>` result transfers one strong owner. An ordinary enum
result can transfer one shared owner from a case with a single `ComArc<I>`
tuple field. It writes the enum tag and the active payload. Copied, unit
and borrowed cases carry only their declared data or borrow. A direct boxed
result transfers the sole owner. A borrowed case transfers no ownership.

Generated Rust callers and implementations expose the declared result.
`fn value(&self) -> u32` returns `u32`, and `fn reset(&mut self)` returns
`()`. Only the bundled `ComResult<T, Status>` at the method root declares
recoverable failure. Rust uses `ComResult<T, NcStatus>` with no implicit
wrapper. This includes `ComResult<(), Status>` for fallible commands.
The compiler recognizes the resolved declaration after substitution.
Local enums, other error types and nested results keep their data semantics.
`Result` and `Option` have no built-in meaning.

An ordinary slot returns void and writes the complete declared result into
one caller-owned destination. Omitted and plain unit results need no slot.
The bundled status result includes application, preparation, admission and
completion errors in the same `Err` variant. A plain caller can panic on
a checked local error. A plain provider must deliver on every valid call,
including through inherited slots. If it detects a breach, the native
thunk terminates without unwinding. Declare recoverable refusal explicitly.
Before dispatch the caller still owns moved inputs. After dispatch the
provider owns them, including on an early error.
See [explicit method results](../abi.md#explicit-method-results) for native
tag and output publication rules.

The resolved enum cases determine passing. The ABI signature records the
direction, delivery form, variant types and their access requirements.

### Canonical signatures

Unit fields and payloads are checked copied data, including through fixed arrays
and buffers; their wire byte must be zero. A plain unit return has no output slot. Bare unit inputs remain excluded. The
[recursive value contract](RECURSIVE_VALUE_CONTRACT.md) defines conversion and budgets.

Templates and concrete declarations share the canonical binary encoder.
The module's SHA-256 input starts with a fixed label followed by
`NC_COM_ABI_VERSION` as a big-endian `u32`. This supplies the only version used
for NCIDL signatures. The rest encodes the module, its dependencies and declarations,
including parameter positions, resolved free identities, member order, enum
assignment presence and declaration policies. Declarations and closed
specializations inherit the ABI version through their module fingerprints.
Changing implicit enum values to explicit assignments changes the fingerprint
even when the resolved integers agree. See [contract changes](#contract-changes).

Base reference slots encode a discriminator before either the bound
parameter ordinal or the free module/declaration IDs and recursively encoded
arguments. Only a bare identifier binds: `B` in `interface Forward<B>: B {}`
is positional, while `library::B` remains a free declaration even with a binder
named `B`. Bound parameters cannot accept arguments. Ordinary type and named-only
reference positions use one lexical classifier; hashing does not resolve a bound
name as a declaration or mutate the authored syntax model.

Every recursive type expression has a distinct tag. A bound parameter uses
tag 16 followed by its `u32` ordinal. Readable copied input uses tag 36 and
fresh output uses tag 37, each followed by its element type. The producer
guarantees valid input elements or a valid initialized output prefix on success.
Tag 38 signs an unsized slice in a template, including a generic base that
introduces the slice before a consumer binds the element. Tags 37 and 38
replace 14 and 11 during ABI v4 development.

Closed signatures also bind the slice argument to both producer obligations.
Substitution into a shared or mutable borrow determines its direction. This
can change read-only specializations too. Nominal interface IDs are unchanged.

Interfaces have no implementation-role discriminator in their canonical encoding.
The canonical signature covers ordinary value and callable-interface contracts,
including argument and result types, passing modes, and threading requirements.
A method mode byte signs plain ordinary (6), plain scoped (7), explicit
status ordinary (8) or explicit status scoped (9) delivery. Modes 0 through
5 are retired. Open templates retain their authored type and use modes 6
and 7. Closed methods select their mode after substitution. The new modes
sign both ordinary void return and the requirement to handle representable
matched inline values independently of private conversion limits, including
scoped payloads. An unchanged IID alone cannot establish compatibility.
Local method metadata exposes `fallible` alongside the success return type.
The three required owning-handle borrows use distinct tags 29, 30 and 31.
Tag 32 signs an enum result whose active case can move one shared owner.
Tags 33, 34 and 35 sign a borrowed enum input, receiver-bound output, and
scoped delivery, respectively. Each refers to the closed enum that declares
the interface and access mode of every borrowed case.
A `ComArc<I>` owner carries the two addresses in the
[native shared-owner layout](../abi.md#interface-identity-and-calls). A
`ComBox<I>` input passes its two-word owner by value. Rebuild contracts,
implementations and hosts together, including built-in persistence bindings. Nominal IDs, the native ABI version, source-graph
schema and the host-owned runtime registry have their own contracts. A closed
generic interface can serve as an object contract or plugin root.

Generic values can nest and recurse through explicit sequences:

<!-- checked-example: generic-values -->
```ncidl
struct Node<T> { value: T, children: Vec<Node<T>> }

enum Change<T>: u8 { Set(T), Clear }

struct Handle<I> { object: ComArc<I> }

interface ITreeInput {
    fn accept(&mut self, change: &Change<Node<String>>);
    fn inspect(&self, handle: &Handle<IUnknown>);
}
```

`Handle<IUnknown>` is valid: the interface argument becomes the referent of an
explicit owner. Replacing `ComArc<I>` with `I` in that template makes this use
invalid. Likewise, `Node<bool>` is finite because its children are a sequence;
`struct Loop<T> { child: ComOption<Loop<T>> }` fails when instantiated. Generic values can appear in ordinary interface methods and aggregate fields.

Closed definitions have consumer-local Rust names and consumer-independent
contract identities. Inspection reports canonical value identities and the
actual Rust projection available in the generating crate. The expansion is
bounded to 64 new specialization levels and 4,096 consumer-local instances across
one module batch. Exact active recursive reuse is checked before admitting a new
instance. Expansion also admits at most 1,048,576 generated structural visits,
32 MiB of cumulative conservative model/scratch storage charges, and 256 combined
active descent levels. Descent composes expression traversal, substitution and
reentrant materialization; entering another declaration does not reset it.
Individually shallow expressions may therefore exceed the combined nesting bound.

The same owner computes prospective normalized inline height before copying a
template or substituting its arguments. A valid template and a valid argument
can compose beyond height 96; that request returns source-located `EIDL060`
with an inline-nesting reason before building the excessive type. The walk
charges generated work and preserves slice normalization, including `&T` when
`T` is an unsized slice. Height is independent of the combined active descent
and materialization/cache limits above.

Copies, identity/origin reads, comparisons and projection work are checked before
the generated operation. Each repeated substitution pays independently, including
phantom arguments. Cache hits consume work; freed transients do not refund storage.
Copied documentation, source-span metadata, names and bound keys are included.
Authored source normalization is outside this generated allowance. Recursively
inventing arguments or exhausting any allowance returns source-located EIDL060,
with a distinct work, storage, nesting, or materialization-depth/instance reason.
Returning the limit diagnostic permits one requesting source-span metadata copy
and fixed text outside the exhausted allowance; it does not copy/render the
failing type, its origin tree or the source corpus.

These are compiler implementation limits, not ABI identity inputs or an exact
process-memory/allocator-success guarantee. Parsing authored input, native Rust/C
compilation and IO have their ordinary costs. After expansion, consumers borrow
admitted finite arguments: canonical admission retains one exact origin per
closed declaration, signatures stop at nominal leaves, and metadata walks named
edges with visited sets per consumer root. Documentation renders the bound
qualified spelling directly; diagnostic closed-type labels truncate explicitly
at 4 KiB. No disposable type AST is constructed just to inspect or render it.
Exact semantic-origin checks, nominal UUIDs/signature bytes and supplying Rust
projections remain independent of these limits.

## Source language

The IDL deliberately resembles Rust without inheriting Rust's unstable native
ABI. The generator owns every binary representation. This complete two-module
example uses a small texture contract as its dependency:

<!-- checked-example: language-render -->
```ncidl
// File: example/render.ncidl
interface ITexture {}
```

<!-- checked-example: language-widgets -->
```ncidl
// IDL root: contracts/idl
// File:     contracts/idl/example/widgets.ncidl
// Module:   example.widgets

extern example.render;

use example.render::ITexture;

struct WidgetOptions {
    enabled: bool,
    width: i32,
    height: i32,
}

interface IImageConsumer {
    fn set_image(&self, image: &ITexture);
}

enum FlowDirection: u8 {
    Horizontal,
    Vertical,
}

bitenum WindowOptions: u16 {
    NONE = 0,
    RESIZABLE = 1,
    TITLED = 2,
}

interface IWidget {
    fn enabled(&self) -> bool;
    fn set_enabled(&mut self, enabled: bool);
}

interface Button: IWidget {
    fn label(&self) -> ComArc<INcString>;
    fn set_label(&mut self, label: &[u8]);
    fn set_image(&mut self, image: &ITexture);
}

interface UiFactory {
    fn create_button(
        &self,
        label: &[u8],
        options: WidgetOptions,
    ) -> ComBox<Button>;
}

interface UiRuntime {
    fn widgets(&self) -> ComArc<UiFactory>;
}

interface UiPluginFactory {
    fn create_runtime(&self) -> ComArc<UiRuntime>;
}
```

These blocks illustrate the language; their small example contracts are independent
of any external application framework. The marked examples on this page are
extracted from this document, resolved, generated and compiled by
`cargo test -p neocogi-tooling-tests --test documentation`. The
[COM README](../COM.md#idl) adds an executable
implementation and factory bootstrap checked by the same test.

The optional suffix after an enum name selects its integer representation and
allowed discriminant range:
`u8`, `u16`, `u32`, `i8`, `i16`, or `i32`. Omitting it defaults to `u32`.
Representation is IDL syntax (`enum Name: u8`), not a Rust `#[repr]` attribute.
An enum whose variants carry no payload generates a transparent fixed-width
integer newtype with that representation and preserves unknown integer storage.
Checked live COM conversion still validates the declared domain.

An authored copied payload enum generates a Rust `#[repr(C, R)]` enum.
`R` is the declared integer, defaulting to `u32`. Its checked `ComValue::AbiRepr`
has that same tag followed by a union of recursively lowered case records.
Copied structs use `#[repr(C)]` in declaration order. Shared storage requires
the [recursive layout proof](RECURSIVE_VALUE_CONTRACT.md#native-copied-enums).
Repeatable noncopied enums, the bundled language enums and directional
interface carriers retain their `i64` tags. Move-only values have no repeatable wire.

The canonical byte after the representation code is 0 for fieldless enums,
1 for the supplied language payload templates, and 2 for authored payload
declarations and templates. Code 2 selects the declared width when copied,
including after specialization. The canonical ordinal remains an `i64`.
This distinguishes the new layout from earlier WIP bindings with identical source.

<!-- checked-example: enum-representation -->
```ncidl
/// Fieldless modes use the selected integer representation.
enum Mode: u8 {
    /// Disabled mode.
    Off = 0,
    /// Enabled mode.
    On = 1,
}

/// A payload enum has a separate checked foreign wire.
enum Choice: u8 {
    /// No active payload.
    Empty,
    /// Carries one byte.
    Data(u8),
}
```

`Mode` occupies one byte. Both views of `Choice` occupy two bytes. Tag 0
selects `Empty` and leaves the payload unspecified. Tag 1 selects `Data`
and initializes the payload byte. Use `<Choice as ComValue>::AbiRepr`
and the checked codecs for raw imports.

After generating these declarations into an `enums` module, this check observes
the actual associated wire types and round-trips both payload-enum variants:

<!-- checked-example: enum-wire-check -->
```rust
/// The declared copied tag and checked raw tag agree.
#[test]
fn documented_enum_wire_contract() {
    use enums::{Choice, Mode};

    for (native, expected) in [(Mode::Off, 0_u8), (Mode::On, 1_u8)] {
        let wire: <Mode as neocogi_com_sdk::ComValue>::AbiRepr =
            neocogi_com_sdk::encode_inline(&native).unwrap();
        let integer: u8 = wire;
        assert_eq!(core::mem::size_of_val(&wire), 1);
        assert_eq!(integer, expected);
    }

    for (native, expected) in [(Choice::Empty, 0_u8), (Choice::Data(7), 1_u8)] {
        let wire: <Choice as neocogi_com_sdk::ComValue>::AbiRepr =
            neocogi_com_sdk::encode_inline(&native).unwrap();
        let tag: u8 = wire.tag;
        assert_eq!(core::mem::size_of_val(&wire), 2);
        assert_eq!(core::mem::size_of::<Choice>(), 2);
        assert_eq!(tag, expected);
        // SAFETY: encode_inline initialized the active wire record. These copied
        // scalar variants retain no borrowed backing storage during decoding.
        let decoded = unsafe { neocogi_com_sdk::decode_inline::<Choice>(&wire) }.unwrap();
        match (native, decoded) {
            (Choice::Empty, Choice::Empty) => {}
            (Choice::Data(expected), Choice::Data(actual)) => assert_eq!(actual, expected),
            _ => panic!("variant changed"),
        }
    }
}
```

Fieldless enum and flag wrappers, constants, checked live codecs, nominal
signatures and eligible raw-integer persistence are emitted directly by the typed
Rust backend. Generated output contains ordinary structs and impls, with no
intermediate scalar macro grammar or formatter text rewriting. Source maps visit
those ordinary Rust nodes: scalar wrappers are structs and their authored values
are associated constants, each retaining its exact IDL origin. Payload alternatives
remain Rust enum variants. The compact integer representation does not permit
skipping live enum-domain or known-bit validation.

Enum classification follows the declaration, before generic specialization. If
any variant has tuple or named fields (including a `()` payload), the whole declaration
is a tagged sum. Every variant then receives its zero-based declaration ordinal;
explicit `= value` assignments are rejected on payload and unit variants alike
with `EIDL073`. This also applies to unused templates. Only wholly fieldless
integer enums may assign numeric values, including sparse and signed values.
`enum Choice<T> { Empty, Value(T) }` is valid;
`enum Choice<T> { Empty = 0, Value(T) }` is not. These tags are defined by IDL,
independently of Rust's native enum representation or payload size. The typed
backend emits the already-resolved ordinals directly; no Rust declaration
frontend can override them.

A bit enum requires an explicit `u8`, `u16`, or `u32` representation and an
explicit nonnegative value for every flag. It generates a transparent value
with private storage, declared constants, `raw()`/`from_raw()`, validity and
containment queries, and typed bitwise operators. Any combination containing
only declared bits is valid; unknown bits remain representable so component
boundaries can reject them without losing the received ABI value.

IDL identifiers are already their generated Rust API names; generation never
silently rewrites them. The parser enforces the corresponding conventions:

- `struct`, `enum`, `bitenum`, and `interface` names use
  `UpperCamelCase`.
- Ordinary enum variants use `UpperCamelCase` just like Rust enum variants.
- Bit-enum flags use `SCREAMING_SNAKE_CASE` because they are combinable typed
  constants rather than mutually exclusive variants.
- Struct fields, named enum payload fields, methods, and parameters use
  `snake_case`.

Rust 2024 strict and reserved keywords, including `gen`, are rejected at the
authored identifier before generation, even in unused templates. Weak keywords
such as `union` remain valid names. Raw identifiers are outside the IDL member
grammar; generation does not add raw prefixes or silently rename members.

Public generated names share the declaration/import namespace. The resolver
checks interface companions and codec helper names before emission; collisions
report `EIDL021`. Dense enum variants also cannot duplicate their generated public
COUNT/ALL members, or NAMES when `#[names(...)]` is enabled; ordinary enums retain
those spellings. Admission and emission share core's typed public-name inventories.
Private code-generation helper names are isolated, rather than reserved from IDL.
IDL rejects `#[events(...)]` as an unsupported attribute. Application-defined
observer interfaces use the ordinary method and value rules.

### Concrete messages and streams

Declare ordinary data and use it in an explicitly declared delivery interface or typed stream:

```rust
/// Complete editor value after one committed user edit.
struct TextChanged {
    /// Owned text captured at the edit.
    text: String,
    /// Scalar-aligned UTF-8 byte cursor within that text.
    cursor: u64,
}

interface Editor {
    /// Ordinary application command, independent from its constructor receiver.
    fn set_text(&mut self, text: &[u8]);
}
```

Records and enums use one recursive value model. Fields can contain scalars,
other records/enums, `String`, fixed arrays, `ComOption<T>`, owned sequence fields `Vec<T>`
(owned as `Vec<T>`), and explicit object capabilities (`ComArc` or `ComWeak`).
There is no `#[message]` annotation or implicit per-record receiver interface.

Checked decoding accepts only 0 or 1 for a nested `bool` encoded as `u8` and
checks the enum tag before reading the selected payload. This applies to
by-value slots, explicit raw imports, conversions between different layouts
and acquisition of borrowed values. A caller creates the borrowed call guard
with `NcValueRef::new(&value)?`. The callee uses `to_owned()` to acquire
independent data. Matched buffers with a proven shared layout rely on the
producer for valid elements. Output callers check the count without scanning
the prefix.

Inline cycles, including `ComOption<Self>`, fail resolution. Explicit sequences
permit finite recursive trees. Named references in the resolved type graph do
not expand indefinitely. Unsupported copied method positions fail at the IDL
source; ownership-bearing values use borrowed named-value parameters. `ComOption<T>` is
an ordinary enum and is copied when its payload is copied. Recursively copied
arrays support direct arguments, results, and buffer elements. Every fixed
array reachable through a live value wire must have positive length. Zero-length
arrays remain available for local values and stored NCB sequences.

Conversions share cumulative byte, value-count and depth budgets. Defaults are
8 MiB, one million values, and 64 levels. Foreign callers must still provide
readable initialized active raw storage; validation cannot prove an arbitrary
pointer is live. See [the complete contract](RECURSIVE_VALUE_CONTRACT.md).

The [host/plugin example](../../examples/com-plugin/README.md) declares its own
observer interface and notification values. Its host owns the delivery queue.

The removed `event: Message;` and `#[observer]` syntax is rejected. There are no
per-variant receiver setters or named-output relays. Application-private messages,
callbacks, and queues stay inside the consuming binary. Message wire validation
is shared by ordinary borrowed-message methods and typed stream delivery.

In ordinary tagged value positions, the bundled `ComOption<T>` follows enum rules.
Copied payloads allow copied arguments/results, and owned payloads require
borrowing the complete enum. Root interface results follow their declared owner
or scoped borrow transfer contract.
A method can borrow an entire tagged value with `&ComOption<ComArc<I>>`.
Decoding it into an owned value retains a present capability. At a method root,
`ComOption<&I>`, `ComResult<&I, E>`, and authored enums share one rule. A borrowed
case contains a single positional interface borrow. The entire enum is
passed by value as a method argument, written as a receiver-bound result,
or delivered to a synchronous callback by a `#[scoped]` method. See
[interface borrows](#interface-borrows-and-method-results) and
[generic value ownership](IDL_GENERIC_VALUES.md#copied-and-owned-optional-values).
Regenerate contracts and rebuild consumers after signature changes; contract
crates remain ordinary Rust dependencies without shared-library artifacts.

A zero-based unit enum used as a complete table axis may opt into generated
domain metadata:

```rust
#[dense]
#[names(snake_case)]
enum FontRole: u8 {
    Body,
    Heading,
}
```

`#[dense]` requires an unsigned representation and exact discriminants
`0..COUNT`; it generates `COUNT` and `ALL`. `#[names(snake_case)]` additionally
generates `NAMES` and `canonical_name()`, which returns `None` for an unknown
ABI integer. These are forward display labels. Distinct variants can share
a label. For example, `UrlValue` and `URLValue` both produce `url_value`.
Use the ordinal to distinguish values and reflection to recover the original
variant spelling. The same rule applies to closed generic enums.
The generator omits `index()`. Implementations with a dense table can bounds-check `value.raw() as
usize`, while payload enums retain their semantic structure instead of being
flattened into arithmetic offsets. These authored policies do not change native layout, but they do participate
in the shared declaration fingerprint, equally for templates and concrete enums.

Ordinary declarations need no identity attribute:

```rust
interface IWidget {}
```

The exact qualified name derives the nominal UUID. An imported ABI, a moved
declaration, or an identity retained during migration can use an explicit UUID:

```rust
#[id("9be73186-f123-47bc-8140-4a57825eeb21")]
interface IWidget {}
```

The explicit UUID does not change the diagnostic name. The example remains
named `neocogi.ui.core.IWidget`. The current `#[id]` spelling takes one UUID string;
duplicate overrides are rejected. Deprecated `#[version(N)]` attributes and the
number in `#[id(N, "UUID")]` are accepted but ignored, with a source-located
`WIDL001` warning for every occurrence. Their integers never enter semantic
identity or fingerprints, even when they differ between consumers.

Different authored declarations across one resolved module graph must have
distinct nominal UUIDs. Reusing a UUID reports `EIDL012`, including when a value
and an interface claim it in different modules. Separate Rust projections of
the same bound specialization share its canonical identity.

### Contract changes

Nominal identity and exact contract compatibility have separate authorities.
The qualified name, or an explicit UUID override, identifies the declaration.
Its SHA-256 ABI signature captures the canonical typed module, including
transitive dependency fingerprints. Changing member names, types, order,
ownership, threading, numeric assignments or declaration policies changes the
signature automatically. No manual declaration version or historical-source
comparison is required. Connection boundaries check both nominal identity and
exact signature; matching layout alone is insufficient.

For example, these successive revisions retain the same nominal ID and have
different signatures, even though their resolved integers are identical:

```rust
// Original contract, compiled separately.
enum State: u32 { Empty, Ready }
```

```rust
// Replacement contract, compiled separately.
enum State: u32 { Empty = 0, Ready = 1 }
```

Changes that cannot be expressed in the IDL, such as changing a quantity's units
without changing its field type, are not detectable by hashing. Use a distinct
named type or interface to express that semantic distinction. Duplicate names
in one module are rejected (`EIDL010`); declarations in different modules have
different qualified identities. Keeping an explicit UUID does not bypass exact
signature checking.

Comments, formatting, source-part placement, backend Rust paths, and consistent
renaming of generic parameter binders preserve signatures when their positions
and uses are unchanged. Field, variant and method member names retain their
contract meaning. Independently built plugins may use different supported
compilers and flags, but must agree on the exact transitive contract.

This supersedes the mandatory declaration-version policy from 0.1.0. Remove
`#[version(N)]` and replace `#[id(N, "UUID")]` with `#[id("UUID")]` to clear
deprecation warnings. `Module::warnings` retains structured nonfatal diagnostics
for parser API callers; both Cargo build helpers emit them through
`cargo::warning`. Warnings retain original source-part coordinates and do not
enter generated contract data. Malformed attribute syntax and duplicate explicit
UUID overrides remain errors.

Regenerate the bindings and rebuild hosts, implementations and consumers
together after a signature change. COM discovery uses ABI v2 for SDK 0.3.0,
ABI v3 for SDK 0.4.0, and ABI v4 on this development branch.

Generated values and interface markers carry a hidden Rust binding proof. A
consumer checks the actual selected Rust type, including a type reached through
a facade reexport. The proof hashes the native module fingerprint, transitive
Rust binding proofs, and the Rust type selections declared by the bundled
language module.
Closed specializations use the defining template and exact argument proofs, so
independent using modules can agree. The proof is used only while compiling
Rust bindings. Native negotiation continues to use the IID and ABI signature.

### Module names and dependencies

External dependencies and lexical imports are deliberately separate:

```rust
extern neocogi.renderer;
use neocogi.renderer::{ITexture, Size};
```

`extern` names one exact module dependency and therefore contributes a build-time
dependency edge and the dependency fingerprint to the importing module. `use` only
introduces selected declarations as unqualified names. A `use` without its
matching `extern` is rejected; an external declaration may instead be referred
to explicitly as `neocogi::render::ITexture`. External module names are always
fully qualified and never resolved relative to the current namespace.

Logical module segments use nonraw ASCII identifiers: a letter or underscore,
then letters, digits or underscores. Standalone `_`, Rust 2024 strict/reserved
keywords (including `gen`) and the anchors `self`, `Self`, `super`, `crate` are
rejected. Weak keywords such as `union`, near-keywords such as `types`, and
`_private` remain legal. Source file/directory identity, dotted `extern`/`use`,
qualified type prefixes and logical binding-registration keys share this rule.
Invalid names fail before generation/output publication, including unused
registrations and template references. `r#` is not an alternative logical identity
spelling. Syn may reject a forbidden keyword in Rust-like type syntax before
logical prefix validation; neither route makes that name legal.

Spelling, case and underscores are preserved in logical identity bytes, UUID
inputs and fingerprints. A standalone source module can have one segment;
external module references require at least two. Organizational filenames within
a selected multipart module do not define that module's name. Existing metadata
length bounds still apply where names are transported; the Rust binding path's
bound is not an additional per-segment IDL rule.

Backend Rust binding paths retain their separate grammar: a logical module such
as `proof.types` may map to `api::r#type`. That raw Rust location is valid metadata
and never rewrites the logical module identity.

An authored import of a closed interface also exposes its complete generated
Rust family: `ITexture`, `ITextureAbi`, `ITextureVTable`, `ITextureVtblFor` and
`ITextureWrapper`. The importing module reexports the existing items from its
selected supplying Rust route; it creates no replacement interface identity or
table. For coherent generated bindings, both owner and imported paths name the
same Rust types. Implementations can use `#[com_object(consumer::ITexture)]`, implement
`consumer::ITexture`, and query/call through `ComArc<consumer::ITextureAbi>` or
`ComRef<'_, consumer::ITextureAbi>`. Cargo include entries explicitly forward the
whole family so consumer globs cannot make its named companions ambiguous.
Admission reserves all those public names at the authored import identifier;
conflicts with local or separately imported declarations are source-aware IDL
errors before generation or publication. Native value imports expose one name.
Open-template imports are consumed by specialization, including unused imports;
closed instances keep their existing consumer-local generated family.

### Multi-file module composition

Large contracts may place declarations in any number of `.ncidl` files below
one module directory. Every file is parsed independently and then merged before
external dependencies and imports are connected or types are resolved.
References therefore do not depend on filenames, declaration placement,
filesystem enumeration order, or a hand-maintained part list.

The merged model is canonicalized as follows:

- source parts are retained by normalized relative path for diagnostics and
  generated source provenance;
- external dependencies are sorted by their canonical module name;
- equivalent imports are merged, and imported modules and names are sorted;
- top-level declarations are sorted by their exact identifier;
- field, enum-case, base-interface, method, and parameter order is retained
  exactly because those sequences are ABI-significant.

The canonical ABI encoder excludes part paths, comments, and formatting.
Reordering the same source parts preserves deterministic generated output.
Within the same logical module, moving or renaming parts, splitting a file, or
combining files without changing the contract preserves the module fingerprint
and executable binding behavior. Generated origin comments and source-map
locations follow the authored source, so complete Rust bindings need not remain
byte-identical. See the [source-map guide](../guides/IDL_SOURCE_MAPS.md).
Changing an ABI-significant member sequence still changes the fingerprint.

### Type and ownership rules

- Fixed-width integers, `f32`, `f64`, ABI-defined `bool`, and `Status` are
  value types. `Status` preserves a raw `NcStatus`, including extension codes.
  A plain negative status is data. The error tag of a declared status
  result selects failure even for a zero or positive payload.
- A bare record or enum parameter is copied only when its complete recursive
  shape has self-contained wires. Owning named values use `&Value`; implementations
  receive `NcValueRef` and explicitly acquire data to retain it.
- `&Interface` and `&mut Interface` provide shared or mutable call access,
  respectively. A tagged enum can supply one such interface borrow in its active case.
- Owned object results require an explicit ownership wrapper such as
  `ComArc<Interface>` or `ComBox<Interface>`; a bare interface is not a value.
- `&str` lowers to a readable byte view for text. Implementations validate UTF-8 when
  acquiring text. Use `String` for an owned UTF-8 field and `ComArc<INcString>`
  for an owned COM string result. Bare `str`
  is unsized and cannot occupy a stored field or copied slot.
- `&[T]` is a read-only input slice. A matched native producer supplies valid
  elements of the declared ABI type. Equal layouts under the recursive proof
  permit direct borrowing. Length zero permits a null pointer. Plain
  methods require the direct borrowing proof on both sides. A slice
  requiring conversion, such as `&[ComOption<()>]`, needs a bundled
  `ComResult<…, Status>` so the provider can report allocation failure.
  EIDL102 diagnoses known conversions after type substitution. Generated
  assertions check the target layout and imported Rust bindings.
- `&mut [T]` is fresh caller-owned output storage filled synchronously by the callee;
  old contents are never input. Implementations receive `NcOutputWriter`.
  Fallible wrappers accept `NcOutput`. Plain wrappers consume a
  `PreparedOutput` from `buffer.output(offset, capacity).prepare()?` or
  `NcOutput::from_slots(offset, slots, count)?.prepare()?`. Only a
  complete group of reported prefixes is published. A real
  transformation takes explicit readable input plus separate output. This does
  not grant mutable access to an object or retained collection. See
  [directional copied output](COM_OUTPUT_BUFFERS.md).
- Only scoped methods use a callback and native status. A successful
  delivery runs that native callback once, even for a declared error.
  Native refusal runs it zero times.
- The bundled `neocogi.lang` `ComOption<T>` and `ComResult<T, E>` use the
  generic Rust types defined in Core. The bound declarations supply the closed
  nominal identities and local value metadata. At method roots,
  `ComOption<T>` can also declare optional COM slots. See
  [interface borrows and method results](#interface-borrows-and-method-results).
- `usize`, `isize`, arbitrary Rust references and layouts are not IDL wire types.
  `Vec<T>`, `[T]`, `[T; N]`, and `ComArc<T>` use checked lowering; Rust container layouts never become their foreign representation.

Generated data values automatically implement both `ComSerialize` and
`ComDeserialize` when all reachable fields support persistence. The same graph
proves support for nested/recursive generic values; live COM object references
have no automatic reconstruction contract, so enclosing values receive neither
trait. Attempting to persist one is a compile-time trait error.

Payload enums use their ordinal-and-payload protocol. Fieldless integer enums
and bit sets persist their declared scalar, preserving unknown raw values.
`Guid` uses sixteen canonical UUID bytes; `Status` uses its signed raw code.
NCB records always encode fields in declaration order. All fields are required
unless `#[persistence(default)]` retains an omitted trailing suffix from a
host-provided Rust `Default`. Truncated or invalid present fields remain errors.
The default policy requires supported field codecs and enters the shared
fingerprint. `#[persistence(sequence)]` is rejected: declaration shape selects a named
record or an ordered tuple independently of the chosen format. The old `#[deserialize]`/`if_supported`
opt-ins are removed. See [automatic value persistence](IDL_GENERIC_VALUES.md)
for the detailed format and capability rules. No COM object machinery is added
by these static trait implementations.

## Shared IDL sources

IDL modules do not require dedicated Cargo packages. Keep authoritative sources
under the owning subsystem’s `schemas/` namespace tree and run the compiler in each consuming
application or ordinary library's build script:

```text
crates/render/schemas/neocogi/renderer/
  geometry.ncidl
  resources.ncidl
  frames.ncidl
crates/render/core/
  Cargo.toml
  build.rs
  src/abi/mod.rs
```

`neocogi-idl` is a version-pinned build dependency, not a binary found on `PATH`.
The logical name selects a single `.ncidl` file or a multipart directory:

```rust
fn main() {
    for module in neocogi_idl::cargo::SharedSources::new("../schemas")
        .module("neocogi.renderer", "neocogi_render_core::abi")
        .build().expect("generate renderer bindings") {
        println!("cargo::rustc-env=RENDERER_BINDINGS={}", module.include.display());
    }
}
```

The consumer supplies the named self alias and includes its own output:

```rust
extern crate self as neocogi_render_core;
pub mod abi {
    include!(env!("RENDERER_BINDINGS"));
}
```

No `links` owner, `DEP_*` exchange or contract package is needed. Each reachable
non-bundled module has an explicit Rust location: `.module(name, rust_path)` emits
that consumer's bindings; `.import(name, rust_path)` uses definitions exposed by
an existing ordinary library when Rust helper calls exchange those concrete types.
Bundled modules such as `neocogi.lang` participate through ordinary IDL references.
A project `.module` or `.import` route claiming a bundled module fails with
`EIDL067` before source discovery or output changes.
Both routes resolve shared IDL and compute the normal transitive ABI. Every external
Rust declaration actually selected by emission must also match its resolved IDL
identity at compilation. Generated anonymous const assertions compare a value's
`ComValueType::VALUE_SIGNATURE`, or an interface marker's complete
`ComInterface::INTERFACE_ID`, with the resolver's finished declaration identity.
This includes emitted imports even when otherwise unused, fully qualified names,
fields, borrowed/buffer/owned types, and supplying projections of closed generics.
Local definitions are emitted directly; unused path mappings and semantic-only
open templates create no extra Rust dependency. Normal and printed generation,
shared roots and packaged source graphs use this same selection/check owner.

Module `MODULE_ID`/`ABI_FINGERPRINT` constants are descriptive facts: a facade can
reexport current constants with an older explicit type. Equal size/alignment is
also insufficient. A mismatch names the logical declaration and selected Rust
path and rejects compilation, before runtime queries can accept an advertised
contract that differs from its codec. No runtime registry entry or extra object
state is created, and canonical ABI signatures are unchanged.

Inherited physical table fields use `<BaseAbi as ComInterface>::VTable` and
borrowed inherited wrappers use `<BaseAbi as ComRustInterface>::Wrapper`.
The checked marker therefore selects both representations, even if a facade
also exposes an unrelated old `BaseVTable` or `BaseWrapper` convenience name.
Each direct base implementation's `with_identity` constructor must produce the
vtable type associated with the checked marker. The resolved ancestry supplies
each inherited identity and implementation entry through the same direct parent
and index. Those entries must agree on the complete interface identity.
Public trait/Abi/VTable/VtblFor/Wrapper names remain available. No extra query,
reference-count operation, core/compiler dependency or runtime graph is added.

A custom Rust facade selected to supply an authored closed-interface import must
expose all five public names, even for an otherwise unused import. Previously
partial supplying facades must add the missing original exports. This does not
apply to an unrelated handwritten trait alias used directly by an object macro;
such a path must supply the marker/implementation names that the macro derives beside
it. The IDL compiler does not resolve arbitrary Rust aliases or inspect missing
Rust items; unavailable supplying names cause Rust compilation errors.

Availability does not certify arbitrary sibling aliases. A handwritten facade
may expose a current checked marker alongside older unused named Wrapper/VTable
items. Those aliases are forwarded as supplied; inherited code still uses the
checked marker's associated representations. Marker identity checks do not
claim that every independently authored sibling is coherent. Whole-family Rust
type equality is guaranteed for coherent generated supplying routes.

Add other
subsystems with `.include_root("../../ui/schemas")`. Every reachable module must have
exactly one source owner across all roots; root order cannot shadow a definition.
Repeating a canonical root is harmless. Source maps preserve the actual owning root.
Unmapped imports, conflicting Rust locations/local-import policies, and simultaneous
file/directory owners fail the build. Rerun directives track source parts. Generated
filenames use existing logical module UUIDs to avoid case/separator collisions and
remain bounded; callers use each returned include path rather than guessing names.

Both Cargo builders complete every requested module's generation and source-graph
encoding before output materialization. Complete Rust-path and generator-worker
errors therefore preserve prior output, including navigation copies. Physical
source-map finishing is a separate fallible phase: all maps are resolved and
serialized before any main binding/map/include or graph is overwritten. Bundled
navigation copies and directories may change during finishing. Final publication
uses write-if-changed and can be partial on IO failure; neither phase promises a
filesystem transaction. Success metadata/results follow the complete publication.

Independent consumers obtain distinct Rust types with matching ABI layouts, IIDs
and signatures. Their COM calls negotiate that exact identity, and generated
bindings own no runtime state. The host's sole runtime registry is unaffected.
The standalone host/plugin and independent peer exercise this model. Native
Rust helper calls still require their declared Rust types: compile helpers with
local bindings or explicitly import the helper library's binding definitions.
The [example contracts](../../examples/schemas) and
[COM test fixtures](../../schemas) each own a shared source tree. Ordinary Cargo
build scripts generate the selected bindings. Bundled language and persistence
sources ship with the SDK so crate archives build independently of a checkout.

Handwritten source must not redeclare an available contract `struct`, `enum`,
`bitenum`, or `interface`. Those declarations belong in `.ncidl`.

Generated Rust is syntax-aware formatted source rather than a serialized token
stream. It retains ordinary multiline layout and renders IDL documentation as
`///` comments, so compiler diagnostics and inspected `OUT_DIR` files remain
readable. Generation uses an in-process printer and does not launch `rustfmt`
from every contract build.
The build helper also resolves and hashes the complete typed module graph once.
It derives a declaration-scoped signature from that fingerprint and each
declaration ID, then embeds the final 32 bytes directly in generated Rust. This
keeps distinct structs and enums distinguishable in local metadata while
making the exact module revision the compatibility unit. rustc still compiles
the generated layouts and typed metadata. Nominal declaration hashes are not
recomputed. Intrinsic arrays derive a constant-size const digest from an existing
element identity and length; runtime dispatch retains no schema serializer or
hasher.
Handwritten source may add inherent Rust conveniences to generated values—such
as validation, `Default`, or local conversions—because Rust coherence requires
those implementations to live in the generated type's
defining crate. Such helpers do not enter the contract ABI
fingerprint. Runtime state, JSON document models, caches, concrete factory
fields, and other implementation-only types live in their respective
implementation crates.

For incremental builds, keep the watched directories input-only. Automatic
discovery watches a missing file or directory candidate's nearest existing
parent so adding a competing source reruns the build. Cargo also sees build
writes beneath that directory. Use a dedicated schema subtree or direct Cargo's
build output outside the watched directories. When a watch contains the
current `OUT_DIR`, the builder emits one warning with the paths. Source
selection still checks every candidate.

### Separately distributed source dependencies

When a separately distributed library uses `cargo::Module` to publish its IDL
source graph, that existing package declares the `links` value returned by
`neocogi_idl::cargo::contract_links_name(module)`: `nc_contract_` followed by the
lowercase hexadecimal UTF-8 bytes of the **exact dotted IDL module name**.
For example, `a_b.c` becomes `nc_contract_615f622e63`, while `a.b_c` becomes
`nc_contract_612e625f63`. Demangling strips `nc_contract_`, decodes hex pairs,
and reads UTF-8. This is a reversible Cargo ownership key, not a native library
filename, plugin identity or ABI fingerprint. Case remains distinct even when
Cargo uppercases the key in `DEP_<KEY>_IDL_GRAPH`. The library author writes this
key into Cargo.toml and invokes `cargo::Module` from build.rs; there is no module
scaffolding command. `SharedSources` generation from shared subsystem sources
requires neither a links key nor a source-publishing package. No old-key aliases
are read. Generated underscore file stems remain local to each package and do not
establish global ownership.

Its build
script publishes every source part and a machine-readable transitive IDL graph
through Cargo metadata. A dependent module reads that exact graph from Cargo's `DEP_*`
environment variable, so it neither searches the workspace nor guesses where a
registry dependency was unpacked. Conflicting sources for one logical module
fail resolution. The dependency crate remains an ordinary Rust dependency as
well, giving generated bindings the expected imported ABI types.

A consumer declares Cargo dependencies for its authored `extern` modules. Closing
an imported template can introduce free types from that template's dependencies;
those do **not** require additional direct consumer dependencies. Cargo preserves
which direct implementation supplied each source graph, and the generator accesses
indirect types through that implementation's compiler-owned `__nc_dependencies` namespace.
For example, if consumer depends on bridge and bridge depends on leaf, a closed
bridge template can contain leaf's `Fixed` without consumer naming the leaf crate.
The route re-exports the original Rust type; it never creates another declaration.
This also applies to fully qualified free types without an authored `use`.

Each implementation re-exports its complete transitive source-owner set under flat
`module_<UUIDhex>` aliases. The suffix is the existing logical module UUID, not an
ABI signature or reversibly encoded source name; generated comments retain the
dotted module name. Routes remain one implementation hop long even across deeper graphs.
An authored direct dependency takes precedence; otherwise sorted logical extern
names choose the first implementation for a shared ancestor. Conflicting sources or
owner locations still fail the normal graph merge before generation.

Canonical owner Rust paths remain in inspection metadata. Only Rust type/import
access and the hidden implementation namespace use consumer-specific routes. Neither
those routes nor filesystem roots affect logical IDs or ABI signatures. Pure
`generate_rust_with_paths` callers continue supplying accessible owner locations;
Cargo-specific routes are selected by `Module::build`. The packaged builder
parses its own source once to select its `links` owner and dependency records,
then uses that parsed module in resolution. The raw source record is still
checked during incoming graph merges. Source graph schema 7
requires implementations with this namespace and rejects older sidecars. Runtime
and plugin discovery follow the [native ABI version](../abi.md#abi-identities-and-versions).
Source routes do not change the [canonical signature encoding](#canonical-signatures).

### Diagnostics

Parsing, module merging, name resolution, and type checking use structured
diagnostics with stable `EIDL` codes. Each source label retains its normalized
path and exact range. Duplicate declarations, fields, enum cases, bit flags,
methods, parameters, external dependencies, imports, discriminants, and bases
identify both the later occurrence and the original occurrence. Type-category
errors identify the use and the declaration that establishes the actual
category. Each label can retain the exact source it points to, independently of
the compiler graph and other diagnostics. When two authored inputs claim one
logical module and path, duplicate-module labels retain the two input excerpts.
Construct handwritten labels with `DiagnosticLabel::new` and inspect an
attached file with `DiagnosticLabel::source`.

Semantic validation collects independent errors from the complete module graph
and renders them by normalized path, position, code, and message. The result is
stable when Cargo or a test supplies source files and modules in a different
order. Invalid copied-value recursion is diagnosed as an IDL layout cycle
instead of leaking through as a generated-Rust compiler error.

```text
error[EIDL060]: struct Resource field texture must use a copied value type
 --> neocogi/ui/core/resources.ncidl:18:14
  |
18 |     texture: ITexture,
  |              ^^^^^^^^ expected a copied value, found interface
 --> neocogi/ui/core/rendering.ncidl:42:11
  |
42 | interface ITexture {
   |           -------- interface "ITexture" is declared here
 = help: copied struct, enum, or bit enum
```

## Build graph and exact compatibility

`Module::build()` writes generated bindings and a versioned source graph to
`OUT_DIR`, and publishes the graph path through Cargo's `links`/`DEP_*` metadata.
The versioned graph contains semantic source records and logical module
ownership, plus separate physical roots for source-map navigation. Roots are
build-only locations and do not enter source equality or ABI fingerprints. The
graph contains no native artifact paths, linkage mode or runtime ownership tags.
An ordinary `cargo build` performs the entire compilation. No external CLI,
nested Cargo invocation, target rustc invocation, C compiler, or archiver is
launched by the contract build helper.

The [canonical module encoding](#canonical-signatures) includes threading,
required projections and the exact identities of referenced core interfaces.
Native admission checks the COM ABI version separately. The resolver includes
exact transitive module fingerprints in each declaration signature. The plugin
descriptor publishes its root factory's full IID and
signature. Binding the factory compares both before its first bootstrap.
General interface discovery and checked raw imports validate exact identity.
Matched generated slots carry their declared ownership and access directly.
Different disconnected revisions can coexist. The runtime does not register a
module graph or impose a process-wide single revision for each module.

`ComWeak<I>` uses ownership tag 15. Shared strong references use 9 and
exclusive owners use 12. Tag 13 is reserved. Closed generic identities encode
the declared ownership category.

The SDK publishes `neocogi.com.persistence` and `neocogi.com.serialization`
from compiler-supplied NCIDL sources. Applications import those modules through
ordinary `extern` declarations. Both Cargo builders resolve them without
`DEP_*` graph exchange. For a Cargo-renamed SDK dependency such as
`renamed_sdk`, use `.sdk_path("renamed_sdk")` on the builder.

## Interface ownership and mutation

NCIDL specifies access and lifetime through the receiver, argument and result
slots. Each slot lowers to the corresponding Rust authority and native wire.

| NCIDL declaration | Rust authority | Native wire and custody |
| --- | --- | --- |
| `&self` receiver | The thunk forms `&T` from the live target. The implementation can mutate a guarded field. | Original `object` address and selected method slot. The caller keeps the borrow source live. |
| `&mut self` receiver | The thunk forms `&mut T` under a sole owner or live exclusive borrow. | Original `object` address and selected mutable method slot. Other projections cannot overlap this writer. |
| `&I` input | `ComRef` grants read access for the call. | The two-word interface pair passes by value. |
| `&mut I` input | `ComMut` grants a writer for the call. | The two-word interface pair passes by value. Receiver and arguments jointly obey the alias rules. |
| Enum input with a borrowed case | The active case provides the declared read or write access for the call. | A signed ordinal tag and the initialized union case pass by value. |
| `&ComArc<I>` input | `SharedBorrow` provides read-only target access and checked retention. | Required exact pair. The original strong credit stays live for the call. Its table and code also outlive retained owners. |
| `&ComWeak<I>` input | `WeakBorrow` borrows a weak credit without promotion. | Required control pointer. Exact interface selection uses the shared catalog. |
| `&ComBox<I>` input | `BoxBorrow` provides read-only access from a boxed owner. | Required exact pair backed by a live box. The call borrows that owner. |
| `ComBox<I>` input or result | One sole owner moves after its dependent borrows end. | Two-word pair. Dispatch consumes an input and success transfers a result. |
| `ComArc<I>` or `ComOption<ComArc<I>>` result | One independent strong owner when present. | Required returns the typed owner. The optional result tag selects absence or one owning pair. |
| Shared field in a checked borrowed aggregate | The field borrows a live shared owner and permits retention during decode. | `NcSharedBorrow` with both words present and exact identity before any typed wire read. Decode acquires one owner. |
| `ComWeak<I>` result or weak field in a checked borrowed aggregate | A weak owner holds shared bookkeeping. Calling the target needs a successful promotion. | One non-null header word. A direct result transfers `ComWeak`; a borrowed aggregate carries `NcSharedWeakBorrow`. |
| Receiver-bound `&I` or `&mut I` result | Actual borrow source stays valid for the receiver borrow. A mutable result requires `&mut self`. A read result from `&mut self` still reserves that receiver borrow. | Writes the two-word interface pair on success. |
| Receiver-bound enum result | The implementation can return a reference tied to the receiver borrow. A mutable case requires a mutable receiver. A separate case may return a shared owner. | Writes the enum's signed tag and active union case on success. |
| `#[scoped]` enum result | A real borrow source, such as a field guard, stays live through the callback and its joined workers. An exclusive child can come from a guarded field of a shared receiver. | Native success delivers the tagged value once. A negative native status makes no delivery. A delivered status error skips the user callback. Successful absence reaches the user callback. |

An NCIDL record or enum can own `ComBox<I>` directly or through sequences,
arrays, named values and closed generics. The generated Rust aggregate is
move-only. It keeps its declaration identity and field metadata. An aggregate
that reaches a boxed field is rejected in a copied input/result, a borrowed
value slot or a buffer element. A direct `ComBox<I>` input/result and a
required `&ComBox<I>` input use their own declared slots.

A shared implementation grants shared whole-value access, including for inherited
methods. It may use a `Cell` or `RefCell` for local field mutation, and an atomic,
`Mutex` or `RwLock` when the field must satisfy signed threading requirements.
These remain implementation-side Rust choices. The interface declares the borrow and
its lifetime. Declaring `ComResult<T, Status>` lets an implementation report a guard conflict such as
`NC_E_BUSY`. An implementation allowing synchronous reentry avoids blocking on a guard
held by the outer call. It can use a fallible borrow, or end its guard
before calling out when the result does not depend on that guard. A guarded
borrow uses `#[scoped]` if the guard can live only through synchronous delivery.

`ComArc` and `ComWeak` can cross a thread only with both signed `Send` and
`Sync`. `ComBox` and `ComMut` require `Send` to transfer and `Sync` for shared
access. `ComRef` requires `Sync` for either. Exact same-object selection cannot
strengthen the source's signed permissions. An independent field borrow source can
supply its own permissions for a result. [ABI threading and borrows](../abi.md#threading-capabilities)

## Implementation and plugin publication

A shared implementation constructs `ComArc<I>` from an initialized value.
`ComArc<I>::downgrade()` creates a `ComWeak<I>`, and promotion acquires a
new strong interface owner while the allocation is live.

For example, a contract can return `ComWeak<Service>`, or borrow a
record containing `observer: ComWeak<Service>`. Nested records, arrays,
sequences, options and closed generic fields preserve weak ownership. An expired
weak token remains a valid result or aggregate field. Calling its target requires
a successful `upgrade`. A required `&ComWeak<Service>` input checks the control
and signed marker, then borrows the credit, including after expiration.
Borrow a named record to pass several fields with already admitted weak
representations. Weak inputs by value, copied weak aggregate parameters and
results, and implicit persistence of weak references are unsupported.
Structural metadata distinguishes `WeakObject` from the strong `Object` case.

`#[com_object(Interface)]` implements any closed interface contract using private
Rust fields. Shared implementations use `ComArc::new(initialized_value)`. Implementations marked
`ownership = exclusive` use `ComBox::new(initialized_value)` with the selected
interface inferred from `ComBox<I>`. Shared weak identities can be connected
privately after allocation and before the factory returns. Unit objects also require
explicit initialized values. Open generic IDL interfaces have no callable ABI;
a generated closed specialization can be used exactly like any other interface.

A plugin defines a typed acquisition function taking the host-supplied `RuntimeHandle`
in its implementation crate:

```rust,ignore
#[neocogi_com_sdk::plugin(name = "example.plugin")]
fn acquire_root(_runtime: neocogi_com_sdk::RuntimeHandle) -> Result<neocogi_com_sdk::ComArc<api::IRootAbi>, neocogi_com_sdk::NcStatus> {
    Ok(neocogi_com_sdk::ComArc::new(Root::new()))
}
```

The return must explicitly spell
`Result<ComArc<RootAbi>, NcStatus>`. Qualified paths are accepted. The signed
interface determines the threading permissions and Rust checks the error type. Generated roots use shared storage
and shared receivers for their own and inherited methods. A shared root can
return boxed products with exclusive access. The macro reads the generated
signed interface identity. Version defaults to `CARGO_PKG_VERSION`. It generates a static
`plugin_descriptor()` accessor and the discovery export under `dynamic-plugin`.
Successful acquisition transfers one reference, without promising a singleton.
The generated C adapter receives the host API pointer and returns a
`NcFactoryResult` by value. A negative status transfers no owner. The safe
Rust function receives access to that same host-owned registry.
Descriptor discovery only provides static metadata and does not acquire a factory.
Ordinary interface methods own parameterized object construction; there are no
IDL `class` or `factory` roles, constructor registries or erased argument bags.

List hard plugin dependencies as `dependencies = [PLUGIN_ID, ...]`. The macro
applies the [shared plugin limit](../abi.md#publication-provenance-and-repeated-loading)
to the number of declared dependencies.
There is no `contracts` list. Plugin descriptor ABI v4 contains the full factory
identity, bootstrap pointer, plugin metadata, and plugin
IDs. Its native getter is `nc_get_plugin_descriptor`.

Dynamic loading validates and registers one plugin atomically. Plugins must
already be registered; registration invokes neither factories nor dependency
loaders. Loading and static registration issue a `RegisteredPlugin`. Root
acquisition from the handle checks the requested signature before bootstrap.
A monolith links plugin rlibs, registers their Rust descriptor getters directly,
and uses the same acquisition operation against the one implementation explicitly retained by its final monolith owner.

## Tool ownership and migration

The compiler lowers the bound graph directly into typed method and value plans.
The same library's `neocogi_idl::codegen` module emits implementation traits, C wires/vtables, method wrappers, thunks,
metadata and persistence implementations from those plans. Generated contracts
contain complete Rust instead of interface/value attributes whose expansions
would have to recover ownership by parsing Rust types again. Core depends on
neither compiler nor procedural macros; the explicit interface-only bootstrap emits its
checked-in persistence ABI and the facade's implementation half from the same plan.

Generated copied records use C field order. Generated copied payload enums
use C layout and their declared integer tag, defaulting to `u32`. The codec
proves matching size, alignment, active field offsets and representations
recursively. With `BORROW_MATCHED_ABI_REPR`, a matched call can borrow valid
typed input and publish producer-valid output after checking the count.
Skipping content checks on explicit raw imports requires `BORROW_ABI_REPR`,
which guarantees that every initialized bit pattern is valid.

Generated contract definitions need no procedural macro feature. A package that
also compiles concrete Rust objects, including handwritten event snapshots, must
request `neocogi-com-sdk/macros` in its own normal dependency. Its name ending in
`contracts` does not make those implementations generated-only code. Enable `alloc`
for owned values and `std` where required by local code.

- `neocogi-idl` owns parsing, semantic validation, and canonical fingerprints.
- `neocogi-idl` owns source discovery, graph exchange, and Rust generation.
- Each consumer’s build script generates its selected IDL; Cargo builds applications/plugins.
  Its IDL tools can inspect complete source declarations without shipping them.
- `neocogi-inspect` reads plugin, dependency and factory metadata in
  [inspection schema 14](../../tools/neocogi-inspect/README.md). It compares exact
  factory signatures and plans implementation load order.

Use `interface` for public capabilities, required projections and typed object
construction methods. Remove former `class` and `factory` keywords; their names,
methods, threading and source metadata remain on ordinary interfaces.
Implement storage with `#[com_object]` and plugin acquisition with `#[plugin]`.
Exclusive objects use `ownership = exclusive`; shared services use the default
shared policy. Keep event receivers in explicit private fields initialized by
ordinary interface methods. Read the IID and ABI signature from
`<Marker as ComInterface>::INTERFACE_ID.iid` and
`<Marker as ComInterface>::INTERFACE_ID.abi_signature`. The derived-first
`INTERFACE_CHAIN` contains those exact identity pairs. Low-level
handwritten `ComInterface` implementations must match the signed `THREADING`
value with the marker's Rust auto traits and its supported source bounds.
Remove contract registration and `MODULE` imports, and rebuild against runtime
ABI v4 and the stable `nc_get_plugin_descriptor` getter. No legacy adapter retains the
removed runtime contract mechanism. For tools that construct or match
`idl_metadata` records, migrate scalar strings to `ScalarType` and type
reference names to declaration GUIDs or IIDs. Use `IDL_NAMES` to display type
names and use the specific borrowed method variants for values, text and
interfaces.

### Generated IDL metadata

[`neocogi_com_sdk::idl_metadata`](../../crates/com/src/idl_metadata.rs) contains
static descriptions of interfaces and values for tools that need to read a
contract without linking the IDL compiler. `InterfaceAbi::IDL_INTERFACE` is an
`InterfaceMetadata`: it describes methods, receiver access, argument/result
ownership, and reachable value definitions. Built-in scalar leaves carry a
`ScalarType` enum, including the SDK's `Guid` and `Status` value types.
`Value::IDL_TYPE` is a `TypeMetadata` with the declaration GUID, exact signature,
record fields, enum cases or bit flags. A closed generic publishes the GUID and
signature of its specialization. A named value reference carries the nominal
GUID and exact declaration signature. Generated values also link to their
supplying module's immutable definition. Recursive references point directly to
those definitions, and comparisons use the finite identity and signature.
Shared, weak and boxed object references carry the target IID and exact
interface signature in distinct variants. Enum metadata preserves storage
width and signedness for fieldless enums and flags, and distinguishes unit,
tuple and named payloads for tagged enums.
The method types also distinguish borrowed values, borrowed text, borrowed
interfaces and exclusive owners. The native ABI version and the exact interface
identities govern call compatibility.

Local interface records hold `qualified_name: &'static str`, an
`InterfaceIdentity` containing the IID and required `&'static [u8; 32]` signature,
and a static slice of those identities. Safe construction enforces the text and
digest storage lifetimes. It does not prove handwritten records describe a real
implementation; domain admission and actual COM queries retain that responsibility.
Local readers follow no raw descriptor pointers. The compiler emits both local
and physical identities from the same resolved declarations, preserving exact
digest bytes without changing canonical encoding or the physical ABI.

The local interface chain is derived-first in declared-parent order, with shared
ancestors once and required siblings retained. A no-base interface contains only
itself; IUnknown is supplied separately by object construction. Methods remain
base-first and retain their bound supplying scopes. Each row provides
`declaring_iid` and the zero-based `declaration_ordinal` among methods written on
that interface. Look up its full signed identity in `chain` by IID. The ordinal
describes declaration order. The generated C-compatible vtable defines native slots.
Generation rejects repeated IIDs with different signatures before deduplicating
them. Full generated-chain
comparisons protect agreement with physical projection order.

Every ordinary generated module publishes a static `IDL_NAMES`. Use
`value_name(guid)` for a named value's canonical name and `interface(iid)` for a
callable interface's exact identity and canonical name. The two lookups use
separate sorted slices. A value and a reached intrinsic interface can share
UUID bytes and each remain available through its own lookup. A lookup returns
`None` when the ID is absent. The tables start from the module's
local declarations and follow their reflected types, including inherited
signatures. An interface reference adds the target's identity without loading
its methods. A plain closed reexport is a public Rust binding and appears in
the catalog when a local declaration reaches it. Use its defining module's
catalog for an unused reexport.

`InterfaceAbi::IDL_INTERFACE.names` points to the module's table. Use
`InterfaceAbi::IDL_INTERFACE.value(guid)` to inspect a value definition reached
from that interface. Each root retains the selected Rust path, so two roots
can share a GUID and canonical name while referring to different generated
Rust projections. A standalone `Value::IDL_TYPE` can follow its nested
definitions. The finite interface descriptions use GUID lookup so an inherited
interface does not add Rust dependencies for another module's private values.
Within one generated Rust output, each interface stores ordered slices of
references to static method and value records. Inherited methods share records
from the same supplying interface projection, and value definitions share records
when both the bound declaration and selected Rust path match. Each interface
keeps its own reachable values and method order. Source maps associate reflected
fields and methods with their defining IDL and each interface's list with that
interface. Use `methods.iter().copied()` or `values.iter().copied()` to iterate
over the record references directly.

The SDK can compile a saved class schema from those same definitions. The
canonical bytes contain a domain prefix, a big-endian definition count and
the class's nominal GUID and fields, followed by the reachable named
definitions in canonical UUID byte order. They preserve field order,
primitive widths, enum cases and exact callable interface identities. The
saved GUID is UUIDv5 using the class nominal GUID as the namespace and
the schema's SHA-256 digest as the name. A bound `ComOption<T>` and Rust
`Option<T>` encode the same saved payload descriptor. The result types share
that rule for both payloads. The private compiler
copy of the schema allows at most 256 distinct named definitions, 64 levels of
inline type nesting and one MiB of canonical bytes. Independently signed
suppliers of the same definition consume one canonical entry when their bytes
agree. Compilation separately caps the number of supplying definitions whose
signatures must be checked at 4,096.

Native schema admission applies the same bounds to the canonical bytes.
It checks the record and type tags, integer encodings, the uniqueness of member
names in each record and enum, and the sorted table
of reachable named definitions. A named reference can point to a recursive
definition in that table. Missing, duplicated, or unused definitions,
trailing bytes, and a mismatched saved GUID fail admission.

The SDK's scoped object reader checks a fixed array's length before decoding
any elements. It builds directly into the array and drops the initialized
prefix if an element fails. Vectors acquire elements in order with fallible
storage. Object fields use typed shared and boxed owners or a weak assignment
slot. The Rust stream field implementation accepts only interfaces that can
be acquired from the Local `IUnknown` available to the reader.

Generated NCIDL records and tagged enums read each declared field through the
same stream trait. The object stream requires exactly the declared record fields
even when a standalone value decoder permits defaults. A value containing a
weak field has a generated stream representation that uses `WeakSlot` at that
field. Nested sequences and closed generics use the same representation rules.
The generator selects the projected Rust type from the bound declaration, and
retains its original NCIDL identity in the schema. A value reaching a non-Local
COM field retains its ordinary value and callable bindings.

For a generated `Selection` record containing a weak field, a persisted Rust
class can declare its field as `SavedSelection` using the generated lookup.
The type of that field contains the actual `WeakSlot` used during restoration.

```rust,ignore
use neocogi_com_sdk::persistence::__NcWeakField;
type SavedSelection = <Selection as __NcWeakField>::Field;
```

On a concrete Rust class, `#[com_object]` generates the paired
`Persisted::write` and `Persisted::read` methods in declaration order.
`IPersistable::write` calls the same writer. Use `persist = false` for an
ordinary live object with neither operation.
The macro derives the saved GUID from the Rust class name and the declared
fields. Use `persist = "example.Panel"` for an explicit stable name. Mark
runtime-only fields with `#[com_persist(skip)]`. Fields whose presence depends
on build flags must be skipped so the saved field list stays stable.

The declaring Rust crate may use `#[derive(Persisted)]` on a concrete
struct or enum inside a class. Its saved members and all cases participate
in the schema. A Rust alias resolves to its underlying implementation.
Ordinary Rust enums use declaration-order variants, including unit cases.
NCIDL records, tagged cases, numeric enums and flags already have their own
generated implementations. A derived Rust declaration never claims a signed
NCIDL definition. The generated reader follows the
[construction contract](COM_OBJECT_CONSTRUCTION.md).

The host's persistence context admits current classes and explicit load aliases
through the same receiver-free constructor table. Static provider imports
check every entry before publishing the batch. The declared schema includes
the signed interface of an optional owning field, even when its value is
absent. A present owner contributes its actual concrete class to the saved
table. Unused registered classes, weak fields and historical aliases add no
types. The completed document places the sorted table first. See the
[graph persistence contract](../../crates/host/PERSISTENCE.md) for callback
order during traversal and serialization in every format.

For example, a tool reading `fn set_value(&mut self, value: u32)` finds a mutable
method with a `Value(Scalar(ScalarType::U32))` parameter and a unit result. It can
inspect the contract without acquiring an object or calling the method.

Generated IDL records are Rust-side static data inside their defining binary.
Applications can define explicit COM interfaces to copy the metadata they need
across a component boundary. Such interfaces own their data format and validation;
Rust references and private implementation pointers do not cross COM.

## Exclusive object transfers

`ComBox<T>` is a compiler-defined exclusive owner for a closed object contract.
Factory results transfer the sole owner. Container parameters consume it.
A container can return a borrow of a child field:

```rust,ignore
interface IContainer {
    fn insert(&mut self, child: ComBox<IWidget>);
    fn child(&self, index: u32) -> ComOption<&IWidget>;
}

interface Widgets {
    fn button(&self) -> ComBox<Button>;
}
```

Owning and borrowed positions have distinct canonical fingerprints and inspection
passing modes. A boxed input moves just as a by-value Rust argument does. The
caller and implementation take the same parameters in declaration order. The implementation
can store or drop a box, forward it through an ordinary call, or transfer it
through a declared owned result. The declared return type determines status
projection. Use `&T` to pass shared services by borrow.

Generated boxed inputs and results move the exact table selected by the sender.
Only an explicit checked raw import validates the incoming identity and selects
the allocating module's vtable for that interface. For the native transfer rules see
[by-value boxed arguments](../abi.md#by-value-boxed-arguments).

Methods may combine boxes with writable output slices and copied results.
Callers reserve output storage before dispatch. Check the actual extent of
each region. Each copied output and return must support allocation-free
inline conversion, including every possible active case. See [prepared output completion](COM_OUTPUT_COMPLETION.md).

The signed interface marker `I` supplies the threading requirements for
`ComBox<I>`, `ComArc<I>`, `ComWeak<I>`, `ComRef<'a, I>` and `ComMut<'a, I>`.
See the [ABI threading table](../abi.md#threading-capabilities) for the `Send`
and `Sync` bounds that each handle applies to `I`.

## Interpreting generated names

| Generated spelling | What it represents | How to interpret it |
| --- | --- | --- |
| Cargo `nc_contract_<hex>` | Exact dotted logical IDL module name | Strip the prefix, decode hex pairs, read UTF-8; dots, underscores and case survive. |
| `__nc_dependencies::module_<UUIDhex>` | Build-generated typed route to a transitive owner | The existing logical module UUID names the alias; generated comments retain the module name. This re-exports its Rust types and does not create a runtime identity. |
| `module_<UUIDhex>.rs` and `__nc_idl_module_<UUIDhex>` | Generated bindings file and its Rust module name | The suffix is the logical module UUID. Packaged crates include the stable `ncidl.include.rs` entry. |
| `NameInstance<hex>` | Nominal identity of a closed generic IDL type | Decode hex to UUID bytes only. Read the generated closed-type comment for the template and arguments; the UUID cannot recover them. |

Cargo ownership keys are never native library filenames. Specialization UUIDs
are never ABI signatures. Generated comments keep the original logical module
or closed type beside these names. Their spelling and build-sidecar schemas evolve independently of
the native ABI version. See [generated source provenance](#generated-source-provenance),
[generic name documentation](IDL_GENERIC_VALUES.md#reading-generated-specialization-names)
and [source-map lookup](../guides/IDL_SOURCE_MAPS.md).

Value persistence traverses the [COM format interfaces](SERIALIZATION_FORMATS.md).
Named records supply field names and payload enums supply case names and ordinals.
NCB remains positional; named formats may select fields independently of encoded
order. The explicit default policy retains genuinely absent fields. The value
traits use format-neutral borrowed facades, while live COM wire validation and
object reconstruction retain their separate contracts.
