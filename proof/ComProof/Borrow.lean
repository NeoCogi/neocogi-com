import ComProof.Wire

/-!
# A scoped Rust borrow calculus

One root represents a unique owner or an existing lawful reference. A place identifies an authority root and a path within it. An owned child reached through its parent can occupy a
descendant path even when its storage is a separate allocation. The model
conservatively reserves the borrowed source place. It does not infer Rust
lifetimes or implement rustc's treatment of disjoint places and two-phase borrows.

The tree records live borrows. Its root identifies the handle providing the value.
An implementation grant can identify the allocation separately from that handle. All independently callable routes
to a boxed value must belong to the same tree for the exclusion theorem to apply.

The multi-root operations for a generated invocation are in [BorrowCall](BorrowCall.lean).
The invocation receipt in this single-tree model preserves first-entry authority
and records when the matching callback borrow ends.

## Rust correspondence

`ComBox::as_com_ref` and `ComBox::as_com_mut` in `crates/core/src/boxed.rs`
provide from `&self` and `&mut self` respectively. `ComMut::as_com_ref` and
`ComMut::as_com_mut` in `crates/core/src/arc.rs` reborrow a live reference.
The `ComRef<'a, T>` and `ComMut<'a, T>` types carry a lifetime and a signed
interface. Rust reads the marker's Send and Sync traits. Native implementations owe
the same guarantees for their signed interfaces. A reborrow keeps the same
signature. Selecting another facet uses its signature, checked against the
source. An ABI result identifies its checked invocation, exact slot and actual borrow source.
Receiver-bound results reserve the receiver. An independent callback borrows
from the selected borrow source in the actual guard tree.

`Valid`, `Step.preserves`, and `Trace.preserves` check that every modeled step
maintains the permission tree. `Within`, `within_self`, `within_trans`, and
`claim_within` connect a projected borrow to its source root. An interface
projection such as `ComBox::query_ref` changes the table used for dispatch while
leaving the allocation and borrow source intact. A child field can have a separate
allocation, so these proofs concern authority paths. They assume the Rust or
native adapter selected a real child and supplied readable live storage.
-/

namespace ComProof.Borrow

/-- A path through one authority tree. Its root identifies the source handle;
separate handles can name the same allocation. -/
structure Place where
  /-- Identity of the owner or guard rooting this tree. -/
  rootId : Nat
  /-- Field path within this authority root. -/
  fields : List Nat
  deriving DecidableEq, Repr

/-- A place at the root of a particular source handle. -/
def Place.root (rootId : Nat) : Place := ⟨rootId, []⟩

/-- Append a field path while retaining the original authority root. -/
def Place.descend (place : Place) (fields : List Nat) : Place :=
  { place with fields := place.fields ++ fields }

/-- A borrow can stay on the same target or project a descendant of its borrow source. -/
def Within (outer inner : Place) : Prop :=
  ∃ fields : List Nat, inner = outer.descend fields

/-- Every borrow source may reborrow its own place. -/
theorem within_self (place : Place) : Within place place :=
  ⟨[], by cases place; simp [Place.descend]⟩

/-- Repeated projections cannot escape their original place. -/
theorem within_trans {outer mid inner : Place}
    (h₁ : Within outer mid) (h₂ : Within mid inner) : Within outer inner := by
  obtain ⟨a, rfl⟩ := h₁
  obtain ⟨b, rfl⟩ := h₂
  exact ⟨a ++ b, by simp [Place.descend, List.append_assoc]⟩

/-- Moving a read borrow relies on Sync. Moving an exclusive borrow relies on Send. -/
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

/-- Distinguish ordinary regions, callback execution, and workers that must join. -/
inductive Scope where
  | ordinary
  | callback
  | worker
  deriving DecidableEq, Repr

/-- Declared native delivery forms. Only a reborrow can issue a worker edge. -/
inductive ResultDelivery where
  | ordinary
  | callback
  deriving DecidableEq, Repr

/-- Delivery fixes the scope of a returned borrow. -/
def ResultDelivery.scope : ResultDelivery → Scope
  | .ordinary => .ordinary
  | .callback => .callback

/-- The exact declaring interface and its method slot. A first-base dispatch
uses the declaring base's key. Interface symbols include the signed revision. -/
structure SlotId where
  /-- Exact signed interface identity, interpreted by the binding. -/
  declaringInterface : Nat
  /-- Method ordinal on the declaring interface. -/
  ordinal : Nat
  deriving DecidableEq, Repr

/-- Direction used for selecting the active wire payload. -/
def ResultDelivery.direction : ResultDelivery → Wire.Direction
  | .ordinary => .ordinary
  | .callback => .callback

