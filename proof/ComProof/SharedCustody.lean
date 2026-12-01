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

/-- Acquire a weak token after the preceding fallible check. A successful
typed operation borrows a genuine explicit token at this control through
its check and any retain. Counter exhaustion is outside normal completion. -/
inductive WeakAcquisition (limit control : Nat) (checked : Except Wire.Error Unit)
    (before : World) : Except Wire.Error Nat → World → Prop where
  /-- Failed preflight leaves the count world untouched. -/
  | rejected (failed : checked = .error error) (liveToken : 0 < (before control).weakOwners) :
      WeakAcquisition limit control checked before (.error error) before
  /-- Retain and return a weak credit on the source control. -/
  | acquired (passed : checked = .ok ()) (liveToken : 0 < (before control).weakOwners)
      (retained : StepAt limit control .retainWeak before after) :
      WeakAcquisition limit control checked before (.ok control) after

/-- A successful acquisition returns the retained control and frames all
other allocations for this count step. -/
theorem WeakAcquisition.acquired_effect {control : Nat}
    (acquisition : WeakAcquisition limit control checked before (.ok owner) after) :
    owner = control ∧ (after control).strong = (before control).strong ∧
      (after control).weak = (before control).weak + 1 ∧
      ∀ other, other ≠ control → after other = before other := by
  cases acquisition with
  | acquired _ _ retained =>
      obtain ⟨strong, weak⟩ := Shared.retain_weak_counts retained.localStep
      exact ⟨rfl, strong, weak, retained.frame⟩

/-- A rejected preflight returns its original error and changes no counts. -/
theorem WeakAcquisition.rejected_effect {control : Nat}
    (acquisition : WeakAcquisition limit control checked before (.error error) after) :
    checked = .error error ∧ after = before := by
  cases acquisition with
  | rejected failed _ => exact ⟨failed, rfl⟩

/-- Both typed outcomes require the source token to stay live. -/
theorem WeakAcquisition.source_retained {control : Nat}
    (acquisition : WeakAcquisition limit control checked before result after) :
    0 < (before control).weakOwners := by
  cases acquisition <;> assumption

/-- A copied-value decode checks its depth and value budget before retaining
the already admitted exact weak lender. -/
abbrev DecodeWeak (limit : Nat) (lender : Shared.AdmittedWeakLender checkWeak expected)
    (budget : Except Wire.Error Unit) (before : World) :=
  WeakAcquisition limit lender.control budget before

/-- The fixture can check a raw lender before exercising the typed decoder.
A rejected borrowed proposal transfers no credit and never reaches the decoder. -/
def decodeFixtureWeak (limit : Nat) (checkWeak : Nat → Wire.Identity → Except Wire.Error Unit)
    (expected : Wire.Identity) (raw : Option Nat) (budget : Except Wire.Error Unit)
    (before : World) (result : Except Wire.Error Nat) (after : World) : Prop :=
  match Shared.weakLenderFromRaw checkWeak expected raw with
  | .error error => result = .error error ∧ after = before
  | .ok lender => DecodeWeak limit lender budget before result after

/-- Query reuses the source signature on full identity equality. Otherwise
the immutable catalog checks the requested identity at the same control. -/
def checkWeakQuery (source : Shared.AdmittedWeakLender checkWeak sourceIdentity)
    (catalog : Wire.SharedCatalog identityAt) (requested : Wire.Identity) : Except Wire.Error Unit :=
  if requested = sourceIdentity then .ok ()
  else (catalog.lookup source.control requested).map (fun _ => ())

/-- Query retains bookkeeping on the source control without promoting it. -/
abbrev QueryWeak (limit : Nat) (source : Shared.AdmittedWeakLender checkWeak sourceIdentity)
    (catalog : Wire.SharedCatalog identityAt) (requested : Wire.Identity) (before : World) :=
  WeakAcquisition limit source.control (checkWeakQuery source catalog requested) before

