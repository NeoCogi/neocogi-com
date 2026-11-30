import ComProof.Shared
import ComProof.Output

/-!
# Shared custody at one allocation

The native producer declares a transferred credit or a held weak token and
supplies matching backing. This module composes the checked wire decision
with the existing local count transition. A symbolic key denotes one canonical
object or control word for the modeled lifetime, including retained expired
storage. The shared header remains the same when another image operates on it.
The frame describes a count step, before any separate destructor side effects.
-/

namespace ComProof.SharedCustody

/-- Snapshots indexed by the canonical allocation word. -/
abbrev World := Nat → Shared.State

/-- One existing count step at its canonical key. -/
structure StepAt (limit key : Nat) (action : Shared.Action) (before after : World) : Prop where
  /-- The shared engine determines the selected allocation's count effect. -/
  localStep : Shared.Step limit (before key) action (after key)
  /-- This count step affects only the selected key. -/
  frame : ∀ other, other ≠ key → after other = before other

/-- Replace the selected allocation snapshot. -/
def update (before : World) (key : Nat) (next : Shared.State) : World :=
  fun other => if other = key then next else before other

/-- Embed a lawful local event and retain all other snapshots. -/
theorem StepAt.ofLocal (step : Shared.Step limit (before key) action next) :
    StepAt limit key action before (update before key next) := by
  refine ⟨?_, ?_⟩
  · simpa [update] using step
  · intro other different
    simp [update, different]

/-- The frame lifts local validity preservation pointwise. -/
theorem StepAt.preserves (step : StepAt limit key action before after)
    (valid : ∀ object, Shared.Valid limit (before object)) : ∀ object, Shared.Valid limit (after object) := by
  intro object
  by_cases same : object = key
  · subst object
    exact Shared.step_valid step.localStep (valid key)
  · rw [step.frame object same]
    exact valid object

private theorem local_release_decrements (step : Shared.Step limit before .releaseStrong after) :
    after.strong + 1 = before.strong := by
  cases step with
  | releaseStrong owner =>
    rw [Shared.State.strong_closeIfLast]
    unfold Shared.State.strong
    simp only
    omega

/-- A release consumes one strong credit at the selected allocation. -/
theorem StepAt.release_decrements (step : StepAt limit key .releaseStrong before after) :
    (after key).strong + 1 = (before key).strong :=
  local_release_decrements step.localStep

/-- The declaration and reported outputs of one checked strong-result call. -/
structure SharedCall where
  /-- Exact identity lookup for readable table prefixes. -/
  identityAt : Nat → Option Wire.Identity
  /-- The result slot's exact interface. -/
  expected : Wire.Identity
  /-- Whether the result slot permits canonical absence. -/
  optional : Bool
  /-- Returned native status, checked before using the reported record. -/
  status : Wire.NativeStatus
  /-- Words supplied for the declared result. -/
  raw : Wire.RawPair
  /-- Output prefixes in caller validation order. -/
  prefixes : List Output.Prefix
  /-- Ownership premise supplied by this call's declared producer. A valid
  transfer accounts for an existing credit in the selected allocation's
  snapshot, before the caller adopts it. -/
  transfers : Wire.PresentPair → Shared.State → Prop

/-- Keep the actual wire adoption and grouped completion as the decision. -/
def SharedCall.completion (call : SharedCall) : Output.Completion :=
  Output.complete (Wire.completeSharedResult call.identityAt call.expected
    call.optional call.status call.raw) call.prefixes

/-- Custody is established by a positive status, complete record and the
producer's transferred-credit and common-backing premises. An arithmetic
owner count alone cannot construct this witness. -/
structure TransferReady (call : SharedCall) (commonBacking : Nat → Prop)
    (original : Wire.PresentPair) (before : World) : Prop where
  /-- The status authorizes inspection of the result. -/
  success : call.status = .success
  /-- Admission binds the original pair to the invocation's reported words. -/
  admitted : call.raw.admitRequired = .ok original
  /-- This invocation transfers its already-counted credit. -/
  credit : call.transfers original (before original.objectWord)
  /-- The selected snapshot includes an ordinary owner for the incoming credit. -/
  counted : 0 < (before original.objectWord).owners
  /-- The producer supplies a genuine shared header at the original address. -/
  backing : commonBacking original.objectWord

/-- Stages of a single result transfer in the caller. -/
inductive Settlement where
  | inFlight
  | published
  | released
  deriving DecidableEq, Repr

/-- Factory admission carries the original typed view and that invocation's
genuine transfer into erased completion. -/
structure FactoryOwnerReady (call : SharedCall) (commonBacking : Nat → Prop)
    (original : Wire.PresentPair) (before : World) : Prop where
  /-- The producer supplies a declared and counted transfer at this pair. -/
  transfer : TransferReady call commonBacking original before
  /-- Factory completion has checked the exact incoming signed view. -/
  exactIdentity : call.identityAt original.tableWord = some call.expected

/-- Carry exact factory completion and the original transfer into selection. -/
theorem FactoryOwnerReady.ofCompletion
    (ready : TransferReady call commonBacking original before)
    (accepted : Wire.completeFactory call.identityAt call.expected (.ok call.raw) =
      .accepted (some (.owned (.shared original)))) :
    FactoryOwnerReady call commonBacking original before :=
  ⟨ready, (Wire.accepted_factory_forward_preserves_record accepted).2.1⟩

