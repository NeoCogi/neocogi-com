# COM object and interface storage

The current ABI uses **`{object, interface_vtable}`** for method views, shared
owners and retainable shared borrows. The declared slot supplies the pair's authority.
Each owning allocation contains one concrete value and its policy-specific
lifetime header.
Shared objects count strong and weak owners. A boxed allocation has
one owner and provides access for that owner's borrow lifetime.
The [current ABI specification](../abi.md) defines both ownership policies. This guide explains interface storage; its size
tables record the named historical revisions, not current allocation costs.
Interfaces add no fields to each allocation. A handle selects a static method
table and passes the original allocation address to method calls. Shared
ownership operations use the common header at that same address. Objects use no embedded interface headers or owner offsets.

The same decision and its rationale live beside `ComArc` in
[arc.rs](../../crates/core/src/arc.rs). This guide expands the contract and records
the tradeoffs so a later review can evaluate them against evidence.

## Why this direction

The original generator embedded headers through every inheritance path, so a
shared ancestor occupied many physical slots in a repeated diamond. Flattening
the graph fixed that duplication, but the first implementation accidentally
retained full inspection descriptions in ordinary dispatch and grew the deployed
binaries by 152,200 bytes. That implementation was reverted. A later replacement
separated compact vtable selection from full descriptions and used one header
per distinct interface. An intermediate experiment reduced each header to a
single vtable pointer, with an owner displacement in the static table.

Those designs still made logical interface count determine object layout. They
needed initialization of every header, offset calculation, owner recovery, and
special care for inherited calls through derived table prefixes. Rather than
implementing C++ primary-base/header-sharing rules on top of that machinery, the
current representation carries the two addresses needed for dispatch directly.

The method view and shared owner each take 16 bytes on 64-bit targets.
Changing the selected interface changes the method table pointer, while the
first word continues to identify the same allocation and shared header.

```mermaid
flowchart LR
    H["Method view: object and selected table"] --> O["Allocation: lifetime storage and one Rust value"]
    H --> V["Immutable table: exact identity and method slots"]
    V --> C["Call method with object address"]
    C --> O
    S["Shared owner: one credit on the common header"] --> H
    S --> Q["Find exact table in the object's interface tables"]
    Q --> R["Owning query retains original allocation"]
```

The original allocation address goes directly to every method and lifecycle
callback. An owning query finds an exact method table and retains the same allocation.

## Raw and safe representations

`ComRaw<T>` is a `repr(C)` record with fields in this order:

```rust,ignore
pub struct ComRaw<T: ComInterface> {
    pub object: *mut core::ffi::c_void,
    pub vtable: *const T::VTable,
}
// Raw synchronous dispatch; the caller keeps the pair alive and matched.
let status = ((*handle.vtable).set_text)(handle.object, text_wire);
```

`ComArc<T>` owns one reference to the original allocation. Clone and drop
operate on its common header.
`ComRef<'a, T>` and `ComMut<'a, T>` use the method pair to provide shared or
exclusive access within the borrow source's lifetime. A `ComBox<T>` uses the pair for
its sole owner. Each signed projection supplies its own thread permissions.

Optional interface slots use tag zero for absence and tag one for the declared
typed view. An incomplete present pair at a checked raw import
returns `NC_E_POINTER` before any metadata access or ownership operation.

Erasing a raw table type to `ComRaw<IUnknown>` preserves the selected table's
identity. It allows identity inspection through the prefix. An actual
`IUnknown` projection requires exact selection. Plugin bootstrap transfers a
complete `NcRawSharedOwner<IUnknown>` with the authored root's view. The host
checks the requested interface when binding the registration. Each acquisition
forwards the original pair and status. Erasure selects the original allocation's
IUnknown table at index zero.

The [development COM ABI contract](../abi.md) specifies this layout,
calling convention and ownership behavior. Discovery checks that baseline before
acquisition; exact interface signatures additionally select the callable contract.

## Compilation, queries, and borrowed inherited methods

The bound IDL graph determines derived-first projection order. For each
distinct IID, the first authored parent supplies the identity and the
corresponding typed vtable entry by index. Conflicting ABI signatures are
rejected before an IID is reused. Direct parent indices let a downstream
module use inherited entries without naming transitive Rust dependencies.

