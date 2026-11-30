import Std

/-!
# A scoped Rust borrow calculus

One root represents a unique owner or an existing lawful reference. A place is a
path within that root. An owned child reached through its parent can occupy a
descendant path even when its storage is a separate allocation. The model
conservatively reserves the source place for lending. It does not infer Rust
lifetimes or implement rustc's treatment of disjoint places and two-phase borrows.

The tree records live loans, not object addresses or data. Paths and the movement
of a linear token stand for proven provenance. All independently callable routes
to a boxed value must belong to the same tree for the exclusion theorem to apply.

## Rust correspondence

`ComBox::as_com_ref` and `ComBox::as_com_mut` in `crates/core/src/boxed.rs`
lend from `&self` and `&mut self` respectively. `ComMut::as_com_ref` and
`ComMut::as_com_mut` in `crates/core/src/ptr.rs` lend again from a live loan.
The `ComRef<'a, T>` and `ComMut<'a, T>` types carry a lifetime and a signed
interface. Rust reads the marker's Send and Sync traits. Native providers owe
the same guarantees for their signed interfaces. A reborrow keeps the same
signature. Selecting another facet uses its signature, checked against the
source. An ABI return slot can also obtain permissions from a separate lender.
The child rule models that case for distinct child places.

`Valid`, `Step.preserves`, and `Trace.preserves` check that every modeled step
maintains the permission tree. `Within`, `within_self`, `within_trans`, and
`claim_within` connect a projected loan to its lending root. An interface
projection such as `ComBox::query_ref` changes the table used for dispatch while
leaving the allocation and lender intact. A child field can have a separate
allocation, so these proofs concern authority paths. They assume the Rust or
native adapter selected a real child and supplied readable live storage.
-/

namespace ComProof.Borrow

/-- Shared authority permits shared receiver methods, including interior mutation.
Exclusive authority also permits whole-value mutable receiver methods. -/
inductive Access where
  | shared
  | exclusive
  deriving DecidableEq, Repr

/-- An authority path through distinct children. Same-object borrowed table
lookup keeps the place and selects the target interface's permissions. -/
abbrev Place := List Nat

/-- A loan can stay on the same target or project a descendant of its lender. -/
def Within (outer inner : Place) : Prop :=
  ∃ fields : Place, inner = outer ++ fields

/-- Every lender may reborrow its own place. -/
theorem within_self (place : Place) : Within place place :=
  ⟨[], by simp⟩

/-- Repeated projections cannot escape their original place. -/
theorem within_trans {outer mid inner : Place}
    (h₁ : Within outer mid) (h₂ : Within mid inner) : Within outer inner := by
  obtain ⟨a, rfl⟩ := h₁
  obtain ⟨b, rfl⟩ := h₂
  exact ⟨a ++ b, by simp [List.append_assoc]⟩

/-- Independent evidence for exclusive transfer and shared use on another thread. -/
structure Threading where
  /-- The provider's value and applicable destruction can move to another thread. -/
  send : Bool
  /-- The provider permits a shared reference to be used from another thread. -/
  sync : Bool
  deriving DecidableEq, Repr

/-- Moving a read loan relies on Sync. Moving an exclusive loan relies on Send. -/
def canSend (mode : Threading) : Access → Bool
  | .shared => mode.sync
  | .exclusive => mode.send

/-- A handle may keep or discard its current thread permissions. -/
def Threading.WeakensTo (source target : Threading) : Prop :=
  (target.send = true → source.send = true) ∧ (target.sync = true → source.sync = true)

/-- Keeping the same mode preserves both permissions. -/
theorem Threading.weakens_refl (mode : Threading) : mode.WeakensTo mode := ⟨id, id⟩

/-- A weakened mode can only authorize workers its source could authorize. -/
theorem Threading.WeakensTo.canSend {source target : Threading} (bounded : source.WeakensTo target)
    {access : Access} (allowed : canSend target access = true) : canSend source access = true := by
  cases access
  · exact bounded.2 allowed
  · exact bounded.1 allowed

/-- Declared signed result modes for each projected child place in the trace. A
modeled projection assumes the producer supplies a lawful loan matching one of
the exact modes declared for that child place. -/
abbrev ProjectionModes := Place → List Threading