/-- Erased completion selects directly from the admitted pair. It may change
the table while keeping the credit and allocation fixed. Failure consumes
that same credit through the common header. -/
inductive FactoryProjectionStep (call : SharedCall) (commonBacking : Nat → Prop)
    (catalog : Wire.SharedCatalog call.identityAt) (expected : Wire.Identity) (limit : Nat)
    (original : Wire.PresentPair) (before : World) : Settlement → Settlement → World → Prop where
  | publish (ready : FactoryOwnerReady call commonBacking original before)
      (chosen : Wire.selectSharedView call.identityAt catalog expected original = .ok selected) :
      FactoryProjectionStep call commonBacking catalog expected limit original before .inFlight .published before
  | reject (ready : FactoryOwnerReady call commonBacking original before)
      (failed : Wire.selectSharedView call.identityAt catalog expected original = .error error)
      (release : StepAt limit original.objectWord .releaseStrong before after) :
      FactoryProjectionStep call commonBacking catalog expected limit original before .inFlight .released after

/-- The erased projection settles the admitted credit at its original
allocation. The atomic release frame ends before destructor effects. -/
theorem settle_erased_factory_projection
    (ready : FactoryOwnerReady call commonBacking original before)
    (catalog : Wire.SharedCatalog call.identityAt) (expected : Wire.Identity) :
    ∃ endPhase after, FactoryProjectionStep call commonBacking catalog expected limit original before
        .inFlight endPhase after ∧
      match endPhase with
      | .inFlight => False
      | .published => after = before
      | .released => (after original.objectWord).strong + 1 = (before original.objectWord).strong ∧
          ∀ other, other ≠ original.objectWord → after other = before other := by
  cases choice : Wire.selectSharedView call.identityAt catalog expected original with
  | ok => exact ⟨.published, before, .publish ready choice, rfl⟩
  | error =>
    let release := StepAt.ofLocal (Shared.Step.releaseStrong (limit := limit) ready.transfer.counted)
    exact ⟨.released, _, .reject ready choice release, release.release_decrements, release.frame⟩

/-- The erased projection's final stages cannot consume its credit again. -/
theorem no_repeat_factory_projection (ended : start ≠ .inFlight) :
    ¬ FactoryProjectionStep call commonBacking catalog expected limit original before start next after := by
  intro step
  cases step <;> exact ended rfl

/-- The caller settles one incoming credit. Both outcomes are terminal for
this invocation and derive the outcome from the actual completion rule. -/
inductive TransferStep (call : SharedCall) (commonBacking : Nat → Prop)
    (limit : Nat) (original : Wire.PresentPair) : Settlement → World → Settlement → World → Prop where
  | publish (ready : TransferReady call commonBacking original before)
      (completed : call.completion = .success (some (.owned (.shared original))) counts) :
      TransferStep call commonBacking limit original .inFlight before .published before
  | reject (ready : TransferReady call commonBacking original before)
      (completed : call.completion = .failure error (some (.shared original)))
      (step : StepAt limit original.objectWord .releaseStrong before after) :
      TransferStep call commonBacking limit original .inFlight before .released after

/-- A failure with the original cleanup token discharges the declared credit
already counted in the selected allocation. -/
theorem settle_rejected_transfer (ready : TransferReady call commonBacking original before)
    (failed : call.completion = .failure error (some (.shared original))) :
    ∃ after, TransferStep call commonBacking limit original .inFlight before .released after :=
  ⟨_, .reject ready failed (StepAt.ofLocal (.releaseStrong ready.counted))⟩

/-- A late buffer error leaves only the original record's cleanup obligation.
This connects the existing output theorem to an allocation-specific release. -/
theorem settle_late_output (ready : TransferReady call commonBacking original before)
    (exactId : Wire.checkPresent call.identityAt call.expected original = .ok ())
    (validEarlier : ∀ buffer ∈ earlier, buffer.Valid)
    (badCheck : Output.acquirePrefix bad = .error error)
    (prefixes : call.prefixes = earlier ++ bad :: later) :
    ∃ after, TransferStep call commonBacking limit original .inFlight before .released after := by
  have failed : call.completion = .failure error (some (.shared original)) := by
    rw [SharedCall.completion, ready.success, Wire.complete_admitted_shared_result _ ready.admitted, prefixes]
    exact Output.late_output_owes_original_shared_release original exactId validEarlier badCheck later
  exact settle_rejected_transfer ready failed

/-- Releasing this result decrements one credit on its own key and frames
all other allocation states for this count transition. -/
theorem TransferStep.released_effect (settled : TransferStep call commonBacking limit original start before .released after) :
    (after original.objectWord).strong + 1 = (before original.objectWord).strong ∧
      ∀ other, other ≠ original.objectWord → after other = before other := by
  cases settled with
  | reject _ _ step => exact ⟨step.release_decrements, step.frame⟩

/-- No later settlement can consume the same transfer after either outcome. -/
theorem no_repeat_settlement (ended : start ≠ .inFlight) :
    ¬ TransferStep call commonBacking limit original start before next after := by
  intro step
  cases step <;> exact ended rfl

/-- Publication moves the original credit without adding a count. -/
theorem TransferStep.published_keeps_counts
    (settled : TransferStep call commonBacking limit original start before .published after) : after = before := by
  cases settled
  rfl

