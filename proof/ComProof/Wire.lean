import ComProof.Access

/-!
# Completion of COM calls

This model starts with abstract raw words, an abstract lookup of a readable
table's interface identity, and native status. It checks which capability can
be adopted and which cleanup follows a rejected transfer. Dispatch loans, boxed owners, shared owners, and retainable lenders all use
two words. The slot declares the backing and whether the pair transfers
ownership or grants a loan. A matching provider, lawful lender,
readable backing and pinned code are premises. Layout, pointer provenance,
provider implementation and actual deallocation are outside the model.

## Rust correspondence

`NonNullComRaw` in `crates/core/src/arc.rs` carries both non-null words after
construction or raw admission. The native pair admits both-null for optional
slots and rejects either half-null without accessing a pointee. Only a
present pair reaches exact identity validation. Backing and authority come
from the slot's producer or actual live lender.

On a full pair, the model's optional lookup represents Rust's separate check
for a null identity pointer. Rust reports `NC_E_POINTER` for missing identity.
The model's `.wrongIdentity` groups the distinct IID and signature errors.

`completeResult` models checked completion before the SDK applies a direct
Rust return projection. `safe_wrapper_method_body` in
`crates/idl/src/codegen/interface.rs` checks the native status before reading
the output. The checked constructors on `ComRef` and `ComMut` in
`crates/core/src/arc.rs` inspect method pairs. `completeSharedResult` models
the shared raw-pair check used for factory transfers and by
`testing::try_shared_from_raw` in fixtures. Generated owning methods use
`completeNativeOwner` to classify the ABI status and move an existing owner.
`ComBox::try_from_raw`
in `crates/core/src/boxed.rs` selects canonical dispatch at a raw boxed import.
A moved raw input has no incoming status. It uses `adoptBoxedInput` to check
the pair and select its table. The caller applies the return projection after
completing the declared result.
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

-- The same shape decisions apply to every declared two-word ABI slot.
inductive PairShape where
  | absent
  | malformed
  | present (pair : PresentPair)
  deriving DecidableEq, Repr

/-- Classifies the two raw words without inspecting their pointees. -/
def RawPair.shape : RawPair → PairShape
  | ⟨none, none⟩ => .absent
  | ⟨some objectWord, some tableWord⟩ => .present ⟨objectWord, tableWord⟩
  | ⟨none, some _⟩ | ⟨some _, none⟩ => .malformed

@[simp] theorem shape_null : RawPair.null.shape = .absent := rfl

@[simp] theorem shape_explicit_null : (RawPair.mk none none).shape = .absent := rfl

@[simp] theorem shape_complete (object table : Nat) :
    (RawPair.mk (some object) (some table)).shape = .present ⟨object, table⟩ := rfl

@[simp] theorem shape_missing_object (table : Nat) :
    (RawPair.mk none (some table)).shape = .malformed := rfl

@[simp] theorem shape_missing_table (object : Nat) :
    (RawPair.mk (some object) none).shape = .malformed := rfl

theorem shape_preserves_words {raw : RawPair} {pair : PresentPair} :
    raw.shape = .present pair ↔ raw = pair.toRaw := by
  rcases raw with ⟨objectWord, tableWord⟩
  rcases pair with ⟨object, table⟩
  cases objectWord <;> cases tableWord <;> simp [PresentPair.toRaw]

inductive NativeStatus where
  | success
  /-- Magnitude of the negative native status. -/
  | failure (code : Nat)
  deriving DecidableEq, Repr

/-- Required ABI slots select their active arm by the sign of `NcStatus`. -/
def classifyNativeStatus (status : Int32) : NativeStatus :=
  match status.toInt with
  | .ofNat _ => .success
  | .negSucc magnitude => .failure (magnitude + 1)

/-- Internal error causes. Rust can use one status code for distinct causes. -/
inductive Error where
  | native (code : Nat)
  | malformedPair
  | missingIdentity
  | wrongIdentity
  | requiredPairAbsent
  | visitorCardinality
  | budgetOutOfRange
  deriving DecidableEq, Repr

/-- Admit an optional raw slot without reading any pointee. -/
def RawPair.admitOptional (raw : RawPair) : Except Error (Option PresentPair) :=
  match raw.shape with
  | .absent => .ok none
  | .malformed => .error .malformedPair
  | .present pair => .ok (some pair)

/-- A required raw slot accepts a complete pair and rejects the two other shapes. -/
def RawPair.admitRequired (raw : RawPair) : Except Error PresentPair :=
  match raw.shape with
  | .present pair => .ok pair
  | .absent => .error .requiredPairAbsent
  | .malformed => .error .malformedPair

/-- Select the admission rule declared for the slot. -/
private def RawPair.admitSlot (raw : RawPair) (optional : Bool) : Except Error (Option PresentPair) :=
  if optional then raw.admitOptional else raw.admitRequired.map some

/-- Rust optional handles encode only complete pairs or canonical absence. -/
def encodeOptional : Option PresentPair → RawPair
  | none => RawPair.null
  | some pair => pair.toRaw

/-- Encoding cannot produce either half-null shape. -/
theorem encoder_never_emits_half_null (input : Option PresentPair) :
    (encodeOptional input).shape ≠ .malformed := by
  cases input with
  | none => simp [encodeOptional]
  | some pair => cases pair <;> simp [encodeOptional, PresentPair.toRaw]

/-- Optional raw admission recovers the original typed encoding exactly. -/
@[simp] theorem optional_admission_roundtrip (input : Option PresentPair) :
    (encodeOptional input).admitOptional = .ok input := by
  cases input with
  | none => rfl
  | some pair => cases pair <;> rfl