/-- A loan selects an authorized facet at the same place (with `reborrow` as the
identity case) or projects a distinct child using one of the exact signed result
modes declared for that child place. Rust reborrows preserve the exact interface
marker and object/table pair; a same-place facet selection may choose a
different table with equal or weaker permissions. The model tracks lifetime and
permissions and assumes a selected table was found. -/
inductive LoanOrigin (projections : ProjectionModes) (lender : Place) (mode : Threading) :
    Place → Threading → Prop where
  | select : mode.WeakensTo loanMode → LoanOrigin projections lender mode lender loanMode
  | project : Within lender target → target ≠ lender →
      loanMode ∈ projections target → LoanOrigin projections lender mode target loanMode

/-- A direct reborrow preserves the lender's place and threading permissions. -/
theorem LoanOrigin.reborrow {projections : ProjectionModes} {lender : Place} {mode : Threading} :
    LoanOrigin projections lender mode lender mode :=
  .select mode.weakens_refl

/-- Each source leaves the loan within its lender's lifetime tree. -/
theorem LoanOrigin.within (origin : LoanOrigin projections lender mode target loanMode) :
    Within lender target := by
  cases origin with
  | select => exact within_self _
  | project nested _ _ => exact nested

/-- A same-place loan can only preserve or weaken its current lender's mode. -/
theorem LoanOrigin.same_place (origin : LoanOrigin projections place mode place loanMode) :
    mode.WeakensTo loanMode := by
  cases origin with
  | select bounded => exact bounded
  | project _ distinct _ => exact False.elim (distinct rfl)

/-- Distinguish ordinary regions, native visits, and workers that must join. -/
inductive Scope where
  | ordinary
  | visitor
  | worker
  deriving DecidableEq, Repr

/-- A live loan carries the mode of this particular handle and its end condition. -/
structure Loan where
  /-- The event that ends this loan. -/
  scope : Scope
  /-- Thread permissions of the loan's signed interface. -/
  mode : Threading
  deriving DecidableEq, Repr

/-- Worker admission uses the same mode that nested reborrows will inherit. -/
def Loan.permits (loan : Loan) (access : Access) : Prop :=
  match loan.scope with
  | .ordinary | .visitor => True
  | .worker => canSend loan.mode access = true

/-- Outstanding descendants of one lender.

`reading` keeps one child and a sibling list represented by another tree at the
same place. The sibling tree has only shared authority, including the residual
read authority of the lender. `writing` suspends the lender completely. Its child
may have a read-only result because the *source* borrow and output permission
are independent. The scope distinguishes ordinary end, callback end and join. -/
inductive Tree where
  | idle
  | reading (place : Place) (loan : Loan) (child older : Tree)
  | writing (place : Place) (returned : Access) (loan : Loan) (child : Tree)
  deriving DecidableEq, Repr

/-- Independently usable whole-value authority at one point in a trace. A shared
claim can still perform whatever interior mutation its normal Rust API permits. -/
abbrev Claim := Access × Place

/-- The active frontier of the loan tree. An exclusive source has no active claim
of its own while delegated, even when its child only has shared permission. -/
def claims (access : Access) (place : Place) : Tree → List Claim
  | .idle => [(access, place)]
  | .reading target _ child older =>
      claims .shared target child ++ claims .shared place older
  | .writing target returned _ child => claims returned target child

/-- Direct access left with the original lender. The returned child's access is
recorded separately, so a read result from an exclusive receiver still suspends
all direct use of that receiver. -/
def lenderAccess (access : Access) : Tree → Option Access
  | .idle => some access
  | .reading .. => some .shared
  | .writing .. => none

/-- Even a read-only result keeps its exclusive receiver suspended. The test
`Container::child_read` in `tests/com/integration-tests/exclusive_com.rs`
has this shape. `proof/tests/fail/read_mutably_borrowed_source.rs` uses ordinary
Rust references to check that parent access conflicts with this source loan. -/
theorem exclusive_source_suspends_lender (place : Place) (returned : Access)
    (loan : Loan) (child : Tree) :
    lenderAccess .exclusive (.writing place returned loan child) = none := rfl

