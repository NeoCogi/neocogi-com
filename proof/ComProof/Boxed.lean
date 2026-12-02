import ComProof.Borrow

/-!
# Unique boxed ownership

One machine follows a single allocation identity. The owner has one holding
thread, and all value access depends on its Rust borrow tree. Retained raw bits
and a previous owner cannot add transitions. In particular there is no callable
boxed weak token.

The destroy step represents one logical destruction and reclamation. The
allocating provider still has to implement both effects with valid pointers.

## Rust correspondence

`ComBox` in `crates/core/src/boxed.rs` is the sole owner. For an ordinary safe
caller, `as_com_ref`, `as_com_mut`, `query_ref`, and `query_mut` tie the returned
reference to the owner. The borrow checker prevents moving it into `into_raw`, a
consuming `query` or `upcast`, or `drop` while a dependent borrow is still in use.

The COM test
`abi_container_transfer_and_removal_preserve_exclusive_ownership` in
`tests/com/integration-tests/exclusive_com.rs` uses the returned reference after native
return and checks destruction when the container removes the child.

The signed interface determines the `Send` and `Sync` implementations of
`ComBox`. A move to another thread requires Send, including when destruction
will run there. The model records the change of holder in `.transfer`.
Consuming interface selection also moves the same token and may narrow its mode.
The idle-owner and narrowing checks are modeled separately. `Wire.lean` models
checked conversion after an ABI transfer. The generated thunk handles the
conversion and cleanup of each by-value input independently.
-/

namespace ComProof.Boxed

open Borrow

/-- One live owner with its borrows, or a terminal allocation identity. -/
inductive State where
  | owned (holder : Nat) (borrowState : Borrow.State)
  | destroyed

/-- Idle owner with no observed callback entries. -/
def State.ownedStart (holder : Nat) : State :=
  .owned holder Borrow.State.start

/-- Transfer moves the unique owner without changing the allocation identity. -/
inductive Action where
  | borrow (event : Event)
  | transfer (destination : Nat)
  | destroy

/-- Moves and drops change the holder or consume ownership, unlike an event
inside the borrow tree. -/
def Action.changesOwner : Action → Bool
  | .borrow _ => false
  | .transfer _ | .destroy => true

/-- Ownership cannot be transferred or consumed while a borrow is outstanding.
A move across threads requires Send evidence from this Rust owning handle.
A same-thread move needs only an idle tree. -/
inductive Step (context : CheckedResults) (ownerMode : Threading) (root : Place) :
    State → Action → State → Prop where
  | borrow : Borrow.Step context .exclusive root ownerMode before event after →
      Step context ownerMode root (.owned holder before) (.borrow event) (.owned holder after)
  | transfer : (holder = destination ∨ ownerMode.send = true) →
      Step context ownerMode root (.owned holder ⟨.idle, progress⟩) (.transfer destination)
        (.owned destination ⟨.idle, progress⟩)
  | destroy : Step context ownerMode root (.owned holder ⟨.idle, progress⟩) .destroy .destroyed

/-- Moves and drops require that all owner-dependent borrows end, including
read-only borrows of separately allocated child fields. The `.idle` check is a
premise of the model's move and destroy rules. The Rust implementation uses
consuming ownership and borrowed types, with no per-owner borrow counter. -/
theorem owner_action_requires_idle (step : Step context ownerMode root (.owned holder borrowState) action next)
    (ownerAction : action.changesOwner = true) : borrowState.borrows = .idle := by
  cases step with
  | borrow => cases ownerAction
  | transfer => rfl
  | destroy => rfl

/-- A freed identity cannot be reused or destroyed again. Any new allocation
that happens to occupy the same address needs a separate identity. In Rust,
`ComBox::drop` delegates to `NcBoxedLifetimeState::release` in
`crates/core/src/lifetime.rs`. The model assumes that the real provider runs
the destructor and deallocates exactly once for the transferred token. -/
theorem destroyed_is_terminal : ¬ Step context ownerMode root .destroyed action next := by
  intro step
  cases step

/-- Execution starts from a freshly initialized, uniquely owned value. Each
trace observes one static mode. A successful `ComBox::query` or
`ComBox::upcast` supplies the target's mode for subsequent operations. -/
inductive Reachable (context : CheckedResults) (ownerMode : Threading) (root : Place) (creator : Nat) :
    State → Prop where
  | publish : Reachable context ownerMode root creator (.ownedStart creator)
  | next : Reachable context ownerMode root creator before → Step context ownerMode root before action after →
      Reachable context ownerMode root creator after

