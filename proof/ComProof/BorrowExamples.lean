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

/-- This owner can be transferred, but its shared references stay on-thread. -/
private def mode (_ : Place) : Threading := ⟨true, false⟩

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

Below, `root` is the parent and `field` is the child. After `.nativeReturn`,
the claim permits only shared child access. There is still no direct use of
the parent. The model rejects moving or destroying the parent until the child
loan ends, even when the child occupies separate storage.

The successful path through the COM fixture uses the returned child before
removing it. Here `container` already owns a child with value `57`.

```rust
let child = container.child_read().unwrap();      // Issue the loan and return it.
assert_eq!(child.value(), Ok(57));                // Last use of the read loan.
container.remove().unwrap();                     // Destroy the child after the loan.
```

The final proof below includes the native return and then ends the loan
before destruction. It uses parent destruction, which also requires the
dependent child loan to end.
-/

/-- Ordinary native output comes from an exclusive receiver and is read-only.
The parent can resume only once the new borrower releases the result. -/
private def readResult : Tree := .writing field .shared .ordinary .idle

example : Boxed.Reachable mode root 0 (.owned 0 readResult) :=
  .next .publish (.borrow (.writeIdle field_within trivial))

example : Borrow.Step mode .exclusive root readResult .nativeReturn readResult := .returnWrite

example : lenderAccess .exclusive readResult = none ∧
    claims .exclusive root readResult = [(.shared, field)] := ⟨rfl, rfl⟩

example : ¬ Boxed.Step mode root (.owned 0 readResult) .destroy .destroyed := by
  intro destroy
  have idle := Boxed.owner_action_requires_idle destroy (by decide)
  contradiction

example : ¬ Boxed.Step mode root (.owned 0 readResult) (.transfer 1) (.owned 1 .idle) := by
  intro transfer
  have idle := Boxed.owner_action_requires_idle transfer (by decide)
  contradiction

example : Boxed.Reachable mode root 0 .destroyed := by
  have issued : Boxed.Reachable mode root 0 (.owned 0 readResult) :=
    .next .publish (.borrow (.writeIdle field_within trivial))
  have returned : Boxed.Reachable mode root 0 (.owned 0 readResult) :=
    .next issued (.borrow .returnWrite)
  have ended : Boxed.Reachable mode root 0 (.owned 0 .idle) :=
    .next returned (.borrow .endWrite)
  exact .next ended .destroy

/-!
## A visitor with a joined worker

Here is the actual provider from `tests/com/integration-tests/exclusive_com.rs`.
The signature of `child_mut` binds the callback to a fresh loan lifetime.
The `RefCell` field supplies the exclusive target borrow while the receiver
itself remains shared. The `replace` method shows what happens if another
call tries to replace the child while that guard is held.

```rust
#[com_object(IGuardedCell)]
struct GuardedCell {
    child: RefCell<Option<ComBox<ITransferCellAbi, ThreadSend>>>,
}

impl IGuardedCell for GuardedCell {
    fn replace(&self, child: ComBox<ITransferCellAbi, ThreadSend>) -> Result<(), (NcStatus, ComBox<ITransferCellAbi, ThreadSend>)> {
        let Ok(mut field) = self.child.try_borrow_mut() else {
            return Err((NC_E_BUSY, child));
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
private def worker : Tree := .writing field .exclusive .worker .idle

/-- The enclosing visitor cannot be released while its worker is live. -/
private def running : Tree := .writing field .exclusive .visitor worker

private theorem issueVisitor : Borrow.Step mode .exclusive root .idle (.issue .visitor) visitor :=
  .writeIdle field_within trivial

private theorem issueWorker : Borrow.Step mode .exclusive root visitor (.issue .worker) running :=
  .inWriter (.writeIdle (within_self field) rfl)

example : ¬ Borrow.Step mode .exclusive root running (.finish .visitor) .idle := by
  intro endVisit
  have idle := (ending_exclusive endVisit).1
  contradiction

-- An ordinary borrow-end event cannot stand in for completion of the visitor.
example : ¬ Borrow.Step mode .exclusive root visitor (.finish .ordinary) .idle := by
  intro releaseLoan
  have wrongScope := (ending_exclusive releaseLoan).2
  contradiction

example : Trace mode .exclusive root .idle
    [.issue .visitor, .issue .worker, .finish .worker, .finish .visitor] .idle :=
  .next (.next (.next (.next .refl issueVisitor) issueWorker) (.inWriter .endWrite)) .endWrite

/-!
## Two readers of one child

`abi_container_transfer_and_removal_preserve_exclusive_ownership` checks
both loans before requesting a writer.

```rust
let first = container.child().unwrap();
let second = container.child().unwrap();
assert!(first.same_object(second));
let mut writer = container.child_mut().unwrap();
assert_eq!(writer.set(57), Ok(()));
```

The shared claims coexist. `child_mut()` uses `&mut self` and can only follow
the readers' last use. The trace explicitly finishes both shared edges. Rustc
chooses where the borrows end in the Rust example.
-/

/-- Two read borrowers remain independently usable. No writer can start through
the parent until the last reader releases its loan. -/
private def reader : Tree := .reading field .ordinary .idle .idle
private def readers : Tree := .reading field .ordinary .idle reader

example : Trace mode .exclusive root .idle [.issue .ordinary, .issue .ordinary] readers :=
  .next (.next .refl (.readIdle (scope := .ordinary) field_within trivial))
    (.readMore (scope := .ordinary) field_within trivial)

example : claims .exclusive root readers =
    [(.shared, field), (.shared, field), (.shared, root)] := rfl

example : ¬ Borrow.Step mode .exclusive root readers (.issue .ordinary) (.writing root .exclusive .ordinary .idle) := by
  intro conflict
  cases conflict

example : Trace mode .exclusive root readers [.finish .ordinary, .finish .ordinary] .idle :=
  .next (.next .refl .endRead) .endRead

end ComProof.BorrowExamples