/-- Required raw admission recovers the original present pair. -/
@[simp] theorem required_admission_roundtrip (pair : PresentPair) :
    pair.toRaw.admitRequired = .ok pair := by
  cases pair
  rfl

@[simp] theorem optional_admission_absent : RawPair.null.admitOptional = .ok none := rfl

@[simp] theorem required_admission_absent :
    RawPair.null.admitRequired = .error .requiredPairAbsent := rfl

/-- Optional admission preserves both words for each successful input. -/
theorem optional_admission_preserves_words {raw : RawPair} {input : Option PresentPair} :
    raw.admitOptional = .ok input ↔ raw = encodeOptional input := by
  cases input with
  | none =>
      rcases raw with ⟨objectWord, tableWord⟩
      cases objectWord <;> cases tableWord <;>
        simp [RawPair.admitOptional, encodeOptional, RawPair.null]
  | some pair =>
      change raw.admitOptional = .ok (some pair) ↔ raw = pair.toRaw
      rw [← shape_preserves_words]
      cases h : raw.shape <;> simp [RawPair.admitOptional, h]

/-- Required admission preserves the exact supplied object and table words. -/
theorem required_admission_preserves_words {raw : RawPair} {pair : PresentPair} :
    raw.admitRequired = .ok pair ↔ raw = pair.toRaw := by
  rw [← shape_preserves_words]
  cases h : raw.shape <;> simp [RawPair.admitRequired, h]

private theorem admit_slot_absent_iff {raw : RawPair} {optional : Bool} :
    raw.admitSlot optional = .ok none ↔ optional = true ∧ raw = RawPair.null := by
  cases optional with
  | true => simp [RawPair.admitSlot, optional_admission_preserves_words, encodeOptional]
  | false => cases h : raw.admitRequired <;> simp [RawPair.admitSlot, h, Except.map]

private theorem admit_slot_keeps_words {raw : RawPair} {optional : Bool} {pair : PresentPair}
    (admitted : raw.admitSlot optional = .ok (some pair)) : raw = pair.toRaw := by
  cases optional with
  | false =>
      cases required : raw.admitRequired with
      | error => simp [RawPair.admitSlot, required, Except.map] at admitted
      | ok original =>
          simp [RawPair.admitSlot, required, Except.map] at admitted
          subst original
          exact required_admission_preserves_words.mp required
  | true => exact optional_admission_preserves_words.mp admitted

theorem admission_missing_object (table : Nat) :
    (RawPair.mk none (some table)).admitOptional = .error .malformedPair ∧
      (RawPair.mk none (some table)).admitRequired = .error .malformedPair := ⟨rfl, rfl⟩

theorem admission_missing_table (object : Nat) :
    (RawPair.mk (some object) none).admitOptional = .error .malformedPair ∧
      (RawPair.mk (some object) none).admitRequired = .error .malformedPair := ⟨rfl, rfl⟩

/-- Check exact identity through the common prefix of a present table.
Readable metadata and genuine backing are premises of the declared slot.
Both IID and digest mismatches have the same modeled custody effect. -/
def checkPresent (identityAt : Nat → Option Identity) (expected : Identity)
    (pair : PresentPair) : Except Error Unit :=
  match identityAt pair.tableWord with
  | none => .error .missingIdentity
  | some actual => if actual = expected then .ok () else .error .wrongIdentity

theorem checkPresent_ok_iff (identityAt : Nat → Option Identity) (expected : Identity)
    (pair : PresentPair) :
    checkPresent identityAt expected pair = .ok () ↔
      identityAt pair.tableWord = some expected := by
  cases identity : identityAt pair.tableWord with
  | none => simp [checkPresent, identity]
  | some actual =>
      by_cases same : actual = expected <;> simp [checkPresent, identity, same]

/-- An ordinary borrowed result or a first scoped delivery keeps the supplied
pair after checking the slot's shape rule and exact identity. -/
def checkBorrowedPair (identityAt : Nat → Option Identity) (expected : Identity)
    (optional : Bool) (raw : RawPair) : Except Error (Option PresentPair) :=
  match raw.admitSlot optional with
  | .error error => .error error
  | .ok none => .ok none
  | .ok (some pair) => (checkPresent identityAt expected pair).map (fun () => some pair)

private theorem checked_borrow_absent_iff {optional : Bool} :
    checkBorrowedPair identityAt expected optional raw = .ok none ↔
      optional = true ∧ raw = RawPair.null := by
  rw [← admit_slot_absent_iff]
  cases admitted : raw.admitSlot optional with
  | error => simp [checkBorrowedPair, admitted]
  | ok loan =>
      cases loan with
      | none => simp [checkBorrowedPair, admitted]
      | some pair =>
          cases signed : checkPresent identityAt expected pair <;>
            simp [checkBorrowedPair, admitted, signed, Except.map]

/-- Both half-null forms fail even when all supplied identity reads would
succeed. The result is independent of the identity reader. -/
theorem borrowed_half_null_ignores_identity (identityAt : Nat → Option Identity)
    (expected : Identity) (optional : Bool) (word : Nat) :
    checkBorrowedPair identityAt expected optional ⟨none, some word⟩ = .error .malformedPair ∧
    checkBorrowedPair identityAt expected optional ⟨some word, none⟩ = .error .malformedPair := by
  cases optional <;> exact ⟨rfl, rfl⟩

