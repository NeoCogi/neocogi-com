import ComProof.Shared
import ComProof.Output

/-!
# Shared custody at one allocation

The native producer declares a transferred credit or a held weak token and
supplies matching backing. This module composes the checked wire decision
with the existing local count transition. A symbolic key denotes one canonical
object or control word for the modeled lifetime, including retained expired
storage. Matching operations may have different addresses in different images.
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
  raw : Wire.RawSharedRecord
  /-- Output prefixes in caller validation order. -/
  prefixes : List Output.Prefix
  /-- Ownership premise supplied by this call's declared producer. A valid
  transfer accounts for an existing credit in the selected allocation's
  snapshot, before the caller adopts it. -/
  transfers : Wire.PresentSharedRecord → Shared.State → Prop

/-- Keep the actual wire adoption and grouped completion as the decision. -/
def SharedCall.completion (call : SharedCall) : Output.Completion :=
  Output.complete (Wire.completeSharedResult call.identityAt call.expected
    call.optional call.status call.raw) call.prefixes

/-- Custody is established by a positive status, complete record and the
producer's transferred-credit and matched-operations premises. An arithmetic
owner count alone cannot construct this witness. -/
structure TransferReady (call : SharedCall) (matchesOps : Nat → Nat → Prop)
    (original : Wire.PresentSharedRecord) (before : World) : Prop where
  /-- The status authorizes inspection of the result. -/
  success : call.status = .success
  /-- Shape ties this credit to the reported original record. -/
  shape : call.raw.shape = .present original
  /-- This invocation transfers its already-counted credit. -/
  credit : call.transfers original (before original.view.objectWord)
  /-- The selected snapshot includes an ordinary owner for the incoming credit. -/
  counted : 0 < (before original.view.objectWord).owners
  /-- The original operations govern the canonical object. -/
  ops : matchesOps original.view.objectWord original.opsWord

/-- Stages of a single result transfer in the caller. -/
inductive Settlement where
  | inFlight
  | published
  | released
  deriving DecidableEq, Repr

/-- The caller settles one incoming credit. Both outcomes are terminal for
this invocation and derive the outcome from the actual completion rule. -/
inductive TransferStep (call : SharedCall) (matchesOps : Nat → Nat → Prop)
    (limit : Nat) (original : Wire.PresentSharedRecord) : Settlement → World → Settlement → World → Prop where
  | publish (ready : TransferReady call matchesOps original before)
      (completed : call.completion = .success (some (.owned (.shared original))) counts) :
      TransferStep call matchesOps limit original .inFlight before .published before
  | reject (ready : TransferReady call matchesOps original before)
      (completed : call.completion = .failure error (some (.shared original)))
      (step : StepAt limit original.view.objectWord .releaseStrong before after) :
      TransferStep call matchesOps limit original .inFlight before .released after

/-- A failure with the original cleanup token discharges the declared credit
already counted in the selected allocation. -/
theorem settle_rejected_transfer (ready : TransferReady call matchesOps original before)
    (failed : call.completion = .failure error (some (.shared original))) :
    ∃ after, TransferStep call matchesOps limit original .inFlight before .released after :=
  ⟨_, .reject ready failed (StepAt.ofLocal (.releaseStrong ready.counted))⟩

/-- A late buffer error leaves only the original record's cleanup obligation.
This connects the existing output theorem to an allocation-specific release. -/
theorem settle_late_output (ready : TransferReady call matchesOps original before)
    (exactId : Wire.checkTable call.identityAt call.expected original.view.tableWord = .ok ())
    (validEarlier : ∀ buffer ∈ earlier, buffer.Valid)
    (badCheck : Output.acquirePrefix bad = .error error)
    (prefixes : call.prefixes = earlier ++ bad :: later) :
    ∃ after, TransferStep call matchesOps limit original .inFlight before .released after := by
  have shape := Wire.shared_shape_preserves_words.mp ready.shape
  have failed : call.completion = .failure error (some (.shared original)) := by
    simpa [SharedCall.completion, ready.success, shape, prefixes] using
      Output.late_output_owes_original_shared_release call.optional original exactId validEarlier badCheck later
  exact settle_rejected_transfer ready failed