/-- Calls without successful complete transfers cannot settle a strong credit. -/
theorem no_untransferred_settlement (noCredit : ¬ TransferReady call commonBacking original before) :
    ¬ TransferStep call commonBacking limit original start before next after := by
  intro step
  cases step with
  | publish ready _ => exact noCredit ready
  | reject ready _ _ => exact noCredit ready

/-- A control address and its modeled allocation lifetime. The epoch is ghost
state distinguishing later storage at a reused address. -/
structure AllocationLifetime where
  control : Nat
  epoch : Nat
  deriving DecidableEq, Repr

/-- One invocation's retained control and exact signed request. -/
structure WeakAttempt where
  invocation : Nat
  lifetime : AllocationLifetime
  expected : Wire.Identity
  deriving DecidableEq, Repr

abbrev PromotionKey := AllocationLifetime × Nat

def WeakAttempt.key (attempt : WeakAttempt) : PromotionKey :=
  (attempt.lifetime, attempt.invocation)

def WeakAttempt.control (attempt : WeakAttempt) : Nat := attempt.lifetime.control

/-- A successful acquisition records which request owns the pending credit.
Settlement removes that credit and keeps a terminal marker for replay safety. -/
inductive PromotionSlot where
  | unused
  | pending (expected : Wire.Identity)
  | settled
  deriving DecidableEq, Repr

abbrev PromotionLedger := PromotionKey → PromotionSlot

/-- The ledger is a proof history over the same numeric runtime counters. -/
structure PromotionState where
  counts : World
  ledger : PromotionLedger

/-- Replace one invocation's ledger entry around one atomic count event. -/
def recordSlot (ledger : PromotionLedger) (key : PromotionKey) (slot : PromotionSlot) :
    PromotionLedger :=
  fun other => if other = key then slot else ledger other

@[simp] theorem recordSlot_self (ledger : PromotionLedger) (key : PromotionKey) (slot : PromotionSlot) :
    recordSlot ledger key slot key = slot := by
  simp [recordSlot]

theorem recordSlot_other (ledger : PromotionLedger) (slot : PromotionSlot) (different : other ≠ key) :
    recordSlot ledger key slot other = ledger other := by
  simp [recordSlot, different]

/-- Each attempted promotion has a real weak lender for the named lifetime.
Two simultaneous invocations can borrow the same explicit weak token. The
provider supplies its immutable catalog and genuine shared header. -/
structure WeakContext where
  lends : WeakAttempt → Prop
  commonBacking : AllocationLifetime → Prop
  identityAt : Nat → Option Wire.Identity
  catalog : Wire.SharedCatalog identityAt

/-- A successful CAS can create a pending entry only for a fresh invocation.
The arithmetic step and entry creation occur together in the model. -/
structure PromotionAcquired (context : WeakContext) (limit : Nat)
    (attempt : WeakAttempt) (before after : PromotionState) : Prop where
  held : context.lends attempt
  backing : context.commonBacking attempt.lifetime
  fresh : before.ledger attempt.key = .unused
  step : StepAt limit attempt.control .acquireForUpgrade before.counts after.counts
  recorded : after.ledger = recordSlot before.ledger attempt.key (.pending attempt.expected)

/-- Lookup uses the exact requested interface and can publish or roll back. -/
inductive PromotionResult where
  | published (owner : Wire.PresentPair)
  | rejected (error : Wire.Error)

/-- Only a pending entry for this invocation and request grants a lookup.
Handoff and rollback both consume that entry and mark the invocation settled. -/
inductive FinishPromotion (context : WeakContext) (limit : Nat)
    (attempt : WeakAttempt) (before : PromotionState) : PromotionResult → PromotionState → Prop where
  | handoff
      (held : context.lends attempt)
      (pending : before.ledger attempt.key = .pending attempt.expected)
      (found : context.catalog.lookup attempt.control attempt.expected = .ok table)
      (step : StepAt limit attempt.control .lookupSucceeded before.counts after.counts)
      (recorded : after.ledger = recordSlot before.ledger attempt.key .settled) :
      FinishPromotion context limit attempt before (.published ⟨attempt.control, table⟩) after
  | rollback
      (held : context.lends attempt)
      (pending : before.ledger attempt.key = .pending attempt.expected)
      (failed : context.catalog.lookup attempt.control attempt.expected = .error error)
      (step : StepAt limit attempt.control .lookupFailed before.counts after.counts)
      (recorded : after.ledger = recordSlot before.ledger attempt.key .settled) :
      FinishPromotion context limit attempt before (.rejected error) after

/-- An ordinary owner release changes only its count. No pending entry is
owned by that ordinary owner, including when it releases on the same control. -/
structure ReleaseDuringPromotion (limit control : Nat) (before after : PromotionState) : Prop where
  step : StepAt limit control .releaseStrong before.counts after.counts
  ledgerUnchanged : after.ledger = before.ledger

theorem expired_cannot_acquire (zero : (before.counts attempt.control).strong = 0) :
    ¬ PromotionAcquired context limit attempt before after :=
  fun acquired => Shared.upgrade_expires_before_lookup zero acquired.step.localStep

theorem PromotionAcquired.creates_entry
    (acquired : PromotionAcquired context limit attempt before after) :
    after.ledger attempt.key = .pending attempt.expected := by
  rw [acquired.recorded, recordSlot_self]

private theorem acquisition_keeps_weak (step : Shared.Step limit before .acquireForUpgrade after) :
    after.weak = before.weak := by
  cases step
  rfl