/-- A checked ordinary or scoped loan keeps the admitted exact pair. The
provider still supplies the actual live lender and the declared access. -/
theorem checked_borrow_preserves_words_and_identity {optional : Bool}
    (checked : checkBorrowedPair identityAt expected optional raw = .ok (some pair)) :
    raw = pair.toRaw ∧ identityAt pair.tableWord = some expected := by
  cases admitted : raw.admitSlot optional with
  | error => simp [checkBorrowedPair, admitted] at checked
  | ok loan =>
      cases loan with
      | none => simp [checkBorrowedPair, admitted] at checked
      | some original =>
          cases signed : checkPresent identityAt expected original with
          | error => simp [checkBorrowedPair, admitted, signed, Except.map] at checked
          | ok success =>
              cases success
              simp [checkBorrowedPair, admitted, signed, Except.map] at checked
              subst original
              exact ⟨admit_slot_keeps_words admitted, (checkPresent_ok_iff _ _ _).mp signed⟩

/-- The two-word result contract permits optional loans and a required box. -/
inductive ResultKind : Bool → Type where
  | borrowed {optional : Bool} (access : Access) : ResultKind optional
  | boxedOwner : ResultKind false

/-- The authority owed cleanup on identity rejection or late output error. A
shared token names the original transferred pair. Its declared backing grants release authority. -/
inductive OwnerToken where
  | boxed (pair : PresentPair)
  | shared (record : PresentPair)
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

/-- The ownership declared by a generated result slot. Only shared strong
results can use optional presence. -/
inductive OwnerSlot where
  | shared (optional : Bool)
  | boxed
  | weakShared
  deriving DecidableEq, Repr

/-- The words of a typed owner have already been established by the producer. -/
def OwnerSlot.Payload : OwnerSlot → Type
  | .shared _ | .boxed => PresentPair
  | .weakShared => Nat

/-- Record the cleanup owed by the exact declared payload. -/
def OwnerSlot.token : (slot : OwnerSlot) → slot.Payload → OwnerToken
  | .shared _, pair => .shared pair
  | .boxed, pair => .boxed pair
  | .weakShared, control => .weakShared control

/-- Status selects which output storage is active for the declared slot. -/
inductive OwnedResultStatus : OwnerSlot → Type where
  | failure {slot : OwnerSlot} (code : Nat) : OwnedResultStatus slot
  | present {slot : OwnerSlot} : OwnedResultStatus slot
  | absent : OwnedResultStatus (.shared true)

/-- `NC_S_ABSENT` has meaning only for an optional shared return. Every
other nonnegative status selects a present owner for a generated owning slot. -/
def classifyOwnerStatus (slot : OwnerSlot) (status : Int32) : OwnedResultStatus slot :=
  match classifyNativeStatus status with
  | .failure code => .failure code
  | .success =>
      match slot with
      | .shared true => if status.toInt = 1 then .absent else .present
      | .shared false | .boxed | .weakShared => .present

/-- The writer establishes the admitted owner before reporting present success.
The generated caller reads it directly, once, into pending output custody. -/
def completeTypedOwner {slot : OwnerSlot} (status : OwnedResultStatus slot) (read : Unit → slot.Payload) :
    ResultCompletion :=
  match status with
  | .failure code => .rejected (.native code) none
  | .absent => .accepted none
  | .present => .accepted (some (.owned (slot.token (read ()))))

/-- Complete a generated owner from its numeric native status and declared slot. -/
def completeNativeOwner (slot : OwnerSlot) (status : Int32) (read : Unit → slot.Payload) :
    ResultCompletion :=
  completeTypedOwner (classifyOwnerStatus slot status) read

theorem typed_owner_error_ignores_output (slot : OwnerSlot) (status : Int32)
    (negative : status.toInt = .negSucc code) (read : Unit → slot.Payload) :
    completeNativeOwner slot status read = .rejected (.native (code + 1)) none := by
  simp [completeNativeOwner, classifyOwnerStatus, classifyNativeStatus, negative, completeTypedOwner]

theorem optional_owner_absence_ignores_output (read : Unit → PresentPair) :
    completeNativeOwner (.shared true) 1 read = .accepted none := rfl

theorem optional_owner_absence_iff (status : Int32) (read : Unit → PresentPair) :
    completeNativeOwner (.shared true) status read = .accepted none ↔ status.toInt = 1 := by
  cases signed : status.toInt with
  | ofNat code =>
      simp only [completeNativeOwner, classifyOwnerStatus, classifyNativeStatus, signed]
      split <;> simp_all [completeTypedOwner]
  | negSucc code =>
      simp [completeNativeOwner, classifyOwnerStatus, classifyNativeStatus, signed, completeTypedOwner]

theorem required_owner_never_absent {slot : OwnerSlot} (required : slot ≠ .shared true)
    (status : Int32) (read : Unit → slot.Payload) :
    completeNativeOwner slot status read ≠ .accepted none := by
  unfold completeNativeOwner
  cases classifyOwnerStatus slot status <;> simp_all [completeTypedOwner]

theorem typed_owner_success_preserves_transfer {slot : OwnerSlot} {status : Int32}
    (present : classifyOwnerStatus slot status = .present) (owner : slot.Payload) :
    completeNativeOwner slot status (fun () => owner) = .accepted (some (.owned (slot.token owner))) := by
  simp [completeNativeOwner, present, completeTypedOwner]

example (pair : PresentPair) :
    completeNativeOwner (.shared false) 1 (fun () => pair) = .accepted (some (.owned (.shared pair))) := rfl

example (pair : PresentPair) :
    completeNativeOwner (.shared true) 2 (fun () => pair) = .accepted (some (.owned (.shared pair))) := rfl