/-- Releasing this result decrements one credit on its own key and frames
all other allocation states for this count transition. -/
theorem TransferStep.released_effect (settled : TransferStep call matchesOps limit original start before .released after) :
    (after original.view.objectWord).strong + 1 = (before original.view.objectWord).strong ∧
      ∀ other, other ≠ original.view.objectWord → after other = before other := by
  cases settled with
  | reject _ _ step => exact ⟨step.release_decrements, step.frame⟩

/-- No later settlement can consume the same transfer after either outcome. -/
theorem no_repeat_settlement (ended : start ≠ .inFlight) :
    ¬ TransferStep call matchesOps limit original start before next after := by
  intro step
  cases step <;> exact ended rfl

/-- Publication moves the original credit without adding a count. -/
theorem TransferStep.published_keeps_counts
    (settled : TransferStep call matchesOps limit original start before .published after) : after = before := by
  cases settled
  rfl

/-- Calls without successful complete transfers cannot settle a strong credit. -/
theorem no_untransferred_settlement (noCredit : ¬ TransferReady call matchesOps original before) :
    ¬ TransferStep call matchesOps limit original start before next after := by
  intro step
  cases step with
  | publish ready _ => exact noCredit ready
  | reject ready _ _ => exact noCredit ready

/-- One weak promotion invocation fixes the canonical control and the signed request. -/
structure WeakAttempt where
  /-- Key for this borrow and promotion, distinct from a second call on the same token. -/
  invocation : Nat
  /-- Canonical retained control address. -/
  control : Nat
  /-- Exact signed identity requested by the observer. -/
  expected : Wire.Identity
  deriving DecidableEq, Repr

/-- Borrow and catalog obligations supplied by the actual provider. -/
structure WeakContext where
  /-- The particular invocation borrows a live weak token through lookup and rollback. -/
  lends : WeakAttempt → Prop
  /-- Retained backing uses the common shared header protocol. -/
  commonBacking : Nat → Prop
  /-- The execution attributes the successful acquisition event between
  these local snapshots to the exact invocation. A borrow and the aggregate
  counts supply no such attribution. -/
  acquiredFor : WeakAttempt → Shared.State → Shared.State → Prop
  /-- Canonical catalog lookup at the weak control. -/
  lookup : Nat → Wire.Identity → Except Wire.Error Nat
  /-- Identity of each returned readable table. -/
  identityAt : Nat → Option Wire.Identity
  /-- Promotion's image supplies matching common operations for this backing. -/
  commonOps : Nat → Nat → Prop

/-- The handoff witness comes from this invocation's acquisition step. Other
pending credits at the same key cannot stand in for this witness. -/
structure PromotionAcquired (context : WeakContext) (limit : Nat)
    (attempt : WeakAttempt) (start pending : World) : Prop where
  /-- The weak token remains lent to the exact call. -/
  held : context.lends attempt
  /-- The control supports the common-header counts. -/
  common : context.commonBacking attempt.control
  /-- The successful count event belongs to this invocation. -/
  attributed : context.acquiredFor attempt (start attempt.control) (pending attempt.control)
  /-- The invocation added its one pending strong credit. -/
  step : StepAt limit attempt.control .acquireForUpgrade start pending

/-- At lookup the attributed credit can still be pending after an ordinary
owner independently releases. That operation leaves the pending count intact. -/
inductive BeforeLookup (context : WeakContext) (limit : Nat)
    (attempt : WeakAttempt) (start : World) : World → Prop where
  | immediate (acquired : PromotionAcquired context limit attempt start pending) :
      BeforeLookup context limit attempt start pending
  | afterRelease (acquired : PromotionAcquired context limit attempt start pending)
      (released : StepAt limit attempt.control .releaseStrong pending current) :
      BeforeLookup context limit attempt start current

/-- Lookup keeps the originating acquisition evidence. -/
theorem BeforeLookup.from_acquisition (atLookup : BeforeLookup context limit attempt start current) :
    ∃ pending, PromotionAcquired context limit attempt start pending := by
  cases atLookup with
  | immediate acquired | afterRelease acquired _ => exact ⟨_, acquired⟩

/-- The intervening events leave other allocations as they were before acquisition. -/
theorem BeforeLookup.frame (atLookup : BeforeLookup context limit attempt start current)
    (other : Nat) (different : other ≠ attempt.control) : current other = start other := by
  cases atLookup with
  | immediate acquired => exact acquired.step.frame other different
  | afterRelease acquired released =>
    exact (released.frame other different).trans (acquired.step.frame other different)

