import ComProof.Boxed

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

/-- Root place for the boxed parent. -/
private def root : Place := []

/-- Leaf place held in a field of the parent. -/
private def field : Place := [0]

/-- The fixture declares one exact result mode for its child field and none elsewhere. -/
private def childModes (mode : Threading) : ProjectionModes :=
  fun place => if place = field then [mode] else []

/-- The two-facet fixture declares only its Shared and Send-only child result slots. -/
private def twoFacetModes : ProjectionModes :=
  fun place => if place = field then [safeMode, sendMode] else []

/-- The provider lends a distinct child at the exact mode declared by its interface. -/
private theorem field_origin (mode : Threading) {parentMode : Threading} :
    LoanOrigin (childModes mode) root parentMode field mode :=
  .project ⟨[0], rfl⟩ (by decide) (by simp [childModes])

private def ordinarySafe : Loan := ⟨.ordinary, safeMode⟩
private def ordinaryLocal : Loan := ⟨.ordinary, localMode⟩
private def visitorSend : Loan := ⟨.visitor, sendMode⟩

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
private def readResult : Tree := .writing field .shared ordinarySafe .idle

example : Boxed.Reachable (childModes safeMode) localMode root 0 (.owned 0 readResult) :=
  .next .publish (.borrow (.writeIdle (field_origin safeMode) (by trivial)))

example : lenderAccess .exclusive readResult = none ∧
    claims .exclusive root readResult = [(.shared, field)] := ⟨rfl, rfl⟩

example : ¬ Boxed.Step (childModes safeMode) localMode root (.owned 0 readResult) .destroy .destroyed := by
  intro destroy
  have idle := Boxed.owner_action_requires_idle destroy (by decide)
  contradiction

example : ¬ Boxed.Step (childModes safeMode) localMode root (.owned 0 readResult) (.transfer 0) (.owned 0 .idle) := by
  intro transfer
  have idle := Boxed.owner_action_requires_idle transfer (by decide)
  contradiction

/-- A Send-only owner can move to another holder. The Rust integration
test moves an `ITransferCellAbi` box into a joined worker. -/
example : Boxed.Step (childModes safeMode) sendMode root (.owned 0 .idle) (.transfer 1) (.owned 1 .idle) :=
  .transfer (Or.inr rfl)

/-- A Sync-only owner may lend shared access across threads. The Rust
type-check test rejects moving such an owner into a spawned worker. -/
example : ¬ Boxed.Step (childModes safeMode) ⟨false, true⟩ root (.owned 0 .idle) (.transfer 1) (.owned 1 .idle) := by
  intro step
  cases step with
  | transfer authority => simp at authority

example : Boxed.Reachable (childModes safeMode) localMode root 0 .destroyed := by
  have issued : Boxed.Reachable (childModes safeMode) localMode root 0 (.owned 0 readResult) :=
    .next .publish (.borrow (.writeIdle (field_origin safeMode) (by trivial)))
  have ended : Boxed.Reachable (childModes safeMode) localMode root 0 (.owned 0 .idle) :=
    .next issued (.borrow .endWrite)
  have moved := Boxed.Reachable.next ended (.transfer (Or.inl rfl))
  exact .next moved .destroy

/-!
## Loans from moved inputs

