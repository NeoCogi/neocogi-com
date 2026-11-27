import ComProof.Borrow

/-!
# Completion of COM calls

This model starts with abstract raw words, an abstract lookup of a readable
table's interface identity, and a native success or error status. It checks
which capability, if any, the receiver can adopt and which cleanup obligation
follows a rejected result. The lawful lender, ownership policy of a transferred
token, readable backing, and foreign code lifetime are premises. No memory
layout, pointer provenance, provider implementation, or actual deallocation is
proved by these definitions.

## Rust correspondence

`ComRaw::null`, `is_null`, and `is_present` in `crates/core/src/raw_handle.rs`
describe the pair shapes that `inspectPair` receives. Rust checks shape before
`raw::__nc_validate_iunknown_interface` in `crates/core/src/ptr.rs` reads the
table's exact identity. A full pair still needs readable backing and a lawful
owner or lender.

On a full pair, the model's optional lookup represents Rust's separate check
for a null identity pointer. Rust reports `NC_E_POINTER` for missing identity.
The model's `.wrongIdentity` groups the distinct IID and signature errors.

`completeResult` models checked completion before the SDK applies a direct
Rust return projection. `safe_wrapper_method_body` in
`crates/idl/src/codegen/interface.rs` checks the native status before reading
the output. The checked constructors on `ComRef`, `ComMut`, and `ComPtr` in
`crates/core/src/ptr.rs` perform the shape and identity checks for the declared
contract. `ComBox::__nc_from_raw_owned_checked` in `crates/core/src/boxed.rs`
also selects canonical dispatch for a required boxed owner returned by a
factory. The model abstracts the checked policies without specifying which
return forms NCIDL admits. The direct caller projection is a separate step.
-/

namespace ComProof.Wire

open Borrow (Access)

/-- Exact identity comprises the nominal IID and the complete signature digest. -/
structure Identity where
  iid : Nat
  digest : Nat
  deriving DecidableEq, Repr

/-- An absent word models null. A present word is a symbolic address. -/
structure RawPair where
  objectWord : Option Nat
  tableWord : Option Nat
  deriving DecidableEq, Repr

def RawPair.null : RawPair := ⟨none, none⟩

/-- A shape-checked pair has both words. Identity is checked separately. -/
structure PresentPair where
  objectWord : Nat
  tableWord : Nat
  deriving DecidableEq, Repr

def PresentPair.toRaw (pair : PresentPair) : RawPair :=
  ⟨some pair.objectWord, some pair.tableWord⟩

inductive PairCheck where
  | absent
  | malformed
  | exact (pair : PresentPair)
  | missingIdentity (pair : PresentPair)
  | wrongIdentity (pair : PresentPair)
  deriving DecidableEq, Repr

/-- Check both words before looking up metadata in a readable common table.
    `none` identifies a null identity pointer. Keeping the complete pair makes
    its declared cleanup available to the owner decoder. -/
def inspectPair (identityAt : Nat → Option Identity) (expected : Identity) : RawPair → PairCheck
  | ⟨none, none⟩ => .absent
  | ⟨some objectWord, some tableWord⟩ =>
      let pair : PresentPair := ⟨objectWord, tableWord⟩
      match identityAt tableWord with
      | none => .missingIdentity pair
      | some actual => if actual = expected then .exact pair else .wrongIdentity pair
  | _ => .malformed

/-- The exact branch captures the contract checked by
`raw::__nc_validate_iunknown_interface`. That Rust helper validates in place,
and a borrowed wrapper keeps the supplied words. Boxed adoption can later
select a different canonical table for the same object. -/
theorem exact_pair_preserves_words_and_identity
    {identityAt : Nat → Option Identity} {expected : Identity} {raw : RawPair} {pair : PresentPair}
    (checked : inspectPair identityAt expected raw = .exact pair) :
    raw = pair.toRaw ∧ identityAt pair.tableWord = some expected := by
  rcases raw with ⟨objectWord, tableWord⟩
  cases objectWord with
  | none => cases tableWord <;> simp [inspectPair] at checked
  | some objectWord =>
      cases tableWord with
      | none => simp [inspectPair] at checked
      | some tableWord =>
          cases identity : identityAt tableWord with
          | none => simp [inspectPair, identity] at checked
          | some actual =>
              by_cases exactIdentity : actual = expected
              · simp [inspectPair, identity, exactIdentity] at checked
                subst pair
                exact ⟨rfl, identity.trans (congrArg some exactIdentity)⟩
              · simp [inspectPair, identity, exactIdentity] at checked

inductive NativeStatus where
  | success
  | failure (code : Nat)
  deriving DecidableEq, Repr

/-- Internal error causes. Rust can use one status code for distinct causes. -/
inductive Error where
  | native (code : Nat)
  | malformedPair
  | missingIdentity
  | wrongIdentity
  | requiredPairAbsent
  | ownerHandshake
  | visitorCardinality
  deriving DecidableEq, Repr

inductive OwnerPolicy where
  | shared
  | boxed
  deriving DecidableEq, Repr

/-- The declaration selects ownership policy or borrow permission. The raw pair
    does not classify a pointer's backing. -/
inductive ResultKind where
  | borrowed (access : Access)
  | owned (policy : OwnerPolicy)
  deriving DecidableEq, Repr

structure OwnerToken where
  policy : OwnerPolicy
  pair : PresentPair
  deriving DecidableEq, Repr

inductive Capability where
  | borrowed (access : Access) (pair : PresentPair)
  | owned (token : OwnerToken)
  deriving DecidableEq, Repr

structure ResultCompletion where
  result : Except Error (Option Capability)
  /-- At most one rejected transfer. It must be released through its declared policy. -/
  rejectedOwner : Option OwnerToken

