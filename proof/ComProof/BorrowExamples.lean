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

/-- One observed invocation with the indicated current loan tree. -/
private def observed (loans : Tree) (grant : ResultGrant) (progress : Wire.VisitorProgress) : State :=
  ⟨loans, State.start.progress.record grant.invocation progress⟩

/-- Fixture declarations and the separately supplied live grants. -/
private def fixtures (slots : List (SlotId × ResultSlot))
    (grants : List (ResultGrant × ResultDelivery)) : CheckedResults :=
  ⟨fun slot => (slots.find? fun entry => entry.1 == slot).map Prod.snd,
    fun grant delivery => grants.contains (grant, delivery) = true,
    fun table => (grants.find? fun entry => entry.1.pair.tableWord == table).map (fun entry => entry.1.identity),
    fun call => (grants.find? fun entry => entry.1.invocation == call).map (fun entry => entry.1.slot)⟩

/-- The provider admits a selected field facet under the receiver borrow. -/
private def fieldGrant (call : Nat) (slot : SlotId) (receiverAccess : Access)
    (receiverMode : Threading) (access : Access) (mode : Threading) : ResultGrant :=
  ⟨call, slot, root, receiverAccess, receiverMode, 10, field, 11, access, access, mode,
    ⟨7 + slot.declaringInterface, slot.ordinal⟩, ⟨11, 100 + 32 * slot.declaringInterface + slot.ordinal⟩, mode, root⟩

/-- Checked field results keep their receiver's authority tree. -/
private theorem fieldOrigin {context : CheckedResults} {call slot receiverAccess receiverMode access mode delivery}
    (admitted : context.Admits (fieldGrant call slot receiverAccess receiverMode access mode) delivery) :
    LoanOrigin context root receiverMode receiverAccess field access
      ⟨delivery.scope, mode, .result (fieldGrant call slot receiverAccess receiverMode access mode)⟩ :=
  .receiverResult admitted ⟨[0], rfl⟩ (fun same => False.elim ((by decide : field ≠ root) same))

private def readSlot : SlotId := ⟨1, 6⟩
private def readGrant : ResultGrant := fieldGrant 1 readSlot .exclusive localMode .shared safeMode
private def readContext : CheckedResults := fixtures
  [(readSlot, readGrant.declaration .ordinary)] [(readGrant, .ordinary)]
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