private theorem release_keeps_pending (step : Shared.Step limit before .releaseStrong after) :
    after.pending = before.pending := by
  cases step
  rfl

/-- The optional ordinary release preserves this still-pending acquisition. -/
theorem BeforeLookup.pending_count (atLookup : BeforeLookup context limit attempt start current) :
    (current attempt.control).pending = (start attempt.control).pending + 1 := by
  cases atLookup with
  | immediate acquired => exact (Shared.acquisition_adds_pending_owner acquired.step.localStep).1
  | afterRelease acquired released =>
    exact (release_keeps_pending released.localStep).trans
      (Shared.acquisition_adds_pending_owner acquired.step.localStep).1

/-- The outcome of negotiating one acquired promotion. -/
inductive PromotionResult where
  | published (owner : Wire.PresentSharedRecord)
  | rejected (error : Wire.Error)

/-- Both handoff and rollback take the originating acquisition witness.
The outcome is tied to that invocation, its control and its requested identity. -/
inductive FinishPromotion (context : WeakContext) (limit : Nat)
    (attempt : WeakAttempt) (start : World) : World → PromotionResult → World → Prop where
  | handoff (atLookup : BeforeLookup context limit attempt start current)
      (found : context.lookup attempt.control attempt.expected = .ok table)
      (exactId : Wire.checkTable context.identityAt attempt.expected table = .ok ())
      (ops : context.commonOps attempt.control opsWord)
      (step : StepAt limit attempt.control .lookupSucceeded current after) :
      FinishPromotion context limit attempt start current
        (.published ⟨⟨attempt.control, table⟩, opsWord⟩) after
  | rollback (atLookup : BeforeLookup context limit attempt start current)
      (failed : context.lookup attempt.control attempt.expected = .error error)
      (step : StepAt limit attempt.control .lookupFailed current after) :
      FinishPromotion context limit attempt start current (.rejected error) after

/-- An expired control cannot obtain the prerequisite for any lookup outcome. -/
theorem expired_cannot_acquire (zero : (start attempt.control).strong = 0) :
    ¬ PromotionAcquired context limit attempt start pending :=
  fun acquired => Shared.upgrade_expires_before_lookup zero acquired.step.localStep

/-- Every completion requires this call to have added one pending credit. -/
theorem FinishPromotion.from_acquisition (finished : FinishPromotion context limit attempt start current result after) :
    ∃ pending, PromotionAcquired context limit attempt start pending := by
  cases finished with
  | handoff atLookup _ _ _ _ | rollback atLookup _ _ => exact atLookup.from_acquisition

private theorem acquired_weak_unchanged (step : Shared.Step limit before .acquireForUpgrade after) :
    after.weak = before.weak := by
  cases step
  rfl

/-- Acquisition adds one strong credit and keeps the borrowed weak count. -/
theorem PromotionAcquired.counts (acquired : PromotionAcquired context limit attempt start pending) :
    (pending attempt.control).strong = (start attempt.control).strong + 1 ∧
      (pending attempt.control).weak = (start attempt.control).weak :=
  ⟨(Shared.acquisition_adds_pending_owner acquired.step.localStep).2.1,
    acquired_weak_unchanged acquired.step.localStep⟩

private theorem handoff_weak_unchanged (step : Shared.Step limit before .lookupSucceeded after) :
    after.weak = before.weak := by
  cases step
  rfl

/-- Handoff uses the original control, an exact table and matching common
ops. It moves the acquired credit and keeps the weak count and other keys. -/
theorem FinishPromotion.handoff_effect
    (finished : FinishPromotion context limit attempt start current (.published owner) after) :
    owner.view.objectWord = attempt.control ∧
      context.identityAt owner.view.tableWord = some attempt.expected ∧
      context.commonOps attempt.control owner.opsWord ∧
      (after attempt.control).strong = (current attempt.control).strong ∧
      (after attempt.control).weak = (current attempt.control).weak ∧
      ∀ other, other ≠ attempt.control → after other = start other := by
  cases finished with
  | handoff atLookup _ exactId ops step =>
    refine ⟨rfl, (Wire.checkTable_ok_iff _ _ _).mp exactId, ops,
      (Shared.successful_lookup_transfers_acquired_owner step.localStep).2,
      handoff_weak_unchanged step.localStep, ?_⟩
    intro other different
    exact (step.frame other different).trans (atLookup.frame other different)