private theorem handoff_keeps_weak (step : Shared.Step limit before .lookupSucceeded after) :
    after.weak = before.weak := by
  cases step
  rfl

theorem PromotionAcquired.counts (acquired : PromotionAcquired context limit attempt before after) :
    (after.counts attempt.control).strong = (before.counts attempt.control).strong + 1 ∧
      (after.counts attempt.control).weak = (before.counts attempt.control).weak :=
  ⟨(Shared.acquisition_adds_pending_owner acquired.step.localStep).2.1,
    acquisition_keeps_weak acquired.step.localStep⟩

theorem FinishPromotion.pending_entry
    (finished : FinishPromotion context limit attempt before result after) :
    before.ledger attempt.key = .pending attempt.expected := by
  cases finished with
  | handoff _ pending | rollback _ pending => exact pending

theorem FinishPromotion.consumes_entry
    (finished : FinishPromotion context limit attempt before result after) :
    after.ledger = recordSlot before.ledger attempt.key .settled := by
  cases finished with
  | handoff _ _ _ _ recorded | rollback _ _ _ _ recorded => exact recorded

theorem FinishPromotion.settled_entry
    (finished : FinishPromotion context limit attempt before result after) :
    after.ledger attempt.key = .settled := by
  rw [finished.consumes_entry, recordSlot_self]

/-- Completing another invocation preserves this invocation's ledger slot,
even when both invocations refer to the same control. -/
theorem FinishPromotion.frames_entry
    (finished : FinishPromotion context limit attempt before result after)
    (different : other ≠ attempt.key) : after.ledger other = before.ledger other := by
  rw [finished.consumes_entry, recordSlot_other _ _ different]

/-- An unused invocation at a terminal strong count has neither a CAS nor a
lookup authorized by a pending ledger entry. -/
theorem expired_cannot_negotiate (zero : (before.counts attempt.control).strong = 0)
    (fresh : before.ledger attempt.key = .unused) :
    (¬ PromotionAcquired context limit attempt before acquired) ∧
      ¬ FinishPromotion context limit attempt before result after := by
  refine ⟨expired_cannot_acquire zero, ?_⟩
  intro finished
  have pending := finished.pending_entry
  rw [fresh] at pending
  cases pending

/-- A settled call cannot retry acquisition or consume a different pending
strong count, even if the numerical snapshot has returned to an old value. -/
theorem settled_cannot_replay (settled : before.ledger attempt.key = .settled) :
    (¬ PromotionAcquired context limit attempt before acquired) ∧
      ¬ FinishPromotion context limit attempt before result finished := by
  constructor
  · intro replay
    have fresh := replay.fresh
    rw [settled] at fresh
    cases fresh
  · intro replay
    have pending := replay.pending_entry
    rw [settled] at pending
    cases pending

/-- Publication uses the original control and exact catalog entry. The
acquired credit becomes an ordinary owner while the weak count is unchanged. -/
theorem FinishPromotion.handoff_effect
    (finished : FinishPromotion context limit attempt before (.published owner) after) :
    owner.objectWord = attempt.control ∧
      context.identityAt owner.tableWord = some attempt.expected ∧
      (after.counts attempt.control).strong = (before.counts attempt.control).strong ∧
      (after.counts attempt.control).weak = (before.counts attempt.control).weak ∧
      ∀ other, other ≠ attempt.control → after.counts other = before.counts other := by
  cases finished with
  | handoff _ _ found step _ =>
    exact ⟨rfl, context.catalog.exactTable found,
      (Shared.successful_lookup_transfers_acquired_owner step.localStep).2,
      handoff_keeps_weak step.localStep, step.frame⟩

/-- Rollback decrements one count on the acquired control. If it is final,
the shared engine starts destruction under the caller's borrowed anchor. -/
theorem FinishPromotion.rollback_effect
    (finished : FinishPromotion context limit attempt before (.rejected error) after) :
    (after.counts attempt.control).strong + 1 = (before.counts attempt.control).strong ∧
      ((after.counts attempt.control).strong = 0 →
        (after.counts attempt.control).phase = .destroying true) ∧
      ∀ other, other ≠ attempt.control → after.counts other = before.counts other := by
  cases finished with
  | rollback _ _ _ step _ =>
    have outcome := Shared.failed_lookup_releases_acquired_owner step.localStep
    exact ⟨outcome.2.1, outcome.2.2, step.frame⟩

/-- Final rollback keeps the sole borrowed weak token through destruction. -/
theorem FinishPromotion.rollback_retains_weak_anchor
    (finished : FinishPromotion context limit attempt before (.rejected error) after)
    (zero : (after.counts attempt.control).strong = 0) (sole : (after.counts attempt.control).weakOwners = 1) :
    ¬ StepAt limit attempt.control .releaseWeak after.counts next :=
  fun released => Shared.rollback_destruction_retains_weak_anchor
    (finished.rollback_effect.2.1 zero) sole released.localStep

/-- Interleavings relevant to promotion attribution. Each step embeds the
existing count model and states its entire ledger effect. -/
inductive PromotionStep (context : WeakContext) (limit : Nat) : PromotionState → PromotionState → Prop where
  | acquire (acquired : PromotionAcquired context limit attempt before after) :
      PromotionStep context limit before after
  | release {control : Nat} (released : ReleaseDuringPromotion limit control before after) :
      PromotionStep context limit before after
  | finish (finished : FinishPromotion context limit attempt before result after) :
      PromotionStep context limit before after

