import Std

/-!
# A scoped Rust borrow calculus

One root represents a unique owner or an existing lawful reference. A place identifies an authority root and a path within it. An owned child reached through its parent can occupy a
descendant path even when its storage is a separate allocation. The model
conservatively reserves the source place for lending. It does not infer Rust
lifetimes or implement rustc's treatment of disjoint places and two-phase borrows.

The tree records live loans. Its root identifies the admitted lending handle.
A provider grant can identify the allocation separately from that handle. All independently callable routes
to a boxed value must belong to the same tree for the exclusion theorem to apply.

## Rust correspondence

`ComBox::as_com_ref` and `ComBox::as_com_mut` in `crates/core/src/boxed.rs`
lend from `&self` and `&mut self` respectively. `ComMut::as_com_ref` and
`ComMut::as_com_mut` in `crates/core/src/ptr.rs` lend again from a live loan.
The `ComRef<'a, T>` and `ComMut<'a, T>` types carry a lifetime and a signed
interface. Rust reads the marker's Send and Sync traits. Native providers owe
the same guarantees for their signed interfaces. A reborrow keeps the same
signature. Selecting another facet uses its signature, checked against the
source. An ABI result identifies its checked invocation, exact slot and actual lender.
Receiver-bound results reserve the receiver. An independently admitted visitor
uses the actual lender as its tree root.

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

/-- A path through one authority tree. Its root identifies the lending handle;
separate handles can name the same allocation. -/
structure Place where
  /-- Identity of the actual owner or admitted guard rooting this tree. -/
  rootId : Nat
  /-- Field path within this authority root. -/
  fields : List Nat
  deriving DecidableEq, Repr

/-- A place at the root of a particular lending handle. -/
def Place.root (rootId : Nat) : Place := ⟨rootId, []⟩

/-- Append a field path while retaining the original authority root. -/
def Place.descend (place : Place) (fields : List Nat) : Place :=
  { place with fields := place.fields ++ fields }

/-- A loan can stay on the same target or project a descendant of its lender. -/
def Within (outer inner : Place) : Prop :=
  ∃ fields : List Nat, inner = outer.descend fields

/-- Every lender may reborrow its own place. -/
theorem within_self (place : Place) : Within place place :=
  ⟨[], by cases place; simp [Place.descend]⟩

/-- Repeated projections cannot escape their original place. -/
theorem within_trans {outer mid inner : Place}
    (h₁ : Within outer mid) (h₂ : Within mid inner) : Within outer inner := by
  obtain ⟨a, rfl⟩ := h₁
  obtain ⟨b, rfl⟩ := h₂
  exact ⟨a ++ b, by simp [Place.descend, List.append_assoc]⟩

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

/-- Distinguish ordinary regions, native visits, and workers that must join. -/
inductive Scope where
  | ordinary
  | visitor
  | worker
  deriving DecidableEq, Repr

/-- Declared native delivery forms. Only a reborrow can issue a worker edge. -/
inductive ResultDelivery where
  | ordinary
  | visitor
  deriving DecidableEq, Repr

/-- Delivery fixes the scope of a returned loan. -/
def ResultDelivery.scope : ResultDelivery → Scope
  | .ordinary => .ordinary
  | .visitor => .visitor

/-- The exact declaring interface and its method slot. A first-base dispatch
uses the declaring base's key. Interface symbols include the signed revision. -/
structure SlotId where
  /-- Exact signed interface identity, interpreted by the binding. -/
  declaringInterface : Nat
  /-- Method ordinal on the declaring interface. -/
  ordinal : Nat
  deriving DecidableEq, Repr

/-- The admission contract of a single declared result slot. -/
structure ResultSlot where
  /-- Borrow reserved by the receiver portion of the call. -/
  receiverAccess : Access
  /-- Access delivered by the slot's result. -/
  resultAccess : Access
  /-- Exact signed permissions of the returned facet. -/
  resultMode : Threading
  /-- How long the delivered result can be used. -/
  delivery : ResultDelivery
  deriving DecidableEq, Repr