Typed `VtblFor<Implementation>::INTERFACE_TABLE` entries carry each exact
interface identity and the vtable implementing it for that concrete Rust type.
The generated code checks the parent marker and implementation pairing and validates
each selected entry's identity. Entries own no application value or per-object
storage. An object macro can compose independent roots in Rust. Its const
selection checks exact identities only across those already-deduplicated
roots and keeps the first occurrence in attribute order after
`IUnknown`.

Only the compact static vtable-pointer array reaches ordinary runtime
dispatch. General discovery scans the exact identities already in those tables.
The implementation places `IUnknown` at index zero. Generated interface tables
take that entry from their implementation module during construction.
Each generated `INTERFACE_CHAIN` stores exact `NcInterfaceId` values for
compile-time ancestry checks, independently of local inspection data.

Shared selection returns only a method table and leaves ownership unchanged.
An absent IID returns `NC_E_NOINTERFACE`. A matching IID with a different
signature returns `NC_E_ABI_VERSION`. A failed selector clears its table output.
A typed owned query checks the table's exact identity, retains once, and keeps
the original allocation address and operations. A support check acquires no
owner. For exclusive objects, `ComBox::query(self)`
moves the sole owner on success and returns it on failure. `query_ref(&self)`
and `query_mut(&mut self)` borrow shared and exclusive projections.
The object address identifies the allocation. The GUID and signature together
identify the interface contract.

Both typed owner query paths use one crate-private const exact-identity
predicate owned by `NcInterfaceId`. It compares the complete IID and all digest
bytes by contents, including equal bytes at different addresses. Explicit const
evaluation preserves the existing fast paths: shared query retains one owner,
while boxed query transfers its sole owner. A different digest returns false and
takes checked discovery; ancestry validation separately rejects conflicting
inherited revisions during compilation.