/-- The declaring method fixes its receiver independently of its result cases. -/
structure ResultSlot where
  /-- Access reserved for the entire invocation. -/
  receiverAccess : Access
  /-- The result lives through ordinary use or one synchronous callback. -/
  delivery : ResultDelivery
  /-- Only the bound outer status result admits a recoverable error. -/
  returns : Wire.ReturnMode
  /-- Successful cases, including the exact signed permissions of each borrow. -/
  cases : Wire.Cases
  deriving DecidableEq, Repr

/-- Optional None is a declared zero-tag case. An untagged required result
and a copied enum alternative cannot supply this event. -/
def ResultSlot.permitsAbsence (slot : ResultSlot) : Bool :=
  slot.cases.select slot.delivery.direction (some 0) == some .absent

/-- A direct scoped borrow needs the surrounding status-result tag.
Ordinary borrows and tagged callback values can also be plain. -/
def ResultSlot.permitsShape (slot : ResultSlot) : Bool :=
  match slot.delivery, slot.cases with
  | .callback, .direct _ => slot.returns == .fallible
  | _, _ => true

/-- One checked result and the implementation's actual, already selected borrow source.
Receiver identity, borrow source identity and object identity are separate facts. -/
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
  /-- Place of the implementation's selected field or independent borrow source. -/
  borrowSource : Place
  /-- Allocation identity of the selected borrow source's target. -/
  borrowSourceObject : Nat
  /-- Available access at an independent borrow source's tree root. -/
  borrowSourceAccess : Access
  /-- Access the borrow source actually grants to the result. -/
  access : Access
  /-- Signed mode of the selected result facet. -/
  mode : Threading
  /-- IID and signature of the selected result facet. -/
  identity : Wire.Identity
  /-- Both words received for this grant. -/
  pair : Wire.PresentPair
  /-- Signed mode at the independent guard, before any facet selection. -/
  borrowSourceMode : Threading
  /-- Actual root place for an independent guarded result. -/
  guard : Place
  /-- The selected success ordinal. A direct borrow has no inner tag. -/
  tag : Option Int
  deriving DecidableEq, Repr

/-- The signed case required for this particular grant. -/
def ResultGrant.borrowCase (grant : ResultGrant) : Wire.ResultCase :=
  .borrowed grant.access grant.mode grant.identity

/-- Fixture shorthand for a direct borrow or ComOption with the given
present grant. General enum fixtures supply their full table separately. -/
def ResultGrant.borrowSlot (grant : ResultGrant) (delivery : ResultDelivery)
    (returns : Wire.ReturnMode := .plain) : ResultSlot :=
  ⟨grant.receiverAccess, delivery, returns,
    if grant.tag.isSome then .tagged [.absent, grant.borrowCase] else .direct grant.borrowCase⟩

/-- Slot declarations and implementation evidence that a typed call has a live borrow source
for the required lifetime.
Ordinary and scoped delivery carry the same exact present pair.
Scoped authority starts at the first present callback. -/
structure CheckedResults where
  /-- Exact declaration lookup by the invoked slot. -/
  slots : SlotId → Option ResultSlot
  /-- Checked invocation and lawful live-borrow source premise for a concrete result. -/
  granted : ResultGrant → ResultDelivery → Prop
  /-- Identity supplied by each table, used to state the exact-view premise. -/
  identityAt : Nat → Option Wire.Identity
  /-- Actual declaring slot of each distinct native invocation. -/
  invokedSlot : Nat → Option SlotId

/-- Context for references that use only direct reborrows or selection. -/
def CheckedResults.empty : CheckedResults :=
  ⟨fun _ => none, fun _ _ => False, fun _ => none, fun _ => none⟩

/-- Resolve the invoked result case using the same ordinal and direction as
wire completion. A receiver or delivery mismatch cannot select any case. -/
def CheckedResults.select (context : CheckedResults) (grant : ResultGrant)
    (delivery : ResultDelivery) : Option Wire.ResultCase := do
  let slot ← context.slots grant.slot
  guard (slot.receiverAccess == grant.receiverAccess && slot.delivery == delivery && slot.permitsShape)
  slot.cases.select delivery.direction grant.tag

/-- The grant must match the declared slot, the implementation's live borrow source, and the returned pair. -/
def CheckedResults.MatchesGrant (context : CheckedResults) (grant : ResultGrant)
    (delivery : ResultDelivery) : Prop :=
  context.select grant delivery = some grant.borrowCase ∧
    context.granted grant delivery ∧
    grant.pair.objectWord = grant.borrowSourceObject ∧
    context.identityAt grant.pair.tableWord = some grant.identity ∧
    context.invokedSlot grant.invocation = some grant.slot

