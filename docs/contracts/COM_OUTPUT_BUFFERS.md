# Directional copied COM output

An output getter produces fresh values. Existing destination contents are not
inputs, and no native mutable slice is reconstructed from old foreign contents.
An actual transformation takes a readable input and a separate output. Persistence
serialization remains independent of these live COM wire records.

The implementation receives `NcOutputWriter<'_, T>`. Plain Rust callers pass
`PreparedOutput<'_, T>`. Callers of methods with a bundled root
`ComResult<_, Status>` pass `NcOutput<'_, T>`. These views remain local.
The ABI specification defines
the [raw output parameter and its argument order](../abi.md#raw-output-parameter).
`T` implements `ComInlineValue`, so its copied wire is self-contained and
carries no borrowed pointees or transferred capabilities. Dynamic strings,
vectors, and COM ownership transfers have separate boundary contracts.

## Implementation writes

`push` writes one value through the same path as `extend_from_slice`. Both
check the remaining capacity before writing. A valid typed slice can be copied
in bulk when the recursive layout proof covers every active field. This
includes booleans and layout-compatible payload enums. A payload-free case
initializes only the tag. Other layouts use the checked codec for each element.

The caller supplies a distinct writable count pointer. For nonzero capacity
it also supplies aligned, exclusively writable element storage. Empty storage
may use a null pointer. Before any fallible preparation, the generated thunk
zeros every supplied count slot. The writer tracks its fresh writes in a
private count.

Every normal return from an ordinary method initializes its declared result.
An outer bundled `ComResult<T, Status>` error initializes its tag and exact
error code, leaving all counts zero. The caller ignores the counts and all
buffer bytes on this path. Otherwise the thunk publishes private counts after
successfully encoding the result. An absent option or a data-only error still
delivers its output group. A plain thunk cannot return on a delivery failure.

## Caller storage and publication

`NcOutputBuffer<T>` owns reusable native results and, only for converted elements,
separate raw capacity. `output(offset, capacity)` immediately discards previous
results and creates a borrowed fresh-output argument without allocating. This
also applies when the view is abandoned, an earlier argument rejects, or the
caller unwinds before preparation reaches this output. Keep a separate snapshot
for rollback. Reserve capacity before implementation entry or ownership
transfer. For a plain method use `buffer.output(offset, capacity).prepare()?`.
A fallible method performs preparation inside its generated caller. Both
paths report reservation errors before native dispatch. Dropping the buffer
frees its allocations locally.

| Element proof | Growable storage | Matched call on success |
| --- | --- | --- |
| `BORROW_ABI_REPR`, such as `u32` | One allocation | Check the count. |
| Only `BORROW_MATCHED_ABI_REPR`, such as `bool` | One allocation | Check the count. Trust the producer's valid elements. |
| Neither proof, such as `ComOption<()>` | Separate raw and native storage | Check the count and decode into reserved native storage. |

Either layout proof also admits `NcOutput::from_slots` with `MaybeUninit<T>`
slots and a result count, even without the `alloc` feature. Its count remains
zero until the complete output group succeeds. For example, a caller can pass
`input.as_slice().into()` for a readable zero-offset page and a separate
`NcOutput::from_slots(0, &mut slots, &mut count)?` for fresh results.
For plain calls, apply `.prepare()?` to this view as well. This step needs
no allocation for caller-supplied slots or forwarded storage.

After success, generated callers use `PreparedOutput::acquire_from_call`.
Acquisition checks that the reported count fits the local index type and the
requested capacity. Shared storage needs no element reads. Only a differing
representation requires decoding the reported prefix at its native destination.

Acquisition consumes the preparation. Only the acquired guard can publish its
prefix. Generated callers acquire every output before publishing any. A failed
call, excessive count or unwind discards all new results, including earlier
acquisitions. Dropping or forgetting either guard keeps the visible count at
zero. Applications needing rollback retain their old results separately.

## Foreign memory obligations

Every representation used locally needs a representable region in one
allocation. Check the element count, byte multiplication and addressable
extent. A writer checks only its wire region. A caller converting layouts
checks and reserves both regions before dispatch. Neither peer applies
private byte, count or nesting limits to inline data. All elements have an
allocation-free codec and completion requires no additional reservation.

Raw callers supply aligned, exclusively writable, live capacity and a separate
live count destination. Every producer, including a handwritten table, must
supply valid active fields throughout the reported prefix on success. This
includes boolean bytes, enum tags and nested fields. Writers must stay within
capacity. Padding and inactive union payloads may remain uninitialized.
Violating the producer obligation can cause undefined behavior. Failed calls
make partially written slots unavailable.

For an explicitly imported raw proposal, use `PreparedOutput::convert_output`.
It requires initialized active fields and checks their contents. For restricted
shared layouts it walks raw fields in place, checking each tag before visiting
the selected payload. It never builds a temporary array or forms a reference to
an unchecked native element. The checks cannot establish address validity or
initialization.

## Why this direction

The old generic writable buffer represented initialized input/output values. A
getter therefore encoded dummy caller values, decoded them on the implementation,
overwrote them, and converted them back. Directional output writes fresh wire
values into caller-owned slots and preserves early admission and grouped
publication.

The output migration includes real generated thunks, owner failure injection,
malformed raw imports, excessive counts, native C, and independently compiled host/plugin checks.
Output-bearing interfaces use exact contract signatures. The current
[ABI compatibility rule](../abi.md) also requires rebuilding peers
from the same checkout; equal discovery versions alone do not establish
pre-release compatibility.

`NcOutputWriter::forward` provides untouched raw storage through a synchronous
implementation-to-implementation call, with no intermediate vector. Partial writers cannot
be forwarded. The nested caller checks the count before passing it to the
outer thunk. A nested plain call takes `writer.forward()?.prepare()?`.
The final receiver performs any necessary conversion once.

The built-in `INcBytes` and `INcString` exact-range byte-copy methods retain
their three-argument pointer protocol. They never read
old bytes, contain no restricted native elements, and are independent of the
removed generic mutable buffer. See [development ABI](../abi.md).