/-- A successful query either reuses the exact source signature or selected
a table with the requested signature at the source control. -/
theorem QueryWeak.exact_identity
    {checkWeak : Nat → Wire.Identity → Except Wire.Error Unit}
    {source : Shared.AdmittedWeakLender checkWeak sourceIdentity}
    {identityAt : Nat → Option Wire.Identity} {catalog : Wire.SharedCatalog identityAt}
    (query : QueryWeak limit source catalog requested before (.ok owner) after) :
    (requested = sourceIdentity ∧ checkWeak source.control requested = .ok ()) ∨
      ∃ table, catalog.lookup source.control requested = .ok table ∧ identityAt table = some requested := by
  by_cases same : requested = sourceIdentity
  · subst requested
    exact .inl ⟨rfl, source.exact⟩
  · cases query with
    | acquired passed _ _ =>
        cases choice : catalog.lookup source.control requested with
        | error => simp [checkWeakQuery, same, choice, Except.map] at passed
        | ok table => exact .inr ⟨table, rfl, catalog.exactTable choice⟩

/-- An expired weak source can acquire another token at the same address
while the strong count remains zero. -/
theorem expired_weak_query_preserves_control
    (query : QueryWeak limit source catalog requested before (.ok owner) after)
    (expired : (before source.control).strong = 0) :
    owner = source.control ∧ (after source.control).strong = 0 ∧
      (after source.control).weak = (before source.control).weak + 1 ∧
      ∀ other, other ≠ source.control → after other = before other := by
  obtain ⟨same, strong, weak, frame⟩ := query.acquired_effect
  exact ⟨same, strong.trans expired, weak, frame⟩

/-- A factory call with a status-selected raw shared owner. -/
structure FactoryCall where
  /-- Exact identity lookup for readable table prefixes. -/
  identityAt : Nat → Option Wire.Identity
  /-- The factory's expected signed interface. -/
  expected : Wire.Identity
  /-- Native status selecting the result union arm. -/
  status : Int32
  /-- The raw owner words, read only when the owner arm is active. -/
  read : Unit → Wire.RawPair
  /-- The provider declares the credit moved by the active owner arm. -/
  transfers : Wire.PresentPair → Shared.State → Prop

/-- Select the factory's owner arm and check the exact transferred pair. -/
def FactoryCall.completion (call : FactoryCall) : Wire.ResultCompletion :=
  Wire.completeNativeFactory call.identityAt call.expected call.status call.read

/-- The producer supplies an already counted credit for the active raw owner,
including a complete transfer whose signed interface is rejected. -/
structure FactoryTransferReady (call : FactoryCall) (commonBacking : Nat → Prop)
    (original : Wire.PresentPair) (before : World) : Prop where
  /-- The nonnegative status selects the union's owner arm. -/
  active : ∃ code : Nat, call.status.toInt = .ofNat code
  /-- Required pair admission binds the original pair to the reported words. -/
  admitted : (call.read ()).admitRequired = .ok original
  /-- This invocation transfers its already counted credit. -/
  credit : call.transfers original (before original.objectWord)
  /-- The selected snapshot includes an ordinary owner for this transfer. -/
  counted : 0 < (before original.objectWord).owners
  /-- The producer supplies a genuine shared header at the original address. -/
  backing : commonBacking original.objectWord

/-- Settlement of the genuine owner carried by a rejected factory arm. -/
structure FactoryRejection (call : FactoryCall) (commonBacking : Nat → Prop) (limit : Nat)
    (original : Wire.PresentPair) (before after : World) : Prop where
  /-- The active raw arm supplied a genuine credit. -/
  transfer : FactoryTransferReady call commonBacking original before
  /-- Actual wire rejection named this original owner for cleanup. -/
  rejected : ∃ error, call.completion = .rejected error (some (.shared original))
  /-- Rejection consumes that credit through the selected allocation. -/
  release : StepAt limit original.objectWord .releaseStrong before after