`ComBox::try_from_raw` checks the incoming vtable’s identity and looks up that
interface in the implementation’s table array. It keeps the implementation’s listed vtable.
Generated calls move each box by value and preserve the sender's selected table.
Rust drops the owning parameters if the thunk returns before method entry.
The unchecked raw constructor preserves the exact pair supplied by its caller.
See [checked boxed transfers](COM_RAW_CONVERSIONS.md#checked-boxed-transfers).

A first-parent wrapper borrows the physical prefix of its derived vtable for
method lookup and retains the derived pair. An owned projection selects the exact
base table through a shared query or consuming boxed selection. Derived tables
retain their separate inherited method entries.

Core storage uses exact interface casts without changing ownership.
`try_box_cast` requires genuine retained boxed storage and returns its exact table,
while the boxed owner remains borrowed. Shared typed lookup uses the corresponding
shared state's metadata. Both use slot zero for `IUnknown` and
share one private IID/full-digest search for general discovery. Callers
decide whether to retain, move or borrow a handle. These trusted operations do not
rediscover policy. Raw ABI inputs already guarantee their declared policy; checked adoption/decoding
validates presence and exact interfaces before creating typed owners. See [raw pointer conversions](COM_RAW_CONVERSIONS.md) for unsafe proofs,
owned rejection cleanup, borrowed acquisition and the two raw identity authorities.
Local shared promotion returns one Rust result, acquiring a strong owner before
lookup and releasing it on failure; no foreign callback result is being rechecked.

The Rust `IDL_INTERFACE` constant describes methods and their declaring
interfaces locally. Ordinary construction and dispatch need no schema strings. The [release-link regression](../../tests/com/integration-tests/projection_metadata.rs)
checks ordinary dispatch and explicit Rust inspection separately. The
[source metadata contract](RECURSIVE_VALUE_CONTRACT.md#com-inspection-graph)
describes the local Rust value graph and its consumers.

### Receiver access

Generated shared owners expose shared references. A shared implementation may
protect mutable fields through Rust interior mutability. Boxed implementations may
also accept exclusive target borrows. Borrowed views derive their permissions
from a live owner or borrow source.

The caller supplies a live receiver with the access required by its slot.
Given that borrow and the matching allocation layout, the SDK's owned storage
helpers project directly to `&T` or `&mut T`. Only boxed storage supports the
exclusive projection. Neither operation acquires a second borrow guard.

Generated classes wrap these references in `Ok` at `ComObject::borrow_abi_ref`
and `ComExclusiveObject::borrow_abi_mut`. Handwritten hooks must grant
every valid ordinary plain call, including inherited methods. Keep actual
access checks. A detected refusal in a plain thunk terminates the call
without returning. Where refusal is possible, declare a bundled outer
`ComResult<T, Status>`. The provider writes the normalized refusal into
the error arm, keeps every output count zero and drops transferred boxes
still in its custody. A `#[scoped]` refusal instead returns a negative
native status with no callback. Stack-backed codecs check for reentrancy
before forming a mutable reference. Their ordinary fallible slots deliver
`Err(NC_E_BUSY)` through the result pointer.

## Lifetime state machine

| Storage | Words of common header | Liveness |
| --- | --- | --- |
| `NcSharedLifetimeState` | Type information, strong count, weak count | A strong owner holds the value. Weak observers can retain allocation metadata after it is destroyed. |
| `NcBoxedLifetimeState` | Type information | The sole owner holds the value. It can move or drop only after its borrows end. |

```mermaid
stateDiagram-v2
    state Shared {
        Live --> Expired: final strong release
        Expired --> Freed: destructor finishes and final weak releases
    }
    state Boxed {
        Owned --> Borrowed: supply a target borrow
        Borrowed --> Owned: dependent borrows end
        Owned --> Freed: consume owner and destroy value
    }
```

Promotion from a shared weak acquires a strong reference before inspecting an
exact interface. It releases that reference on lookup failure. A boxed owner
is the only persistent authority over its allocation and can instead issue
scoped or receiver-bound borrows. Both headers select the implementation's exact
tables and cleanup through the same four-word metadata format. The declared
ABI position establishes which header the native pointer refers to.

## Historical storage tradeoff at the object/table migration

For a five-interface object on a 64-bit target, with `H` separately stored handles,
excluding Rust state, allocator bookkeeping and static tables:

| Representation | Object control/header bytes | Bytes per handle | Combined bytes |
| --- | ---: | ---: | ---: |
| Earlier two-pointer embedded headers | 96 | 8 | `96 + 8H` |
| Previous one-pointer embedded headers | 56 | 8 | `56 + 8H` |
| Initial object/table handles | 16 | 16 | `16 + 16H` |

Removing five headers saves 40 bytes per object; every stored handle costs 8 extra
bytes. This part breaks even at five handles. Handles **inside application state**
also grow, so complete object-size changes cannot be inferred from the control
area alone. Alignment, other allocations, handle arrays and method arguments
must be accounted separately. Safe optional handles took two words at that
revision.

The repeated-diamond fixture has sixteen contracts including IUnknown. Its
interface fields once occupied 4,096 bytes, later 256 bytes with unique two-word
headers, then 128 with one-word headers. They now occupy **zero**. Its static
contract/table set is still proportional to the unique contracts. Query work
remains linear in that set; ordinary dispatch has no lookup or owner adjustment.

The representation simplifies layout and dispatch. It does not guarantee smaller
binaries, faster queries, faster rendering or less total application memory.
Future reviews should measure handle populations, actual allocations, compiled
sections and relevant workloads before proposing another representation.

## Historical measurements

All figures below are deployed executable plus six shared libraries, excluding
assets, system libraries, and duplicate runtime link-directory copies. They are
historical measurements, not claims about current source.

| Checkpoint | Total bytes |
| --- | ---: |
| Fresh rollback baseline | 1,561,536 |
| Compact canonical two-pointer headers | 1,547,600 |
| Same headers plus separate codec optimization | 1,482,544 |
| One-pointer headers and static owner offsets (`1129d592`) | 1,479,896 |

These historical stages had not achieved the requested 1,400,000-byte
deployment target. Raw run archives are excluded from Git.

## Initial object/table measurement

The size measurements below refer to the former `libnc_com.so` runtime artifact.
The current `neocogi-com-host` implementation is an rlib linked into the final
host; these historical names do not describe a deployed host shared library.

Implementation `e428471a` was compared with a fresh build of `1129d592` at the
same workspace/output path using `rustc 1.100.0-nightly (bff8e12ff 2026-08-26)`,
full/Vulkan assembly and the min-size profile. The complete migration measures:

| Artifact | Previous headers | Object/table handles | Change |
| --- | ---: | ---: | ---: |
| `libnc_com.so` | 45,944 | 46,456 | +512 |
| `libnc_gfx.so` | 260,264 | 261,488 | +1,224 |
| `libnc_render.so` | 180,504 | 181,344 | +840 |
| `libnc_skin.so` | 221,904 | 223,144 | +1,240 |
| `libnc_ui.so` | 219,344 | 223,640 | +4,296 |
| `libnc_ui_nodes.so` | 343,824 | 347,144 | +3,320 |
| `neocogi-demo-full` | 208,112 | 221,304 | +13,192 |
| **Total bytes** | **1,479,896** | **1,504,520** | **+24,624** |

This is **1.66% growth**, and **104,520 bytes above 1,400,000**. The comparison
script's zero-growth check fails, as it should. The architectural decision accepts
that measured cost for this implementation; it does not redefine the target or
claim the size problem is solved.

Across these artifacts, `.text` grows by 19,793 bytes and `.rela.dyn` by 6,072;
`.rodata` shrinks by 1,064 and `.data.rel.ro` by 160. The executable accounts for
13,192 of the total 24,624-byte increase. These section totals locate the growth;
they do not prove a function-by-function cause. The comparison includes larger
handles throughout callers, direct object receivers, same-object query validation
and factory projection normalization. It does not isolate the cost of handle
width from those accompanying changes. The release-link test still verifies that
ordinary dispatch does not retain full inspection schemas.

The complete built-in allocations measured at `e428471a`, before weak lifetime
support and the later event-queue migration, were:

| Widget | Previous state | Current state | Previous allocation | Current allocation | Allocation change |
| --- | ---: | ---: | ---: | ---: | ---: |
| Button | 112 | 136 | 168 | 152 | -16 |
| Checkbox | 88 | 104 | 144 | 120 | -24 |
| Textbox | 184 | 200 | 240 | 216 | -24 |
| TextBlock | 72 | 80 | 120 | 96 | -24 |

All values are bytes on x86-64. State grows because it contains handles too;
object control shrinks to 16 bytes. Separate text buffers, resources, receivers,
allocator bookkeeping and external handles are excluded. The values therefore
support a specific allocation improvement, not a general application-memory claim.

Three interleaved runs of each query probe gave a **19 ns median for both builds**
after dropping each run's warmup. Remaining integer samples ranged from 18–21 ns
for the baseline and 18–20 for the candidate. These probes used the host's
`rustc 1.98.0` release profile, separately from the nightly deployment profile.
No query speedup is established; earlier measurements under different scheduling
conditions must not be compared as though they were this paired run.

Raw run archives are excluded from Git; repeat the workload before drawing
conclusions about the current implementation.

Validation passed 266 COM/core/macros/runtime/IDL tests, followed by a 31-test
runtime run adding one bootstrap regression; 85 widget/design tests; 24 offscreen
designer tests; 207 consumer tests and eight consumer doctests; and six native
deployment tests. Existing ignored cases remain recorded in the evidence.
Workspace all-targets checking, COM without default features, generated binding
consistency and the final optional-handle layout check also pass. A concurrent
Cargo build disrupted the first consumer doctest run; rerunning those doctests
alone passed without a source change. Cargo cleanup before the implementation
commit removed 16.6 GiB, and cleanup after it completed.

## Follow-up: avoidable code duplication

The 1,504,520-byte result above was a real regression. It was premature to treat
all of it as a cost of larger handles. A follow-up traced generated machine code
and tested changes independently, retaining the object/table ABI and its checks.

**Typed query duplication.** `ComArc<T>::query<U>` combined interface-specific
constants with query execution, exact identity validation, same-object validation,
and release on rejected ownership transfers. That made the common algorithm part
of generic callers. The implementation now supplies the source pair and requested
identity to one non-generic checked query body. Typed queries, discovered-interface
checks and factory activation reuse it. The type, lifetime, and threading contracts
of application handles remain unchanged; no application state becomes untyped.

**Generated object query duplication.** Removing object headers moved interface
lookup to static vtable-pointer arrays. Each concrete object's query implementation
then embedded its own table address. Those different constants prevented the
compiler from merging otherwise similar query bodies. In the executable's linker
map, generated object queries went from two merged functions totalling 186 bytes
to fifteen functions totalling 1,770 bytes. The generator emits small
adapters supplying ownership operations and tables to one common body.
The adapters total 495 bytes and the shared body 181. That body knows no concrete
Rust type or field offsets; the generated adapter remains responsible for layout.

```mermaid
flowchart TB
    T["Typed or discovered query: source pair and requested identity"] --> C["One checked query body"]
    C --> A["Object-specific adapter: retain operation and static tables"]
    A --> Q["One object query body: lookup, retain, publish"]
    Q --> C
    C --> R["Validated owned pair, or rejection with cleanup"]
```

Text equivalent: caller-side ownership validation and object-side interface lookup
are two separate operations. Each has one shared implementation; small typed
adapters supply the information that varies. `inline(never)` keeps those deliberate
boundaries from expanding back into every caller in this size-oriented build.

The independent full/Vulkan/min-size experiments used the same compiler, workspace
and deployment path:

| Change from the initial object/table build | Total bytes | Reduction |
| --- | ---: | ---: |
| Initial object/table ABI | 1,504,520 | — |
| Share typed handle query body only | 1,496,280 | 8,240 |
| Share generated object query body only | 1,498,136 | 6,384 |
| Both changes | 1,489,912 | 14,608 |
| Also reuse checked query for discovery and activation | **1,489,768** | **14,752** |

The combined effects are measured directly, not obtained by adding isolated
savings. Across the seven artifacts `.text` shrinks by 14,765 bytes; `.rela.dyn`,
`.rodata`, and `.data.rel.ro` are unchanged by these query changes. Alignment and
other ELF details explain why the file reduction differs from `.text` alone.

| Artifact | Before follow-up | After follow-up | Change |
| --- | ---: | ---: | ---: |
| `libnc_com.so` | 46,456 | 46,376 | -80 |
| `libnc_gfx.so` | 261,488 | 260,160 | -1,328 |
| `libnc_render.so` | 181,344 | 180,608 | -736 |
| `libnc_skin.so` | 223,144 | 222,456 | -688 |
| `libnc_ui.so` | 223,640 | 221,096 | -2,544 |
| `libnc_ui_nodes.so` | 347,144 | 341,688 | -5,456 |
| `neocogi-demo-full` | 221,304 | 217,384 | -3,920 |
| **Total** | **1,504,520** | **1,489,768** | **-14,752** |

This recovers about 60% of the original increase. It remains **9,872 bytes above**
the 1,479,896-byte thin-handle build and **89,768 above** the 1,400,000-byte target.
The remaining section differences versus that thin-handle build include 5,028 more
bytes of machine code and 6,072 more bytes of dynamic relocation records, offset
partly by smaller constant sections. They do not establish that all remaining
growth is unavoidable.

The largest executable function, `app::create`, grew from 42,005 to 50,347 bytes
in the ABI migration and is now 49,184 bytes. This function includes inlined
construction and handle operations. Its size locates an area for further study;
the map alone does not attribute every added instruction to handle copying.
The thin-handle map came from a detached checkout and reproduced the executable's
file and `.text` sizes. Its binary hash differed, so it is used for symbol-level
attribution only. Full deployment deltas above use the original captures at the
same workspace path. The new ABI correctly rejected the old plugin descriptions
when the current packaging tool reached inspection; that experiment did not
replace the staged deployment.

### Separate linker experiment: packed relative relocations

The measured binaries contained 81,360 bytes in `.rela.dyn`. Many entries told
the loader how to adjust addresses in static tables. This on-disk loader metadata
was separate from the two-word shared owner at that revision.

Appending `-Wl,-z,pack-relative-relocs` at link time reduces the total to
**1,415,448 bytes**, another **74,320-byte reduction** from the fixed query build.
The aggregate `.text` size remains exactly 1,188,268 bytes. `.rela.dyn` falls to
5,184 bytes and a compact `.relr.dyn` occupies 824 bytes. All six plugin descriptions
were successfully inspected during packaging on the current glibc 2.39 host.
This experiment did not run a rendered application session.

**This flag is not enabled in the committed preset.** It requires a loader that
supports RELR: glibc added support in 2.36, and the linker adds an explicit
`GLIBC_ABI_DT_RELR` dependency. See the [GNU linker option](https://sourceware.org/binutils/docs/ld.html)
and [glibc support announcement](https://sourceware.org/pipermail/glibc-cvs/2022q2/078146.html).
That deployment requirement should be made explicit when adopting the flag.
Packing would also benefit the old ABI; it is a separate linker improvement,
not evidence that wider handles reduce code size. Even this experimental result
remains 15,448 bytes above 1,400,000.

The implementation is commit `4101e288`. It passed 267 COM/core/macros/runtime/IDL
tests, 85 widget/design tests, 24 offscreen designer tests, workspace all-targets
checking and COM without default features. The suites retain wrong-object and
wrong-contract rejection, malformed-pair checks, exact ownership accounting,
diamond queries, native C calls, dynamic factory loading and metadata isolation.

**Measured speed cost.** Three interleaved runs of the host release query probe
show a median increase from **19 to 30 ns** per raw query plus release. Remaining
samples after warmup span 18–23 ns before and 29–32 after. This probe directly
calls the object's raw query slot and bypasses typed handle validation. Sharing
the generated object query is therefore a size/performance tradeoff in this
workload, not a free optimization. No application frame-time measurement was made.
The code-size result must be assessed with this slowdown visible.

A separate Cargo Bloat/disassembly investigation attributed the remaining
9,872-byte increase. Its broad acquisition-outlining experiment increased text
by 2,356 bytes and was reverted; this is not a blanket recommendation to outline.

## Verification and reproduction

Tests cover all query pairs in a repeated diamond, exact contracts, one final
destruction, shared and exclusive target borrows, aligned generic state, inherited calls,
rejection of malformed pairs at checked raw imports, transferred results and cleanup.
Native C tests exercise by-value borrowed pairs, owned result pairs and lifecycle
calls. Dynamic plugin fixtures exercise discovery, factory binding and acquisition.
Compile-fail tests retain unsafe-interface, lifetime and threading requirements.

Use the same workspace path, compiler, profile and features for size comparisons.
Reproduce historical deployment totals using their recorded revision, toolchain
and application workload; the workflow at `531e1416` includes its original
assembly command. Current SDK builds use [plain Cargo](../guides/COM_NATIVE.md)
and include this shared ownership probe:

```sh
cargo run --offline --release -p neocogi-com-tests --example query_cost
```

The probe reports typed same-interface and cross-interface queries, support
checks for missing and stale identities, clone, and weak promotion. Successful
acquisitions each drop the acquired owner. Each tab-separated row reports the
operation, sample index, iteration count, and elapsed nanoseconds. Interleave
baseline and candidate runs and discard sample zero for each operation. Save
logs and binaries outside `target` before Cargo cleanup.

## Shared weak lifetimes

Shared objects use strong and weak reference counts. Boxed objects have
one owner. The [ABI specification](../abi.md#weak-lifetime-references)
defines shared weak promotion and storage retention.

Method views and shared strong handles take two words each. A weak handle
takes one. Generated allocations keep the shared or boxed COM header.
One immutable class descriptor supplies value destruction, implementation-local
storage cleanup and canonical method tables. Construction and the ABI slot
establish the ownership policy. All facets of an allocation share the same
common header and lifetime engine. Their identity-only prefixes select method behavior.

The shared header adds one class pointer relative to the former Arc header.
The shared weak handle saves one pointer. Concrete value alignment can
introduce padding. The interface count still adds no per-object fields.
ABI v4 derives access from ownership and borrows.
Final strong release destroys the value and its resources, while weak owners keep
only the allocation capacity and class metadata alive. Objects always start from
initialized values; no cyclic constructor or rollback protocol exists. Exact
promotion semantics are specified in [development ABI](../abi.md#weak-lifetime-references).

A historical matched full/Vulkan comparison reduced deployment from 1,536,440 to 1,505,688 bytes: 30,752 fewer bytes (2.00%).
Instruction/table/relocation changes and allocation-header costs remain distinct
from process memory. Historical tables above remain measurements of their
named revisions; none promises that one-pointer weak handles recover the older
1.3–1.4 MB target.
