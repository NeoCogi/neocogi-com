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

/-- The field is reachable only from this parent in the example. -/
private theorem field_within : Within root field := ⟨[0], rfl⟩

/-!
## A shared result from a mutable receiver

The provider in `tests/com/integration-tests/exclusive_com.rs` owns the child
through this field. The same `child`, `child_mut`, and `child_read` methods
are used in the two-reader example below. The excerpt includes the actual
borrow and removal methods from its implementation.

```rust
#[com_object(interfaces(IValue, ITransferCell), thread_safe, ownership = exclusive)]
struct Value {
    value: u32,
    drops: Arc<AtomicUsize>,
}
impl IValue for Value {
    fn value(&self) -> Result<u32, NcStatus> {
        Ok(self.value)
    }
    fn set(&mut self, value: u32) -> Result<(), NcStatus> {
        self.value = value;
        Ok(())
    }
}
impl ITransferCell for Value {
    fn value(&self) -> Result<u32, NcStatus> {
        IValue::value(self)
    }
    fn set(&mut self, value: u32) -> Result<(), NcStatus> {
        IValue::set(self, value)
    }
}
impl Drop for Value {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}

#[com_object(IContainer, ownership = exclusive)]
struct Container {
    child: Option<ComBox<IValueAbi, neocogi_com_sdk::ThreadSafe>>,
}

impl IContainer for Container {
    fn child(&self) -> Option<ComRef<'_, IValueAbi, ThreadSafe>> {
        self.child.as_ref().map(ComBox::as_com_ref)
    }

    fn child_mut(&mut self) -> Option<ComMut<'_, IValueAbi, ThreadSafe>> {
        self.child.as_mut().map(ComBox::as_com_mut)
    }

    fn child_read(&mut self) -> Option<ComRef<'_, IValueAbi, ThreadSafe>> {
        self.child.as_ref().map(ComBox::as_com_ref)
    }

    fn remove(&mut self) -> Result<(), NcStatus> {
        self.child = None;
        Ok(())
    }
}
```

The COM fixture `Container::child_read` in
`tests/com/integration-tests/exclusive_com.rs` has a `&mut self` receiver and
returns `Option<ComRef<'_, IValueAbi, ThreadSafe>>`. The Rust probe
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
private def readResult : Tree := .writing field .shared .ordinary .idle

example : Boxed.Reachable localMode root 0 (.owned 0 readResult) :=
  .next .publish (.borrow (.writeIdle field_within trivial))

example : lenderAccess .exclusive readResult = none ∧
    claims .exclusive root readResult = [(.shared, field)] := ⟨rfl, rfl⟩

example : ¬ Boxed.Step localMode root (.owned 0 readResult) .destroy .destroyed := by
  intro destroy
  have idle := Boxed.owner_action_requires_idle destroy (by decide)
  contradiction

example : ¬ Boxed.Step localMode root (.owned 0 readResult) (.transfer 0) (.owned 0 .idle) := by
  intro transfer
  have idle := Boxed.owner_action_requires_idle transfer (by decide)
  contradiction

/-- A Send-only owner can move to another holder. The Rust integration
test moves an `ITransferCellAbi` box into a joined worker. -/
example : Boxed.Step sendMode root (.owned 0 .idle) (.transfer 1) (.owned 1 .idle) :=
  .transfer (Or.inr rfl)

/-- A Sync-only owner may lend shared access across threads. The Rust
type-check test rejects moving such an owner into a spawned worker. -/
example : ¬ Boxed.Step ⟨false, true⟩ root (.owned 0 .idle) (.transfer 1) (.owned 1 .idle) := by
  intro step
  cases step with
  | transfer authority => simp at authority

example : Boxed.Reachable localMode root 0 .destroyed := by
  have issued : Boxed.Reachable localMode root 0 (.owned 0 readResult) :=
    .next .publish (.borrow (.writeIdle field_within trivial))
  have ended : Boxed.Reachable localMode root 0 (.owned 0 .idle) :=
    .next issued (.borrow .endWrite)
  have moved := Boxed.Reachable.next ended (.transfer (Or.inl rfl))
  exact .next moved .destroy

