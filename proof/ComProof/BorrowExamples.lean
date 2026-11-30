import ComProof.Boxed
import ComProof.Wire

/-!
# Borrow witness traces

These examples instantiate the generic transitions with actual lender and child
paths. They fail to elaborate if a positive step is accidentally removed or a
negative example stops following from the rules. A native endpoint must still
implement the trace with valid generated bindings and pointer provenance.
-/

namespace ComProof.BorrowExamples

open Borrow

/-- The local parent remains on its creating thread. -/
private def localMode : Threading := ⟨false, false⟩

/-- The thread-safe ordinary child can issue a shared worker loan. -/
private def safeMode : Threading := ⟨true, true⟩

/-- The guarded child can send its exclusive loan to a worker. -/
private def sendMode : Threading := ⟨true, false⟩

/-- The caller's root and its field path. -/
private def root : Place := Place.root 0
private def field : Place := root.descend [0]

/-- Fixture declarations and the separately supplied live grants. -/
private def fixtures (slots : List (SlotId × ResultSlot))
    (grants : List (ResultGrant × ResultDelivery)) : CheckedResults :=
  ⟨fun slot => (slots.find? fun entry => entry.1 == slot).map Prod.snd,
    fun grant delivery => grants.contains (grant, delivery) = true⟩

/-- The provider admits a selected field facet under the receiver borrow. -/
private def fieldGrant (call : Nat) (slot : SlotId) (receiverAccess : Access)
    (receiverMode : Threading) (access : Access) (mode : Threading) : ResultGrant :=
  ⟨call, slot, root, receiverAccess, receiverMode, 10, field, 11, access, access, mode⟩

/-- Checked field results keep their receiver's authority tree. -/
private theorem fieldOrigin {context : CheckedResults} {call slot receiverAccess receiverMode access mode delivery}
    (admitted : context.Admits (fieldGrant call slot receiverAccess receiverMode access mode) delivery) :
    LoanOrigin context root receiverMode receiverAccess field access
      ⟨delivery.scope, mode, .result (fieldGrant call slot receiverAccess receiverMode access mode)⟩ :=
  .receiverResult admitted ⟨[0], rfl⟩ (fun same => False.elim ((by decide : field ≠ root) same))

/-- A receiver-bound field reservation can use the ambient access. The step's
read/write constructor still checks which receiver borrow was taken. -/
private theorem fieldIssue {call slot receiverAccess receiverMode access mode ambient} {delivery : ResultDelivery} :
    (Loan.mk delivery.scope mode (.result (fieldGrant call slot receiverAccess receiverMode access mode))).permitsIssue ambient access := by
  cases delivery <;> exact ⟨trivial, fun different => False.elim (different rfl)⟩

private def readSlot : SlotId := ⟨1, 6⟩
private def readGrant : ResultGrant := fieldGrant 1 readSlot .exclusive localMode .shared safeMode
private def readContext : CheckedResults := fixtures
  [(readSlot, ⟨.exclusive, .shared, safeMode, .ordinary⟩)] [(readGrant, .ordinary)]
private def readLoan : Loan := ⟨.ordinary, safeMode, .result readGrant⟩

/-!
## A shared result from a mutable receiver

The provider owns the thread-safe child in a field. Even a read-only
loan from `child_read` keeps the mutable receiver borrowed.

```rust
struct Container {
    child: Option<ComBox<IValueAbi>>,
}

impl Container {
    fn child_read(&mut self) -> Option<ComRef<'_, IValueAbi>> {
        self.child.as_ref().map(ComBox::as_com_ref)
    }
}
```

The COM fixture `Container::child_read` in
`tests/com/integration-tests/exclusive_com.rs` has a `&mut self` receiver and
returns `Option<ComRef<'_, IValueAbi>>`. The Rust probe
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
loan ends, even when the child occupies separate storage.

The successful path through the COM fixture uses the returned child before
removing it. Here `container` already owns a child with value `57`.

```rust
let child = container.child_read().unwrap();      // Acquire the checked result.
assert_eq!(child.value(), Ok(57));                // Last use of the read loan.
container.remove().unwrap();                     // Destroy the child after the loan.
```

The final proof ends the checked loan before moving and destroying the
parent. The generated caller supplies native dispatch, status and decoding
before the available child loan enters the tree.
-/

/-- Ordinary native output comes from an exclusive receiver and is read-only.
The parent can resume only once the new borrower releases the result. -/
private def readResult : Tree := .writing field .shared readLoan .idle

example : Boxed.Reachable readContext localMode root 0 (.owned 0 readResult) :=
  .next .publish (.borrow (.writeIdle (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl⟩) (fieldIssue (delivery := .ordinary))))

example : lenderAccess .exclusive readResult = none ∧
    claims .exclusive root readResult = [(.shared, field)] := ⟨rfl, rfl⟩