example : Boxed.Reachable readContext localMode root 0 (.owned 0 { State.start with loans := readResult }) :=
  .next .publish (.borrow (.plain (.writeIdle (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial) trivial))

example : lenderAccess .exclusive readResult = none ∧
    claims .exclusive root readResult = [(.shared, field)] := ⟨rfl, rfl⟩

example : ¬ Boxed.Step readContext localMode root (.owned 0 { State.start with loans := readResult }) .destroy .destroyed := by
  intro destroy
  have idle := Boxed.owner_action_requires_idle destroy (by decide)
  contradiction

example : ¬ Boxed.Step readContext localMode root (.owned 0 { State.start with loans := readResult }) (.transfer 0) (.ownedStart 0) := by
  intro transfer
  have idle := Boxed.owner_action_requires_idle transfer (by decide)
  contradiction

/-- A Send-only owner can move to another holder. The Rust integration
test moves an `ITransferCellAbi` box into a joined worker. -/
example : Boxed.Step readContext sendMode root (.ownedStart 0) (.transfer 1) (.ownedStart 1) :=
  .transfer (Or.inr rfl)

/-- A Sync-only owner may lend shared access across threads. The Rust
type-check test rejects moving such an owner into a spawned worker. -/
example : ¬ Boxed.Step readContext ⟨false, true⟩ root (.ownedStart 0) (.transfer 1) (.ownedStart 1) := by
  intro step
  cases step with
  | transfer authority => simp at authority

example : Boxed.Reachable readContext localMode root 0 .destroyed := by
  have issued : Boxed.Reachable readContext localMode root 0 (.owned 0 { State.start with loans := readResult }) :=
    .next .publish (.borrow (.plain (.writeIdle (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial) trivial))
  have ended : Boxed.Reachable readContext localMode root 0 (.ownedStart 0) :=
    .next issued (.borrow (.plain .endWrite trivial))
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
  [(storeSlot, storeGrant.declaration .ordinary)] [(storeGrant, .ordinary)]
private def storedRead : Tree := .writing field .shared ⟨.ordinary, safeMode, .result storeGrant⟩ .idle

example : Trace storeContext .exclusive root localMode State.start
    [.issue .ordinary (.result storeGrant), .finish .ordinary] State.start := by
  have enter : LoanStep storeContext .exclusive root localMode .idle (.issue .ordinary (.result storeGrant)) storedRead :=
    .writeIdle (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial
  exact .next (.next .refl (.plain enter trivial)) (.plain .endWrite trivial)

example : lenderAccess .exclusive storedRead = none := rfl

private def movedSlot : SlotId := ⟨1, 3⟩
private def movedRoot : Place := Place.root 1
private def movedGrant : ResultGrant :=
  ⟨2, movedSlot, root, .shared, localMode, 10, movedRoot, 12, .exclusive, .shared, safeMode, ⟨8, 3⟩, ⟨12, 201⟩, safeMode, movedRoot⟩
private def movedContext : CheckedResults := fixtures
  [(movedSlot, movedGrant.declaration .visitor)] [(movedGrant, .visitor)]
private def movedVisit : Tree := .reading movedRoot ⟨.visitor, safeMode, .result movedGrant⟩ .idle .idle
private def movedVisiting : State := observed movedVisit movedGrant .visiting
private def movedFinished : State :=
  ⟨.idle, movedVisiting.progress.record movedGrant.invocation (.finished (.ok .visited))⟩

/-- The provider's local input owner remains live until its named visitor ends. -/
theorem provider_local_loan_ends_before_moved_input_drops :
    Boxed.Step movedContext safeMode movedRoot (.ownedStart 0)
        (.borrow (.issue .visitor (.result movedGrant))) (.owned 0 movedVisiting) ∧
    (¬ Boxed.Step movedContext safeMode movedRoot (.owned 0 movedVisiting) .destroy .destroyed) ∧
    Boxed.Step movedContext safeMode movedRoot (.owned 0 movedVisiting)
        (.borrow (.finishResult movedGrant)) (.owned 0 movedFinished) ∧
    Boxed.Step movedContext safeMode movedRoot (.owned 0 movedFinished) .destroy .destroyed := by
  refine ⟨.borrow (.enter (.readIdle (.lenderVisitor (grant := movedGrant) ⟨rfl, rfl, rfl, rfl, rfl⟩
    (by decide)) trivial) (fun _ => ⟨rfl, rfl, rfl, within_self _⟩) rfl), ?_, .borrow (.finish .endRead rfl), .destroy⟩
  intro earlyDrop
  have idle := Boxed.owner_action_requires_idle earlyDrop rfl
  cases idle

/-!
## A visitor with a joined worker

The provider callback keeps the field guard alive through delivery. The
target is an exclusive loan of a Send-only child while the receiver stays shared.

```rust
fn child_mut<R>(&self, lend: impl for<'loan> FnOnce(Result<Option<ComMut<'loan, ITransferCellAbi>>, NcStatus>) -> R) -> R {
    match self.state.try_borrow_mut() {
        Ok(mut field) => {
            let mut child = field.child.as_mut().map(ComBox::as_com_mut);
            lend(Ok(child.as_mut().map(ComMut::as_com_mut)))
        }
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

`GuardedCell::child_mut` takes `&self` and holds a Local `RefMut` of the
parent state. It projects the boxed child and reborrows the resulting
Send-only `ComMut` for delivery. The guard and the ordinary child loan stay
on the calling thread. A worker reborrows the visitor loan and joins before
the continuation returns. A reentrant replacement is busy until the Rust
guard ends.
-/

private def guardedSlot : SlotId := ⟨2, 1⟩
private def guardRoot : Place := Place.root 2
private def guardChild : Place := guardRoot.descend [0]
private def guardSibling : Place := guardRoot.descend [1]
private def guardGrant : ResultGrant :=
  ⟨3, guardedSlot, root, .shared, localMode, 10, guardChild, 11, .exclusive, .exclusive, sendMode,
    ⟨9, 4⟩, ⟨11, 202⟩, localMode, guardRoot⟩
private def siblingGrant : ResultGrant :=
  { guardGrant with invocation := 30, lender := guardSibling, lenderObject := 12, pair := ⟨12, 202⟩ }
private def replacedGrant : ResultGrant := { siblingGrant with invocation := 31, lender := guardChild }
private def guardContext : CheckedResults := fixtures
  [(guardedSlot, guardGrant.declaration .visitor)]
  [(guardGrant, .visitor), (siblingGrant, .visitor), (replacedGrant, .visitor)]

/-- The outer projection and ordinary reborrow remain active during delivery. -/
private def projectGuard (grant : ResultGrant) (child : Tree) : Tree :=
  .writing grant.lender .exclusive ⟨.ordinary, sendMode, .guardProjection grant⟩ child

private def guardReborrow (child : Tree) : Tree :=
  .writing guardChild .exclusive ⟨.ordinary, sendMode, .reborrow⟩ child

private def guardVisit (child : Tree) : Tree :=
  .writing guardChild .exclusive ⟨.visitor, sendMode, .result guardGrant⟩ child

private def guardWorker : Tree :=
  .writing guardChild .exclusive ⟨.worker, sendMode, .reborrow⟩ .idle

private theorem projectChild {grant : ResultGrant} (admitted : guardContext.Admits grant .visitor)
    (independent : grant.receiver.rootId ≠ grant.lender.rootId)
    (guard : grant.guard = guardRoot) (mode : grant.lenderMode = localMode)
    (access : grant.lenderAccess = .exclusive) (loanAccess : grant.access = .exclusive)
    (loanMode : grant.mode = sendMode) (nested : Within grant.guard grant.lender)
    (descendant : grant.lender ≠ grant.guard) :
    LoanStep guardContext .exclusive guardRoot localMode .idle
      (.issue .ordinary (.guardProjection grant)) (projectGuard grant .idle) := by
  have origin := LoanOrigin.guardProjection admitted independent nested descendant
  rw [guard, mode, access, loanAccess, loanMode] at origin
  exact .writeIdle origin trivial

private theorem installGuardVisit :
    LoanStep guardContext .exclusive guardRoot localMode (projectGuard guardGrant (guardReborrow .idle))
      (.issue .visitor (.result guardGrant)) (projectGuard guardGrant (guardReborrow (guardVisit .idle))) :=
  .inWriter (.inWriter (.writeIdle (.lenderVisitor (grant := guardGrant) ⟨rfl, rfl, rfl, rfl, rfl⟩
    (by decide)) trivial) (fun _ => ⟨rfl, trivial⟩)) (fun _ => ⟨rfl, rfl⟩)

example : ∃ last, Trace guardContext .exclusive guardRoot localMode State.start
    [.issue .ordinary (.guardProjection guardGrant), .issue .ordinary .reborrow,
      .issue .visitor (.result guardGrant), .issue .worker .reborrow, .finish .worker,
      .finishResult guardGrant, .finish .ordinary, .finish .ordinary] last ∧
      last.loans = .idle ∧ Wire.completeVisitor .success (last.progress guardGrant.invocation) = .ok .visited := by
  have project := projectChild (grant := guardGrant) ⟨rfl, rfl, rfl, rfl, rfl⟩
    (by decide) rfl rfl rfl rfl rfl ⟨[0], rfl⟩ (by decide)
  have enter : Step guardContext .exclusive guardRoot localMode
      { State.start with loans := projectGuard guardGrant (guardReborrow .idle) }
      (.issue .visitor (.result guardGrant))
      (observed (projectGuard guardGrant (guardReborrow (guardVisit .idle))) guardGrant .visiting) :=
    .enter installGuardVisit (fun _ => ⟨rfl, rfl, rfl, ⟨[0], rfl⟩⟩) rfl
  have spawn : LoanStep guardContext .exclusive guardRoot localMode
      (projectGuard guardGrant (guardReborrow (guardVisit .idle))) (.issue .worker .reborrow)
      (projectGuard guardGrant (guardReborrow (guardVisit guardWorker))) :=
    .inWriter (.inWriter (.inWriter (.writeIdle .reborrow rfl) trivial) trivial) trivial
  let finished := (observed .idle guardGrant .visiting).progress.record guardGrant.invocation
    (.finished (.ok .visited))
  refine ⟨⟨.idle, finished⟩, ?_, rfl, rfl⟩
  exact .next (.next (.next (.next (.next (.next (.next
    (.next .refl (.plain project trivial)) (.plain (.inWriter (.writeIdle (.reborrow (scope := .ordinary)) trivial) trivial) trivial))
    enter) (.plain spawn trivial)) (.plain (.inWriter (.inWriter (.inWriter .endWrite trivial) trivial) trivial) trivial))
    (.finish (.inWriter (.inWriter .endWrite trivial) trivial) rfl))
    (.plain (.inWriter .endWrite trivial) trivial)) (.plain .endWrite trivial)

example :
    ¬ LoanStep guardContext .exclusive guardRoot localMode
      (projectGuard guardGrant (guardReborrow (guardVisit .idle))) (.finish .ordinary) .idle := by
  intro early
  have idle := (ending_exclusive early).1
  cases idle

example :
    ¬ LoanStep guardContext .exclusive guardChild sendMode (guardReborrow (guardVisit .idle))
      (.finish .ordinary) .idle := by
  intro early
  have idle := (ending_exclusive early).1
  cases idle

example :
    ¬ LoanStep guardContext .exclusive guardChild sendMode (guardVisit guardWorker)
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

/-- Another place in the same tree cannot stand in for the admitted guard. -/
example (before after : State) :
    ¬ Step guardContext .exclusive guardSibling localMode before
      (.issue .visitor (.result guardGrant)) after := by
  intro step
  have rootIsGuard := (step.independent_issue_root (by decide)).2.1
  exact (by decide : guardRoot ≠ guardSibling) rootIsGuard

/-- Both sibling and original grants are valid, but the active exclusive
projection of the sibling cannot deliver a loan of the original child. -/
example (after : Tree) :
    ¬ LoanStep guardContext .exclusive guardRoot localMode (projectGuard siblingGrant .idle)
      (.issue .visitor (.result guardGrant)) after := by
  intro step
  cases step with
  | inWriter nested _ =>
      cases nested with
      | readIdle origin _ | writeIdle origin _ =>
          exact (by decide : guardSibling ≠ guardChild) (origin.independent_source (by decide))

/-- The path and signed interface alone cannot substitute a replacement for
the object covered by the live projection. -/
example (after : Tree) :
    ¬ LoanStep guardContext .exclusive guardRoot localMode (projectGuard replacedGrant .idle)
      (.issue .visitor (.result guardGrant)) after := by
  intro step
  cases step with
  | inWriter _ compatible =>
      have same := (compatible (by decide)).2
      change 12 = 11 at same
      cases same

example (loanMode : Threading) :
    ¬ (Event.issue .visitor (.result guardGrant)).canNest ⟨.worker, loanMode, .reborrow⟩ := by
  intro nested
  have same := (nested (by decide)).1
  cases same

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
    LoanStep CheckedResults.empty .shared root safeMode .idle (.issue .visitor .reborrow) sharedVisitor :=
  .readIdle .reborrow trivial

example : Trace CheckedResults.empty .shared root safeMode State.start
    [.issue .visitor .reborrow, .issue .worker .reborrow, .finish .visitor] { State.start with loans := sharedWorker } := by
  have issueSibling : LoanStep CheckedResults.empty .shared root safeMode sharedVisitor (.issue .worker .reborrow)
      (.reading root ⟨.worker, safeMode, .reborrow⟩ .idle sharedVisitor) :=
    .readMore .reborrow rfl
  exact .next (.next (.next .refl (.plain issueSharedVisitor trivial)) (.plain issueSibling trivial))
    (.plain (.inOlder .endRead) trivial)

example : ¬ LoanStep CheckedResults.empty .shared root safeMode visitorWithWorker (.finish .visitor) .idle := by
  intro finish
  obtain ⟨_, _, retained⟩ := finishing_with_live_read_child finish (by intro _ _ h; cases h) (by decide)
  cases retained

example : Trace CheckedResults.empty .shared root safeMode State.start
    [.issue .visitor .reborrow, .issue .worker .reborrow, .finish .worker, .finish .visitor] State.start := by
  have issueChild : LoanStep CheckedResults.empty .shared root safeMode sharedVisitor (.issue .worker .reborrow) visitorWithWorker :=
    .inReader (.readIdle .reborrow rfl) trivial
  exact .next (.next (.next (.next .refl (.plain issueSharedVisitor trivial)) (.plain issueChild trivial))
    (.plain (.inReader .endRead trivial) trivial)) (.plain .endRead trivial)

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
private def sharedIdentity : Wire.Identity := ⟨7, 9⟩
private def sameAllocationGrant : ResultGrant :=
  ⟨12, sameAllocationSlot, root, .shared, localMode, 10, guardedSharedRoot, 10, .shared, .shared, safeMode,
    sharedIdentity, ⟨10, 41⟩, safeMode, guardedSharedRoot⟩
private def secondAllocationGrant : ResultGrant := { sameAllocationGrant with invocation := 13 }
private def sharedTableIdentity (table : Nat) : Option Wire.Identity :=
  match table with
  | 41 => some sharedIdentity
  | 42 => some ⟨8, 9⟩
  | 43 => some ⟨7, 10⟩
  | _ => none
private def deliveredPair : Wire.PresentPair := sameAllocationGrant.pair

/-- The checked present callback and this particular live provider grant
supply admission. Receipt of the pair alone does not prove a live guard. -/
private def sameAllocationContext : CheckedResults where
  slots slot := if slot = sameAllocationSlot then some (sameAllocationGrant.declaration .visitor) else none
  granted grant delivery :=
    (grant = sameAllocationGrant ∨ grant = secondAllocationGrant) ∧ delivery = .visitor
  identityAt := sharedTableIdentity
  invokedSlot call := if call = 12 ∨ call = 13 then some sameAllocationSlot else none

private def guardedSharedLoan : Loan := ⟨.visitor, safeMode, .result sameAllocationGrant⟩
private def guardedSharedVisit : Tree := .reading guardedSharedRoot guardedSharedLoan .idle .idle
private def guardedSharedWorker : Tree :=
  .reading guardedSharedRoot ⟨.worker, safeMode, .reborrow⟩ .idle .idle
private def guardedSharedRunning : Tree :=
  .reading guardedSharedRoot guardedSharedLoan guardedSharedWorker .idle

private theorem issueGuardedSharedVisit : LoanStep sameAllocationContext .shared guardedSharedRoot safeMode .idle
    (.issue .visitor (.result sameAllocationGrant)) guardedSharedVisit :=
  .readIdle (.lenderVisitor (grant := sameAllocationGrant) ⟨rfl, ⟨Or.inl rfl, rfl⟩, rfl, rfl, rfl⟩
    (by decide)) trivial

example : sameAllocationGrant.receiverObject = sameAllocationGrant.lenderObject ∧
    sameAllocationGrant.receiver.rootId ≠ sameAllocationGrant.lender.rootId := by decide

example : Trace sameAllocationContext .shared guardedSharedRoot safeMode State.start
    [.issue .visitor (.result sameAllocationGrant), .issue .worker .reborrow,
      .finish .worker, .finishResult sameAllocationGrant]
    ⟨.idle, (observed guardedSharedVisit sameAllocationGrant .visiting).progress.record
      sameAllocationGrant.invocation (.finished (.ok .visited))⟩ := by
  have issueWorker : LoanStep sameAllocationContext .shared guardedSharedRoot safeMode guardedSharedVisit
      (.issue .worker .reborrow) guardedSharedRunning :=
    .inReader (.readIdle .reborrow rfl) trivial
  exact .next (.next (.next (.next .refl (.enter issueGuardedSharedVisit (fun _ => ⟨rfl, rfl, rfl, within_self _⟩) rfl))
    (.plain issueWorker trivial)) (.plain (.inReader .endRead trivial) trivial)) (.finish .endRead rfl)

example : ¬ LoanStep sameAllocationContext .shared guardedSharedRoot safeMode guardedSharedRunning
    (.finishResult sameAllocationGrant) .idle := by
  intro finish
  obtain ⟨_, _, retained⟩ := finishing_with_live_read_child finish (by intro _ _ h; cases h) (by decide)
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
  rcases admitted.2.1.1 with other | other <;>
    cases congrArg (fun grant => grant.lender.rootId) other

/-- The Shared guard cannot install its visitor on an exclusive root, even
under a shared edge that temporarily reduces the available access. -/
example (before after : State) : ¬ Step sameAllocationContext .exclusive guardedSharedRoot safeMode before
    (.issue .visitor (.result sameAllocationGrant)) after := by
  intro step
  have wrongAccess := (step.independent_issue_root (by decide : root.rootId ≠ guardedSharedRoot.rootId)).1
  cases wrongAccess

/-- Reusing the slot and both handles does not reuse the prior invocation's grant. -/
example : let retry := { sameAllocationGrant with invocation := 15 }
    ¬ LoanOrigin sameAllocationContext guardedSharedRoot safeMode .shared guardedSharedRoot .shared
      ⟨.visitor, safeMode, .result retry⟩ := by
  intro retry origin
  obtain ⟨_, _, _, _, _, admitted⟩ := origin.result_admitted
  rcases admitted.2.1.1 with other | other <;>
    cases congrArg ResultGrant.invocation other

example : ¬ LoanOrigin sameAllocationContext guardedSharedRoot safeMode .shared guardedSharedRoot .shared
    ⟨.ordinary, safeMode, .result sameAllocationGrant⟩ := by
  intro origin
  obtain ⟨_, _, _, _, scope, admitted⟩ := origin.result_admitted
  rw [admitted.2.1.2] at scope
  cases scope

example : (Wire.replayVisitor sharedTableIdentity sharedIdentity .unvisited
    [.attempt (.present deliveredPair.toRaw), .finish, .attempt (.present deliveredPair.toRaw)]).map (Wire.completeVisitor .success) =
      some (.error .visitorCardinality) := rfl

private def firstVisiting : State := observed guardedSharedVisit sameAllocationGrant .visiting
private def firstFinished : State :=
  ⟨.idle, firstVisiting.progress.record sameAllocationGrant.invocation (.finished (.ok .visited))⟩
private def firstDuplicate : State :=
  ⟨guardedSharedVisit, firstVisiting.progress.record sameAllocationGrant.invocation .duplicate⟩

private theorem enterFirst : Step sameAllocationContext .shared guardedSharedRoot safeMode State.start
    (.issue .visitor (.result sameAllocationGrant)) firstVisiting :=
  .enter issueGuardedSharedVisit (fun _ => ⟨rfl, rfl, rfl, within_self _⟩) rfl

private theorem finishFirst : Step sameAllocationContext .shared guardedSharedRoot safeMode firstVisiting
    (.finishResult sameAllocationGrant) firstFinished :=
  .finish .endRead rfl

/-- The loan remains usable during a reentrant duplicate. The duplicate skips
validation and the original visit can still end before status completion. -/
example : ∃ last, Trace sameAllocationContext .shared guardedSharedRoot safeMode State.start
    [.issue .visitor (.result sameAllocationGrant),
      .noLoan sameAllocationGrant.invocation sameAllocationSlot (.present ⟨some 10, none⟩),
      .finishResult sameAllocationGrant] last ∧
    last.loans = .idle ∧
    Wire.completeVisitor .success (last.progress sameAllocationGrant.invocation) = .error .visitorCardinality := by
  have duplicate : Step sameAllocationContext .shared guardedSharedRoot safeMode firstVisiting
      (.noLoan sameAllocationGrant.invocation sameAllocationSlot (.present ⟨some 10, none⟩)) firstDuplicate :=
    .noLoan rfl rfl rfl rfl (by intro same; cases same)
  exact ⟨_, .next (.next (.next .refl enterFirst) duplicate) (.finish .endRead rfl), rfl, rfl⟩

/-- A successful first call uses its only entry even while its loan is live. -/
example (after : State) : ¬ Step sameAllocationContext .shared guardedSharedRoot safeMode firstVisiting
    (.issue .visitor (.result sameAllocationGrant)) after :=
  fun second => by cases second.enter_fresh

/-- Completing the loan leaves the original invocation spent. -/
example (after : State) : ¬ Step sameAllocationContext .shared guardedSharedRoot safeMode firstFinished
    (.issue .visitor (.result sameAllocationGrant)) after :=
  (Trace.next Trace.refl finishFirst).no_reentry (by intro unused; cases unused)

/-- The same slot and pair may be visited by a different invocation. -/
example : ∃ last, Trace sameAllocationContext .shared guardedSharedRoot safeMode State.start
    [.issue .visitor (.result sameAllocationGrant), .finishResult sameAllocationGrant,
      .issue .visitor (.result secondAllocationGrant), .finishResult secondAllocationGrant] last ∧
    last.loans = .idle ∧
    Wire.completeVisitor .success (last.progress sameAllocationGrant.invocation) = .ok .visited ∧
    Wire.completeVisitor .success (last.progress secondAllocationGrant.invocation) = .ok .visited := by
  have placement : LoanStep sameAllocationContext .shared guardedSharedRoot safeMode .idle
      (.issue .visitor (.result secondAllocationGrant))
      (.reading guardedSharedRoot ⟨.visitor, safeMode, .result secondAllocationGrant⟩ .idle .idle) :=
    .readIdle (.lenderVisitor (grant := secondAllocationGrant)
      ⟨rfl, ⟨Or.inr rfl, rfl⟩, rfl, rfl, rfl⟩ (by decide)) trivial
  exact ⟨_, .next (.next (.next (.next .refl enterFirst) finishFirst)
    (.enter placement (fun _ => ⟨rfl, rfl, rfl, within_self _⟩) rfl)) (.finish .endRead rfl), rfl, rfl, rfl⟩

/-- An absent tag, invalid tag or malformed selected pair consumes first-entry authority. -/
example (inactive : Unit → Wire.RawPair) (wire : Wire.Tagged Wire.RawPair)
    (noLoan : wire = ⟨0, inactive⟩ ∨ wire = ⟨2, inactive⟩ ∨ wire = .present ⟨none, some 41⟩) :
    ∃ next, Step sameAllocationContext .shared guardedSharedRoot safeMode State.start
      (.noLoan sameAllocationGrant.invocation sameAllocationSlot wire) next ∧
    next.loans = .idle ∧
    ∀ after, ¬ Step sameAllocationContext .shared guardedSharedRoot safeMode next
      (.issue .visitor (.result sameAllocationGrant)) after := by
  rcases noLoan with rfl | rfl | rfl <;>
    exact ⟨_, .noLoan rfl rfl rfl rfl (by intro same; cases same), rfl,
      fun _ entry => by cases entry.enter_fresh⟩

/-- A table for an unrelated IID or a stale signature cannot install the
declared visitor even when the proposed permissions are unchanged. -/
example (before after : State) (table : Nat) (wrong : table = 42 ∨ table = 43) :
    let wrongGrant := { sameAllocationGrant with pair := ⟨sameAllocationGrant.lenderObject, table⟩ }
    ¬ Step sameAllocationContext .shared guardedSharedRoot safeMode before
      (.issue .visitor (.result wrongGrant)) after := by
  rcases wrong with rfl | rfl <;>
    intro wrongGrant entry <;> have checked := entry.enter_admitted.2.2.2.1 <;> cases checked

/-- Checking a different declared identity against its own valid table does
not satisfy the actual slot declaration. -/
example (before after : State) :
    let wrongGrant := { sameAllocationGrant with identity := ⟨8, 9⟩, pair := ⟨10, 42⟩ }
    ¬ Step sameAllocationContext .shared guardedSharedRoot safeMode before
      (.issue .visitor (.result wrongGrant)) after := by
  intro wrongGrant entry
  have declaration := entry.enter_admitted.1
  cases declaration

/-!
## A Shared guard delivers a Local facet

The guard holds the boxed owner while `query_ref` selects an exact Local
facet. The callback then borrows that selected view. The selection and the
visitor stay in the Shared guard's tree and end in reverse order.
-/

private def localGrant : ResultGrant :=
  { sameAllocationGrant with invocation := 16, identity := ⟨10, 3⟩, pair := ⟨10, 44⟩, mode := localMode }
private def localGuardContext : CheckedResults := fixtures
  [(localGrant.slot, localGrant.declaration .visitor)] [(localGrant, .visitor)]
private def selectedLocalFacet : Loan := ⟨.ordinary, localMode, .facetSelection⟩
private def localFacetVisit : Loan := ⟨.visitor, localMode, .result localGrant⟩
private def selectedGuard : Tree := .reading guardedSharedRoot selectedLocalFacet .idle .idle
private def visitingSelectedGuard : Tree :=
  .reading guardedSharedRoot selectedLocalFacet (.reading guardedSharedRoot localFacetVisit .idle .idle) .idle

private theorem chooseLocalFacet : Step localGuardContext .shared guardedSharedRoot safeMode State.start
    (.issue .ordinary .facetSelection) { State.start with loans := selectedGuard } :=
  .plain (.readIdle (.select (by simp [Threading.WeakensTo, localMode])) trivial) trivial

private theorem enterLocalFacet :
    Step localGuardContext .shared guardedSharedRoot safeMode { State.start with loans := selectedGuard }
      (.issue .visitor (.result localGrant)) (observed visitingSelectedGuard localGrant .visiting) :=
  .enter (.inReader (.readIdle (.lenderVisitor (grant := localGrant) ⟨rfl, rfl, rfl, rfl, rfl⟩ (by decide))
    trivial) (fun _ => ⟨rfl, trivial⟩)) (fun _ => ⟨rfl, rfl, rfl, within_self _⟩) rfl

example : ∃ last, Trace localGuardContext .shared guardedSharedRoot safeMode State.start
    [.issue .ordinary .facetSelection, .issue .visitor (.result localGrant),
      .finishResult localGrant, .finish .ordinary] last ∧
    last.loans = .idle ∧ Wire.completeVisitor .success (last.progress localGrant.invocation) = .ok .visited :=
  ⟨_, .next (.next (.next (.next .refl chooseLocalFacet) enterLocalFacet)
    (.finish (.inReader .endRead trivial) rfl)) (.plain .endRead trivial), rfl, rfl⟩

/-- Finishing the selected view cannot discard its visitor. -/
example (progress : InvocationProgress) (after : State) (idle : after.loans = .idle) :
    ¬ Step localGuardContext .shared guardedSharedRoot safeMode ⟨visitingSelectedGuard, progress⟩
      (.finish .ordinary) after := by
  intro earlyFinish
  cases earlyFinish with
  | plain finish _ =>
      obtain ⟨_, _, retained⟩ := finishing_with_live_read_child finish (by intro _ _ h; cases h) (by decide)
      dsimp at idle
      rw [retained] at idle
      cases idle

/-- The Local selected view cannot acquire worker permission from the Shared
guard while its visitor is active. -/
example (workerMode : Threading) :
    ¬ LoanStep localGuardContext .shared guardedSharedRoot safeMode visitingSelectedGuard
      (.issue .worker .reborrow)
      (.reading guardedSharedRoot selectedLocalFacet
        (.reading guardedSharedRoot localFacetVisit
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
  [(childSlot, firstChildGrant.declaration .ordinary),
    (childMutSlot, childMutGrant.declaration .ordinary)]
  [(firstChildGrant, .ordinary), (secondChildGrant, .ordinary), (childMutGrant, .ordinary)]
private def firstChild : Loan := ⟨.ordinary, safeMode, .result firstChildGrant⟩
private def secondChild : Loan := ⟨.ordinary, safeMode, .result secondChildGrant⟩
private def childWriter : Tree := .writing field .exclusive ⟨.ordinary, safeMode, .result childMutGrant⟩ .idle

/-- Two checked calls to one slot have distinct live children. -/
private def reader : Tree := .reading field firstChild .idle .idle
private def readers : Tree := .reading field secondChild .idle reader

example : Trace childContext .exclusive root localMode State.start
    [.issue .ordinary (.result firstChildGrant), .issue .ordinary (.result secondChildGrant)]
    { State.start with loans := readers } :=
  .next (.next .refl (.plain (.readIdle (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl, rfl, rfl, rfl⟩)
    trivial) trivial)) (.plain (.readMore (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl, rfl, rfl, rfl⟩)
    trivial) trivial)

example : claims .exclusive root readers =
    [(.shared, field), (.shared, field), (.shared, root)] := rfl

example : ¬ LoanStep childContext .exclusive root localMode readers
    (.issue .ordinary (.result childMutGrant)) childWriter := by
  intro conflict
  cases conflict

example : Trace childContext .exclusive root localMode { State.start with loans := readers }
    [.finish .ordinary, .finish .ordinary, .issue .ordinary (.result childMutGrant)]
    { State.start with loans := childWriter } := by
  have finishSecond : Step childContext .exclusive root localMode { State.start with loans := readers }
      (.finish .ordinary) { State.start with loans := reader } :=
    .plain .endRead trivial
  have finishFirst : Step childContext .exclusive root localMode { State.start with loans := reader }
      (.finish .ordinary) State.start :=
    .plain .endRead trivial
  exact .next (.next (.next .refl finishSecond) finishFirst)
    (.plain (.writeIdle (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial) trivial)

/-- A worker can borrow the first reader while the second reader stays live. -/
private def workerRead : Tree := .reading field secondChild .idle
  (.reading field firstChild (.reading field ⟨.worker, safeMode, .reborrow⟩ .idle .idle) .idle)

example : Trace childContext .exclusive root localMode { State.start with loans := readers }
    [.issue .worker .reborrow, .finish .worker] { State.start with loans := readers } := by
  have issue : LoanStep childContext .exclusive root localMode readers (.issue .worker .reborrow) workerRead :=
    .inOlder (.inReader (.readIdle .reborrow rfl) trivial)
  exact .next (.next .refl (.plain issue trivial)) (.plain (.inOlder (.inReader .endRead trivial)) trivial)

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

example : LoanStep CheckedResults.empty .exclusive root safeMode .idle (.issue .ordinary .facetSelection) localReader :=
  .readIdle (.select (by simp [Threading.WeakensTo, localMode])) trivial

example (workerMode : Threading) :
    ¬ LoanStep CheckedResults.empty .exclusive root safeMode localReader (.issue .worker .reborrow)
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
  [(sendSlot, sendGrant.declaration .ordinary)] [(sendGrant, .ordinary)]
private def sendReader : Tree := .reading field ⟨.ordinary, sendMode, .result sendGrant⟩ .idle .idle

example : safeMode.WeakensTo sendMode := by
  simp [Threading.WeakensTo, safeMode, sendMode]

example : LoanStep sendContext .shared root safeMode .idle (.issue .ordinary (.result sendGrant)) sendReader :=
  .readIdle (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial

example (workerMode : Threading) :
    ¬ LoanStep sendContext .shared root safeMode sendReader (.issue .worker .reborrow)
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
  [(sharedChildSlot, sharedGrant.declaration .ordinary),
    (transferChildSlot, transferGrant.declaration .ordinary)]
  [(sharedGrant, .ordinary), (transferGrant, .ordinary), (wrongTransferMode, .ordinary), (syncOnlyMode, .ordinary)]
private def sharedChild : Loan := ⟨.ordinary, safeMode, .result sharedGrant⟩
private def transferChild : Loan := ⟨.ordinary, sendMode, .result transferGrant⟩
private def twoFacets : Tree := .reading field transferChild .idle (.reading field sharedChild .idle .idle)

example : Trace twoFacetContext .shared root localMode State.start
    [.issue .ordinary (.result sharedGrant), .issue .ordinary (.result transferGrant), .issue .worker .reborrow,
      .finish .worker, .finish .ordinary, .finish .ordinary] State.start := by
  let sharedOnly := Tree.reading field sharedChild .idle .idle
  let worker := Tree.reading field ⟨.worker, safeMode, .reborrow⟩ .idle .idle
  let sharedWithWorker := Tree.reading field sharedChild worker .idle
  have lendShared : LoanStep twoFacetContext .shared root localMode .idle
      (.issue .ordinary (.result sharedGrant)) sharedOnly :=
    .readIdle (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial
  have lendTransfer : LoanStep twoFacetContext .shared root localMode sharedOnly
      (.issue .ordinary (.result transferGrant)) twoFacets :=
    .readMore (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial
  have runWorker : LoanStep twoFacetContext .shared root localMode twoFacets (.issue .worker .reborrow)
      (.reading field transferChild .idle sharedWithWorker) :=
    .inOlder (.inReader (.readIdle .reborrow rfl) trivial)
  have joinWorker : LoanStep twoFacetContext .shared root localMode
      (.reading field transferChild .idle sharedWithWorker) (.finish .worker) twoFacets :=
    .inOlder (.inReader .endRead trivial)
  exact .next (.next (.next (.next (.next (.next .refl (.plain lendShared trivial)) (.plain lendTransfer trivial))
    (.plain runWorker trivial)) (.plain joinWorker trivial)) (.plain .endRead trivial)) (.plain .endRead trivial)

/-- The Send-only edge cannot start a read worker while the Shared facet lives. -/
example (workerMode : Threading) :
    ¬ LoanStep twoFacetContext .shared root localMode twoFacets (.issue .worker .reborrow)
      (.reading field transferChild (.reading field ⟨.worker, workerMode, .reborrow⟩ .idle .idle)
        (.reading field sharedChild .idle .idle)) := by
  intro issue
  cases issue with
  | inReader childStep =>
      have sync := read_worker_requires_sync (childStep.preserves .idle)
      simp [transferChild, sendMode] at sync

/-- The Shared sibling does not authorize an incorrectly signed second result. -/
example : ¬ LoanStep twoFacetContext .shared root localMode (.reading field sharedChild .idle .idle)
    (.issue .ordinary (.result wrongTransferMode))
    (.reading field ⟨.ordinary, safeMode, .result wrongTransferMode⟩ .idle (.reading field sharedChild .idle .idle)) := by
  intro step
  have valid := step.preserves (.reading (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial .idle .idle)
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
std::thread::scope(|scope| scope.spawn(move || assert_eq!(read.value(), Ok(42))).join().unwrap());

let written = IExclusiveLenderAbi::with_child_visit(derived.as_com_mut(), |mut child| {
    std::thread::scope(|scope| scope.spawn(move || child.set(73)).join().unwrap())
});
assert_eq!(written, Ok(Some(Ok(()))));
```

Both routes use the same exclusive receiver authority and project the same
child path. Both results reborrow for a worker that joins before the
ordinary result or the scoped continuation can finish.
Rust's generated bindings establish the physical prefix and tie the
ordinary loan to the receiver. The compiler probes also reject calling
`loan.reset()` before the last use of the read loan and returning the
scoped loan from `|child| child`. Lean checks the authority trace for the
accepted calls.
-/

private def inheritedRead : ResultGrant := fieldGrant 10 ⟨5, 0⟩ .exclusive localMode .shared safeMode
private def inheritedVisit : ResultGrant := fieldGrant 11 ⟨5, 1⟩ .exclusive localMode .exclusive safeMode
private def inheritedContext : CheckedResults := fixtures
  [(inheritedRead.slot, inheritedRead.declaration .ordinary),
    (inheritedVisit.slot, inheritedVisit.declaration .visitor)]
  [(inheritedRead, .ordinary), (inheritedVisit, .visitor)]

private def inheritedVisitor : Loan := ⟨.visitor, safeMode, .result inheritedVisit⟩
private def inheritedVisitTree : Tree := .writing field .exclusive inheritedVisitor .idle
private def inheritedRunning : Tree := .writing field .exclusive inheritedVisitor
  (.writing field .exclusive ⟨.worker, safeMode, .reborrow⟩ .idle)

example : lenderAccess .exclusive inheritedRunning = none := rfl

example : ¬ LoanStep inheritedContext .exclusive root localMode inheritedRunning (.finishResult inheritedVisit) .idle := by
  intro finish
  have idle := (ending_exclusive finish).1
  cases idle

private def inheritedReadLoan : Loan := ⟨.ordinary, safeMode, .result inheritedRead⟩
private def inheritedReadTree : Tree := .writing field .shared inheritedReadLoan .idle
private def inheritedReadRunning : Tree :=
  .writing field .shared inheritedReadLoan (.reading field ⟨.worker, safeMode, .reborrow⟩ .idle .idle)

example : Trace inheritedContext .exclusive root localMode State.start
    [.issue .ordinary (.result inheritedRead), .issue .worker .reborrow, .finish .worker,
      .finish .ordinary, .issue .visitor (.result inheritedVisit), .issue .worker .reborrow,
      .finish .worker, .finishResult inheritedVisit]
    ⟨.idle, (observed inheritedVisitTree inheritedVisit .visiting).progress.record inheritedVisit.invocation
      (.finished (.ok .visited))⟩ := by
  have read : LoanStep inheritedContext .exclusive root localMode .idle
      (.issue .ordinary (.result inheritedRead)) inheritedReadTree :=
    .writeIdle (fieldOrigin (delivery := .ordinary) ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial
  have spawnRead : LoanStep inheritedContext .exclusive root localMode inheritedReadTree
      (.issue .worker .reborrow) inheritedReadRunning :=
    .inWriter (.readIdle .reborrow rfl) trivial
  have joinRead : LoanStep inheritedContext .exclusive root localMode inheritedReadRunning
      (.finish .worker) inheritedReadTree :=
    .inWriter .endRead trivial
  have endRead : LoanStep inheritedContext .exclusive root localMode inheritedReadTree (.finish .ordinary) .idle :=
    .endWrite
  have enter : LoanStep inheritedContext .exclusive root localMode .idle
      (.issue .visitor (.result inheritedVisit)) inheritedVisitTree :=
    .writeIdle (fieldOrigin (delivery := .visitor) ⟨rfl, rfl, rfl, rfl, rfl⟩) trivial
  have spawn : LoanStep inheritedContext .exclusive root localMode inheritedVisitTree
      (.issue .worker .reborrow) inheritedRunning :=
    .inWriter (.writeIdle .reborrow rfl) trivial
  have start := Trace.next (Trace.refl (state := State.start)) (Step.plain read trivial)
  have ordinary := Trace.next (Trace.next (Trace.next start (.plain spawnRead trivial))
    (.plain joinRead trivial)) (.plain endRead trivial)
  exact .next (.next (.next
    (.next ordinary (.enter enter (fun independent => False.elim (independent rfl)) rfl))
    (.plain spawn trivial)) (.plain (.inWriter .endWrite trivial) trivial)) (.finish .endWrite rfl)

end ComProof.BorrowExamples