example (pair : PresentPair) :
    completeNativeOwner .boxed 1 (fun () => pair) = .accepted (some (.owned (.boxed pair))) := rfl

example (control : Nat) :
    completeNativeOwner .weakShared 1 (fun () => control) = .accepted (some (.owned (.weakShared control))) := rfl

/-- Raw receiver ingress passes a present address to storage recovery. The
recovery operation can separately reject a busy or otherwise unavailable borrow. -/
def withReceiver (word : Option Nat) (recover : Nat → Except Error α) : Except Error α :=
  match word with
  | none => .error .requiredPairAbsent
  | some address => recover address

theorem missing_receiver_skips_storage (recover : Nat → Except Error α) :
    withReceiver none recover = .error .requiredPairAbsent := rfl

theorem present_receiver_passes_original_address (address : Nat) (recover : Nat → Except Error α) :
    withReceiver (some address) recover = recover address := rfl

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

/-- Run the result reader and decoder only when native status initializes
the output. A negative status carries no result custody. -/
def readResult (status : NativeStatus) (read : Unit → RawPair)
    (decode : RawPair → ResultCompletion) : ResultCompletion :=
  match status with
  | .failure code => .rejected (.native code) none
  | .success => decode (read ())

/-- Failed dispatch never uses the output reader or its decoder. -/
theorem failed_status_skips_result_reader (code : Nat) (read : Unit → RawPair)
    (decode : RawPair → ResultCompletion) :
    readResult (.failure code) read decode = .rejected (.native code) none := rfl

/-- Given boxed backing and an admitted pair, validate the supplied table
before selecting canonical dispatch. Rejection always owes the original
boxed credit. Lookup may replace the table word while preserving the object. -/
def adoptBoxedPair (tables : TableLookup) (expected : Identity) (pair : PresentPair) :
    ResultCompletion :=
  match checkPresent tables.suppliedIdentity expected pair with
  | .error error => .rejected error (some (.boxed pair))
  | .ok () =>
      match tables.boxedCanonical pair.objectWord expected with
      | .ok table => .accepted (some (.owned (.boxed { pair with tableWord := table })))
      | .error error => .rejected error (some (.boxed pair))

/-- A raw boxed input carries custody only when both words are present.
This rule is independent of all other argument slots. -/
def adoptBoxedInput (tables : TableLookup) (expected : Identity) (raw : RawPair) :
    ResultCompletion :=
  match raw.admitRequired with
  | .error error => .rejected error none
  | .ok pair => adoptBoxedPair tables expected pair

/-- Check an active raw loan result or a boxed transfer presented to an
explicit checked raw adapter. Generated boxed returns use `completeTypedOwner`. -/
def completeResult (tables : TableLookup) (expected : Identity)
    {optional : Bool} (kind : ResultKind optional) (status : NativeStatus) (raw : RawPair) :
    ResultCompletion :=
  readResult status (fun () => raw) fun pair =>
    match kind with
    | .borrowed access =>
        match checkBorrowedPair tables.suppliedIdentity expected optional pair with
        | .error error => .rejected error none
        | .ok admitted => .accepted (admitted.map (Capability.borrowed access))
    | .boxedOwner => adoptBoxedInput tables expected pair

/-- Checked raw completion skips the output on a negative status. -/
theorem failed_result_ignores_output (tables : TableLookup) (expected : Identity)
    {optional : Bool} (kind : ResultKind optional) (code : Nat) (raw : RawPair) :
    completeResult tables expected kind (.failure code) raw =
      .rejected (.native code) none := rfl

/-- A successful nullable loan accepts canonical absence. -/
theorem optional_absence_is_success (tables : TableLookup) (expected : Identity)
    (kind : ResultKind true) :
    completeResult tables expected kind .success RawPair.null =
      .accepted none := by
  cases kind
  rfl

/-- Required checked slots report absent pairs separately from half-null. -/
theorem required_absence_is_rejected (tables : TableLookup) (expected : Identity)
    (kind : ResultKind false) :
    completeResult tables expected kind .success RawPair.null =
      .rejected .requiredPairAbsent none := by
  cases kind <;> rfl

/-- Checked absence requires successful status, declared optionality and
both result words null. -/
theorem checked_absence_iff_successful_optional_null (tables : TableLookup)
    (expected : Identity) {optional : Bool} (kind : ResultKind optional) (status : NativeStatus)
    (raw : RawPair) :
    completeResult tables expected kind status raw = .accepted none ↔
      status = .success ∧ optional = true ∧ raw = RawPair.null := by
  cases status with
  | failure => simp [completeResult, readResult]
  | success =>
      cases kind with
      | borrowed access =>
          rw [← checked_borrow_absent_iff (identityAt := tables.suppliedIdentity) (expected := expected)]
          cases checked : checkBorrowedPair tables.suppliedIdentity expected optional raw with
          | error => simp [completeResult, readResult, checked]
          | ok loan => cases loan <;> simp [completeResult, readResult, checked]
      | boxedOwner =>
          cases h : raw.admitRequired with
          | error => simp [completeResult, readResult, adoptBoxedInput, h]
          | ok pair =>
              cases sign : checkPresent tables.suppliedIdentity expected pair with
              | error => simp [completeResult, readResult, adoptBoxedInput, adoptBoxedPair, h, sign]
              | ok passed =>
                  cases passed
                  cases canonical : tables.boxedCanonical pair.objectWord expected <;>
                    simp [completeResult, readResult, adoptBoxedInput, adoptBoxedPair, h, sign, canonical]