/-- One checked result and the provider's actual, already selected lender.
Receiver identity, lender identity and object identity are separate facts. -/
structure ResultGrant where
  /-- This call's key, even when a later call reuses the slot and both handles. -/
  invocation : Nat
  /-- Slot actually invoked by the checked binding. -/
  slot : SlotId
  /-- Receiver's place in its own authority tree. -/
  receiver : Place
  /-- Actual receiver borrow, independent from the result's access. -/
  receiverAccess : Access
  /-- Mode of the calling receiver's facet. -/
  receiverMode : Threading
  /-- Receiver allocation identity supplied by the invocation. -/
  receiverObject : Nat
  /-- Place of the provider's selected field or independently admitted lender. -/
  lender : Place
  /-- Allocation identity of the selected lender's target. -/
  lenderObject : Nat
  /-- Available access at an independently admitted lender's tree root. -/
  lenderAccess : Access
  /-- Access the lender actually grants to the result. -/
  access : Access
  /-- Signed mode of the selected result facet. -/
  mode : Threading
  deriving DecidableEq, Repr

/-- The declaration the grant must satisfy exactly. -/
def ResultGrant.declaration (grant : ResultGrant) (delivery : ResultDelivery) : ResultSlot :=
  ⟨grant.receiverAccess, grant.access, grant.mode, delivery⟩

/-- Binding declarations and provider admission evidence. The latter attests
that this checked call has a real lender through the required lifetime.
Ordinary and scoped delivery use the same present pair checked in `Wire.lean`.
Scoped authority starts at the first exact present callback pair. -/
structure CheckedResults where
  /-- Exact declaration lookup by the invoked slot. -/
  slots : SlotId → Option ResultSlot
  /-- Checked invocation and lawful live-lender premise for a concrete result. -/
  granted : ResultGrant → ResultDelivery → Prop

/-- Context for references that use only direct reborrows or selection. -/
def CheckedResults.empty : CheckedResults := ⟨fun _ => none, fun _ _ => False⟩

/-- Both the declared contract and the actual admitted grant justify a result. -/
def CheckedResults.Admits (context : CheckedResults) (grant : ResultGrant)
    (delivery : ResultDelivery) : Prop :=
  context.slots grant.slot = some (grant.declaration delivery) ∧ context.granted grant delivery

/-- Source recorded on the issue event and on the installed edge. -/
inductive LoanSource where
  | reborrow
  | facetSelection
  | result (grant : ResultGrant)
  deriving DecidableEq, Repr

/-- A live loan carries its source, signed mode and end condition. -/
structure Loan where
  /-- The event that ends this loan. -/
  scope : Scope
  /-- Thread permissions of the loan's signed interface. -/
  mode : Threading
  /-- Evidence key retained across nested use. -/
  source : LoanSource
  deriving DecidableEq, Repr

/-- An edge links the actual reserved source to its target and lifetime.
Receiver-bound results depend on the receiver tree, including an exclusive
receiver with a shared result. A separate scoped lender uses its own tree. -/
inductive LoanOrigin (context : CheckedResults) : Place → Threading → Access → Place → Access → Loan → Prop where
  | reborrow : LoanOrigin context place mode access place access ⟨scope, mode, .reborrow⟩
  | select : mode.WeakensTo loanMode →
      LoanOrigin context place mode access place access ⟨.ordinary, loanMode, .facetSelection⟩
  | receiverResult {grant : ResultGrant} (admitted : context.Admits grant delivery)
      (nested : Within grant.receiver grant.lender)
      (samePlace : grant.lender = grant.receiver → grant.receiverMode.WeakensTo grant.mode) :
      LoanOrigin context grant.receiver grant.receiverMode grant.receiverAccess grant.lender grant.access
        ⟨delivery.scope, grant.mode, .result grant⟩
  | lenderVisitor {grant : ResultGrant} (admitted : context.Admits grant .visitor)
      (independent : grant.receiver.rootId ≠ grant.lender.rootId) :
      LoanOrigin context grant.lender grant.mode grant.access grant.lender grant.access
        ⟨.visitor, grant.mode, .result grant⟩

/-- Every edge stays within its actual authority tree. -/
theorem LoanOrigin.within (origin : LoanOrigin context place mode taken target access loan) : Within place target := by
  cases origin with
  | reborrow | select | lenderVisitor => exact within_self _
  | receiverResult _ nested _ => exact nested