/-- Every reachable boxed allocation retains valid authority and borrow modes.
Transfers and destruction require an idle tree. Raw callers establish borrow
provenance before the transition. -/
theorem reachable_borrows_valid
    (reach : Reachable context ownerMode root creator state) :
    match state with
    | .destroyed => True
    | .owned _ borrowState => Valid context .exclusive root ownerMode borrowState.borrows := by
  induction reach with
  | publish => exact .idle
  | next _ step ih =>
      cases step with
      | borrow change => exact change.preserves ih
      | transfer => exact .idle
      | destroy => trivial

/-- Every reachable whole-value writer excludes all other usable claims. -/
theorem reachable_writer_is_alone
    (reach : Reachable context ownerMode root creator (.owned holder borrowState))
    (writer : (.exclusive, target) ∈ claims .exclusive root borrowState.borrows) :
    claims .exclusive root borrowState.borrows = [(.exclusive, target)] :=
  writer_is_only_claim (reachable_borrows_valid reach) writer

/-- During a thunk's rejected entry, a successfully converted box or an original boxed
rejection token still owes one drop. The producer supplies genuine transfer
and idle-owner authority for each complete input. -/
private def rejectedEntryOwner : Wire.ResultCompletion → Option Wire.PresentPair
  | .accepted (some (.owned (.boxed owner))) => some owner
  | .rejected _ (some (.boxed owner)) => some owner
  | _ => none

/-- All by-value inputs are converted independently before early return from
the generated thunk. An error in one slot cannot skip custody in another. -/
def rejectedEntryCleanup (tables : Wire.TableLookup) (inputs : List (Wire.Identity × Wire.RawPair)) :
    List Wire.PresentPair :=
  inputs.filterMap fun (expected, raw) => rejectedEntryOwner (Wire.tryBoxFromRaw tables expected raw)

/-- Neither half-null input owes a box. With another complete box, either
parameter order leaves one drop at the genuine original allocation. This
covers both failed boxed identity and failed canonical table selection. -/
theorem malformed_moved_input_preserves_other_cleanup
    {bad good : Wire.RawPair}
    (malformed : bad.tryIntoPresent = .error .malformedPair)
    (converted : good.tryIntoPresent = .ok original) :
    ∃ owner : Wire.PresentPair, owner.objectWord = original.objectWord ∧
      rejectedEntryCleanup tables [(badIdentity, bad), (goodIdentity, good)] = [owner] ∧
      rejectedEntryCleanup tables [(goodIdentity, good), (badIdentity, bad)] = [owner] := by
  have badCleanup : rejectedEntryOwner (Wire.tryBoxFromRaw tables badIdentity bad) = none := by
    simp [Wire.tryBoxFromRaw, malformed, rejectedEntryOwner]
  suffices goodCleanup : ∃ owner : Wire.PresentPair, owner.objectWord = original.objectWord ∧
      rejectedEntryOwner (Wire.tryBoxFromRaw tables goodIdentity good) = some owner by
    obtain ⟨owner, origin, cleanup⟩ := goodCleanup
    exact ⟨owner, origin, by simp [rejectedEntryCleanup, badCleanup, cleanup],
      by simp [rejectedEntryCleanup, badCleanup, cleanup]⟩
  cases supplied : Wire.checkPresent tables.suppliedIdentity goodIdentity original with
  | error =>
      exact ⟨original, rfl, by simp [Wire.tryBoxFromRaw, converted, Wire.tryBoxFromPair, supplied,
        rejectedEntryOwner]⟩
  | ok checked =>
      cases checked
      cases canonical : tables.boxedCanonical original.objectWord goodIdentity with
      | error =>
          exact ⟨original, rfl, by simp [Wire.tryBoxFromRaw, converted, Wire.tryBoxFromPair, supplied,
            canonical, rejectedEntryOwner]⟩
      | ok table =>
          exact ⟨{ original with tableWord := table }, rfl, by
            simp [Wire.tryBoxFromRaw, converted, Wire.tryBoxFromPair, supplied, canonical,
              rejectedEntryOwner]⟩

/-!
## Dropping a box after its borrow ends

