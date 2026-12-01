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
construction or raw admission. Optional ABI slots use a byte tag and a lazy payload reader. Zero and invalid
tags ignore the payload. A present loan rejects either null word before
exact identity validation. Backing and authority come
from the slot's producer or actual live lender.

On a full pair, the model's optional lookup represents Rust's separate check
for a null identity pointer. Rust reports `NC_E_POINTER` for missing identity.
The model's `.wrongIdentity` groups the distinct IID and signature errors.

`completeResult` models an ordinary borrowed return before the SDK applies a direct
Rust return projection. `safe_wrapper_method_body` in
`crates/idl/src/codegen/interface.rs` checks the native status before reading
the output. The checked constructors on `ComRef` and `ComMut` in
`crates/core/src/arc.rs` inspect method pairs. `completeNativeFactory` models
the status-selected shared factory transfer. Its active arm uses
`adoptSharedInput`, which also models `testing::try_shared_from_raw`. Generated owning methods use
`completeNativeOwner` to check the status and move the owner selected by the declared slot.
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
  | invalidTag
  | missingIdentity
  | wrongIdentity
  | requiredPairAbsent
  | visitorCardinality
  | budgetOutOfRange
  deriving DecidableEq, Repr

/-- The initialized byte of a native optional slot and its conditionally
initialized payload. Only tag 1 makes the reader available. -/
structure Tagged (α : Type) where
  tag : UInt8
  read : Unit → α

/-- Canonical tag for a producer publishing an initialized payload. -/
def Tagged.present (value : α) : Tagged α := ⟨1, fun () => value⟩

/-- Tag 0 and invalid tags leave the payload unread. -/
def Tagged.decode (slot : Tagged α) : Except Error (Option α) :=
  if slot.tag = 0 then .ok none
  else if slot.tag = 1 then .ok (some (slot.read ()))
  else .error .invalidTag

@[simp] theorem Tagged.decode_absent (read : Unit → α) :
    (Tagged.mk 0 read).decode = .ok none := rfl

@[simp] theorem Tagged.decode_present (value : α) :
    (Tagged.present value).decode = .ok (some value) := rfl

theorem Tagged.decode_invalid (slot : Tagged α) (nonzero : slot.tag ≠ 0)
    (notPresent : slot.tag ≠ 1) : slot.decode = .error .invalidTag := by
  simp [Tagged.decode, nonzero, notPresent]

theorem Tagged.decode_absent_iff (slot : Tagged α) :
    slot.decode = .ok none ↔ slot.tag = 0 := by
  by_cases absent : slot.tag = 0 <;> by_cases present : slot.tag = 1 <;>
    simp [Tagged.decode, absent, present]

theorem Tagged.decode_present_iff (slot : Tagged α) :
    slot.decode = .ok (some value) ↔ slot.tag = 1 ∧ slot.read () = value := by
  by_cases absent : slot.tag = 0
  · have notPresent : slot.tag ≠ 1 := by rw [absent]; decide
    simp [Tagged.decode, absent, notPresent]
  · by_cases present : slot.tag = 1 <;> simp [Tagged.decode, absent, present]

/-- A required raw slot accepts a complete pair and rejects the two other shapes. -/
def RawPair.admitRequired (raw : RawPair) : Except Error PresentPair :=
  match raw.shape with
  | .present pair => .ok pair
  | .absent => .error .requiredPairAbsent
  | .malformed => .error .malformedPair

/-- Required raw admission recovers the original present pair. -/
@[simp] theorem required_admission_roundtrip (pair : PresentPair) :
    pair.toRaw.admitRequired = .ok pair := by
  cases pair
  rfl

@[simp] theorem required_admission_absent :
    RawPair.null.admitRequired = .error .requiredPairAbsent := rfl

/-- Required admission preserves the exact supplied object and table words. -/
theorem required_admission_preserves_words {raw : RawPair} {pair : PresentPair} :
    raw.admitRequired = .ok pair ↔ raw = pair.toRaw := by
  rw [← shape_preserves_words]
  cases h : raw.shape <;> simp [RawPair.admitRequired, h]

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

/-- A typed lender arrives as the same direct exact pair. -/
theorem checkRequiredPair_ok_iff (pair : PresentPair) :
    checkRequiredPair identityAt expected pair.toRaw = .ok pair ↔
      identityAt pair.tableWord = some expected := by
  constructor
  · intro checked
    exact (exact_pair_preserves_words_and_identity checked).2
  · intro exactId
    have signed := (checkPresent_ok_iff identityAt expected pair).mpr exactId
    simp [checkRequiredPair, signed, Except.map]

