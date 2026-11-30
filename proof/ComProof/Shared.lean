import ComProof.Borrow
import ComProof.Wire

/-!
# Shared ownership

This model describes one allocation backed by `NcSharedLifetimeState` at the
linearization points of its strong and weak operations. It covers every
shared provider and splits promotion into acquisition and lookup so
ordinary owners may release while the lookup is pending. The caller's borrowed
weak token stays live through that operation. The model tracks aggregate counts
under lawful handle use. Atomic ordering, pointer validity, and execution of
provider code are outside this model.
-/

namespace ComProof.Shared

/-- The last strong release starts destruction. Returning from the destructor
leaves the implicit storage reference in place until its weak decrement.
`destroying true` records that destruction was entered by a failed promotion's
rollback while `ComWeak::upgrade(&self)` still borrows its weak anchor;
`destroying false` records destruction entered by an ordinary strong release.
`.destroyed` starts at the implicit weak decrement. Explicit weak tokens may
remain. -/
inductive Phase where
  | live
  | destroying (fromRollback : Bool)
  | destroyed
  deriving DecidableEq, Repr

/-!
## Rust allocation header and Lean state

The C-layout shared header stores the provider type info and both counts.

```rust
pub struct NcSharedLifetimeState {
    type_info: *const NcObjectTypeInfo,
    strong_count: AtomicUsize,
    weak_count: AtomicUsize,
}
```