/-- An ordinary borrowed result never retains or releases an owner. -/
theorem borrowed_result_has_no_owned_effect (tables : TableLookup)
    (expected : Identity) (optional : Bool) (access : Access) (status : NativeStatus)
    (raw : RawPair) :
    match completeResult tables expected (.borrowed (optional := optional) access) status raw with
    | .accepted (some (.owned _)) | .rejected _ (some _) => False
    | _ => True := by
  cases status with
  | failure => simp [completeResult, readResult]
  | success =>
      cases checked : checkBorrowedPair tables.suppliedIdentity expected optional raw with
      | error => simp [completeResult, readResult, checked]
      | ok loan => cases loan <;> simp [completeResult, readResult, checked]

/-- Successful ordinary result completion exposes the admitted pair unchanged. -/
theorem borrowed_result_preserves_words_and_identity {optional : Bool}
    (result : completeResult tables expected (.borrowed (optional := optional) access) status raw =
      .accepted (some (.borrowed access pair))) :
    status = .success ∧ raw = pair.toRaw ∧ tables.suppliedIdentity pair.tableWord = some expected := by
  cases status with
  | failure => simp [completeResult, readResult] at result
  | success =>
      cases checked : checkBorrowedPair tables.suppliedIdentity expected optional raw with
      | error => simp [completeResult, readResult, checked] at result
      | ok loan =>
          cases loan with
          | none => simp [completeResult, readResult, checked] at result
          | some original =>
              have same : original = pair := by simpa [completeResult, readResult, checked] using result
              subst original
              exact ⟨rfl, checked_borrow_preserves_words_and_identity checked⟩

/-- A complete box rejected by the supplied identity check owes one release
from its original boxed header. -/
theorem boxed_identity_rejection_keeps_cleanup
    (admitted : raw.admitRequired = .ok pair)
    (rejected : checkPresent tables.suppliedIdentity expected pair = .error error) :
    completeResult tables expected .boxedOwner .success raw =
      .rejected error (some (.boxed pair)) := by
  simp [completeResult, readResult, adoptBoxedInput, adoptBoxedPair, admitted, rejected]

/-- A complete box with no supplied identity owes the same boxed cleanup. -/
theorem boxed_missing_identity_keeps_cleanup
    (admitted : raw.admitRequired = .ok pair)
    (missing : checkPresent tables.suppliedIdentity expected pair = .error .missingIdentity) :
    completeResult tables expected .boxedOwner .success raw =
      .rejected .missingIdentity (some (.boxed pair)) :=
  boxed_identity_rejection_keeps_cleanup admitted missing

/-- Settle an admitted pair under the declared shared-transfer contract. The
original pair supplies cleanup on rejection and the callable view on success. -/
def adoptSharedPair (identityAt : Nat → Option Identity) (expected : Identity)
    (owner : PresentPair) : ResultCompletion :=
  match checkPresent identityAt expected owner with
  | .ok () => .accepted (some (.owned (.shared owner)))
  | .error error => .rejected error (some (.shared owner))

/-- A raw shared proposal supplies custody only after required pair admission. -/
private def decodeSharedResult (identityAt : Nat → Option Identity) (expected : Identity)
    (raw : RawPair) : ResultCompletion :=
  match raw.admitRequired with
  | .error error => .rejected error none
  | .ok owner => adoptSharedPair identityAt expected owner

/-- Status precedes pair admission for a raw shared transfer. -/
def completeSharedResult (identityAt : Nat → Option Identity) (expected : Identity)
    (status : NativeStatus) (raw : RawPair) : ResultCompletion :=
  readResult status (fun () => raw) (decodeSharedResult identityAt expected)

theorem failed_shared_result_ignores_output (identityAt : Nat → Option Identity) (expected : Identity)
    (code : Nat) (raw : RawPair) :
    completeSharedResult identityAt expected (.failure code) raw =
      .rejected (.native code) none := rfl

theorem malformed_shared_has_no_custody (malformed : raw.shape = .malformed) :
    completeSharedResult identityAt expected .success raw =
      .rejected .malformedPair none := by
  simp [completeSharedResult, readResult, decodeSharedResult, RawPair.admitRequired, malformed]

theorem required_shared_null_has_no_custody (identityAt : Nat → Option Identity)
    (expected : Identity) :
    completeSharedResult identityAt expected .success RawPair.null =
      .rejected .requiredPairAbsent none := rfl

/-- A complete active transfer uses its admitted pair directly. -/
theorem complete_admitted_shared_result (admitted : raw.admitRequired = .ok owner) :
    completeSharedResult identityAt expected .success raw =
      adoptSharedPair identityAt expected owner := by
  simp [completeSharedResult, readResult, decodeSharedResult, admitted]

theorem rejected_shared_releases_original (owner : PresentPair)
    (rejected : checkPresent identityAt expected owner = .error error) :
    completeSharedResult identityAt expected .success owner.toRaw =
      .rejected error (some (.shared owner)) := by
  rw [complete_admitted_shared_result (required_admission_roundtrip owner)]
  simp [adoptSharedPair, rejected]

/-- Raw required-slot validation admits the pair before reading its signed
common prefix. It yields both exact supplied words on success. -/
def checkRequiredPair (identityAt : Nat → Option Identity) (expected : Identity)
    (raw : RawPair) : Except Error PresentPair :=
  match raw.admitRequired with
  | .error error => .error error
  | .ok lender => (checkPresent identityAt expected lender).map (fun () => lender)