/-- Finite interleaving of promotion and ordinary release events. -/
inductive PromotionTrace (context : WeakContext) (limit : Nat) : PromotionState → PromotionState → Prop where
  | nil : PromotionTrace context limit state state
  | append (trace : PromotionTrace context limit start before) (step : PromotionStep context limit before after) :
      PromotionTrace context limit start after

private theorem settled_update (previous : ledger key = .settled) :
    recordSlot ledger changed .settled key = .settled := by
  by_cases same : key = changed
  · simp [same]
  · rw [recordSlot_other _ _ same, previous]

/-- Settlement is terminal through all subsequent steps at any invocation or
allocation. In particular a new CAS cannot reuse an old invocation ID for the
same lifetime even when count snapshots coincide. -/
theorem PromotionStep.keeps_settled (step : PromotionStep context limit before after)
    (settled : before.ledger key = .settled) : after.ledger key = .settled := by
  cases step with
  | acquire acquired =>
    rw [acquired.recorded]
    apply Eq.trans (recordSlot_other _ _ ?_) settled
    intro same
    rw [same, acquired.fresh] at settled
    cases settled
  | release released => rw [released.ledgerUnchanged, settled]
  | finish finished => rw [finished.consumes_entry]; exact settled_update settled

theorem PromotionTrace.keeps_settled (trace : PromotionTrace context limit start after)
    (settled : start.ledger key = .settled) : after.ledger key = .settled := by
  induction trace with
  | nil => exact settled
  | append _ step induction => exact step.keeps_settled induction

private theorem pending_after_settle
    (entry : recordSlot ledger changed .settled key = .pending expected) :
    ledger key = .pending expected := by
  by_cases same : key = changed
  · rw [same, recordSlot_self] at entry
    cases entry
  · rwa [recordSlot_other _ _ same] at entry

private theorem PromotionStep.pending_origin
    (step : PromotionStep context limit before after)
    (entry : after.ledger attempt.key = .pending attempt.expected) :
    before.ledger attempt.key = .pending attempt.expected ∨
      PromotionAcquired context limit attempt before after := by
  cases step with
  | @acquire issued _ _ acquired =>
    by_cases same : attempt.key = issued.key
    · have request := entry
      rw [same, acquired.creates_entry] at request
      have ids := congrArg Prod.snd same
      have lifetimes := congrArg Prod.fst same
      have expected := PromotionSlot.pending.inj request
      have equal : attempt = issued := by
        cases attempt
        cases issued
        simp_all [WeakAttempt.key]
      exact Or.inr (equal ▸ acquired)
    · exact Or.inl (by simpa [acquired.recorded, recordSlot_other _ _ same] using entry)
  | release released =>
    rw [released.ledgerUnchanged] at entry
    exact Or.inl entry
  | finish finished =>
    rw [finished.consumes_entry] at entry
    exact Or.inl (pending_after_settle entry)

/-- With a fresh initial ledger entry, a pending credit in a reachable state
comes from an acquisition by this exact lifetime, invocation, and request. -/
theorem PromotionTrace.pending_from_acquisition
    (trace : PromotionTrace context limit start current)
    (fresh : start.ledger attempt.key = .unused)
    (entry : current.ledger attempt.key = .pending attempt.expected) :
    ∃ before acquired, PromotionTrace context limit start before ∧
      PromotionAcquired context limit attempt before acquired ∧
      PromotionTrace context limit acquired current := by
  induction trace with
  | nil => rw [fresh] at entry; cases entry
  | append trace step induction =>
    rcases step.pending_origin entry with previous | acquired
    · obtain ⟨origin, pending, head, cas, tail⟩ := induction previous
      exact ⟨origin, pending, head, cas, .append tail step⟩
    · exact ⟨_, _, trace, acquired, .nil⟩

/-- Each completion in a trace from a fresh entry has its own actual CAS. -/
theorem FinishPromotion.from_acquisition
    (finished : FinishPromotion context limit attempt current result after)
    (trace : PromotionTrace context limit start current)
    (fresh : start.ledger attempt.key = .unused) :
    ∃ before acquired, PromotionTrace context limit start before ∧
      PromotionAcquired context limit attempt before acquired ∧
      PromotionTrace context limit acquired current :=
  trace.pending_from_acquisition fresh finished.pending_entry

/-- Completion remains single use after any number of intervening events. -/
theorem FinishPromotion.no_replay
    (finished : FinishPromotion context limit attempt before result after)
    (later : PromotionTrace context limit after current) :
    (¬ PromotionAcquired context limit attempt current acquired) ∧
      ¬ FinishPromotion context limit attempt current replay next :=
  settled_cannot_replay (later.keeps_settled finished.settled_entry)

/-!
## Two allocations that share a method table

The examples use keys 7 and 8. Both use the same table. The canonical object
or control word distinguishes the allocations. The native
[generated release fixture](../../tests/com/integration-tests/borrowed_calls.rs)
checks reference balance at the declared allocation.
-/

private def identity : Wire.Identity := ⟨1, 2⟩
private def tableIdentity (table : Nat) : Option Wire.Identity :=
  if table = 10 then some identity else none