/-- The required and optional native forms of a declared loan. The tag belongs
only to an optional slot. -/
inductive BorrowedSlot where
  | required (raw : RawPair)
  | optional (wire : Tagged RawPair)

/-- Select the raw loan payload before checking its words or reading its
method table. A selected loan follows the same admission in both slots. -/
def BorrowedSlot.select : BorrowedSlot → Except Error (Option RawPair)
  | .required raw => .ok (some raw)
  | .optional wire => wire.decode

/-- An input loan, ordinary borrowed result, or first scoped delivery keeps
the selected pair after checking its shape and exact identity. -/
def checkBorrowedPair (identityAt : Nat → Option Identity) (expected : Identity)
    (slot : BorrowedSlot) : Except Error (Option PresentPair) :=
  match slot.select with
  | .error error => .error error
  | .ok none => .ok none
  | .ok (some raw) => (checkRequiredPair identityAt expected raw).map some

private theorem checked_borrow_absent_iff :
    checkBorrowedPair identityAt expected slot = .ok none ↔ slot.select = .ok none := by
  cases selected : slot.select with
  | error => simp [checkBorrowedPair, selected]
  | ok loan =>
      cases loan with
      | none => simp [checkBorrowedPair, selected]
      | some raw =>
          cases checked : checkRequiredPair identityAt expected raw <;>
            simp [checkBorrowedPair, selected, checked, Except.map]

/-- An optional loan whose tag is zero cannot trigger a payload or identity read. -/
theorem optional_borrow_absent (read : Unit → RawPair) :
    checkBorrowedPair identityAt expected (.optional ⟨0, read⟩) = .ok none := rfl

/-- An invalid optional tag takes precedence over shape or identity validation. -/
theorem optional_borrow_invalid (wire : Tagged RawPair) (nonzero : wire.tag ≠ 0)
    (notPresent : wire.tag ≠ 1) :
    checkBorrowedPair identityAt expected (.optional wire) = .error .invalidTag := by
  simp [checkBorrowedPair, BorrowedSlot.select, wire.decode_invalid nonzero notPresent]

/-- All selected malformed shapes fail before identity lookup. Required
loans enter directly, and tag 1 does not grant a null-pair exception. -/
theorem selected_borrow_bad_shape_ignores_identity {slot : BorrowedSlot}
    (selected : slot.select = .ok (some raw)) (admission : raw.admitRequired = .error error) :
    checkBorrowedPair identityAt expected slot = .error error := by
  simp [checkBorrowedPair, selected, checkRequiredPair, admission, Except.map]

/-- The optional encoder selects an exact pair whenever it emits tag 1.
An absent payload is intentionally abstract. -/
def encodeOptional (inactive : Unit → RawPair) : Option PresentPair → Tagged RawPair
  | none => ⟨0, inactive⟩
  | some pair => .present pair.toRaw

theorem encoder_never_selects_incomplete_pair (inactive : Unit → RawPair)
    (input : Option PresentPair) (selected : (encodeOptional inactive input).decode = .ok (some raw)) :
    ∃ pair : PresentPair, raw = pair.toRaw := by
  cases input with
  | none => simp [encodeOptional] at selected
  | some pair => exact ⟨pair, by simpa [encodeOptional, Eq.comm] using selected⟩

/-- Optional raw admission recovers a lawfully encoded, exact loan. -/
theorem optional_admission_roundtrip (inactive : Unit → RawPair) (input : Option PresentPair)
    (signed : ∀ pair ∈ input, identityAt pair.tableWord = some expected) :
    checkBorrowedPair identityAt expected (.optional (encodeOptional inactive input)) = .ok input := by
  cases input with
  | none => rfl
  | some pair =>
      have checked := (checkRequiredPair_ok_iff pair).mpr (signed pair rfl)
      simp [encodeOptional, checkBorrowedPair, BorrowedSlot.select, checked, Except.map]

/-- A checked ordinary or scoped loan keeps the selected exact pair. The
provider still supplies the actual live lender and the declared access. -/
theorem checked_borrow_preserves_words_and_identity
    (checked : checkBorrowedPair identityAt expected slot = .ok (some pair)) :
    slot.select = .ok (some pair.toRaw) ∧ identityAt pair.tableWord = some expected := by
  cases selected : slot.select with
  | error => simp [checkBorrowedPair, selected] at checked
  | ok loan =>
      cases loan with
      | none => simp [checkBorrowedPair, selected] at checked
      | some raw =>
          cases signed : checkRequiredPair identityAt expected raw with
          | error => simp [checkBorrowedPair, selected, signed, Except.map] at checked
          | ok original =>
              simp [checkBorrowedPair, selected, signed, Except.map] at checked
              subst original
              obtain ⟨words, exactId⟩ := exact_pair_preserves_words_and_identity signed
              exact ⟨by rw [words], exactId⟩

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