example : ¬ Boxed.Step readContext localMode root (.owned 0 readResult) .destroy .destroyed := by
  intro destroy
  have idle := Boxed.owner_action_requires_idle destroy (by decide)
  contradiction

example : ¬ Boxed.Step readContext localMode root (.owned 0 readResult) (.transfer 0) (.owned 0 .idle) := by
  intro transfer
  have idle := Boxed.owner_action_requires_idle transfer (by decide)
  contradiction

/-- A Send-only owner can move to another holder. The Rust integration
test moves an `ITransferCellAbi` box into a joined worker. -/
example : Boxed.Step readContext sendMode root (.owned 0 .idle) (.transfer 1) (.owned 1 .idle) :=
  .transfer (Or.inr rfl)

/-- A Sync-only owner may lend shared access across threads. The Rust
type-check test rejects moving such an owner into a spawned worker. -/
example : ¬ Boxed.Step readContext ⟨false, true⟩ root (.owned 0 .idle) (.transfer 1) (.owned 1 .idle) := by
  intro step
  cases step with
  | transfer authority => simp at authority

example : Boxed.Reachable readContext localMode root 0 .destroyed := by
  have issued : Boxed.Reachable readContext localMode root 0 (.owned 0 readResult) :=
    .next .publish (.borrow (.writeIdle (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl⟩) (fieldIssue (delivery := .ordinary))))
  have ended : Boxed.Reachable readContext localMode root 0 (.owned 0 .idle) :=
    .next issued (.borrow .endWrite)
  have moved := Boxed.Reachable.next ended (.transfer (Or.inl rfl))
  exact .next moved .destroy

/-!
## Loans from moved inputs