/-- Same-place loans cannot strengthen the actual tree lender's mode. -/
theorem LoanOrigin.same_place (origin : LoanOrigin context place mode taken target access loan)
    (same : target = place) : mode.WeakensTo loan.mode := by
  cases origin with
  | reborrow | lenderVisitor => exact Threading.weakens_refl _
  | select bounded => exact bounded
  | receiverResult _ _ bounded => exact bounded same

/-- An installed result edge recovers its exact declaration and that call's
admitted grant. A different call with the same slot and lender is a different key. -/
theorem LoanOrigin.result_admitted
    (origin : LoanOrigin context place mode taken target access ⟨scope, loanMode, .result grant⟩) :
    target = grant.lender ∧ access = grant.access ∧ loanMode = grant.mode ∧
      ∃ delivery, scope = delivery.scope ∧ context.Admits grant delivery := by
  cases origin with
  | receiverResult admitted _ _ => exact ⟨rfl, rfl, rfl, _, rfl, admitted⟩
  | lenderVisitor admitted _ => exact ⟨rfl, rfl, rfl, .visitor, rfl, admitted⟩

/-- Worker admission uses the same mode that nested reborrows will inherit. -/
def Loan.permits (loan : Loan) (access : Access) : Prop :=
  match loan.scope with
  | .ordinary | .visitor => True
  | .worker => canSend loan.mode access = true

/-- An independent visitor issues from the admitted root access. A shared
result can borrow either a shared guard or a local exclusive owner, and
only the latter may resume exclusive use after the result ends. -/
def Loan.fitsRoot (loan : Loan) (ambient : Access) : Prop :=
  match loan.source with
  | .result grant => grant.receiver.rootId ≠ grant.lender.rootId → grant.lenderAccess = ambient
  | .reborrow | .facetSelection => True

/-- Check the issued loan's worker permission and available lender access. -/
def Loan.permitsIssue (loan : Loan) (ambient returned : Access) : Prop :=
  loan.permits returned ∧ loan.fitsRoot ambient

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
inductive Valid (context : CheckedResults) : Access → Place → Threading → Tree → Prop where
  | idle : Valid context access place mode .idle
  | reading : LoanOrigin context place mode .shared target .shared loan → loan.permits .shared →
      Valid context .shared target loan.mode child → Valid context .shared place mode older →
      Valid context access place mode (.reading target loan child older)
  | writing : LoanOrigin context place mode .exclusive target returned loan → loan.permits returned →
      Valid context returned target loan.mode child →
      Valid context .exclusive place mode (.writing target returned loan child)

/-- Issue a lawful loan or end its ordinary, visitor, or worker scope.
For COM results, acquisition supplies the actual declaration, lender, access
and delivery form. The tree tracks loan dependencies. Callback stack order
and lexical worker scope are premises supplied by the implementation. -/
inductive Event where
  | issue (scope : Scope) (source : LoanSource)
  | finish (scope : Scope)
  deriving DecidableEq, Repr

/-- An independently admitted visitor opens at its own root. Nested edges
can reborrow that visitor, or use a result bound to the nested receiver. -/
def Event.canNest : Event → Prop
  | .issue _ (.result grant) => grant.receiver.rootId = grant.lender.rootId
  | _ => True

/-- Check loan provenance and worker permission when installing an edge.
A nested transition gets its lender's mode from that edge. Ending a scope
requires all descendants to have ended. -/
inductive Step (context : CheckedResults) : Access → Place → Threading → Tree → Event → Tree → Prop where
  | readIdle : LoanOrigin context place mode .shared target .shared ⟨scope, loanMode, source⟩ →
      (Loan.mk scope loanMode source).permitsIssue access .shared →
      Step context access place mode .idle (.issue scope source) (.reading target ⟨scope, loanMode, source⟩ .idle .idle)
  | readMore : LoanOrigin context place mode .shared target .shared ⟨scope, loanMode, source⟩ →
      (Loan.mk scope loanMode source).permitsIssue access .shared →
      Step context access place mode (.reading old olderLoan child older) (.issue scope source)
        (.reading target ⟨scope, loanMode, source⟩ .idle (.reading old olderLoan child older))
  | writeIdle : LoanOrigin context place mode .exclusive target returned ⟨scope, loanMode, source⟩ →
      (Loan.mk scope loanMode source).permitsIssue .exclusive returned →
      Step context .exclusive place mode .idle (.issue scope source) (.writing target returned ⟨scope, loanMode, source⟩ .idle)
  | endRead : Step context access place mode (.reading target loan .idle older) (.finish loan.scope) older
  | endWrite : Step context .exclusive place mode (.writing target returned loan .idle)
      (.finish loan.scope) .idle
  | inReader : Step context .shared target loan.mode before event after → event.canNest →
      Step context access place mode (.reading target loan before older) event
        (.reading target loan after older)
  | inOlder : Step context .shared place mode before event after → event.canNest →
      Step context access place mode (.reading target loan child before) event
        (.reading target loan child after)
  | inWriter : Step context returned target loan.mode before event after → event.canNest →
      Step context .exclusive place mode (.writing target returned loan before) event
        (.writing target returned loan after)