/-- Run the result reader and decoder only when native status initializes
the output. A negative status carries no result custody. -/
def readResult (status : NativeStatus) (read : Unit → α)
    (decode : α → ResultCompletion) : ResultCompletion :=
  match status with
  | .failure code => .rejected (.native code) none
  | .success => decode (read ())

/-- Failed dispatch never uses the output reader or its decoder. -/
theorem failed_status_skips_result_reader (code : Nat) (read : Unit → α)
    (decode : α → ResultCompletion) :
    readResult (.failure code) read decode = .rejected (.native code) none := rfl

/-- The ABI result slot is either the typed owner itself or a tagged owner.
The choice is fixed by the declaration. -/
def OwnerSlot.ResultWire : OwnerSlot → Type
  | .shared true => Tagged PresentPair
  | .shared false | .boxed => PresentPair
  | .weakShared => Nat

/-- The declared required slot selects its entire typed owner; the optional
slot selects its existing typed owner only on tag 1. -/
def OwnerSlot.select : (slot : OwnerSlot) → slot.ResultWire → Except Error (Option slot.Payload)
  | .shared true, wire => wire.decode
  | .shared false, owner | .boxed, owner => .ok (some owner)
  | .weakShared, owner => .ok (some owner)

/-- Complete a generated owner after native status, then select the payload
of the declared slot. No raw pair or catalog check follows an admitted owner. -/
def completeNativeOwner (slot : OwnerSlot) (status : Int32)
    (read : Unit → slot.ResultWire) : ResultCompletion :=
  readResult (classifyNativeStatus status) read fun wire =>
    match slot.select wire with
    | .error error => .rejected error none
    | .ok owner => .accepted (owner.map (fun owner => .owned (slot.token owner)))

theorem typed_owner_error_ignores_output (slot : OwnerSlot) (status : Int32)
    (negative : status.toInt = .negSucc code) (read : Unit → slot.ResultWire) :
    completeNativeOwner slot status read = .rejected (.native (code + 1)) none := by
  simp [completeNativeOwner, classifyNativeStatus, negative, readResult]

theorem optional_owner_absence_ignores_payload (status : Int32)
    (success : classifyNativeStatus status = .success) (read : Unit → PresentPair) :
    completeNativeOwner (.shared true) status (fun () => ⟨0, read⟩) = .accepted none := by
  simp [completeNativeOwner, success, readResult, OwnerSlot.select]

theorem optional_owner_absence_iff (status : Int32) (read : Unit → Tagged PresentPair) :
    completeNativeOwner (.shared true) status read = .accepted none ↔
      classifyNativeStatus status = .success ∧ (read ()).tag = 0 := by
  cases signed : classifyNativeStatus status with
  | failure => simp [completeNativeOwner, signed, readResult]
  | success =>
      rw [← (read ()).decode_absent_iff]
      cases decoded : (read ()).decode with
      | error => simp [completeNativeOwner, signed, readResult, OwnerSlot.select, decoded]
      | ok loan => cases loan <;> simp [completeNativeOwner, signed, readResult, OwnerSlot.select, decoded]

theorem optional_owner_invalid_tag (status : Int32)
    (success : classifyNativeStatus status = .success) (wire : Tagged PresentPair)
    (nonzero : wire.tag ≠ 0) (notPresent : wire.tag ≠ 1) :
    completeNativeOwner (.shared true) status (fun () => wire) = .rejected .invalidTag none := by
  simp [completeNativeOwner, success, readResult, OwnerSlot.select, wire.decode_invalid nonzero notPresent]

theorem required_owner_never_absent {slot : OwnerSlot} (required : slot ≠ .shared true)
    (status : Int32) (read : Unit → slot.ResultWire) :
    completeNativeOwner slot status read ≠ .accepted none := by
  cases signed : classifyNativeStatus status <;>
    cases slot with
    | shared optional => cases optional <;> simp_all [completeNativeOwner, readResult, OwnerSlot.select]
    | boxed | weakShared => simp_all [completeNativeOwner, readResult, OwnerSlot.select]

theorem typed_owner_success_preserves_transfer {slot : OwnerSlot} {status : Int32}
    {read : Unit → slot.ResultWire} {owner : slot.Payload}
    (success : classifyNativeStatus status = .success) (selected : slot.select (read ()) = .ok (some owner)) :
    completeNativeOwner slot status read = .accepted (some (.owned (slot.token owner))) := by
  simp [completeNativeOwner, success, readResult, selected]

