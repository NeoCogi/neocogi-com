import ComProof.Borrow

/-!
# Completion of COM calls

This model starts with abstract raw words, an abstract lookup of a readable
table's interface identity, and native status. It checks which capability can
be adopted and which cleanup follows a rejected transfer. Borrowed views and
boxed owners have two words. Shared owners and retainable shared lenders add
the originating ownership-operations word. The slot declares the policy and
whether the record transfers or lends. A matching provider, lawful lender,
readable backing and pinned code are premises. Layout, pointer provenance,
provider implementation and actual deallocation are outside the model.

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
the output. The checked constructors on `ComRef` and `ComMut` in
`crates/core/src/ptr.rs` inspect method pairs. `completeSharedResult` models
`ComArc::__nc_from_raw_owned_checked` and its optional form. These check the
complete shared record before reading identity and use its original operations
for any cleanup. `ComBox::__nc_from_raw_owned_checked` in `crates/core/src/boxed.rs`
selects canonical dispatch for both incoming owners and required boxed results.
An input has no incoming status. Its adoption uses the shape and identity
decision of `completeResult tables expected .boxedOwner .success raw`.
The caller's return projection is a separate step.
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

/-- Identity outcomes for the common prefix, after the caller checks shape. -/
private inductive TableIdentity where
  | exact
  | missing
  | wrong

/-- Check the IID and digest together. Both mismatches have the same custody effect. -/
private def classifyTable (identityAt : Nat → Option Identity) (expected : Identity)
    (tableWord : Nat) : TableIdentity :=
  match identityAt tableWord with
  | none => .missing
  | some actual => if actual = expected then .exact else .wrong

/-- Check both words before looking up metadata in a readable common table.
    `none` identifies a null identity pointer. Keeping the complete pair makes
    its declared cleanup available to the owner decoder. -/
def inspectPair (identityAt : Nat → Option Identity) (expected : Identity) : RawPair → PairCheck
  | ⟨none, none⟩ => .absent
  | ⟨some objectWord, some tableWord⟩ =>
      let pair : PresentPair := ⟨objectWord, tableWord⟩
      match classifyTable identityAt expected tableWord with
      | .exact => .exact pair
      | .missing => .missingIdentity pair
      | .wrong => .wrongIdentity pair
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
          | none => simp [inspectPair, classifyTable, identity] at checked
          | some actual =>
              by_cases exactIdentity : actual = expected
              · simp [inspectPair, classifyTable, identity, exactIdentity] at checked
                subst pair
                exact ⟨rfl, identity.trans (congrArg some exactIdentity)⟩
              · simp [inspectPair, classifyTable, identity, exactIdentity] at checked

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
  | visitorCardinality
  deriving DecidableEq, Repr

/-- A shared record adds operations to its method view. The same physical
shape can transfer an owner or lend a retainable capability. Its declared slot
determines which meaning applies. -/
structure RawSharedRecord where
  view : RawPair
  opsWord : Option Nat
  deriving DecidableEq, Repr

def RawSharedRecord.null : RawSharedRecord := ⟨RawPair.null, none⟩

/-- Shape alone leaves readable matching backing and operations as premises. -/
structure PresentSharedRecord where
  view : PresentPair
  opsWord : Nat
  deriving DecidableEq, Repr

def PresentSharedRecord.toRaw (owner : PresentSharedRecord) : RawSharedRecord :=
  ⟨owner.view.toRaw, some owner.opsWord⟩

inductive SharedShape where
  | absent
  | malformed
  | present (record : PresentSharedRecord)
  deriving DecidableEq, Repr

/-- Classify the three words without reading any pointee. -/
def RawSharedRecord.shape : RawSharedRecord → SharedShape
  | ⟨⟨none, none⟩, none⟩ => .absent
  | ⟨⟨some objectWord, some tableWord⟩, some opsWord⟩ =>
      .present ⟨⟨objectWord, tableWord⟩, opsWord⟩
  | _ => .malformed

theorem shared_shape_preserves_words {raw : RawSharedRecord} {record : PresentSharedRecord} :
    raw.shape = .present record ↔ raw = record.toRaw := by
  rcases raw with ⟨⟨rawObject, rawTable⟩, rawOps⟩
  rcases record with ⟨⟨objectWord, tableWord⟩, opsWord⟩
  cases rawObject <;> cases rawTable <;> cases rawOps <;>
    simp [RawSharedRecord.shape, PresentSharedRecord.toRaw, PresentPair.toRaw, and_assoc]

/-- The two-word result contract permits optional loans and a required box. -/
inductive ResultKind : Bool → Type where
  | borrowed {optional : Bool} (access : Access) : ResultKind optional
  | boxedOwner : ResultKind false