/-- A shared reborrow pauses the original holder's exclusive access and leaves
shared use available. See `ComBox::as_com_ref` and the two-reader trace in
`BorrowExamples.lean`. -/
theorem shared_source_allows_lender_read (access : Access) (place : Place)
    (loan : Loan) (child older : Tree) :
    lenderAccess access (.reading place loan child older) = some .shared := rfl

/-- Well-formed authority and admitted loans. Descendants inherit their
lender's recorded mode. An older shared sibling still borrows the source
with its original mode. Only exclusive source authority creates a writer. -/
inductive Valid (projections : ProjectionModes) : Access → Place → Threading → Tree → Prop where
  | idle : Valid projections access place mode .idle
  | reading : LoanOrigin projections place mode target loan.mode → loan.permits .shared →
      Valid projections .shared target loan.mode child → Valid projections .shared place mode older →
      Valid projections access place mode (.reading target loan child older)
  | writing : LoanOrigin projections place mode target loan.mode → loan.permits returned →
      Valid projections returned target loan.mode child →
      Valid projections .exclusive place mode (.writing target returned loan child)

/-- Issue a lawful loan or end its ordinary, visitor, or worker scope.
For COM results, acquisition supplies the actual declaration, lender, access
and delivery form. The tree tracks loan dependencies. Callback stack order
and lexical worker scope are premises supplied by the implementation. -/
inductive Event where
  | issue (scope : Scope)
  | finish (scope : Scope)
  deriving DecidableEq, Repr

/-- Check loan provenance and worker permission when installing an edge.
A nested transition gets its lender's mode from that edge. Ending a scope
requires all descendants to have ended. -/
inductive Step (projections : ProjectionModes) : Access → Place → Threading → Tree → Event → Tree → Prop where
  | readIdle : LoanOrigin projections place mode target loanMode → (Loan.mk scope loanMode).permits .shared →
      Step projections access place mode .idle (.issue scope) (.reading target ⟨scope, loanMode⟩ .idle .idle)
  | readMore : LoanOrigin projections place mode target loanMode → (Loan.mk scope loanMode).permits .shared →
      Step projections access place mode (.reading old olderLoan child older) (.issue scope)
        (.reading target ⟨scope, loanMode⟩ .idle (.reading old olderLoan child older))
  | writeIdle : LoanOrigin projections place mode target loanMode → (Loan.mk scope loanMode).permits returned →
      Step projections .exclusive place mode .idle (.issue scope) (.writing target returned ⟨scope, loanMode⟩ .idle)
  | endRead : Step projections access place mode (.reading target loan .idle older) (.finish loan.scope) older
  | endWrite : Step projections .exclusive place mode (.writing target returned loan .idle)
      (.finish loan.scope) .idle
  | inReader : Step projections .shared target loan.mode before event after →
      Step projections access place mode (.reading target loan before older) event
        (.reading target loan after older)
  | inOlder : Step projections .shared place mode before event after →
      Step projections access place mode (.reading target loan child before) event
        (.reading target loan child after)
  | inWriter : Step projections returned target loan.mode before event after →
      Step projections .exclusive place mode (.writing target returned loan before) event
        (.writing target returned loan after)

/-- Using a tree with shared authority cannot yield a whole-value exclusive claim. -/
theorem shared_no_writer (valid : Valid projections .shared place mode tree)
    (target : Place) : (.exclusive, target) ∉ claims .shared place tree := by
  induction tree generalizing place mode with
  | idle => simp [claims]
  | reading childPlace scope child older childIH olderIH =>
      cases valid with
      | reading _ _ childValid olderValid =>
          simpa [claims] using And.intro (childIH childValid) (olderIH olderValid)
  | writing => cases valid

/-- A shared-only tree can be used under an exclusive source that has lent out
shared references. The caller gets the original authority back after it drains. -/
theorem shared_valid_under (valid : Valid projections .shared place mode tree) :
    Valid projections access place mode tree := by
  cases valid with
  | idle => exact .idle
  | reading origin permits child older => exact .reading origin permits child older