example (pair : PresentPair) :
    completeNativeOwner (.shared false) 1 (fun () => pair) = .accepted (some (.owned (.shared pair))) := rfl

example (pair : PresentPair) :
    completeNativeOwner (.shared true) 1 (fun () => .present pair) = .accepted (some (.owned (.shared pair))) := rfl

example (read : Unit → PresentPair) :
    completeNativeOwner (.shared true) 1 (fun () => ⟨0, read⟩) = .accepted none := rfl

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

/-- Check an ordinary borrowed result after the native status selects it. -/
def completeResult (tables : TableLookup) (expected : Identity)
    (access : Access) (status : NativeStatus) (read : Unit → BorrowedSlot) :
    ResultCompletion :=
  readResult status read fun slot =>
    match checkBorrowedPair tables.suppliedIdentity expected slot with
    | .error error => .rejected error none
    | .ok admitted => .accepted (admitted.map (Capability.borrowed access))

/-- A failed ordinary result skips reading either an optional or required loan. -/
theorem failed_result_ignores_output (tables : TableLookup) (expected : Identity)
    (access : Access) (code : Nat) (read : Unit → BorrowedSlot) :
    completeResult tables expected access (.failure code) read =
      .rejected (.native code) none := rfl

/-- Successful absence requires the optional slot and an initialized zero
tag. The optional payload need not be initialized. -/
theorem checked_absence_iff_successful_zero_tag (tables : TableLookup)
    (expected : Identity) (access : Access) (status : NativeStatus) (read : Unit → BorrowedSlot) :
    completeResult tables expected access status read = .accepted none ↔
      status = .success ∧ ∃ wire : Tagged RawPair, read () = .optional wire ∧ wire.tag = 0 := by
  cases status with
  | failure => simp [completeResult, readResult]
  | success =>
      have absent : (∃ wire : Tagged RawPair, read () = .optional wire ∧ wire.tag = 0) ↔
          (read ()).select = .ok none := by
        cases slot : read () with
        | required raw => simp [BorrowedSlot.select]
        | optional wire => simp [BorrowedSlot.select, wire.decode_absent_iff]
      rw [absent, ← checked_borrow_absent_iff (identityAt := tables.suppliedIdentity) (expected := expected)]
      cases checked : checkBorrowedPair tables.suppliedIdentity expected (read ()) with
      | error => simp [completeResult, readResult, checked]
      | ok loan => cases loan <;> simp [completeResult, readResult, checked]

/-- An ordinary borrowed result never retains or releases an owner. -/
theorem borrowed_result_has_no_owned_effect (tables : TableLookup)
    (expected : Identity) (access : Access) (status : NativeStatus)
    (read : Unit → BorrowedSlot) :
    match completeResult tables expected access status read with
    | .accepted (some (.owned _)) | .rejected _ (some _) => False
    | _ => True := by
  cases status with
  | failure => simp [completeResult, readResult]
  | success =>
      cases checked : checkBorrowedPair tables.suppliedIdentity expected (read ()) with
      | error => simp [completeResult, readResult, checked]
      | ok loan => cases loan <;> simp [completeResult, readResult, checked]

/-- Successful ordinary result completion exposes the admitted pair unchanged. -/
theorem borrowed_result_preserves_words_and_identity {read : Unit → BorrowedSlot}
    (result : completeResult tables expected access status read =
      .accepted (some (.borrowed access pair))) :
    status = .success ∧ (read ()).select = .ok (some pair.toRaw) ∧
      tables.suppliedIdentity pair.tableWord = some expected := by
  cases status with
  | failure => simp [completeResult, readResult] at result
  | success =>
      cases checked : checkBorrowedPair tables.suppliedIdentity expected (read ()) with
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
    adoptBoxedInput tables expected raw =
      .rejected error (some (.boxed pair)) := by
  simp [adoptBoxedInput, adoptBoxedPair, admitted, rejected]

/-- A complete box with no supplied identity owes the same boxed cleanup. -/
theorem boxed_missing_identity_keeps_cleanup
    (admitted : raw.admitRequired = .ok pair)
    (missing : checkPresent tables.suppliedIdentity expected pair = .error .missingIdentity) :
    adoptBoxedInput tables expected raw =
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
def adoptSharedInput (identityAt : Nat → Option Identity) (expected : Identity)
    (raw : RawPair) : ResultCompletion :=
  match raw.admitRequired with
  | .error error => .rejected error none
  | .ok owner => adoptSharedPair identityAt expected owner

theorem malformed_shared_has_no_custody (malformed : raw.shape = .malformed) :
    adoptSharedInput identityAt expected raw =
      .rejected .malformedPair none := by
  simp [adoptSharedInput, RawPair.admitRequired, malformed]