/-- The authority owed cleanup on identity rejection or late output error. A
shared token records the operations word of that exact transfer. -/
inductive OwnerToken where
  | boxed (pair : PresentPair)
  | shared (record : PresentSharedRecord)
  | weakShared (control : Nat)
  deriving DecidableEq, Repr

inductive Capability where
  | borrowed (access : Access) (pair : PresentPair)
  | owned (token : OwnerToken)
  deriving DecidableEq, Repr

/-- The checked result supplied to grouped output completion. -/
inductive ResultCompletion where
  /-- The capability held for publication, when the result carries one. -/
  | accepted (value : Option Capability)
  /-- The failure and any transferred owner still owed declared cleanup. -/
  | rejected (cause : Error) (cleanup : Option OwnerToken)
  deriving DecidableEq, Repr

/-- The caller supplies identity reads and the result of canonical boxed lookup.
The boxed lookup assumes established boxed backing and an immutable catalog
with one canonical table per nominal IID, including canonical `IUnknown`.
Each entry has a permanently valid common prefix and a readable, non-null
exact identity pointer. The lookup relies on these premises in
[`__nc_find_interface`](../../crates/core/src/object.rs#L165).
The model takes the lookup result as input to the adoption decision. -/
structure TableLookup where
  /-- Identity advertised by a readable table, or `none` for a null identity pointer. -/
  suppliedIdentity : Nat → Option Identity
  /-- Abstract canonical table selection for an already-established boxed backing. -/
  boxedCanonical : Nat → Identity → Except Error Nat

/-- Native failure supplies no result. Only rejected complete owned pairs carry
    cleanup. Borrowed results leave ownership with the lender. -/
def completeResult (tables : TableLookup) (expected : Identity)
    {optional : Bool} (kind : ResultKind optional) (status : NativeStatus) (raw : RawPair) :
    ResultCompletion :=
  match status with
  | .failure code => .rejected (.native code) none
  | .success =>
      match inspectPair tables.suppliedIdentity expected raw with
      | .absent =>
          if optional then .accepted none else .rejected .requiredPairAbsent none
      | .malformed => .rejected .malformedPair none
      | .exact pair =>
          match kind with
          | .borrowed access => .accepted (some (.borrowed access pair))
          | .boxedOwner =>
              match tables.boxedCanonical pair.objectWord expected with
              | .ok table => .accepted (some (.owned (.boxed { pair with tableWord := table })))
              | .error error => .rejected error (some (.boxed pair))
      | .missingIdentity pair => reject .missingIdentity pair
      | .wrongIdentity pair => reject .wrongIdentity pair
where
  /-- The declaration determines cleanup for a rejected complete pair. -/
  reject (error : Error) (pair : PresentPair) : ResultCompletion :=
    match kind with
    | .borrowed _ => .rejected error none
    | .boxedOwner => .rejected error (some (.boxed pair))

/-- The checked getter's status branch in `safe_wrapper_method_body` returns
before `assume_init`. The model expresses independence from the raw output
words. It has no model of actual uninitialized memory. -/
theorem failed_result_ignores_output (tables : TableLookup) (expected : Identity)
    {optional : Bool} (kind : ResultKind optional) (code : Nat) (raw : RawPair) :
    completeResult tables expected kind (.failure code) raw =
      .rejected (.native code) none := rfl

/-- The Rust `__nc_from_raw_optional_borrowed_checked` constructor recognizes
both-null as `Ok(None)` after a successful call. -/
theorem optional_absence_is_success (tables : TableLookup) (expected : Identity)
    (kind : ResultKind true) :
    completeResult tables expected kind .success RawPair.null =
      .accepted none := rfl

/-- Required checked constructors reject absent pairs through the shape checks.
Rust can report `NC_E_POINTER` for either required absence or half-null. -/
theorem required_absence_is_rejected (tables : TableLookup) (expected : Identity)
    (kind : ResultKind false) :
    completeResult tables expected kind .success RawPair.null =
      .rejected .requiredPairAbsent none := rfl

/-- Checked absence requires successful status, declared optionality and
both method words null. -/
theorem checked_absence_iff_successful_optional_null (tables : TableLookup)
    (expected : Identity) {optional : Bool} (kind : ResultKind optional) (status : NativeStatus)
    (raw : RawPair) :
    completeResult tables expected kind status raw = .accepted none ↔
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
              | none => cases kind <;> simp [completeResult, inspectPair, classifyTable, identity, RawPair.null, completeResult.reject]
              | some actual =>
                  by_cases exactIdentity : actual = expected <;>
                    cases kind with
                    | borrowed _ =>
                        simp [completeResult, inspectPair, classifyTable, identity, exactIdentity,
                          RawPair.null, completeResult.reject]
                    | boxedOwner =>
                        cases canonical : tables.boxedCanonical objectWord expected <;>
                          simp [completeResult, inspectPair, classifyTable, identity, exactIdentity,
                            canonical, RawPair.null, completeResult.reject]

/-- The borrowed constructors build `ComRef` or `ComMut` without retaining or
releasing an owner. Failure also leaves ownership with the lender. -/
theorem borrowed_result_has_no_owned_effect (tables : TableLookup)
    (expected : Identity) (optional : Bool) (access : Access) (status : NativeStatus)
    (raw : RawPair) :
    match completeResult tables expected (.borrowed (optional := optional) access) status raw with
    | .accepted (some (.owned _)) | .rejected _ (some _) => False
    | _ => True := by
  cases status with
  | failure _ => simp [completeResult]
  | success =>
      cases pairCheck : inspectPair tables.suppliedIdentity expected raw <;>
        cases optional <;> simp [completeResult, pairCheck, completeResult.reject]

/-- A complete mismatched box still owes one release from its own header.
The declared boxed slot supplies the backing premise. -/
theorem boxed_identity_rejection_keeps_cleanup
    (wrong : inspectPair tables.suppliedIdentity expected raw = .wrongIdentity pair) :
    completeResult tables expected .boxedOwner .success raw =
      .rejected .wrongIdentity (some (.boxed pair)) := by
  simp [completeResult, wrong, completeResult.reject]

/-- A complete box with no supplied identity owes the same boxed cleanup. -/
theorem boxed_missing_identity_keeps_cleanup
    (missing : inspectPair tables.suppliedIdentity expected raw = .missingIdentity pair) :
    completeResult tables expected .boxedOwner .success raw =
      .rejected .missingIdentity (some (.boxed pair)) := by
  simp [completeResult, missing, completeResult.reject]

/-- The exact common prefix is readable once shape and matching backing are
established. The model groups separate IID and digest mismatches in one error. -/
def checkTable (identityAt : Nat → Option Identity) (expected : Identity)
    (tableWord : Nat) : Except Error Unit :=
  match classifyTable identityAt expected tableWord with
  | .exact => .ok ()
  | .missing => .error .missingIdentity
  | .wrong => .error .wrongIdentity

theorem checkTable_ok_iff (identityAt : Nat → Option Identity) (expected : Identity)
    (tableWord : Nat) :
    checkTable identityAt expected tableWord = .ok () ↔ identityAt tableWord = some expected := by
  cases id : identityAt tableWord with
  | none => simp [checkTable, classifyTable, id]
  | some actual =>
      by_cases exactIdentity : actual = expected <;> simp [checkTable, classifyTable, id, exactIdentity]

/-- Status precedes shape. Only a complete record supplies identity access
and custody. Identity rejection retains the original object, table and ops
as the one shared cleanup obligation. -/
def completeSharedResult (identityAt : Nat → Option Identity) (expected : Identity)
    (optional : Bool) (status : NativeStatus) (raw : RawSharedRecord) : ResultCompletion :=
  match status with
  | .failure code => .rejected (.native code) none
  | .success =>
      match raw.shape with
      | .absent => if optional then .accepted none else .rejected .requiredPairAbsent none
      | .malformed => .rejected .malformedPair none
      | .present owner =>
          match checkTable identityAt expected owner.view.tableWord with
          | .ok () => .accepted (some (.owned (.shared owner)))
          | .error error => .rejected error (some (.shared owner))

theorem failed_shared_result_ignores_output (identityAt : Nat → Option Identity) (expected : Identity)
    (optional : Bool) (code : Nat) (raw : RawSharedRecord) :
    completeSharedResult identityAt expected optional (.failure code) raw =
      .rejected (.native code) none := rfl

/-- Any nonempty incomplete triple is rejected before the identity check,
including a complete view that carries no ownership operations. -/
theorem malformed_shared_has_no_custody (optional : Bool) (malformed : raw.shape = .malformed) :
    completeSharedResult identityAt expected optional .success raw =
      .rejected .malformedPair none := by
  simp [completeSharedResult, malformed]

theorem required_shared_null_has_no_custody (identityAt : Nat → Option Identity)
    (expected : Identity) :
    completeSharedResult identityAt expected false .success RawSharedRecord.null =
      .rejected .requiredPairAbsent none := rfl

theorem shared_absence_iff_successful_optional_null (identityAt : Nat → Option Identity)
    (expected : Identity) (optional : Bool) (status : NativeStatus) (raw : RawSharedRecord) :
    completeSharedResult identityAt expected optional status raw = .accepted none ↔
      status = .success ∧ optional = true ∧ raw = RawSharedRecord.null := by
  cases status with
  | failure _ => simp [completeSharedResult]
  | success =>
      rcases raw with ⟨⟨objectWord, tableWord⟩, opsWord⟩
      cases objectWord <;> cases tableWord <;> cases opsWord <;> cases optional <;>
        try simp [completeSharedResult, RawSharedRecord.shape, RawSharedRecord.null, RawPair.null]
      all_goals
        split <;> simp

theorem rejected_shared_releases_original_ops {optional : Bool} (owner : PresentSharedRecord)
    (rejected : checkTable identityAt expected owner.view.tableWord = .error error) :
    completeSharedResult identityAt expected optional .success owner.toRaw =
      .rejected error (some (.shared owner)) := by
  simp [completeSharedResult, RawSharedRecord.shape, PresentSharedRecord.toRaw, PresentPair.toRaw, rejected]

/-- Decoding a retainable lender authorizes one additional credit only after
checking all three words and the existing view's exact identity. The error
branch has no ownership effect on the lender. -/
def checkSharedLender (identityAt : Nat → Option Identity) (expected : Identity)
    (raw : RawSharedRecord) : Except Error PresentSharedRecord :=
  match raw.shape with
  | .absent => .error .requiredPairAbsent
  | .malformed => .error .malformedPair
  | .present lender => (checkTable identityAt expected lender.view.tableWord).map (fun () => lender)

theorem checked_lender_authorizes_original_ops
    (checked : checkSharedLender identityAt expected raw = .ok lender) :
    raw = lender.toRaw ∧ identityAt lender.view.tableWord = some expected := by
  cases shape : raw.shape with
  | absent | malformed => simp [checkSharedLender, shape] at checked
  | present record =>
      cases exactIdentity : checkTable identityAt expected record.view.tableWord with
      | error => simp [checkSharedLender, shape, exactIdentity, Except.map] at checked
      | ok value =>
          cases value
          simp [checkSharedLender, shape, exactIdentity, Except.map] at checked
          subst record
          exact ⟨shared_shape_preserves_words.mp shape, (checkTable_ok_iff _ _ _).mp exactIdentity⟩

/-- The native selector sees the source object, its operations and requested
identity. It returns only a table on success. None models a null table output.
The producer promises canonical matching tables for the source allocation. -/
abbrev SharedSelector := Nat → Nat → Identity → Except Error (Option Nat)

/-- Select and verify a method view. The result carries the source words for
later acquisition or consuming projection. Selection itself acquires nothing. -/
def selectSharedView (identityAt : Nat → Option Identity) (select : SharedSelector)
    (expected : Identity) (raw : RawSharedRecord) : Except Error PresentSharedRecord :=
  match raw.shape with
  | .absent => .error .requiredPairAbsent
  | .malformed => .error .malformedPair
  | .present source => do
      let selected ← select source.view.objectWord source.opsWord expected
      match selected with
      | none => .error .malformedPair
      | some tableWord =>
          checkTable identityAt expected tableWord
          pure { source with view := { source.view with tableWord } }

/-- Any successful selection uses the original allocation and operations,
and its selected table has the exact requested interface identity. -/
theorem selected_view_keeps_origin_and_ops (source : PresentSharedRecord)
    (checked : selectSharedView identityAt select expected source.toRaw = .ok selected) :
    selected.view.objectWord = source.view.objectWord ∧ selected.opsWord = source.opsWord ∧
      identityAt selected.view.tableWord = some expected := by
  have shape : source.toRaw.shape = .present source := shared_shape_preserves_words.mpr rfl
  cases choice : select source.view.objectWord source.opsWord expected with
  | error => simp [selectSharedView, shape, choice, Bind.bind, Except.bind] at checked
  | ok candidate =>
      cases candidate with
      | none => simp [selectSharedView, shape, choice, Bind.bind, Except.bind] at checked
      | some table =>
          cases id : checkTable identityAt expected table with
          | error => simp [selectSharedView, shape, choice, id, Bind.bind, Except.bind] at checked
          | ok value =>
              cases value
              simp [selectSharedView, shape, choice, id, Bind.bind, Except.bind, Pure.pure,
                Except.pure] at checked
              subst selected
              exact ⟨rfl, rfl, (checkTable_ok_iff _ _ _).mp id⟩

/-- The selected arm of `NcFactoryResult` is a complete shared triple on
success. The failure arm carries only its native error. -/
abbrev FactoryWire := Except Nat RawSharedRecord

/-- Host and SDK completion use the same required shared transfer rule after
registration has selected the matching native bootstrap. -/
def completeFactory (identityAt : Nat → Option Identity) (expected : Identity) :
    FactoryWire → ResultCompletion
  | .error code => .rejected (.native code) none
  | .ok raw => completeSharedResult identityAt expected false .success raw

theorem factory_failure_has_no_owner (identityAt : Nat → Option Identity)
    (expected : Identity) (code : Nat) :
    completeFactory identityAt expected (.error code) = .rejected (.native code) none := rfl

theorem factory_identity_rejection_has_one_owner (owner : PresentSharedRecord)
    (rejected : checkTable identityAt expected owner.view.tableWord = .error error) :
    completeFactory identityAt expected (.ok owner.toRaw) = .rejected error (some (.shared owner)) :=
  rejected_shared_releases_original_ops (optional := false) owner rejected

/-- Accepted host forwarding preserves all three words for SDK completion.
Erased selection, if requested, occurs after this forwarding. -/
theorem accepted_factory_forward_preserves_record
    (accepted : completeFactory identityAt expected wire = .accepted (some (.owned (.shared owner)))) :
    wire = .ok owner.toRaw ∧ identityAt owner.view.tableWord = some expected ∧
      completeFactory identityAt expected (.ok owner.toRaw) = .accepted (some (.owned (.shared owner))) := by
  cases wire with
  | error => simp [completeFactory] at accepted
  | ok raw =>
      cases shape : raw.shape with
      | absent | malformed => simp [completeFactory, completeSharedResult, shape] at accepted
      | present original =>
          cases id : checkTable identityAt expected original.view.tableWord with
          | error => simp [completeFactory, completeSharedResult, shape, id] at accepted
          | ok value =>
              cases value
              have same : original = owner := by
                simpa [completeFactory, completeSharedResult, shape, id] using accepted
              subst original
              have rawWords := shared_shape_preserves_words.mp shape
              exact ⟨congrArg Except.ok rawWords, (checkTable_ok_iff _ _ _).mp id,
                rawWords ▸ accepted⟩

/-- Erased root selection moves the original owner into the checked view or
returns its one original cleanup. It needs no retain-release round trip. -/
def completeFactoryProjection (identityAt : Nat → Option Identity) (select : SharedSelector)
    (expected : Identity) (owner : PresentSharedRecord) : ResultCompletion :=
  match selectSharedView identityAt select expected owner.toRaw with
  | .ok view => .accepted (some (.owned (.shared view)))
  | .error error => .rejected error (some (.shared owner))

theorem failed_factory_projection_releases_original (owner : PresentSharedRecord)
    (failed : selectSharedView identityAt select expected owner.toRaw = .error error) :
    completeFactoryProjection identityAt select expected owner =
      .rejected error (some (.shared owner)) := by
  simp [completeFactoryProjection, failed]

/-- Successful erased selection reuses the transferred owner with its
original operations and publishes the exact selected interface. -/
theorem successful_factory_projection_preserves_owner (owner : PresentSharedRecord)
    (checked : selectSharedView identityAt select expected owner.toRaw = .ok selected) :
    completeFactoryProjection identityAt select expected owner = .accepted (some (.owned (.shared selected))) ∧
      selected.view.objectWord = owner.view.objectWord ∧ selected.opsWord = owner.opsWord ∧
      identityAt selected.view.tableWord = some expected := by
  exact ⟨by simp [completeFactoryProjection, checked], selected_view_keeps_origin_and_ops owner checked⟩

/-- The canonical table can differ from the supplied address. The adoption
keeps the object word and transfers the existing owner without a second retain.
See `ComBox::__nc_from_raw_owned_checked` and `try_box_cast`. -/
theorem boxed_adoption_uses_canonical_table
    (checked : inspectPair tables.suppliedIdentity expected raw = .exact pair)
    (canonical : tables.boxedCanonical pair.objectWord expected = .ok table) :
    completeResult tables expected .boxedOwner .success raw =
      .accepted (some (.owned (.boxed { pair with tableWord := table }))) := by
  simp [completeResult, checked, canonical]

/-- The adopted table has the requested identity if successful canonical lookup
returns an exact table. This is a premise supplied by Rust's canonical lookup
under its catalog safety contract. The adoption proof connects the returned
table word to that premise. -/
theorem boxed_adoption_preserves_selected_identity
    (lookupExact : ∀ objectWord table, tables.boxedCanonical objectWord expected = .ok table →
      tables.suppliedIdentity table = some expected)
    (adopted : completeResult tables expected .boxedOwner .success raw =
      .accepted (some (.owned token))) :
    ∃ pair, token = .boxed pair ∧ tables.suppliedIdentity pair.tableWord = some expected := by
  cases checked : inspectPair tables.suppliedIdentity expected raw with
  | absent | malformed | missingIdentity | wrongIdentity =>
      simp [completeResult, checked, completeResult.reject] at adopted
  | exact pair =>
      cases canonical : tables.boxedCanonical pair.objectWord expected with
      | error => simp [completeResult, checked, canonical] at adopted
      | ok selected =>
          simp [completeResult, checked, canonical] at adopted
          subst token
          exact ⟨{ pair with tableWord := selected }, rfl, lookupExact pair.objectWord selected canonical⟩

/-- Even an incoming table with the correct advertised identity can fail the
canonical lookup. The rejection carries the one declared boxed cleanup. This
is the `Err` branch after `try_box_cast` in `ComBox::__nc_from_raw_owned_checked`. -/
theorem canonical_rejection_keeps_boxed_cleanup
    (checked : inspectPair tables.suppliedIdentity expected raw = .exact pair)
    (canonical : tables.boxedCanonical pair.objectWord expected = .error error) :
    completeResult tables expected .boxedOwner .success raw =
      .rejected error (some (.boxed pair)) := by
  simp [completeResult, checked, canonical]

/-- Checks a required 1-word `NcSharedWeakRaw` return after native dispatch.
Null transfers nothing (modeled with `.requiredPairAbsent`, matching Rust's
`NC_E_POINTER`); a present token rejected by `try_cast` owes one
`NcSharedLifetimeState::weak_release`. See
[`ComWeak::__nc_from_raw_owned_checked`](../../crates/core/src/weak.rs#L89). -/
def completeWeakResult (checkWeak : Nat → Identity → Except Error Unit) (expected : Identity)
    (status : NativeStatus) (control : Option Nat) : ResultCompletion :=
  match status with
  | .failure code => .rejected (.native code) none
  | .success =>
      match control with
      | none => .rejected .requiredPairAbsent none
      | some addr =>
          match checkWeak addr expected with
          | .ok () => .accepted (some (.owned (.weakShared addr)))
          | .error err => .rejected err (some (.weakShared addr))

/-- A failed native call carrying a weak return ignores the raw control word. -/
theorem weak_failed_result_ignores_output (checkWeak : Nat → Identity → Except Error Unit)
    (expected : Identity) (code : Nat) (control : Option Nat) :
    completeWeakResult checkWeak expected (.failure code) control =
      .rejected (.native code) none := rfl

/-- A null weak control word transfers no weak reference. -/
theorem weak_null_has_no_owner (checkWeak : Nat → Identity → Except Error Unit)
    (expected : Identity) :
    completeWeakResult checkWeak expected .success none =
      .rejected .requiredPairAbsent none := rfl

/-- Rejecting a present weak return on identity lookup leaves one shared weak cleanup. -/
theorem weak_identity_rejection_releases_weak {checkWeak : Nat → Identity → Except Error Unit}
    {expected : Identity} {addr : Nat} {err : Error}
    (rejected : checkWeak addr expected = .error err) :
    completeWeakResult checkWeak expected .success (some addr) =
      .rejected err (some (.weakShared addr)) := by
  simp [completeWeakResult, rejected]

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

/-- Replay in chronological order. An invalid finish before duplicate delivery
rejects the event list; once `.duplicate` is reached, later events remain absorbing. -/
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

/-- Duplicate is terminal even for later replay events that would be invalid
in a live visit. All further attempts and finishes preserve duplicate. -/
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
      if identityAt 22 = some requested then .ok 22
      else .error .wrongIdentity
    else .error .wrongIdentity

private def firstOwner : PresentPair := ⟨11, 20⟩
private def secondOwner : PresentPair := ⟨12, 21⟩

/-!
## Checking a nullable borrowed result

The generated checked caller tests native status before reading the two-word
`ComRaw` output. The optional borrowed constructor accepts both-null before
calling the required constructor. A half-null pair reaches the required shape
check, which rejects it before reading table metadata. Lean distinguishes
required absence from half-null. Rust uses `NC_E_POINTER` for both.

```rust
if raw.is_null() {
    return Ok(None);
}
unsafe { Self::__nc_from_raw_borrowed_checked(raw) }.map(Some)
```

[`ComRaw`](../../crates/core/src/raw_handle.rs#L21),
[`ComRef::__nc_from_raw_optional_borrowed_checked`](../../crates/core/src/ptr.rs),
[`raw::__nc_validate_iunknown_interface`](../../crates/core/src/ptr.rs),
[`safe_wrapper_method_body`](../../crates/idl/src/codegen/interface.rs).
-/

example : completeResult tables expected (.borrowed (optional := true) .shared) .success RawPair.null =
    .accepted none := rfl

example : completeResult tables expected (.borrowed (optional := false) .shared) .success RawPair.null =
    .rejected .requiredPairAbsent none := rfl

example : completeResult tables expected (.borrowed (optional := true) .shared) .success ⟨some 11, none⟩ =
    .rejected .malformedPair none := rfl

example : completeResult tables expected (.borrowed (optional := true) .shared) (.failure 2) RawPair.null =
    .rejected (.native 2) none := rfl

/-! The next examples use symbolic pairs to exercise exact identity,
declared ownership, and canonical boxed dispatch. -/

/-!
### Adopting an owned result

Shared rejection releases through the original owner operations. Boxed adoption
checks the supplied identity before asking for the canonical table. Success
keeps the same allocation and moves its owner to the selected table. The
boxed error branch releases the transferred boxed owner.

```rust
let checked = unsafe { crate::raw::validate_interface(raw) }
    .and_then(|()| unsafe { try_box_cast(raw.object.cast(), &T::INTERFACE_ID) });
```

[`ComArc::__nc_from_raw_owned_checked`](../../crates/core/src/ptr.rs#L206),
[`ComBox::__nc_from_raw_owned_checked`](../../crates/core/src/boxed.rs#L87).
-/

-- The same two words give different capabilities under different declarations.
example : completeResult tables expected .boxedOwner .success firstOwner.toRaw =
    .accepted (some (.owned (.boxed ⟨11, 22⟩))) := rfl

-- The incoming identity alone cannot manufacture a canonical projection.
example : completeResult tables expected .boxedOwner .success secondOwner.toRaw =
    .rejected .wrongIdentity (some (.boxed secondOwner)) := rfl

-- Table 30 matches the request, but the canonical revision on 22 does not.
example : completeResult tables ⟨7, 20⟩ .boxedOwner .success ⟨some 11, some 30⟩ =
    .rejected .wrongIdentity (some (.boxed ⟨11, 30⟩)) := rfl

/-!
The missing-identity fixture starts with one reference. After the rejected
borrow it still has one. After the rejected shared transfer it has zero.

```rust
assert_eq!(source.references.load(Ordering::Relaxed), 1);
// The fixture then passes its sole owner to the checked ComArc constructor.
assert_eq!(source.references.load(Ordering::Relaxed), 0);
```

[`missing_identity_preserves_borrow_and_releases_shared_transfer`](../../crates/core/src/ptr.rs).
-/

-- Table 32 is present and readable with a null identity pointer.
example : completeSharedResult identityAt expected true .success (⟨⟨11, 32⟩, 55⟩ : PresentSharedRecord).toRaw =
    .rejected .missingIdentity (some (.shared ⟨⟨11, 32⟩, 55⟩)) := rfl

example : completeSharedResult identityAt expected true .success ⟨⟨some 11, some 32⟩, none⟩ =
    .rejected .malformedPair none := rfl

example : completeSharedResult identityAt expected false .success ⟨⟨none, some 32⟩, some 55⟩ =
    .rejected .malformedPair none := rfl

example : checkSharedLender identityAt expected (⟨⟨11, 32⟩, 55⟩ : PresentSharedRecord).toRaw =
    .error .missingIdentity := rfl

example : completeResult tables expected .boxedOwner .success ⟨some 11, some 32⟩ =
    .rejected .missingIdentity (some (.boxed ⟨11, 32⟩)) := rfl

example : completeResult tables expected (.borrowed (optional := true) .shared) .success ⟨some 11, some 32⟩ =
    .rejected .missingIdentity none := rfl

example : completeResult tables expected (.borrowed (optional := false) .exclusive) .success firstOwner.toRaw =
    .accepted (some (.borrowed .exclusive firstOwner)) := rfl

example : completeResult tables expected (.borrowed (optional := true) .shared) .success ⟨none, some 30⟩ =
    .rejected .malformedPair none := rfl

example : completeResult tables expected .boxedOwner .success
    ⟨some 11, some 30⟩ = .rejected .wrongIdentity (some (.boxed ⟨11, 30⟩)) := rfl

example : completeResult tables expected (.borrowed (optional := false) .shared) .success
    ⟨some 11, some 31⟩ = .rejected .wrongIdentity none := rfl

/-!
### Adopting a 1-word shared weak return

[`ComWeak::__nc_from_raw_owned_checked`](../../crates/core/src/weak.rs#L89)
rejects null without releasing and releases a present token once when `try_cast`
rejects its identity, including after expiration
([`shared_identity_rejection_frees_the_final_expired_weak`](../../crates/core/src/lifetime/tests/admission.rs#L93)).
-/

private def checkWeakControl (addr : Nat) (requested : Identity) : Except Error Unit :=
  if addr = 41 ∧ requested = expected then .ok () else .error .wrongIdentity

example : completeWeakResult checkWeakControl expected .success (some 41) =
    .accepted (some (.owned (.weakShared 41))) := rfl

example : completeWeakResult checkWeakControl expected .success (some 42) =
    .rejected .wrongIdentity (some (.weakShared 42)) := rfl

example : completeWeakResult checkWeakControl expected .success none =
    .rejected .requiredPairAbsent none := rfl

/-!
## Checked adoption of moved inputs

The generated `IPair::offer` thunk runs the two checked boxed constructors on
entry before validating the receiver or output or extracting either result.
The Rust fixture exercises the generated slot and checks that each transferred
owner drops once on rejection and the output sentinel remains intact.

```rust
assert_eq!(status, expected);
assert_eq!(output, 17);
assert_eq!(left_drops.load(Ordering::SeqCst), 1);
assert_eq!(right_drops.load(Ordering::SeqCst), 1);
```

The Lean completion rule covers one boxed transfer at a time. A moved input
uses its successful-status branch to apply the same required shape and
identity rules. A rejected complete pair carries cleanup, while an incomplete
pair carries none. [`boxed_inputs_drop_on_early_rejection`](../../tests/com/integration-tests/exclusive_com.rs#L468).
-/

example : completeResult tables expected .boxedOwner .success
    ⟨some 11, none⟩ = .rejected .malformedPair none := rfl

/-- Replay the worked fixture from the same initial state as the theorem. -/
private def replay := replayVisitor identityAt expected .unvisited

/-!
## Finishing a scoped visitor

The first callback marks delivery before validation. Reentry marks a
duplicate and returns before validating its pair. The first entry can
still store the visitor's owned result, and final completion rejects the
duplicate. Lean's `VisitorProgress.visiting` starts after exact pair
validation and a late finish preserves the duplicate state.

```rust
match (state.delivery.get(), status.is_ok()) {
    (Delivery::Unvisited, false) => Err(status),
    (Delivery::Once, true) => state.result.take().ok_or(NC_E_INVALID_ARG)?,
    (Delivery::Duplicate, _) | (Delivery::Once, false) | (Delivery::Unvisited, true) => Err(NC_E_INVALID_ARG),
}
```

The provider supplies the live lender and calls the continuation
synchronously on the invoking thread. The generated higher-ranked closure
bounds the Rust handle's lifetime. [`VisitorState::deliver`](../../crates/core/src/scoped_result.rs#L176),
[`run_visitor`](../../crates/core/src/scoped_result.rs#L76),
[`with_child_mut` fixture](../../tests/com/integration-tests/exclusive_com.rs#L775).
-/

example : (replay [.attempt RawPair.null]).map (completeVisitor .success) = some (.ok .absent) := rfl

example : (replay [.attempt firstOwner.toRaw, .finish]).map (completeVisitor .success) =
    some (.ok .visited) := rfl

example : (replay []).map (completeVisitor .success) = some (.error .visitorCardinality) := rfl

example : (replay [.attempt firstOwner.toRaw]).map (completeVisitor .success) =
    some (.error .visitorCardinality) := rfl

/-!
The absence fixture attempts a second delivery after both-null. Its unused
visitor is dropped after native return. The reentry fixture calls the callback
from inside the first visitor and checks that the visitor runs once.

```rust
callback(context, ComRaw::null());
callback(context, view(&lender, &SCOPED));
assert_eq!(drops.get(), 0);
```

[`a_duplicate_after_absence_drops_the_unused_visitor_after_return`](../../crates/core/src/scoped_result/tests.rs#L171),
[`a_reentrant_duplicate_is_terminal_and_drops_the_result_after_return`](../../crates/core/src/scoped_result/tests.rs#L136).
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
The malformed-delivery fixture checks half-null, different IID, different
digest and a null identity pointer against a live lender.

```rust
assert_eq!(deliver(pair, NC_OK, &visits), Err(expected));
```

The fixture also checks that none of these pairs enters user code.
[`malformed_deliveries_do_not_invoke_the_visitor`](../../crates/core/src/scoped_result/tests.rs#L69).
-/

example : (replay [.attempt ⟨some 11, some 32⟩]).map (completeVisitor .success) =
    some (.error .missingIdentity) := rfl

example : (replay [.attempt ⟨some 11, some 30⟩]).map (completeVisitor .success) =
    some (.error .wrongIdentity) := rfl

/-!
The Lean examples distinguish a native failure before delivery from a
protocol failure after an absent callback. Rust can expose both as
`NC_E_INVALID_ARG`.

```rust
assert_eq!(deliver(ComRaw::null(), NC_E_INVALID_ARG, &visits), Err(NC_E_INVALID_ARG));
assert_eq!(visits.get(), 0);
```

[`status_and_delivery_must_indicate_one_completion`](../../crates/core/src/scoped_result/tests.rs#L87).
-/

example : (replay []).map (completeVisitor (.failure 4)) = some (.error (.native 4)) := rfl

example : (replay [.attempt RawPair.null]).map (completeVisitor (.failure 4)) =
    some (.error .visitorCardinality) := rfl

end Examples

end ComProof.Wire