/-- A rejected complete factory transfer owes one release on the original
allocation. The frame ends at the count step, before destructor effects. -/
theorem settle_rejected_factory_transfer (ready : FactoryTransferReady call commonBacking original before)
    (rejected : call.completion = .rejected error (some (.shared original))) :
    ∃ after, FactoryRejection call commonBacking limit original before after ∧
      (after original.objectWord).strong + 1 = (before original.objectWord).strong ∧
      ∀ other, other ≠ original.objectWord → after other = before other := by
  let release := StepAt.ofLocal (Shared.Step.releaseStrong (limit := limit) ready.counted)
  exact ⟨_, ⟨ready, ⟨error, rejected⟩, release⟩, release.release_decrements, release.frame⟩

/-- A generated method returns a typed strong owner. A successful optional
slot selects its owner by tag. Failure leaves the entire slot inactive. -/
structure TypedSharedCall where
  /-- Whether the declared shared slot permits absence. -/
  optional : Bool
  /-- Native status returned by dispatch. -/
  status : Int32
  /-- The declared result slot, available after successful native status. -/
  read : Unit → (Wire.OwnerSlot.shared optional).ResultWire
  /-- Companion outputs in caller acquisition order. -/
  prefixes : List Output.Prefix
  /-- The producer declares the credit moved by this call's active slot. -/
  transfers : Wire.PresentPair → Shared.State → Prop

/-- Status and any optional tag select the typed owner before companion buffers. -/
def TypedSharedCall.readResult (call : TypedSharedCall) : Wire.ResultCompletion :=
  Wire.completeNativeOwner (.shared call.optional) call.status call.read

/-- The generated caller keeps the typed result local until the whole group is ready. -/
def TypedSharedCall.completion (call : TypedSharedCall) : Output.Completion :=
  Output.complete call.readResult call.prefixes

/-- A present, already admitted slot transfers its existing credit. The
producer supplies the signed view and shared backing at the original object. -/
structure TypedTransferReady (call : TypedSharedCall) (commonBacking : Nat → Prop)
    (original : Wire.PresentPair) (before : World) : Prop where
  /-- The active result selects this exact pair. -/
  admitted : call.readResult = .accepted (some (.owned (.shared original)))
  /-- The producer moves this invocation's credit on the original allocation. -/
  credit : call.transfers original (before original.objectWord)
  /-- The transferred credit is included in that allocation's ordinary owners. -/
  counted : 0 < (before original.objectWord).owners
  /-- The original allocation carries a genuine shared header. -/
  backing : commonBacking original.objectWord

/-- Stages of a single result transfer in the caller. -/
inductive Settlement where
  | inFlight
  | published
  | released
  deriving DecidableEq, Repr

/-- Factory admission carries the original typed view and that invocation's
genuine transfer into erased completion. -/
structure FactoryOwnerReady (call : FactoryCall) (commonBacking : Nat → Prop)
    (original : Wire.PresentPair) (before : World) : Prop where
  /-- The producer supplies a declared and counted transfer at this pair. -/
  transfer : FactoryTransferReady call commonBacking original before
  /-- Factory completion selected the active union arm and accepted this pair. -/
  accepted : call.completion = .accepted (some (.owned (.shared original)))

/-- Erased completion selects directly from the admitted pair. It may change
the table while keeping the credit and allocation fixed. Failure consumes
that same credit through the common header. -/
inductive FactoryProjectionStep (call : FactoryCall) (commonBacking : Nat → Prop)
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

/-- Settle one incoming credit using the boundary's custody witness and grouped
completion. Publication and release both end the invocation's custody. -/
inductive TransferStep (completion : Output.Completion) (custody : World → Prop)
    (limit : Nat) (original : Wire.PresentPair) : Settlement → World → Settlement → World → Prop where
  | publish (ready : custody before)
      (completed : completion = .success (some (.owned (.shared original))) counts) :
      TransferStep completion custody limit original .inFlight before .published before
  | reject (ready : custody before)
      (completed : completion = .failure error (some (.shared original)))
      (step : StepAt limit original.objectWord .releaseStrong before after) :
      TransferStep completion custody limit original .inFlight before .released after

/-- A generated typed transfer obtains its custody from the active typed slot. -/
abbrev TypedTransferStep (call : TypedSharedCall) (commonBacking : Nat → Prop) (limit : Nat)
    (original : Wire.PresentPair) :=
  TransferStep call.completion (TypedTransferReady call commonBacking original) limit original