private def original : Wire.PresentPair := ⟨7, 10⟩
private def sharedBacking (key : Nat) : Prop := key = 7 ∨ key = 8
private def shortPrefix : Output.Prefix := ⟨2, 1, fun _ => .ok ()⟩
private def badPrefix : Output.Prefix := ⟨2, 1, fun _ => .error 7⟩
private def call : SharedCall :=
  ⟨tableIdentity, identity, false, .success, original.toRaw, [shortPrefix, badPrefix],
    fun record _ => record = original⟩

/-- The second allocation may hold its own pending promotion concurrently. -/
private def world (owners : Nat) : World :=
  fun key => if key = 7 then ⟨owners, 0, 1, .live⟩ else
    if key = 8 then ⟨1, 1, 1, .live⟩ else Shared.State.initial

private theorem ready (nonzero : 0 < owners) : TransferReady call sharedBacking original (world owners) :=
  ⟨rfl, rfl, rfl, nonzero, Or.inl rfl⟩

private def expiredWorld : World := update (world 1) 7 ⟨0, 0, 1, .destroyed⟩
private def lastRelease : World := update (world 1) 7 ⟨0, 0, 1, .destroying false⟩

example : TransferStep call sharedBacking 4 original .inFlight (world 1) .released lastRelease ∧
    (lastRelease 7).phase = .destroying false ∧ lastRelease 8 = world 1 8 := by
  have admitted := ready (owners := 1) (by decide)
  exact ⟨.reject admitted rfl (StepAt.ofLocal (.releaseStrong admitted.counted)), rfl, rfl⟩

/-- Genuine backing and a positive count on key 8 do not license releasing it. -/
example (settled : TransferStep call sharedBacking 4 original .inFlight (world 1) .released after) :
    ¬ StepAt 4 8 .releaseStrong (world 1) after := by
  intro wrongKey
  have framed := settled.released_effect.2 8 (by decide)
  have decrease := wrongKey.release_decrements
  rw [framed] at decrease
  omega

private def stillOwned : World := update (world 2) 7 ⟨1, 0, 1, .live⟩

example : TransferStep call sharedBacking 4 original .inFlight (world 2) .released stillOwned ∧
    (stillOwned 7).owners = 1 ∧
    ∀ after, ¬ TransferStep call sharedBacking 4 original .released stillOwned .released after := by
  have admitted := ready (owners := 2) (by decide)
  exact ⟨.reject admitted rfl (StepAt.ofLocal (.releaseStrong admitted.counted)), rfl,
    fun _ => no_repeat_settlement (by decide)⟩

private def successfulCall : SharedCall := { call with prefixes := [shortPrefix] }

example : TransferStep successfulCall sharedBacking 4 original .inFlight (world 1) .published (world 1) := by
  have admitted := ready (owners := 1) (by decide)
  exact .publish ⟨admitted.success, admitted.admitted, admitted.credit, admitted.counted, admitted.backing⟩ rfl

/-- Even an exact successful result and a producer declaration cannot
publish a strong owner in a snapshot with no ordinary credit. -/
example : ¬ TransferStep successfulCall sharedBacking 4 original .inFlight expiredWorld .published expiredWorld := by
  apply no_untransferred_settlement
  intro admitted
  have owner := admitted.counted
  change 0 < 0 at owner
  omega

example : ¬ TransferReady { successfulCall with transfers := fun _ _ => False } sharedBacking original (world 1) :=
  fun admitted => admitted.credit

private def wrongIdentityCall : SharedCall := { call with expected := ⟨3, 2⟩ }

example : wrongIdentityCall.completion = .failure (.result .wrongIdentity) (some (.shared original)) ∧
    TransferStep wrongIdentityCall sharedBacking 4 original .inFlight (world 1) .released lastRelease := by
  have admitted := ready (owners := 1) (by decide)
  exact ⟨rfl, .reject ⟨admitted.success, admitted.admitted, admitted.credit, admitted.counted, admitted.backing⟩ rfl
    (StepAt.ofLocal (.releaseStrong admitted.counted))⟩

private def failedCall : SharedCall := { call with status := .failure 5 }
private def incompleteCall : SharedCall := { call with raw := { call.raw with tableWord := none } }
private def absentCall : SharedCall := { call with optional := true, raw := Wire.RawPair.null, prefixes := [] }

example : failedCall.completion = .failure (.result (.native 5)) none ∧
    incompleteCall.completion = .failure (.result .malformedPair) none ∧ absentCall.completion = .success none [] :=
  ⟨rfl, rfl, rfl⟩

example : ¬ TransferReady failedCall sharedBacking original before := fun admitted => by cases admitted.success
example : ¬ TransferReady incompleteCall sharedBacking original before := fun ready => by cases ready.admitted
example : ¬ TransferReady absentCall sharedBacking original before := fun ready => by cases ready.admitted

/-!
## Interleaved promotions borrowing one weak token

The native [cross-image fixture](../../tests/com/integration-tests/plugin_abi_generation.rs)
holds the same control while another image promotes it. The examples add a
schedule where two invocations borrow one token and acquire separate credits.
An ordinary release and a successful handoff restore a previous numeric
snapshot while the second invocation still has a pending credit.
-/

private def lifetime : AllocationLifetime := ⟨7, 0⟩
private def attempt : WeakAttempt := ⟨1, lifetime, identity⟩
private def rejectedAttempt : WeakAttempt := ⟨2, lifetime, ⟨3, 2⟩⟩

private def promotionLookup (control : Nat) (requested : Wire.Identity) : Except Wire.Error Nat :=
  if (control = 7 ∨ control = 8) ∧ requested = identity then .ok 10 else .error .wrongIdentity