/-- Raw exact validation preserves both words and proves the supplied identity. -/
theorem exact_pair_preserves_words_and_identity
    (checked : checkRequiredPair identityAt expected raw = .ok lender) :
    raw = lender.toRaw ∧ identityAt lender.tableWord = some expected := by
  cases admitted : raw.admitRequired with
  | error => simp [checkRequiredPair, admitted] at checked
  | ok original =>
      cases signed : checkPresent identityAt expected original with
      | error => simp [checkRequiredPair, admitted, signed, Except.map] at checked
      | ok passed =>
          cases passed
          simp [checkRequiredPair, admitted, signed, Except.map] at checked
          subst original
          exact ⟨required_admission_preserves_words.mp admitted, (checkPresent_ok_iff _ _ _).mp signed⟩

/-- The immutable catalog selects an exact table for the original allocation.
The provider supplies readable backing and the canonical table invariant. -/
structure SharedCatalog (identityAt : Nat → Option Identity) where
  /-- Lookup by original allocation address and signed identity. -/
  lookup : Nat → Identity → Except Error Nat
  /-- Each successful selection identifies the requested canonical table. -/
  exactTable : ∀ {object expected table}, lookup object expected = .ok table →
    identityAt table = some expected

/-- Internal shared selection starts with the present pair of a live owner
or lender and substitutes only the table returned by its genuine catalog. -/
def selectSharedView (identityAt : Nat → Option Identity) (catalog : SharedCatalog identityAt)
    (expected : Identity) (source : PresentPair) : Except Error PresentPair :=
  (catalog.lookup source.objectWord expected).map fun tableWord => { source with tableWord }

/-- Raw selection admits its independent lender input before catalog access. -/
def selectRawSharedView (identityAt : Nat → Option Identity) (catalog : SharedCatalog identityAt)
    (expected : Identity) (raw : RawPair) : Except Error PresentPair :=
  raw.admitRequired.bind (selectSharedView identityAt catalog expected)

theorem raw_selection_half_null_ignores_catalog (identityAt : Nat → Option Identity)
    (catalog : SharedCatalog identityAt) (expected : Identity) (word : Nat) :
    selectRawSharedView identityAt catalog expected ⟨none, some word⟩ = .error .malformedPair ∧
    selectRawSharedView identityAt catalog expected ⟨some word, none⟩ = .error .malformedPair :=
  ⟨rfl, rfl⟩

theorem selected_view_keeps_origin (source : PresentPair)
    (checked : selectSharedView identityAt catalog expected source = .ok selected) :
    selected.objectWord = source.objectWord ∧ identityAt selected.tableWord = some expected := by
  cases choice : catalog.lookup source.objectWord expected with
  | error => simp [selectSharedView, choice, Except.map] at checked
  | ok table =>
      simp [selectSharedView, choice, Except.map] at checked
      subst selected
      exact ⟨rfl, catalog.exactTable choice⟩

/-- The selected success arm transfers one shared pair. The failure arm
carries the native error without exposing the inactive payload. -/
abbrev FactoryWire := Except Nat RawPair

/-- Host and SDK completion use the same required shared transfer rule after
registration selects the matching native bootstrap. -/
def completeFactory (identityAt : Nat → Option Identity) (expected : Identity) :
    FactoryWire → ResultCompletion
  | .error code => .rejected (.native code) none
  | .ok raw => decodeSharedResult identityAt expected raw

/-- `NcFactoryResult` uses the sign of the returned status to select its union
arm. A failure has no active owner storage to read. -/
def completeNativeFactory (identityAt : Nat → Option Identity) (expected : Identity)
    (status : Int32) (read : Unit → RawPair) : ResultCompletion :=
  match classifyNativeStatus status with
  | .failure code => completeFactory identityAt expected (.error code)
  | .success => completeFactory identityAt expected (.ok (read ()))

theorem negative_factory_skips_output (status : Int32) (negative : status.toInt = .negSucc code)
    (read : Unit → RawPair) :
    completeNativeFactory identityAt expected status read = .rejected (.native (code + 1)) none := by
  simp [completeNativeFactory, classifyNativeStatus, negative, completeFactory]

theorem nonnegative_factory_reads_owner (status : Int32) (nonnegative : status.toInt = .ofNat code)
    (read : Unit → RawPair) :
    completeNativeFactory identityAt expected status read = completeFactory identityAt expected (.ok (read ())) := by
  simp [completeNativeFactory, classifyNativeStatus, nonnegative]

theorem factory_code_one_reads_owner (read : Unit → RawPair) :
    completeNativeFactory identityAt expected 1 read = completeFactory identityAt expected (.ok (read ())) := rfl

theorem factory_failure_has_no_owner (identityAt : Nat → Option Identity)
    (expected : Identity) (code : Nat) :
    completeFactory identityAt expected (.error code) = .rejected (.native code) none := rfl

theorem factory_identity_rejection_has_one_owner (owner : PresentPair)
    (rejected : checkPresent identityAt expected owner = .error error) :
    completeFactory identityAt expected (.ok owner.toRaw) = .rejected error (some (.shared owner)) :=
  rejected_shared_releases_original owner rejected