/-!
## Loans from moved inputs

[`moved_inputs_support_receiver_and_scoped_loans`](../../tests/com/integration-tests/exclusive_com.rs#L306)
exercises both providers below. The ordinary result borrows stored state and
uses the same receiver-bound `readResult` as `child_read`. The scoped
provider lends while its local owner lives. The higher-ranked continuation
ends the loan before the local can drop. The corresponding
[compiler checks](../../tests/com/integration-tests/interface_wrapper_type_checks.rs#L231)
reject giving the caller a direct loan from a local box or returning the
scoped loan from the continuation.

```rust
impl IContainer for Container {
    fn store_and_read(&mut self, child: ComBox<IValueAbi, ThreadSafe>) -> Option<ComRef<'_, IValueAbi, ThreadSafe>> {
        self.child = Some(child);
        self.child.as_ref().map(ComBox::as_com_ref)
    }
    fn visit_input<R>(&self, child: ComBox<IValueAbi, ThreadSafe>, lend: impl for<'loan> FnOnce(Option<ComRef<'loan, IValueAbi, ThreadSafe>>) -> R) -> R {
        lend(Some(child.as_com_ref()))
    }
}
```

The scoped part of the fixture checks the local owner on both sides of native
callback completion. `Boxed.owner_action_requires_idle` applies to destruction
of the provider-local owner. See also `Wire.visitor_success_iff_one_checked_delivery`
for checked callback delivery.

```rust
let local = value();
let local_drops = local.drops.clone();
let child = Value::into_box(local).query::<IValueAbi>().unwrap();
assert_eq!(IContainerAbi::with_visit_input(container.as_com_ref(), child, |loan| {
    assert_eq!(local_drops.load(Ordering::SeqCst), 0);
    loan.value().unwrap()
}), Some(42));
assert_eq!(local_drops.load(Ordering::SeqCst), 1);
```
-/

example : Boxed.Reachable localMode root 0 .destroyed := by
  let localLoan : Tree := .reading root .visitor .idle .idle
  have issued : Boxed.Step localMode root (.owned 0 .idle)
      (.borrow (.issue .visitor)) (.owned 0 localLoan) :=
    .borrow (.readIdle (within_self root) trivial)
  have finished : Boxed.Step localMode root (.owned 0 localLoan)
      (.borrow (.finish .visitor)) (.owned 0 .idle) := .borrow .endRead
  exact .next (.next (.next .publish issued) finished) .destroy

/-!
## A visitor with a joined worker

Here is the actual provider from `tests/com/integration-tests/exclusive_com.rs`.
The signature of `child_mut` binds the callback to a fresh loan lifetime.
The `RefCell` field supplies the exclusive target borrow while the receiver
itself remains shared. The `replace` method receives a new owner even while that guard is held.
If admission fails inside the provider, the new owner drops with the error.

```rust
#[com_object(IGuardedCell)]
struct GuardedCell {
    child: RefCell<Option<ComBox<ITransferCellAbi, ThreadSend>>>,
}

impl IGuardedCell for GuardedCell {
    fn replace(&self, child: ComBox<ITransferCellAbi, ThreadSend>) -> Result<(), NcStatus> {
        let Ok(mut field) = self.child.try_borrow_mut() else {
            return Err(NC_E_BUSY);
        };
        let old = field.replace(child);
        drop(field);
        drop(old);
        Ok(())
    }

    fn child_mut<R>(&self, lend: impl for<'loan> FnOnce(Result<Option<ComMut<'loan, ITransferCellAbi, ThreadSend>>, NcStatus>) -> R) -> R {
        match self.child.try_borrow_mut() {
            Ok(mut field) => lend(Ok(field.as_mut().map(ComBox::as_com_mut))),
            Err(_) => lend(Err(NC_E_BUSY)),
        }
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
private def visitor : Tree := .writing field .exclusive .visitor .idle

/-- The worker's edge remains installed until its scope is joined. -/
private def worker : Tree := .writing field .exclusive (.worker sendMode) .idle

/-- The enclosing visitor cannot be released while its worker is live. -/
private def running : Tree := .writing field .exclusive .visitor worker

private theorem issueVisitor : Borrow.Step .exclusive root .idle (.issue .visitor) visitor :=
  .writeIdle field_within trivial

private theorem issueWorker : Borrow.Step .exclusive root visitor (.issue (.worker sendMode)) running :=
  .inWriter (.writeIdle (within_self field) rfl)

example : ¬ Borrow.Step .exclusive root running (.finish .visitor) .idle := by
  intro endVisit
  have idle := (ending_exclusive endVisit).1
  contradiction

-- An ordinary borrow-end event cannot stand in for completion of the visitor.
example : ¬ Borrow.Step .exclusive root visitor (.finish .ordinary) .idle := by
  intro releaseLoan
  have wrongScope := (ending_exclusive releaseLoan).2
  contradiction

example : Trace .exclusive root .idle
    [.issue .visitor, .issue (.worker sendMode), .finish (.worker sendMode), .finish .visitor] .idle :=
  .next (.next (.next (.next .refl issueVisitor) issueWorker) (.inWriter .endWrite)) .endWrite

/-!
## Two readers of one child

The local container lends the same thread-safe child twice. Weakening a
copy of a shared loan to `ThreadLocal` preserves its object and table words.
The original can still enter a joined worker. The generated type-check suite
rejects sending the weakened copy, using the same interface and receiver.

```rust
fn copied_child_loan_can_weaken_without_changing_identity() {
    let child = Value::into_box(value()).query::<IValueAbi>().unwrap();
    let mut owner = Container::into_box(Container { child: Some(child) }).query::<IContainerAbi>().unwrap();
    let first = owner.child().unwrap();
    let second = owner.child().unwrap();
    let local = first.into_thread_local();
    assert!(first.same_object(local));
    assert_eq!(first.as_raw(), local.as_raw());

    std::thread::scope(|scope| {
        let worker = scope.spawn(move || first.value());
        assert_eq!(local.value(), Ok(42));
        assert_eq!(worker.join().unwrap(), Ok(42));
        assert_eq!(second.value(), Ok(42));
    });
    let mut writer = owner.child_mut().unwrap();
    assert_eq!(writer.set(57), Ok(()));
    let read = owner.child_read().unwrap();
    assert_eq!(read.value(), Ok(57));
    let mut moved = owner;
    assert_eq!(moved.remove(), Ok(()));
}
```

The worker trace tracks the reborrow sent to the worker while the second
loan stays live. The ordinary read result from the mutable receiver also
ends before the same-thread owner move in the Rust fixture.

The shared claims coexist. `child_mut()` uses `&mut self` and can only follow
the readers' last use. The trace explicitly finishes both shared edges. Rustc
chooses where the borrows end in the Rust example.
-/

/-- Two read borrowers remain independently usable. No writer can start through
the parent until the last reader releases its loan. -/
private def reader : Tree := .reading field .ordinary .idle .idle
private def readers : Tree := .reading field .ordinary .idle reader

example : Trace .exclusive root .idle [.issue .ordinary, .issue .ordinary] readers :=
  .next (.next .refl (.readIdle (scope := .ordinary) field_within trivial))
    (.readMore (scope := .ordinary) field_within trivial)

example : claims .exclusive root readers =
    [(.shared, field), (.shared, field), (.shared, root)] := rfl

example : ¬ Borrow.Step .exclusive root readers (.issue .ordinary) (.writing field .exclusive .ordinary .idle) := by
  intro conflict
  cases conflict

example : ¬ Borrow.Step .exclusive root reader (.issue .ordinary) (.writing field .exclusive .ordinary .idle) := by
  intro conflict
  cases conflict

example : Trace .exclusive root readers [.finish .ordinary, .finish .ordinary, .issue .ordinary]
    (.writing field .exclusive .ordinary .idle) :=
  .next (.next (.next .refl .endRead) .endRead) (.writeIdle field_within trivial)

/-- The second reader stays at the head. Its older sibling, the first reader,
issues the worker loan and keeps that nested edge through join. -/
private def workerRead (mode : Threading) : Tree :=
  .reading field .ordinary .idle
    (.reading field .ordinary (.reading field (.worker mode) .idle .idle) .idle)

example : Trace .exclusive root readers [.issue (.worker safeMode), .finish (.worker safeMode)] readers := by
  have issue : Step .exclusive root readers (.issue (.worker safeMode)) (workerRead safeMode) :=
    .inOlder (.inReader (.readIdle (within_self field) rfl))
  have join : Step .exclusive root (workerRead safeMode) (.finish (.worker safeMode)) readers :=
    .inOlder (.inReader .endRead)
  exact .next (.next .refl issue) join

example : ¬ Borrow.Step .exclusive root readers (.issue (.worker localMode)) (workerRead localMode) := by
  intro issueWorker
  cases issueWorker with
  | inOlder older =>
      cases older with
      | inReader issue =>
          have sync := read_worker_requires_sync issue
          cases sync

/-!
## Inherited loans from a derived mutable receiver

`DerivedLender` implements the first base's ordinary and scoped methods.
The generated ordinary method is available through the derived wrapper.
The declaring base's scoped helper accepts a reborrow of the derived
`ComMut` through the generated first-base witness. This is the provider
and caller in `tests/com/integration-tests/exclusive_com.rs`.

```rust
#[com_object(IDerivedExclusiveLender, ownership = exclusive)]
/// Stores one child reachable from either view of the same receiver.
struct DerivedLender {
    /// The lender's sole owned child.
    child: ComBox<IValueAbi, ThreadSafe>,
}

impl IExclusiveLender for DerivedLender {
    fn child_read(&mut self) -> Option<ComRef<'_, IValueAbi, ThreadSafe>> {
        Some(self.child.as_com_ref())
    }

    fn child_visit<R>(&mut self, lend: impl for<'loan> FnOnce(Result<Option<ComMut<'loan, IValueAbi, ThreadSafe>>, NcStatus>) -> R) -> R {
        lend(Ok(Some(self.child.as_com_mut())))
    }
}

