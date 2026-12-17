# Directional copied COM output

An output getter produces fresh values. Existing destination contents are not
inputs, and no native mutable slice is reconstructed from old foreign contents.
An actual transformation takes a readable input and a separate output. Persistence
serialization remains independent of these live COM wire records.

The implementation receives `NcOutputWriter<'_, T>`, and generated wrappers take
`NcOutput<'_, T>`. Both are local Rust views. The ABI specification defines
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
may use a null pointer. When the generated thunk reaches this argument, it
zeros `written` and checks capacity. An earlier rejection can leave this
count untouched. The writer tracks its fresh writes in a private count.

On native failure after zeroing, `written` stays zero and the ordinary result
slot stays untouched. The `Err` arm of an outer `ComResult<T, Status>` also leaves `written` zero
and initializes only the tag and error payload. The caller ignores any partially written buffer
contents. On success, after any required result encoding, the thunk
publishes the private count and any ordinary result.

## Caller storage and publication

`NcOutputBuffer<T>` owns reusable native results and, only for converted elements,
separate raw capacity. `output(offset, capacity)` immediately discards previous
results and creates a borrowed fresh-output argument without allocating. This
also applies when the view is abandoned, an earlier argument rejects, or the
caller unwinds before preparation reaches this output. Keep a separate snapshot
for rollback. Generated preparation admits the complete possible shape and
reserves capacity before implementation entry or ownership transfer. Reservations are
fallible. Dropping the buffer frees its allocations locally.

| Element proof | Growable storage | Successful prefix |
| --- | --- | --- |
| `BORROW_ABI_REPR`, such as `u32` | One allocation | Check the count. |
| Only `BORROW_MATCHED_ABI_REPR`, such as `bool` | One allocation | Check the count and validate restricted fields in place. |
| Neither proof, such as `ComOption<()>` | Separate raw and native storage | Check the count and decode into reserved native storage. |

Either layout proof also admits `NcOutput::from_slots` with `MaybeUninit<T>`
slots and a result count, even without the `alloc` feature. Its count remains
zero until the complete output group succeeds. For example, a caller can pass
`input.as_slice().into()` for a readable zero-offset page and a separate
`NcOutput::from_slots(0, &mut slots, &mut count)?` for fresh results.

After success, acquisition checks the reported count against requested capacity,
then validates every active tag, boolean byte, and nested field. Only the reported
prefix is read. Native results remain private through the exclusive call borrow.
Generated callers acquire every output before publishing any. Rejecting,
malformed, or unwinding calls discard every new result, including an earlier
buffer acquired before a later buffer failed. There is no old-value rollback:
an application needing it retains the old state separately until the new result
is complete.

Converting a prepared output consumes it. Only the resulting acquired output
can publish its prefix. Dropping or forgetting either value keeps the visible
count at zero. Caller-side allocation and resource checks precede dispatch.
Malformed successful output yields a validation error and discards the new results.

## Foreign memory obligations

Unrestricted elements require a representable destination region without a
conversion count/depth budget. Both validation in place and conversion prepay
the maximum cost of the entire capacity. In-place validation visits raw fields
recursively, checking each tag before inspecting the selected payload. It never
builds a temporary array or forms a reference to an unchecked native element.

Raw callers supply aligned, exclusively writable, live capacity and a separate
live count destination. Raw successful implementations initialize all active fields in
the reported prefix and never write beyond capacity. Padding and inactive union
payloads need not be initialized. Content validation rejects malformed restricted
bits, but cannot prove arbitrary address readability or a lying implementation's
initialization promise. Failed calls make partially written slots unavailable.

## Why this direction

The old generic writable buffer represented initialized input/output values. A
getter therefore encoded dummy caller values, decoded them on the implementation,
overwrote them, and converted them back. Directional output writes fresh wire
values into caller-owned slots and preserves early admission and grouped
publication.

The output migration includes real generated thunks, owner failure injection,
malformed outputs, native C, and independently compiled host/plugin checks.
Output-bearing interfaces use exact contract signatures. The current
[ABI compatibility rule](../abi.md) also requires rebuilding peers
from the same checkout; equal discovery versions alone do not establish
pre-release compatibility.

`NcOutputWriter::forward` provides untouched raw storage through a synchronous
implementation-to-implementation call, with no intermediate vector. Partial writers cannot
be forwarded. The nested caller validates every reported element before its
count reaches the outer thunk.

The built-in `INcBytes` and `INcString` exact-range byte-copy methods retain
their three-argument pointer protocol. They never read
old bytes, contain no restricted native elements, and are independent of the
removed generic mutable buffer. See [development ABI](../abi.md).