/-- A first bad buffer leaves the complete group unpublished. Release the
typed owner using the credit and object address from the active slot. -/
theorem settle_typed_late_output (ready : TypedTransferReady call commonBacking original before)
    (validEarlier : ∀ buffer ∈ earlier, buffer.Valid)
    (badCheck : Output.acquirePrefix bad = .error error)
    (prefixes : call.prefixes = earlier ++ bad :: later) :
    ∃ after, call.completion = .failure error (some (.shared original)) ∧
      TypedTransferStep call commonBacking limit original .inFlight before .released after := by
  have failed : call.completion = .failure error (some (.shared original)) := by
    rw [TypedSharedCall.completion, ready.admitted, prefixes]
    exact Output.complete_first_buffer_error validEarlier badCheck later
  exact ⟨_, failed, .reject ready failed (StepAt.ofLocal (.releaseStrong ready.counted))⟩

/-- Valid companion buffers publish their checked counts and the transferred
pair, leaving the credit on the original allocation. -/
theorem publish_typed_output (ready : TypedTransferReady call commonBacking original before)
    (valid : ∀ buffer ∈ call.prefixes, buffer.Valid) :
    call.completion = .success (some (.owned (.shared original))) (call.prefixes.map Output.Prefix.written) ∧
      TypedTransferStep call commonBacking limit original .inFlight before .published before := by
  have completed := Output.complete_success_iff.mpr ⟨ready.admitted, valid, rfl⟩
  exact ⟨completed, .publish ready completed⟩

/-- Releasing this result decrements one credit on its own key and frames
all other allocation states for this count transition. -/
theorem TransferStep.released_effect (settled : TransferStep completion custody limit original start before .released after) :
    (after original.objectWord).strong + 1 = (before original.objectWord).strong ∧
      ∀ other, other ≠ original.objectWord → after other = before other := by
  cases settled with
  | reject _ _ step => exact ⟨step.release_decrements, step.frame⟩

/-- No later settlement can consume the same transfer after either outcome. -/
theorem no_repeat_settlement (ended : start ≠ .inFlight) :
    ¬ TransferStep completion custody limit original start before next after := by
  intro step
  cases step <;> exact ended rfl

/-- Publication moves the original credit without adding a count. -/
theorem TransferStep.published_keeps_counts
    (settled : TransferStep completion custody limit original start before .published after) : after = before := by
  cases settled
  rfl

/-- Calls without successful complete transfers cannot settle a strong credit. -/
theorem no_untransferred_settlement (noCredit : ¬ custody before) :
    ¬ TransferStep completion custody limit original start before next after := by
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

/-- Count and destructor events that do not create or consume a pending credit. -/
def ledgerNeutral : Shared.Action → Prop
  | .retainStrong | .releaseStrong | .retainWeak | .releaseWeak | .finishDestruction => True
  | .acquireForUpgrade | .lookupSucceeded | .lookupFailed => False

/-- An ordinary event uses the existing local count and anchor rules at its
allocation, with no change to the invocation ledger. -/
structure CountDuringPromotion (limit control : Nat) (action : Shared.Action)
    (before after : PromotionState) : Prop where
  /-- Only acquisition or completion may operate on pending credits. -/
  neutral : ledgerNeutral action
  /-- Other allocations keep their count snapshots. -/
  step : StepAt limit control action before.counts after.counts
  /-- Ordinary events leave every invocation's ledger entry unchanged. -/
  ledgerUnchanged : after.ledger = before.ledger

/-- The ordinary event route cannot bypass the invocation ledger for a CAS
or either lookup outcome. -/
theorem promotion_actions_require_ledger {limit control : Nat} {before after : PromotionState} :
    (¬ CountDuringPromotion limit control .acquireForUpgrade before after) ∧
    (¬ CountDuringPromotion limit control .lookupSucceeded before after) ∧
    (¬ CountDuringPromotion limit control .lookupFailed before after) :=
  ⟨fun event => event.neutral, fun event => event.neutral, fun event => event.neutral⟩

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
  | count {control : Nat} {action : Shared.Action}
      (counted : CountDuringPromotion limit control action before after) :
      PromotionStep context limit before after
  | finish (finished : FinishPromotion context limit attempt before result after) :
      PromotionStep context limit before after