[`moved_inputs_support_receiver_and_scoped_loans`](../../tests/com/integration-tests/exclusive_com.rs#L314)
exercises both providers below. The ordinary result borrows stored state and
uses the same receiver-bound `readResult` as `child_read`. The scoped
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

/-- The provider-local owner can be destroyed once its visitor has ended.
The open visitor state forbids destruction. -/
theorem provider_local_loan_ends_before_moved_input_drops :
  let localLoan : Tree := .reading root ⟨.visitor, safeMode⟩ .idle .idle
  Boxed.Step (fun _ => []) safeMode root (.owned 0 .idle)
      (.borrow (.issue .visitor)) (.owned 0 localLoan) ∧
    (¬ Boxed.Step (fun _ => []) safeMode root (.owned 0 localLoan) .destroy .destroyed) ∧
    Boxed.Step (fun _ => []) safeMode root (.owned 0 localLoan)
      (.borrow (.finish .visitor)) (.owned 0 .idle) ∧
    Boxed.Step (fun _ => []) safeMode root (.owned 0 .idle) .destroy .destroyed := by
  intro localLoan
  refine ⟨.borrow (.readIdle .reborrow (by trivial)), ?_, .borrow .endRead, .destroy⟩
  intro earlyDrop
  dsimp [localLoan] at earlyDrop
  cases earlyDrop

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

/-- The guarded visitor first opens a loan of its own. Within that loan it can
transfer an exclusive reborrow to a worker, even with Send-only evidence. -/
private def visitor : Tree := .writing field .exclusive visitorSend .idle

/-- The worker edge remains installed until its scope joins. -/
private def worker : Tree := .writing field .exclusive ⟨.worker, sendMode⟩ .idle

private def running : Tree := .writing field .exclusive visitorSend worker

private theorem issueVisitor :
    Step (childModes sendMode) .exclusive root localMode .idle (.issue .visitor) visitor :=
  .writeIdle (field_origin sendMode) (by trivial)

private theorem issueWorker :
    Step (childModes sendMode) .exclusive root localMode visitor (.issue .worker) running :=
  .inWriter (.writeIdle .reborrow rfl)

example : ¬ Step (childModes sendMode) .exclusive root localMode running (.finish .visitor) .idle := by
  intro endVisit
  have idle := (ending_exclusive endVisit).1
  contradiction

example : ¬ Step (childModes sendMode) .exclusive root localMode visitor (.finish .ordinary) .idle := by
  intro releaseLoan
  have wrongScope := (ending_exclusive releaseLoan).2
  contradiction

example : Trace (childModes sendMode) .exclusive root localMode .idle
    [.issue .visitor, .issue .worker, .finish .worker, .finish .visitor] .idle :=
  .next (.next (.next (.next .refl issueVisitor) issueWorker) (.inWriter .endWrite)) .endWrite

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

private def sharedVisitor : Tree := .reading root ⟨.visitor, safeMode⟩ .idle .idle
private def sharedWorker : Tree := .reading root ⟨.worker, safeMode⟩ .idle .idle
private def visitorWithWorker : Tree := .reading root ⟨.visitor, safeMode⟩ sharedWorker .idle

private theorem issueSharedVisitor :
    Step (fun _ => []) .shared root safeMode .idle (.issue .visitor) sharedVisitor :=
  .readIdle .reborrow (by trivial)

example : Trace (fun _ => []) .shared root safeMode .idle
    [.issue .visitor, .issue .worker, .finish .visitor] sharedWorker := by
  have issueSibling : Step (fun _ => []) .shared root safeMode sharedVisitor (.issue .worker)
      (.reading root ⟨.worker, safeMode⟩ .idle sharedVisitor) :=
    .readMore .reborrow rfl
  exact .next (.next (.next .refl issueSharedVisitor) issueSibling) (.inOlder .endRead)

example : ¬ Step (fun _ => []) .shared root safeMode visitorWithWorker (.finish .visitor) .idle := by
  intro finish
  obtain ⟨_, _, retained⟩ := finishing_with_live_read_child finish (by decide)
  cases retained

example : Trace (fun _ => []) .shared root safeMode .idle
    [.issue .visitor, .issue .worker, .finish .worker, .finish .visitor] .idle := by
  have issueChild : Step (fun _ => []) .shared root safeMode sharedVisitor (.issue .worker) visitorWithWorker :=
    .inReader (.readIdle .reborrow rfl)
  exact .next (.next (.next (.next .refl issueSharedVisitor) issueChild) (.inReader .endRead)) .endRead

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

/-- Two read borrowers remain independently usable. -/
private def reader : Tree := .reading field ordinarySafe .idle .idle
private def readers : Tree := .reading field ordinarySafe .idle reader

example : Trace (childModes safeMode) .exclusive root localMode .idle
    [.issue .ordinary, .issue .ordinary] readers :=
  .next (.next .refl (.readIdle (field_origin safeMode) (by trivial)))
    (.readMore (field_origin safeMode) (by trivial))

example : claims .exclusive root readers =
    [(.shared, field), (.shared, field), (.shared, root)] := rfl

example : ¬ Step (childModes safeMode) .exclusive root localMode readers
    (.issue .ordinary) (.writing field .exclusive ordinarySafe .idle) := by
  intro conflict
  cases conflict

example : Trace (childModes safeMode) .exclusive root localMode readers
    [.finish .ordinary, .finish .ordinary, .issue .ordinary] (.writing field .exclusive ordinarySafe .idle) :=
  .next (.next (.next .refl .endRead) .endRead) (.writeIdle (field_origin safeMode) (by trivial))

/-- A worker can borrow the first reader while the second reader stays live. -/
private def workerRead : Tree := .reading field ordinarySafe .idle
  (.reading field ordinarySafe (.reading field ⟨.worker, safeMode⟩ .idle .idle) .idle)

example : Trace (childModes safeMode) .exclusive root localMode readers
    [.issue .worker, .finish .worker] readers := by
  have issue : Step (childModes safeMode) .exclusive root localMode readers (.issue .worker) workerRead :=
    .inOlder (.inReader (.readIdle .reborrow rfl))
  exact .next (.next .refl issue) (.inOlder (.inReader .endRead))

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

private def localReader : Tree := .reading root ordinaryLocal .idle .idle

example : Step (fun _ => []) .exclusive root safeMode .idle (.issue .ordinary) localReader :=
  .readIdle (.select (by simp [Threading.WeakensTo, localMode])) (by trivial)

example (workerMode : Threading) :
    ¬ Step (fun _ => []) .exclusive root safeMode localReader (.issue .worker)
      (.reading root ordinaryLocal (.reading root ⟨.worker, workerMode⟩ .idle .idle) .idle) := by
  intro issue
  cases issue with
  | inReader childStep =>
      have sync := read_worker_requires_sync (childStep.preserves .idle)
      simp [ordinaryLocal, localMode] at sync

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

private def sendReader : Tree := .reading field ⟨.ordinary, sendMode⟩ .idle .idle

example : safeMode.WeakensTo sendMode := by
  simp [Threading.WeakensTo, safeMode, sendMode]

/-- The caller acquires the declared Send-only evidence from the same slot. -/
example : Step (childModes sendMode) .shared root safeMode .idle (.issue .ordinary) sendReader :=
  .readIdle (field_origin sendMode) (by trivial)

/-- The declared Send-only slot cannot issue a Shared child loan. -/
example : ¬ LoanOrigin (childModes sendMode) root safeMode field safeMode := by
  intro origin
  cases origin with
  | project _ _ declared => simp [childModes, sendMode, safeMode] at declared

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
private def twoFacets : Tree :=
  .reading field ⟨.ordinary, sendMode⟩ .idle (.reading field ordinarySafe .idle .idle)

example : Trace twoFacetModes .shared root localMode .idle
    [.issue .ordinary, .issue .ordinary, .issue .worker, .finish .worker,
      .finish .ordinary, .finish .ordinary] .idle := by
  let sharedChild := Tree.reading field ordinarySafe .idle .idle
  let worker := Tree.reading field ⟨.worker, safeMode⟩ .idle .idle
  let sharedWithWorker := Tree.reading field ordinarySafe worker .idle
  have lendShared : Step twoFacetModes .shared root localMode .idle
      (.issue .ordinary) sharedChild :=
    .readIdle (.project ⟨[0], rfl⟩ (by decide) (by simp [twoFacetModes])) (by trivial)
  have lendTransfer : Step twoFacetModes .shared root localMode sharedChild
      (.issue .ordinary) twoFacets :=
    .readMore (.project ⟨[0], rfl⟩ (by decide) (by simp [twoFacetModes])) (by trivial)
  have runWorker : Step twoFacetModes .shared root localMode twoFacets
      (.issue .worker) (.reading field ⟨.ordinary, sendMode⟩ .idle sharedWithWorker) :=
    .inOlder (.inReader (.readIdle .reborrow rfl))
  have joinWorker : Step twoFacetModes .shared root localMode
      (.reading field ⟨.ordinary, sendMode⟩ .idle sharedWithWorker)
      (.finish .worker) twoFacets :=
    .inOlder (.inReader .endRead)
  exact .next (.next (.next (.next (.next (.next .refl lendShared) lendTransfer)
    runWorker) joinWorker) .endRead) .endRead

/-- In the same two-facet tree, the Send-only facet cannot spawn a worker. -/
example (workerMode : Threading) :
    ¬ Step twoFacetModes .shared root localMode twoFacets (.issue .worker)
      (.reading field ⟨.ordinary, sendMode⟩
        (.reading field ⟨.worker, workerMode⟩ .idle .idle)
        (.reading field ordinarySafe .idle .idle)) := by
  intro issue
  cases issue with
  | inReader childStep =>
      have sync := read_worker_requires_sync (childStep.preserves .idle)
      simp [sendMode] at sync

/-- An undeclared Sync-only result mode cannot be projected even though the child
has Shared backing. -/
example : ¬ LoanOrigin twoFacetModes root localMode field ⟨false, true⟩ := by
  intro origin
  cases origin with
  | project _ _ declared => simp [twoFacetModes, safeMode, sendMode] at declared

/-- The nested worker would reborrow the child's place via `Step.inReader`. -/
example (workerMode : Threading) :
    ¬ Step (childModes sendMode) .shared root safeMode sendReader (.issue .worker)
      (.reading field ⟨.ordinary, sendMode⟩ (.reading field ⟨.worker, workerMode⟩ .idle .idle) .idle) := by
  intro issue
  cases issue with
  | inReader childStep =>
      have sync := read_worker_requires_sync (childStep.preserves .idle)
      simp [sendMode] at sync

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

example : Trace (childModes safeMode) .exclusive root localMode .idle
    [.issue .ordinary, .finish .ordinary, .issue .visitor, .finish .visitor] .idle :=
  .next (.next (.next
    (.next .refl (.writeIdle (scope := .ordinary) (returned := .shared) (field_origin safeMode) (by trivial)))
    .endWrite)
    (.writeIdle (loanMode := safeMode) (scope := .visitor) (target := field)
      (returned := .exclusive) (field_origin safeMode) (by trivial))) .endWrite

end ComProof.BorrowExamples
