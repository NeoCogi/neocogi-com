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

`push` encodes a native value directly into caller-owned wire storage. For enums,
the existing codec writes the explicit C-layout tag and selected wire payload.
Booleans remain bytes. `extend_from_slice` uses direct bulk copying only when the
recursive `BORROW_ABI_REPR` proof establishes identical layout and unrestricted bits;
otherwise it uses the same checked typed encoding as individual writes.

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
fallible. Dropping the buffer frees both allocations locally.

Allocation-free numeric callers can instead use `NcOutput::from_slots` with
`MaybeUninit<T>` slots and a result count. This requires the identity-wire proof
and preserves callers/implementations without the `alloc` feature. Its count remains
zero until the complete output group succeeds.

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

Identity element admission checks a representable destination region without a
conversion count/depth budget. Both `push` and `extend_from_slice` subsequently
copy under that same identity proof; an individual write never re-enters ordinary
inline conversion. Converted elements retain their prepaid maximum and restricted
field validators. The distinction belongs to output admission/completion and does
not relax shared recursive value-tree limits.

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