/-- Accepted host forwarding preserves both words, including a compatible
incoming table. Erased projection occurs after forwarding. -/
theorem accepted_factory_forward_preserves_record
    (accepted : completeFactory identityAt expected wire = .accepted (some (.owned (.shared owner)))) :
    wire = .ok owner.toRaw ∧ identityAt owner.tableWord = some expected ∧
      completeFactory identityAt expected (.ok owner.toRaw) = .accepted (some (.owned (.shared owner))) := by
  cases wire with
  | error => simp [completeFactory] at accepted
  | ok raw =>
      cases admitted : raw.admitRequired with
      | error => simp [completeFactory, decodeSharedResult, admitted] at accepted
      | ok original =>
          cases sign : checkPresent identityAt expected original with
          | error =>
              simp [completeFactory, decodeSharedResult, admitted, adoptSharedPair, sign] at accepted
          | ok passed =>
              cases passed
              have same : original = owner := by
                simpa [completeFactory, decodeSharedResult, admitted, adoptSharedPair, sign] using accepted
              subst original
              have words := required_admission_preserves_words.mp admitted
              exact ⟨congrArg Except.ok words, (checkPresent_ok_iff _ _ _).mp sign, words ▸ accepted⟩

/-- Erased root selection moves the original owner into the selected view or
returns its one original cleanup. It acquires no strong credit. -/
def completeFactoryProjection (identityAt : Nat → Option Identity) (catalog : SharedCatalog identityAt)
    (expected : Identity) (owner : PresentPair) : ResultCompletion :=
  match selectSharedView identityAt catalog expected owner with
  | .ok view => .accepted (some (.owned (.shared view)))
  | .error error => .rejected error (some (.shared owner))

theorem failed_factory_projection_releases_original (owner : PresentPair)
    (failed : selectSharedView identityAt catalog expected owner = .error error) :
    completeFactoryProjection identityAt catalog expected owner =
      .rejected error (some (.shared owner)) := by
  simp [completeFactoryProjection, failed]

theorem successful_factory_projection_preserves_owner (owner : PresentPair)
    (checked : selectSharedView identityAt catalog expected owner = .ok selected) :
    completeFactoryProjection identityAt catalog expected owner = .accepted (some (.owned (.shared selected))) ∧
      selected.objectWord = owner.objectWord ∧ identityAt selected.tableWord = some expected := by
  exact ⟨by simp [completeFactoryProjection, checked], selected_view_keeps_origin owner checked⟩

/-- The declaration determines whether the exact pair supplies only a loan
or a transferred owner token. -/
theorem same_pair_respects_declared_custody (tables : TableLookup) (pair : PresentPair)
    (exactId : checkPresent tables.suppliedIdentity expected pair = .ok ()) :
    completeResult tables expected (.borrowed access : ResultKind false) .success pair.toRaw =
      .accepted (some (.borrowed access pair)) ∧
    completeSharedResult tables.suppliedIdentity expected .success pair.toRaw =
      .accepted (some (.owned (.shared pair))) := by
  refine ⟨?_, ?_⟩
  · simp [completeResult, readResult, checkBorrowedPair, RawPair.admitSlot, Except.map, exactId]
  · rw [complete_admitted_shared_result (required_admission_roundtrip pair)]
    simp [adoptSharedPair, exactId]

/-- Canonical adoption transfers the existing boxed owner and changes only its
table. The incoming exact identity must be checked first. -/
theorem boxed_adoption_uses_canonical_table
    (admitted : raw.admitRequired = .ok pair)
    (checked : checkPresent tables.suppliedIdentity expected pair = .ok ())
    (canonical : tables.boxedCanonical pair.objectWord expected = .ok table) :
    completeResult tables expected .boxedOwner .success raw =
      .accepted (some (.owned (.boxed { pair with tableWord := table }))) := by
  simp [completeResult, readResult, adoptBoxedInput, adoptBoxedPair, admitted, checked, canonical]

/-- Successful canonical selection supplies the exact table on the same object. -/
theorem boxed_adoption_preserves_selected_identity
    (lookupExact : ∀ objectWord table, tables.boxedCanonical objectWord expected = .ok table →
      tables.suppliedIdentity table = some expected)
    (adopted : completeResult tables expected .boxedOwner .success raw =
      .accepted (some (.owned token))) :
    ∃ (original selected : PresentPair), raw = original.toRaw ∧ token = .boxed selected ∧
      selected.objectWord = original.objectWord ∧ tables.suppliedIdentity selected.tableWord = some expected := by
  cases admitted : raw.admitRequired with
  | error => simp [completeResult, readResult, adoptBoxedInput, admitted] at adopted
  | ok pair =>
      cases check : checkPresent tables.suppliedIdentity expected pair with
      | error => simp [completeResult, readResult, adoptBoxedInput, adoptBoxedPair, admitted, check] at adopted
      | ok passed =>
          cases passed
          cases canonical : tables.boxedCanonical pair.objectWord expected with
          | error =>
              simp [completeResult, readResult, adoptBoxedInput, adoptBoxedPair, admitted, check, canonical] at adopted
          | ok selected =>
              simp [completeResult, readResult, adoptBoxedInput, adoptBoxedPair, admitted, check, canonical] at adopted
              subst token
              exact ⟨pair, { pair with tableWord := selected }, required_admission_preserves_words.mp admitted,
                rfl, rfl, lookupExact pair.objectWord selected canonical⟩

/-- Failure of canonical lookup releases the original admitted allocation. -/
theorem canonical_rejection_keeps_boxed_cleanup
    (admitted : raw.admitRequired = .ok pair)
    (checked : checkPresent tables.suppliedIdentity expected pair = .ok ())
    (canonical : tables.boxedCanonical pair.objectWord expected = .error error) :
    completeResult tables expected .boxedOwner .success raw =
      .rejected error (some (.boxed pair)) := by
  simp [completeResult, readResult, adoptBoxedInput, adoptBoxedPair, admitted, checked, canonical]

