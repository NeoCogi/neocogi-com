# Prepared output completion for COM calls

Generated callers prepare copied output buffers before native dispatch. They
publish the results together after acquiring the declared result and every
output buffer.

A method can declare `ComResult<T, Status>` to report preparation, writer
and completion failures. A plain method promises success. Its provider must
handle writer errors locally, and a generated caller panics if it cannot
deliver the promised result. A successful call can publish an empty prefix.

## Example

<!-- checked-example: output-results -->
```ncidl
interface IItem {}
interface IContainer {
    fn accept(&mut self, item: ComBox<IItem>, flags: &mut [bool]) -> ComResult<(), Status>;
    fn words(&self, output: &mut [u64]) -> ComResult<u32, Status>;
}
```

Both methods declare recoverable failures. The first returns a tagged unit
on success, and the second returns a tagged count. See the
[method result rules](../abi.md#explicit-method-results) for plain methods.
The Rust implementation of `accept` receives the box by value.

```rust,ignore
fn accept(
    &mut self,
    item: ComBox<IItemAbi>,
    mut flags: NcOutputWriter<'_, bool>,
) -> ComResult<(), NcStatus> {
    ComResult::from_fn(|| {
        self.prepare_insertion()?;
        for _ in 0..flags.capacity() {
            flags.push(true)?;
        }
        self.item = Some(item);
        Ok(())
    })
}
```

The caller owns `NcOutputBuffer<bool>` and passes `flags.output(0, count)`.
Acquiring that output view immediately discards old buffer results while
retaining the one allocation shared by the raw and native views of booleans.
Each buffer has its own initialized-prefix
count pointer. If `prepare_insertion()` fails, Rust drops the implementation-local
`item`. An implementation that stores the item before a later error retains ownership.

## Ordering and publication

```mermaid
sequenceDiagram
    participant C as Generated caller
    participant T as Generated implementation thunk
    participant P as Implementation
    C->>C: Acquire output views; discard every previous result
    C->>C: Admit maximum output cost and reserve the required storage
    C->>T: Move boxed pairs by value and provide raw output storage
    T->>T: Own the moved boxes, check copied arguments, and borrow the receiver
    T->>P: Invoke with typed owners and output writers
    P-->>T: Return success
    T->>T: Encode result and publish initialized-prefix counts
    T-->>C: Success
    C->>C: Acquire result, check each count and convert differing layouts
    C->>C: Publish all results together
```

A prepared output provides its wire storage to the call. After success,
`PreparedOutput::acquire_from_call(self)` bounds the reported count against
the requested capacity. It returns an `AcquiredOutput` that alone can
`publish(self)`. Generated wrappers acquire all outputs before publishing any,
including when the returned optional owner is absent. Converted elements
occupy spare native capacity. The visible length or forwarded count stays
zero through errors, unwinding, and dropping or forgetting an acquired guard.
A retry prepares a fresh output using the same destination and allocation.
Unused capacity may remain uninitialized.
The implementation may have modified raw bytes on failure, but neither safe callers nor
raw callers may interpret those bytes as results after a failed status.

Implementations write directly into the caller's wire storage and guarantee
valid active elements in the successful prefix. With matching layouts, the
caller can publish booleans, records and enums without scanning their bytes.
For a different representation, the final caller decodes from separate raw
storage into reserved native capacity. Explicit raw proposals instead use
`PreparedOutput::convert_output`, which also checks restricted fields when
the layout matches.

`NcOutput::from_slots` accepts matching layouts for allocation-free stack storage.
`NcOutputWriter::forward` permits allocation-free synchronous implementation delegation
through the same raw slots. The delegating wrapper reuses the writer's capacity
admission. The nested thunk admits the capacity at its own boundary, and the
nested wrapper checks the count before updating the outer thunk's private
count. The outer call publishes its count only after complete acquisition.

## Maximum output cost

A valid implementation can select the most expensive enum alternative:

```rust,ignore
struct Details { flags: [bool; 2] }
enum Choice { Idle, Filled(Details) }
```

`Idle` visits one value; `Filled` visits five. With the default 1,000,000-value
limit, an output capacity of 200,001 is rejected before dispatch even
if the implementation would have returned only cheap `Idle` elements. There
are no incoming output elements whose actual contents could justify admission.

| Position | Preparation rule |
| --- | --- |
| Restricted or converted output | Finite allocation-free element maximum. Maximum depth and the capacity-scaled logical cost, native bytes and wire bytes must fit before invocation. |
| Unrestricted output | Recursive `BORROW_ABI_REPR` proof, representable region and pre-reserved native capacity. |
| Readable input | Matched calls borrow producer-valid, layout-compatible elements after extent admission. Layout conversion applies the actual-input resource limits. |
| Copied scalar or aggregate return | Actual-value budget applied during result conversion. |

Fresh caller preparation checks the capacity against the applicable element maximum
and reserves storage before dispatch. Implementation thunks also check admission
before invoking the implementation. Each side checks the sizes for its own
compiler. The per-buffer limits are 8 MiB of element storage, 1,000,000 visited
values, and depth 64. Checked multiplication rejects overflow. Empty output
capacities consume no element work.

`MAX_COST` is an unsafe codec promise about capacity admission. It keeps
prepaid conversion free of later allocation or budget failures. Checked raw
imports still require valid booleans and tags. On matched calls the signed
producer obligation and layout proof allow direct publication after the
count check.

## Errors and ownership

Allocation failure during preparation returns `NC_E_OUT_OF_MEMORY`. Bounds
failure returns `NC_E_OUT_OF_RANGE`. When preparation fails, the caller wrapper
drops owners still in its locals. If the thunk rejects the call, Rust drops
its owning parameters. Once the implementation receives the boxes, Rust manages them
according to the implementation's moves.

A negative native status leaves output storage unread. On native success,
the `Err` arm of an outer `ComResult<T, Status>` delivers only its status
payload. The caller skips all buffers even if a writer touched the storage.
Other enums, including `ComResult<T, u32>`, can publish buffers in either case.

For a plain result or the `Ok` arm, the wrapper takes any transferred owner
before checking buffer counts. An optional owner result writes a tag for absence
or a tag and an owning pair carrying
the strong credit. The caller completes companion buffers in either case.
Other result representations use their declared decoders. If a later buffer
fails, any result still local to the wrapper drops and every buffer remains
unpublished. See [by-value boxed arguments](../abi.md#by-value-boxed-arguments)
for the full input contract and [directional output](COM_OUTPUT_BUFFERS.md) for
the storage protocol.

## Regression evidence

[Output primitive tests](../../tests/com/integration-tests/output_buffers.rs)
cover uninitialized/short prefixes, bad tags and nested booleans, count/pointer
shape, resource admission, allocation failure, reuse, and grouped publication.
[Generated-call tests](../../tests/com/integration-tests/output_completion.rs)
run the [shared fixture](../../tests/com/integration-tests/support/output_completion_fixture.rs)
through two independently [compiled IDL paths](../../crates/idl/tests/output_completion.rs).
The fixture exercises discarding previous results, caller-side preparation
failures, destruction of moved owners, output completion with allocation
disabled, maximum-cost rejection, and excessive reported counts.
[Core tests](../../crates/core/src/output.rs) count visits to valid restricted
elements on the matched and checked paths.

[`boxed_return_drops_on_late_output_error`](../../tests/com/integration-tests/support/output_completion_fixture.rs)
passes an input box that the implementation stores, then acquires a separate boxed
return. An excessive count for the boolean buffer leaves the earlier numeric
stack prefix unpublished and destroys the returned box once. The stored input
remains live until the receiver drops. The successful control checks both
short prefixes and the exact returned object. When the same call proposes a
wrong-interface raw box and an excessive count, the raw adapter rejects
publication with `NC_E_NOINTERFACE`.
Both prefixes remain unpublished and the rejected box is destroyed through
its own allocation's boxed backing.

[Output.lean](../../proof/ComProof/Output.lean) proves that a matched shared prefix
needs only the count bound. It also checks group publication, the first
failing checked element and buffer, and the private count
for a single forwarded output. It records the cleanup obligation for transferred boxed, strong shared, and
weak shared returns. Negative status leaves the entire out slot unread. The
absent enum case carries no cleanup. The raw import proofs cover rejection
before a typed owner can be constructed.
[SharedCustody.lean](../../proof/ComProof/SharedCustody.lean) composes the typed
shared result with grouped completion and one count decrement at the original
object on late failure. Present success supplies a typed pair and a transferred
credit. Optional absence leaves no owner to release even if a companion buffer
fails. An implementation that rejects a raw proposal settles that proposal before
returning failure to the generated caller. Other allocations keep their states
during the count step. Callback execution and implementation destructor effects remain
native behavior.
Weak value transport follows the
[weak result contract](../abi.md#shared-weak-result-and-value-transport).
The model assumes valid raw storage and takes codec outcomes as inputs.
The generated Rust tests observe actual returned-owner settlement through
[`boxed_return_drops_on_late_output_error`](../../tests/com/integration-tests/support/output_completion_fixture.rs),
[`unit_calls_and_malformed_storage`](../../crates/idl/tests/fixtures/unit_values.rs), and
[`returned_weak_owner_drops_on_late_output_error`](../../crates/idl/tests/fixtures/weak_shared.rs).

[Native C](../../tests/com/integration-tests/fixtures/native-c-abi/native/caller.c)
uses independent output signatures and raw storage. The
[matched C input calls](../../tests/com/integration-tests/fixtures/native-c-abi/native/arrays.c)
borrow valid elements at the original address. Explicit raw import regressions
reject malformed values. Transformations supply explicit input plus separate output. See
[output ownership regressions](../../tests/com/integration-tests/output_completion.rs)
for executed behavior checks.