/-- Failed lookup releases the acquired count at the original key. If this
is the final strong release, the local engine records rollback destruction. -/
theorem FinishPromotion.rollback_effect
    (finished : FinishPromotion context limit attempt start current (.rejected error) after) :
    (after attempt.control).strong + 1 = (current attempt.control).strong ∧
      ((after attempt.control).strong = 0 → (after attempt.control).phase = .destroying true) ∧
      ∀ other, other ≠ attempt.control → after other = start other := by
  cases finished with
  | rollback atLookup _ step =>
    have outcome := Shared.failed_lookup_releases_acquired_owner step.localStep
    refine ⟨outcome.2.1, outcome.2.2, ?_⟩
    intro other different
    exact (step.frame other different).trans (atLookup.frame other different)

/-- Final rollback keeps the sole borrowed weak token through destruction. -/
theorem FinishPromotion.rollback_retains_weak_anchor
    (finished : FinishPromotion context limit attempt start current (.rejected error) after)
    (zero : (after attempt.control).strong = 0) (sole : (after attempt.control).weakOwners = 1) :
    ¬ StepAt limit attempt.control .releaseWeak after next :=
  fun released => Shared.rollback_destruction_retains_weak_anchor
    (finished.rollback_effect.2.1 zero) sole released.localStep

/-!
## Two allocations with identical method and operations words

The examples use keys 7 and 8. Both support the test table and ops; only the
canonical object or control word distinguishes the allocations. The native
[generated release fixture](../../tests/com/integration-tests/borrowed_calls.rs)
checks the actual matched callback and reference balance.
-/

private def identity : Wire.Identity := ⟨1, 2⟩
private def tableIdentity (table : Nat) : Option Wire.Identity :=
  if table = 10 then some identity else none
private def original : Wire.PresentSharedRecord := ⟨⟨7, 10⟩, 50⟩
private def matched (key ops : Nat) : Prop := (key = 7 ∨ key = 8) ∧ (ops = 50 ∨ ops = 60)
private def shortPrefix : Output.Prefix := ⟨2, 1, fun _ => .ok ()⟩
private def badPrefix : Output.Prefix := ⟨2, 1, fun _ => .error 7⟩
private def call : SharedCall :=
  ⟨tableIdentity, identity, false, .success, original.toRaw, [shortPrefix, badPrefix],
    fun record _ => record = original⟩

/-- The second allocation may hold its own pending promotion concurrently. -/
private def world (owners : Nat) : World :=
  fun key => if key = 7 then ⟨owners, 0, 1, .live⟩ else
    if key = 8 then ⟨1, 1, 1, .live⟩ else Shared.State.initial

private theorem ready (nonzero : 0 < owners) : TransferReady call matched original (world owners) :=
  ⟨rfl, rfl, rfl, nonzero, Or.inl rfl, Or.inl rfl⟩

private def expiredWorld : World := update (world 1) 7 ⟨0, 0, 1, .destroyed⟩
private def lastRelease : World := update (world 1) 7 ⟨0, 0, 1, .destroying false⟩

example : TransferStep call matched 4 original .inFlight (world 1) .released lastRelease ∧
    (lastRelease 7).phase = .destroying false ∧ lastRelease 8 = world 1 8 := by
  have admitted := ready (owners := 1) (by decide)
  exact ⟨.reject admitted rfl (StepAt.ofLocal (.releaseStrong admitted.counted)), rfl, rfl⟩

/-- Valid operations and a positive count on key 8 do not license releasing it. -/
example (settled : TransferStep call matched 4 original .inFlight (world 1) .released after) :
    ¬ StepAt 4 8 .releaseStrong (world 1) after := by
  intro wrongKey
  have framed := settled.released_effect.2 8 (by decide)
  have decrease := wrongKey.release_decrements
  rw [framed] at decrease
  omega

private def stillOwned : World := update (world 2) 7 ⟨1, 0, 1, .live⟩