[`NcSharedLifetimeState`](../../crates/core/src/lifetime.rs#L53),
[`NcObjectTypeInfo`](../../crates/core/src/lifetime.rs#L33).

The Lean `State` immediately below separates the contents of each counter
into its sources.

| Runtime field | Lean expression | What the count includes |
| --- | --- | --- |
| `strong_count` | `owners + pending` | Ordinary counted owners, including query results in transit, plus counts acquired during promotion. |
| `weak_count` | `weakOwners + implicitWeak` | Explicit tokens plus the storage reference kept through destruction. |
| `type_info` | Provider premise | The live callbacks and interface tables for this allocation. |

The Rust header stores each count as one integer. The Lean model records
`phase` separately to track the last strong decrement and the later implicit
weak decrement. At construction
there is one published strong owner and one implicit weak, so the two
atomics start at `1` and `1` while Lean starts at `⟨1, 0, 0, .live⟩`.
-/

/-- Split the common shared header's counters by the operation that holds each
count. `phase` determines whether the implicit weak still contributes. -/
structure State where
  /-- Ordinary counts from retain or promotion handoff, including query output in transit. -/
  owners : Nat
  /-- Counts acquired by a successful promotion CAS, up to handoff or rollback. -/
  pending : Nat
  /-- Explicit weak tokens. -/
  weakOwners : Nat
  /-- Phase of the last strong decrement and subsequent implicit weak decrement. -/
  phase : Phase
  deriving DecidableEq, Repr

namespace State

/-- Strong count represented in the shared allocation header. -/
def strong (s : State) : Nat := s.owners + s.pending

/-- The implicit weak reference protects storage through the destructor. -/
def implicitWeak (s : State) : Nat :=
  match s.phase with
  | .live | .destroying _ => 1
  | .destroyed => 0

/-- The modeled weak anchor is required while promotion holds a pending strong
count and through the implicit weak decrement if rollback starts destruction. -/
def hasWeakAnchor (s : State) : Prop :=
  0 < s.pending ∨ s.phase = .destroying true

/-- Weak count in the shared header. Zero ends token-authorized access.
The final releaser still reads cleanup metadata and invokes the deallocator. -/
def weak (s : State) : Nat := s.weakOwners + s.implicitWeak

/-- Initialization publishes one strong owner and the implicit weak reference.
`NcSharedLifetimeState::new` initializes both Rust header counts to one. -/
def initial : State := ⟨1, 0, 0, .live⟩

/-- A strong release enters destruction exactly when its decrement leaves zero.
`fromRollback` records whether a failed promotion's `upgrade(&self)` still
borrows a weak anchor through destruction and the implicit weak decrement. -/
def closeIfLast (fromRollback : Bool) (s : State) : State :=
  { s with phase := if s.strong = 0 then .destroying fromRollback else .live }

@[simp] theorem strong_closeIfLast (fromRollback : Bool) (s : State) :
    (s.closeIfLast fromRollback).strong = s.strong := rfl

@[simp] theorem weak_closeIfLast (fromRollback : Bool) (s : State) :
    (s.closeIfLast fromRollback).weak = s.weakOwners + 1 := by
  unfold closeIfLast weak implicitWeak
  split <;> rfl

@[simp] theorem closeIfLast_live (fromRollback : Bool) (s : State) :
    (s.closeIfLast fromRollback).phase = .live ↔ 0 < s.strong := by
  unfold closeIfLast
  split <;> simp_all <;> omega

end State

/-! One published owner, one acquired promotion, and one explicit weak token
give a header with strong count 2 and weak count 2. When lookup publishes the
promotion, the first two Lean fields change and the header counts stay equal. -/
example :
    (State.strong ⟨1, 1, 1, .live⟩, State.weak ⟨1, 1, 1, .live⟩) = (2, 2) ∧
    (State.strong ⟨2, 0, 1, .live⟩, State.weak ⟨2, 0, 1, .live⟩) = (2, 2) :=
  ⟨rfl, rfl⟩

/-- The externally relevant events and the promotion and destructor boundaries. -/
inductive Action where
  | retainStrong
  | releaseStrong
  | retainWeak
  | releaseWeak
  | acquireForUpgrade
  | lookupSucceeded
  | lookupFailed
  | finishDestruction
  deriving DecidableEq, Repr

/-- A successful transition. The configured limit represents the maximum usable
header count. Exhaustion has no transition because it terminates the process.
Expiration has no upgrade acquisition. Only an acquired pending owner can
negotiate. -/
inductive Step (limit : Nat) : State → Action → State → Prop where
  | retainStrong {s : State} (owner : 0 < s.owners) (room : s.strong < limit) :
      Step limit s .retainStrong { s with owners := s.owners + 1 }
  | releaseStrong {s : State} (owner : 0 < s.owners) :
      Step limit s .releaseStrong (({ s with owners := s.owners - 1 } : State).closeIfLast false)
  | retainWeak {s : State} (anchor : 0 < s.owners ∨ 0 < s.weakOwners) (room : s.weak < limit) :
      Step limit s .retainWeak { s with weakOwners := s.weakOwners + 1 }
  -- Aggregate accounting tracks the existence of an anchor. Lawful Rust use
  -- keeps the particular borrowed token alive through `ComWeak::upgrade(&self)`,
  -- including rollback destruction and its implicit weak decrement. Multiple
  -- concurrent calls can borrow one token, so pending promotions can outnumber
  -- explicit weak owners.
  | releaseWeak {s : State} (token : 0 < s.weakOwners)
      (keepsAnchor : ¬ s.hasWeakAnchor ∨ 1 < s.weakOwners) :
      Step limit s .releaseWeak { s with weakOwners := s.weakOwners - 1 }
  | acquireForUpgrade {s : State} (token : 0 < s.weakOwners) (live : 0 < s.strong)
      (room : s.strong < limit) :
      Step limit s .acquireForUpgrade { s with pending := s.pending + 1 }
  | lookupSucceeded {s : State} (acquired : 0 < s.pending) :
      Step limit s .lookupSucceeded { s with owners := s.owners + 1, pending := s.pending - 1 }
  | lookupFailed {s : State} (acquired : 0 < s.pending) :
      Step limit s .lookupFailed (({ s with pending := s.pending - 1 } : State).closeIfLast true)
  | finishDestruction {s : State} {fromRollback : Bool} (destroying : s.phase = .destroying fromRollback) :
      Step limit s .finishDestruction { s with phase := .destroyed }

/-- A finite sequence of successful events for the same allocation identity. -/
inductive Trace (limit : Nat) : State → List Action → State → Prop where
  | nil (s : State) : Trace limit s [] s
  | cons {s t u : State} {action : Action} {rest : List Action}
      (first : Step limit s action t) (later : Trace limit t rest u) :
      Trace limit s (action :: rest) u

/-- Header counts fit the configured bound. Zero strong count ends value access,
and an in-progress promotion or its rollback destruction requires a caller's weak anchor. -/
structure Valid (limit : Nat) (s : State) : Prop where
  strongBound : s.strong ≤ limit
  weakBound : s.weak ≤ limit
  liveIffStrong : s.phase = .live ↔ 0 < s.strong
  pendingAnchored : s.hasWeakAnchor → 0 < s.weakOwners

theorem initial_valid {limit : Nat} (capacity : 0 < limit) : Valid limit State.initial := by
  refine ⟨?_, ?_, ?_, ?_⟩ <;> simp [State.initial, State.strong, State.weak, State.implicitWeak, State.hasWeakAnchor] <;> omega

theorem step_valid {limit : Nat} {s t : State} {action : Action}
    (transition : Step limit s action t) (before : Valid limit s) : Valid limit t := by
  rcases before with ⟨strongBound, weakBound, live, pendingAnchored⟩
  cases transition with
  | retainStrong owner room =>
      refine ⟨?_, weakBound, ?_, pendingAnchored⟩
      · simp [State.strong] at room ⊢
        omega
      · have wasLive := live.mpr (by change 0 < _ + _; omega)
        change s.phase = .live ↔ 0 < s.owners + 1 + s.pending
        simp [wasLive]
        omega
  | releaseStrong owner =>
      refine ⟨?_, ?_, State.closeIfLast_live false _, ?_⟩
      · rw [State.strong_closeIfLast]
        change s.owners - 1 + s.pending ≤ limit
        unfold State.strong at strongBound
        omega
      · rw [State.weak_closeIfLast]
        have wasLive := live.mpr (by change 0 < _ + _; omega)
        simpa [State.weak, State.implicitWeak, wasLive] using weakBound
      · intro h
        apply pendingAnchored
        rcases h with hp | hrb
        · exact Or.inl hp
        · unfold State.closeIfLast at hrb
          split at hrb <;> cases hrb
  | retainWeak anchor room =>
      refine ⟨strongBound, ?_, live, ?_⟩
      · change s.weakOwners + 1 + s.implicitWeak ≤ limit
        unfold State.weak at room
        omega
      · intro _
        change 0 < s.weakOwners + 1
        omega
  | releaseWeak token keepsAnchor =>
      refine ⟨strongBound, ?_, live, ?_⟩
      · change s.weakOwners - 1 + s.implicitWeak ≤ limit
        unfold State.weak at weakBound
        omega
      · intro h
        have h' : s.hasWeakAnchor := h
        rcases keepsAnchor with noAnchor | multi
        · exact False.elim (noAnchor h')
        · change 0 < s.weakOwners - 1
          omega
  | acquireForUpgrade token positive room =>
      refine ⟨?_, weakBound, ?_, fun _ => token⟩
      · simp [State.strong] at room ⊢
        omega
      · have wasLive := live.mpr positive
        change s.phase = .live ↔ 0 < s.owners + (s.pending + 1)
        simp [wasLive]
        omega
  | lookupSucceeded acquired =>
      have count : s.owners + 1 + (s.pending - 1) = s.strong := by
        unfold State.strong
        omega
      refine ⟨?_, weakBound, ?_, fun _ => pendingAnchored (Or.inl acquired)⟩
      · change s.owners + 1 + (s.pending - 1) ≤ limit
        rwa [count]
      · change s.phase = .live ↔ 0 < s.owners + 1 + (s.pending - 1)
        rwa [count]
  | lookupFailed acquired =>
      refine ⟨?_, ?_, State.closeIfLast_live true _, fun _ => pendingAnchored (Or.inl acquired)⟩
      · rw [State.strong_closeIfLast]
        change s.owners + (s.pending - 1) ≤ limit
        unfold State.strong at strongBound
        omega
      · rw [State.weak_closeIfLast]
        have wasLive := live.mpr (by change 0 < _ + _; omega)
        simpa [State.weak, State.implicitWeak, wasLive] using weakBound
  | finishDestruction destroying =>
      refine ⟨strongBound, ?_, ?_, ?_⟩
      · simp [State.weak, State.implicitWeak, destroying] at weakBound ⊢
        omega
      · simp [destroying] at live
        simpa [State.strong] using live
      · intro h
        simp [destroying] at live
        rcases h with hp | hrb
        · dsimp at hp
          unfold State.strong at live
          omega
        · cases hrb

/-- Configured counter bounds and lifecycle invariants hold on entire traces. -/
theorem trace_valid {limit : Nat} {s t : State} {actions : List Action}
    (trace : Trace limit s actions t) (before : Valid limit s) : Valid limit t := by
  induction trace with
  | nil => exact before
  | cons first _ later => exact later (step_valid first before)

/-- Every state in a trace from publication obeys the reference bounds. The Rust
`retain` helper and `NcSharedLifetimeState::upgrade` check capacity before an
increment. The model represents the limit symbolically and excludes aborted
operations from successful traces. -/
theorem published_bounds {limit : Nat} {s : State} {actions : List Action}
    (capacity : 0 < limit) (trace : Trace limit State.initial actions s) :
    s.strong ≤ limit ∧ s.weak ≤ limit := by
  have valid := trace_valid trace (initial_valid capacity)
  exact ⟨valid.strongBound, valid.weakBound⟩

theorem step_terminal_zero {limit : Nat} {s t : State} {action : Action}
    (transition : Step limit s action t) (zero : s.strong = 0) : t.strong = 0 := by
  cases transition <;> simp [State.strong] at * <;> omega

/-- A final release forbids resurrection, even when weak tokens retain storage.
`NcSharedLifetimeState::upgrade` returns `Ok(None)` when it observes zero. -/
theorem terminal_zero {limit : Nat} {s t : State} {actions : List Action}
    (trace : Trace limit s actions t) (zero : s.strong = 0) : t.strong = 0 := by
  induction trace with
  | nil => exact zero
  | cons first _ later => exact later (step_terminal_zero first zero)

/-- The zero-count branch of `NcSharedLifetimeState::upgrade` returns before
`try_cast`. The runtime may still hold a live allocation header. -/
theorem upgrade_expires_before_lookup {limit : Nat} {s t : State} (zero : s.strong = 0) :
    ¬ Step limit s .acquireForUpgrade t := by
  intro transition
  cases transition with
  | acquireForUpgrade _ live _ => omega

/-- The capacity branch calls `counter_exhausted` before publishing an owner. -/
theorem upgrade_at_capacity {limit : Nat} {s t : State} (full : s.strong = limit) :
    ¬ Step limit s .acquireForUpgrade t := by
  intro transition
  cases transition with
  | acquireForUpgrade _ _ room => omega

/-- The promotion transitions require an acquired owner before either lookup
outcome. In `upgrade` the loop reaches `try_cast` only after acquisition. -/
theorem no_lookup_without_acquisition {limit : Nat} {s t : State} (none : s.pending = 0) :
    (¬ Step limit s .lookupSucceeded t) ∧ (¬ Step limit s .lookupFailed t) := by
  constructor <;> intro transition <;> cases transition <;> omega

/-- Successful acquisition increases the header count before lookup publishes
any new owner. The successful compare-exchange in `upgrade` represents this
step. The theorem assumes an atomic step with this effect. -/
theorem acquisition_adds_pending_owner {limit : Nat} {s t : State}
    (transition : Step limit s .acquireForUpgrade t) :
    t.pending = s.pending + 1 ∧ t.strong = s.strong + 1 ∧ t.owners = s.owners := by
  cases transition
  simp [State.strong, Nat.add_assoc]

/-- Pending negotiation itself pins a live value, even when another owner has
released the last externally published handle. -/
theorem pending_keeps_value_live {limit : Nat} {s : State} (valid : Valid limit s)
    (acquired : 0 < s.pending) : s.phase = .live := by
  apply valid.liveIffStrong.mpr
  simp [State.strong]
  omega

/-- `ComWeak::upgrade` uses the selected present pair to construct its
`ComArc`, transferring the same acquired count to the caller. -/
theorem successful_lookup_transfers_acquired_owner {limit : Nat} {s t : State}
    (transition : Step limit s .lookupSucceeded t) :
    t.owners = s.owners + 1 ∧ t.strong = s.strong := by
  cases transition
  simp [State.strong]
  omega

/-- An unsuccessful lookup consumes the pending owner. If it was the last
strong owner, rollback starts the normal destructor path. The error branch of
`NcSharedLifetimeState::upgrade` calls `Self::release` on that acquired owner. -/
theorem failed_lookup_releases_acquired_owner {limit : Nat} {s t : State}
    (transition : Step limit s .lookupFailed t) :
    t.owners = s.owners ∧ t.strong + 1 = s.strong ∧
      (t.strong = 0 → t.phase = .destroying true) := by
  cases transition
  constructor
  · rfl
  constructor
  · rw [State.strong_closeIfLast]
    change s.owners + (s.pending - 1) + 1 = s.owners + s.pending
    omega
  · intro last
    simpa [State.closeIfLast] using last

/-- During rollback destruction, the last explicit weak token cannot be
released before `finishDestruction`, the implicit weak decrement. Rust keeps
the actual token borrowed through the return from `ComWeak::upgrade`. -/
theorem rollback_destruction_retains_weak_anchor {limit : Nat} {s t : State}
    (destroying : s.phase = .destroying true) (sole : s.weakOwners = 1) :
    ¬ Step limit s .releaseWeak t := by
  intro transition
  cases transition with
  | releaseWeak _ keepsAnchor =>
      rcases keepsAnchor with noAnchor | multi
      · exact noAnchor (Or.inr destroying)
      · omega

/-- The last ordinary strong release starts destruction as soon as the count
reaches zero. The `previous == 1` branch in `NcSharedLifetimeState::release`
runs the allocating provider's `destroy_value` callback. -/
theorem final_strong_release_starts_destruction {limit : Nat} {s t : State}
    (transition : Step limit s .releaseStrong t) (last : s.strong = 1) :
    t.strong = 0 ∧ t.phase = .destroying false := by
  cases transition with
  | releaseStrong owner =>
      have noRemaining : s.owners - 1 + s.pending = 0 := by
        unfold State.strong at last
        omega
      simp [State.closeIfLast, State.strong, noRemaining]

/-- Storage remains retained until the implicit weak decrement. It stays held
through `destroy_value`, including a weak-to-self drop, and after the callback
returns until `weak_release` decrements it. -/
theorem destructor_retains_storage {s : State} {fromRollback : Bool}
    (destroying : s.phase = .destroying fromRollback) :
    0 < s.weak := by
  simp [State.weak, State.implicitWeak, destroying]

/-- `release` calls `weak_release` after `destroy_value` returns. The Lean
transition corresponds to the decrement in `release_weak_count`. -/
theorem finish_destruction_releases_implicit_weak {limit : Nat} {s t : State}
    (transition : Step limit s .finishDestruction t) :
    t.phase = .destroyed ∧ t.weak + 1 = s.weak := by
  cases transition with
  | finishDestruction destroying => simp [State.weak, State.implicitWeak, destroying]

/-- After the implicit weak decrement, operations on remaining tokens cannot
return to a live value or start another destructor. -/
theorem destroyed_stays_destroyed {limit : Nat} {s t : State} {action : Action}
    (transition : Step limit s action t) (before : Valid limit s)
    (destroyed : s.phase = .destroyed) : t.phase = .destroyed := by
  have zero : s.strong = 0 := by
    have live := before.liveIffStrong
    simp [destroyed] at live
    omega
  cases transition <;> simp_all [State.strong] <;> omega

/-- Once no storage anchors remain, neither kind of token can be recovered.
`NcSharedLifetimeState::weak_release` invokes the provider's deallocator when
the final weak count is consumed. Zero rules out later token operations.
The final releaser can still read the cleanup callback and reclaim storage. -/
theorem reclaimed_has_no_successful_step {limit : Nat} {s t : State} {action : Action}
    (valid : Valid limit s) (reclaimed : s.weak = 0) : ¬ Step limit s action t := by
  have destroyed : s.phase = .destroyed := by
    cases h : s.phase <;> simp_all [State.weak, State.implicitWeak]
  have zero : s.strong = 0 := by
    have live := valid.liveIffStrong
    simp [destroyed] at live
    omega
  intro transition
  cases transition <;> simp_all [State.strong, State.weak, State.implicitWeak] <;> omega

/-!
## Selection before retaining

`ComArc::query` passes its present view to the exact catalog selector before
retaining on the same allocation. The raw selector admits its own input
first. Selection itself has no counter transition.
Identical-interface query retains directly using its existing pair.
`ComArc::supports_interface_id` stops after selection. Consuming factory
projection moves an existing credit.

[`ComArc::query`](../../crates/core/src/ptr.rs) and the common header catalog lookup
describe the typed SDK sequence. A live source with genuine shared backing and a
coherent catalog remains a premise. The effect model records successful strong operations and
leaves fail-stop exhaustion outside continuing traces.
-/

/-- A checked shared acquisition makes one retain transition only after its
validation succeeds. A rejection leaves both the original lender and state
alone. This applies to a selected view and a decoded retainable lender. -/
inductive CheckedAcquisition (limit : Nat) (source : State) {α : Type} :
    Except Wire.Error α → Except Wire.Error α → State → Prop where
  | reject (error : Wire.Error) : CheckedAcquisition limit source (.error error) (.error error) source
  | retain (record : α) (step : Step limit source .retainStrong target) :
      CheckedAcquisition limit source (.ok record) (.ok record) target

/-- A selector failure or rejected table produces no independent owner. -/
theorem rejected_selection_leaves_counts_unchanged {source : Wire.PresentPair}
    (selected : Wire.selectSharedView identityAt catalog expected source = .error error)
    (query : CheckedAcquisition limit before
      (Wire.selectSharedView identityAt catalog expected source) result after) :
    result = .error error ∧ after = before := by
  rw [selected] at query
  cases query
  exact ⟨rfl, rfl⟩

/-- A checked query reports one owner of the exact view. It preserves the
original allocation and increments the strong count once. -/
theorem successful_query_retains_original {source : Wire.PresentPair}
    (query : CheckedAcquisition limit before
      (Wire.selectSharedView identityAt catalog expected source) (.ok result) after) :
    result.objectWord = source.objectWord ∧
      identityAt result.tableWord = some expected ∧
      after.strong = before.strong + 1 ∧ after.weak = before.weak := by
  cases chosen : Wire.selectSharedView identityAt catalog expected source with
  | error =>
      rw [chosen] at query
      cases query
  | ok selected =>
      rw [chosen] at query
      obtain ⟨origin, exactId⟩ := Wire.selected_view_keeps_origin source chosen
      cases query with
      | retain _ step =>
          cases step
          exact ⟨origin, exactId, by simp [State.strong, Nat.add_right_comm], rfl⟩

/-- A declared live shared lender whose present pair passed exact identity checks. -/
structure AdmittedLender (identityAt : Nat → Option Wire.Identity) (expected : Wire.Identity) where
  pair : Wire.PresentPair
  exactIdentity : identityAt pair.tableWord = some expected

/-- The `testing::shared_lender_from_raw` fixture supplies the complete, exact pair or returns
the conversion error. The lender borrows the original credit. -/
def lenderFromRaw (identityAt : Nat → Option Wire.Identity) (expected : Wire.Identity)
    (raw : Wire.RawPair) : Except Wire.Error (AdmittedLender identityAt expected) :=
  match checked : Wire.checkRequiredPair identityAt expected raw with
  | .error error => .error error
  | .ok pair => .ok ⟨pair, (Wire.exact_pair_preserves_words_and_identity checked).2⟩

/-- Successful raw admission preserves both words and proves exact identity. -/
theorem admitted_lender_keeps_words
    (admitted : lenderFromRaw identityAt expected raw = .ok lender) :
    raw = lender.pair.toRaw ∧ identityAt lender.pair.tableWord = some expected := by
  unfold lenderFromRaw at admitted
  split at admitted
  · contradiction
  · injection admitted with equal
    subst lender
    exact Wire.exact_pair_preserves_words_and_identity ‹_›

/-- An absent or half-null required pair supplies no admitted lender. -/
theorem incomplete_input_cannot_supply_lender (identityAt : Nat → Option Wire.Identity)
    (expected : Wire.Identity) (word : Nat) :
    lenderFromRaw identityAt expected Wire.RawPair.null = .error .requiredPairAbsent ∧
    lenderFromRaw identityAt expected ⟨none, some word⟩ = .error .malformedPair ∧
    lenderFromRaw identityAt expected ⟨some word, none⟩ = .error .malformedPair :=
  ⟨rfl, rfl, rfl⟩

/-- An admitted lender takes one credit and uses the original exact pair.
The shared value decoder receives this pair in its typed wire. The unsafe
Rust clone entry requires the caller to establish the same premise. -/
theorem admitted_lender_retains_original
    (lender : AdmittedLender identityAt expected)
    (acquired : CheckedAcquisition limit before (.ok lender.pair) (.ok result) after) :
    result = lender.pair ∧ identityAt result.tableWord = some expected ∧
      after.strong = before.strong + 1 ∧ after.weak = before.weak := by
  cases acquired with
  | retain _ step =>
      cases step
      exact ⟨rfl, lender.exactIdentity, by simp [State.strong, Nat.add_right_comm], rfl⟩

/-- Persistence charges the root object and checks its initial depth while
borrowing the admitted caller owner. -/
def checkRootBudget (objects depth : Nat) : Except Wire.Error Nat :=
  match objects, depth with
  | 0, _ | _, 0 => .error .budgetOutOfRange
  | remaining + 1, _ + 1 => .ok remaining

/-- Save consumes an admitted root loan. Its only root-related acquisition
selects the persistence facet for the active frame after the budget passes.
The native writer opens before this lookup, as checked by the Rust fixtures. -/
def selectSaveRoot (identityAt : Nat → Option Wire.Identity) (catalog : Wire.SharedCatalog identityAt)
    (root : AdmittedLender identityAt rootIdentity) (persistence : Wire.Identity)
    (objects depth : Nat) : Except Wire.Error Wire.PresentPair :=
  (checkRootBudget objects depth).bind fun _ =>
    Wire.selectSharedView identityAt catalog persistence root.pair

/-- Budget refusal returns its error and has no acquisition or count effect. -/
theorem persistence_budget_refusal_skips_retain
    (root : AdmittedLender identityAt rootIdentity)
    (exhausted : objects = 0 ∨ depth = 0)
    (save : CheckedAcquisition limit before
      (selectSaveRoot identityAt catalog root persistence objects depth) result after) :
    result = .error .budgetOutOfRange ∧ after = before := by
  have budget : checkRootBudget objects depth = .error .budgetOutOfRange := by
    rcases exhausted with rfl | rfl
    · cases depth <;> rfl
    · cases objects <;> rfl
  simp [selectSaveRoot, budget, Except.bind] at save
  cases save
  exact ⟨rfl, rfl⟩

/-- Even at capacity a refused save returns its budget error. A retain would
require room, and the refused request never reaches that transition. -/
theorem persistence_budget_refusal_at_capacity
    (root : AdmittedLender identityAt rootIdentity)
    (exhausted : objects = 0 ∨ depth = 0) (full : before.strong = limit)
    (save : CheckedAcquisition limit before
      (selectSaveRoot identityAt catalog root persistence objects depth) result after) :
    result = .error .budgetOutOfRange ∧ after = before ∧
      ∀ other, ¬ Step limit before .retainStrong other := by
  obtain ⟨status, unchanged⟩ := persistence_budget_refusal_skips_retain root exhausted save
  refine ⟨status, unchanged, ?_⟩
  intro _ retain
  cases retain with
  | retainStrong _ room => exact (Nat.lt_irrefl limit) (full ▸ room)

/-- A successful save borrows the original root and retains its exact
persistence facet once. This models the active frame, before its later drop. -/
theorem persistence_frame_retains_projection_once
    (root : AdmittedLender identityAt rootIdentity)
    (budget : checkRootBudget objects depth = .ok remaining)
    (save : CheckedAcquisition limit before
      (selectSaveRoot identityAt catalog root persistence objects depth) (.ok projection) after) :
    projection.objectWord = root.pair.objectWord ∧
      identityAt projection.tableWord = some persistence ∧
      after.strong = before.strong + 1 ∧ after.weak = before.weak := by
  simp [selectSaveRoot, budget, Except.bind] at save
  exact successful_query_retains_original save

/-- Cloning takes one counted retain and returns the original pair. Exact query
uses the same operation when the caller already has the requested identity. -/
theorem clone_retains_original_view (pair : Wire.PresentPair)
    (cloned : CheckedAcquisition limit before (.ok pair) (.ok result) after) :
    result = pair ∧ after.strong = before.strong + 1 ∧ after.weak = before.weak := by
  cases cloned with
  | retain _ step =>
      cases step
      exact ⟨rfl, by simp [State.strong, Nat.add_right_comm], rfl⟩

/-- Same-exact query uses the already established identity as the only table
evidence. Its acquisition is the same single retain as clone. -/
theorem same_exact_query_retains_without_lookup {identityAt : Nat → Option Wire.Identity}
    (pair : Wire.PresentPair)
    (signed : identityAt pair.tableWord = some expected)
    (acquired : CheckedAcquisition limit before (.ok pair) (.ok result) after) :
    result = pair ∧ identityAt result.tableWord = some expected ∧
      after.strong = before.strong + 1 ∧ after.weak = before.weak := by
  obtain ⟨rfl, strong, weak⟩ := clone_retains_original_view pair acquired
  exact ⟨rfl, signed, strong, weak⟩

/-- Supports returns the catalog status without an ownership transition. -/
def checkSupport (state : State) (selection : Except Wire.Error Wire.PresentPair) :
    Except Wire.Error Unit × State := (selection.map fun _ => (), state)

theorem support_keeps_state (state : State) (selection : Except Wire.Error Wire.PresentPair) :
    (checkSupport state selection).2 = state := rfl

/-- A weak token is a control address. A successful downgrade retains that
header while keeping the live strong owner in place. -/
def downgradeControl (pair : Wire.PresentPair) : Nat := pair.objectWord

theorem downgrade_retains_same_control (pair : Wire.PresentPair) (control : Nat)
    (token : downgradeControl pair = control) (retained : Step limit before .retainWeak after) :
    control = pair.objectWord ∧ after.strong = before.strong ∧ after.weak = before.weak + 1 := by
  cases retained
  exact ⟨token.symm, rfl, by simp [State.weak, State.implicitWeak, Nat.add_right_comm]⟩

/-- The borrowed weak wire carries a present header and exact contract after
raw admission. It uses the same catalog even when the value has expired. -/
structure AdmittedWeakLender (checkWeak : Nat → Wire.Identity → Except Wire.Error Unit)
    (expected : Wire.Identity) where
  control : Nat
  exact : checkWeak control expected = .ok ()

/-- Validate the weak header and exact contract before establishing a lender. -/
def weakLenderFromRaw (checkWeak : Nat → Wire.Identity → Except Wire.Error Unit)
    (expected : Wire.Identity) (raw : Option Nat) : Except Wire.Error (AdmittedWeakLender checkWeak expected) :=
  match raw with
  | none => .error .requiredPairAbsent
  | some control =>
      match checked : checkWeak control expected with
      | .error error => .error error
      | .ok () => .ok ⟨control, checked⟩

theorem null_weak_lender_is_rejected (checkWeak : Nat → Wire.Identity → Except Wire.Error Unit)
    (expected : Wire.Identity) :
    weakLenderFromRaw checkWeak expected none = .error .requiredPairAbsent := rfl

theorem mismatched_weak_lender_is_rejected {address : Nat} (checked : checkWeak address expected = .error error) :
    weakLenderFromRaw checkWeak expected (some address) = .error error := by
  simp only [weakLenderFromRaw]
  split <;> simp_all

theorem weak_lender_from_raw_preserves_control
    (converted : weakLenderFromRaw checkWeak expected raw = .ok lender) :
    raw = some lender.control := by
  cases raw with
  | none => simp [weakLenderFromRaw] at converted
  | some address =>
      simp only [weakLenderFromRaw] at converted
      split at converted
      · contradiction
      · cases converted
        rfl

/-- Decoding an admitted weak lender acquires only one weak credit, with
an unchanged strong count and the admitted exact control identity. -/
theorem admitted_weak_lender_retains_once
    (lender : AdmittedWeakLender checkWeak expected)
    (retained : Step limit before .retainWeak after) :
    checkWeak lender.control expected = .ok () ∧
      after.strong = before.strong ∧ after.weak = before.weak + 1 := by
  cases retained
  exact ⟨lender.exact, rfl, by simp [State.weak, State.implicitWeak, Nat.add_right_comm]⟩

/-- Full signed identity equality lets a weak query reuse its exact source
evidence and control address. -/
def selectExactWeak (source : AdmittedWeakLender checkWeak sourceIdentity)
    (same : sourceIdentity = requestedIdentity) : AdmittedWeakLender checkWeak requestedIdentity :=
  ⟨source.control, same ▸ source.exact⟩

theorem expired_exact_weak_query_preserves_control
    (source : AdmittedWeakLender checkWeak sourceIdentity) (same : sourceIdentity = requestedIdentity)
    (expired : before.strong = 0) (retained : Step limit before .retainWeak after) :
    (selectExactWeak source same).control = source.control ∧ after.strong = 0 ∧
      after.weak = before.weak + 1 := by
  obtain ⟨_, strong, weak⟩ := admitted_weak_lender_retains_once source retained
  exact ⟨rfl, strong.trans expired, weak⟩

/-- A retained catalog can answer a query for a different signed interface
after expiration.
The query acquires a weak credit for the same address while strong remains zero. -/
theorem expired_weak_query_retains_control {control : Nat} (catalog : Wire.SharedCatalog identityAt)
    (found : catalog.lookup control expected = .ok table)
    (expired : before.strong = 0) (retained : Step limit before .retainWeak after) :
    identityAt table = some expected ∧ after.strong = 0 ∧ after.weak = before.weak + 1 := by
  cases retained
  exact ⟨catalog.exactTable found, expired, by simp [State.weak, State.implicitWeak, Nat.add_right_comm]⟩

/-!
## Observing expiration after promotion

`ComArc` holds the original allocation address and selected table. Downgrade retains a weak owner of the
shared control header. Upgrade borrows that weak owner, checks for zero before
lookup, and acquires a strong count by compare-exchange when live and below
capacity. A completed promotion publishes the original address and exact table for the weak header's
declared backing. Lookup
failure releases the pending count.

```rust
let weak = owner.downgrade();
let promoted = weak.upgrade()?.expect("live owner");
drop(owner);
drop(promoted);
assert!(weak.upgrade()?.is_none());
```

[`ComArc::downgrade`](../../crates/core/src/ptr.rs),
[`ComWeak::upgrade`](../../crates/core/src/weak.rs),
[`NcSharedLifetimeState::upgrade`](../../crates/core/src/lifetime.rs).

This schedule assumes no other strong owner appears. Step 2 consists of
`.acquireForUpgrade` followed by `.lookupSucceeded`. Step 4 consists of the
last `.releaseStrong` followed by `.finishDestruction`, which removes the
implicit weak. The first example reaches step 5 with one explicit weak and
zero strong owners. The second example rules out another acquisition from
that state. The observed expiry is the Rust `Ok(None)` path. `weak` still
keeps the allocation header live until the end of the function.
-/

example : Trace 2 State.initial
    [.retainWeak, .acquireForUpgrade, .lookupSucceeded, .releaseStrong, .releaseStrong, .finishDestruction]
    ⟨0, 0, 1, .destroyed⟩ := by
  exact .cons (.retainWeak (by decide) (by decide))
    (.cons (.acquireForUpgrade (by decide) (by decide) (by decide))
      (.cons (.lookupSucceeded (by decide))
        (.cons (.releaseStrong (by decide))
          (.cons (.releaseStrong (by decide))
            (.cons (.finishDestruction rfl) (.nil _))))))

example {s : State} : ¬ Step 2 ⟨0, 0, 1, .destroyed⟩ .acquireForUpgrade s :=
  upgrade_expires_before_lookup (by decide)


/-- The same weak lender sees either a live promotion or terminal expiration,
depending on whether strong acquisition or the last ordinary release takes
effect first. If it acquires first, the pending credit survives that release. -/
theorem last_release_races_with_promotion :
    Trace 2 ⟨1, 0, 1, .live⟩
      [.acquireForUpgrade, .releaseStrong, .lookupSucceeded] ⟨1, 0, 1, .live⟩ ∧
    Trace 2 ⟨1, 0, 1, .live⟩ [.releaseStrong, .finishDestruction] ⟨0, 0, 1, .destroyed⟩ ∧
    ∀ expired, ¬ Step 2 ⟨0, 0, 1, .destroyed⟩ .acquireForUpgrade expired := by
  refine ⟨?_, ?_, fun _ => upgrade_expires_before_lookup rfl⟩
  · exact .cons (.acquireForUpgrade (by decide) (by decide) (by decide)) <|
      .cons (.releaseStrong (by decide)) <| .cons (.lookupSucceeded (by decide)) (.nil _)
  · exact .cons (.releaseStrong (by decide)) <| .cons (.finishDestruction rfl) (.nil _)

/-!
## Rolling back a failed promotion

The Rust fixture installs an explicit weak token inside the value and retains
another for inspecting the header after destruction. It exercises both a
missing interface and an incorrect signature for a supported interface.

```rust
assert_eq!(NcSharedLifetimeState::upgrade(control, &requested).unwrap_err(), expected);
assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
assert_eq!(observed.freed.load(Ordering::SeqCst), 0);
```

[`failed_promotion_rollback_destroys_the_final_owner`](../../crates/core/src/lifetime/tests.rs).

The test hook releases the published owner after acquisition and before
lookup. A rejected lookup then consumes the pending owner and starts
destruction. In the Lean trace the inner weak release occurs between
`.lookupFailed` and `.finishDestruction`. The last `.releaseWeak` models
the test dropping its external token.
-/

example : Trace 3 State.initial
    [.retainWeak, .retainWeak, .acquireForUpgrade, .releaseStrong, .lookupFailed,
      .releaseWeak, .finishDestruction, .releaseWeak]
    ⟨0, 0, 0, .destroyed⟩ := by
  refine .cons (.retainWeak (by decide) (by decide)) ?_
  refine .cons (.retainWeak (by decide) (by decide)) ?_
  refine .cons (.acquireForUpgrade (by decide) (by decide) (by decide)) ?_
  refine .cons (.releaseStrong (by decide)) ?_
  refine .cons (.lookupFailed (by decide)) ?_
  refine .cons (.releaseWeak (by decide) (Or.inr (by decide))) ?_
  refine .cons (.finishDestruction rfl) ?_
  exact .cons (.releaseWeak (by decide) (Or.inl (by simp [State.hasWeakAnchor, State.closeIfLast, State.initial, State.strong]))) (.nil _)

/-- With only one explicit weak token, that token is the caller's borrowed
`ComWeak::upgrade(&self)` anchor and cannot be released between `lookupFailed`
and `finishDestruction`. -/
example {t : State} : ¬ Step 2 ⟨0, 0, 1, .destroying true⟩ .releaseWeak t :=
  rollback_destruction_retains_weak_anchor rfl rfl

/-!
## The interval before releasing the implicit weak

After `destroy_value` returns and before `Self::weak_release` decrements,
the final strong releaser still holds the implicit weak.

```rust
unsafe { ((*header.type_info).destroy_value)(object) };
unsafe { Self::weak_release(control) };
```

A different thread with an explicit weak may clone and drop a token during
this interval. Start at strong zero with one explicit weak, pass from weak
count 2 to 3 to 2, then take the implicit decrement to 1. The last weak
decrement gives its releaser responsibility for deallocation.
[`NcSharedLifetimeState::release`](../../crates/core/src/lifetime.rs#L159),
[`NcSharedLifetimeState::weak_release`](../../crates/core/src/lifetime.rs#L299).
-/

example (limit : Nat) (room : 2 < limit) :
    let before : State := ⟨0, 0, 1, .destroying false⟩
    let cloned : State := ⟨0, 0, 2, .destroying false⟩
    let after : State := ⟨0, 0, 1, .destroyed⟩
    (before.strong, before.weak) = (0, 2) ∧
    Step limit before .retainWeak cloned ∧ cloned.weak = 3 ∧
    Step limit cloned .releaseWeak before ∧
    Step limit before .finishDestruction after ∧ (after.strong, after.weak) = (0, 1) := by
  exact ⟨rfl, .retainWeak (Or.inr (by decide)) room, rfl,
    .releaseWeak (by decide) (Or.inr (by decide)), .finishDestruction rfl, rfl⟩

/-!
## Dropping the last explicit weak in the destructor

The fixture's destructor drops the weak-to-self token and observes that the
allocation is still present before the destructor returns. In the next Lean
example the self token is the only explicit weak. The implicit weak alone
keeps the header count at one through that release.

```rust
if let Some(control) = self.self_weak.take() {
    drop(control);
    assert_eq!(self.observations.freed.load(Ordering::SeqCst), 0);
}
```

[`Value::drop`](../../crates/core/src/lifetime/tests.rs#L30),
[`final_strong_frees_after_destructor_releases_its_sole_weak`](../../crates/core/src/lifetime/tests.rs#L276).
-/

/-- Dropping the last explicit weak token during value destruction does not free
storage before the implicit weak reference is released. -/
example : Trace 2 State.initial [.retainWeak, .releaseStrong, .releaseWeak]
    ⟨0, 0, 0, .destroying false⟩ := by
  exact .cons (.retainWeak (by decide) (by decide))
    (.cons (.releaseStrong (by decide))
      (.cons (.releaseWeak (by decide) (Or.inl (by simp [State.hasWeakAnchor, State.closeIfLast, State.initial, State.strong]))) (.nil _)))

/-- `ComArc<T>` and `ComWeak<T>` require both `Send` and `Sync` on `T` for
either `Send` or `Sync`, collapsing `SendOnly` and `SyncOnly` to thread-local
owning handles while preserving `Borrow.canSend` for borrowed views. -/
def canTransferShared (mode : Borrow.Threading) : Bool :=
  mode.send && mode.sync

/-- Weakening cannot grant shared-handle transferability that the source lacked. -/
theorem canTransferShared_weakens {source target : Borrow.Threading}
    (bounded : source.WeakensTo target) (allowed : canTransferShared target = true) :
    canTransferShared source = true := by
  simp [canTransferShared] at allowed ⊢
  exact ⟨bounded.1 allowed.1, bounded.2 allowed.2⟩

/-- A transferable shared handle's trait bits also satisfy `Borrow.canSend` for
an independently lawful borrowed worker loan. -/
theorem canTransferShared_implies_canSend {mode : Borrow.Threading}
    (allowed : canTransferShared mode = true) (access : Borrow.Access) :
    Borrow.canSend mode access = true := by
  cases access <;> simp [canTransferShared, Borrow.canSend] at allowed ⊢
  · exact allowed.2
  · exact allowed.1

private def sharedMode : Borrow.Threading := ⟨true, true⟩
private def sendOnlyMode : Borrow.Threading := ⟨true, false⟩
private def syncOnlyMode : Borrow.Threading := ⟨false, true⟩
private def localMode : Borrow.Threading := ⟨false, false⟩

/-!
## Selecting a Local owner from a Shared owner

The selected interface must require a subset of the source interface's signed
permissions. The original reference remains Shared. The selected reference
owns the same allocation and has the Local interface's Rust thread bounds.
Shared owning handles (`ComArc` and `ComWeak`) require both `Send` and `Sync`
to move or share across threads (`canTransferShared`), whereas a borrowed view
(`ComArc::as_com_ref`) uses `Borrow.canSend` and therefore still allows a
`SyncOnly` shared reference on a worker.

```rust
let owner = ComArc::<ISharedAbi>::new(SharedProvider::new());
let local: ComArc<IUnknown> = owner.query()?;
assert!(local.as_com_ref().same_object(owner.as_com_ref()));
drop(local);
let worker = std::thread::spawn(move || owner.value());
assert_eq!(worker.join().unwrap()?, 42);
```

[`ComArc::query`](../../crates/core/src/ptr.rs) requires this signed bound at compile time. The [signed provider tests](../../tests/com/integration-tests/provider_threading.rs)
check the permitted access modes, and [shared lifetime tests](../../crates/core/src/lifetime/tests.rs)
check final cleanup on an allowed worker.
The count example assumes a conforming successful query on shared-header
storage. It increases the allocation-wide strong count by one while the original
owner stays unchanged.
-/

example : sharedMode.WeakensTo localMode := by
  simp [Borrow.Threading.WeakensTo, sharedMode, localMode]

example : ¬ localMode.WeakensTo sharedMode := by
  simp [Borrow.Threading.WeakensTo, sharedMode, localMode]

example : canTransferShared sharedMode = true ∧
    canTransferShared sendOnlyMode = false ∧
    canTransferShared syncOnlyMode = false ∧
    canTransferShared localMode = false := ⟨rfl, rfl, rfl, rfl⟩

example : Borrow.canSend syncOnlyMode .shared = true := rfl

example : ¬ syncOnlyMode.WeakensTo sendOnlyMode ∧ ¬ sendOnlyMode.WeakensTo syncOnlyMode := by
  simp [Borrow.Threading.WeakensTo, syncOnlyMode, sendOnlyMode]

example : Trace 2 State.initial [.retainStrong, .releaseStrong] State.initial := by
  exact .cons (.retainStrong (by decide) (by decide)) (.cons (.releaseStrong (by decide)) (.nil _))

/-!
## Selecting an interface on an expired weak token

`ComWeak::query` reuses the source identity on full signed equality. Other
queries check the catalog retained by the source weak. A successful
`weak_retain` maps to `Step.retainWeak` even at strong zero. The returned token
holds the same control address and
one separate count. The source and selected types can both observe expiration.
Assume that the source was issued for a Shared interface and the target is
its allocation's canonical Local IUnknown. The same weakening premise
used for strong selection applies.

```rust
let source = owner.downgrade();
drop(owner); // Assume this was the last strong owner.
let selected: ComWeak<IUnknown> = source.query()?;
assert!(source.same_object(&selected));
assert!(selected.upgrade()?.is_none());
drop((source, selected));
```

[`ComWeak::query`](../../crates/core/src/weak.rs),
[`expired_query_retains_a_second_weak_owner`](../../crates/core/src/lifetime/tests.rs)
and [the signed worker promotion test](../../tests/com/integration-tests/provider_state.rs#L109)
check the actual token and returned interface. Consuming `into_unknown`
moves a weak token to the Local type without an extra count. This query
trace instead keeps the original token and obtains another reference.

The trace starts after the value is destroyed with one explicit weak
remaining. It retains a second and releases both in order. On the last
decrement the Rust test observes allocator-local deallocation.
-/

example : Trace 2 ⟨0, 0, 1, .destroyed⟩ [.retainWeak, .releaseWeak, .releaseWeak]
    ⟨0, 0, 0, .destroyed⟩ := by
  exact .cons (.retainWeak (Or.inr (by decide)) (by decide))
    (.cons (.releaseWeak (by decide) (Or.inl (by simp [State.hasWeakAnchor])))
      (.cons (.releaseWeak (by decide) (Or.inl (by simp [State.hasWeakAnchor]))) (.nil _)))

/-!
## Checking the count limit

The common header allows the final increment. In
`shared_retain_and_promotion_can_take_the_last_count`, a genuine allocation
has a live weak token for promotion. The test uses synthetic strong counts
under exclusive test control. It restores the real count before teardown.

```rust
assert!(acquired, "{operation}");
assert_eq!(full, limit, "{operation}");
assert_eq!(after_release, Some(limit - 1), "{operation}");
```

[`shared_retain_and_promotion_can_take_the_last_count`](../../crates/core/src/lifetime/tests.rs).

At limit two, ordinary retain and promotion can both reach strong two and
release the acquired owner back to strong one. Promotion holds a pending
count until exact lookup hands off the acquired owner.
-/

example :
    let before : State := ⟨1, 0, 1, .live⟩
    let full : State := ⟨2, 0, 1, .live⟩
    Step 2 before .retainStrong full ∧
      Trace 2 before [.acquireForUpgrade, .lookupSucceeded] full ∧
      Step 2 full .releaseStrong before ∧
      full.strong = 2 ∧ before.strong = 1 := by
  exact ⟨.retainStrong (by decide) (by decide),
    .cons (.acquireForUpgrade (by decide) (by decide) (by decide))
      (.cons (.lookupSucceeded (by decide)) (.nil _)),
    .releaseStrong (by decide), rfl, rfl⟩

/-!
[`shared_counter_exhaustion_cannot_unwind_to_its_caller`](../../crates/core/src/lifetime/tests.rs)
checks strong retention, weak clone and weak promotion in separate children.
The strong child calls `NcSharedLifetimeState::retain` at capacity.
The weak children exercise `ComWeak::clone` and `ComWeak::upgrade`. The fixture
uses a sentinel exit if an operation returns or a weak operation unwinds.
The parent requires the exhaustion diagnostic and checks for abort on Unix.
[`counter_exhausted`](../../crates/core/src/lifetime.rs) supplies the diagnostic
at the non-unwinding boundary.

`upgrade_at_capacity` excludes a successful Lean acquisition at the bound.
The Rust test below exercises the same `retain` arithmetic used by
`weak_retain`. Rust uses `isize::MAX`. The Lean example instantiates the bound
at two, with one explicit weak plus the implicit weak. The failed increment
leaves those counts unchanged. The real `weak_retain` entry treats exhaustion
as a fatal error.

```rust
let count = AtomicUsize::new(isize::MAX as usize);
assert_eq!(retain(&count), None);
assert_eq!(retain(&AtomicUsize::new(0)), None);
assert_eq!(count.load(Ordering::Relaxed), isize::MAX as usize);
```

[`count_exhaustion_never_wraps_or_changes_the_counter`](../../crates/core/src/lifetime/tests.rs).
-/

example {s : State} : ¬ Step 2 ⟨1, 0, 1, .live⟩ .retainWeak s := by
  intro transition
  cases transition with
  | retainWeak _ room => exact (by decide : ¬ 2 < 2) room

end ComProof.Shared