/-- The declared case that admits a grant decodes the same access and exact
pair as the installed borrow. No other case may supply the implementation's grant. -/
theorem CheckedResults.MatchesGrant.wire {context : CheckedResults}
    (matched : context.MatchesGrant grant delivery)
    (declared : context.slots grant.slot = some slot) :
    slot.cases.complete delivery.direction grant.tag context.identityAt (fun () => grant.pair.toRaw) =
      .accepted (some (.borrowed grant.access grant.pair)) := by
  have selected := matched.1
  simp only [CheckedResults.select, declared, Option.bind_eq_bind, Option.some_bind] at selected
  cases guardOk : slot.receiverAccess == grant.receiverAccess && slot.delivery == delivery && slot.permitsShape with
  | false => simp [guardOk, guard] at selected; contradiction
  | true =>
    have active : slot.cases.select delivery.direction grant.tag = some grant.borrowCase := by
      simpa [guardOk, guard] using selected
    exact Wire.selected_case_grants_borrow active matched.2.2.2.1

/-- Source recorded on the issue event and on the installed edge. -/
inductive BorrowSource where
  | reborrow
  | facetSelection
  /-- Ordinary projection of an independently guarded child. -/
  | guardProjection (grant : ResultGrant)
  | result (grant : ResultGrant)
  deriving DecidableEq, Repr

/-- A live borrow carries its source, signed mode and end condition. -/
structure Borrow where
  /-- The event that ends this borrow. -/
  scope : Scope
  /-- Thread permissions of the borrow's signed interface. -/
  mode : Threading
  /-- Evidence key retained across nested use. -/
  source : BorrowSource
  deriving DecidableEq, Repr

/-- An edge links the actual reserved source to its target and lifetime.
Receiver-bound results depend on the receiver tree, including an exclusive
receiver with a shared result. A separate scoped borrow source uses its own tree. -/
inductive BorrowOrigin (context : CheckedResults) : Place → Threading → Access → Place → Access → Borrow → Prop where
  | reborrow : BorrowOrigin context place mode access place access ⟨scope, mode, .reborrow⟩
  | select : mode.WeakensTo borrowMode →
      BorrowOrigin context place mode access place access ⟨.ordinary, borrowMode, .facetSelection⟩
  | receiverResult {grant : ResultGrant} (matched : context.MatchesGrant grant delivery)
      (nested : Within grant.receiver grant.borrowSource)
      (samePlace : grant.borrowSource = grant.receiver → grant.receiverMode.WeakensTo grant.mode) :
      BorrowOrigin context grant.receiver grant.receiverMode grant.receiverAccess grant.borrowSource grant.access
        ⟨delivery.scope, grant.mode, .result grant⟩
  | guardProjection {grant : ResultGrant} (matched : context.MatchesGrant grant .callback)
      (independent : grant.receiver.rootId ≠ grant.borrowSource.rootId)
      (nested : Within grant.guard grant.borrowSource) (descendant : grant.borrowSource ≠ grant.guard) :
      BorrowOrigin context grant.guard grant.borrowSourceMode grant.borrowSourceAccess grant.borrowSource grant.access
        ⟨.ordinary, grant.mode, .guardProjection grant⟩
  | scopedBorrow {grant : ResultGrant} (matched : context.MatchesGrant grant .callback)
      (independent : grant.receiver.rootId ≠ grant.borrowSource.rootId) :
      BorrowOrigin context grant.borrowSource grant.mode grant.access grant.borrowSource grant.access
        ⟨.callback, grant.mode, .result grant⟩

/-- Every edge stays within its actual authority tree. -/
theorem BorrowOrigin.within (origin : BorrowOrigin context place mode taken target access borrow) : Within place target := by
  cases origin with
  | reborrow | select | scopedBorrow => exact within_self _
  | receiverResult _ nested _ | guardProjection _ _ nested _ => exact nested

/-- Same-place borrows cannot strengthen the actual tree borrow source's mode. -/
theorem BorrowOrigin.same_place (origin : BorrowOrigin context place mode taken target access borrow)
    (same : target = place) : mode.WeakensTo borrow.mode := by
  cases origin with
  | reborrow | scopedBorrow => exact Threading.weakens_refl _
  | select bounded => exact bounded
  | guardProjection _ _ _ descendant => exact False.elim (descendant same)
  | receiverResult _ _ bounded => exact bounded same

