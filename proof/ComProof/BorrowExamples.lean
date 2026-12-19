import ComProof.Boxed
import ComProof.SharedCustody
import ComProof.Wire

/-!
# Borrow witness traces

These examples instantiate the generic transitions with receiver and child
paths. [BorrowCall](BorrowCall.lean) checks argument and receiver reservations
across method calls. These examples fail to elaborate if a positive step is removed or a
negative example stops following from the rules. A native endpoint must still
implement the trace with valid generated bindings and pointer provenance.
-/

namespace ComProof.BorrowExamples

open Borrow

/-- The local parent remains on its creating thread. -/
private def localMode : Threading := ⟨false, false⟩

/-- The thread-safe ordinary child can issue a shared worker borrow. -/
private def safeMode : Threading := ⟨true, true⟩

/-- The borrowed child can send its exclusive borrow to a worker. -/
private def sendMode : Threading := ⟨true, false⟩

/-- The caller's root and its field path. -/
private def root : Place := Place.root 0
private def field : Place := root.descend [0]

/-- Fixture declarations and the separately supplied live grants. -/
private def fixtures (slots : List (SlotId × ResultSlot))
    (grants : List ResultGrant) : CheckedResults :=
  ⟨fun slot => (slots.find? fun entry => entry.1 == slot).map Prod.snd,
    fun grant => grants.contains grant = true,
    fun table => (grants.find? fun entry => entry.pair.tableWord == table).map (fun entry => entry.identity),
    fun call => (grants.find? fun entry => entry.invocation == call).map (fun entry => entry.slot)⟩

/-- The implementation provides a selected field facet under the receiver borrow. -/
private def fieldGrant (call : Nat) (slot : SlotId) (receiverAccess : Access)
    (receiverMode : Threading) (access : Access) (mode : Threading) : ResultGrant :=
  ⟨call, slot, root, receiverAccess, receiverMode, 10, field, 11, access, mode,
    ⟨7 + slot.declaringInterface, slot.ordinal⟩, ⟨11, 100 + 32 * slot.declaringInterface + slot.ordinal⟩, some 1⟩

/-- Checked field results keep their receiver's authority tree. -/
private theorem fieldOrigin {context : CheckedResults} {call slot receiverAccess receiverMode access mode}
    (matched : context.MatchesGrant (fieldGrant call slot receiverAccess receiverMode access mode)) :
    BorrowOrigin context root receiverMode receiverAccess field access
      ⟨.ordinary, mode, .result (fieldGrant call slot receiverAccess receiverMode access mode)⟩ :=
  .receiverResult matched ⟨[0], rfl⟩ (fun same => False.elim ((by decide : field ≠ root) same))

private def readSlot : SlotId := ⟨1, 5⟩
private def readGrant : ResultGrant := fieldGrant 1 readSlot .exclusive localMode .shared safeMode
private def readContext : CheckedResults := fixtures
  [(readSlot, readGrant.borrowSlot .plain)] [readGrant]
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