/-- Finite interleaving of promotion and ledger-neutral count events. -/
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
  | count counted => rw [counted.ledgerUnchanged, settled]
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
  | count counted =>
    rw [counted.ledgerUnchanged] at entry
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

private theorem shortPrefix_valid : ∀ buffer ∈ [shortPrefix], buffer.Valid := by
  intro buffer member
  rcases List.mem_singleton.mp member with rfl
  exact ⟨by decide, fun _ _ => rfl⟩

private def factory : FactoryCall :=
  ⟨tableIdentity, identity, 1, fun () => original.toRaw,
    fun record _ => record = original⟩

/-- The second allocation may hold its own pending promotion concurrently. -/
private def world (owners : Nat) : World :=
  fun key => if key = 7 then ⟨owners, 0, 1, .live⟩ else
    if key = 8 then ⟨1, 1, 1, .live⟩ else Shared.State.initial

private theorem factory_ready (nonzero : 0 < owners) :
    FactoryTransferReady factory sharedBacking original (world owners) :=
  ⟨⟨1, rfl⟩, rfl, rfl, nonzero, Or.inl rfl⟩

example : FactoryOwnerReady factory sharedBacking original (world 1) :=
  ⟨factory_ready (by decide), rfl⟩

example : ¬ FactoryRejection factory sharedBacking 4 original (world 1) after := by
  intro settlement
  obtain ⟨_, rejected⟩ := settlement.rejected
  cases rejected

private def wrongIdentityFactory : FactoryCall := { factory with expected := ⟨3, 2⟩ }

example : ∃ after,
    FactoryRejection wrongIdentityFactory sharedBacking 4 original (world 1) after ∧
    (after 7).strong + 1 = (world 1 7).strong ∧ after 8 = world 1 8 := by
  have ready : FactoryTransferReady wrongIdentityFactory sharedBacking original (world 1) :=
    ⟨⟨1, rfl⟩, rfl, rfl, by decide, Or.inl rfl⟩
  obtain ⟨after, release, strong, frame⟩ :=
    settle_rejected_factory_transfer (limit := 4) ready (error := .wrongIdentity) rfl
  exact ⟨after, release, strong, frame 8 (by decide)⟩

private def expiredWorld : World := update (world 1) 7 ⟨0, 0, 1, .destroyed⟩

private def failedFactory : FactoryCall := { factory with status := -5 }
private def incompleteFactory : FactoryCall :=
  { factory with read := fun () => { original.toRaw with tableWord := none } }
private def nullFactory : FactoryCall := { factory with read := fun () => Wire.RawPair.null }

example : failedFactory.completion = .rejected (.native 5) none ∧
    incompleteFactory.completion = .rejected .malformedPair none ∧
    nullFactory.completion = .rejected .requiredPairAbsent none := ⟨rfl, rfl, rfl⟩

example : ¬ FactoryTransferReady failedFactory sharedBacking original before := by
  rintro ⟨⟨code, active⟩, _⟩
  change Int.negSucc 4 = Int.ofNat code at active
  cases active
example : ¬ FactoryTransferReady incompleteFactory sharedBacking original before :=
  fun ready => by cases ready.admitted
example : ¬ FactoryTransferReady nullFactory sharedBacking original before :=
  fun ready => by cases ready.admitted

/-!
The generated fixture dispatches through a separate receiver. The typed
return carries the provider's selected table on key 7. Key 8 has a live
owner and an unrelated pending promotion, so count arithmetic alone cannot
identify the returned credit.
-/

private def typedOriginal : Wire.PresentPair := ⟨7, 11⟩

private def typedCall : TypedSharedCall :=
  ⟨true, 1, fun () => .present typedOriginal, [shortPrefix, badPrefix], fun pair _ => pair = typedOriginal⟩