/-- The frontier of a writer is a singleton. This proves exclusion for independently
usable reads and writes without assuming pairwise exclusion as a transition guard.
`ComBox::as_com_mut`, `ComMut::as_com_mut` and generated mutable receivers need this
authority. The theorem is scoped to one valid tree. A raw address copied outside
the tree does not establish a second lawful receiver. -/
theorem writer_is_only_claim
    (valid : Valid projections access place mode tree) {target : Place}
    (writer : (.exclusive, target) ∈ claims access place tree) :
    claims access place tree = [(.exclusive, target)] := by
  induction tree generalizing access place mode with
  | idle => simpa [claims] using (List.mem_singleton.mp writer).symm
  | reading childPlace scope child older _ _ =>
      cases valid with
      | reading _ _ childValid olderValid =>
          exact False.elim (by
            rcases List.mem_append.mp writer with inChild | inOlder
            · exact shared_no_writer childValid target inChild
            · exact shared_no_writer olderValid target inOlder)
  | writing childPlace returned scope child childIH =>
      cases valid with
      | writing _ _ childValid => exact childIH childValid writer

/-- All usable claims refer to the root or a descendant of the root. This theorem
also applies when a read-only child is obtained from an exclusive source. -/
theorem claim_within (valid : Valid projections access place mode tree)
    (member : claim ∈ claims access place tree) : Within place claim.2 := by
  induction valid with
  | idle =>
      have eq := List.mem_singleton.mp member
      cases eq
      exact within_self _
  | reading origin _ _ _ childIH olderIH =>
      rcases List.mem_append.mp member with inChild | inOlder
      · exact within_trans origin.within (childIH inChild)
      · exact olderIH inOlder
  | writing origin _ _ childIH => exact within_trans origin.within (childIH member)

/-- Issuance supplies mode evidence for the new edge. A nested change keeps
the evidence for every enclosing and independent loan. -/
theorem Step.preserves (step : Step projections access place mode before event after)
    (valid : Valid projections access place mode before) : Valid projections access place mode after := by
  induction step with
  | readIdle origin permits => exact .reading origin permits .idle .idle
  | readMore origin permits =>
      cases valid with
      | reading current allowed child older =>
          exact .reading origin permits .idle (.reading current allowed child older)
  | writeIdle origin permits => exact .writing origin permits .idle
  | endRead =>
      cases valid with
      | reading _ _ _ older => exact shared_valid_under older
  | endWrite => exact .idle
  | inReader _ ih =>
      cases valid with
      | reading origin permits child older => exact .reading origin permits (ih child) older
  | inOlder _ ih =>
      cases valid with
      | reading origin permits child older => exact .reading origin permits child (ih older)
  | inWriter _ ih =>
      cases valid with
      | writing origin permits child => exact .writing origin permits (ih child)

/-- Finite traces retain the order of loan issuance, nested activity and release. -/
inductive Trace (projections : ProjectionModes) (access : Access) (place : Place) (mode : Threading) :
    Tree → List Event → Tree → Prop where
  | refl : Trace projections access place mode tree [] tree
  | next : Trace projections access place mode first events before →
      Step projections access place mode before event after →
      Trace projections access place mode first (events ++ [event]) after

/-- Reachable trees retain authority, lender provenance, and worker permission. -/
theorem Trace.preserves (trace : Trace projections access place mode first events last)
    (valid : Valid projections access place mode first) : Valid projections access place mode last := by
  induction trace with
  | refl => exact valid
  | next _ step ih => exact step.preserves ih

/-- A trace rooted in shared access has no whole-value writer in that tree.
`ComArc::as_com_ref` uses this shared path. A shared method can still use
interior mutability. A field guard can grant a separate exclusive root, as
`GuardedCell::child_mut` does in `BorrowExamples.lean`. -/
theorem Trace.shared_never_writes
    (trace : Trace projections .shared place mode .idle events last) (target : Place) :
    (.exclusive, target) ∉ claims .shared place last :=
  shared_no_writer (trace.preserves .idle) target

/-- Releasing an exclusive edge requires its matching finish event and an idle
child. In particular a nested worker must join before a visitor can finish.
The `scoped_mutable_result_holds_field_guard_through_joined_worker` Rust test
shows the `RefCell` guard, synchronous callback, and `std::thread::scope` that
provide those boundaries in one COM provider. Worker completion is a premise. -/
theorem ending_exclusive
    (step : Step projections .exclusive place mode (.writing target returned loan child) event .idle) :
    child = .idle ∧ event = .finish loan.scope := by
  cases step
  exact ⟨rfl, rfl⟩