`owner_action_requires_idle` applies both to destroying a box and moving it
into a generated COM call. The standard Rust probe
[`ancestor_move.rs`](../tests/fail/ancestor_move.rs) checks the same rule
for a receiver-bound child borrow:

```rust,compile_fail
fn discard_ancestor() {
    let panel = Box::new(Some(Box::new(42)));
    let child = panel.as_deref().unwrap();
    drop(panel); // ERROR E0505
    assert_eq!(*child, 42);
}
```

The generated bindings are checked by
[`interface_wrappers_cannot_replace_pointer_pair`](../../tests/com/integration-tests/interface_wrapper_type_checks.rs#L135).
Its active-borrow case moves the box into the status-only `store` call before
the borrow's last use:

```rust,compile_fail
fn accept(parent: &mut ComBox<IContainerAbi>, input: ComBox<IValueAbi>) {
    let view = input.as_com_ref();
    parent.store(input); // E0505
    let _ = view.value();
}
```

With a COM owner, borrow completion likewise makes destruction available:

```rust
use neocogi_com::{ComBox, IUnknown};

fn read_then_drop(owner: ComBox<IUnknown>) {
    let borrow = owner.as_com_ref();
    assert!(borrow.as_raw().is_present());
    drop(owner); // Allowed after the last use of borrow.
}
```

The Lean checks reject destruction and same-thread transfer with the reader
still in the tree. The successful trace starts at publication and then issues
and ends a borrow before destruction. The destroy transition represents the
provider's destructor and deallocation as one logical event.
-/

private def root : Place := Place.root 0

private def localThread : Threading := ⟨false, false⟩
private def liveReader : Tree := .reading root ⟨.ordinary, localThread, .reborrow⟩ .idle .idle

example : ¬ Step CheckedResults.empty localThread root (.owned 0 { Borrow.State.start with borrows := liveReader }) .destroy .destroyed := by
  intro destroy
  have idle := owner_action_requires_idle destroy (by decide)
  contradiction

example : ¬ Step CheckedResults.empty localThread root (.owned 0 { Borrow.State.start with borrows := liveReader }) (.transfer 0) (.ownedStart 0) := by
  intro transfer
  have idle := owner_action_requires_idle transfer (by decide)
  contradiction

example : Reachable CheckedResults.empty localThread root 0 .destroyed := by
  have issue : Step CheckedResults.empty localThread root (.ownedStart 0)
      (.borrow (.issue .ordinary .reborrow)) (.owned 0 { Borrow.State.start with borrows := liveReader }) :=
    .borrow (.plain (.readIdle .reborrow trivial) trivial)
  have finish : Step CheckedResults.empty localThread root (.owned 0 { Borrow.State.start with borrows := liveReader })
      (.borrow (.finish .ordinary)) (.ownedStart 0) :=
    .borrow (.plain .endRead trivial)
  exact .next (.next (.next .publish issue) finish) .destroy

/-!
## Direct construction and consuming projection

In [the generated provider fixture](../../tests/com/integration-tests/provider_threading.rs),
`ComBox::new` selects the exact advertised table from the expected interface
type. The fixture constructs a Shared box, lends a Local view, and consumes the
owner into the Local base. An upcast selects the exact base table. A dynamic
query that fails returns the original owner and table, as checked by
`rejected_owner_query_returns_the_same_live_owner` in the
[exclusive owner fixture](../../tests/com/integration-tests/exclusive_com.rs).

```rust
let shared: ComBox<CombinedAbi> = ComBox::new(Provider {
    state: Arc::new(1u32),
    drops: drops.clone(),
});
{
    let borrow = shared.as_com_ref();
    let view: &LocalWrapper = &*borrow;
    assert_eq!(view.value(), Ok(42));
}
let local: ComBox<LocalAbi> = shared.upcast();
assert_eq!(local.value(), Ok(42));
// local.query::<CombinedAbi>(); // E0277: Local cannot supply Shared.
```

The examples below check the signed weakening bound as represented by `Threading.WeakensTo`. The earlier idle-tree theorem requires dependent
borrows to end before consuming the owner. The Rust fixtures check exact tables,
failed-query recovery, and a move to a worker followed by narrowing and
destruction on that worker.
-/

private def sharedThread : Threading := ⟨true, true⟩

example : sharedThread.WeakensTo sharedThread := sharedThread.weakens_refl
example : sharedThread.WeakensTo localThread := by simp [Threading.WeakensTo, sharedThread, localThread]
example : ¬ localThread.WeakensTo sharedThread := by simp [Threading.WeakensTo, localThread, sharedThread]

/-!
## Worker borrows at the owner's place

The generated COM probes in
`tests/com/integration-tests/interface_wrapper_type_checks.rs` exercise
the compiler's thread bounds. A Local owner cannot select a Shared facet:

```rust,compile_fail
fn transfer(owner: &mut ComBox<IContainerAbi>) {
    let _ = owner.query_mut::<IValueAbi>(); // E0277: this Local owner cannot lend the Shared facet.
}
```

A direct mutable reborrow keeps the Local interface, which also rules out
starting a joined worker with that borrow.

```rust,compile_fail
fn transfer(owner: &mut ComBox<IContainerAbi>) {
    let local = owner.as_com_mut();
    std::thread::scope(|scope| {
        scope.spawn(move || local.as_raw().is_present());
    });
}
```
-/

example : ¬ BorrowOrigin CheckedResults.empty root localThread .exclusive root .exclusive ⟨.ordinary, sharedThread, .facetSelection⟩ := by
  intro origin
  have bounded := origin.same_place rfl
  simp [Threading.WeakensTo, localThread, sharedThread] at bounded

/-- Every proposed worker mode is rejected for a local owner's direct mutable borrow. -/
example (context : CheckedResults) (workerMode : Threading) :
    ¬ Step context localThread root (.ownedStart 0) (.borrow (.issue .worker .reborrow))
      (.owned 0 { Borrow.State.start with borrows := .writing root .exclusive ⟨.worker, workerMode, .reborrow⟩ .idle }) := by
  intro step
  cases step with
  | borrow borrowStep =>
      have allowed := writing_worker_checks_returned_permission (borrowStep.preserves .idle)
      simp [canSend, localThread] at allowed

/-- Send by itself does not authorize a shared borrow on a worker. -/
example (context : CheckedResults) (workerMode : Threading) :
    ¬ Step context ⟨true, false⟩ root (.ownedStart 0) (.borrow (.issue .worker .reborrow))
      (.owned 0 { Borrow.State.start with borrows := .reading root ⟨.worker, workerMode, .reborrow⟩ .idle .idle }) := by
  intro step
  cases step with
  | borrow borrowStep =>
      have allowed := read_worker_requires_sync (borrowStep.preserves .idle)
      cases allowed

/-- Sync alone authorizes the direct read borrow while the owner stays in place. -/
example (context : CheckedResults) :
    Step context ⟨false, true⟩ root (.ownedStart 0) (.borrow (.issue .worker .reborrow))
      (.owned 0 { Borrow.State.start with borrows := .reading root ⟨.worker, ⟨false, true⟩, .reborrow⟩ .idle .idle }) :=
  .borrow (.plain (.readIdle .reborrow rfl) trivial)

/-!
## Forwarding a moved owner

`owner_action_requires_idle` establishes the move's borrow precondition.
The same-thread transfer keeps the modeled holder. Provider custody is
exercised in [`forwarded_owners_drop_or_remain_stored_after_error`](../../tests/com/integration-tests/exclusive_com.rs), where
`ForwardPair::offer` takes both owners in declaration order and moves them into
the downstream generated call:

```rust
impl IPair for ForwardPair {
    fn offer(&mut self, left: ComBox<IValueAbi>, retain: bool, right: ComBox<IValueAbi>) -> Result<u32, NcStatus> {
        self.inner.offer(left, retain, right)
    }
}
```

`forwarded_owners_drop_or_remain_stored_after_error` checks both outcomes of
the downstream provider's `retain` branch. The provider returns an error in
both cases. Owners stored in its fields remain live until that provider drops.

```rust
assert_eq!(pair.offer(left, retain, right), Err(NC_E_INVALID_ARG));
assert_eq!(left_drops.load(Ordering::SeqCst), usize::from(!retain));
assert_eq!(right_drops.load(Ordering::SeqCst), usize::from(!retain));
drop(pair);
assert_eq!(left_drops.load(Ordering::SeqCst), 1);
assert_eq!(right_drops.load(Ordering::SeqCst), 1);
```
-/

end ComProof.Boxed