private theorem typed_ready : TypedTransferReady typedCall sharedBacking typedOriginal (world 1) :=
  ⟨rfl, rfl, by decide, Or.inl rfl⟩

/-- The bad conversion releases the returned owner while the earlier prefix
stays unpublished. The count event frames the other live allocation. -/
example : ∃ after,
    typedCall.completion = .failure (.element 7) (some (.shared typedOriginal)) ∧
    (after 7).strong + 1 = (world 1 7).strong ∧ after 8 = world 1 8 ∧
    (∀ next, ¬ TypedTransferStep typedCall sharedBacking 4 typedOriginal .released after .released next) := by
  obtain ⟨after, failed, settled⟩ :=
    settle_typed_late_output (limit := 4) typed_ready shortPrefix_valid (bad := badPrefix) rfl (later := []) rfl
  exact ⟨after, failed, settled.released_effect.1, settled.released_effect.2 8 (by decide),
    fun _ => no_repeat_settlement (by decide)⟩

private def typedSuccess : TypedSharedCall := { typedCall with prefixes := [shortPrefix] }

/-- Success preserves both words of the selected pair and the incoming count. -/
example : typedSuccess.completion = .success (some (.owned (.shared typedOriginal))) [1] ∧
    TypedTransferStep typedSuccess sharedBacking 4 typedOriginal .inFlight (world 1) .published (world 1) :=
  publish_typed_output ⟨rfl, rfl, typed_ready.counted, typed_ready.backing⟩ shortPrefix_valid

/-- Absence still checks the bad buffer. An invalid tag or negative status
skips buffers and leaves the typed caller without an owner to settle. -/
example (inactive : Unit → Wire.PresentPair) :
    let absent := { typedCall with read := fun () => ⟨0, inactive⟩ }
    let invalid := { typedCall with read := fun () => ⟨2, inactive⟩ }
    let failed := { typedCall with status := -5 }
    absent.completion = .failure (.element 7) none ∧
      invalid.completion = .failure (.result .invalidTag) none ∧
      failed.completion = .failure (.result (.native 5)) none ∧
      (∀ next, ¬ TypedTransferStep absent sharedBacking 4 typedOriginal .inFlight (world 1) .released next) ∧
      (∀ next, ¬ TypedTransferStep invalid sharedBacking 4 typedOriginal .inFlight (world 1) .released next) ∧
      (∀ next, ¬ TypedTransferStep failed sharedBacking 4 typedOriginal .inFlight (world 1) .released next) := by
  refine ⟨rfl, rfl, rfl, ?_, ?_, ?_⟩
  all_goals
    intro next
    exact no_untransferred_settlement (fun ready => by cases ready.admitted)

/-!
## Weak decode and query at the admitted control

Both retained allocations start expired with the same count. The borrowed
lender denotes 7. A retain at 8 cannot justify a successful decode at 7.
-/

private def expiredPair : World := fun _ => ⟨0, 0, 1, .destroyed⟩

private def checkWeak (control : Nat) (requested : Wire.Identity) : Except Wire.Error Unit :=
  if (control = 7 ∨ control = 8) ∧ requested = identity then .ok () else .error .wrongIdentity

private def weakLender : Shared.AdmittedWeakLender checkWeak identity := ⟨7, rfl⟩

private def weakRetainedAt (control : Nat) : World :=
  update expiredPair control ⟨0, 0, 2, .destroyed⟩

private theorem weak_retains_at_source : StepAt 4 7 .retainWeak expiredPair (weakRetainedAt 7) :=
  StepAt.ofLocal (.retainWeak (.inr (by decide)) (by decide))

example : DecodeWeak 4 weakLender (.ok ()) expiredPair (.ok 7) (weakRetainedAt 7) :=
  .acquired rfl (by decide) weak_retains_at_source

example (result : Nat) : ¬ DecodeWeak 4 weakLender (.ok ()) expiredPair (.ok result) (weakRetainedAt 8) := by
  intro decoded
  have count := decoded.acquired_effect.2.2.1
  change 1 = 2 at count
  cases count