/-- Using a tree with shared authority cannot yield a whole-value exclusive claim. -/
theorem shared_no_writer (valid : Valid context .shared place mode tree)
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
theorem shared_valid_under (valid : Valid context .shared place mode tree) :
    Valid context access place mode tree := by
  cases valid with
  | idle => exact .idle
  | reading origin permits child older => exact .reading origin permits child older

/-- The frontier of a writer is a singleton. This proves exclusion for independently
usable reads and writes without assuming pairwise exclusion as a transition guard.
`ComBox::as_com_mut`, `ComMut::as_com_mut` and generated mutable receivers need this
authority. The theorem is scoped to one valid tree. A raw address copied outside
the tree does not establish a second lawful receiver. -/
theorem writer_is_only_claim
    (valid : Valid context access place mode tree) {target : Place}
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
theorem claim_within (valid : Valid context access place mode tree)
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
theorem Step.preserves (step : Step context access place mode before event after)
    (valid : Valid context access place mode before) : Valid context access place mode after := by
  induction step with
  | readIdle origin permits => exact .reading origin permits.1 .idle .idle
  | readMore origin permits =>
      cases valid with
      | reading current allowed child older =>
          exact .reading origin permits.1 .idle (.reading current allowed child older)
  | writeIdle origin permits => exact .writing origin permits.1 .idle
  | endRead =>
      cases valid with
      | reading _ _ _ older => exact shared_valid_under older
  | endWrite => exact .idle
  | inReader _ _ ih =>
      cases valid with
      | reading origin permits child older => exact .reading origin permits (ih child) older
  | inOlder _ _ ih =>
      cases valid with
      | reading origin permits child older => exact .reading origin permits child (ih older)
  | inWriter _ _ ih =>
      cases valid with
      | writing origin permits child => exact .writing origin permits (ih child)

/-- An independent grant always checks against the actual root access. In
particular an older shared edge cannot lend beneath a different root's access. -/
theorem Step.independent_issue_root_access
    (step : Step context access place mode before (.issue scope (.result grant)) after)
    (independent : grant.receiver.rootId ≠ grant.lender.rootId) : grant.lenderAccess = access := by
  cases step with
  | readIdle _ allowed | readMore _ allowed | writeIdle _ allowed => exact allowed.2 independent
  | inReader _ nested | inOlder _ nested | inWriter _ nested => exact False.elim (independent nested)

/-- Finite traces retain the order of loan issuance, nested activity and release. -/
inductive Trace (context : CheckedResults) (access : Access) (place : Place) (mode : Threading) :
    Tree → List Event → Tree → Prop where
  | refl : Trace context access place mode tree [] tree
  | next : Trace context access place mode first events before →
      Step context access place mode before event after →
      Trace context access place mode first (events ++ [event]) after

/-- Reachable trees retain authority, lender provenance, and worker permission. -/
theorem Trace.preserves (trace : Trace context access place mode first events last)
    (valid : Valid context access place mode first) : Valid context access place mode last := by
  induction trace with
  | refl => exact valid
  | next _ step ih => exact step.preserves ih

/-- A trace rooted in shared access has no whole-value writer in that tree.
`ComArc::as_com_ref` uses this shared path. A shared method can still use
interior mutability. A field guard can grant a separate exclusive root, as
`GuardedCell::child_mut` does in `BorrowExamples.lean`. -/
theorem Trace.shared_never_writes
    (trace : Trace context .shared place mode .idle events last) (target : Place) :
    (.exclusive, target) ∉ claims .shared place last :=
  shared_no_writer (trace.preserves .idle) target