/-- An installed result edge recovers its exact declaration and that call's
grant. A different call with the same slot and borrow source is a different key. -/
theorem BorrowOrigin.result_matches_grant
    (origin : BorrowOrigin context place mode taken target access ⟨scope, borrowMode, .result grant⟩) :
    target = grant.borrowSource ∧ access = grant.access ∧ borrowMode = grant.mode ∧
      ∃ delivery, scope = delivery.scope ∧ context.MatchesGrant grant delivery := by
  cases origin with
  | receiverResult matched _ _ => exact ⟨rfl, rfl, rfl, _, rfl, matched⟩
  | scopedBorrow matched _ => exact ⟨rfl, rfl, rfl, .callback, rfl, matched⟩

/-- Independent delivery starts at the selected borrow source, not at a sibling
place or at the unrelated call receiver. -/
theorem BorrowOrigin.independent_source
    (origin : BorrowOrigin context place mode taken target access ⟨scope, borrowMode, .result grant⟩)
    (independent : grant.receiver.rootId ≠ grant.borrowSource.rootId) : place = grant.borrowSource := by
  cases origin with
  | receiverResult _ nested _ =>
      obtain ⟨fields, atChild⟩ := nested
      exact False.elim (independent (congrArg Place.rootId atChild).symm)
  | scopedBorrow => rfl

/-- Sending a borrow to a worker uses the same mode that nested reborrows inherit. -/
def Borrow.permits (borrow : Borrow) (access : Access) : Prop :=
  match borrow.scope with
  | .ordinary | .callback => True
  | .worker => canSend borrow.mode access = true

/-- Outstanding descendants of one borrow source.

`reading` keeps one child and a sibling list represented by another tree at the
same place. The sibling tree has only shared authority, including the residual
read authority of the borrow source. `writing` suspends the borrow source completely. Its child
may have a read-only result because the *source* borrow and output permission
are independent. The scope distinguishes ordinary end, callback end and join. -/
inductive Tree where
  | idle
  | reading (place : Place) (borrow : Borrow) (child older : Tree)
  | writing (place : Place) (returned : Access) (borrow : Borrow) (child : Tree)
  deriving DecidableEq, Repr

/-- Independently usable whole-value authority at one point in a trace. A shared
claim can still perform whatever interior mutation its normal Rust API permits. -/
abbrev Claim := Access × Place

/-- The active frontier of the borrow tree. An exclusive source has no active claim
of its own while delegated, even when its child only has shared permission. -/
def claims (access : Access) (place : Place) : Tree → List Claim
  | .idle => [(access, place)]
  | .reading target _ child older =>
      claims .shared target child ++ claims .shared place older
  | .writing target returned _ child => claims returned target child

/-- Direct access left with the original borrow source. The returned child's access is
recorded separately, so a read result from an exclusive receiver still suspends
all direct use of that receiver. -/
def borrowSourceAccess (access : Access) : Tree → Option Access
  | .idle => some access
  | .reading .. => some .shared
  | .writing .. => none

/-- Even a read-only result keeps its exclusive receiver suspended. The test
`Container::child_read` in `tests/com/integration-tests/exclusive_com.rs`
has this shape. `proof/tests/fail/read_mutably_borrowed_source.rs` uses ordinary
Rust references to check that parent access conflicts with this source borrow. -/
theorem exclusive_source_suspends_source_access (place : Place) (returned : Access)
    (borrow : Borrow) (child : Tree) :
    borrowSourceAccess .exclusive (.writing place returned borrow child) = none := rfl

/-- A shared reborrow pauses the original holder's exclusive access and leaves
shared use available. See `ComBox::as_com_ref` and the two-reader trace in
`BorrowExamples.lean`. -/
theorem shared_source_allows_source_read (access : Access) (place : Place)
    (borrow : Borrow) (child older : Tree) :
    borrowSourceAccess access (.reading place borrow child older) = some .shared := rfl

/-- Well-formed authority and live borrows. Descendants inherit their
borrow source's recorded mode. An older shared sibling still borrows the source
with its original mode. Only exclusive source authority creates a writer. -/
inductive Valid (context : CheckedResults) : Access → Place → Threading → Tree → Prop where
  | idle : Valid context access place mode .idle
  | reading : BorrowOrigin context place mode .shared target .shared borrow → borrow.permits .shared →
      Valid context .shared target borrow.mode child → Valid context .shared place mode older →
      Valid context access place mode (.reading target borrow child older)
  | writing : BorrowOrigin context place mode .exclusive target returned borrow → borrow.permits returned →
      Valid context returned target borrow.mode child →
      Valid context .exclusive place mode (.writing target returned borrow child)