example : TransferStep call matched 4 original .inFlight (world 2) .released stillOwned ∧
    (stillOwned 7).owners = 1 ∧
    ∀ after, ¬ TransferStep call matched 4 original .released stillOwned .released after := by
  have admitted := ready (owners := 2) (by decide)
  exact ⟨.reject admitted rfl (StepAt.ofLocal (.releaseStrong admitted.counted)), rfl,
    fun _ => no_repeat_settlement (by decide)⟩

private def successfulCall : SharedCall := { call with prefixes := [shortPrefix] }

example : TransferStep successfulCall matched 4 original .inFlight (world 1) .published (world 1) := by
  have admitted := ready (owners := 1) (by decide)
  exact .publish ⟨admitted.success, admitted.shape, admitted.credit, admitted.counted, admitted.ops⟩ rfl

/-- Even an exact successful result and a producer declaration cannot
publish a strong owner in a snapshot with no ordinary credit. -/
example : ¬ TransferStep successfulCall matched 4 original .inFlight expiredWorld .published expiredWorld := by
  apply no_untransferred_settlement
  intro admitted
  have owner := admitted.counted
  change 0 < 0 at owner
  omega

example : ¬ TransferReady { successfulCall with transfers := fun _ _ => False } matched original (world 1) :=
  fun admitted => admitted.credit

private def wrongIdentityCall : SharedCall := { call with expected := ⟨3, 2⟩ }

example : wrongIdentityCall.completion = .failure (.result .wrongIdentity) (some (.shared original)) ∧
    TransferStep wrongIdentityCall matched 4 original .inFlight (world 1) .released lastRelease := by
  have admitted := ready (owners := 1) (by decide)
  exact ⟨rfl, .reject ⟨admitted.success, admitted.shape, admitted.credit, admitted.counted, admitted.ops⟩ rfl
    (StepAt.ofLocal (.releaseStrong admitted.counted))⟩

private def failedCall : SharedCall := { call with status := .failure 5 }
private def incompleteCall : SharedCall := { call with raw := { call.raw with opsWord := none } }
private def absentCall : SharedCall := { call with optional := true, raw := Wire.RawSharedRecord.null, prefixes := [] }

example : failedCall.completion = .failure (.result (.native 5)) none ∧
    incompleteCall.completion = .failure (.result .malformedPair) none ∧ absentCall.completion = .success none [] :=
  ⟨rfl, rfl, rfl⟩

example : ¬ TransferReady failedCall matched original before := fun admitted => by cases admitted.success
example : ¬ TransferReady incompleteCall matched original before := fun admitted => by cases admitted.shape
example : ¬ TransferReady absentCall matched original before := fun admitted => by cases admitted.shape

/-!
## Promotion through another image

The [cross-image fixture](../../tests/com/integration-tests/plugin_abi_generation.rs)
acquires the weak token in the provider and promotes it in the caller using
its common ops. Symbolic ops 60 differ from the original owner's ops 50.
Neither the selected table nor operations words establish the backing key.
-/

private def attempt : WeakAttempt := ⟨1, 7, identity⟩
private def rejectedAttempt : WeakAttempt := { attempt with invocation := 2, expected := ⟨3, 2⟩ }
private def acquiredWorld : World := update (world 1) 7 ⟨1, 1, 1, .live⟩

private def weakContext (issued : WeakAttempt) : WeakContext where
  lends report := report.control = 7 ∨ report.control = 8
  commonBacking key := key = 7 ∨ key = 8
  acquiredFor report before after :=
    report = issued ∧ before = world 1 7 ∧ after = acquiredWorld 7
  lookup _ requested := if requested = identity then .ok 10 else .error .wrongIdentity
  identityAt := tableIdentity
  commonOps := matched

private def handedOff : World := update acquiredWorld 7 ⟨2, 0, 1, .live⟩
private def promotedOwner : Wire.PresentSharedRecord := ⟨original.view, 60⟩

private theorem acquired : PromotionAcquired (weakContext attempt) 4 attempt (world 1) acquiredWorld :=
  ⟨Or.inl rfl, Or.inl rfl, ⟨rfl, rfl, rfl⟩,
    StepAt.ofLocal (.acquireForUpgrade (by decide) (by decide) (by decide))⟩