/-- Releasing an exclusive edge requires its matching finish event and an idle
child. In particular a nested worker must join before a visitor can finish.
The `scoped_mutable_result_holds_field_guard_through_joined_worker` Rust test
shows the `RefCell` guard, synchronous callback, and `std::thread::scope` that
provide those boundaries in one COM provider. Worker completion is a premise. -/
theorem ending_exclusive
    (step : Step context .exclusive place mode (.writing target returned loan child) event .idle) :
    child = .idle ∧ event = .finish loan.scope := by
  cases step
  exact ⟨rfl, rfl⟩

/-- A finish event cannot remove this shared edge while it has a live child.
It can still finish a loan inside the child tree or an independent sibling. -/
theorem finishing_with_live_read_child
    (step : Step context access place mode (.reading target loan child older) (.finish scope) after)
    (live : child ≠ .idle) : ∃ child' older', after = .reading target loan child' older' := by
  cases step with
  | endRead => exact False.elim (live rfl)
  | inReader _ | inOlder _ => exact ⟨_, _, rfl⟩

/-- A same-place shared worker requires Sync from its lender. The valid head
can have descendants and older siblings from any number of prior steps. -/
theorem read_worker_requires_sync
    (valid : Valid context access place mode
      (.reading place ⟨.worker, loanMode, source⟩ child older)) : mode.sync = true := by
  cases valid with
  | reading origin permits _ _ => exact (origin.same_place rfl).canSend (access := .shared) permits

/-- A worker loan derived at the same place needs its lender's Send or Sync,
according to the permission actually returned. A mutable source can lend a
read-only result. -/
theorem writing_worker_checks_returned_permission
    (valid : Valid context .exclusive place mode
      (.writing place returned ⟨.worker, loanMode, source⟩ child)) :
    canSend mode returned = true := by
  cases valid with
  | writing origin permits _ => exact (origin.same_place rfl).canSend permits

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

The Lean example follows those four events. Every loan targets the same root with an empty field path. After step 2 the usable claims are both shared, one
from `reader` and the other from the read-only use left with `writer`.
After step 4 only the inner writer has usable authority. The Rust handle
constructors supply the provenance assumed by the modeled root.
-/

private def localMode : Threading := ⟨false, false⟩
private def ordinaryLocal : Loan := ⟨.ordinary, localMode, .reborrow⟩

private def outerWriter : Tree := .writing (Place.root 0) .exclusive ordinaryLocal .idle
private def writerWithReader : Tree :=
  .writing (Place.root 0) .exclusive ordinaryLocal (.reading (Place.root 0) ordinaryLocal .idle .idle)
private def writerWithWriter : Tree := .writing (Place.root 0) .exclusive ordinaryLocal outerWriter

example : claims .exclusive (Place.root 0) writerWithReader = [(.shared, Place.root 0), (.shared, Place.root 0)] := rfl

example : Trace CheckedResults.empty .exclusive (Place.root 0) localMode .idle
    [.issue .ordinary .reborrow, .issue .ordinary .reborrow, .finish .ordinary, .issue .ordinary .reborrow]
    writerWithWriter := by
  have issueWriter : Step CheckedResults.empty .exclusive (Place.root 0) localMode .idle (.issue .ordinary .reborrow) outerWriter :=
    .writeIdle .reborrow ⟨trivial, trivial⟩
  have issueReader : Step CheckedResults.empty .exclusive (Place.root 0) localMode outerWriter (.issue .ordinary .reborrow) writerWithReader :=
    .inWriter (.readIdle .reborrow ⟨trivial, trivial⟩) trivial
  have endReader : Step CheckedResults.empty .exclusive (Place.root 0) localMode writerWithReader (.finish .ordinary) outerWriter :=
    .inWriter .endRead trivial
  have issueAgain : Step CheckedResults.empty .exclusive (Place.root 0) localMode outerWriter (.issue .ordinary .reborrow) writerWithWriter :=
    .inWriter (.writeIdle .reborrow ⟨trivial, trivial⟩) trivial
  exact .next (.next (.next (.next .refl issueWriter) issueReader) endReader) issueAgain

example : claims .exclusive (Place.root 0) writerWithWriter = [(.exclusive, Place.root 0)] := rfl

end ComProof.Borrow