[`moved_inputs_support_receiver_and_scoped_loans`](../../tests/com/integration-tests/exclusive_com.rs#L314)
exercises both providers below. The ordinary result borrows stored state and
uses its own `store_and_read` slot with the same receiver reservation as
`child_read`. The scoped
provider lends while its local owner lives. The higher-ranked continuation
ends the loan before the local can drop. The corresponding
[compiler checks in `interface_wrappers_cannot_replace_pointer_pair`](../../tests/com/integration-tests/interface_wrapper_type_checks.rs#L284)
reject giving the caller a direct loan from a local box or returning the
scoped loan from the continuation.

```rust
impl IContainer for Container {
    fn store_and_read(&mut self, child: ComBox<IValueAbi>) -> Option<ComRef<'_, IValueAbi>> {
        self.child = Some(child);
        self.child.as_ref().map(ComBox::as_com_ref)
    }
    fn visit_input<R>(&self, child: ComBox<IValueAbi>, lend: impl for<'loan> FnOnce(Option<ComRef<'loan, IValueAbi>>) -> R) -> R {
        lend(Some(child.as_com_ref()))
    }
}
```

The scoped part of the fixture checks the local owner on both sides of native
callback completion. `Boxed.owner_action_requires_idle` applies to destruction
of the provider-local owner. Once the loan ends the provider can keep or drop
that owner independently of the caller. See also `Wire.visitor_success_iff_one_checked_delivery`
for checked callback delivery.

```rust
let local = value();
let local_drops = local.drops.clone();
let child: ComBox<IValueAbi> = ComBox::new(local);
assert_eq!(IContainerAbi::with_visit_input(container.as_com_ref(), child, |loan| {
    assert_eq!(local_drops.load(Ordering::SeqCst), 0);
    loan.value().unwrap()
}), Some(42));
assert_eq!(local_drops.load(Ordering::SeqCst), 1);
```
-/

private def storeSlot : SlotId := ⟨1, 2⟩
private def storeGrant : ResultGrant := fieldGrant 14 storeSlot .exclusive localMode .shared safeMode
private def storeContext : CheckedResults := fixtures
  [(storeSlot, ⟨.exclusive, .shared, safeMode, .ordinary⟩)] [(storeGrant, .ordinary)]
private def storedRead : Tree := .writing field .shared ⟨.ordinary, safeMode, .result storeGrant⟩ .idle

example : Trace storeContext .exclusive root localMode .idle
    [.issue .ordinary (.result storeGrant), .finish .ordinary] .idle := by
  have enter : Step storeContext .exclusive root localMode .idle (.issue .ordinary (.result storeGrant)) storedRead :=
    .writeIdle (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl⟩) (fieldIssue (delivery := .ordinary))
  exact .next (.next .refl enter) .endWrite

example : lenderAccess .exclusive storedRead = none := rfl

private def movedSlot : SlotId := ⟨1, 3⟩
private def movedRoot : Place := Place.root 1
private def movedGrant : ResultGrant :=
  ⟨2, movedSlot, root, .shared, localMode, 10, movedRoot, 12, .exclusive, .shared, safeMode⟩
private def movedContext : CheckedResults := fixtures
  [(movedSlot, ⟨.shared, .shared, safeMode, .visitor⟩)] [(movedGrant, .visitor)]
private def movedVisit : Tree := .reading movedRoot ⟨.visitor, safeMode, .result movedGrant⟩ .idle .idle

/-- The provider's local input owner remains live until its named visitor ends. -/
theorem provider_local_loan_ends_before_moved_input_drops :
    Boxed.Step movedContext safeMode movedRoot (.owned 0 .idle)
        (.borrow (.issue .visitor (.result movedGrant))) (.owned 0 movedVisit) ∧
    (¬ Boxed.Step movedContext safeMode movedRoot (.owned 0 movedVisit) .destroy .destroyed) ∧
    Boxed.Step movedContext safeMode movedRoot (.owned 0 movedVisit)
        (.borrow (.finish .visitor)) (.owned 0 .idle) ∧
    Boxed.Step movedContext safeMode movedRoot (.owned 0 .idle) .destroy .destroyed := by
  refine ⟨.borrow (.readIdle (.lenderVisitor (grant := movedGrant) ⟨rfl, rfl⟩ (by decide)) ⟨trivial, fun _ => rfl⟩),
    ?_, .borrow .endRead, .destroy⟩
  intro earlyDrop
  have idle := Boxed.owner_action_requires_idle earlyDrop rfl
  cases idle

/-!
## A visitor with a joined worker

The provider callback keeps the field guard alive through delivery. The
target is an exclusive loan of a Send-only child while the receiver stays shared.

```rust
fn child_mut<R>(&self, lend: impl for<'loan> FnOnce(Result<Option<ComMut<'loan, ITransferCellAbi>>, NcStatus>) -> R) -> R {
    match self.child.try_borrow_mut() {
        Ok(mut field) => lend(Ok(field.as_mut().map(ComBox::as_com_mut))),
        Err(_) => lend(Err(NC_E_BUSY)),
    }
}
```

This excerpt uses the generated helper and send-only child from
`scoped_mutable_result_holds_field_guard_through_joined_worker` in
`tests/com/integration-tests/exclusive_com.rs`.

```rust
let visited = IGuardedCellAbi::with_child_mut(provider.as_com_ref(), |mut loan| {
    std::thread::scope(|scope| {
        let mut worker_loan = loan.as_com_mut();
        scope.spawn(move || worker_loan.set(84)).join().unwrap().unwrap();
    });
    assert_eq!(loan.value(), Ok(84));
}).unwrap();
assert_eq!(visited, Some(()));
```

`GuardedCell::child_mut` takes `&self` and holds a `RefCell` guard during
synchronous delivery. The visitor trace starts after `try_borrow_mut` succeeds.
Its exclusive root denotes the slot access granted by the guard. The provider
receiver stays shared and on its calling thread. The trace starts the worker
with the child's `Send` evidence, joins it, then finishes the visitor. Worker
completion is a premise. `.finish .ordinary` cannot end the visitor edge.
-/

private def guardedSlot : SlotId := ⟨2, 1⟩
private def guardRoot : Place := Place.root 2
private def guardGrant : ResultGrant :=
  ⟨3, guardedSlot, root, .shared, localMode, 10, guardRoot, 11, .exclusive, .exclusive, sendMode⟩
private def guardContext : CheckedResults := fixtures
  [(guardedSlot, ⟨.shared, .exclusive, sendMode, .visitor⟩)] [(guardGrant, .visitor)]
private def guardVisit : Loan := ⟨.visitor, sendMode, .result guardGrant⟩

/-- The visitor and worker reserve the actual Send-only guard's tree. -/
private def visitor : Tree := .writing guardRoot .exclusive guardVisit .idle
private def worker : Tree := .writing guardRoot .exclusive ⟨.worker, sendMode, .reborrow⟩ .idle
private def running : Tree := .writing guardRoot .exclusive guardVisit worker

private theorem issueVisitor :
    Step guardContext .exclusive guardRoot sendMode .idle (.issue .visitor (.result guardGrant)) visitor :=
  .writeIdle (.lenderVisitor (grant := guardGrant) ⟨rfl, rfl⟩ (by decide)) ⟨trivial, fun _ => rfl⟩

private theorem issueWorker :
    Step guardContext .exclusive guardRoot sendMode visitor (.issue .worker .reborrow) running :=
  .inWriter (.writeIdle .reborrow ⟨rfl, trivial⟩) trivial

example : ¬ Step guardContext .exclusive guardRoot sendMode running (.finish .visitor) .idle := by
  intro endVisit
  have idle := (ending_exclusive endVisit).1
  contradiction

example : ¬ Step guardContext .exclusive guardRoot sendMode visitor (.finish .ordinary) .idle := by
  intro releaseLoan
  have wrongScope := (ending_exclusive releaseLoan).2
  contradiction

example : Trace guardContext .exclusive guardRoot sendMode .idle
    [.issue .visitor (.result guardGrant), .issue .worker .reborrow, .finish .worker, .finish .visitor] .idle :=
  .next (.next (.next (.next .refl issueVisitor) issueWorker) (.inWriter .endWrite trivial)) .endWrite

/-!
## Shared visitors and independent workers

The generated [shared visitor compiler probe](../../tests/com/integration-tests/interface_wrapper_type_checks.rs)
creates the thread scope inside the callback when the worker uses its loan.
The callback loan cannot be sent to a worker in an enclosing scope.

```rust
IContainerAbi::with_visit_input(provider.as_com_ref(), input, |loan| {
    std::thread::scope(|inner| inner.spawn(move || loan.value()).join().unwrap())
});
```

A worker borrowing the original shared handle has an independent lender.
This Rust analogue joins that sibling worker after the visit returns.

```rust
fn visit<R>(root: &u32, callback: impl for<'a> FnOnce(&'a u32) -> R) -> R {
    callback(root)
}

let value = 42;
let root = &value;
std::thread::scope(|outer| {
    let sibling = visit(root, |loan| {
        assert_eq!(*loan, 42);
        outer.spawn(move || *root)
    });
    assert_eq!(sibling.join().unwrap(), 42);
});
```
-/

private def sharedVisitor : Tree := .reading root ⟨.visitor, safeMode, .reborrow⟩ .idle .idle
private def sharedWorker : Tree := .reading root ⟨.worker, safeMode, .reborrow⟩ .idle .idle
private def visitorWithWorker : Tree := .reading root ⟨.visitor, safeMode, .reborrow⟩ sharedWorker .idle

private theorem issueSharedVisitor :
    Step CheckedResults.empty .shared root safeMode .idle (.issue .visitor .reborrow) sharedVisitor :=
  .readIdle .reborrow ⟨trivial, trivial⟩

example : Trace CheckedResults.empty .shared root safeMode .idle
    [.issue .visitor .reborrow, .issue .worker .reborrow, .finish .visitor] sharedWorker := by
  have issueSibling : Step CheckedResults.empty .shared root safeMode sharedVisitor (.issue .worker .reborrow)
      (.reading root ⟨.worker, safeMode, .reborrow⟩ .idle sharedVisitor) :=
    .readMore .reborrow ⟨rfl, trivial⟩
  exact .next (.next (.next .refl issueSharedVisitor) issueSibling) (.inOlder .endRead trivial)

example : ¬ Step CheckedResults.empty .shared root safeMode visitorWithWorker (.finish .visitor) .idle := by
  intro finish
  obtain ⟨_, _, retained⟩ := finishing_with_live_read_child finish (by decide)
  cases retained

example : Trace CheckedResults.empty .shared root safeMode .idle
    [.issue .visitor .reborrow, .issue .worker .reborrow, .finish .worker, .finish .visitor] .idle := by
  have issueChild : Step CheckedResults.empty .shared root safeMode sharedVisitor (.issue .worker .reborrow) visitorWithWorker :=
    .inReader (.readIdle .reborrow ⟨rfl, trivial⟩) trivial
  exact .next (.next (.next (.next .refl issueSharedVisitor) issueChild) (.inReader .endRead trivial)) .endRead

/-!
## A Local receiver visits a separate Shared lender of the same allocation

`ISameAllocationLender::lend` dispatches through the Local receiver while a
mutex guard retains the Shared owner. The admitted callback pair identifies
the Shared view. Both handles name object 10 and have separate authority
roots. The grant attests the guard and invocation, and the tree follows the
Shared owner. A later protocol error can reject the call after the visitor ran.
[`local_receiver_lends_an_independently_owned_facet_of_its_allocation`](../../tests/com/integration-tests/exclusive_com.rs)
-/

private def sameAllocationSlot : SlotId := ⟨6, 0⟩
private def guardedSharedRoot : Place := Place.root 3
private def sameAllocationGrant : ResultGrant :=
  ⟨12, sameAllocationSlot, root, .shared, localMode, 10, guardedSharedRoot, 10, .shared, .shared, safeMode⟩
private def sharedIdentity : Wire.Identity := ⟨7, 9⟩
private def sharedTableIdentity (table : Nat) : Option Wire.Identity :=
  if table = 41 then some sharedIdentity else none
private def deliveredPair : Wire.PresentPair := ⟨sameAllocationGrant.lenderObject, 41⟩

/-- The checked present callback and this particular live provider grant
supply admission. Receipt of the pair alone does not prove a live guard. -/
private def sameAllocationContext : CheckedResults where
  slots slot := if slot = sameAllocationSlot then some ⟨.shared, .shared, safeMode, .visitor⟩ else none
  granted grant delivery :=
    grant = sameAllocationGrant ∧ delivery = .visitor ∧
    Wire.checkBorrowedPair sharedTableIdentity sharedIdentity true deliveredPair.toRaw = .ok (some deliveredPair)

private def guardedSharedLoan : Loan := ⟨.visitor, safeMode, .result sameAllocationGrant⟩
private def guardedSharedVisit : Tree := .reading guardedSharedRoot guardedSharedLoan .idle .idle
private def guardedSharedWorker : Tree :=
  .reading guardedSharedRoot ⟨.worker, safeMode, .reborrow⟩ .idle .idle
private def guardedSharedRunning : Tree :=
  .reading guardedSharedRoot guardedSharedLoan guardedSharedWorker .idle

private theorem issueGuardedSharedVisit : Step sameAllocationContext .shared guardedSharedRoot safeMode .idle
    (.issue .visitor (.result sameAllocationGrant)) guardedSharedVisit :=
  .readIdle (.lenderVisitor (grant := sameAllocationGrant) ⟨rfl, rfl, rfl, rfl⟩ (by decide)) ⟨trivial, fun _ => rfl⟩

example : sameAllocationGrant.receiverObject = sameAllocationGrant.lenderObject ∧
    sameAllocationGrant.receiver.rootId ≠ sameAllocationGrant.lender.rootId := by decide

example : Trace sameAllocationContext .shared guardedSharedRoot safeMode .idle
    [.issue .visitor (.result sameAllocationGrant), .issue .worker .reborrow,
      .finish .worker, .finish .visitor] .idle := by
  have issueWorker : Step sameAllocationContext .shared guardedSharedRoot safeMode guardedSharedVisit
      (.issue .worker .reborrow) guardedSharedRunning :=
    .inReader (.readIdle .reborrow ⟨rfl, trivial⟩) trivial
  exact .next (.next (.next (.next .refl issueGuardedSharedVisit) issueWorker) (.inReader .endRead trivial)) .endRead

example : ¬ Step sameAllocationContext .shared guardedSharedRoot safeMode guardedSharedRunning
    (.finish .visitor) .idle := by
  intro finish
  obtain ⟨_, _, retained⟩ := finishing_with_live_read_child finish (by decide)
  cases retained

/-- The Local receiver cannot act as the Shared lender's authority root. -/
example : ¬ LoanOrigin sameAllocationContext root localMode .shared guardedSharedRoot .shared guardedSharedLoan := by
  intro origin
  obtain ⟨_, within⟩ := origin.within
  have sameRoot := congrArg Place.rootId within
  cases sameRoot

/-- Substituting the Local receiver on the same object and call lacks the actual grant. -/
example : let substituted := { sameAllocationGrant with lender := root }
    ¬ LoanOrigin sameAllocationContext root localMode .shared root .shared
      ⟨.visitor, safeMode, .result substituted⟩ := by
  intro substituted origin
  obtain ⟨_, _, _, _, _, admitted⟩ := origin.result_admitted
  have wrongLender := congrArg (fun grant => grant.lender.rootId) admitted.2.1
  cases wrongLender

/-- The Shared guard cannot install its visitor on an exclusive root, even
under a shared edge that temporarily reduces the available access. -/
example (before after : Tree) : ¬ Step sameAllocationContext .exclusive guardedSharedRoot safeMode before
    (.issue .visitor (.result sameAllocationGrant)) after := by
  intro step
  have wrongAccess := step.independent_issue_root_access (by decide : root.rootId ≠ guardedSharedRoot.rootId)
  cases wrongAccess

/-- Reusing the slot and both handles does not reuse the prior invocation's grant. -/
example : let retry := { sameAllocationGrant with invocation := 13 }
    ¬ LoanOrigin sameAllocationContext guardedSharedRoot safeMode .shared guardedSharedRoot .shared
      ⟨.visitor, safeMode, .result retry⟩ := by
  intro retry origin
  obtain ⟨_, _, _, _, _, admitted⟩ := origin.result_admitted
  have wrongCall := congrArg ResultGrant.invocation admitted.2.1
  cases wrongCall

example : ¬ LoanOrigin sameAllocationContext guardedSharedRoot safeMode .shared guardedSharedRoot .shared
    ⟨.ordinary, safeMode, .result sameAllocationGrant⟩ := by
  intro origin
  obtain ⟨_, _, _, _, scope, admitted⟩ := origin.result_admitted
  rw [admitted.2.2.1] at scope
  cases scope

example : (Wire.replayVisitor sharedTableIdentity sharedIdentity .unvisited
    [.attempt deliveredPair.toRaw, .finish, .attempt deliveredPair.toRaw]).map (Wire.completeVisitor .success) =
      some (.error .visitorCardinality) := rfl

/-!
## Two readers of one child

The local container lends the same Shared child twice. Copying a loan
preserves its signed interface, identity and lifetime.

```rust
let first = owner.child().unwrap();
let second = owner.child().unwrap();
let copied = first;
assert_eq!(first.as_raw(), copied.as_raw());

std::thread::scope(|scope| {
    let worker = scope.spawn(move || first.value());
    assert_eq!(copied.value(), Ok(42));
    assert_eq!(worker.join().unwrap(), Ok(42));
    assert_eq!(second.value(), Ok(42));
});
```

The worker trace tracks the reborrow sent to the worker while the second
loan stays live. The ordinary read result from the mutable receiver also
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
  [(childSlot, ⟨.shared, .shared, safeMode, .ordinary⟩),
    (childMutSlot, ⟨.exclusive, .exclusive, safeMode, .ordinary⟩)]
  [(firstChildGrant, .ordinary), (secondChildGrant, .ordinary), (childMutGrant, .ordinary)]
private def firstChild : Loan := ⟨.ordinary, safeMode, .result firstChildGrant⟩
private def secondChild : Loan := ⟨.ordinary, safeMode, .result secondChildGrant⟩
private def childWriter : Tree := .writing field .exclusive ⟨.ordinary, safeMode, .result childMutGrant⟩ .idle

/-- Two checked calls to one slot have distinct live children. -/
private def reader : Tree := .reading field firstChild .idle .idle
private def readers : Tree := .reading field secondChild .idle reader

example : Trace childContext .exclusive root localMode .idle
    [.issue .ordinary (.result firstChildGrant), .issue .ordinary (.result secondChildGrant)] readers :=
  .next (.next .refl (.readIdle (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl⟩) (fieldIssue (delivery := .ordinary))))
    (.readMore (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl⟩) (fieldIssue (delivery := .ordinary)))

example : claims .exclusive root readers =
    [(.shared, field), (.shared, field), (.shared, root)] := rfl

example : ¬ Step childContext .exclusive root localMode readers
    (.issue .ordinary (.result childMutGrant)) childWriter := by
  intro conflict
  cases conflict

example : Trace childContext .exclusive root localMode readers
    [.finish .ordinary, .finish .ordinary, .issue .ordinary (.result childMutGrant)] childWriter :=
  .next (.next (.next .refl .endRead) .endRead) (.writeIdle (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl⟩) (fieldIssue (delivery := .ordinary)))

/-- A worker can borrow the first reader while the second reader stays live. -/
private def workerRead : Tree := .reading field secondChild .idle
  (.reading field firstChild (.reading field ⟨.worker, safeMode, .reborrow⟩ .idle .idle) .idle)

example : Trace childContext .exclusive root localMode readers
    [.issue .worker .reborrow, .finish .worker] readers := by
  have issue : Step childContext .exclusive root localMode readers (.issue .worker .reborrow) workerRead :=
    .inOlder (.inReader (.readIdle .reborrow ⟨rfl, trivial⟩) trivial) trivial
  exact .next (.next .refl issue) (.inOlder (.inReader .endRead trivial) trivial)

/-!
## A Local facet selected from a Shared owner

`query_ref` keeps the receiver alive and selects a different signed interface
on the same object. The Shared owner can still lend Shared views. The Local
view may only be used on the calling thread.

```rust
let local = owner.query_ref::<IUnknown>()?;
assert!(local.same_object(owner.as_com_ref()));
std::thread::scope(|scope| {
    let shared = owner.as_com_ref();
    scope.spawn(move || shared.value()).join().unwrap()
})?;
```
-/

private def localReader : Tree := .reading root ⟨.ordinary, localMode, .facetSelection⟩ .idle .idle

example : Step CheckedResults.empty .exclusive root safeMode .idle (.issue .ordinary .facetSelection) localReader :=
  .readIdle (.select (by simp [Threading.WeakensTo, localMode])) ⟨trivial, trivial⟩

example (workerMode : Threading) :
    ¬ Step CheckedResults.empty .exclusive root safeMode localReader (.issue .worker .reborrow)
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
`.shared` is receiver access. The boxed lender selects the Send-only facet for
the result slot. An exact reborrow keeps its original marker. The selected interface determines the
Rust bounds of the `&ITransferCell` result:

```rust
fn child(&self) -> ComRef<'_, ITransferCellAbi> {
    self.child.query_ref::<ITransferCellAbi>().unwrap()
}
```

The provider witness starts with the boxed owner's signed `IValueAbi` and
supplies the loan declared by the Send-only slot. The caller starts with that slot, so the
caller can read locally and a joined worker needs Sync from that loan.
The Shared parent's mode belongs to the parent. The [compiler probe](../../tests/com/integration-tests/interface_wrapper_type_checks.rs)
rejects that worker move for the actual generated Shared parent's result.
-/

private def sendSlot : SlotId := ⟨3, 1⟩
private def sendGrant : ResultGrant := fieldGrant 7 sendSlot .shared safeMode .shared sendMode
private def sendContext : CheckedResults := fixtures
  [(sendSlot, ⟨.shared, .shared, sendMode, .ordinary⟩)] [(sendGrant, .ordinary)]
private def sendReader : Tree := .reading field ⟨.ordinary, sendMode, .result sendGrant⟩ .idle .idle

example : safeMode.WeakensTo sendMode := by
  simp [Threading.WeakensTo, safeMode, sendMode]

example : Step sendContext .shared root safeMode .idle (.issue .ordinary (.result sendGrant)) sendReader :=
  .readIdle (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl⟩) (fieldIssue (delivery := .ordinary))

example (workerMode : Threading) :
    ¬ Step sendContext .shared root safeMode sendReader (.issue .worker .reborrow)
      (.reading field ⟨.ordinary, sendMode, .result sendGrant⟩
        (.reading field ⟨.worker, workerMode, .reborrow⟩ .idle .idle) .idle) := by
  intro issue
  cases issue with
  | inReader childStep =>
      have sync := read_worker_requires_sync (childStep.preserves .idle)
      simp [sendMode] at sync

/-- A Local receiver simultaneously lends its two declared child result slots
(`shared_child` at Shared and `transfer_child` at Send-only) in one tree.
The Shared facet spawns and joins a worker while the Send-only facet remains
live; the Send-only facet itself cannot spawn a worker, and an undeclared
Sync-only result mode cannot be projected.
Matches [`local_shared_owner_lends_two_interfaces_from_one_boxed_child`](../../tests/com/integration-tests/exclusive_com.rs).

```rust
let shared = receiver.shared_child();
let transfer = receiver.transfer_child();
assert_eq!(transfer.value(), Ok(42));
std::thread::scope(|scope| {
    assert_eq!(scope.spawn(move || shared.value()).join().unwrap(), Ok(42));
});
assert_eq!(transfer.value(), Ok(42));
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
  [(sharedChildSlot, ⟨.shared, .shared, safeMode, .ordinary⟩),
    (transferChildSlot, ⟨.shared, .shared, sendMode, .ordinary⟩)]
  [(sharedGrant, .ordinary), (transferGrant, .ordinary), (wrongTransferMode, .ordinary), (syncOnlyMode, .ordinary)]
private def sharedChild : Loan := ⟨.ordinary, safeMode, .result sharedGrant⟩
private def transferChild : Loan := ⟨.ordinary, sendMode, .result transferGrant⟩
private def twoFacets : Tree := .reading field transferChild .idle (.reading field sharedChild .idle .idle)

example : Trace twoFacetContext .shared root localMode .idle
    [.issue .ordinary (.result sharedGrant), .issue .ordinary (.result transferGrant), .issue .worker .reborrow,
      .finish .worker, .finish .ordinary, .finish .ordinary] .idle := by
  let sharedOnly := Tree.reading field sharedChild .idle .idle
  let worker := Tree.reading field ⟨.worker, safeMode, .reborrow⟩ .idle .idle
  let sharedWithWorker := Tree.reading field sharedChild worker .idle
  have lendShared : Step twoFacetContext .shared root localMode .idle
      (.issue .ordinary (.result sharedGrant)) sharedOnly :=
    .readIdle (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl⟩) (fieldIssue (delivery := .ordinary))
  have lendTransfer : Step twoFacetContext .shared root localMode sharedOnly
      (.issue .ordinary (.result transferGrant)) twoFacets :=
    .readMore (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl⟩) (fieldIssue (delivery := .ordinary))
  have runWorker : Step twoFacetContext .shared root localMode twoFacets (.issue .worker .reborrow)
      (.reading field transferChild .idle sharedWithWorker) :=
    .inOlder (.inReader (.readIdle .reborrow ⟨rfl, trivial⟩) trivial) trivial
  have joinWorker : Step twoFacetContext .shared root localMode
      (.reading field transferChild .idle sharedWithWorker) (.finish .worker) twoFacets :=
    .inOlder (.inReader .endRead trivial) trivial
  exact .next (.next (.next (.next (.next (.next .refl lendShared) lendTransfer)
    runWorker) joinWorker) .endRead) .endRead

/-- The Send-only edge cannot start a read worker while the Shared facet lives. -/
example (workerMode : Threading) :
    ¬ Step twoFacetContext .shared root localMode twoFacets (.issue .worker .reborrow)
      (.reading field transferChild (.reading field ⟨.worker, workerMode, .reborrow⟩ .idle .idle)
        (.reading field sharedChild .idle .idle)) := by
  intro issue
  cases issue with
  | inReader childStep =>
      have sync := read_worker_requires_sync (childStep.preserves .idle)
      simp [transferChild, sendMode] at sync

/-- The Shared sibling does not authorize an incorrectly signed second result. -/
example : ¬ Step twoFacetContext .shared root localMode (.reading field sharedChild .idle .idle)
    (.issue .ordinary (.result wrongTransferMode))
    (.reading field ⟨.ordinary, safeMode, .result wrongTransferMode⟩ .idle (.reading field sharedChild .idle .idle)) := by
  intro step
  have valid := step.preserves (.reading (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl⟩) trivial .idle .idle)
  cases valid with
  | reading origin _ _ _ =>
      obtain ⟨_, _, _, delivery, _, admitted⟩ := origin.result_admitted
      cases delivery <;> exact (by decide : ¬ twoFacetContext.slots wrongTransferMode.slot = some (wrongTransferMode.declaration _)) admitted.1

example : ¬ LoanOrigin twoFacetContext root localMode .shared field .shared
    ⟨.ordinary, ⟨false, true⟩, .result syncOnlyMode⟩ := by
  intro origin
  obtain ⟨_, _, _, delivery, _, admitted⟩ := origin.result_admitted
  cases delivery <;> exact (by decide : ¬ twoFacetContext.slots syncOnlyMode.slot = some (syncOnlyMode.declaration _)) admitted.1

/-!
## Inherited loans from a derived mutable receiver

`DerivedLender` implements the first base's ordinary and scoped methods.
The generated ordinary method is available through the derived wrapper.
The declaring base's scoped helper accepts a reborrow of the derived
`ComMut` through the generated first-base witness. This is the provider
and caller in `tests/com/integration-tests/exclusive_com.rs`.

```rust
let mut derived = owner.as_com_mut();
let read = derived.child_read().unwrap();
assert_eq!(read.value(), Ok(42));

let written = IExclusiveLenderAbi::with_child_visit(derived.as_com_mut(), |mut child| child.set(73));
assert_eq!(written, Ok(Some(Ok(()))));
```

Both routes use the same exclusive receiver authority and project the same
child path. The ordinary loan enters the tree after checked acquisition and ends after
its last use. The visitor's reborrow ends at callback completion.
Rust's generated bindings establish the physical prefix and tie the
ordinary loan to the receiver. The compiler probes also reject calling
`loan.reset()` before the last use of the read loan and returning the
scoped loan from `|child| child`. Lean checks the authority trace for the
accepted calls.
-/

private def inheritedRead : ResultGrant := fieldGrant 10 ⟨5, 0⟩ .exclusive localMode .shared safeMode
private def inheritedVisit : ResultGrant := fieldGrant 11 ⟨5, 1⟩ .exclusive localMode .exclusive safeMode
private def inheritedContext : CheckedResults := fixtures
  [(⟨5, 0⟩, ⟨.exclusive, .shared, safeMode, .ordinary⟩),
    (⟨5, 1⟩, ⟨.exclusive, .exclusive, safeMode, .visitor⟩)]
  [(inheritedRead, .ordinary), (inheritedVisit, .visitor)]

private def inheritedVisitor : Loan := ⟨.visitor, safeMode, .result inheritedVisit⟩
private def inheritedVisitTree : Tree := .writing field .exclusive inheritedVisitor .idle
private def inheritedRunning : Tree := .writing field .exclusive inheritedVisitor
  (.writing field .exclusive ⟨.worker, safeMode, .reborrow⟩ .idle)

example : lenderAccess .exclusive inheritedRunning = none := rfl

example : ¬ Step inheritedContext .exclusive root localMode inheritedRunning (.finish .visitor) .idle := by
  intro finish
  have idle := (ending_exclusive finish).1
  cases idle

example : Trace inheritedContext .exclusive root localMode .idle
    [.issue .ordinary (.result inheritedRead), .finish .ordinary,
      .issue .visitor (.result inheritedVisit), .issue .worker .reborrow,
      .finish .worker, .finish .visitor] .idle := by
  have enter : Step inheritedContext .exclusive root localMode .idle
      (.issue .visitor (.result inheritedVisit)) inheritedVisitTree :=
    .writeIdle (fieldOrigin (delivery := .visitor) ⟨rfl, rfl⟩) (fieldIssue (delivery := .visitor))
  have spawn : Step inheritedContext .exclusive root localMode inheritedVisitTree
      (.issue .worker .reborrow) inheritedRunning :=
    .inWriter (.writeIdle .reborrow ⟨rfl, trivial⟩) trivial
  exact .next (.next (.next (.next (.next
    (.next .refl (.writeIdle (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl⟩) (fieldIssue (delivery := .ordinary))))
    .endWrite) enter) spawn) (.inWriter .endWrite trivial)) .endWrite

end ComProof.BorrowExamples