theorem required_shared_null_has_no_custody (identityAt : Nat → Option Identity)
    (expected : Identity) :
    adoptSharedInput identityAt expected RawPair.null =
      .rejected .requiredPairAbsent none := rfl

/-- A complete active transfer uses its admitted pair directly. -/
theorem adopt_admitted_shared_input (admitted : raw.admitRequired = .ok owner) :
    adoptSharedInput identityAt expected raw =
      adoptSharedPair identityAt expected owner := by
  simp [adoptSharedInput, admitted]

theorem rejected_shared_releases_original (owner : PresentPair)
    (rejected : checkPresent identityAt expected owner = .error error) :
    adoptSharedInput identityAt expected owner.toRaw =
      .rejected error (some (.shared owner)) := by
  rw [adopt_admitted_shared_input (required_admission_roundtrip owner)]
  simp [adoptSharedPair, rejected]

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
  | .ok raw => adoptSharedInput identityAt expected raw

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
      | error => simp [completeFactory, adoptSharedInput, admitted] at accepted
      | ok original =>
          cases sign : checkPresent identityAt expected original with
          | error =>
              simp [completeFactory, adoptSharedInput, admitted, adoptSharedPair, sign] at accepted
          | ok passed =>
              cases passed
              have same : original = owner := by
                simpa [completeFactory, adoptSharedInput, admitted, adoptSharedPair, sign] using accepted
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
    completeResult tables expected access .success (fun () => .required pair.toRaw) =
      .accepted (some (.borrowed access pair)) ∧
    adoptSharedInput tables.suppliedIdentity expected pair.toRaw =
      .accepted (some (.owned (.shared pair))) := by
  refine ⟨?_, ?_⟩
  · simp [completeResult, readResult, checkBorrowedPair, BorrowedSlot.select, checkRequiredPair, Except.map, exactId]
  · rw [adopt_admitted_shared_input (required_admission_roundtrip pair)]
    simp [adoptSharedPair, exactId]

/-- Canonical adoption transfers the existing boxed owner and changes only its
table. The incoming exact identity must be checked first. -/
theorem boxed_adoption_uses_canonical_table
    (admitted : raw.admitRequired = .ok pair)
    (checked : checkPresent tables.suppliedIdentity expected pair = .ok ())
    (canonical : tables.boxedCanonical pair.objectWord expected = .ok table) :
    adoptBoxedInput tables expected raw =
      .accepted (some (.owned (.boxed { pair with tableWord := table }))) := by
  simp [adoptBoxedInput, adoptBoxedPair, admitted, checked, canonical]

/-- Successful canonical selection supplies the exact table on the same object. -/
theorem boxed_adoption_preserves_selected_identity
    (lookupExact : ∀ objectWord table, tables.boxedCanonical objectWord expected = .ok table →
      tables.suppliedIdentity table = some expected)
    (adopted : adoptBoxedInput tables expected raw =
      .accepted (some (.owned token))) :
    ∃ (original selected : PresentPair), raw = original.toRaw ∧ token = .boxed selected ∧
      selected.objectWord = original.objectWord ∧ tables.suppliedIdentity selected.tableWord = some expected := by
  cases admitted : raw.admitRequired with
  | error => simp [adoptBoxedInput, admitted] at adopted
  | ok pair =>
      cases check : checkPresent tables.suppliedIdentity expected pair with
      | error => simp [adoptBoxedInput, adoptBoxedPair, admitted, check] at adopted
      | ok passed =>
          cases passed
          cases canonical : tables.boxedCanonical pair.objectWord expected with
          | error =>
              simp [adoptBoxedInput, adoptBoxedPair, admitted, check, canonical] at adopted
          | ok selected =>
              simp [adoptBoxedInput, adoptBoxedPair, admitted, check, canonical] at adopted
              subst token
              exact ⟨pair, { pair with tableWord := selected }, required_admission_preserves_words.mp admitted,
                rfl, rfl, lookupExact pair.objectWord selected canonical⟩

/-- Failure of canonical lookup releases the original admitted allocation. -/
theorem canonical_rejection_keeps_boxed_cleanup
    (admitted : raw.admitRequired = .ok pair)
    (checked : checkPresent tables.suppliedIdentity expected pair = .ok ())
    (canonical : tables.boxedCanonical pair.objectWord expected = .error error) :
    adoptBoxedInput tables expected raw =
      .rejected error (some (.boxed pair)) := by
  simp [adoptBoxedInput, adoptBoxedPair, admitted, checked, canonical]