/-- The supplier provides readable common tables and a canonical catalog for each
known boxed allocation. A selected canonical word carries its exact identity. -/
structure TableLookup where
  /-- Identity advertised by a readable table, or `none` for a null identity pointer. -/
  suppliedIdentity : Nat → Option Identity
  /-- Lookup in the immutable catalog of an already-established boxed backing. -/
  boxedCanonical : Nat → (expected : Identity) →
    Except Error { table : Nat // suppliedIdentity table = some expected }

/-- Native failure supplies no result. Only rejected complete owned pairs carry
    cleanup. Borrowed results leave ownership with the lender. -/
def completeResult (tables : TableLookup) (expected : Identity)
    (optional : Bool) (kind : ResultKind) (status : NativeStatus) (raw : RawPair) :
    ResultCompletion :=
  match status with
  | .failure code => ⟨.error (.native code), none⟩
  | .success =>
      match inspectPair tables.suppliedIdentity expected raw with
      | .absent =>
          if optional then ⟨.ok none, none⟩ else ⟨.error .requiredPairAbsent, none⟩
      | .malformed => ⟨.error .malformedPair, none⟩
      | .exact pair =>
          match kind with
          | .borrowed access => ⟨.ok (some (.borrowed access pair)), none⟩
          | .owned .shared => ⟨.ok (some (.owned ⟨.shared, pair⟩)), none⟩
          | .owned .boxed =>
              match tables.boxedCanonical pair.objectWord expected with
              | .ok table => ⟨.ok (some (.owned ⟨.boxed, { pair with tableWord := table.val }⟩)), none⟩
              | .error error => ⟨.error error, some ⟨.boxed, pair⟩⟩
      | .missingIdentity pair => reject .missingIdentity pair
      | .wrongIdentity pair => reject .wrongIdentity pair
where
  /-- The declaration determines cleanup for a rejected complete pair. -/
  reject (error : Error) (pair : PresentPair) : ResultCompletion :=
    match kind with
    | .borrowed _ => ⟨.error error, none⟩
    | .owned policy => ⟨.error error, some ⟨policy, pair⟩⟩

/-- The checked getter's status branch in `safe_wrapper_method_body` returns
before `assume_init`. The model expresses independence from the raw output
words. It has no model of actual uninitialized memory. -/
theorem failed_result_ignores_output (tables : TableLookup) (expected : Identity)
    (optional : Bool) (kind : ResultKind) (code : Nat) (raw : RawPair) :
    completeResult tables expected optional kind (.failure code) raw =
      ⟨.error (.native code), none⟩ := rfl

/-- The `__nc_from_raw_optional_borrowed_checked` and
`ComPtr::__nc_from_raw_optional_owned_checked` Rust constructors recognize
both-null as `Ok(None)` after a successful call. -/
theorem optional_absence_is_success (tables : TableLookup) (expected : Identity)
    (kind : ResultKind) :
    (completeResult tables expected true kind .success RawPair.null).result =
      .ok none := rfl

/-- Required checked constructors reject absent pairs through the shape checks.
Rust can report `NC_E_POINTER` for either required absence or half-null. -/
theorem required_absence_is_rejected (tables : TableLookup) (expected : Identity)
    (kind : ResultKind) :
    (completeResult tables expected false kind .success RawPair.null).result =
      .error .requiredPairAbsent := rfl

/-- Checked absence requires all three conditions. A direct optional `ComPtr`
projection can also expose a checked error as `None` in the Rust wrapper. -/
theorem checked_absence_iff_successful_optional_null (tables : TableLookup)
    (expected : Identity) (optional : Bool) (kind : ResultKind) (status : NativeStatus)
    (raw : RawPair) :
    (completeResult tables expected optional kind status raw).result = .ok none ↔
      status = .success ∧ optional = true ∧ raw = RawPair.null := by
  cases status with
  | failure _ => simp [completeResult]
  | success =>
      rcases raw with ⟨objectWord, tableWord⟩
      cases objectWord with
      | none => cases tableWord <;> cases optional <;>
          simp [completeResult, inspectPair, RawPair.null]
      | some objectWord =>
          cases tableWord with
          | none => simp [completeResult, inspectPair, RawPair.null]
          | some tableWord =>
              cases identity : tables.suppliedIdentity tableWord with
              | none => cases kind <;> simp [completeResult, inspectPair, identity, RawPair.null, completeResult.reject]
              | some actual =>
                  by_cases exactIdentity : actual = expected <;>
                    cases kind with
                    | borrowed _ => simp [completeResult, inspectPair, identity, exactIdentity, RawPair.null, completeResult.reject]
                    | owned policy =>
                        cases policy with
                        | shared => simp [completeResult, inspectPair, identity, exactIdentity, RawPair.null, completeResult.reject]
                        | boxed =>
                            cases canonical : tables.boxedCanonical objectWord expected <;>
                              simp [completeResult, inspectPair, identity, exactIdentity, canonical, RawPair.null, completeResult.reject]

/-- The borrowed constructors build `ComRef` or `ComMut` without retaining or
releasing an owner. Failure also leaves ownership with the lender. -/
theorem borrowed_result_has_no_owned_effect (tables : TableLookup)
    (expected : Identity) (optional : Bool) (access : Access) (status : NativeStatus)
    (raw : RawPair) :
    (completeResult tables expected optional (.borrowed access) status raw).rejectedOwner =
      none ∧ ∀ token,
        (completeResult tables expected optional (.borrowed access) status raw).result ≠
          .ok (some (.owned token)) := by
  cases status with
  | failure _ => simp [completeResult]
  | success =>
      cases pairCheck : inspectPair tables.suppliedIdentity expected raw <;>
        cases optional <;> simp [completeResult, pairCheck, completeResult.reject]

/-- The Rust shared constructor releases a rejected transfer through its table.
The boxed constructor calls `NcBoxedLifetimeState::release` for known boxed
backing. `rejectedOwner` records the cleanup to perform. It assumes the
producer supplied the declared kind of owner. -/
theorem owned_identity_rejection_keeps_declared_policy
    {tables : TableLookup} {expected : Identity} {raw : RawPair} {pair : PresentPair}
    (wrong : inspectPair tables.suppliedIdentity expected raw = .wrongIdentity pair)
    (optional : Bool) (policy : OwnerPolicy) :
    completeResult tables expected optional (.owned policy) .success raw =
      ⟨.error .wrongIdentity, some ⟨policy, pair⟩⟩ := by
  simp [completeResult, wrong, completeResult.reject]

/-- Missing identity on a full transfer still leaves one owner to release. -/
theorem owned_missing_identity_keeps_declared_policy
    {tables : TableLookup} {expected : Identity} {raw : RawPair} {pair : PresentPair}
    (missing : inspectPair tables.suppliedIdentity expected raw = .missingIdentity pair)
    (optional : Bool) (policy : OwnerPolicy) :
    completeResult tables expected optional (.owned policy) .success raw =
      ⟨.error .missingIdentity, some ⟨policy, pair⟩⟩ := by
  simp [completeResult, missing, completeResult.reject]

/-- The canonical table can differ from the supplied address. The adoption
keeps the object word and transfers the existing owner without a second retain.
See `ComBox::__nc_from_raw_owned_checked` and `try_box_cast`. -/
theorem boxed_adoption_uses_canonical_table
    (checked : inspectPair tables.suppliedIdentity expected raw = .exact pair)
    (canonical : tables.boxedCanonical pair.objectWord expected = .ok table)
    (optional : Bool) :
    completeResult tables expected optional (.owned .boxed) .success raw =
      ⟨.ok (some (.owned ⟨.boxed, { pair with tableWord := table.val }⟩)), none⟩ := by
  simp [completeResult, checked, canonical]

/-- Boxed success certifies the identity of the table actually adopted. -/
theorem boxed_adoption_preserves_selected_identity
    (optional : Bool)
    (adopted : (completeResult tables expected optional (.owned .boxed) .success raw).result =
      .ok (some (.owned token))) :
    tables.suppliedIdentity token.pair.tableWord = some expected := by
  cases checked : inspectPair tables.suppliedIdentity expected raw with
  | absent => cases optional <;> simp [completeResult, checked] at adopted
  | malformed | missingIdentity | wrongIdentity =>
      simp [completeResult, checked, completeResult.reject] at adopted
  | exact pair =>
      cases canonical : tables.boxedCanonical pair.objectWord expected with
      | error => simp [completeResult, checked, canonical] at adopted
      | ok selected =>
          simp [completeResult, checked, canonical] at adopted
          subst token
          exact selected.property

/-- Even an incoming table with the correct advertised identity can fail the
canonical lookup. The rejection carries the one declared boxed cleanup. This
is the `Err` branch after `try_box_cast` in `ComBox::__nc_from_raw_owned_checked`. -/
theorem canonical_rejection_keeps_boxed_cleanup
    (checked : inspectPair tables.suppliedIdentity expected raw = .exact pair)
    (canonical : tables.boxedCanonical pair.objectWord expected = .error error)
    (optional : Bool) :
    completeResult tables expected optional (.owned .boxed) .success raw =
      ⟨.error error, some ⟨.boxed, pair⟩⟩ := by
  simp [completeResult, checked, canonical]

inductive OwnerCompletion where
  | accepted
  | returned (code : Nat) (originals : List PresentPair)
  deriving DecidableEq, Repr

/-- The caller keeps the pre-call words. Every success slot must be null. On
    failure every slot must match both original words, in declaration order.
    This comparison is about words. The raw provider's contract also requires
    the exact original live owners on every ordinary failure. -/
def completeOwners (originals : List PresentPair) (status : NativeStatus)
    (slots : List RawPair) : Except Error OwnerCompletion :=
  match status with
  | .success =>
      if slots = originals.map (fun _ => RawPair.null) then .ok .accepted
      else .error .ownerHandshake
  | .failure code =>
      if slots = originals.map PresentPair.toRaw then .ok (.returned code originals)
      else .error .ownerHandshake

theorem owner_success_iff_all_slots_cleared (originals : List PresentPair)
    (slots : List RawPair) :
    completeOwners originals .success slots = .ok .accepted ↔
      slots = originals.map (fun _ => RawPair.null) := by
  by_cases cleared : slots = originals.map (fun _ => RawPair.null) <;>
    simp [completeOwners, cleared]

theorem owner_failure_iff_all_original_words_match (originals returned : List PresentPair)
    (code returnedCode : Nat) (slots : List RawPair) :
    completeOwners originals (.failure code) slots = .ok (.returned returnedCode returned) ↔
      slots = originals.map PresentPair.toRaw ∧ returnedCode = code ∧ returned = originals := by
  by_cases restored : slots = originals.map PresentPair.toRaw
  · simp [completeOwners, restored, eq_comm]
  · simp [completeOwners, restored]

/-- A ghost identity distinguishes allocations even when they occupy the same
address at different times. The pair records the original view separately. -/
structure LiveBox where
  allocation : Nat
  incoming : PresentPair
  deriving DecidableEq, Repr

/-- The provider's original owner group is tracked until commit. A relay records
which tokens entered downstream dispatch. Once its slots are verified clear,
it still has output to acquire. Rust represents both relay states with
`OwnerPhase::InFlight`. -/
inductive OwnerGroup where
  | pending (inputs : List LiveBox)
  | relaying (inputs : List LiveBox)
  | acquiring
  | committed
  deriving DecidableEq, Repr

/-- One policy step in the generated consuming adapter. A raw relay error may
return to pending only with the same live owner group. That equality is a
downstream contract premise. Matching slot words alone cannot supply it. -/
inductive OwnerStep : OwnerGroup → OwnerGroup → Prop where
  | commit : OwnerStep (.pending inputs) .committed
  | relay : OwnerStep (.pending inputs) (.relaying inputs)
  | relayError : returned = inputs → OwnerStep (.relaying inputs) (.pending returned)
  | relaySuccess : OwnerStep (.relaying inputs) .acquiring
  | finishOutput : OwnerStep .acquiring .committed

/-- An execution starts with the group supplied by the caller. -/
inductive OwnerHistory (originals : List LiveBox) : OwnerGroup → Prop where
  | start : OwnerHistory originals (.pending originals)
  | step : OwnerHistory originals before → OwnerStep before after → OwnerHistory originals after

/-- A pending group holds exactly the original live tokens in order. A relaying
group records those tokens at dispatch. Generated local rejection leaves the
slots in place. Relay rejection relies on the downstream live-owner contract. -/
theorem pending_tokens_are_original (history : OwnerHistory originals phase) :
    match phase with
    | .pending inputs | .relaying inputs => inputs = originals
    | .acquiring | .committed => True := by
  induction history with
  | start => rfl
  | step _ next ih =>
      cases next with
      | commit | relaySuccess | finishOutput => trivial
      | relay => exact ih
      | relayError same => exact same.trans ih

/-- At the Rust thunk's completion check an error may return only while
pending and success only after commit. Output acquisition failure leaves
the relay in flight so a caught panic permits neither completion. -/
def ownerStatusAllowed : OwnerGroup → NativeStatus → Bool
  | .pending _, .failure _ | .committed, .success => true
  | _, _ => false

theorem relay_output_cannot_publish_status (status : NativeStatus) :
    ownerStatusAllowed .acquiring status = false := by
  cases status <;> rfl

theorem rejection_has_original_live_owners (history : OwnerHistory originals phase)
    (allowed : ownerStatusAllowed phase (.failure code) = true) :
    phase = .pending originals := by
  cases phase with
  | pending inputs => exact congrArg OwnerGroup.pending (pending_tokens_are_original history)
  | relaying | acquiring | committed => simp [ownerStatusAllowed] at allowed

/-- Outcomes of a consuming caller after native return. Output validation runs
only after a verified commit. Its cleanup can concern the returned owner only. -/
inductive ConsumingOwnedOutcome where
  | unchangedSlots (code : Nat) (originals : List PresentPair)
  | committed (value : Option Capability)
  | invalidOwnerHandshake
  | invalidCommittedOutput (why : Error) (rejectedOwner : Option OwnerToken)

/-- Settle at least one input owner before reading the required owned result.
This models the generated caller's contract decision, including the distinction
between a recoverable native error and an invalid output after success. -/
def completeConsumingOwned (tables : TableLookup) (expected : Identity)
    (policy : OwnerPolicy) (first : PresentPair) (rest : List PresentPair)
    (status : NativeStatus) (slots : List RawPair) (raw : RawPair) : ConsumingOwnedOutcome :=
  match completeOwners (first :: rest) status slots with
  | .error _ => .invalidOwnerHandshake
  | .ok (.returned code originals) => .unchangedSlots code originals
  | .ok .accepted =>
      let output := completeResult tables expected false (.owned policy) .success raw
      match output.result with
      | .ok value => .committed value
      | .error why => .invalidCommittedOutput why output.rejectedOwner

/-- Given a negative status and exact input slot words, this word-level check
does not inspect the separate output slot. The trusted raw contract provides
the original live owners. -/
theorem consuming_failure_ignores_result_words (first : PresentPair) (rest : List PresentPair)
    (code : Nat) (raw : RawPair) :
    completeConsumingOwned tables expected policy first rest (.failure code)
        ((first :: rest).map PresentPair.toRaw) raw =
      .unchangedSlots code (first :: rest) := by
  simp [completeConsumingOwned, completeOwners]

/-- A committed result is required and owns one transfer of the declared kind. -/
theorem consuming_commit_carries_owned_result
    (committed : completeConsumingOwned tables expected policy first rest status slots raw =
      .committed value) :
    ∃ token, value = some (.owned token) ∧ token.policy = policy := by
  cases handshake : completeOwners (first :: rest) status slots with
  | error => simp [completeConsumingOwned, handshake] at committed
  | ok settled =>
      cases settled with
      | returned _ _ => simp [completeConsumingOwned, handshake] at committed
      | accepted =>
          cases check : inspectPair tables.suppliedIdentity expected raw with
          | absent | malformed | missingIdentity | wrongIdentity =>
              simp [completeConsumingOwned, handshake, completeResult, check, completeResult.reject] at committed
          | exact pair =>
              cases policy with
              | shared =>
                  simp [completeConsumingOwned, handshake, completeResult, check] at committed
                  exact ⟨⟨.shared, pair⟩, committed.symm, rfl⟩
              | boxed =>
                  cases canonical : tables.boxedCanonical pair.objectWord expected with
                  | error => simp [completeConsumingOwned, handshake, completeResult, check, canonical] at committed
                  | ok selected =>
                      simp [completeConsumingOwned, handshake, completeResult, check, canonical] at committed
                      exact ⟨⟨.boxed, { pair with tableWord := selected.val }⟩, committed.symm, rfl⟩

/-- Once success has cleared the input slots, no output can return the
original owners to the caller. A malformed output is a contract violation. -/
theorem accepted_consumption_cannot_return_inputs
    (accepted : completeOwners (first :: rest) status slots = .ok .accepted) :
    completeConsumingOwned tables expected policy first rest status slots raw ≠
      .unchangedSlots code originals := by
  cases decoded : (completeResult tables expected false (.owned policy) .success raw).result <;>
    simp [completeConsumingOwned, accepted, decoded]

/-- A callback records only whether it observed absence or visited a valid loan.
The callable loan belongs to the callback's live region, not this record. -/
inductive Delivery where
  | absent
  | visited
  deriving DecidableEq, Repr

/-- First-entry progress for a synchronous scoped callback. The state carries
an outcome summary. Rust separately stores the visitor's owned result. -/
inductive VisitorProgress where
  | unvisited
  /-- The first pair checked exact and the visitor has yet to return. -/
  | visiting
  /-- Absence, rejection, or a visitor that has returned. -/
  | finished (result : Except Error Delivery)
  /-- A second attempt overrides the first outcome. -/
  | duplicate

/-- An actual callback attempt or the return of its admitted visitor. -/
inductive VisitorEvent where
  | attempt (raw : RawPair)
  | finish

/-- At first entry Rust marks the attempt before validating immutable metadata.
Validation calls no user code, so entry and validation form one model step.
Any later attempt skips validation. A late return from the first visit leaves
duplicate sticky, regardless of the value Rust stores and later drops. -/
def advanceVisitor (identityAt : Nat → Option Identity) (expected : Identity) :
    VisitorProgress → VisitorEvent → Option VisitorProgress
  | .unvisited, .attempt raw =>
      some (match inspectPair identityAt expected raw with
      | .exact _ => .visiting
      | .absent => .finished (.ok .absent)
      | .malformed => .finished (.error .malformedPair)
      | .missingIdentity _ => .finished (.error .missingIdentity)
      | .wrongIdentity _ => .finished (.error .wrongIdentity))
  | _, .attempt _ => some .duplicate
  | .visiting, .finish => some (.finished (.ok .visited))
  | .duplicate, .finish => some .duplicate
  | _, .finish => none

/-- Replay in chronological order. An invalid finish rejects the event list. -/
def replayVisitor (identityAt : Nat → Option Identity) (expected : Identity)
    (progress : VisitorProgress) : List VisitorEvent → Option VisitorProgress
  | [] => some progress
  | event :: rest => do
      let next ← advanceVisitor identityAt expected progress event
      replayVisitor identityAt expected next rest

/-- Apply the status matrix after native return. No pair or live loan remains.
A protocol error cannot undo user effects from the first visitor entry. -/
def completeVisitor (status : NativeStatus) (progress : VisitorProgress) :
    Except Error Delivery :=
  match status, progress with
  | .success, .finished delivery => delivery
  | .failure code, .unvisited => .error (.native code)
  | _, _ => .error .visitorCardinality

/-- Every attempt after first entry skips its raw pair. -/
theorem later_delivery_does_not_validate (progress : VisitorProgress)
    (started : progress ≠ .unvisited) :
    advanceVisitor identityAt expected progress (.attempt raw) = some .duplicate := by
  cases progress <;> simp_all [advanceVisitor]

/-- Further attempts and a late first finish all preserve duplicate. -/
theorem replay_duplicate (events : List VisitorEvent) :
    replayVisitor identityAt expected .duplicate events = some .duplicate := by
  induction events with
  | nil => rfl
  | cons event _ ih => cases event <;> simpa [replayVisitor, advanceVisitor] using ih

/-- A completed record is unchanged only through the end of the replay.
Any further event either marks a duplicate or is an invalid finish. -/
private theorem replay_finished_visited_iff (events : List VisitorEvent)
    (result : Except Error Delivery) :
    replayVisitor identityAt expected (.finished result) events = some (.finished (.ok .visited)) ↔
      events = [] ∧ result = .ok .visited := by
  cases events with
  | nil => simp [replayVisitor]
  | cons event _ => cases event <;> simp [replayVisitor, advanceVisitor, replay_duplicate]

/-- A running checked visit can reach success by finishing once. -/
private theorem replay_visiting_visited_iff (events : List VisitorEvent) :
    replayVisitor identityAt expected .visiting events = some (.finished (.ok .visited)) ↔
      events = [.finish] := by
  cases events with
  | nil => simp [replayVisitor]
  | cons event _ =>
      cases event <;> simp [replayVisitor, advanceVisitor, replay_duplicate, replay_finished_visited_iff]

/-- Successful visitation requires the actual first raw pair to be exact and
the visitor to return. This claim starts at the initial state, before checking
any pair. The synchronous live-lender and callable-pair premises come from Rust. -/
theorem visitor_success_iff_one_checked_delivery (status : NativeStatus)
    (events : List VisitorEvent) :
    (replayVisitor identityAt expected .unvisited events).map (completeVisitor status) =
        some (.ok .visited) ↔
      status = .success ∧ ∃ raw pair,
        events = [.attempt raw, .finish] ∧ inspectPair identityAt expected raw = .exact pair := by
  have accepted : (replayVisitor identityAt expected .unvisited events).map (completeVisitor status) =
        some (.ok .visited) ↔ status = .success ∧
          replayVisitor identityAt expected .unvisited events = some (.finished (.ok .visited)) := by
    cases status <;> cases replayVisitor identityAt expected .unvisited events with
    | none => simp
    | some progress => cases progress <;> simp [completeVisitor]
  rw [accepted]
  apply and_congr_right
  intro _
  cases events with
  | nil => simp [replayVisitor]
  | cons event rest =>
      cases event with
      | finish => simp [replayVisitor, advanceVisitor]
      | attempt raw =>
          cases checked : inspectPair identityAt expected raw <;>
            simp [replayVisitor, advanceVisitor, checked, replay_finished_visited_iff, replay_visiting_visited_iff]
          case exact pair =>
            exact ⟨fun done => ⟨raw, ⟨rfl, done⟩, pair, checked⟩,
              fun ⟨_, ⟨_, done⟩, _, _⟩ => done⟩

/-- The native status is selected as the error's cause only before entry.
Rust can emit the same status value for a native cause and a protocol cause. -/
theorem visitor_native_cause_iff_unvisited (code : Nat) (progress : VisitorProgress) :
    completeVisitor (.failure code) progress = .error (.native code) ↔
      progress = .unvisited := by
  cases progress <;> simp [completeVisitor]

section Examples

private def expected : Identity := ⟨7, 19⟩

private def identityAt : Nat → Option Identity
  | 20 | 21 | 22 => some expected
  | 30 => some ⟨7, 20⟩
  | 31 => some ⟨8, 19⟩
  | _ => none

-- The only catalog entry is table 22 for object 11. Check its identity even
-- when the supplied table already matches the request.
private def tables : TableLookup where
  suppliedIdentity := identityAt
  boxedCanonical := fun objectWord requested =>
    if objectWord = 11 then
      if exact : identityAt 22 = some requested then .ok ⟨22, exact⟩
      else .error .wrongIdentity
    else .error .wrongIdentity

private def firstOwner : PresentPair := ⟨11, 20⟩
private def secondOwner : PresentPair := ⟨12, 21⟩

/-!
## Checking a nullable borrowed result

The raw C result contains exactly these two words. The status is a separate
signed integer. For a full pair the interface identity contains the IID
and ABI signature. These definitions come from `raw_handle.rs`,
`status.rs`, and `metadata/contract.rs` under `crates/core/src`.

```rust
#[repr(C)]
pub struct ComRaw<T: ComInterface + ?Sized> {
    pub object: *mut c_void,
    pub vtable: *const T::VTable,
}

impl<T: ComInterface + ?Sized> ComRaw<T> {
    pub const fn null() -> Self {
        Self {
            object: core::ptr::null_mut(),
            vtable: core::ptr::null(),
        }
    }

    pub const fn is_null(self) -> bool {
        self.object.is_null() && self.vtable.is_null()
    }

    pub const fn is_present(self) -> bool {
        !self.object.is_null() && !self.vtable.is_null()
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NcStatus(i32);

impl NcStatus {
    pub const fn is_ok(self) -> bool {
        self.0 >= 0
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct NcInterfaceId {
    pub iid: NcGuid,
    pub abi_signature: NcAbiDigest,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct NcAbiDigest {
    digest: *const [u8; Self::SHA256_LEN],
}
```

`NcAbiDigest::SHA256_LEN` is `32`. Rust compares the bytes behind the digest
pointer. The Lean `Identity` abstracts those bytes as a symbolic value.

The generated caller allocates an out slot before invoking the native
method. This is the `quote!` template from `safe_wrapper_method_body` in
`crates/idl/src/codegen/interface.rs`. In the branch for an ordinary borrowed
result, `#success` expands to the second excerpt. The error branch precedes
`assume_init`.

```rust
let body = quote! {
    #preparation
    #output_storage
    let #this_local = self.__nc_pointer.as_raw();
    // SAFETY: this view borrows retained interface storage. Prepared input
    // buffers, owner slots and optional output storage remain live for the
    // synchronous call. The provider validates its own object admission.
    let #status_local = unsafe {
        ((*#this_local.vtable).#method_ident)(#this_local.object, #(#arg_names,)* #output_argument)
    };
    #(#owner_checks)*
    if #status_local.is_err() { return ::core::result::Result::Err(#rejection); }
    // ABI success promises initialized output. Acquire owned results before
    // validating mutable buffers so a buffer error cannot leak that result.
    let #result_local = #success;
    #(#buffer_acquisition)*
    // Publish only after all converted outputs, including the result, validated.
    #(#buffer_publication)*
    ::core::result::Result::Ok(#result_local)
};

// SAFETY: native success lends the exact interface
// from this receiver's borrow, which bounds the result.
(unsafe { #nc::#handle::<#interface_ty, #mode>::#decode(#output_local.assume_init()) }) #acquire
```

The Rust methods below are the optional and required checks from
`crates/core/src/ptr.rs`. The optional check accepts both-null first.
The required check reaches `validate_interface`, which rejects every pair
lacking either pointer before it reads the table. Only the success branch
can construct the borrow.

```rust
impl<'a, T: ComInterface + ?Sized, M: ThreadingModel> ComRef<'a, T, M> {
    pub unsafe fn __nc_from_raw_optional_borrowed_checked(raw: ComRaw<T>) -> Result<Option<Self>, NcStatus> {
        if raw.is_null() {
            return Ok(None);
        }
        // SAFETY: The caller retains the live lender and matching threading mode.
        unsafe { Self::__nc_from_raw_borrowed_checked(raw) }.map(Some)
    }

    pub unsafe fn __nc_from_raw_borrowed_checked(raw: ComRaw<T>) -> Result<Self, NcStatus> {
        // SAFETY: the caller supplies readable common storage for the borrow.
        unsafe { raw::validate_interface(raw) }?;
        // SAFETY: the validated pair has the exact contract and unchanged lifetime.
        unsafe { Self::from_raw_borrowed(raw) }.ok_or(NC_E_POINTER)
    }

    pub unsafe fn from_raw_borrowed(raw: ComRaw<T>) -> Option<Self> {
        Some(Self {
            raw: NonNullComRaw::new(raw)?,
            _interface: PhantomData,
            _mode: PhantomData,
        })
    }
}

pub unsafe fn __nc_validate_iunknown_interface(raw: ComRaw<IUnknown>, expected: &NcInterfaceId) -> Result<(), crate::NcStatus> {
    if !raw.is_present() {
        return Err(crate::NC_E_POINTER);
    }
    // SAFETY: the caller grants access to the common prefix and static identity.
    let identity = unsafe { (*raw.vtable).interface_id };
    if identity.is_null() {
        return Err(crate::NC_E_POINTER);
    }
    // SAFETY: non-null identity metadata remains readable by the raw contract.
    let identity = unsafe { &*identity };
    if identity.iid != expected.iid {
        return Err(crate::NC_E_NOINTERFACE);
    }
    if identity.abi_signature != expected.abi_signature {
        return Err(crate::NC_E_ABI_VERSION);
    }
    Ok(())
}

pub unsafe fn validate_interface<T: ComInterface + ?Sized>(raw: ComRaw<T>) -> Result<(), crate::NcStatus> {
    // SAFETY: the interface trait certifies the common table prefix.
    unsafe { __nc_validate_iunknown_interface(raw.cast::<crate::IUnknown>(), &T::INTERFACE_ID) }
}
```

These are the real Rust constructors used to decode an output after a
successful ordinary call. The example supplies pairs that fail the presence
check or encode optional absence, so no pointer is dereferenced.

```rust
use neocogi_com::{ComRaw, ComRef, IUnknown, NC_E_POINTER};

fn main() {
    let absent = ComRaw::<IUnknown>::null();
    let mut byte = 0_u8;
    let half_null = ComRaw::<IUnknown> {
        object: core::ptr::from_mut(&mut byte).cast(),
        vtable: core::ptr::null(),
    };

    // SAFETY: Neither pair is present, so these paths read no backing storage.
    let optional = unsafe { ComRef::<IUnknown>::__nc_from_raw_optional_borrowed_checked(absent) };
    assert!(optional.unwrap().is_none());
    let required = unsafe { ComRef::<IUnknown>::__nc_from_raw_borrowed_checked(absent) };
    assert_eq!(required.unwrap_err(), NC_E_POINTER);
    let malformed = unsafe { ComRef::<IUnknown>::__nc_from_raw_optional_borrowed_checked(half_null) };
    assert_eq!(malformed.unwrap_err(), NC_E_POINTER);
}
```

The first three Lean examples check the same decisions using symbolic words.
Lean names required absence and half-null as distinct reasons for rejection.
Rust reports `NC_E_POINTER` in both cases. The final example gives the same
absent pair a failed native status. The checked result then carries that
failure. In the implementation, `safe_wrapper_method_body` branches on
failure before running any of the Rust decoding calls above.
-/

example : (completeResult tables expected true (.borrowed .shared) .success RawPair.null).result =
    .ok none := rfl

example : (completeResult tables expected false (.borrowed .shared) .success RawPair.null).result =
    .error .requiredPairAbsent := rfl

example : (completeResult tables expected true (.borrowed .shared) .success ⟨some 11, none⟩).result =
    .error .malformedPair := rfl

example : (completeResult tables expected true (.borrowed .shared) (.failure 2) RawPair.null).result =
    .error (.native 2) := rfl

/-! The next examples use symbolic pairs to exercise exact identity,
declared ownership, and canonical boxed dispatch. -/

/-!
### Adopting an owned result

These are the two owned-result constructors from `ptr.rs` and `boxed.rs`.
A rejected shared transfer releases through its supplied common table.
A rejected boxed transfer invokes the boxed destructor/free callbacks.
Successful boxed adoption uses `try_box_cast` to replace the supplied table
with the provider's exact table for the same allocation.

```rust
impl<T: ComInterface + ?Sized, M: ThreadingModel> ComPtr<T, M> {
    pub unsafe fn __nc_from_raw_owned_checked(raw: ComRaw<T>) -> Result<Self, NcStatus> {
        // SAFETY: the caller supplies readable common lifecycle storage.
        if let Err(status) = unsafe { raw::validate_interface(raw) } {
            // SAFETY: a present mismatched interface still owns one common reference.
            unsafe { raw::release(raw) };
            return Err(status);
        }
        // SAFETY: validation proved T and the input transfers ownership unchanged.
        unsafe { Self::from_raw_owned(raw) }.ok_or(NC_E_POINTER)
    }
}

impl<T: ComInterface + ?Sized, M: ThreadingModel> ComBox<T, M> {
    pub unsafe fn __nc_from_raw_owned_checked(raw: ComRaw<T>) -> Result<Self, NcStatus> {
        if !raw.is_present() {
            return Err(NC_E_POINTER);
        }
        // The producer guarantees boxed backing; identity rejection consumes
        // that known boxed owner directly, without selecting a release policy.
        let checked = unsafe { crate::raw::validate_interface(raw) }.and_then(|()| unsafe { try_box_cast(raw.object.cast(), &T::INTERFACE_ID) });
        let table = match checked {
            Ok(table) => table,
            Err(error) => {
                unsafe { NcBoxedLifetimeState::release(raw.object.cast()) };
                return Err(error);
            }
        };
        // SAFETY: both identity authorities agree. Move the sole owner into the
        // canonical view; do not cache the equivalent incoming table or retain.
        unsafe { Self::from_raw_owned(ComRaw { object: raw.object, vtable: table.cast() }) }.ok_or(NC_E_POINTER)
    }
}

pub unsafe fn try_box_cast(control: *mut NcBoxedLifetimeState, requested: &NcInterfaceId) -> Result<*const IUnknownVTable, NcStatus> {
    // SAFETY: the caller proves policy; null remains a documented error input.
    let header = unsafe { control.as_ref() }.ok_or(NC_E_POINTER)?;
    // SAFETY: retained boxed storage keeps its metadata and interface tables live.
    unsafe { try_cast(&*header.type_info, requested) }
}
```

The examples below supply symbolic object and table addresses to exercise
these branches. They assume the foreign allocation matches the declared
ownership policy. A borrowed result instead uses the borrowed validator
above and keeps the supplied pair without a retain or a release.
-/

-- The same two words give different capabilities under different declarations.
example : (completeResult tables expected false (.owned .boxed) .success firstOwner.toRaw).result =
    .ok (some (.owned ⟨.boxed, ⟨11, 22⟩⟩)) := rfl

-- The incoming identity alone cannot manufacture a canonical projection.
example : completeResult tables expected false (.owned .boxed) .success secondOwner.toRaw =
    ⟨.error .wrongIdentity, some ⟨.boxed, secondOwner⟩⟩ := rfl

-- Table 30 matches the request, but the canonical revision on 22 does not.
example : completeResult tables ⟨7, 20⟩ false (.owned .boxed) .success ⟨some 11, some 30⟩ =
    ⟨.error .wrongIdentity, some ⟨.boxed, ⟨11, 30⟩⟩⟩ := rfl

/-!
The test-only `Probe` in `crates/core/src/ptr.rs` keeps the backing on the
stack. Its common table's release callback subtracts one from `references`.
Only the owned check transfers this count. The borrowed check leaves it at one.

```rust
struct Probe {
    /// Live logical references, including transient successful query results.
    references: AtomicU32,
    /// Optional substitute allocation simulating a broken QueryInterface.
    destination: *mut c_void,
}

fn missing_identity_preserves_borrow_and_releases_shared_transfer() {
    let mut source = Probe {
        references: AtomicU32::new(1),
        destination: core::ptr::null_mut(),
    };
    let table = IUnknownVTable { interface_id: core::ptr::null(), ..TABLE };
    let raw = ComRaw {
        object: core::ptr::from_mut(&mut source).cast(),
        vtable: &table,
    };
    // SAFETY: Both words are readable and the borrowed check owns no count.
    assert_eq!(
        unsafe { ComRef::<IUnknown>::__nc_from_raw_optional_borrowed_checked(raw) }.unwrap_err(),
        NC_E_POINTER
    );
    assert_eq!(source.references.load(Ordering::Relaxed), 1);
    // SAFETY: This output transfers the fixture's sole owner. The common release
    // entry remains valid independently of the missing interface metadata.
    assert_eq!(
        unsafe { ComPtr::<IUnknown>::__nc_from_raw_optional_owned_checked(raw) }.unwrap_err(),
        NC_E_POINTER
    );
    assert_eq!(source.references.load(Ordering::Relaxed), 0);
}
```

The boxed admission fixture supplies this table. Rejected input validation
keeps the slot and its sole owner. Rejected output adoption runs the real boxed
allocation's destructor and free callback once each.

```rust
static MISSING_IDENTITY_BOX_TABLE: IUnknownVTable = IUnknownVTable {
    interface_id: core::ptr::null(),
    ..EXCLUSIVE_UNKNOWN_VTABLE
};

// Inside boxed_owner_identity_rejection_preserves_inputs_and_cleans_outputs.
reject::<IUnknown>(&MISSING_IDENTITY_BOX_TABLE, NC_E_POINTER);
```
-/

-- Table 32 is present and readable with a null identity pointer.
example (policy : OwnerPolicy) : completeResult tables expected true (.owned policy) .success ⟨some 11, some 32⟩ =
    ⟨.error .missingIdentity, some ⟨policy, ⟨11, 32⟩⟩⟩ := rfl

example : completeResult tables expected true (.borrowed .shared) .success ⟨some 11, some 32⟩ =
    ⟨.error .missingIdentity, none⟩ := rfl

example : (completeResult tables expected false (.borrowed .exclusive) .success firstOwner.toRaw).result =
    .ok (some (.borrowed .exclusive firstOwner)) := rfl

example : (completeResult tables expected true (.owned .boxed) .success ⟨some 11, none⟩).result =
    .error .malformedPair := rfl

example : (completeResult tables expected true (.borrowed .shared) .success ⟨none, some 30⟩).result =
    .error .malformedPair := rfl

example : (completeResult tables expected false (.owned .boxed) .success
    ⟨some 11, some 30⟩).rejectedOwner = some ⟨.boxed, ⟨11, 30⟩⟩ := rfl

example : (completeResult tables expected false (.borrowed .shared) .success
    ⟨some 11, some 31⟩).result = .error .wrongIdentity := rfl

/-!
## Returning a rejected owner

In `tests/com/integration-tests/exclusive_com.rs`, the container owns
`child: Option<ComBox<IValueAbi, ThreadSafe>>`. Its generated provider
method can inspect a canonical view while the original raw slot retains
the unique token. The grouped commit moves the owner into the container.

```rust
    fn insert(&mut self, input: PendingBox<'_, IValueAbi, ThreadSafe>, reject: bool) -> Result<(), NcStatus> {
        // Inspect through the selected canonical table even on rejection.
        assert!(input.inputs().0.as_com_ref().value().is_ok());
        if reject {
            return Err(NC_E_INVALID_ARG);
        }
        let (child,) = input.commit();
        self.child = Some(child);
        Ok(())
    }
```

This is the pending group in `crates/core/src/boxed.rs`. Each slot wrapper
loans access through the group, so the caller must finish those loans
before it can move the group into `commit` or the relay.

```rust
pub struct OwnerSlot<'call, I: ComInterface + ?Sized, M: ThreadingModel = ThreadLocal> {
    /// The caller's original pair and unique token until the group commits.
    slot: &'call mut ComRaw<I>,
    /// Canonical provider dispatch for the admitted object and interface.
    table: *const I::VTable,
    /// The input declaration supplies the threading capability.
    mode: PhantomData<M>,
}

pub struct PendingOwners<'call, S, O> {
    /// Admitted slots in declaration order.
    slots: S,
    /// Generated code takes exactly these slots, once, in declaration order.
    take: fn(S) -> O,
    /// Completion state shared with the thunk and any active relay.
    phase: &'call mut OwnerPhase,
}

    pub fn commit(self) -> O {
        let owners = (self.take)(self.slots);
        *self.phase = OwnerPhase::Committed;
        owners
    }
```

The two-owner forwarding provider in the same fixture delegates the whole
group. Its inner provider can commit both boxes or reject them intact.

```rust
impl IPair for ForwardPair {
    fn offer(&mut self, inputs: ValuePair<'_>, accept: bool) -> Result<u32, NcStatus> {
        IPairAbi::relay_offer(&mut self.inner, inputs, accept)
    }
}
```

The shared checked call template in `crates/idl/src/codegen/interface.rs`
saves the original pairs and checks every slot before decoding output.

```rust
let (#(#slots,)*) = #lend();
#(let #originals = *#slots;)*
*#phase = #nc::OwnerPhase::InFlight;

// The native call returns a status here.

#(
    match #status_local.is_ok() {
        true => ::core::assert!(#slots.is_null(), "successful COM call did not consume its owner"),
        false => ::core::assert!(*#slots == #originals, "rejected COM call changed its owner pair"),
    }
)*
if #status_local.is_err() { *#phase = #nc::OwnerPhase::Pending; }
```

In the generated Rust caller, `from_raw_owned` takes the verified returned
slot after this check. The caller still holds its ordinary Rust boxes if
preparation failed before lending slots. In the provider, a checked relay
uses the same slots and phase, and marks `Committed` after successful
output acquisition. This handshake verifies both words for each slot,
including a valid copied table. The foreign producer supplies the separate
guarantee that the pair still carries the original live token.

```rust
let original = child.as_raw();
let (status, child) = container.insert(child, true).unwrap_err();
assert_eq!(status, NC_E_INVALID_ARG);
assert_eq!(child.as_raw(), original);
container.insert(child, false).unwrap();
```
-/

/-- The Rust `ForwardPair::offer` calls `IPairAbi::relay_offer` with the
same group. A rejected downstream call leaves that group for the caller. -/
example : OwnerHistory [⟨1, firstOwner⟩, ⟨2, secondOwner⟩]
    (.pending [⟨1, firstOwner⟩, ⟨2, secondOwner⟩]) :=
  .step (.step .start .relay) (.relayError rfl)

/-- Matching wire words cannot justify a transition back to pending when
the second allocation identity is different. -/
example : ¬ OwnerStep (.relaying [⟨1, firstOwner⟩, ⟨2, secondOwner⟩])
    (.pending [⟨1, firstOwner⟩, ⟨3, secondOwner⟩]) := by
  intro step
  cases step with
  | relayError same => exact (by decide : ¬ [LiveBox.mk 1 firstOwner, ⟨3, secondOwner⟩] =
        [⟨1, firstOwner⟩, ⟨2, secondOwner⟩]) same

example : completeOwners [firstOwner, secondOwner] .success [RawPair.null, RawPair.null] =
    .ok .accepted := rfl

example : completeOwners [firstOwner, secondOwner] .success [RawPair.null, secondOwner.toRaw] =
    .error .ownerHandshake := rfl

example : completeOwners [firstOwner, secondOwner] (.failure 3) [firstOwner.toRaw, secondOwner.toRaw] =
    .ok (.returned 3 [firstOwner, secondOwner]) := rfl

-- A different table word can advertise the same contract. That still violates
-- the failure rule, which restores the original words, not just their identity.
example : identityAt 22 = identityAt firstOwner.tableWord := rfl

example : completeOwners [firstOwner, secondOwner] (.failure 3)
    [⟨some 11, some 22⟩, secondOwner.toRaw] = .error .ownerHandshake := rfl

example : completeOwners [firstOwner, secondOwner] (.failure 3) [secondOwner.toRaw, firstOwner.toRaw] =
    .error .ownerHandshake := rfl

/-!
### Decoding a required owned result after commit

The generated caller checks the input slots and native status before acquiring
the result. In `safe_wrapper_method_body`, this selector chooses how to handle
an error from checked acquisition. For a required owner the following match
arm supplies the acquisition expression.

```rust
let acquire = match has_owners {
    false => quote! { ? },
    true => quote! { .expect("invalid output after COM ownership commit") },
};

// In the return-kind match.
AbiReturnKind::ComPtr { optional: false, .. } => quote! {
    (unsafe { <#rust_ret>::__nc_from_raw_owned_checked(#output_local.assume_init()) }) #acquire
},
```

After commit there are no input owners to put in the declared error tuple.
The Rust fixture uses the generated `IOutput::consuming` wrapper with an
empty valid output buffer. The test consumes a genuine boxed input, returns
success with an absent required output, and observes one destruction and a
caller panic. The trace excludes buffer publication and unwinding internals.

```rust
#[com_object(interfaces(IItem), ownership = exclusive)]
/// Exclusive transfer fixture observed independently of its box.
struct Item {
    /// Counts concrete value destruction even after the owner is consumed.
    drops: Arc<AtomicUsize>,
}
impl IItem for Item {
    fn value(&self) -> Result<u32, NcStatus> {
        Ok(73)
    }
}
impl Drop for Item {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}

unsafe extern "C" fn absent_committed_result(
    _this: *mut core::ffi::c_void,
    input: *mut ComRaw<IItemAbi>,
    _offset: u64,
    _capacity: u64,
    _output: *mut <Deep as ComValue>::AbiRepr,
    written: *mut u64,
    result: *mut ComRaw<IItemAbi>,
) -> NcStatus {
    // SAFETY: the generated caller supplies distinct writable addresses and
    // one genuine boxed token. This fixture publishes an empty output buffer.
    unsafe {
        let token = core::mem::replace(&mut *input, ComRaw::null());
        drop(ComBox::<IItemAbi>::from_raw_owned(token).unwrap());
        written.write(0);
        result.write(ComRaw::null());
    }
    NC_OK
}

#[test]
fn absent_required_result_after_commit_cannot_return_the_input_owner() {
    let provider = Output::from_value(Output).query::<IOutputAbi>().unwrap();
    let mut raw = provider.as_raw();
    // SAFETY: the live provider supplies initialized, read-only vtable fields.
    let mut table = unsafe { core::ptr::read(raw.vtable) };
    table.consuming = absent_committed_result;
    raw.vtable = &table;
    // SAFETY: the receiver and copied exact table outlive the call. The test
    // slot consumes the real input and writes all promised output storage.
    let caller = unsafe { ComRef::<IOutputAbi>::__nc_from_raw_borrowed_checked(raw) }.unwrap();
    let drops = Arc::new(AtomicUsize::new(0));
    let owner = Item::into_box(Item { drops: drops.clone() }).query::<IItemAbi>().unwrap();
    let mut output = NcOutputBuffer::new();
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| caller.consuming(owner, output.output(0, 0))))
        .expect_err("a committed caller cannot return the input owner");
    let message = failure.downcast_ref::<String>().unwrap();
    assert!(message.contains("invalid output after COM ownership commit"), "{message}");
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}
```
-/

example : completeConsumingOwned tables expected .boxed firstOwner [] .success
    [RawPair.null] firstOwner.toRaw = .committed (some (.owned ⟨.boxed, ⟨11, 22⟩⟩)) := rfl

example : completeConsumingOwned tables expected .boxed firstOwner [] .success
    [RawPair.null] RawPair.null = .invalidCommittedOutput .requiredPairAbsent none := rfl

example : completeConsumingOwned tables expected .boxed firstOwner [] .success
    [RawPair.null] secondOwner.toRaw =
      .invalidCommittedOutput .wrongIdentity (some ⟨.boxed, secondOwner⟩) := rfl

example : completeConsumingOwned tables expected .boxed firstOwner [] .success
    [firstOwner.toRaw] secondOwner.toRaw = .invalidOwnerHandshake := rfl

example : completeConsumingOwned tables expected .boxed firstOwner [] (.failure 5)
    [firstOwner.toRaw] ⟨some 99, none⟩ = .unchangedSlots 5 [firstOwner] := rfl

/-- Replay the worked fixture from the same initial state as the theorem. -/
private def replay := replayVisitor identityAt expected .unvisited

/-!
## Finishing a scoped visitor

The runtime tracks a single callback using these definitions from
`crates/core/src/scoped_result.rs`. The callback receives the same
`ComRaw` shown above. `result` can hold a validation error, an absent
loan, or the visitor's owned result.

```rust
pub type NcScopedResultCallback<I> = unsafe extern "C" fn(context: *mut c_void, loan: ComRaw<I>);

#[derive(Clone, Copy)]
enum Delivery {
    Unvisited,
    Once,
    Duplicate,
}

struct VisitorState<F, R> {
    delivery: Cell<Delivery>,
    visit: Cell<Option<F>>,
    result: Cell<Option<Result<Option<R>, NcStatus>>>,
}

impl<F, R> VisitorState<F, R> {
    fn new(visit: F) -> Self {
        Self {
            delivery: Cell::new(Delivery::Unvisited),
            visit: Cell::new(Some(visit)),
            result: Cell::new(None),
        }
    }

    unsafe extern "C" fn receive_mut<I, M>(context: *mut c_void, raw: ComRaw<I>)
    where
        I: ComInterface,
        M: ThreadingModel,
        F: for<'loan> FnOnce(ComMut<'loan, I, M>) -> R,
    {
        // SAFETY: The synchronous caller supplied this exact context.
        let state = unsafe { &*context.cast::<Self>() };
        state.deliver(
            // SAFETY: The native call supplies a live exclusive target loan.
            || unsafe { ComMut::<'_, I, M>::__nc_from_raw_optional_borrowed_checked(raw) },
            |visit, loan| visit(loan),
        );
    }

    fn deliver<L>(&self, validate: impl FnOnce() -> Result<Option<L>, NcStatus>, invoke: impl FnOnce(F, L) -> R) {
        match self.delivery.get() {
            Delivery::Unvisited => self.delivery.set(Delivery::Once),
            Delivery::Once | Delivery::Duplicate => {
                self.delivery.set(Delivery::Duplicate);
                return;
            }
        }
        let result = validate().and_then(|loan| {
            let Some(loan) = loan else { return Ok(None) };
            let visit = self.visit.take().ok_or(NC_E_INVALID_ARG)?;
            Ok(Some(invoke(visit, loan)))
        });
        self.result.set(Some(result));
    }
}

fn run_visitor<I: ComInterface, F, R>(
    state: &VisitorState<F, R>,
    callback: NcScopedResultCallback<I>,
    invoke: impl FnOnce(*mut c_void, NcScopedResultCallback<I>) -> NcStatus,
) -> Result<Option<R>, NcStatus> {
    let status = invoke(ptr::from_ref(state).cast_mut().cast(), callback);
    match (state.delivery.get(), status.is_ok()) {
        (Delivery::Unvisited, false) => Err(status),
        (Delivery::Once, true) => state.result.take().ok_or(NC_E_INVALID_ARG)?,
        (Delivery::Duplicate, _) | (Delivery::Once, false) | (Delivery::Unvisited, true) => Err(NC_E_INVALID_ARG),
    }
}
```

The first entry sets `Once` before checking the pair. A later attempt sets
`Duplicate` and returns before validation. The first entry can still write
its result after reentry, but the final status match rejects the duplicate.
`VisitorProgress.visiting` starts after exact pair validation. An attempt
during that visit records a duplicate without validating again. The late
finish event cannot restore success. Rust owns and drops actual user data.

The generated `marker_method` in `crates/idl/src/codegen/interface/scoped_result.rs`
uses a higher-ranked Rust callback. For a present loan its user code can compute
an owned result, as in this excerpt with a live shared `GuardedCell` receiver.

```rust
let value = IGuardedCellAbi::with_child_mut(provider.as_com_ref(), |loan| {
    loan.value().unwrap()
}).unwrap();
assert_eq!(value, Some(84)); // with the child installed and set to 84
```

The provider supplies the live lender and calls the continuation
synchronously on the invoking thread. The higher-ranked closure bounds the
Rust handle's lifetime. `BorrowExamples.lean` shows the worker and guard trace.
-/

example : (replay [.attempt RawPair.null]).map (completeVisitor .success) = some (.ok .absent) := rfl

example : (replay [.attempt firstOwner.toRaw, .finish]).map (completeVisitor .success) =
    some (.ok .visited) := rfl

example : (replay []).map (completeVisitor .success) = some (.error .visitorCardinality) := rfl

example : (replay [.attempt firstOwner.toRaw]).map (completeVisitor .success) =
    some (.error .visitorCardinality) := rfl

/-!
The tests in `crates/core/src/scoped_result/tests.rs` use these two native
callback schedules. `DropProbe::drop` asserts `!self.in_call.get()`, so
the first test detects any call to its unused visitor before native return.

```rust
// In a_duplicate_after_absence_drops_the_unused_visitor_after_return.
move |_| drop(probe),
|context, callback| {
    in_call.set(true);
    callback(context, ComRaw::null());
    callback(context, view(&lender, &SCOPED));
    assert_eq!(drops.get(), 0);
    in_call.set(false);
    NC_OK
},

// In a_reentrant_duplicate_is_terminal_and_drops_the_result_after_return.
|_| {
    visits.set(visits.get() + 1);
    let (context, callback) = reentry.get().unwrap();
    callback(context, view(&lender, &SCOPED));
    DropProbe { in_call: &in_call, drops: &drops }
},
```
-/

-- An absent first attempt finishes before any visitor can run.
example : replay [.attempt RawPair.null] = some (.finished (.ok .absent)) ∧
    replay [.attempt RawPair.null, .attempt firstOwner.toRaw] = some .duplicate := ⟨rfl, rfl⟩

-- The first exact attempt enters the visitor. Reentry skips its own pair,
-- and the first callback's return leaves the duplicate sticky.
example : replay [.attempt firstOwner.toRaw] = some .visiting ∧
    replay [.attempt firstOwner.toRaw, .attempt firstOwner.toRaw] = some .duplicate ∧
    (replay [.attempt firstOwner.toRaw, .attempt firstOwner.toRaw, .finish]).map
      (completeVisitor .success) = some (.error .visitorCardinality) := ⟨rfl, rfl, rfl⟩

example : (replay [.attempt ⟨some 11, none⟩]).map (completeVisitor .success) =
    some (.error .malformedPair) := rfl

example : replay [.attempt ⟨some 11, none⟩, .finish] = none := rfl

/-!
The scoped fixture checks both shape failures and every identity rejection
against a live lender. Its `deliver` helper counts entries into user code.

```rust
static MISSING_IDENTITY: IUnknownVTable = IUnknownVTable { interface_id: ptr::null(), ..SCOPED };

fn malformed_deliveries_do_not_invoke_the_visitor() {
    let lender = scope::ScopedComProvider::new(31u8);
    let raw = view(&lender, &SCOPED);
    let visits = Cell::new(0);
    for (pair, expected) in [
        (ComRaw { object: ptr::null_mut(), ..raw }, NC_E_POINTER),
        (ComRaw { vtable: ptr::null(), ..raw }, NC_E_POINTER),
        (view(&lender, &OTHER_INTERFACE), NC_E_NOINTERFACE),
        (view(&lender, &OTHER_REVISION), NC_E_ABI_VERSION),
        (view(&lender, &MISSING_IDENTITY), NC_E_POINTER),
    ] {
        assert_eq!(deliver(pair, NC_OK, &visits), Err(expected));
    }
    assert_eq!(visits.get(), 0);
}
```
-/

example : (replay [.attempt ⟨some 11, some 32⟩]).map (completeVisitor .success) =
    some (.error .missingIdentity) := rfl

example : (replay [.attempt ⟨some 11, some 30⟩]).map (completeVisitor .success) =
    some (.error .wrongIdentity) := rfl

/-!
The Rust status test in `crates/core/src/scoped_result/tests.rs` checks both
paths that emit `NC_E_INVALID_ARG` (`-4`). The zero-attempt path preserves a
native cause. An absent attempt followed by failure reports a protocol cause
and never invokes user code. The Lean examples distinguish these causes.

```rust
fn status_and_delivery_must_indicate_one_completion() {
    for (status, expected) in [(NC_E_BUSY, NC_E_BUSY), (NC_E_INVALID_ARG, NC_E_INVALID_ARG), (NC_OK, NC_E_INVALID_ARG)] {
        // SAFETY: The native stand-in returns before calling the continuation.
        let result = unsafe { __nc_with_scoped_result::<IUnknown, ThreadLocal, ()>(|_| panic!("unexpected visitor entry"), |_, _| status) };
        assert_eq!(result, Err(expected));
    }
    let lender = scope::ScopedComProvider::new(31u8);
    let visits = Cell::new(0);
    // A callback followed by native failure also reports this same public code.
    assert_eq!(deliver(ComRaw::null(), NC_E_INVALID_ARG, &visits), Err(NC_E_INVALID_ARG));
    assert_eq!(visits.get(), 0);
    assert_eq!(deliver(view(&lender, &SCOPED), NC_E_BUSY, &visits), Err(NC_E_INVALID_ARG));
    assert_eq!(visits.get(), 1);
}
```
-/

example : (replay []).map (completeVisitor (.failure 4)) = some (.error (.native 4)) := rfl

example : (replay [.attempt RawPair.null]).map (completeVisitor (.failure 4)) =
    some (.error .visitorCardinality) := rfl

end Examples

end ComProof.Wire