example : FinishPromotion (weakContext attempt) 4 attempt (world 1) acquiredWorld
    (.published promotedOwner) handedOff :=
  .handoff (.immediate acquired) rfl rfl ⟨Or.inl rfl, Or.inr rfl⟩ (StepAt.ofLocal (.lookupSucceeded (by decide)))

example : ¬ FinishPromotion (weakContext attempt) 4 attempt (world 1) acquiredWorld
    (.published { promotedOwner with view := { promotedOwner.view with objectWord := 8 } }) after := by
  intro wrongKey
  have key := wrongKey.handoff_effect.1
  cases key

example : ¬ FinishPromotion (weakContext attempt) 4 attempt (world 1) acquiredWorld
    (.published promotedOwner) (update acquiredWorld 8 ⟨2, 0, 1, .live⟩) := by
  intro wrongKey
  have framed := wrongKey.handoff_effect.2.2.2.2.2 8 (by decide)
  have otherPending := congrArg Shared.State.pending framed
  cases otherPending

/-- Each call can borrow the same token, but the acquisition event belongs
to invocation 1. Invocation 2 cannot use those snapshots for either outcome. -/
example (requested : Wire.Identity) :
    (weakContext attempt).lends ⟨2, 7, requested⟩ ∧
      ¬ FinishPromotion (weakContext attempt) 4 ⟨2, 7, requested⟩
        (world 1) acquiredWorld outcome after := by
  refine ⟨Or.inl rfl, ?_⟩
  intro finished
  obtain ⟨_, obtained⟩ := finished.from_acquisition
  have invocation := congrArg WeakAttempt.invocation obtained.attributed.1
  cases invocation

private theorem rejectedAcquisition :
    PromotionAcquired (weakContext rejectedAttempt) 4 rejectedAttempt (world 1) acquiredWorld :=
  ⟨Or.inl rfl, Or.inl rfl, ⟨rfl, rfl, rfl⟩,
    StepAt.ofLocal (.acquireForUpgrade (by decide) (by decide) (by decide))⟩

private def rolledBack : World := update acquiredWorld 7 ⟨1, 0, 1, .live⟩

example : FinishPromotion (weakContext rejectedAttempt) 4 rejectedAttempt (world 1) acquiredWorld
    (.rejected .wrongIdentity) rolledBack :=
  .rollback (.immediate rejectedAcquisition) rfl (StepAt.ofLocal (.lookupFailed (by decide)))

example : ¬ FinishPromotion (weakContext rejectedAttempt) 4 rejectedAttempt (world 1) acquiredWorld (.rejected .wrongIdentity)
    (update acquiredWorld 8 ⟨1, 0, 1, .live⟩) := by
  intro wrongKey
  have framed := wrongKey.rollback_effect.2.2 8 (by decide)
  have otherPending := congrArg Shared.State.pending framed
  cases otherPending

private def pendingAlone : World := update acquiredWorld 7 ⟨0, 1, 1, .live⟩
private def finalRollback : World := update pendingAlone 7 ⟨0, 0, 1, .destroying true⟩
private def destroyedAfterRollback : World := update finalRollback 7 ⟨0, 0, 1, .destroyed⟩

/-- The original owner releases while the negotiated credit is pending.
Rollback starts destruction and holds the last weak token through the
implicit weak decrement. The second allocation keeps its pending credit. -/
example :
    FinishPromotion (weakContext rejectedAttempt) 4 rejectedAttempt (world 1) pendingAlone
      (.rejected .wrongIdentity) finalRollback ∧
    (∀ next, ¬ StepAt 4 7 .releaseWeak finalRollback next) ∧
    StepAt 4 7 .finishDestruction finalRollback destroyedAfterRollback ∧
    destroyedAfterRollback 8 = world 1 8 := by
  have finished : FinishPromotion (weakContext rejectedAttempt) 4 rejectedAttempt (world 1) pendingAlone
      (.rejected .wrongIdentity) finalRollback :=
    .rollback (.afterRelease rejectedAcquisition (StepAt.ofLocal (.releaseStrong (by decide)))) rfl
      (StepAt.ofLocal (.lookupFailed (by decide)))
  exact ⟨finished, fun _ => finished.rollback_retains_weak_anchor rfl rfl,
    StepAt.ofLocal (.finishDestruction rfl), rfl⟩

example : ¬ PromotionAcquired (weakContext attempt) 4 attempt expiredWorld pending :=
  expired_cannot_acquire rfl