/-- Neither half-null box reaches the supplied identity or canonical catalog,
and neither carries a boxed credit. -/
theorem boxed_half_null_ignores_identity_and_catalog (tables : TableLookup) (expected : Identity)
    (word : Nat) :
    adoptBoxedInput tables expected ⟨none, some word⟩ = .rejected .malformedPair none ∧
    adoptBoxedInput tables expected ⟨some word, none⟩ = .rejected .malformedPair none := ⟨rfl, rfl⟩

/-- Import a fixture's proposed one-word weak owner. The check returns its
own error. A present proposal transfers a weak credit even when the exact
lookup rejects it. Generated weak results use `completeNativeOwner`.
See [`testing::try_weak_from_raw`](../../crates/core/src/testing.rs). -/
def adoptWeakInput (checkWeak : Nat → Identity → Except Error Unit) (expected : Identity)
    (control : Option Nat) : ResultCompletion :=
  match control with
  | none => .rejected .requiredPairAbsent none
  | some addr =>
      match checkWeak addr expected with
      | .ok () => .accepted (some (.owned (.weakShared addr)))
      | .error err => .rejected err (some (.weakShared addr))

/-- A null weak control word transfers no weak reference. -/
theorem weak_null_has_no_owner (checkWeak : Nat → Identity → Except Error Unit)
    (expected : Identity) :
    adoptWeakInput checkWeak expected none =
      .rejected .requiredPairAbsent none := rfl

/-- Rejecting a present raw weak token on identity lookup leaves one weak cleanup. -/
theorem weak_identity_rejection_releases_weak {checkWeak : Nat → Identity → Except Error Unit}
    {expected : Identity} {addr : Nat} {err : Error}
    (rejected : checkWeak addr expected = .error err) :
    adoptWeakInput checkWeak expected (some addr) =
      .rejected err (some (.weakShared addr)) := by
  simp [adoptWeakInput, rejected]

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
  | attempt (wire : Tagged RawPair)
  | finish