impl IDerivedExclusiveLender for DerivedLender {
    fn reset(&mut self) -> Result<(), NcStatus> {
        self.child.set(0)
    }
}

/// The declaring marker consumes a reborrow of the derived loan through its base prefix.
#[test]
fn derived_mutable_loan_uses_inherited_ordinary_and_scoped_lenders() {
    let child = Value::into_box(value()).query::<IValueAbi>().unwrap();
    let mut owner = DerivedLender::into_box(DerivedLender { child }).query::<IDerivedExclusiveLenderAbi>().unwrap();
    let mut derived = owner.as_com_mut();
    let read = derived.child_read().unwrap();
    assert_eq!(read.value(), Ok(42));
    derived.reset().unwrap();
    assert_eq!(derived.child_read().unwrap().value(), Ok(0));

    let written = IExclusiveLenderAbi::with_child_visit(derived.as_com_mut(), |mut child| child.set(73));
    assert_eq!(written, Ok(Some(Ok(()))));
    assert_eq!(derived.child_read().unwrap().value(), Ok(73));
    derived.reset().unwrap();
    assert_eq!(derived.child_read().unwrap().value(), Ok(0));
}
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

example : Trace .exclusive root .idle
    [.issue .ordinary, .finish .ordinary, .issue .visitor, .finish .visitor] .idle :=
  .next (.next (.next
    (.next .refl (.writeIdle (scope := .ordinary) (returned := .shared) field_within trivial))
    .endWrite) issueVisitor) .endWrite

end ComProof.BorrowExamples