/-!
A Face allocation advertises two additional facets. Selection returns two
different method tables. The provider retains through the same operation
table for each acquired view. Releasing both acquired views leaves the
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

private def faceSelect : Wire.SharedSelector := fun object ops requested =>
  if object ≠ 7 ∨ ops ≠ 50 then .error .wrongIdentity
  else if requested = faceRootIdentity then .ok (some 10)
  else if requested = faceAIdentity then .ok (some 11)
  else if requested = faceBIdentity then .ok (some 12)
  else .error .wrongIdentity

private def faceRoot : Wire.PresentSharedRecord := ⟨⟨7, 10⟩, 50⟩
private def facetA : Wire.PresentSharedRecord := ⟨⟨7, 11⟩, 50⟩
private def facetB : Wire.PresentSharedRecord := ⟨⟨7, 12⟩, 50⟩

/-- Failure for an absent exact contract leaves the sole Face owner live. -/
example : Shared.CheckedAcquisition 3 Shared.State.initial
    (Wire.selectSharedView faceIdentityAt faceSelect ⟨20, 99⟩ faceRoot.toRaw)
    (.error .wrongIdentity) Shared.State.initial :=
  .reject .wrongIdentity

/-- A successful native selector with an incorrect table still acquires no owner. -/
example : Shared.CheckedAcquisition 3 Shared.State.initial
    (Wire.selectSharedView faceIdentityAt (fun _ _ _ => .ok (some 12)) faceAIdentity faceRoot.toRaw)
    (.error .wrongIdentity) Shared.State.initial :=
  .reject .wrongIdentity

private theorem checkedRetain
    (acquired : Shared.CheckedAcquisition limit before checked (.ok owner) after) :
    Shared.Step limit before .retainStrong after := by
  cases acquired with
  | retain _ step => exact step

/-- The two checked Face acquisitions and their two releases all affect the
same key, even though the selected method tables differ. Another allocation
can use those same operation addresses and has no part in these count steps. -/
theorem face_views_share_one_owner_domain :
    let before := world 1
    let one := update before 7 ⟨2, 0, 1, .live⟩
    let two := update one 7 ⟨3, 0, 1, .live⟩
    let droppedA := update two 7 ⟨2, 0, 1, .live⟩
    let droppedB := update droppedA 7 ⟨1, 0, 1, .live⟩
    StepAt 4 faceRoot.view.objectWord .retainStrong before one ∧
      StepAt 4 faceRoot.view.objectWord .retainStrong one two ∧
      StepAt 4 facetA.view.objectWord .releaseStrong two droppedA ∧
      StepAt 4 facetB.view.objectWord .releaseStrong droppedA droppedB ∧
      facetA.view.tableWord ≠ facetB.view.tableWord ∧
      facetA.view.objectWord = faceRoot.view.objectWord ∧ facetB.view.objectWord = faceRoot.view.objectWord ∧
      facetA.opsWord = faceRoot.opsWord ∧ facetB.opsWord = faceRoot.opsWord ∧ droppedB 8 = before 8 := by
  intro before one two droppedA droppedB
  have acquiredA : Shared.CheckedAcquisition 4 (before 7)
      (Wire.selectSharedView faceIdentityAt faceSelect faceAIdentity faceRoot.toRaw) (.ok facetA) (one 7) :=
    .retain facetA (.retainStrong (by decide) (by decide))
  have acquiredB : Shared.CheckedAcquisition 4 (one 7)
      (Wire.selectSharedView faceIdentityAt faceSelect faceBIdentity faceRoot.toRaw) (.ok facetB) (two 7) :=
    .retain facetB (.retainStrong (by decide) (by decide))
  have selectedA := Shared.successful_query_retains_original_ops (source := faceRoot) acquiredA
  have selectedB := Shared.successful_query_retains_original_ops (source := faceRoot) acquiredB
  exact ⟨StepAt.ofLocal (checkedRetain acquiredA), StepAt.ofLocal (checkedRetain acquiredB),
    StepAt.ofLocal (.releaseStrong (by decide)), StepAt.ofLocal (.releaseStrong (by decide)),
    by decide, selectedA.1, selectedB.1, selectedA.2.1, selectedB.2.1, rfl⟩

end ComProof.SharedCustody