/-- Issue a lawful borrow or end its ordinary, callback, or worker scope.
For COM results, acquisition supplies the actual declaration, borrow source, access
and delivery form. The tree tracks borrow dependencies. Callback stack order
and lexical worker scope are premises supplied by the implementation. -/
inductive Event where
  | issue (scope : Scope) (source : BorrowSource)
  | finish (scope : Scope)
  /-- A declared optional callback delivers absence without a borrow. -/
  | absence (invocation : Nat) (slot : SlotId)
  /-- Return from precisely the installed scoped result. -/
  | finishResult (grant : ResultGrant)

/-- A result callback can finish only against its own invocation and grant. -/
def Borrow.finishEvent (borrow : Borrow) : Event :=
  match borrow.scope, borrow.source with
  | .callback, .result grant => .finishResult grant
  | scope, _ => .finish scope

/-- A live result or guard projection at the selected place keeps its original
object. Its scope does not limit which nested call can borrow it. The full
receiver and borrow source dependencies of generated calls are in BorrowCall. -/
def Event.canNest (parent : Borrow) : Event → Prop
  | .issue .callback (.result grant) =>
      match parent.source with
      | .guardProjection selected | .result selected =>
        selected.borrowSource = grant.borrowSource → selected.borrowSourceObject = grant.borrowSourceObject
      | .reborrow | .facetSelection => True
  | _ => True

/-- Each issued result must match its invocation's grant, independent of edge placement. -/
def Event.MatchesResultGrant (context : CheckedResults) : Event → Prop
  | .issue scope (.result grant) =>
      ∃ delivery, scope = delivery.scope ∧ context.MatchesGrant grant delivery
  | _ => True

private theorem BorrowOrigin.event_matches_result_grant
    (origin : BorrowOrigin context place mode taken target access ⟨scope, borrowMode, source⟩) :
    (Event.issue scope source).MatchesResultGrant context := by
  cases origin with
  | reborrow | select | guardProjection => exact trivial
  | receiverResult matched _ _ => exact ⟨_, rfl, matched⟩
  | scopedBorrow matched _ => exact ⟨.callback, rfl, matched⟩

private theorem Borrow.finish_matches_result_grant (borrow : Borrow) :
    borrow.finishEvent.MatchesResultGrant context := by
  cases borrow with
  | mk scope mode source => cases scope <;> cases source <;> exact trivial

/-- Check the placement and worker permission of one borrow change. The
shape judgement alone confers no callback entry authority. -/
inductive BorrowStep (context : CheckedResults) : Access → Place → Threading → Tree → Event → Tree → Prop where
  | readIdle : BorrowOrigin context place mode .shared target .shared ⟨scope, borrowMode, source⟩ →
      (Borrow.mk scope borrowMode source).permits .shared →
      BorrowStep context access place mode .idle (.issue scope source) (.reading target ⟨scope, borrowMode, source⟩ .idle .idle)
  | readMore : BorrowOrigin context place mode .shared target .shared ⟨scope, borrowMode, source⟩ →
      (Borrow.mk scope borrowMode source).permits .shared →
      BorrowStep context access place mode (.reading old olderBorrow child older) (.issue scope source)
        (.reading target ⟨scope, borrowMode, source⟩ .idle (.reading old olderBorrow child older))
  | writeIdle : BorrowOrigin context place mode .exclusive target returned ⟨scope, borrowMode, source⟩ →
      (Borrow.mk scope borrowMode source).permits returned →
      BorrowStep context .exclusive place mode .idle (.issue scope source) (.writing target returned ⟨scope, borrowMode, source⟩ .idle)
  | endRead : BorrowStep context access place mode (.reading target borrow .idle older) borrow.finishEvent older
  | endWrite : BorrowStep context .exclusive place mode (.writing target returned borrow .idle)
      borrow.finishEvent .idle
  | inReader : BorrowStep context .shared target borrow.mode before event after → event.canNest borrow →
      BorrowStep context access place mode (.reading target borrow before older) event
        (.reading target borrow after older)
  | inOlder : BorrowStep context .shared place mode before event after →
      BorrowStep context access place mode (.reading target borrow child before) event
        (.reading target borrow child after)
  | inWriter : BorrowStep context returned target borrow.mode before event after → event.canNest borrow →
      BorrowStep context .exclusive place mode (.writing target returned borrow before) event
        (.writing target returned borrow after)