private def weakContext : WeakContext where
  lends report := report.lifetime = lifetime
  commonBacking allocation := sharedBacking allocation.control
  identityAt := tableIdentity
  catalog := ⟨promotionLookup, by
    intro control requested table found
    unfold promotionLookup at found
    split at found
    · obtain rfl : 10 = table := Except.ok.inj found
      simp_all [tableIdentity]
    · cases found⟩

private def start : PromotionState := ⟨world 1, fun _ => .unused⟩

/-- Apply an already justified local step and write only the named ledger entry. -/
private def recordAt (state : PromotionState) (issued : WeakAttempt) (next : Shared.State)
    (slot : PromotionSlot) : PromotionState :=
  ⟨update state.counts issued.control next, recordSlot state.ledger issued.key slot⟩

private def onePending : PromotionState :=
  recordAt start attempt ⟨1, 1, 1, .live⟩ (.pending identity)

private def twoPending : PromotionState :=
  recordAt onePending rejectedAttempt ⟨1, 2, 1, .live⟩ (.pending rejectedAttempt.expected)

private def released : PromotionState :=
  { twoPending with counts := update twoPending.counts 7 ⟨0, 2, 1, .live⟩ }

private def firstFinished : PromotionState :=
  recordAt released attempt ⟨1, 1, 1, .live⟩ .settled

private def bothFinished : PromotionState :=
  recordAt firstFinished rejectedAttempt ⟨1, 0, 1, .live⟩ .settled

private theorem first_acquired : PromotionAcquired weakContext 4 attempt start onePending :=
  ⟨rfl, Or.inl rfl, rfl, StepAt.ofLocal (.acquireForUpgrade (by decide) (by decide) (by decide)), rfl⟩

private theorem second_acquired : PromotionAcquired weakContext 4 rejectedAttempt onePending twoPending :=
  ⟨rfl, Or.inl rfl, rfl, StepAt.ofLocal (.acquireForUpgrade (by decide) (by decide) (by decide)), rfl⟩

private theorem ordinary_released : ReleaseDuringPromotion 4 7 twoPending released :=
  ⟨StepAt.ofLocal (.releaseStrong (by decide)), rfl⟩

private theorem first_published :
    FinishPromotion weakContext 4 attempt released (.published original) firstFinished :=
  .handoff rfl rfl rfl (StepAt.ofLocal (.lookupSucceeded (by decide))) rfl

private theorem second_rejected :
    FinishPromotion weakContext 4 rejectedAttempt firstFinished (.rejected .wrongIdentity) bothFinished :=
  .rollback rfl rfl rfl (StepAt.ofLocal (.lookupFailed (by decide))) rfl

theorem interleaved_promotions_cannot_replay :
    PromotionTrace weakContext 4 start bothFinished ∧
    firstFinished.counts 7 = onePending.counts 7 ∧
    firstFinished.ledger rejectedAttempt.key = .pending rejectedAttempt.expected ∧
    (∀ result after, ¬ FinishPromotion weakContext 4 attempt firstFinished result after) ∧
    bothFinished.counts 8 = start.counts 8 := by
  have beforeHandoff : PromotionTrace weakContext 4 start released :=
    .append (.append (.append .nil (.acquire first_acquired)) (.acquire second_acquired))
      (.release ordinary_released)
  exact ⟨.append (.append beforeHandoff (.finish first_published)) (.finish second_rejected),
    rfl, second_rejected.pending_entry,
    fun _ _ => (first_published.no_replay (acquired := start) .nil).2, rfl⟩

/-- Changing the request on the same invocation cannot reuse its pending entry. -/
example : ¬ FinishPromotion weakContext 4 { attempt with expected := rejectedAttempt.expected }
    onePending result after := by
  intro wrongRequest
  have invalid := wrongRequest.pending_entry
  cases invalid

/-- Reusing an address after its lifetime cannot transfer that lifetime's
settled entry to an invocation on new storage. The epoch is proof-only. -/
example : firstFinished.ledger (⟨7, 1⟩, attempt.invocation) = .unused := rfl

private def rejectedPending : PromotionState :=
  recordAt start rejectedAttempt ⟨1, 1, 1, .live⟩ (.pending rejectedAttempt.expected)

private def pendingAlone : PromotionState :=
  { rejectedPending with counts := update rejectedPending.counts 7 ⟨0, 1, 1, .live⟩ }

private def finalRollback : PromotionState :=
  recordAt pendingAlone rejectedAttempt ⟨0, 0, 1, .destroying true⟩ .settled

private def destroyedAfterRollback : World := update finalRollback.counts 7 ⟨0, 0, 1, .destroyed⟩