/-- At first entry Rust marks the attempt before validating immutable metadata.
Validation calls no user code, so entry and validation form one model step.
Any later attempt skips validation. A late return from the first visit leaves
duplicate sticky, regardless of the value Rust stores and later drops. -/
def advanceVisitor (identityAt : Nat → Option Identity) (expected : Identity) :
    VisitorProgress → VisitorEvent → Option VisitorProgress
  | .unvisited, .attempt wire =>
      some (match checkBorrowedPair identityAt expected (.optional wire) with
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

/-- Every attempt after first entry skips its tagged loan. -/
theorem later_delivery_does_not_validate (progress : VisitorProgress)
    (started : progress ≠ .unvisited) :
    advanceVisitor identityAt expected progress (.attempt wire) = some .duplicate := by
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

/-- Successful visitation requires the actual first tag to select an exact pair and
the visitor to return. This claim starts at the initial state, before checking
any pair. The synchronous live-lender and callable-pair premises come from Rust. -/
theorem visitor_success_iff_one_checked_delivery (status : NativeStatus)
    (events : List VisitorEvent) :
    (replayVisitor identityAt expected .unvisited events).map (completeVisitor status) =
        some (.ok .visited) ↔
      status = .success ∧ ∃ wire pair,
        events = [.attempt wire, .finish] ∧ checkBorrowedPair identityAt expected (.optional wire) = .ok (some pair) := by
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
      | attempt wire =>
          cases checked : checkBorrowedPair identityAt expected (.optional wire) with
          | error =>
              simp [replayVisitor, advanceVisitor, checked, replay_finished_visited_iff]
          | ok loan =>
              cases loan with
              | none =>
                  simp [replayVisitor, advanceVisitor, checked, replay_finished_visited_iff]
              | some pair =>
                  simp [replayVisitor, advanceVisitor, checked, replay_visiting_visited_iff]
                  exact ⟨fun done => ⟨wire, ⟨rfl, done⟩, pair, checked⟩,
                    fun ⟨_, ⟨_, done⟩, _, _⟩ => done⟩

/-- Successful visitation ties tag 1 and the selected exact pair to the
callback that ran. The actual lender remains a live premise. -/
theorem visitor_success_preserves_words_and_identity (status : NativeStatus)
    (events : List VisitorEvent)
    (visited : (replayVisitor identityAt expected .unvisited events).map (completeVisitor status) =
      some (.ok .visited)) :
    ∃ (wire : Tagged RawPair) (pair : PresentPair), events = [.attempt wire, .finish] ∧
      wire.tag = 1 ∧ wire.read () = pair.toRaw ∧ identityAt pair.tableWord = some expected := by
  obtain ⟨_, wire, pair, delivery, checked⟩ := (visitor_success_iff_one_checked_delivery status events).mp visited
  obtain ⟨selected, exactId⟩ := checked_borrow_preserves_words_and_identity checked
  obtain ⟨tag, words⟩ := wire.decode_present_iff.mp selected
  exact ⟨wire, pair, delivery, tag, words, exactId⟩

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
## Checking a tagged borrowed result

The generated checked caller tests native status before reading a result.
On successful optional output, tag 0 ignores the payload, tag 1 selects a
loan for shape and exact table checks, and any other tag rejects the output.
Required outputs and present optional payloads reject any null word.

[`ValueOption`](../../crates/core/src/value.rs),
[`ComRef::try_from_optional_raw`](../../crates/core/src/arc.rs),
[`safe_wrapper_method_body`](../../crates/idl/src/codegen/interface.rs).
-/

example (inactive : Unit → RawPair) :
    completeResult tables expected .shared .success (fun () => .optional ⟨0, inactive⟩) = .accepted none := rfl

example (inactive : Unit → RawPair) :
    completeResult tables expected .shared .success (fun () => .optional ⟨2, inactive⟩) =
      .rejected .invalidTag none := rfl

example : completeResult tables expected .shared .success (fun () => .required RawPair.null) =
    .rejected .requiredPairAbsent none := rfl

example : completeResult tables expected .shared .success (fun () => .optional (.present RawPair.null)) =
    .rejected .requiredPairAbsent none := rfl

example : completeResult tables expected .shared .success (fun () => .optional (.present ⟨some 11, none⟩)) =
    .rejected .malformedPair none := rfl

example (read : Unit → BorrowedSlot) : completeResult tables expected .shared (.failure 2) read =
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
example : adoptBoxedInput tables expected firstOwner.toRaw =
    .accepted (some (.owned (.boxed ⟨11, 22⟩))) := rfl

-- The incoming identity alone cannot manufacture a canonical projection.
example : adoptBoxedInput tables expected secondOwner.toRaw =
    .rejected .wrongIdentity (some (.boxed secondOwner)) := rfl

-- Table 30 matches the request, but the canonical revision on 22 does not.
example : adoptBoxedInput tables ⟨7, 20⟩ ⟨some 11, some 30⟩ =
    .rejected .wrongIdentity (some (.boxed ⟨11, 30⟩)) := rfl

/-!
A null table identity on a complete pair rejects the requested interface.
A declared borrow remains with its lender. A declared shared transfer
consumes its credit through the common allocation header.

[`typed_and_factory_transfers_use_the_same_exact_identity_and_original_release`](../../crates/core/src/factory_result.rs).
-/

-- Table 32 is present and readable with a null identity pointer.
example : adoptSharedInput identityAt expected (⟨11, 32⟩ : PresentPair).toRaw =
    .rejected .missingIdentity (some (.shared ⟨11, 32⟩)) := rfl

example : adoptSharedInput identityAt expected ⟨some 11, none⟩ =
    .rejected .malformedPair none := rfl

example : adoptSharedInput identityAt expected ⟨none, some 32⟩ =
    .rejected .malformedPair none := rfl

example : checkRequiredPair identityAt expected (⟨11, 32⟩ : PresentPair).toRaw =
    .error .missingIdentity := rfl

example : adoptBoxedInput tables expected ⟨some 11, some 32⟩ =
    .rejected .missingIdentity (some (.boxed ⟨11, 32⟩)) := rfl

example : completeResult tables expected .shared .success (fun () => .optional (.present ⟨some 11, some 32⟩)) =
    .rejected .missingIdentity none := rfl

example : completeResult tables expected .exclusive .success (fun () => .required firstOwner.toRaw) =
    .accepted (some (.borrowed .exclusive firstOwner)) := rfl

example : completeResult tables expected .shared .success (fun () => .optional (.present ⟨none, some 30⟩)) =
    .rejected .malformedPair none := rfl

example : adoptBoxedInput tables expected
    ⟨some 11, some 30⟩ = .rejected .wrongIdentity (some (.boxed ⟨11, 30⟩)) := rfl

example : completeResult tables expected .shared .success (fun () => .required ⟨some 11, some 31⟩) = .rejected .wrongIdentity none := rfl

/-!
### Converting a 1-word raw weak owner

[`testing::try_weak_from_raw`](../../crates/core/src/testing.rs)
rejects null without releasing and releases a present token once when `try_cast`
rejects its identity, including after expiration
([`shared_identity_rejection_frees_the_final_expired_weak`](../../crates/core/src/lifetime/tests/admission.rs#L93)).
-/

private def checkWeakControl (addr : Nat) (requested : Identity) : Except Error Unit :=
  if addr = 41 ∧ requested = expected then .ok () else .error .wrongIdentity

example : adoptWeakInput checkWeakControl expected (some 41) =
    .accepted (some (.owned (.weakShared 41))) := rfl

example : adoptWeakInput checkWeakControl expected (some 42) =
    .rejected .wrongIdentity (some (.weakShared 42)) := rfl

example : adoptWeakInput checkWeakControl expected none =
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

example : (replay [.attempt ⟨0, fun () => RawPair.null⟩]).map (completeVisitor .success) = some (.ok .absent) := rfl

example : (replay [.attempt (.present firstOwner.toRaw), .finish]).map (completeVisitor .success) =
    some (.ok .visited) := rfl

example : (replay []).map (completeVisitor .success) = some (.error .visitorCardinality) := rfl

example : (replay [.attempt (.present firstOwner.toRaw)]).map (completeVisitor .success) =
    some (.error .visitorCardinality) := rfl

/-!
The absence fixture attempts a second delivery after a zero tag. Its unused
visitor is dropped after native return. The reentry fixture calls the callback
from inside the first visitor and checks that the visitor runs once.

```rust
callback(context, ValueOption::from_option(None));
callback(context, ValueOption::from_option(Some(view(&lender, &SCOPED))));
assert_eq!(drops.get(), 0);
```

[`a_duplicate_after_absence_drops_the_unused_visitor_after_return`](../../crates/core/src/scoped_result/tests.rs#L201),
[`a_reentrant_duplicate_is_terminal_and_drops_the_result_after_return`](../../crates/core/src/scoped_result/tests.rs#L166).
-/

-- An absent first attempt finishes before any visitor can run.
example : replay [.attempt ⟨0, fun () => RawPair.null⟩] = some (.finished (.ok .absent)) ∧
    replay [.attempt ⟨0, fun () => RawPair.null⟩, .attempt (.present firstOwner.toRaw)] = some .duplicate := ⟨rfl, rfl⟩

-- The first exact attempt enters the visitor. Reentry skips its own pair,
-- and the first callback's return leaves the duplicate sticky.
example : replay [.attempt (.present firstOwner.toRaw)] = some .visiting ∧
    replay [.attempt (.present firstOwner.toRaw), .attempt (.present firstOwner.toRaw)] = some .duplicate ∧
    (replay [.attempt (.present firstOwner.toRaw), .attempt (.present firstOwner.toRaw), .finish]).map
      (completeVisitor .success) = some (.error .visitorCardinality) := ⟨rfl, rfl, rfl⟩

example (inactive : Unit → RawPair) :
    (replay [.attempt ⟨9, inactive⟩]).map (completeVisitor .success) = some (.error .invalidTag) := rfl

example : (replay [.attempt (.present RawPair.null)]).map (completeVisitor .success) =
    some (.error .requiredPairAbsent) := rfl

example : (replay [.attempt (.present ⟨some 11, none⟩)]).map (completeVisitor .success) =
    some (.error .malformedPair) := rfl

example : replay [.attempt (.present ⟨some 11, none⟩), .finish] = none := rfl

/-!
The malformed-delivery fixture checks half-null, different IID, different
digest and a null identity pointer against a live lender.

```rust
assert_eq!(deliver(ValueOption::from_option(Some(pair)), NC_OK, &visits), Err(expected));
```

The fixture also checks that none of these pairs enters user code.
[`malformed_deliveries_do_not_invoke_the_visitor`](../../crates/core/src/scoped_result/tests.rs#L64).
-/

example : (replay [.attempt (.present ⟨some 11, some 32⟩)]).map (completeVisitor .success) =
    some (.error .missingIdentity) := rfl

example : (replay [.attempt (.present ⟨some 11, some 30⟩)]).map (completeVisitor .success) =
    some (.error .wrongIdentity) := rfl

/-!
The Lean examples distinguish a native failure before delivery from a
protocol failure after an absent callback. Rust can expose both as
`NC_E_INVALID_ARG`.

```rust
assert_eq!(deliver(ValueOption::from_option(None), NC_E_INVALID_ARG, &visits), Err(NC_E_INVALID_ARG));
assert_eq!(visits.get(), 0);
```

[`status_and_delivery_must_indicate_one_completion`](../../crates/core/src/scoped_result/tests.rs#L99).
-/

example : (replay []).map (completeVisitor (.failure 4)) = some (.error (.native 4)) := rfl

example : (replay [.attempt ⟨0, fun () => RawPair.null⟩]).map (completeVisitor (.failure 4)) =
    some (.error .visitorCardinality) := rfl

end Examples

end ComProof.Wire