/-- Nesting and sibling navigation preserve the link between an issued result and its grant. -/
theorem BorrowStep.matches_result_grant (step : BorrowStep context access place mode before event after) :
    event.MatchesResultGrant context := by
  induction step with
  | readIdle origin _ | readMore origin _ | writeIdle origin _ => exact origin.event_matches_result_grant
  | endRead | endWrite => exact Borrow.finish_matches_result_grant _
  | inReader _ _ ih | inOlder _ ih | inWriter _ _ ih => exact ih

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

/-- A shared-only tree can be used under a mutable reference with outstanding
shared reborrows. The original mutable reference becomes usable when those reborrows end. -/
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
the evidence for every enclosing and independent borrow. -/
theorem BorrowStep.preserves (step : BorrowStep context access place mode before event after)
    (valid : Valid context access place mode before) : Valid context access place mode after := by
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
  | inReader _ _ ih =>
      cases valid with
      | reading origin permits child older => exact .reading origin permits (ih child) older
  | inOlder _ ih =>
      cases valid with
      | reading origin permits child older => exact .reading origin permits child (ih older)
  | inWriter _ _ ih =>
      cases valid with
      | writing origin permits child => exact .writing origin permits (ih child)

/-- An invocation spends its first entry on absence or a present borrow. Its
receipt prevents reissuance after the borrow ends. Native return is modeled in
`BorrowCall.NormalReturn`. -/
inductive CallbackReceipt where
  | notCalled
  | running
  | finished
  deriving DecidableEq

/-- Callback receipts survive the end of their borrow, keyed by native call. -/
abbrev InvocationProgress := Nat → CallbackReceipt

/-- Record one callback observation without changing any other invocation. -/
def InvocationProgress.record (progress : InvocationProgress)
    (invocation : Nat) (next : CallbackReceipt) : InvocationProgress :=
  fun current => if current = invocation then next else progress current

private theorem InvocationProgress.record_stays_started {progress : InvocationProgress}
    (started : progress invocation ≠ .notCalled) (settled : next ≠ .notCalled) :
    progress.record other next invocation ≠ .notCalled := by
  unfold InvocationProgress.record
  split
  · exact settled
  · exact started

/-- The live borrow tree and the history of native callback entries. -/
structure State where
  /-- Currently live borrows for the authority root under study. -/
  borrows : Tree
  /-- The same invocation record must be carried throughout the authority-root
  trace, including after its matching borrow edge is removed. -/
  progress : InvocationProgress

/-- Begin with an idle tree and no observed native callback entries. -/
def State.start : State := ⟨.idle, fun _ => .notCalled⟩

/-- The root check is applied before descending to the selected borrow source. -/
def ResultGrant.fitsRoot (grant : ResultGrant) (access : Access) (place : Place)
    (mode : Threading) : Prop :=
  grant.receiver.rootId ≠ grant.borrowSource.rootId →
    grant.borrowSourceAccess = access ∧ grant.guard = place ∧ grant.borrowSourceMode = mode ∧
      Within grant.guard grant.borrowSource

/-- A plain borrow step leaves callback progress alone. An ordinary result issue
stands for one successful acquisition from the checked native call. The
caller supplies that event once per invocation, while later reborrows are
separate events. Only scoped result entry uses the modeled invocation ledger. -/
def Event.isPlain : Event → Prop
  | .issue .callback (.result _) | .finishResult _ | .absence .. => False
  | _ => True

/-- A fresh invocation can install one present borrow or deliver declared
absence. Finishing requires the matching running borrow and spends its receipt. -/
inductive Step (context : CheckedResults) (access : Access) (place : Place) (mode : Threading) :
    State → Event → State → Prop where
  | plain : BorrowStep context access place mode before event after → event.isPlain →
      Step context access place mode ⟨before, progress⟩ event ⟨after, progress⟩
  | enter : BorrowStep context access place mode before (.issue .callback (.result grant)) after →
      grant.fitsRoot access place mode →
      progress grant.invocation = .notCalled →
      Step context access place mode ⟨before, progress⟩ (.issue .callback (.result grant))
        ⟨after, progress.record grant.invocation .running⟩
  | absence : context.invokedSlot invocation = some slot →
      context.slots slot = some declaration → declaration.delivery = .callback →
      declaration.permitsAbsence = true → progress invocation = .notCalled →
      Step context access place mode ⟨borrows, progress⟩ (.absence invocation slot)
        ⟨borrows, progress.record invocation .finished⟩
  | finish : BorrowStep context access place mode before (.finishResult grant) after →
      progress grant.invocation = .running →
      Step context access place mode ⟨before, progress⟩ (.finishResult grant)
        ⟨after, progress.record grant.invocation .finished⟩