/-- Neither half-null box reaches the supplied identity or canonical catalog,
and neither carries a boxed credit. -/
theorem boxed_half_null_ignores_identity_and_catalog (tables : TableLookup) (expected : Identity)
    (word : Nat) :
    adoptBoxedInput tables expected ⟨none, some word⟩ = .rejected .malformedPair none ∧
    adoptBoxedInput tables expected ⟨some word, none⟩ = .rejected .malformedPair none := ⟨rfl, rfl⟩

/-- Checks a required 1-word `NcSharedWeakRaw` at an explicit raw adapter.
A generated weak result uses `completeTypedOwner`. Null transfers nothing
(modeled with `.requiredPairAbsent`, matching Rust's
`NC_E_POINTER`); a present token rejected by `try_cast` owes one
`NcSharedLifetimeState::weak_release`. See
[`testing::try_weak_from_raw`](../../crates/core/src/testing.rs). -/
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

/-- Failed raw completion ignores the weak control word. -/
theorem weak_failed_result_ignores_output (checkWeak : Nat → Identity → Except Error Unit)
    (expected : Identity) (code : Nat) (control : Option Nat) :
    completeWeakResult checkWeak expected (.failure code) control =
      .rejected (.native code) none := rfl

/-- A null weak control word transfers no weak reference. -/
theorem weak_null_has_no_owner (checkWeak : Nat → Identity → Except Error Unit)
    (expected : Identity) :
    completeWeakResult checkWeak expected .success none =
      .rejected .requiredPairAbsent none := rfl

/-- Rejecting a present raw weak token on identity lookup leaves one weak cleanup. -/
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
      some (match checkBorrowedPair identityAt expected true raw with
      | .ok (some _) => .visiting
      | .ok none => .finished (.ok .absent)
      | .error error => .finished (.error error))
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
        events = [.attempt raw, .finish] ∧ checkBorrowedPair identityAt expected true raw = .ok (some pair) := by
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
          cases checked : checkBorrowedPair identityAt expected true raw with
          | error =>
              simp [replayVisitor, advanceVisitor, checked, replay_finished_visited_iff]
          | ok loan =>
              cases loan with
              | none =>
                  simp [replayVisitor, advanceVisitor, checked, replay_finished_visited_iff]
              | some pair =>
                  simp [replayVisitor, advanceVisitor, checked, replay_visiting_visited_iff]
                  exact ⟨fun done => ⟨raw, ⟨rfl, done⟩, pair, checked⟩,
                    fun ⟨_, ⟨_, done⟩, _, _⟩ => done⟩

/-- Successful visitation ties the callback's words and signed identity to
the same pair checked for that delivery. The lender remains a live premise. -/
theorem visitor_success_preserves_words_and_identity (status : NativeStatus)
    (events : List VisitorEvent)
    (visited : (replayVisitor identityAt expected .unvisited events).map (completeVisitor status) =
      some (.ok .visited)) :
    ∃ pair : PresentPair, events = [.attempt pair.toRaw, .finish] ∧ identityAt pair.tableWord = some expected := by
  obtain ⟨_, raw, pair, delivery, checked⟩ := (visitor_success_iff_one_checked_delivery status events).mp visited
  obtain ⟨words, exactId⟩ := checked_borrow_preserves_words_and_identity checked
  exact ⟨pair, words ▸ delivery, exactId⟩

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
`ComRaw` output. Optional admission accepts both-null and rejects either
half-null before reading table metadata. Required admission also rejects
both-null. Rust reports `NC_E_POINTER` for each rejected shape.

[`ComRaw`](../../crates/core/src/raw_handle.rs#L21),
[`ComRef::try_from_optional_raw`](../../crates/core/src/arc.rs),
[`testing::validate_iunknown`](../../crates/core/src/testing.rs),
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
### Converting a raw owner

Shared rejection releases through the original common header. Boxed adoption
checks the supplied identity before asking for the canonical table. Success
keeps the same allocation and moves its owner to the selected table. The
boxed error branch releases the transferred boxed owner.

[`testing::try_shared_from_raw`](../../crates/core/src/testing.rs),
[`ComBox::try_from_raw`](../../crates/core/src/boxed.rs).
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
A null table identity on a complete pair rejects the requested interface.
A declared borrow remains with its lender. A declared shared transfer
consumes its credit through the common allocation header.

[`typed_and_factory_transfers_use_the_same_exact_identity_and_original_release`](../../crates/core/src/factory_result.rs).
-/

-- Table 32 is present and readable with a null identity pointer.
example : completeSharedResult identityAt expected .success (⟨11, 32⟩ : PresentPair).toRaw =
    .rejected .missingIdentity (some (.shared ⟨11, 32⟩)) := rfl

example : completeSharedResult identityAt expected .success ⟨some 11, none⟩ =
    .rejected .malformedPair none := rfl

example : completeSharedResult identityAt expected .success ⟨none, some 32⟩ =
    .rejected .malformedPair none := rfl

example : checkRequiredPair identityAt expected (⟨11, 32⟩ : PresentPair).toRaw =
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
### Converting a 1-word raw weak owner

[`testing::try_weak_from_raw`](../../crates/core/src/testing.rs)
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

`adoptBoxedInput` applies required shape and exact identity checks directly
to a moved argument. A rejected complete pair carries cleanup. An incomplete
pair carries no credit. `Boxed.malformed_moved_input_preserves_other_cleanup`
shows that a separate genuine transfer still owes one drop.
[`boxed_inputs_drop_on_early_rejection`](../../tests/com/integration-tests/exclusive_com.rs#L468).
-/

example : adoptBoxedInput tables expected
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