example : DecodeWeak 4 weakLender (.error .budgetOutOfRange) expiredPair (.error .budgetOutOfRange) expiredPair :=
  .rejected rfl (by decide)

example : decodeFixtureWeak 4 checkWeak identity none (.ok ()) expiredPair (.error .requiredPairAbsent) expiredPair ∧
    decodeFixtureWeak 4 checkWeak ⟨9, 9⟩ (some 7) (.ok ()) expiredPair (.error .wrongIdentity) expiredPair :=
  ⟨⟨rfl, rfl⟩, ⟨rfl, rfl⟩⟩

example (result : Nat) :
    ¬ decodeFixtureWeak 4 checkWeak identity (some 7) (.ok ()) expiredPair (.ok result) (weakRetainedAt 8) := by
  intro decoded
  have typed : DecodeWeak 4 weakLender (.ok ()) expiredPair (.ok result) (weakRetainedAt 8) := decoded
  have count := typed.acquired_effect.2.2.1
  change 1 = 2 at count
  cases count

private def alternateIdentity : Wire.Identity := ⟨1, 3⟩
private def alternateTable (table : Nat) : Option Wire.Identity :=
  if table = 11 then some alternateIdentity else none
private def weakQueryLookup (control : Nat) (requested : Wire.Identity) : Except Wire.Error Nat :=
  if control = 7 ∧ requested = alternateIdentity then .ok 11 else .error .wrongIdentity
private def weakQueryCatalog : Wire.SharedCatalog alternateTable :=
  ⟨weakQueryLookup, by
    intro control requested table found
    unfold weakQueryLookup at found
    split at found
    · rename_i exactRequest
      obtain rfl : 11 = table := Except.ok.inj found
      simp [alternateTable, exactRequest.2]
    · cases found⟩

example : QueryWeak 4 weakLender weakQueryCatalog identity expiredPair (.ok 7) (weakRetainedAt 7) ∧
    QueryWeak 4 weakLender weakQueryCatalog alternateIdentity expiredPair (.ok 7) (weakRetainedAt 7) :=
  ⟨.acquired rfl (by decide) weak_retains_at_source, .acquired rfl (by decide) weak_retains_at_source⟩

example : QueryWeak 4 weakLender weakQueryCatalog ⟨9, 9⟩ expiredPair (.error .wrongIdentity) expiredPair :=
  .rejected rfl (by decide)

/-- A signed source label cannot authorize a lookup after the last token departs. -/
example : ¬ QueryWeak 4 weakLender weakQueryCatalog ⟨9, 9⟩
    (fun _ => ⟨0, 0, 0, .destroyed⟩) (.error .wrongIdentity) after :=
  fun query => (by decide : ¬ 0 < 0) query.source_retained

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

private theorem ordinary_released : CountDuringPromotion 4 7 .releaseStrong twoPending released :=
  ⟨trivial, StepAt.ofLocal (.releaseStrong (by decide)), rfl⟩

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
      (.count ordinary_released)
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

private def clonedOwner : PromotionState :=
  { onePending with counts := update onePending.counts 7 ⟨2, 1, 1, .live⟩ }

private def clonedWeak : PromotionState :=
  { clonedOwner with counts := update clonedOwner.counts 7 ⟨2, 1, 2, .live⟩ }

private def droppedWeak : PromotionState :=
  { clonedWeak with counts := update clonedWeak.counts 7 ⟨2, 1, 1, .live⟩ }

private def finishedAfterClones : PromotionState :=
  recordAt droppedWeak attempt ⟨3, 0, 1, .live⟩ .settled

private def droppedClone : PromotionState :=
  { finishedAfterClones with counts := update finishedAfterClones.counts 7 ⟨2, 0, 1, .live⟩ }