/-- Installing a borrow for the callback consumes the invocation’s first entry. -/
theorem Step.enter_fresh
    (step : Step context access place mode before (.issue .callback (.result grant)) after) :
    before.progress grant.invocation = .notCalled := by
  cases step with
  | plain _ impossible => exact False.elim impossible
  | enter _ _ first => exact first

/-- Entering the callback marks its invocation as running. -/
theorem Step.enter_records
    (step : Step context access place mode before (.issue .callback (.result grant)) after) :
    after.progress grant.invocation = .running := by
  cases step with
  | plain _ impossible => exact False.elim impossible
  | enter => simp [InvocationProgress.record]

/-- A callback uses the returned pair of its declared slot.
The implementation's grant continues to supply the live borrow source and its permissions. -/
theorem Step.enter_matches_grant
    (step : Step context access place mode before (.issue .callback (.result grant)) after) :
    context.MatchesGrant grant .callback := by
  cases step with
  | plain _ impossible => exact False.elim impossible
  | enter placement _ _ =>
      obtain ⟨delivery, scope, matched⟩ := placement.matches_result_grant
      cases delivery with
      | ordinary => cases scope
      | callback => exact matched

/-- Every step retains the fact that a given invocation already started. -/
theorem Step.started_stays_started (step : Step context access place mode before event after)
    (started : before.progress invocation ≠ .notCalled) : after.progress invocation ≠ .notCalled := by
  cases step with
  | plain => exact started
  | enter => exact InvocationProgress.record_stays_started started (by intro same; cases same)
  | absence | finish => exact InvocationProgress.record_stays_started started (by decide)

/-- The actual independent guard supplies the root's access, place and mode. -/
theorem Step.independent_issue_root
    (step : Step context access place mode before (.issue .callback (.result grant)) after) :
    grant.fitsRoot access place mode := by
  cases step with
  | plain _ impossible => exact False.elim impossible
  | enter _ root _ => exact root

/-- Every protocol change preserves the borrow invariants. -/
theorem Step.preserves (step : Step context access place mode before event after)
    (valid : Valid context access place mode before.borrows) : Valid context access place mode after.borrows := by
  cases step with
  | plain placement _ | enter placement _ _ | finish placement _ => exact placement.preserves valid
  | absence => exact valid

/-- Finite traces retain the order of borrow issuance, nested activity and release. -/
inductive Trace (context : CheckedResults) (access : Access) (place : Place) (mode : Threading) :
    State → List Event → State → Prop where
  | refl : Trace context access place mode state [] state
  | next : Trace context access place mode first events before →
      Step context access place mode before event after →
      Trace context access place mode first (events ++ [event]) after

/-- Reachable trees retain authority, borrow source provenance, and worker permission. -/
theorem Trace.preserves (trace : Trace context access place mode first events last)
    (valid : Valid context access place mode first.borrows) : Valid context access place mode last.borrows := by
  induction trace with
  | refl => exact valid
  | next _ step ih => exact step.preserves ih

/-- Returning from a callback or touching another
invocation never restores this invocation's first-entry authority. -/
theorem Trace.started_stays_started (trace : Trace context access place mode first events last)
    (started : first.progress invocation ≠ .notCalled) : last.progress invocation ≠ .notCalled := by
  induction trace with
  | refl => exact started
  | next _ step ih => exact step.started_stays_started ih

/-- Arbitrary intervening events cannot make a started invocation issuable. -/
theorem Trace.no_reentry (trace : Trace context access place mode first events last)
    (started : first.progress grant.invocation ≠ .notCalled) :
    ¬ Step context access place mode last (.issue .callback (.result grant)) after :=
  fun again => trace.started_stays_started started again.enter_fresh

/-- A trace rooted in shared access has no whole-value writer in that tree.
`ComArc::as_com_ref` uses this shared path. A shared method can still use
interior mutability. A field guard can grant a separate exclusive root, as
`GuardedCell::child_mut` does in `BorrowExamples.lean`. -/
theorem Trace.shared_never_writes
    (trace : Trace context .shared place mode State.start events last) (target : Place) :
    (.exclusive, target) ∉ claims .shared place last.borrows :=
  shared_no_writer (trace.preserves .idle) target

/-- Releasing an exclusive edge requires its matching finish event and an idle
child. In particular a nested worker must join before a callback can finish.
The `scoped_mutable_result_holds_field_guard_through_joined_worker` Rust test
shows the `RefCell` guard, synchronous callback, and `std::thread::scope` that
provide those boundaries in one COM implementation. Worker completion is a premise. -/
theorem ending_exclusive
    (step : BorrowStep context .exclusive place mode (.writing target returned borrow child) event .idle) :
    child = .idle ∧ event = borrow.finishEvent := by
  cases step
  exact ⟨rfl, rfl⟩

