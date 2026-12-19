import ComProof.Boxed
import ComProof.SharedCustody
import ComProof.Wire

/-!
# Borrow witness traces

These examples instantiate the generic transitions with actual borrow source and child
paths. Invocation receipts here track first entry and the end of the matching borrow.
[BorrowCall](BorrowCall.lean) checks the generated trusted call and its two
dependencies. These examples fail to elaborate if a positive step is accidentally removed or a
negative example stops following from the rules. A native endpoint must still
implement the trace with valid generated bindings and pointer provenance.
-/

namespace ComProof.BorrowExamples

open Borrow

/-- The local parent remains on its creating thread. -/
private def localMode : Threading := ⟨false, false⟩

/-- The thread-safe ordinary child can issue a shared worker borrow. -/
private def safeMode : Threading := ⟨true, true⟩

/-- The guarded child can send its exclusive borrow to a worker. -/
private def sendMode : Threading := ⟨true, false⟩

/-- The caller's root and its field path. -/
private def root : Place := Place.root 0
private def field : Place := root.descend [0]

/-- One observed invocation with the indicated current borrow tree. -/
private def observed (borrows : Tree) (grant : ResultGrant) (progress : CallbackReceipt) : State :=
  ⟨borrows, State.start.progress.record grant.invocation progress⟩

/-- Fixture declarations and the separately supplied live grants. -/
private def fixtures (slots : List (SlotId × ResultSlot))
    (grants : List (ResultGrant × ResultDelivery)) : CheckedResults :=
  ⟨fun slot => (slots.find? fun entry => entry.1 == slot).map Prod.snd,
    fun grant delivery => grants.contains (grant, delivery) = true,
    fun table => (grants.find? fun entry => entry.1.pair.tableWord == table).map (fun entry => entry.1.identity),
    fun call => (grants.find? fun entry => entry.1.invocation == call).map (fun entry => entry.1.slot)⟩

/-- The implementation provides a selected field facet under the receiver borrow. -/
private def fieldGrant (call : Nat) (slot : SlotId) (receiverAccess : Access)
    (receiverMode : Threading) (access : Access) (mode : Threading) : ResultGrant :=
  ⟨call, slot, root, receiverAccess, receiverMode, 10, field, 11, access, access, mode,
    ⟨7 + slot.declaringInterface, slot.ordinal⟩, ⟨11, 100 + 32 * slot.declaringInterface + slot.ordinal⟩, mode, root, some 1⟩

/-- Checked field results keep their receiver's authority tree. -/
private theorem fieldOrigin {context : CheckedResults} {call slot receiverAccess receiverMode access mode delivery}
    (matched : context.MatchesGrant (fieldGrant call slot receiverAccess receiverMode access mode) delivery) :
    BorrowOrigin context root receiverMode receiverAccess field access
      ⟨delivery.scope, mode, .result (fieldGrant call slot receiverAccess receiverMode access mode)⟩ :=
  .receiverResult matched ⟨[0], rfl⟩ (fun same => False.elim ((by decide : field ≠ root) same))

private def readSlot : SlotId := ⟨1, 6⟩
private def readGrant : ResultGrant := fieldGrant 1 readSlot .exclusive localMode .shared safeMode
private def readContext : CheckedResults := fixtures
  [(readSlot, readGrant.borrowSlot .ordinary)] [(readGrant, .ordinary)]
private def readBorrow : Borrow := ⟨.ordinary, safeMode, .result readGrant⟩

/-!
## A shared result from a mutable receiver

The implementation owns the thread-safe child in a field. Even a read-only
borrow from `child_read` keeps the mutable receiver borrowed.

```rust
struct Container {
    child: Option<ComBox<IValueAbi>>,
}

impl Container {
    fn child_read(&mut self) -> ComOption<ComRef<'_, IValueAbi>> {
        self.child.as_ref().map(ComBox::as_com_ref).into()
    }
}
```

The COM fixture `Container::child_read` in
`tests/com/integration-tests/exclusive_com.rs` has a `&mut self` receiver and
returns `ComOption<ComRef<'_, IValueAbi>>`. The Rust probe
`proof/tests/fail/read_mutably_borrowed_source.rs` checks the receiver rule.

```rust,compile_fail
struct Panel(Box<u32>);

impl Panel {
    fn child(&mut self) -> &u32 { &self.0 }
    fn inspect(&self) -> u32 { *self.0 }
}

fn read_parent(mut panel: Panel) {
    let child = panel.child();
    let _ = panel.inspect(); // E0502
    assert_eq!(*child, 42);
}
```

Below, `root` is the parent and `field` is the child. Ordinary issue installs
the checked result. The claim permits only shared child access. There is still no direct use of
the parent. The model rejects moving or destroying the parent until the child
borrow ends, even when the child occupies separate storage.

The successful path through the COM fixture uses the returned child before
removing it. Here `container` already owns a child with value `57`.

```rust
let child = rust_option(container.child_read()).unwrap();
assert_eq!(child.value(), 57); // Last use of the read borrow.
container.remove();
```

The final proof ends the checked borrow before moving and destroying the
parent. The generated caller supplies native dispatch and decoding
before the available child borrow enters the tree.
-/

/-- Ordinary native output comes from an exclusive receiver and is read-only.
The parent can resume only once the new borrower releases the result. -/
private def readResult : Tree := .writing field .shared readBorrow .idle