/-- A strong clone, a weak clone and the release of that extra weak can
interleave with a successful promotion. The original lender remains held.
Another ordinary release after handoff leaves the settled entry terminal. -/
example :
    PromotionTrace weakContext 4 start droppedClone ∧
    (∃ before acquired, PromotionTrace weakContext 4 start before ∧
      PromotionAcquired weakContext 4 attempt before acquired ∧
      PromotionTrace weakContext 4 acquired droppedWeak) ∧
    (∀ result next, ¬ FinishPromotion weakContext 4 attempt droppedClone result next) ∧
    droppedClone.counts 8 = start.counts 8 := by
  have strongClone : CountDuringPromotion 4 7 .retainStrong onePending clonedOwner :=
    ⟨trivial, StepAt.ofLocal (.retainStrong (by decide) (by decide)), rfl⟩
  have weakClone : CountDuringPromotion 4 7 .retainWeak clonedOwner clonedWeak :=
    ⟨trivial, StepAt.ofLocal (.retainWeak (Or.inr (by decide)) (by decide)), rfl⟩
  have weakDrop : CountDuringPromotion 4 7 .releaseWeak clonedWeak droppedWeak :=
    ⟨trivial, StepAt.ofLocal (.releaseWeak (by decide) (Or.inr (by decide))), rfl⟩
  have finished : FinishPromotion weakContext 4 attempt droppedWeak (.published original) finishedAfterClones :=
    .handoff rfl rfl rfl (StepAt.ofLocal (.lookupSucceeded (by decide))) rfl
  have strongDrop : CountDuringPromotion 4 7 .releaseStrong finishedAfterClones droppedClone :=
    ⟨trivial, StepAt.ofLocal (.releaseStrong (by decide)), rfl⟩
  have beforeFinish : PromotionTrace weakContext 4 start droppedWeak :=
    .append (.append (.append (.append .nil (.acquire first_acquired)) (.count strongClone)) (.count weakClone))
      (.count weakDrop)
  exact ⟨.append (.append beforeFinish (.finish finished)) (.count strongDrop),
    finished.from_acquisition beforeFinish rfl,
    fun _ _ => (finished.no_replay (acquired := start) (.append .nil (.count strongDrop))).2, rfl⟩

private def rejectedPending : PromotionState :=
  recordAt start rejectedAttempt ⟨1, 1, 1, .live⟩ (.pending rejectedAttempt.expected)

private def pendingAlone : PromotionState :=
  { rejectedPending with counts := update rejectedPending.counts 7 ⟨0, 1, 1, .live⟩ }

private def finalRollback : PromotionState :=
  recordAt pendingAlone rejectedAttempt ⟨0, 0, 1, .destroying true⟩ .settled

private def destroyedAfterRollback : PromotionState :=
  { finalRollback with counts := update finalRollback.counts 7 ⟨0, 0, 1, .destroyed⟩ }

/-- Releasing the last ordinary owner leaves a pending credit. Its failed
lookup starts destruction while the sole borrowed weak token remains held. -/
example :
    PromotionTrace weakContext 4 start destroyedAfterRollback ∧
    (∀ next, ¬ StepAt 4 7 .releaseWeak finalRollback.counts next) ∧
    destroyedAfterRollback.counts 8 = start.counts 8 := by
  have acquired : PromotionAcquired weakContext 4 rejectedAttempt start rejectedPending :=
    ⟨rfl, Or.inl rfl, rfl, StepAt.ofLocal (.acquireForUpgrade (by decide) (by decide) (by decide)), rfl⟩
  have lastOwner : CountDuringPromotion 4 7 .releaseStrong rejectedPending pendingAlone :=
    ⟨trivial, StepAt.ofLocal (.releaseStrong (by decide)), rfl⟩
  have finished : FinishPromotion weakContext 4 rejectedAttempt pendingAlone (.rejected .wrongIdentity) finalRollback :=
    .rollback rfl rfl rfl (StepAt.ofLocal (.lookupFailed (by decide))) rfl
  have destroyed : CountDuringPromotion 4 7 .finishDestruction finalRollback destroyedAfterRollback :=
    ⟨trivial, StepAt.ofLocal (.finishDestruction rfl), rfl⟩
  exact ⟨.append (.append (.append (.append .nil (.acquire acquired)) (.count lastOwner)) (.finish finished)) (.count destroyed),
    fun _ => finished.rollback_retains_weak_anchor rfl rfl, rfl⟩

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