/-- A finish event cannot remove this shared edge while it has a live child.
It can still finish a loan inside the child tree or an independent sibling. -/
theorem finishing_with_live_read_child
    (step : Step projections access place mode (.reading target loan child older) (.finish scope) after)
    (live : child ≠ .idle) : ∃ child' older', after = .reading target loan child' older' := by
  cases step with
  | endRead => exact False.elim (live rfl)
  | inReader _ | inOlder _ => exact ⟨_, _, rfl⟩

/-- A same-place shared worker requires Sync from its lender. The valid head
can have descendants and older siblings from any number of prior steps. -/
theorem read_worker_requires_sync
    (valid : Valid projections access place mode
      (.reading place ⟨.worker, loanMode⟩ child older)) : mode.sync = true := by
  cases valid with
  | reading origin permits _ _ => exact origin.same_place.canSend (access := .shared) permits

/-- A worker loan derived at the same place needs its lender's Send or Sync,
according to the permission actually returned. A mutable source can lend a
read-only result. -/
theorem writing_worker_checks_returned_permission
    (valid : Valid projections .exclusive place mode
      (.writing place returned ⟨.worker, loanMode⟩ child)) :
    canSend mode returned = true := by
  cases valid with
  | writing origin permits _ => exact origin.same_place.canSend permits

/-!
## Reading through a writer before reborrowing mutably

The Rust loan uses the mode of the boxed owner's selected interface. The returned
lifetime is tied to the borrow of the owner. See `ComBox::as_com_mut` in
`crates/core/src/boxed.rs` for the body and checked construction contract.

```rust
fn borrow_mut<T: ComInterface + ?Sized>(
    owner: &mut ComBox<T>,
) -> ComMut<'_, T> {
    owner.as_com_mut()
}
```

```rust
use neocogi_com::{ComBox, IUnknown};

fn read_then_write(mut owner: ComBox<IUnknown>) {
    let mut writer = owner.as_com_mut();          // 1. Issue an exclusive loan.
    {
        let reader = writer.as_com_ref();        // 2. Reborrow for reading.
        let _pair = reader.as_raw();             // The shared reborrow is still live here.
    }                                           // 3. End the shared reborrow.
    let _writer_again = writer.as_com_mut();      // 4. Issue an exclusive reborrow.
}
```

The Lean example follows those four events. Every loan targets `[]`, the
same allocation root. After step 2 the usable claims are both shared, one
from `reader` and the other from the read-only use left with `writer`.
After step 4 only the inner writer has usable authority. The Rust handle
constructors supply the provenance assumed by the modeled root.
-/

private def localMode : Threading := ⟨false, false⟩
private def ordinaryLocal : Loan := ⟨.ordinary, localMode⟩

private def outerWriter : Tree := .writing [] .exclusive ordinaryLocal .idle
private def writerWithReader : Tree :=
  .writing [] .exclusive ordinaryLocal (.reading [] ordinaryLocal .idle .idle)
private def writerWithWriter : Tree := .writing [] .exclusive ordinaryLocal outerWriter

example : claims .exclusive [] writerWithReader = [(.shared, []), (.shared, [])] := rfl

example : Trace (fun _ => []) .exclusive [] localMode .idle
    [.issue .ordinary, .issue .ordinary, .finish .ordinary, .issue .ordinary]
    writerWithWriter := by
  have issueWriter : Step (fun _ => []) .exclusive [] localMode .idle (.issue .ordinary) outerWriter :=
    .writeIdle .reborrow (by trivial)
  have issueReader : Step (fun _ => []) .exclusive [] localMode outerWriter (.issue .ordinary) writerWithReader :=
    .inWriter (.readIdle .reborrow (by trivial))
  have endReader : Step (fun _ => []) .exclusive [] localMode writerWithReader (.finish .ordinary) outerWriter :=
    .inWriter .endRead
  have issueAgain : Step (fun _ => []) .exclusive [] localMode outerWriter (.issue .ordinary) writerWithWriter :=
    .inWriter (.writeIdle .reborrow (by trivial))
  exact .next (.next (.next (.next .refl issueWriter) issueReader) endReader) issueAgain

example : claims .exclusive [] writerWithWriter = [(.exclusive, [])] := rfl

end ComProof.Borrow