example : Boxed.Reachable readContext localMode root 0 (.owned 0 { State.start with borrows := readResult }) :=
  .next .publish (.borrow (.plain (.writeIdle (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial) trivial))

example : borrowSourceAccess .exclusive readResult = none ∧
    claims .exclusive root readResult = [(.shared, field)] := ⟨rfl, rfl⟩

example : ¬ Boxed.Step readContext localMode root (.owned 0 { State.start with borrows := readResult }) .destroy .destroyed := by
  intro destroy
  have idle := Boxed.owner_action_requires_idle destroy (by decide)
  contradiction

example : ¬ Boxed.Step readContext localMode root (.owned 0 { State.start with borrows := readResult }) (.transfer 0) (.ownedStart 0) := by
  intro transfer
  have idle := Boxed.owner_action_requires_idle transfer (by decide)
  contradiction

/-- A Send-only owner can move to another holder. The Rust integration
test moves an `ITransferCellAbi` box into a joined worker. -/
example : Boxed.Step readContext sendMode root (.ownedStart 0) (.transfer 1) (.ownedStart 1) :=
  .transfer (Or.inr rfl)

/-- A Sync-only owner may provide shared access across threads. The Rust
type-check test rejects moving such an owner into a spawned worker. -/
example : ¬ Boxed.Step readContext ⟨false, true⟩ root (.ownedStart 0) (.transfer 1) (.ownedStart 1) := by
  intro step
  cases step with
  | transfer authority => simp at authority

example : Boxed.Reachable readContext localMode root 0 .destroyed := by
  have issued : Boxed.Reachable readContext localMode root 0 (.owned 0 { State.start with borrows := readResult }) :=
    .next .publish (.borrow (.plain (.writeIdle (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial) trivial))
  have ended : Boxed.Reachable readContext localMode root 0 (.ownedStart 0) :=
    .next issued (.borrow (.plain .endWrite trivial))
  have moved := Boxed.Reachable.next ended (.transfer (Or.inl rfl))
  exact .next moved .destroy

/-!
## Borrows from moved inputs

[`moved_inputs_support_receiver_and_scoped_borrows`](../../tests/com/integration-tests/exclusive_com.rs#L314)
exercises both implementations below. The ordinary result borrows stored state and
uses its own `store_and_read` slot with the same receiver reservation as
`child_read`. The scoped
implementation provides while its local owner lives. The higher-ranked continuation
ends the borrow before the local can drop. The corresponding
[compiler checks in `interface_wrappers_cannot_replace_pointer_pair`](../../tests/com/integration-tests/interface_wrapper_type_checks.rs#L284)
reject giving the caller a direct borrow from a local box or returning the
scoped borrow from the continuation.

The [exercised `ComOption` call](../../tests/com/integration-tests/exclusive_com.rs)
in `moved_inputs_support_receiver_and_scoped_borrows` stores the first box
for `store_and_read` and passes another box to `with_visit_input`. Its
callback unwraps the selected optional borrow and reads 42 with the local
owner still live. The owner drops exactly once after the callback returns.

The scoped part of the fixture checks the local owner on both sides of native
callback completion. `Boxed.owner_action_requires_idle` applies to destruction
of the implementation-local owner. Once the borrow ends the implementation can keep or drop
that owner independently of the caller. The single-tree receipt records return of the matching borrow.
`BorrowCall.normal_return_delivery` states the whole-call delivery rule.
-/

private def storeSlot : SlotId := ⟨1, 2⟩
private def storeGrant : ResultGrant := fieldGrant 14 storeSlot .exclusive localMode .shared safeMode
private def storeContext : CheckedResults := fixtures
  [(storeSlot, storeGrant.borrowSlot .ordinary)] [(storeGrant, .ordinary)]
private def storedRead : Tree := .writing field .shared ⟨.ordinary, safeMode, .result storeGrant⟩ .idle

example : Trace storeContext .exclusive root localMode State.start
    [.issue .ordinary (.result storeGrant), .finish .ordinary] State.start := by
  have enter : BorrowStep storeContext .exclusive root localMode .idle (.issue .ordinary (.result storeGrant)) storedRead :=
    .writeIdle (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial
  exact .next (.next .refl (.plain enter trivial)) (.plain .endWrite trivial)

example : borrowSourceAccess .exclusive storedRead = none := rfl

private def movedSlot : SlotId := ⟨1, 3⟩
private def movedRoot : Place := Place.root 1
private def movedGrant : ResultGrant :=
  ⟨2, movedSlot, root, .shared, localMode, 10, movedRoot, 12, .exclusive, .shared, safeMode, ⟨8, 3⟩, ⟨12, 201⟩, safeMode, movedRoot, some 1⟩
private def movedContext : CheckedResults := fixtures
  [(movedSlot, movedGrant.borrowSlot .callback)] [(movedGrant, .callback)]
private def movedCallback : Tree := .reading movedRoot ⟨.callback, safeMode, .result movedGrant⟩ .idle .idle
private def movedRunning : State := observed movedCallback movedGrant .running
private def movedFinished : State :=
  ⟨.idle, movedRunning.progress.record movedGrant.invocation .finished⟩

/-- The implementation's local input owner remains live until its named callback ends. -/
theorem implementation_local_borrow_ends_before_moved_input_drops :
    Boxed.Step movedContext safeMode movedRoot (.ownedStart 0)
        (.borrow (.issue .callback (.result movedGrant))) (.owned 0 movedRunning) ∧
    (¬ Boxed.Step movedContext safeMode movedRoot (.owned 0 movedRunning) .destroy .destroyed) ∧
    Boxed.Step movedContext safeMode movedRoot (.owned 0 movedRunning)
        (.borrow (.finishResult movedGrant)) (.owned 0 movedFinished) ∧
    Boxed.Step movedContext safeMode movedRoot (.owned 0 movedFinished) .destroy .destroyed := by
  refine ⟨.borrow (.enter (.readIdle (.scopedBorrow (grant := movedGrant) ⟨rfl, rfl, rfl, rfl, rfl⟩
    (by decide)) trivial) (fun _ => ⟨rfl, rfl, rfl, within_self _⟩) rfl), ?_, .borrow (.finish .endRead rfl), .destroy⟩
  intro earlyDrop
  have idle := Boxed.owner_action_requires_idle earlyDrop rfl
  cases idle

/-!
## A callback with a joined worker

The implementation callback keeps the field guard alive through delivery. The
target is an exclusive borrow of a Send-only child while the receiver stays shared.

```rust
fn child_mut<R>(&self, provide: impl for<'borrow> FnOnce(Result<Option<ComMut<'borrow, ITransferCellAbi>>, NcStatus>) -> R) -> R {
    match self.state.try_borrow_mut() {
        Ok(mut field) => {
            let mut child = field.child.as_mut().map(ComBox::as_com_mut);
            provide(Ok(child.as_mut().map(ComMut::as_com_mut)))
        }
        Err(_) => provide(Err(NC_E_BUSY)),
    }
}
```

This excerpt uses the generated helper and send-only child from
`scoped_mutable_result_holds_field_guard_through_joined_worker` in
`tests/com/integration-tests/exclusive_com.rs`.

```rust
IGuardedCellAbi::with_child_mut(implementation.as_com_ref(), |borrow| {
    let mut borrow = rust_option(borrow).unwrap();
    std::thread::scope(|scope| {
        let mut worker_borrow = borrow.as_com_mut();
        scope.spawn(move || worker_borrow.set(84)).join().unwrap();
    });
    assert_eq!(borrow.value(), 84);
}).into_result().unwrap();
```

`GuardedCell::child_mut` takes `&self` and holds a Local `RefMut` of the
parent state. It projects the boxed child and reborrows the resulting
Send-only `ComMut` for delivery. The guard and the ordinary child borrow stay
on the calling thread. A worker reborrows the reference passed to the callback
and joins before the callback returns. A reentrant replacement is busy until the Rust
guard ends.
-/

private def guardedSlot : SlotId := ⟨2, 1⟩
private def guardRoot : Place := Place.root 2
private def guardChild : Place := guardRoot.descend [0]
private def guardSibling : Place := guardRoot.descend [1]
private def guardGrant : ResultGrant :=
  ⟨3, guardedSlot, root, .shared, localMode, 10, guardChild, 11, .exclusive, .exclusive, sendMode,
    ⟨9, 4⟩, ⟨11, 202⟩, localMode, guardRoot, some 1⟩
private def siblingGrant : ResultGrant :=
  { guardGrant with invocation := 30, borrowSource := guardSibling, borrowSourceObject := 12, pair := ⟨12, 202⟩ }
private def replacedGrant : ResultGrant := { siblingGrant with invocation := 31, borrowSource := guardChild }
private def guardContext : CheckedResults := fixtures
  [(guardedSlot, guardGrant.borrowSlot .callback .fallible)]
  [(guardGrant, .callback), (siblingGrant, .callback), (replacedGrant, .callback)]

/-- The outer projection and ordinary reborrow remain active during delivery. -/
private def projectGuard (grant : ResultGrant) (child : Tree) : Tree :=
  .writing grant.borrowSource .exclusive ⟨.ordinary, sendMode, .guardProjection grant⟩ child

private def guardReborrow (child : Tree) : Tree :=
  .writing guardChild .exclusive ⟨.ordinary, sendMode, .reborrow⟩ child

private def guardCallback (child : Tree) : Tree :=
  .writing guardChild .exclusive ⟨.callback, sendMode, .result guardGrant⟩ child

private def guardWorker : Tree :=
  .writing guardChild .exclusive ⟨.worker, sendMode, .reborrow⟩ .idle

private theorem projectChild {grant : ResultGrant} (matched : guardContext.MatchesGrant grant .callback)
    (independent : grant.receiver.rootId ≠ grant.borrowSource.rootId)
    (guard : grant.guard = guardRoot) (mode : grant.borrowSourceMode = localMode)
    (access : grant.borrowSourceAccess = .exclusive) (borrowAccess : grant.access = .exclusive)
    (borrowMode : grant.mode = sendMode) (nested : Within grant.guard grant.borrowSource)
    (descendant : grant.borrowSource ≠ grant.guard) :
    BorrowStep guardContext .exclusive guardRoot localMode .idle
      (.issue .ordinary (.guardProjection grant)) (projectGuard grant .idle) := by
  have origin := BorrowOrigin.guardProjection matched independent nested descendant
  rw [guard, mode, access, borrowAccess, borrowMode] at origin
  exact .writeIdle origin trivial

private theorem installGuardCallback :
    BorrowStep guardContext .exclusive guardRoot localMode (projectGuard guardGrant (guardReborrow .idle))
      (.issue .callback (.result guardGrant)) (projectGuard guardGrant (guardReborrow (guardCallback .idle))) :=
  .inWriter (.inWriter (.writeIdle (.scopedBorrow (grant := guardGrant) ⟨rfl, rfl, rfl, rfl, rfl⟩
    (by decide)) trivial) trivial) (fun _ => rfl)

example : ∃ last, Trace guardContext .exclusive guardRoot localMode State.start
    [.issue .ordinary (.guardProjection guardGrant), .issue .ordinary .reborrow,
      .issue .callback (.result guardGrant), .issue .worker .reborrow, .finish .worker,
      .finishResult guardGrant, .finish .ordinary, .finish .ordinary] last ∧
      last.borrows = .idle ∧ last.progress guardGrant.invocation = .finished := by
  have project := projectChild (grant := guardGrant) ⟨rfl, rfl, rfl, rfl, rfl⟩
    (by decide) rfl rfl rfl rfl rfl ⟨[0], rfl⟩ (by decide)
  have enter : Step guardContext .exclusive guardRoot localMode
      { State.start with borrows := projectGuard guardGrant (guardReborrow .idle) }
      (.issue .callback (.result guardGrant))
      (observed (projectGuard guardGrant (guardReborrow (guardCallback .idle))) guardGrant .running) :=
    .enter installGuardCallback (fun _ => ⟨rfl, rfl, rfl, ⟨[0], rfl⟩⟩) rfl
  have spawn : BorrowStep guardContext .exclusive guardRoot localMode
      (projectGuard guardGrant (guardReborrow (guardCallback .idle))) (.issue .worker .reborrow)
      (projectGuard guardGrant (guardReborrow (guardCallback guardWorker))) :=
    .inWriter (.inWriter (.inWriter (.writeIdle .reborrow rfl) trivial) trivial) trivial
  let finished := (observed .idle guardGrant .running).progress.record guardGrant.invocation
    .finished
  refine ⟨⟨.idle, finished⟩, ?_, rfl, rfl⟩
  exact .next (.next (.next (.next (.next (.next (.next
    (.next .refl (.plain project trivial)) (.plain (.inWriter (.writeIdle (.reborrow (scope := .ordinary)) trivial) trivial) trivial))
    enter) (.plain spawn trivial)) (.plain (.inWriter (.inWriter (.inWriter .endWrite trivial) trivial) trivial) trivial))
    (.finish (.inWriter (.inWriter .endWrite trivial) trivial) rfl))
    (.plain (.inWriter .endWrite trivial) trivial)) (.plain .endWrite trivial)

example :
    ¬ BorrowStep guardContext .exclusive guardRoot localMode
      (projectGuard guardGrant (guardReborrow (guardCallback .idle))) (.finish .ordinary) .idle := by
  intro early
  have idle := (ending_exclusive early).1
  cases idle

example :
    ¬ BorrowStep guardContext .exclusive guardChild sendMode (guardReborrow (guardCallback .idle))
      (.finish .ordinary) .idle := by
  intro early
  have idle := (ending_exclusive early).1
  cases idle

example :
    ¬ BorrowStep guardContext .exclusive guardChild sendMode (guardCallback guardWorker)
      (.finishResult guardGrant) .idle := by
  intro early
  have idle := (ending_exclusive early).1
  cases idle

/-- The alternate grants produce valid projections in their own traces. -/
example : Valid guardContext .exclusive guardRoot localMode (projectGuard siblingGrant .idle) ∧
    Valid guardContext .exclusive guardRoot localMode (projectGuard replacedGrant .idle) :=
  ⟨(projectChild (grant := siblingGrant) ⟨rfl, rfl, rfl, rfl, rfl⟩ (by decide)
    rfl rfl rfl rfl rfl ⟨[1], rfl⟩ (by decide)).preserves .idle,
   (projectChild (grant := replacedGrant) ⟨rfl, rfl, rfl, rfl, rfl⟩ (by decide)
    rfl rfl rfl rfl rfl ⟨[0], rfl⟩ (by decide)).preserves .idle⟩

/-- Another place in the same tree cannot stand in for the guard that provides this value. -/
example (before after : State) :
    ¬ Step guardContext .exclusive guardSibling localMode before
      (.issue .callback (.result guardGrant)) after := by
  intro step
  have rootIsGuard := (step.independent_issue_root (by decide)).2.1
  exact (by decide : guardRoot ≠ guardSibling) rootIsGuard

/-- Both sibling and original grants are valid, but the active exclusive
projection of the sibling cannot deliver a borrow of the original child. -/
example (after : Tree) :
    ¬ BorrowStep guardContext .exclusive guardRoot localMode (projectGuard siblingGrant .idle)
      (.issue .callback (.result guardGrant)) after := by
  intro step
  cases step with
  | inWriter nested _ =>
      cases nested with
      | readIdle origin _ | writeIdle origin _ =>
          exact (by decide : guardSibling ≠ guardChild) (origin.independent_source (by decide))

/-- The path and signed interface alone cannot substitute a replacement for
the object covered by the live projection. -/
example (after : Tree) :
    ¬ BorrowStep guardContext .exclusive guardRoot localMode (projectGuard replacedGrant .idle)
      (.issue .callback (.result guardGrant)) after := by
  intro step
  cases step with
  | inWriter _ compatible =>
      have same := compatible rfl
      change 12 = 11 at same
      cases same

example (borrowMode : Threading) :
    (Event.issue .callback (.result guardGrant)).canNest ⟨.worker, borrowMode, .reborrow⟩ := trivial

/-!
## Shared callbacks and independent workers

The generated [shared callback compiler probe](../../tests/com/integration-tests/interface_wrapper_type_checks.rs)
creates the thread scope inside the callback for a worker that uses the
reference. A worker in an enclosing scope cannot receive that reference.

```rust
IContainerAbi::with_visit_input(implementation.as_com_ref(), input, |borrow| {
    std::thread::scope(|inner| inner.spawn(move || optional(borrow).unwrap().value()).join().unwrap())
});
```

A worker borrowing the original shared handle has an independent borrow source.
This Rust analogue joins that sibling worker after the callback returns.

```rust
fn with_reference<R>(root: &u32, callback: impl for<'a> FnOnce(&'a u32) -> R) -> R {
    callback(root)
}

let value = 42;
let root = &value;
std::thread::scope(|outer| {
    let sibling = with_reference(root, |borrow| {
        assert_eq!(*borrow, 42);
        outer.spawn(move || *root)
    });
    assert_eq!(sibling.join().unwrap(), 42);
});
```
-/

private def sharedCallback : Tree := .reading root ⟨.callback, safeMode, .reborrow⟩ .idle .idle
private def sharedWorker : Tree := .reading root ⟨.worker, safeMode, .reborrow⟩ .idle .idle
private def callbackWithWorker : Tree := .reading root ⟨.callback, safeMode, .reborrow⟩ sharedWorker .idle

private theorem issueSharedCallback :
    BorrowStep CheckedResults.empty .shared root safeMode .idle (.issue .callback .reborrow) sharedCallback :=
  .readIdle .reborrow trivial

example : Trace CheckedResults.empty .shared root safeMode State.start
    [.issue .callback .reborrow, .issue .worker .reborrow, .finish .callback] { State.start with borrows := sharedWorker } := by
  have issueSibling : BorrowStep CheckedResults.empty .shared root safeMode sharedCallback (.issue .worker .reborrow)
      (.reading root ⟨.worker, safeMode, .reborrow⟩ .idle sharedCallback) :=
    .readMore .reborrow rfl
  exact .next (.next (.next .refl (.plain issueSharedCallback trivial)) (.plain issueSibling trivial))
    (.plain (.inOlder .endRead) trivial)

example : ¬ BorrowStep CheckedResults.empty .shared root safeMode callbackWithWorker (.finish .callback) .idle := by
  intro finish
  obtain ⟨_, _, retained⟩ := finishing_with_live_read_child finish (by intro _ _ h; cases h) (by decide)
  cases retained

example : Trace CheckedResults.empty .shared root safeMode State.start
    [.issue .callback .reborrow, .issue .worker .reborrow, .finish .worker, .finish .callback] State.start := by
  have issueChild : BorrowStep CheckedResults.empty .shared root safeMode sharedCallback (.issue .worker .reborrow) callbackWithWorker :=
    .inReader (.readIdle .reborrow rfl) trivial
  exact .next (.next (.next (.next .refl (.plain issueSharedCallback trivial)) (.plain issueChild trivial))
    (.plain (.inReader .endRead trivial) trivial)) (.plain .endRead trivial)

/-!
## A Local receiver returns a borrow from a separate Shared owner of the same allocation

`ISameAllocationBorrow::provide` dispatches through the Local receiver while a
mutex guard retains the Shared owner. The returned callback pair identifies
the Shared view. Both handles name object 10 and have separate authority
roots. The grant attests the guard and invocation, and the tree follows the
Shared owner. A later protocol error can reject the call after the callback ran.
[`local_receiver_returns_a_borrow_of_an_independently_owned_facet`](../../tests/com/integration-tests/exclusive_com.rs)
-/

private def sameAllocationSlot : SlotId := ⟨6, 0⟩
private def guardedSharedRoot : Place := Place.root 3
private def sharedIdentity : Wire.Identity := ⟨7, 9⟩
private def sameAllocationGrant : ResultGrant :=
  ⟨12, sameAllocationSlot, root, .shared, localMode, 10, guardedSharedRoot, 10, .shared, .shared, safeMode,
    sharedIdentity, ⟨10, 41⟩, safeMode, guardedSharedRoot, some 1⟩
private def secondAllocationGrant : ResultGrant := { sameAllocationGrant with invocation := 13 }
private def sharedTableIdentity (table : Nat) : Option Wire.Identity :=
  match table with
  | 41 => some sharedIdentity
  | 42 => some ⟨8, 9⟩
  | 43 => some ⟨7, 10⟩
  | _ => none
private def deliveredPair : Wire.PresentPair := sameAllocationGrant.pair

/-- This context records the returned pair and the implementation's grant for its live guard. -/
private def sameAllocationContext : CheckedResults where
  slots slot := if slot = sameAllocationSlot then some (sameAllocationGrant.borrowSlot .callback) else none
  granted grant delivery :=
    (grant = sameAllocationGrant ∨ grant = secondAllocationGrant) ∧ delivery = .callback
  identityAt := sharedTableIdentity
  invokedSlot call := if call = 12 ∨ call = 13 then some sameAllocationSlot else none

private def guardedSharedBorrow : Borrow := ⟨.callback, safeMode, .result sameAllocationGrant⟩
private def guardedSharedCallback : Tree := .reading guardedSharedRoot guardedSharedBorrow .idle .idle
private def guardedSharedWorker : Tree :=
  .reading guardedSharedRoot ⟨.worker, safeMode, .reborrow⟩ .idle .idle
private def guardedSharedRunning : Tree :=
  .reading guardedSharedRoot guardedSharedBorrow guardedSharedWorker .idle

private theorem issueGuardedSharedCallback : BorrowStep sameAllocationContext .shared guardedSharedRoot safeMode .idle
    (.issue .callback (.result sameAllocationGrant)) guardedSharedCallback :=
  .readIdle (.scopedBorrow (grant := sameAllocationGrant) ⟨rfl, ⟨Or.inl rfl, rfl⟩, rfl, rfl, rfl⟩
    (by decide)) trivial

example : sameAllocationGrant.receiverObject = sameAllocationGrant.borrowSourceObject ∧
    sameAllocationGrant.receiver.rootId ≠ sameAllocationGrant.borrowSource.rootId := by decide

example : Trace sameAllocationContext .shared guardedSharedRoot safeMode State.start
    [.issue .callback (.result sameAllocationGrant), .issue .worker .reborrow,
      .finish .worker, .finishResult sameAllocationGrant]
    ⟨.idle, (observed guardedSharedCallback sameAllocationGrant .running).progress.record
      sameAllocationGrant.invocation .finished⟩ := by
  have issueWorker : BorrowStep sameAllocationContext .shared guardedSharedRoot safeMode guardedSharedCallback
      (.issue .worker .reborrow) guardedSharedRunning :=
    .inReader (.readIdle .reborrow rfl) trivial
  exact .next (.next (.next (.next .refl (.enter issueGuardedSharedCallback (fun _ => ⟨rfl, rfl, rfl, within_self _⟩) rfl))
    (.plain issueWorker trivial)) (.plain (.inReader .endRead trivial) trivial)) (.finish .endRead rfl)

example : ¬ BorrowStep sameAllocationContext .shared guardedSharedRoot safeMode guardedSharedRunning
    (.finishResult sameAllocationGrant) .idle := by
  intro finish
  obtain ⟨_, _, retained⟩ := finishing_with_live_read_child finish (by intro _ _ h; cases h) (by decide)
  cases retained

/-- The Local receiver cannot act as the Shared borrow source's authority root. -/
example : ¬ BorrowOrigin sameAllocationContext root localMode .shared guardedSharedRoot .shared guardedSharedBorrow := by
  intro origin
  obtain ⟨_, within⟩ := origin.within
  have sameRoot := congrArg Place.rootId within
  cases sameRoot

/-- Substituting the Local receiver on the same object and call lacks the actual grant. -/
example : let substituted := { sameAllocationGrant with borrowSource := root }
    ¬ BorrowOrigin sameAllocationContext root localMode .shared root .shared
      ⟨.callback, safeMode, .result substituted⟩ := by
  intro substituted origin
  obtain ⟨_, _, _, _, _, matched⟩ := origin.result_matches_grant
  rcases matched.2.1.1 with other | other <;>
    cases congrArg (fun grant => grant.borrowSource.rootId) other

/-- The Shared guard cannot install its callback on an exclusive root, even
under a shared edge that temporarily reduces the available access. -/
example (before after : State) : ¬ Step sameAllocationContext .exclusive guardedSharedRoot safeMode before
    (.issue .callback (.result sameAllocationGrant)) after := by
  intro step
  have wrongAccess := (step.independent_issue_root (by decide : root.rootId ≠ guardedSharedRoot.rootId)).1
  cases wrongAccess

/-- Reusing the slot and both handles does not reuse the prior invocation's grant. -/
example : let retry := { sameAllocationGrant with invocation := 15 }
    ¬ BorrowOrigin sameAllocationContext guardedSharedRoot safeMode .shared guardedSharedRoot .shared
      ⟨.callback, safeMode, .result retry⟩ := by
  intro retry origin
  obtain ⟨_, _, _, _, _, matched⟩ := origin.result_matches_grant
  rcases matched.2.1.1 with other | other <;>
    cases congrArg ResultGrant.invocation other

example : ¬ BorrowOrigin sameAllocationContext guardedSharedRoot safeMode .shared guardedSharedRoot .shared
    ⟨.ordinary, safeMode, .result sameAllocationGrant⟩ := by
  intro origin
  obtain ⟨_, _, _, _, scope, matched⟩ := origin.result_matches_grant
  rw [matched.2.1.2] at scope
  cases scope

private def firstRunning : State := observed guardedSharedCallback sameAllocationGrant .running
private def firstFinished : State :=
  ⟨.idle, firstRunning.progress.record sameAllocationGrant.invocation .finished⟩
private theorem enterFirst : Step sameAllocationContext .shared guardedSharedRoot safeMode State.start
    (.issue .callback (.result sameAllocationGrant)) firstRunning :=
  .enter issueGuardedSharedCallback (fun _ => ⟨rfl, rfl, rfl, within_self _⟩) rfl

private theorem finishFirst : Step sameAllocationContext .shared guardedSharedRoot safeMode firstRunning
    (.finishResult sameAllocationGrant) firstFinished :=
  .finish .endRead rfl

/-- A successful first call uses its only entry even while its borrow is live. -/
example (after : State) : ¬ Step sameAllocationContext .shared guardedSharedRoot safeMode firstRunning
    (.issue .callback (.result sameAllocationGrant)) after :=
  fun second => by cases second.enter_fresh

/-- Completing the borrow leaves the original invocation spent. -/
example (after : State) : ¬ Step sameAllocationContext .shared guardedSharedRoot safeMode firstFinished
    (.issue .callback (.result sameAllocationGrant)) after :=
  (Trace.next Trace.refl finishFirst).no_reentry (by intro unused; cases unused)

/-- The same slot and pair may be called by a different invocation. -/
example : ∃ last, Trace sameAllocationContext .shared guardedSharedRoot safeMode State.start
    [.issue .callback (.result sameAllocationGrant), .finishResult sameAllocationGrant,
      .issue .callback (.result secondAllocationGrant), .finishResult secondAllocationGrant] last ∧
    last.borrows = .idle ∧
    last.progress sameAllocationGrant.invocation = .finished ∧
    last.progress secondAllocationGrant.invocation = .finished := by
  have placement : BorrowStep sameAllocationContext .shared guardedSharedRoot safeMode .idle
      (.issue .callback (.result secondAllocationGrant))
      (.reading guardedSharedRoot ⟨.callback, safeMode, .result secondAllocationGrant⟩ .idle .idle) :=
    .readIdle (.scopedBorrow (grant := secondAllocationGrant)
      ⟨rfl, ⟨Or.inr rfl, rfl⟩, rfl, rfl, rfl⟩ (by decide)) trivial
  exact ⟨_, .next (.next (.next (.next .refl enterFirst) finishFirst)
    (.enter placement (fun _ => ⟨rfl, rfl, rfl, within_self _⟩) rfl)) (.finish .endRead rfl), rfl, rfl, rfl⟩

/-- An absent first callback consumes the invocation without supplying a borrow. -/
example :
    ∃ next, Step sameAllocationContext .shared guardedSharedRoot safeMode State.start
      (.absence sameAllocationGrant.invocation sameAllocationSlot) next ∧
    next.borrows = .idle ∧
    ∀ after, ¬ Step sameAllocationContext .shared guardedSharedRoot safeMode next
      (.issue .callback (.result sameAllocationGrant)) after :=
  ⟨_, .absence rfl rfl rfl rfl rfl, rfl,
    fun _ entry => by cases entry.enter_fresh⟩

/-- A table for an unrelated IID or a stale signature cannot install the
declared callback even when the proposed permissions are unchanged. -/
example (before after : State) (table : Nat) (wrong : table = 42 ∨ table = 43) :
    let wrongGrant := { sameAllocationGrant with pair := ⟨sameAllocationGrant.borrowSourceObject, table⟩ }
    ¬ Step sameAllocationContext .shared guardedSharedRoot safeMode before
      (.issue .callback (.result wrongGrant)) after := by
  rcases wrong with rfl | rfl <;>
    intro wrongGrant entry <;> have checked := entry.enter_matches_grant.2.2.2.1 <;> cases checked

/-- Checking a different declared identity against its own valid table does
not satisfy the actual slot declaration. -/
example (before after : State) :
    let wrongGrant := { sameAllocationGrant with identity := ⟨8, 9⟩, pair := ⟨10, 42⟩ }
    ¬ Step sameAllocationContext .shared guardedSharedRoot safeMode before
      (.issue .callback (.result wrongGrant)) after := by
  intro wrongGrant entry
  have declaration := entry.enter_matches_grant.1
  cases declaration

/-!
## A Shared guard delivers a Local facet

The guard holds the boxed owner while `query_ref` selects an exact Local
facet. The callback then borrows that selected view. The selection and the
callback stay in the Shared guard's tree and end in reverse order.
-/

private def localGrant : ResultGrant :=
  { sameAllocationGrant with invocation := 16, identity := ⟨10, 3⟩, pair := ⟨10, 44⟩, mode := localMode }
private def localGuardContext : CheckedResults := fixtures
  [(localGrant.slot, localGrant.borrowSlot .callback)] [(localGrant, .callback)]
private def selectedLocalFacet : Borrow := ⟨.ordinary, localMode, .facetSelection⟩
private def localFacetCallback : Borrow := ⟨.callback, localMode, .result localGrant⟩
private def selectedGuard : Tree := .reading guardedSharedRoot selectedLocalFacet .idle .idle
private def selectedGuardInCallback : Tree :=
  .reading guardedSharedRoot selectedLocalFacet (.reading guardedSharedRoot localFacetCallback .idle .idle) .idle

private theorem chooseLocalFacet : Step localGuardContext .shared guardedSharedRoot safeMode State.start
    (.issue .ordinary .facetSelection) { State.start with borrows := selectedGuard } :=
  .plain (.readIdle (.select (by simp [Threading.WeakensTo, localMode])) trivial) trivial

private theorem enterLocalFacet :
    Step localGuardContext .shared guardedSharedRoot safeMode { State.start with borrows := selectedGuard }
      (.issue .callback (.result localGrant)) (observed selectedGuardInCallback localGrant .running) :=
  .enter (.inReader (.readIdle (.scopedBorrow (grant := localGrant) ⟨rfl, rfl, rfl, rfl, rfl⟩ (by decide))
    trivial) trivial) (fun _ => ⟨rfl, rfl, rfl, within_self _⟩) rfl

example : ∃ last, Trace localGuardContext .shared guardedSharedRoot safeMode State.start
    [.issue .ordinary .facetSelection, .issue .callback (.result localGrant),
      .finishResult localGrant, .finish .ordinary] last ∧
    last.borrows = .idle ∧ last.progress localGrant.invocation = .finished :=
  ⟨_, .next (.next (.next (.next .refl chooseLocalFacet) enterLocalFacet)
    (.finish (.inReader .endRead trivial) rfl)) (.plain .endRead trivial), rfl, rfl⟩

/-- Finishing the selected view cannot discard its callback. -/
example (progress : InvocationProgress) (after : State) (idle : after.borrows = .idle) :
    ¬ Step localGuardContext .shared guardedSharedRoot safeMode ⟨selectedGuardInCallback, progress⟩
      (.finish .ordinary) after := by
  intro earlyFinish
  cases earlyFinish with
  | plain finish _ =>
      obtain ⟨_, _, retained⟩ := finishing_with_live_read_child finish (by intro _ _ h; cases h) (by decide)
      dsimp at idle
      rw [retained] at idle
      cases idle

/-- The Local selected view cannot acquire worker permission from the Shared
guard while its callback is active. -/
example (workerMode : Threading) :
    ¬ BorrowStep localGuardContext .shared guardedSharedRoot safeMode selectedGuardInCallback
      (.issue .worker .reborrow)
      (.reading guardedSharedRoot selectedLocalFacet
        (.reading guardedSharedRoot localFacetCallback
          (.reading guardedSharedRoot ⟨.worker, workerMode, .reborrow⟩ .idle .idle) .idle) .idle) := by
  intro issue
  cases issue with
  | inReader inside _ =>
      cases inside with
      | inReader worker _ =>
          have requiresSync := read_worker_requires_sync (worker.preserves .idle)
          cases requiresSync

/-!
## Two readers of one child

The local container provides the same Shared child twice. Copying a borrow
preserves its signed interface, identity and lifetime.

```rust
let first = rust_option(owner.child()).unwrap();
let second = rust_option(owner.child()).unwrap();
let copied = first;
assert_eq!(first.as_raw(), copied.as_raw());

std::thread::scope(|scope| {
    let worker = scope.spawn(move || first.value());
    assert_eq!(copied.value(), 42);
    assert_eq!(worker.join().unwrap(), 42);
    assert_eq!(second.value(), 42);
});
```

The worker trace tracks the reborrow sent to the worker while the second
borrow stays live. The ordinary read result from the mutable receiver also
ends before the same-thread owner move in the Rust fixture.

The shared claims coexist. `child_mut()` uses `&mut self` and can only follow
the readers' last use. The trace explicitly finishes both shared edges. Rustc
chooses where the borrows end in the Rust example.
-/

private def childSlot : SlotId := ⟨1, 4⟩
private def childMutSlot : SlotId := ⟨1, 5⟩
private def firstChildGrant : ResultGrant := fieldGrant 4 childSlot .shared localMode .shared safeMode
private def secondChildGrant : ResultGrant := fieldGrant 5 childSlot .shared localMode .shared safeMode
private def childMutGrant : ResultGrant := fieldGrant 6 childMutSlot .exclusive localMode .exclusive safeMode
private def childContext : CheckedResults := fixtures
  [(childSlot, firstChildGrant.borrowSlot .ordinary),
    (childMutSlot, childMutGrant.borrowSlot .ordinary)]
  [(firstChildGrant, .ordinary), (secondChildGrant, .ordinary), (childMutGrant, .ordinary)]
private def firstChild : Borrow := ⟨.ordinary, safeMode, .result firstChildGrant⟩
private def secondChild : Borrow := ⟨.ordinary, safeMode, .result secondChildGrant⟩
private def childWriter : Tree := .writing field .exclusive ⟨.ordinary, safeMode, .result childMutGrant⟩ .idle

/-- Two checked calls to one slot have distinct live children. -/
private def reader : Tree := .reading field firstChild .idle .idle
private def readers : Tree := .reading field secondChild .idle reader

example : Trace childContext .exclusive root localMode State.start
    [.issue .ordinary (.result firstChildGrant), .issue .ordinary (.result secondChildGrant)]
    { State.start with borrows := readers } :=
  .next (.next .refl (.plain (.readIdle (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl, rfl, rfl, rfl⟩)
    trivial) trivial)) (.plain (.readMore (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl, rfl, rfl, rfl⟩)
    trivial) trivial)

example : claims .exclusive root readers =
    [(.shared, field), (.shared, field), (.shared, root)] := rfl

example : ¬ BorrowStep childContext .exclusive root localMode readers
    (.issue .ordinary (.result childMutGrant)) childWriter := by
  intro conflict
  cases conflict

example : Trace childContext .exclusive root localMode { State.start with borrows := readers }
    [.finish .ordinary, .finish .ordinary, .issue .ordinary (.result childMutGrant)]
    { State.start with borrows := childWriter } := by
  have finishSecond : Step childContext .exclusive root localMode { State.start with borrows := readers }
      (.finish .ordinary) { State.start with borrows := reader } :=
    .plain .endRead trivial
  have finishFirst : Step childContext .exclusive root localMode { State.start with borrows := reader }
      (.finish .ordinary) State.start :=
    .plain .endRead trivial
  exact .next (.next (.next .refl finishSecond) finishFirst)
    (.plain (.writeIdle (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial) trivial)

/-- A worker can borrow the first reader while the second reader stays live. -/
private def workerRead : Tree := .reading field secondChild .idle
  (.reading field firstChild (.reading field ⟨.worker, safeMode, .reborrow⟩ .idle .idle) .idle)

example : Trace childContext .exclusive root localMode { State.start with borrows := readers }
    [.issue .worker .reborrow, .finish .worker] { State.start with borrows := readers } := by
  have issue : BorrowStep childContext .exclusive root localMode readers (.issue .worker .reborrow) workerRead :=
    .inOlder (.inReader (.readIdle .reborrow rfl) trivial)
  exact .next (.next .refl (.plain issue trivial)) (.plain (.inOlder (.inReader .endRead trivial)) trivial)

/-!
## A Local facet selected from a Shared owner

`query_ref` keeps the receiver alive and selects a different signed interface
on the same object. The Shared owner can still provide Shared views. The Local
view may only be used on the calling thread.

```rust
let local = owner.query_ref::<IUnknown>()?;
assert!(local.same_object(owner.as_com_ref()));
std::thread::scope(|scope| {
    let shared = owner.as_com_ref();
    scope.spawn(move || shared.value()).join().unwrap()
});
```
-/

private def localReader : Tree := .reading root ⟨.ordinary, localMode, .facetSelection⟩ .idle .idle

example : BorrowStep CheckedResults.empty .exclusive root safeMode .idle (.issue .ordinary .facetSelection) localReader :=
  .readIdle (.select (by simp [Threading.WeakensTo, localMode])) trivial

example (workerMode : Threading) :
    ¬ BorrowStep CheckedResults.empty .exclusive root safeMode localReader (.issue .worker .reborrow)
      (.reading root ⟨.ordinary, localMode, .facetSelection⟩ (.reading root ⟨.worker, workerMode, .reborrow⟩ .idle .idle) .idle) := by
  intro issue
  cases issue with
  | inReader childStep =>
      have sync := read_worker_requires_sync (childStep.preserves .idle)
      simp [localMode] at sync

/-!
## A Shared parent and a Send-only child

The `SharedParent` in the [generated fixture](../../tests/com/integration-tests/exclusive_com.rs)
keeps a boxed child whose `IValueAbi` has Shared permissions. The Lean step's
`.shared` is receiver access. The boxed borrow source selects the Send-only facet for
the result slot. An exact reborrow keeps its original marker. The selected interface determines the
Rust bounds of the `&ITransferCell` result:

```rust
fn child(&self) -> ComRef<'_, ITransferCellAbi> {
    self.child.query_ref::<ITransferCellAbi>().unwrap()
}
```

The implementation witness starts with the boxed owner's signed `IValueAbi` and
supplies the borrow declared by the Send-only slot. The caller starts with that slot, so the
caller can read locally and a joined worker needs Sync from that borrow.
The Shared parent's mode belongs to the parent. The [compiler probe](../../tests/com/integration-tests/interface_wrapper_type_checks.rs)
rejects that worker move for the actual generated Shared parent's result.
-/

private def sendSlot : SlotId := ⟨3, 1⟩
private def sendGrant : ResultGrant := fieldGrant 7 sendSlot .shared safeMode .shared sendMode
private def sendContext : CheckedResults := fixtures
  [(sendSlot, sendGrant.borrowSlot .ordinary)] [(sendGrant, .ordinary)]
private def sendReader : Tree := .reading field ⟨.ordinary, sendMode, .result sendGrant⟩ .idle .idle

example : safeMode.WeakensTo sendMode := by
  simp [Threading.WeakensTo, safeMode, sendMode]

example : BorrowStep sendContext .shared root safeMode .idle (.issue .ordinary (.result sendGrant)) sendReader :=
  .readIdle (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial

example (workerMode : Threading) :
    ¬ BorrowStep sendContext .shared root safeMode sendReader (.issue .worker .reborrow)
      (.reading field ⟨.ordinary, sendMode, .result sendGrant⟩
        (.reading field ⟨.worker, workerMode, .reborrow⟩ .idle .idle) .idle) := by
  intro issue
  cases issue with
  | inReader childStep =>
      have sync := read_worker_requires_sync (childStep.preserves .idle)
      simp [sendMode] at sync

/-- A Local receiver simultaneously provides its two declared child result slots
(`shared_child` at Shared and `transfer_child` at Send-only) in one tree.
The Shared facet spawns and joins a worker while the Send-only facet remains
live; the Send-only facet itself cannot spawn a worker, and an undeclared
Sync-only result mode cannot be projected.
Matches [`local_shared_owner_borrows_two_interfaces_from_one_boxed_child`](../../tests/com/integration-tests/exclusive_com.rs).

```rust
let shared = receiver.shared_child();
let transfer = receiver.transfer_child();
assert_eq!(transfer.value(), 42);
std::thread::scope(|scope| {
    assert_eq!(scope.spawn(move || shared.value()).join().unwrap(), 42);
});
assert_eq!(transfer.value(), 42);
```
-/
private def sharedChildSlot : SlotId := ⟨4, 0⟩
private def transferChildSlot : SlotId := ⟨4, 1⟩
private def sharedGrant : ResultGrant := fieldGrant 8 sharedChildSlot .shared localMode .shared safeMode
private def transferGrant : ResultGrant := fieldGrant 9 transferChildSlot .shared localMode .shared sendMode
private def wrongTransferMode : ResultGrant := { transferGrant with mode := safeMode }
private def syncOnlyMode : ResultGrant := { transferGrant with mode := ⟨false, true⟩ }

/-- The negative controls supply the proposed grants, so exact slot lookup alone
rejects a Shared or Sync-only grant at the Send-only slot. -/
private def twoFacetContext : CheckedResults := fixtures
  [(sharedChildSlot, sharedGrant.borrowSlot .ordinary),
    (transferChildSlot, transferGrant.borrowSlot .ordinary)]
  [(sharedGrant, .ordinary), (transferGrant, .ordinary), (wrongTransferMode, .ordinary), (syncOnlyMode, .ordinary)]
private def sharedChild : Borrow := ⟨.ordinary, safeMode, .result sharedGrant⟩
private def transferChild : Borrow := ⟨.ordinary, sendMode, .result transferGrant⟩
private def twoFacets : Tree := .reading field transferChild .idle (.reading field sharedChild .idle .idle)

example : Trace twoFacetContext .shared root localMode State.start
    [.issue .ordinary (.result sharedGrant), .issue .ordinary (.result transferGrant), .issue .worker .reborrow,
      .finish .worker, .finish .ordinary, .finish .ordinary] State.start := by
  let sharedOnly := Tree.reading field sharedChild .idle .idle
  let worker := Tree.reading field ⟨.worker, safeMode, .reborrow⟩ .idle .idle
  let sharedWithWorker := Tree.reading field sharedChild worker .idle
  have borrowShared : BorrowStep twoFacetContext .shared root localMode .idle
      (.issue .ordinary (.result sharedGrant)) sharedOnly :=
    .readIdle (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial
  have borrowTransfer : BorrowStep twoFacetContext .shared root localMode sharedOnly
      (.issue .ordinary (.result transferGrant)) twoFacets :=
    .readMore (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial
  have runWorker : BorrowStep twoFacetContext .shared root localMode twoFacets (.issue .worker .reborrow)
      (.reading field transferChild .idle sharedWithWorker) :=
    .inOlder (.inReader (.readIdle .reborrow rfl) trivial)
  have joinWorker : BorrowStep twoFacetContext .shared root localMode
      (.reading field transferChild .idle sharedWithWorker) (.finish .worker) twoFacets :=
    .inOlder (.inReader .endRead trivial)
  exact .next (.next (.next (.next (.next (.next .refl (.plain borrowShared trivial)) (.plain borrowTransfer trivial))
    (.plain runWorker trivial)) (.plain joinWorker trivial)) (.plain .endRead trivial)) (.plain .endRead trivial)

/-- The Send-only edge cannot start a read worker while the Shared facet lives. -/
example (workerMode : Threading) :
    ¬ BorrowStep twoFacetContext .shared root localMode twoFacets (.issue .worker .reborrow)
      (.reading field transferChild (.reading field ⟨.worker, workerMode, .reborrow⟩ .idle .idle)
        (.reading field sharedChild .idle .idle)) := by
  intro issue
  cases issue with
  | inReader childStep =>
      have sync := read_worker_requires_sync (childStep.preserves .idle)
      simp [transferChild, sendMode] at sync

/-- The Shared sibling does not authorize an incorrectly signed second result. -/
example : ¬ BorrowStep twoFacetContext .shared root localMode (.reading field sharedChild .idle .idle)
    (.issue .ordinary (.result wrongTransferMode))
    (.reading field ⟨.ordinary, safeMode, .result wrongTransferMode⟩ .idle (.reading field sharedChild .idle .idle)) := by
  intro step
  have valid := step.preserves (.reading (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial .idle .idle)
  cases valid with
  | reading origin _ _ _ =>
      obtain ⟨_, _, _, delivery, _, matched⟩ := origin.result_matches_grant
      cases delivery <;> exact (by decide : ¬ twoFacetContext.select wrongTransferMode _ = some wrongTransferMode.borrowCase) matched.1

example : ¬ BorrowOrigin twoFacetContext root localMode .shared field .shared
    ⟨.ordinary, ⟨false, true⟩, .result syncOnlyMode⟩ := by
  intro origin
  obtain ⟨_, _, _, delivery, _, matched⟩ := origin.result_matches_grant
  cases delivery <;> exact (by decide : ¬ twoFacetContext.select syncOnlyMode _ = some syncOnlyMode.borrowCase) matched.1

/-!
## Inherited borrows from a derived mutable receiver

`DerivedExclusiveChild` implements the first base's ordinary and scoped methods.
The generated ordinary method is available through the derived wrapper.
The declaring base's scoped helper accepts a reborrow of the derived
`ComMut` through the generated first-base witness. This is the implementation
and caller in `tests/com/integration-tests/exclusive_com.rs`.

```rust
let mut derived = owner.as_com_mut();
let read = rust_option(derived.child_read()).unwrap();
std::thread::scope(|scope| scope.spawn(move || assert_eq!(read.value(), 42)).join().unwrap());

IExclusiveChildAbi::with_child_visit(derived.as_com_mut(), |child| {
    let mut child = rust_option(child).unwrap();
    std::thread::scope(|scope| scope.spawn(move || child.set(73)).join().unwrap())
});
assert_eq!(rust_option(derived.child_read()).unwrap().value(), 73);
```

Both routes use the same exclusive receiver authority and project the same
child path. Both results reborrow for a worker that joins before the
ordinary result or the scoped continuation can finish.
Rust's generated bindings establish the physical prefix and tie the
ordinary borrow to the receiver. The compiler probes also reject calling
`borrow.reset()` before the last use of the read borrow and returning the
scoped borrow from `|child| child`. Lean checks the authority trace for the
accepted calls.
-/

private def inheritedRead : ResultGrant := fieldGrant 10 ⟨5, 0⟩ .exclusive localMode .shared safeMode
private def inheritedCallbackGrant : ResultGrant := fieldGrant 11 ⟨5, 1⟩ .exclusive localMode .exclusive safeMode
private def inheritedContext : CheckedResults := fixtures
  [(inheritedRead.slot, inheritedRead.borrowSlot .ordinary),
    (inheritedCallbackGrant.slot, inheritedCallbackGrant.borrowSlot .callback)]
  [(inheritedRead, .ordinary), (inheritedCallbackGrant, .callback)]

private def inheritedCallback : Borrow := ⟨.callback, safeMode, .result inheritedCallbackGrant⟩
private def inheritedCallbackTree : Tree := .writing field .exclusive inheritedCallback .idle
private def inheritedRunning : Tree := .writing field .exclusive inheritedCallback
  (.writing field .exclusive ⟨.worker, safeMode, .reborrow⟩ .idle)

example : borrowSourceAccess .exclusive inheritedRunning = none := rfl

example : ¬ BorrowStep inheritedContext .exclusive root localMode inheritedRunning (.finishResult inheritedCallbackGrant) .idle := by
  intro finish
  have idle := (ending_exclusive finish).1
  cases idle

private def inheritedReadBorrow : Borrow := ⟨.ordinary, safeMode, .result inheritedRead⟩
private def inheritedReadTree : Tree := .writing field .shared inheritedReadBorrow .idle
private def inheritedReadRunning : Tree :=
  .writing field .shared inheritedReadBorrow (.reading field ⟨.worker, safeMode, .reborrow⟩ .idle .idle)

example : Trace inheritedContext .exclusive root localMode State.start
    [.issue .ordinary (.result inheritedRead), .issue .worker .reborrow, .finish .worker,
      .finish .ordinary, .issue .callback (.result inheritedCallbackGrant), .issue .worker .reborrow,
      .finish .worker, .finishResult inheritedCallbackGrant]
    ⟨.idle, (observed inheritedCallbackTree inheritedCallbackGrant .running).progress.record inheritedCallbackGrant.invocation
      .finished⟩ := by
  have read : BorrowStep inheritedContext .exclusive root localMode .idle
      (.issue .ordinary (.result inheritedRead)) inheritedReadTree :=
    .writeIdle (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial
  have spawnRead : BorrowStep inheritedContext .exclusive root localMode inheritedReadTree
      (.issue .worker .reborrow) inheritedReadRunning :=
    .inWriter (.readIdle .reborrow rfl) trivial
  have joinRead : BorrowStep inheritedContext .exclusive root localMode inheritedReadRunning
      (.finish .worker) inheritedReadTree :=
    .inWriter .endRead trivial
  have endRead : BorrowStep inheritedContext .exclusive root localMode inheritedReadTree (.finish .ordinary) .idle :=
    .endWrite
  have enter : BorrowStep inheritedContext .exclusive root localMode .idle
      (.issue .callback (.result inheritedCallbackGrant)) inheritedCallbackTree :=
    .writeIdle (fieldOrigin (delivery := .callback) ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial
  have spawn : BorrowStep inheritedContext .exclusive root localMode inheritedCallbackTree
      (.issue .worker .reborrow) inheritedRunning :=
    .inWriter (.writeIdle .reborrow rfl) trivial
  have start := Trace.next (Trace.refl (state := State.start)) (Step.plain read trivial)
  have ordinary := Trace.next (Trace.next (Trace.next start (.plain spawnRead trivial))
    (.plain joinRead trivial)) (.plain endRead trivial)
  exact .next (.next (.next
    (.next ordinary (.enter enter (fun independent => False.elim (independent rfl)) rfl))
    (.plain spawn trivial)) (.plain (.inWriter .endWrite trivial) trivial)) (.finish .endWrite rfl)

/-!
## One ordinary method with Read, Own and Edit

The [native C caller](../../tests/com/integration-tests/fixtures/native-c-abi/native/caller.c)
calls `INativeBoxedActions.access` in that order. Every call reserves an exclusive
receiver. Read and Own select the same value, while Edit selects a mutable child.
The provider supplies a cloned strong credit only in the owning case.
-/
namespace NativeAccess

private def method : SlotId := ⟨21, 6⟩
private def value : Wire.Identity := ⟨22, 31⟩
private def actions : Wire.Identity := ⟨21, 19⟩
private def variants : Wire.Cases := .tagged [
  .borrowed .shared localMode value,
  .borrowed .exclusive localMode actions,
  .sharedOwner value]
private def slot : ResultSlot := ⟨.exclusive, .ordinary, .fallible, variants⟩

private def read : ResultGrant :=
  { fieldGrant 40 method .exclusive localMode .shared localMode with
    tag := some 0, identity := value, pair := ⟨11, 71⟩ }
private def edit : ResultGrant :=
  { fieldGrant 42 method .exclusive localMode .exclusive localMode with
    tag := some 1, identity := actions, pair := ⟨12, 72⟩,
    borrowSource := root.descend [1], borrowSourceObject := 12 }

/-- All three invocations resolve to the same slot. Only the two borrow
cases have a grant. Own instead owes the transferred credit at object 11. -/
private def context : CheckedResults :=
  { fixtures [(method, slot)] [(read, .ordinary), (edit, .ordinary)] with
    invokedSlot := fun i => if [40, 41, 42].contains i then some method else none }

private theorem readGrant : context.MatchesGrant read .ordinary := ⟨rfl, rfl, rfl, rfl, rfl⟩
private theorem editGrant : context.MatchesGrant edit .ordinary := ⟨rfl, rfl, rfl, rfl, rfl⟩

/-- Decode the active Ok arm against the declaration selected by this call.
The result's inner tag fixes the authority on the supplied pair. -/
private def decode (invocation : Nat) (tag : Int) (pair : Wire.PresentPair) :=
  (context.invokedSlot invocation >>= context.slots).map fun declared =>
    Wire.completeMethodResult 0
      (fun () => declared.cases.complete declared.delivery.direction (some tag)
        context.identityAt (fun () => pair.toRaw)) (fun () => 0)

theorem read_own_edit :
    [decode 40 0 read.pair, decode 41 2 read.pair, decode 42 1 edit.pair] =
      [some (.accepted (some (.borrowed .shared read.pair))),
       some (.accepted (some (.owned (.shared read.pair)))),
       some (.accepted (some (.borrowed .exclusive edit.pair)))] ∧
    Trace context .exclusive root localMode State.start
      [.issue .ordinary (.result read), .finish .ordinary,
       .issue .ordinary (.result edit), .finish .ordinary] State.start := by
  have takeRead : BorrowStep context .exclusive root localMode .idle (.issue .ordinary (.result read))
      (.writing field .shared ⟨.ordinary, localMode, .result read⟩ .idle) :=
    .writeIdle (.receiverResult readGrant ⟨[0], rfl⟩ (fun _ => Threading.weakens_refl _)) trivial
  have takeEdit : BorrowStep context .exclusive root localMode .idle (.issue .ordinary (.result edit))
      (.writing edit.borrowSource .exclusive ⟨.ordinary, localMode, .result edit⟩ .idle) :=
    .writeIdle (.receiverResult editGrant ⟨[1], rfl⟩ (fun _ => Threading.weakens_refl _)) trivial
  exact ⟨rfl, .next (.next (.next (.next .refl (.plain takeRead trivial))
    (.plain .endWrite trivial)) (.plain takeEdit trivial)) (.plain .endWrite trivial)⟩

/-- Publication moves the existing cloned credit. Releasing that owner
leaves the original source live. The same transfer cannot be published twice. -/
theorem own_settles_once :
    let initial : SharedCustody.World := fun _ => Shared.State.initial
    let cloned := SharedCustody.update initial 11 ⟨2, 0, 0, .live⟩
    let custody := SharedCustody.CloneStrong 2 read.pair initial read.pair
    ∃ accepted, decode 41 2 read.pair = some accepted ∧
      SharedCustody.TransferStep (Output.complete accepted []) custody 2 read.pair
        .inFlight cloned .published cloned ∧
      (∀ next after, ¬ SharedCustody.TransferStep (Output.complete accepted []) custody 2 read.pair
        .published cloned next after) ∧
      ∃ released, SharedCustody.StepAt 2 11 .releaseStrong cloned released ∧
        (released 11).strong = 1 := by
  exact ⟨.accepted (some (.owned (.shared read.pair))), rfl,
    .publish ⟨rfl, .ofLocal (.retainStrong (by decide) (by decide))⟩ rfl,
    fun _ _ => SharedCustody.no_repeat_settlement (by decide),
    _, .ofLocal (.releaseStrong (by decide)), rfl⟩

/-- Even a supplier offering Edit on Read's ordinal cannot authorize it.
An owning arm precludes the entire table for inputs and scoped callbacks. -/
example : context.select { edit with tag := some 0 } .ordinary ≠ some edit.borrowCase ∧
    variants.select .ordinary (some (-1)) = none ∧ variants.select .ordinary (some 3) = none ∧
    variants.select .input (some 0) = none ∧ variants.select .callback (some 0) = none := by decide

example (readPair : Unit → Wire.RawPair) :
    variants.complete .ordinary (some 3) context.identityAt readPair = .rejected .invalidTag none ∧
    (Wire.Cases.tagged [.copied]).complete .ordinary (some 0) context.identityAt readPair = .accepted none :=
  ⟨rfl, rfl⟩

end NativeAccess
end ComProof.BorrowExamples