/-- Releasing the last ordinary owner leaves a pending credit. Its failed
lookup starts destruction while the sole borrowed weak token remains held. -/
example :
    PromotionTrace weakContext 4 start finalRollback ∧
    (∀ next, ¬ StepAt 4 7 .releaseWeak finalRollback.counts next) ∧
    StepAt 4 7 .finishDestruction finalRollback.counts destroyedAfterRollback ∧
    destroyedAfterRollback 8 = start.counts 8 := by
  have acquired : PromotionAcquired weakContext 4 rejectedAttempt start rejectedPending :=
    ⟨rfl, Or.inl rfl, rfl, StepAt.ofLocal (.acquireForUpgrade (by decide) (by decide) (by decide)), rfl⟩
  have lastOwner : ReleaseDuringPromotion 4 7 rejectedPending pendingAlone :=
    ⟨StepAt.ofLocal (.releaseStrong (by decide)), rfl⟩
  have finished : FinishPromotion weakContext 4 rejectedAttempt pendingAlone (.rejected .wrongIdentity) finalRollback :=
    .rollback rfl rfl rfl (StepAt.ofLocal (.lookupFailed (by decide))) rfl
  exact ⟨.append (.append (.append .nil (.acquire acquired)) (.release lastOwner)) (.finish finished),
    fun _ => finished.rollback_retains_weak_anchor rfl rfl,
    StepAt.ofLocal (.finishDestruction rfl), rfl⟩

example : ¬ PromotionAcquired weakContext 4 attempt { start with counts := expiredWorld } pending :=
  expired_cannot_acquire rfl

/-!
A Face allocation advertises two additional facets. Selection returns two
different method tables. Each acquisition retains through the same common
header. Releasing both acquired views leaves the
original owner and the other allocation intact.
-/

private def faceRootIdentity : Wire.Identity := ⟨19, 39⟩
private def faceAIdentity : Wire.Identity := ⟨20, 40⟩
private def faceBIdentity : Wire.Identity := ⟨21, 41⟩

private def faceIdentityAt (table : Nat) : Option Wire.Identity :=
  match table with
  | 10 => some faceRootIdentity
  | 11 => some faceAIdentity
  | 12 => some faceBIdentity
  | _ => none

private def faceLookup (object : Nat) (requested : Wire.Identity) : Except Wire.Error Nat :=
  if object ≠ 7 then .error .wrongIdentity
  else if requested = faceRootIdentity then .ok 10
  else if requested = faceAIdentity then .ok 11
  else if requested = faceBIdentity then .ok 12
  else .error .wrongIdentity

private def faceCatalog : Wire.SharedCatalog faceIdentityAt where
  lookup := faceLookup
  exactTable := by
    intro object expected table found
    unfold faceLookup at found
    split at found
    · cases found
    · split at found
      · obtain rfl : 10 = table := Except.ok.inj found
        simp_all [faceIdentityAt]
      · split at found
        · obtain rfl : 11 = table := Except.ok.inj found
          simp_all [faceIdentityAt]
        · split at found
          · obtain rfl : 12 = table := Except.ok.inj found
            simp_all [faceIdentityAt]
          · cases found

private def faceRoot : Wire.PresentPair := ⟨7, 10⟩
private def facetA : Wire.PresentPair := ⟨7, 11⟩
private def facetB : Wire.PresentPair := ⟨7, 12⟩

/-- Failure for an absent exact contract leaves the sole Face owner live. -/
example : Shared.CheckedAcquisition 3 Shared.State.initial
    (Wire.selectSharedView faceIdentityAt faceCatalog ⟨20, 99⟩ faceRoot)
    (.error .wrongIdentity) Shared.State.initial :=
  .reject .wrongIdentity

private theorem checkedRetain
    (acquired : Shared.CheckedAcquisition limit before checked (.ok owner) after) :
    Shared.Step limit before .retainStrong after := by
  cases acquired with
  | retain _ step => exact step

/-- The two checked Face acquisitions and their two releases all affect the
same key, even though the selected method tables differ. Another allocation
can use the same tables and stays unchanged during these count steps. -/
theorem face_views_share_one_owner_domain :
    let before := world 1
    let one := update before 7 ⟨2, 0, 1, .live⟩
    let two := update one 7 ⟨3, 0, 1, .live⟩
    let droppedA := update two 7 ⟨2, 0, 1, .live⟩
    let droppedB := update droppedA 7 ⟨1, 0, 1, .live⟩
    StepAt 4 faceRoot.objectWord .retainStrong before one ∧
      StepAt 4 faceRoot.objectWord .retainStrong one two ∧
      StepAt 4 facetA.objectWord .releaseStrong two droppedA ∧
      StepAt 4 facetB.objectWord .releaseStrong droppedA droppedB ∧
      facetA.tableWord ≠ facetB.tableWord ∧
      facetA.objectWord = faceRoot.objectWord ∧ facetB.objectWord = faceRoot.objectWord ∧
      droppedB 8 = before 8 := by
  intro before one two droppedA droppedB
  have acquiredA : Shared.CheckedAcquisition 4 (before 7)
      (Wire.selectSharedView faceIdentityAt faceCatalog faceAIdentity faceRoot) (.ok facetA) (one 7) :=
    .retain facetA (.retainStrong (by decide) (by decide))
  have acquiredB : Shared.CheckedAcquisition 4 (one 7)
      (Wire.selectSharedView faceIdentityAt faceCatalog faceBIdentity faceRoot) (.ok facetB) (two 7) :=
    .retain facetB (.retainStrong (by decide) (by decide))
  have selectedA := Shared.successful_query_retains_original (source := faceRoot) acquiredA
  have selectedB := Shared.successful_query_retains_original (source := faceRoot) acquiredB
  exact ⟨StepAt.ofLocal (checkedRetain acquiredA), StepAt.ofLocal (checkedRetain acquiredB),
    StepAt.ofLocal (.releaseStrong (by decide)), StepAt.ofLocal (.releaseStrong (by decide)),
    by decide, selectedA.1, selectedB.1, rfl⟩

end ComProof.SharedCustody