example : Boxed.Reachable readContext localMode root 0 (.owned 0 readResult) :=
  .next .publish (.borrow (.writeIdle (fieldOrigin ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial))

example : borrowSourceAccess .exclusive readResult = none ∧
    claims .exclusive root readResult = [(.shared, field)] := ⟨rfl, rfl⟩

example : ¬ Boxed.Step readContext localMode root (.owned 0 readResult) .destroy .destroyed := by
  intro destroy
  have idle := Boxed.owner_action_requires_idle destroy (by decide)
  contradiction

example : ¬ Boxed.Step readContext localMode root (.owned 0 readResult) (.transfer 0) (.ownedStart 0) := by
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
  have issued : Boxed.Reachable readContext localMode root 0 (.owned 0 readResult) :=
    .next .publish (.borrow (.writeIdle (fieldOrigin ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial))
  have ended : Boxed.Reachable readContext localMode root 0 (.ownedStart 0) :=
    .next issued (.borrow .endWrite)
  have moved := Boxed.Reachable.next ended (.transfer (Or.inl rfl))
  exact .next moved .destroy

/-!
## Borrows from moved inputs

The [moved_inputs_support_receiver_bound_borrows](../../tests/com/integration-tests/exclusive_com.rs)
fixture stores a transferred box in the receiver before returning a borrow.
The stored child then has the same authority path as an existing field.
An implementation-local owner cannot back an escaping result.
-/


private def storeSlot : SlotId := ⟨1, 2⟩
private def storeGrant : ResultGrant := fieldGrant 14 storeSlot .exclusive localMode .shared safeMode
private def storeContext : CheckedResults := fixtures
  [(storeSlot, storeGrant.borrowSlot .plain)] [storeGrant]
private def storedRead : Tree := .writing field .shared ⟨.ordinary, safeMode, .result storeGrant⟩ .idle

example : Trace storeContext .exclusive root localMode .idle
    [.issue .ordinary (.result storeGrant), .finish .ordinary] .idle := by
  have enter : BorrowStep storeContext .exclusive root localMode .idle (.issue .ordinary (.result storeGrant)) storedRead :=
    .writeIdle (fieldOrigin ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial
  exact .next (.next .refl enter) .endWrite

example : borrowSourceAccess .exclusive storedRead = none := rfl

/-- A box local to the method is outside the receiver's authority tree. -/
example {context : CheckedResults} {grant : ResultGrant}
    (independent : grant.receiver.rootId ≠ grant.borrowSource.rootId) :
    ¬ BorrowOrigin context receiver mode taken grant.borrowSource grant.access
      ⟨.ordinary, grant.mode, .result grant⟩ := by
  intro issued
  obtain ⟨_, fields, projection⟩ := issued.result_within_receiver
  exact independent (congrArg Place.rootId projection).symm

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

private def childSlot : SlotId := ⟨1, 3⟩
private def childMutSlot : SlotId := ⟨1, 4⟩
private def firstChildGrant : ResultGrant := fieldGrant 4 childSlot .shared localMode .shared safeMode
private def secondChildGrant : ResultGrant := fieldGrant 5 childSlot .shared localMode .shared safeMode
private def childMutGrant : ResultGrant := fieldGrant 6 childMutSlot .exclusive localMode .exclusive safeMode
private def childContext : CheckedResults := fixtures
  [(childSlot, firstChildGrant.borrowSlot .plain),
    (childMutSlot, childMutGrant.borrowSlot .fallible)]
  [firstChildGrant, secondChildGrant, childMutGrant]
private def firstChild : Borrow := ⟨.ordinary, safeMode, .result firstChildGrant⟩
private def secondChild : Borrow := ⟨.ordinary, safeMode, .result secondChildGrant⟩
private def childWriter : Tree := .writing field .exclusive ⟨.ordinary, safeMode, .result childMutGrant⟩ .idle

/-- Two checked calls to one slot have distinct live children. -/
private def reader : Tree := .reading field firstChild .idle .idle
private def readers : Tree := .reading field secondChild .idle reader

example : Trace childContext .exclusive root localMode .idle
    [.issue .ordinary (.result firstChildGrant), .issue .ordinary (.result secondChildGrant)]
    readers :=
  .next (.next .refl (.readIdle (fieldOrigin ⟨rfl, rfl, rfl, rfl, rfl⟩)
    trivial)) (.readMore (fieldOrigin ⟨rfl, rfl, rfl, rfl, rfl⟩)
    trivial)

example : claims .exclusive root readers =
    [(.shared, field), (.shared, field), (.shared, root)] := rfl

example : ¬ BorrowStep childContext .exclusive root localMode readers
    (.issue .ordinary (.result childMutGrant)) childWriter := by
  intro conflict
  cases conflict

example : Trace childContext .exclusive root localMode readers
    [.finish .ordinary, .finish .ordinary, .issue .ordinary (.result childMutGrant)]
    childWriter := by
  have finishSecond : BorrowStep childContext .exclusive root localMode readers
      (.finish .ordinary) reader :=
    .endRead
  have finishFirst : BorrowStep childContext .exclusive root localMode reader
      (.finish .ordinary) .idle :=
    .endRead
  exact .next (.next (.next .refl finishSecond) finishFirst)
    (.writeIdle (fieldOrigin ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial)

/-- A worker can borrow the first reader while the second reader stays live. -/
private def workerRead : Tree := .reading field secondChild .idle
  (.reading field firstChild (.reading field ⟨.worker, safeMode, .reborrow⟩ .idle .idle) .idle)

example : Trace childContext .exclusive root localMode readers
    [.issue .worker .reborrow, .finish .worker] readers := by
  have issue : BorrowStep childContext .exclusive root localMode readers (.issue .worker .reborrow) workerRead :=
    .inOlder (.inReader (.readIdle .reborrow rfl))
  exact .next (.next .refl issue) (.inOlder (.inReader .endRead))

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
  [(sendSlot, sendGrant.borrowSlot .plain)] [sendGrant]
private def sendReader : Tree := .reading field ⟨.ordinary, sendMode, .result sendGrant⟩ .idle .idle

example : safeMode.WeakensTo sendMode := by
  simp [Threading.WeakensTo, safeMode, sendMode]

example : BorrowStep sendContext .shared root safeMode .idle (.issue .ordinary (.result sendGrant)) sendReader :=
  .readIdle (fieldOrigin ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial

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
  [(sharedChildSlot, sharedGrant.borrowSlot .plain),
    (transferChildSlot, transferGrant.borrowSlot .plain)]
  [sharedGrant, transferGrant, wrongTransferMode, syncOnlyMode]
private def sharedChild : Borrow := ⟨.ordinary, safeMode, .result sharedGrant⟩
private def transferChild : Borrow := ⟨.ordinary, sendMode, .result transferGrant⟩
private def twoFacets : Tree := .reading field transferChild .idle (.reading field sharedChild .idle .idle)

example : Trace twoFacetContext .shared root localMode .idle
    [.issue .ordinary (.result sharedGrant), .issue .ordinary (.result transferGrant), .issue .worker .reborrow,
      .finish .worker, .finish .ordinary, .finish .ordinary] .idle := by
  let sharedOnly := Tree.reading field sharedChild .idle .idle
  let worker := Tree.reading field ⟨.worker, safeMode, .reborrow⟩ .idle .idle
  let sharedWithWorker := Tree.reading field sharedChild worker .idle
  have borrowShared : BorrowStep twoFacetContext .shared root localMode .idle
      (.issue .ordinary (.result sharedGrant)) sharedOnly :=
    .readIdle (fieldOrigin ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial
  have borrowTransfer : BorrowStep twoFacetContext .shared root localMode sharedOnly
      (.issue .ordinary (.result transferGrant)) twoFacets :=
    .readMore (fieldOrigin ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial
  have runWorker : BorrowStep twoFacetContext .shared root localMode twoFacets (.issue .worker .reborrow)
      (.reading field transferChild .idle sharedWithWorker) :=
    .inOlder (.inReader (.readIdle .reborrow rfl))
  have joinWorker : BorrowStep twoFacetContext .shared root localMode
      (.reading field transferChild .idle sharedWithWorker) (.finish .worker) twoFacets :=
    .inOlder (.inReader .endRead)
  exact .next (.next (.next (.next (.next (.next .refl borrowShared) borrowTransfer)
    runWorker) joinWorker) .endRead) .endRead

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
  have valid := step.preserves (.reading (fieldOrigin ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial .idle .idle)
  cases valid with
  | reading origin _ _ _ =>
      obtain ⟨_, _, _, _, matched⟩ := origin.result_matches_grant
      exact (by decide : ¬ twoFacetContext.select wrongTransferMode = some wrongTransferMode.borrowCase) matched.1

example : ¬ BorrowOrigin twoFacetContext root localMode .shared field .shared
    ⟨.ordinary, ⟨false, true⟩, .result syncOnlyMode⟩ := by
  intro origin
  obtain ⟨_, _, _, _, matched⟩ := origin.result_matches_grant
  exact (by decide : ¬ twoFacetContext.select syncOnlyMode = some syncOnlyMode.borrowCase) matched.1

/-!
## Inherited borrows from a derived mutable receiver

The [derived_mutable_borrow_uses_inherited_child_results](../../tests/com/integration-tests/exclusive_com.rs)
fixture selects the base receiver's slots through an inherited wrapper.
Both methods reserve exclusive receiver access. The selected read or
write permission determines which worker reborrow the child can supply.
In [mutable_child_borrow_lasts_through_joined_worker](../../tests/com/integration-tests/exclusive_com.rs),
the caller joins the worker before using the child again.
-/

private def inheritedRead : ResultGrant := fieldGrant 10 ⟨5, 0⟩ .exclusive localMode .shared safeMode
private def inheritedWriteGrant : ResultGrant := fieldGrant 11 ⟨5, 1⟩ .exclusive localMode .exclusive safeMode
private def inheritedContext : CheckedResults := fixtures
  [(inheritedRead.slot, inheritedRead.borrowSlot .plain),
    (inheritedWriteGrant.slot, inheritedWriteGrant.borrowSlot .plain)]
  [inheritedRead, inheritedWriteGrant]

private def inheritedWrite : Borrow := ⟨.ordinary, safeMode, .result inheritedWriteGrant⟩
private def inheritedWriteTree : Tree := .writing field .exclusive inheritedWrite .idle
private def inheritedRunning : Tree := .writing field .exclusive inheritedWrite
  (.writing field .exclusive ⟨.worker, safeMode, .reborrow⟩ .idle)

example : borrowSourceAccess .exclusive inheritedRunning = none := rfl

example : ¬ BorrowStep inheritedContext .exclusive root localMode inheritedRunning (.finish .ordinary) .idle := by
  intro finish
  have idle := (ending_exclusive finish).1
  cases idle

private def inheritedReadBorrow : Borrow := ⟨.ordinary, safeMode, .result inheritedRead⟩
private def inheritedReadTree : Tree := .writing field .shared inheritedReadBorrow .idle
private def inheritedReadRunning : Tree :=
  .writing field .shared inheritedReadBorrow (.reading field ⟨.worker, safeMode, .reborrow⟩ .idle .idle)

example : Trace inheritedContext .exclusive root localMode .idle
    [.issue .ordinary (.result inheritedRead), .issue .worker .reborrow, .finish .worker,
      .finish .ordinary, .issue .ordinary (.result inheritedWriteGrant), .issue .worker .reborrow,
      .finish .worker, .finish .ordinary] .idle := by
  have read : BorrowStep inheritedContext .exclusive root localMode .idle
      (.issue .ordinary (.result inheritedRead)) inheritedReadTree :=
    .writeIdle (fieldOrigin ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial
  have spawnRead : BorrowStep inheritedContext .exclusive root localMode inheritedReadTree
      (.issue .worker .reborrow) inheritedReadRunning :=
    .inWriter (.readIdle .reborrow rfl)
  have joinRead : BorrowStep inheritedContext .exclusive root localMode inheritedReadRunning
      (.finish .worker) inheritedReadTree :=
    .inWriter .endRead
  have endRead : BorrowStep inheritedContext .exclusive root localMode inheritedReadTree (.finish .ordinary) .idle :=
    .endWrite
  have enter : BorrowStep inheritedContext .exclusive root localMode .idle
      (.issue .ordinary (.result inheritedWriteGrant)) inheritedWriteTree :=
    .writeIdle (fieldOrigin ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial
  have spawn : BorrowStep inheritedContext .exclusive root localMode inheritedWriteTree
      (.issue .worker .reborrow) inheritedRunning :=
    .inWriter (.writeIdle .reborrow rfl)
  have first := Trace.next (Trace.next (Trace.next (Trace.next .refl read) spawnRead) joinRead) endRead
  exact .next (.next (.next (.next first enter) spawn) (.inWriter .endWrite)) .endWrite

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
private def slot : ResultSlot := ⟨.exclusive, .fallible, variants⟩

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
  { fixtures [(method, slot)] [read, edit] with
    invokedSlot := fun i => if [40, 41, 42].contains i then some method else none }

private theorem readGrant : context.MatchesGrant read := ⟨rfl, rfl, rfl, rfl, rfl⟩
private theorem editGrant : context.MatchesGrant edit := ⟨rfl, rfl, rfl, rfl, rfl⟩

/-- Decode the active Ok arm against the declaration selected by this call.
The result's inner tag fixes the authority on the supplied pair. -/
private def decode (invocation : Nat) (tag : Int) (pair : Wire.PresentPair) :=
  (context.invokedSlot invocation >>= context.slots).map fun declared =>
    Wire.completeMethodResult 0
      (fun () => declared.cases.complete .result (some tag)
        context.identityAt (fun () => pair.toRaw)) (fun () => 0)

theorem read_own_edit :
    [decode 40 0 read.pair, decode 41 2 read.pair, decode 42 1 edit.pair] =
      [some (.accepted (some (.borrowed .shared read.pair))),
       some (.accepted (some (.owned (.shared read.pair)))),
       some (.accepted (some (.borrowed .exclusive edit.pair)))] ∧
    Trace context .exclusive root localMode .idle
      [.issue .ordinary (.result read), .finish .ordinary,
       .issue .ordinary (.result edit), .finish .ordinary] .idle := by
  have takeRead : BorrowStep context .exclusive root localMode .idle (.issue .ordinary (.result read))
      (.writing field .shared ⟨.ordinary, localMode, .result read⟩ .idle) :=
    .writeIdle (.receiverResult readGrant ⟨[0], rfl⟩ (fun _ => Threading.weakens_refl _)) trivial
  have takeEdit : BorrowStep context .exclusive root localMode .idle (.issue .ordinary (.result edit))
      (.writing edit.borrowSource .exclusive ⟨.ordinary, localMode, .result edit⟩ .idle) :=
    .writeIdle (.receiverResult editGrant ⟨[1], rfl⟩ (fun _ => Threading.weakens_refl _)) trivial
  exact ⟨rfl, .next (.next (.next (.next .refl takeRead)
    .endWrite) takeEdit) .endWrite⟩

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
An owning arm precludes the entire table for inputs. -/
example : context.select { edit with tag := some 0 } ≠ some edit.borrowCase ∧
    variants.select .result (some (-1)) = none ∧ variants.select .result (some 3) = none ∧
    variants.select .input (some 0) = none := by decide

example (readPair : Unit → Wire.RawPair) :
    variants.complete .result (some 3) context.identityAt readPair = .rejected .invalidTag none ∧
    (Wire.Cases.tagged [.copied]).complete .result (some 0) context.identityAt readPair = .accepted none :=
  ⟨rfl, rfl⟩

end NativeAccess
end ComProof.BorrowExamples