/-- A finish event cannot remove this shared edge while it has a live child.
It can still finish a borrow inside the child tree or an independent sibling. -/
theorem finishing_with_live_read_child
    (step : BorrowStep context access place mode (.reading target borrow child older) event after)
    (finishing : ∀ scope source, event ≠ .issue scope source)
    (live : child ≠ .idle) : ∃ child' older', after = .reading target borrow child' older' := by
  cases step with
  | readMore => exact False.elim (finishing _ _ rfl)
  | endRead => exact False.elim (live rfl)
  | inReader _ | inOlder _ => exact ⟨_, _, rfl⟩

/-- A same-place shared worker requires Sync from its borrow source. The valid head
can have descendants and older siblings from any number of prior steps. -/
theorem read_worker_requires_sync
    (valid : Valid context access place mode
      (.reading place ⟨.worker, borrowMode, source⟩ child older)) : mode.sync = true := by
  cases valid with
  | reading origin permits _ _ => exact (origin.same_place rfl).canSend (access := .shared) permits

/-- A worker borrow derived at the same place needs its borrow source's Send or Sync,
according to the permission actually returned. A mutable source can provide a
read-only result. -/
theorem writing_worker_checks_returned_permission
    (valid : Valid context .exclusive place mode
      (.writing place returned ⟨.worker, borrowMode, source⟩ child)) :
    canSend mode returned = true := by
  cases valid with
  | writing origin permits _ => exact (origin.same_place rfl).canSend permits

/-!
## Reading through a writer before reborrowing mutably

The Rust borrow uses the mode of the boxed owner's selected interface. The returned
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
    let mut writer = owner.as_com_mut();          // 1. Issue an exclusive borrow.
    {
        let reader = writer.as_com_ref();        // 2. Reborrow for reading.
        let _pair = reader.as_raw();             // The shared reborrow is still live here.
    }                                           // 3. End the shared reborrow.
    let _writer_again = writer.as_com_mut();      // 4. Issue an exclusive reborrow.
}
```

The Lean example follows those four events. Every borrow targets the same root with an empty field path. After step 2 the usable claims are both shared, one
from `reader` and the other from the read-only use left with `writer`.
After step 4 only the inner writer has usable authority. The Rust handle
constructors supply the provenance assumed by the modeled root.
-/

private def localMode : Threading := ⟨false, false⟩
private def ordinaryLocal : Borrow := ⟨.ordinary, localMode, .reborrow⟩

private def outerWriter : Tree := .writing (Place.root 0) .exclusive ordinaryLocal .idle
private def writerWithReader : Tree :=
  .writing (Place.root 0) .exclusive ordinaryLocal (.reading (Place.root 0) ordinaryLocal .idle .idle)
private def writerWithWriter : Tree := .writing (Place.root 0) .exclusive ordinaryLocal outerWriter

example : claims .exclusive (Place.root 0) writerWithReader = [(.shared, Place.root 0), (.shared, Place.root 0)] := rfl

example : Trace CheckedResults.empty .exclusive (Place.root 0) localMode State.start
    [.issue .ordinary .reborrow, .issue .ordinary .reborrow, .finish .ordinary, .issue .ordinary .reborrow]
    { State.start with borrows := writerWithWriter } := by
  have issueWriter : BorrowStep CheckedResults.empty .exclusive (Place.root 0) localMode .idle (.issue .ordinary .reborrow) outerWriter :=
    .writeIdle .reborrow trivial
  have issueReader : BorrowStep CheckedResults.empty .exclusive (Place.root 0) localMode outerWriter (.issue .ordinary .reborrow) writerWithReader :=
    .inWriter (.readIdle .reborrow trivial) trivial
  have endReader : BorrowStep CheckedResults.empty .exclusive (Place.root 0) localMode writerWithReader (.finish .ordinary) outerWriter :=
    .inWriter .endRead trivial
  have issueAgain : BorrowStep CheckedResults.empty .exclusive (Place.root 0) localMode outerWriter (.issue .ordinary .reborrow) writerWithWriter :=
    .inWriter (.writeIdle .reborrow trivial) trivial
  exact .next (.next (.next (.next .refl (.plain issueWriter trivial)) (.plain issueReader trivial))
    (.plain endReader trivial)) (.plain issueAgain trivial)

example : claims .exclusive (Place.root 0) writerWithWriter = [(.exclusive, Place.root 0)] := rfl

end ComProof.Borrow
