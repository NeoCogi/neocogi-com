import ComProof.Access

/-!
# Completion of COM calls

This model starts with abstract raw words, an abstract lookup of a readable
table's interface identity, and native status. It models which borrow or owner a
slot returns and which transferred owner must be released on failure. Dispatch
borrows, boxed owners, shared owners, and retainable borrow sources all use two words.
The slot declares the backing and whether the pair transfers
ownership or grants a borrow. A matching implementation, lawful borrow source,
readable backing and pinned code are premises. Layout, pointer provenance,
method bodies and actual deallocation are outside the model.

## Rust correspondence

`NonNullComRaw` in `crates/core/src/arc.rs` carries both non-null words after
construction or conversion from a raw pair. A generated borrow already carries the exact
pair of its declared interface. The model represents optional typed pairs by
`Option PresentPair`, the two valid forms of the two-word wire. Null object
selects absence under the premise that the table is null as well. A present
typed pair carries the implementation's exact view and actual borrow source. Checked raw
conversions require both words before checking identity.

On a full pair, the model's optional lookup represents Rust's separate check
for a null identity pointer. Rust reports `NC_E_POINTER` for missing identity.
The model's `.wrongIdentity` groups the distinct IID and signature errors.

`completeResult` models an ordinary borrowed return and its checked status. `safe_wrapper_method_body` in
`crates/idl/src/codegen/interface.rs` checks the native status before reading
the output. The generated caller takes the declared pair directly. `completeNativeFactory` models
an explicit raw factory importer. Its active arm uses
`trySharedFromRaw`, which also models `testing::try_shared_from_raw`. Generated owning methods use
`completeNativeOwner` to check the status and move the owner selected by the declared slot.
`ComBox::try_from_raw`
in `crates/core/src/boxed.rs` selects dispatch through the implementation’s own table when converting a raw boxed input.
An established generated boxed input moves its exact pair directly. A raw
proposal can use `tryBoxFromRaw` before that typed call. The caller reads the declared result after a successful status.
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

/-- Both words are present. The declared slot or a separate identity check establishes the interface. -/
structure PresentPair where
  objectWord : Nat
  tableWord : Nat
  deriving DecidableEq, Repr

def PresentPair.toRaw (pair : PresentPair) : RawPair :=
  ⟨some pair.objectWord, some pair.tableWord⟩

-- A checked raw conversion inspects the two words before reading the table.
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
  /-- Raw tagged error payload, independent of the native status sign. -/
  | application (status : Int32)
  | malformedPair
  | invalidTag
  | missingIdentity
  | wrongIdentity
  | staleDigest
  | requiredPairAbsent
  | retainExhausted
  | budgetOutOfRange
  deriving DecidableEq, Repr

/-- A required raw slot accepts a complete pair and rejects the two other shapes. -/
def RawPair.tryIntoPresent (raw : RawPair) : Except Error PresentPair :=
  match raw.shape with
  | .present pair => .ok pair
  | .absent => .error .requiredPairAbsent
  | .malformed => .error .malformedPair

/-- Converting a present pair to raw and back preserves it. -/
@[simp] theorem try_into_present_roundtrip (pair : PresentPair) :
    pair.toRaw.tryIntoPresent = .ok pair := by
  cases pair
  rfl

@[simp] theorem try_into_present_null :
    RawPair.null.tryIntoPresent = .error .requiredPairAbsent := rfl

/-- Converting a raw pair preserves the supplied object and table words. -/
theorem try_into_present_preserves_words {raw : RawPair} {pair : PresentPair} :
    raw.tryIntoPresent = .ok pair ↔ raw = pair.toRaw := by
  rw [← shape_preserves_words]
  cases h : raw.shape <;> simp [RawPair.tryIntoPresent, h]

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

/-- A checked raw conversion requires both words before reading the table's signed
common prefix. Success returns the original pair. -/
def checkRequiredPair (identityAt : Nat → Option Identity) (expected : Identity)
    (raw : RawPair) : Except Error PresentPair :=
  match raw.tryIntoPresent with
  | .error error => .error error
  | .ok pair => (checkPresent identityAt expected pair).map (fun () => pair)

/-- Raw exact validation preserves both words and proves the supplied identity. -/
theorem exact_pair_preserves_words_and_identity
    (checked : checkRequiredPair identityAt expected raw = .ok pair) :
    raw = pair.toRaw ∧ identityAt pair.tableWord = some expected := by
  cases converted : raw.tryIntoPresent with
  | error => simp [checkRequiredPair, converted] at checked
  | ok original =>
      cases signed : checkPresent identityAt expected original with
      | error => simp [checkRequiredPair, converted, signed, Except.map] at checked
      | ok passed =>
          cases passed
          simp [checkRequiredPair, converted, signed, Except.map] at checked
          subst original
          exact ⟨try_into_present_preserves_words.mp converted, (checkPresent_ok_iff _ _ _).mp signed⟩

/-- A checked raw conversion accepts a present pair exactly when its signed
identity matches the request. -/
theorem checkRequiredPair_ok_iff (pair : PresentPair) :
    checkRequiredPair identityAt expected pair.toRaw = .ok pair ↔
      identityAt pair.tableWord = some expected := by
  constructor
  · intro checked
    exact (exact_pair_preserves_words_and_identity checked).2
  · intro exactId
    have signed := (checkPresent_ok_iff identityAt expected pair).mpr exactId
    simp [checkRequiredPair, signed, Except.map]

/-- A nullable raw helper pair, separate from generated optional borrow slots. -/
def encodeOptional : Option PresentPair → RawPair
  | none => .null
  | some pair => pair.toRaw

/-- Under the typed premise, the object word alone distinguishes absence. -/
theorem optional_absence_iff_null_object (pair : Option PresentPair) :
    (encodeOptional pair).objectWord = none ↔ pair = none := by
  cases pair <;> simp [encodeOptional, RawPair.null, PresentPair.toRaw]

/-- The two lawful encodings preserve both words of a present pair or write
both null words. A half-null pair cannot be published by this encoder. -/
theorem optional_wire_shape (pair : Option PresentPair) :
    (encodeOptional pair).shape = (match pair with
      | none => .absent
      | some present => .present present) := by
  cases pair <;> rfl

/-- The signed case table selects an interface or a case with no borrow.
An invalid tag never reads the payload. A copied case never reads a borrow pair. -/
def checkTaggedBorrowCase (identityAt : Nat → Option Identity)
    (cases : Int → Option (Option Identity)) (tag : Int) (read : Unit → RawPair) :
    Except Error (Option PresentPair) :=
  match cases tag with
  | none => .error .invalidTag
  | some none => .ok none
  | some (some expected) => (checkRequiredPair identityAt expected (read ())).map some

theorem invalid_tagged_borrow_case (identityAt : Nat → Option Identity)
    (cases : Int → Option (Option Identity)) (tag : Int) (invalid : cases tag = none)
    (read : Unit → RawPair) :
    checkTaggedBorrowCase identityAt cases tag read = .error .invalidTag := by
  simp [checkTaggedBorrowCase, invalid]

theorem selected_borrow_case_checks_its_own_identity (identityAt : Nat → Option Identity)
    (cases : Int → Option (Option Identity)) (tag : Int) (expected : Identity)
    (selected : cases tag = some (some expected)) (read : Unit → RawPair) :
    checkTaggedBorrowCase identityAt cases tag read =
      (checkRequiredPair identityAt expected (read ())).map some := by
  simp [checkTaggedBorrowCase, selected]

/-- `Option` is the two-case instance of the same tagged borrow check. -/
def checkTaggedBorrow (identityAt : Nat → Option Identity) (expected : Identity)
    (tag : Int) (read : Unit → RawPair) : Except Error (Option PresentPair) :=
  checkTaggedBorrowCase identityAt
    (fun ordinal => if ordinal = 0 then some none else if ordinal = 1 then some (some expected) else none)
    tag read

theorem absent_tagged_borrow (identityAt : Nat → Option Identity) (expected : Identity)
    (read : Unit → RawPair) :
    checkTaggedBorrow identityAt expected 0 read = .ok none := rfl

theorem invalid_tagged_borrow (identityAt : Nat → Option Identity) (expected : Identity)
    (tag : Int) (invalid : tag ≠ 0 ∧ tag ≠ 1) (read : Unit → RawPair) :
    checkTaggedBorrow identityAt expected tag read = .error .invalidTag := by
  simp [checkTaggedBorrow, checkTaggedBorrowCase, invalid.1, invalid.2]

/-- Typed pairs selected by a required or tagged optional borrow slot. -/
inductive BorrowedSlot where
  | required (pair : PresentPair)
  | optional (pair : Option PresentPair)

def BorrowedSlot.select : BorrowedSlot → Option PresentPair
  | .required pair => some pair
  | .optional pair => pair

/-- Projects the selected view to the nullable raw pair used in word-level
proofs. The tagged native slot carries only the active payload. -/
def BorrowedSlot.toRaw : BorrowedSlot → RawPair
  | .required pair => pair.toRaw
  | .optional pair => encodeOptional pair

theorem BorrowedSlot.selected_preserves_words (slot : BorrowedSlot) :
    slot.toRaw = encodeOptional slot.select := by
  cases slot <;> rfl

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

/-- A successful native call initializes a tagged `ComResult<T, Status>`.
Each reader stands for the use of just its selected arm, including any
ownership transfer or checked decoding of the success payload. -/
def completeMethodResult (status : NativeStatus) (readTag : Unit → Int)
    (readOk : Unit → ResultCompletion) (readErr : Unit → Int32) : ResultCompletion :=
  readResult status readTag fun tag =>
    if tag = 0 then readOk ()
    else if tag = 1 then .rejected (.application (readErr ())) none
    else .rejected .invalidTag none

theorem method_failure_ignores_tag (code : Nat) (readTag : Unit → Int)
    (readOk : Unit → ResultCompletion) (readErr : Unit → Int32) :
    completeMethodResult (.failure code) readTag readOk readErr =
      .rejected (.native code) none := rfl

theorem method_invalid_tag_ignores_payload (tag : Int) (invalid : tag ≠ 0 ∧ tag ≠ 1)
    (readOk : Unit → ResultCompletion) (readErr : Unit → Int32) :
    completeMethodResult .success (fun () => tag) readOk readErr = .rejected .invalidTag none := by
  simp [completeMethodResult, readResult, invalid.1, invalid.2]

theorem method_ok_selects_success (readOk : Unit → ResultCompletion) (readErr : Unit → Int32) :
    completeMethodResult .success (fun () => 0) readOk readErr = readOk () := rfl

/-- A successful optional borrow result validates the tag before reading
the pair. This path grants the chosen view without transferring ownership. -/
def completeTaggedBorrow (identityAt : Nat → Option Identity) (expected : Identity)
    (access : Access) (status : Int32) (readTag : Unit → Int) (readPair : Unit → RawPair) :
    ResultCompletion :=
  readResult (classifyNativeStatus status) readTag fun tag =>
    match checkTaggedBorrow identityAt expected tag readPair with
    | .ok selected => .accepted (selected.map (fun pair => .borrowed access pair))
    | .error error => .rejected error none

theorem invalid_tagged_borrow_result (identityAt : Nat → Option Identity) (expected : Identity)
    (access : Access) (status : Int32) (success : classifyNativeStatus status = .success)
    (tag : Int) (invalid : tag ≠ 0 ∧ tag ≠ 1) (readPair : Unit → RawPair) :
    completeTaggedBorrow identityAt expected access status (fun () => tag) readPair =
      .rejected .invalidTag none := by
  simp [completeTaggedBorrow, success, readResult, invalid_tagged_borrow, invalid]

/-- The result slot carries a typed owner. The optional shared case models
the absence or owner selected by a checked enum tag. -/
def OwnerSlot.ResultWire : OwnerSlot → Type
  | .shared true => Option PresentPair
  | .shared false | .boxed => PresentPair
  | .weakShared => Nat

/-- Select a typed owner's existing credit if the slot supplies one. -/
def OwnerSlot.select : (slot : OwnerSlot) → slot.ResultWire → Option slot.Payload
  | .shared true, owner => owner
  | .shared false, owner | .boxed, owner => some owner
  | .weakShared, owner => some owner

/-- Complete a generated owner after native status. The producer has
already supplied the exact owner of this interface and backing. -/
def completeNativeOwner (slot : OwnerSlot) (status : Int32)
    (read : Unit → slot.ResultWire) : ResultCompletion :=
  readResult (classifyNativeStatus status) read fun wire =>
    .accepted ((slot.select wire).map (fun owner => .owned (slot.token owner)))

theorem typed_owner_error_ignores_output (slot : OwnerSlot) (status : Int32)
    (negative : status.toInt = .negSucc code) (read : Unit → slot.ResultWire) :
    completeNativeOwner slot status read = .rejected (.native (code + 1)) none := by
  simp [completeNativeOwner, classifyNativeStatus, negative, readResult]

theorem optional_owner_absent (status : Int32)
    (success : classifyNativeStatus status = .success) :
    completeNativeOwner (.shared true) status (fun () => none) = .accepted none := by
  simp [completeNativeOwner, success, readResult, OwnerSlot.select]

theorem optional_owner_absence_iff (status : Int32) (read : Unit → Option PresentPair) :
    completeNativeOwner (.shared true) status read = .accepted none ↔
      classifyNativeStatus status = .success ∧ read () = none := by
  cases signed : classifyNativeStatus status <;> cases selected : read () <;>
    simp [completeNativeOwner, signed, readResult, OwnerSlot.select, selected]

/-- The common optional shared result reads the tag after a successful
status, and reads the owner only on tag one. -/
def completeTaggedShared (status : Int32) (tag : Unit → Int) (readOwner : Unit → PresentPair) :
    ResultCompletion :=
  readResult (classifyNativeStatus status) tag fun selected =>
    if selected = 0 then .accepted none
    else if selected = 1 then .accepted (some (.owned (.shared (readOwner ()))))
    else .rejected .invalidTag none

theorem tagged_shared_absent (status : Int32) (success : classifyNativeStatus status = .success)
    (readOwner : Unit → PresentPair) :
    completeTaggedShared status (fun () => 0) readOwner = .accepted none := by
  simp [completeTaggedShared, success, readResult]

theorem tagged_shared_invalid (status : Int32) (success : classifyNativeStatus status = .success)
    (tag : Int) (invalid : tag ≠ 0 ∧ tag ≠ 1) (readOwner : Unit → PresentPair) :
    completeTaggedShared status (fun () => tag) readOwner = .rejected .invalidTag none := by
  simp [completeTaggedShared, success, readResult, invalid.1, invalid.2]

theorem required_owner_never_absent {slot : OwnerSlot} (required : slot ≠ .shared true)
    (status : Int32) (read : Unit → slot.ResultWire) :
    completeNativeOwner slot status read ≠ .accepted none := by
  cases signed : classifyNativeStatus status <;>
    cases slot with
    | shared optional => cases optional <;> simp_all [completeNativeOwner, readResult, OwnerSlot.select]
    | boxed | weakShared => simp_all [completeNativeOwner, readResult, OwnerSlot.select]

theorem typed_owner_success_preserves_transfer {slot : OwnerSlot} {status : Int32}
    {read : Unit → slot.ResultWire} {owner : slot.Payload}
    (success : classifyNativeStatus status = .success) (selected : slot.select (read ()) = some owner) :
    completeNativeOwner slot status read = .accepted (some (.owned (slot.token owner))) := by
  simp [completeNativeOwner, success, readResult, selected]

example (pair : PresentPair) :
    completeNativeOwner (.shared false) 1 (fun () => pair) = .accepted (some (.owned (.shared pair))) := rfl

example (pair : PresentPair) :
    completeNativeOwner (.shared true) 1 (fun () => some pair) = .accepted (some (.owned (.shared pair))) := rfl

example :
    completeNativeOwner (.shared true) 1 (fun () => none) = .accepted none := rfl

example (pair : PresentPair) :
    completeNativeOwner .boxed 1 (fun () => pair) = .accepted (some (.owned (.boxed pair))) := rfl

example (control : Nat) :
    completeNativeOwner .weakShared 1 (fun () => control) = .accepted (some (.owned (.weakShared control))) := rfl

/-- A mandatory typed receiver supplies a present address. Storage recovery
can dynamically refuse access to a busy implementation. -/
def withReceiver (address : Nat) (recover : Nat → Except Error α) : Except Error α := recover address

theorem present_receiver_passes_original_address (address : Nat) (recover : Nat → Except Error α) :
    withReceiver address recover = recover address := rfl

/-- The fixed signed IUnknown contract. The numeric values here are symbolic. -/
def iunknown : Identity := ⟨0, 0⟩

/-- An implementation publishes one signed revision and implementation vtable per nominal IID. -/
structure InterfaceEntry (identityAt : Nat → Option Identity) (iid : Nat) where
  digest : Nat
  table : Nat
  exactTable : identityAt table = some ⟨iid, digest⟩

/-- Each allocation publishes the implementation’s IUnknown vtable at index zero. Allocations
may share interface tables. An incoming callable table can have the exact signed
identity even when the allocation publishes a different vtable for that interface. -/
structure InterfaceTables (identityAt : Nat → Option Identity) where
  iunknownVtable : Nat → Nat
  iunknownIdentity : ∀ object, identityAt (iunknownVtable object) = some iunknown
  facets : Nat → (iid : Nat) → Option (InterfaceEntry identityAt iid)

/-- Looking up any digest for a nominal IID consults the same immutable entry.
The implementation’s IUnknown vtable at index zero needs no search. -/
def InterfaceTables.entry (tables : InterfaceTables identityAt) (object iid : Nat) :
    Option (InterfaceEntry identityAt iid) :=
  if h : iid = iunknown.iid then
    some ⟨iunknown.digest, tables.iunknownVtable object, by rw [h]; exact tables.iunknownIdentity object⟩
  else tables.facets object iid

def InterfaceTables.lookup (tables : InterfaceTables identityAt) (object : Nat) (expected : Identity) :
    Except Error Nat :=
  match tables.entry object expected.iid with
  | none => .error .wrongIdentity
  | some signed => if signed.digest = expected.digest then .ok signed.table else .error .staleDigest

theorem InterfaceTables.exactTable (tables : InterfaceTables identityAt)
    (selected : tables.lookup object expected = .ok table) : identityAt table = some expected := by
  unfold lookup at selected
  split at selected
  · contradiction
  · rename_i signed _
    split at selected
    · obtain rfl := Except.ok.inj selected
      rw [signed.exactTable]
      simp_all
    · contradiction

@[simp] theorem InterfaceTables.lookup_iunknown (tables : InterfaceTables identityAt) (object : Nat) :
    tables.lookup object iunknown = .ok (tables.iunknownVtable object) := by
  simp [lookup, entry]

theorem InterfaceTables.unique_revision (tables : InterfaceTables identityAt)
    (first : tables.lookup object ⟨iid, d⟩ = .ok a)
    (second : tables.lookup object ⟨iid, e⟩ = .ok b) : d = e ∧ a = b := by
  unfold lookup at first second
  cases choice : tables.entry object iid <;> simp [choice] at first second
  split at first <;> split at second <;> simp_all

/-- Erasure consumes its incoming credit and uses the implementation’s IUnknown vtable at index zero. -/
def InterfaceTables.erase (tables : InterfaceTables identityAt) (pair : PresentPair) : PresentPair :=
  { pair with tableWord := tables.iunknownVtable pair.objectWord }

/-- Given a present pair with boxed backing, validate the supplied table
before selecting dispatch through the implementation’s own table. Rejection always owes the original
boxed credit. Lookup may replace the table word while preserving the object. -/
def tryBoxFromPair (tables : InterfaceTables identityAt) (expected : Identity) (pair : PresentPair) :
    ResultCompletion :=
  match checkPresent identityAt expected pair with
  | .error error => .rejected error (some (.boxed pair))
  | .ok () =>
      match tables.lookup pair.objectWord expected with
      | .ok table => .accepted (some (.owned (.boxed { pair with tableWord := table })))
      | .error error => .rejected error (some (.boxed pair))

/-- A raw boxed input carries custody only when both words are present.
This rule is independent of all other argument slots. -/
def tryBoxFromRaw (tables : InterfaceTables identityAt) (expected : Identity) (raw : RawPair) :
    ResultCompletion :=
  match raw.tryIntoPresent with
  | .error error => .rejected error none
  | .ok pair => tryBoxFromPair tables expected pair

/-- Recover the declared typed result after native status initializes the
slot. Its exact interface and borrow source are producer premises. -/
def completeResult (access : Access) (status : NativeStatus) (read : Unit → BorrowedSlot) :
    ResultCompletion :=
  readResult status read fun slot =>
    .accepted (slot.select.map (Capability.borrowed access))

/-- A failed ordinary result skips reading either an optional or required borrow. -/
theorem failed_result_ignores_output (access : Access) (code : Nat) (read : Unit → BorrowedSlot) :
    completeResult access (.failure code) read = .rejected (.native code) none := rfl

/-- After decoding, absence projects to the nullable helper's null pair. -/
theorem borrowed_absence_iff_successful_null_pair
    (access : Access) (status : NativeStatus) (read : Unit → BorrowedSlot) :
    completeResult access status read = .accepted none ↔
      status = .success ∧ (read ()).toRaw = .null := by
  rw [BorrowedSlot.selected_preserves_words]
  cases status <;> cases selected : (read ()).select <;>
    simp [completeResult, readResult, encodeOptional, selected, PresentPair.toRaw, RawPair.null]

/-- An ordinary borrowed result never retains or releases an owner. -/
theorem borrowed_result_has_no_owned_effect (access : Access) (status : NativeStatus)
    (read : Unit → BorrowedSlot) :
    match completeResult access status read with
    | .accepted (some (.owned _)) | .rejected _ (some _) => False
    | _ => True := by
  cases status <;> cases selected : (read ()).select <;> simp [completeResult, readResult, selected]

/-- Successful completion exposes both original words. Exact identity is
provided by the producer's typed-slot premise. -/
theorem borrowed_result_preserves_words_and_identity
    {identityAt : Nat → Option Identity} {read : Unit → BorrowedSlot}
    (exact : ∀ view ∈ (read ()).select, identityAt view.tableWord = some expected)
    (result : completeResult access status read = .accepted (some (.borrowed access pair))) :
    status = .success ∧ (read ()).toRaw = pair.toRaw ∧ identityAt pair.tableWord = some expected := by
  cases status with
  | failure => simp [completeResult, readResult] at result
  | success =>
      cases selected : (read ()).select with
      | none => simp [completeResult, readResult, selected] at result
      | some original =>
          have same : original = pair := by simpa [completeResult, readResult, selected] using result
          subst original
          exact ⟨rfl, by simp [BorrowedSlot.selected_preserves_words, selected, encodeOptional],
            exact pair (by simp [selected])⟩

/-- A complete box rejected by the supplied identity check owes one release
from its original boxed header. -/
theorem boxed_identity_rejection_keeps_cleanup {tables : InterfaceTables identityAt}
    (converted : raw.tryIntoPresent = .ok pair)
    (rejected : checkPresent identityAt expected pair = .error error) :
    tryBoxFromRaw tables expected raw =
      .rejected error (some (.boxed pair)) := by
  simp [tryBoxFromRaw, tryBoxFromPair, converted, rejected]

/-- A complete box with no supplied identity owes the same boxed cleanup. -/
theorem boxed_missing_identity_keeps_cleanup {tables : InterfaceTables identityAt}
    (converted : raw.tryIntoPresent = .ok pair)
    (missing : checkPresent identityAt expected pair = .error .missingIdentity) :
    tryBoxFromRaw tables expected raw =
      .rejected .missingIdentity (some (.boxed pair)) :=
  boxed_identity_rejection_keeps_cleanup converted missing

/-- Check the identity of a present pair carrying a transferred shared credit. The
original pair supplies cleanup on rejection and the callable view on success. -/
def trySharedFromPair (identityAt : Nat → Option Identity) (expected : Identity)
    (owner : PresentPair) : ResultCompletion :=
  match checkPresent identityAt expected owner with
  | .ok () => .accepted (some (.owned (.shared owner)))
  | .error error => .rejected error (some (.shared owner))

/-- A raw shared transfer carries a credit only when both words are present. -/
def trySharedFromRaw (identityAt : Nat → Option Identity) (expected : Identity)
    (raw : RawPair) : ResultCompletion :=
  match raw.tryIntoPresent with
  | .error error => .rejected error none
  | .ok owner => trySharedFromPair identityAt expected owner

theorem malformed_shared_has_no_custody (malformed : raw.shape = .malformed) :
    trySharedFromRaw identityAt expected raw =
      .rejected .malformedPair none := by
  simp [trySharedFromRaw, RawPair.tryIntoPresent, malformed]

theorem required_shared_null_has_no_custody (identityAt : Nat → Option Identity)
    (expected : Identity) :
    trySharedFromRaw identityAt expected RawPair.null =
      .rejected .requiredPairAbsent none := rfl

/-- A complete active transfer uses its present pair directly. -/
theorem shared_from_raw_of_present_pair (converted : raw.tryIntoPresent = .ok owner) :
    trySharedFromRaw identityAt expected raw =
      trySharedFromPair identityAt expected owner := by
  simp [trySharedFromRaw, converted]

theorem rejected_shared_releases_original (owner : PresentPair)
    (rejected : checkPresent identityAt expected owner = .error error) :
    trySharedFromRaw identityAt expected owner.toRaw =
      .rejected error (some (.shared owner)) := by
  rw [shared_from_raw_of_present_pair (try_into_present_roundtrip owner)]
  simp [trySharedFromPair, rejected]

/-- Internal shared selection starts with the present pair of a live owner
or borrow source and substitutes only the vtable selected from that allocation’s interface tables. -/
def selectSharedView (identityAt : Nat → Option Identity) (tables : InterfaceTables identityAt)
    (expected : Identity) (source : PresentPair) : Except Error PresentPair :=
  (tables.lookup source.objectWord expected).map fun tableWord => { source with tableWord }

/-- Raw selection requires both borrow source words before consulting the interface tables. -/
def selectRawSharedView (identityAt : Nat → Option Identity) (tables : InterfaceTables identityAt)
    (expected : Identity) (raw : RawPair) : Except Error PresentPair :=
  raw.tryIntoPresent.bind (selectSharedView identityAt tables expected)

theorem raw_selection_half_null_skips_table_lookup (identityAt : Nat → Option Identity)
    (tables : InterfaceTables identityAt) (expected : Identity) (word : Nat) :
    selectRawSharedView identityAt tables expected ⟨none, some word⟩ = .error .malformedPair ∧
    selectRawSharedView identityAt tables expected ⟨some word, none⟩ = .error .malformedPair :=
  ⟨rfl, rfl⟩

theorem selected_view_keeps_origin (source : PresentPair)
    (checked : selectSharedView identityAt tables expected source = .ok selected) :
    selected.objectWord = source.objectWord ∧ identityAt selected.tableWord = some expected := by
  cases choice : tables.lookup source.objectWord expected with
  | error => simp [selectSharedView, choice, Except.map] at checked
  | ok table =>
      simp [selectSharedView, choice, Except.map] at checked
      subst selected
      exact ⟨rfl, tables.exactTable choice⟩

/-- The selected success arm transfers one shared pair. The failure arm
carries the native error without exposing the inactive payload. -/
abbrev FactoryWire := Except Nat RawPair

/-- A handwritten producer can check a raw proposal before publishing a signed success. -/
def completeFactory (identityAt : Nat → Option Identity) (expected : Identity) :
    FactoryWire → ResultCompletion
  | .error code => .rejected (.native code) none
  | .ok raw => trySharedFromRaw identityAt expected raw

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

/-- A successful checked raw factory import preserves both words and proves
the exact signed identity. Checking the same modeled record again gives the
same result. `SharedCustody.BoundRoot.acquire` models typed host forwarding. -/
theorem accepted_raw_factory_record_rechecks
    (accepted : completeFactory identityAt expected wire = .accepted (some (.owned (.shared owner)))) :
    wire = .ok owner.toRaw ∧ identityAt owner.tableWord = some expected ∧
      completeFactory identityAt expected (.ok owner.toRaw) = .accepted (some (.owned (.shared owner))) := by
  cases wire with
  | error => simp [completeFactory] at accepted
  | ok raw =>
      cases converted : raw.tryIntoPresent with
      | error => simp [completeFactory, trySharedFromRaw, converted] at accepted
      | ok original =>
          cases sign : checkPresent identityAt expected original with
          | error =>
              simp [completeFactory, trySharedFromRaw, converted, trySharedFromPair, sign] at accepted
          | ok passed =>
              cases passed
              have same : original = owner := by
                simpa [completeFactory, trySharedFromRaw, converted, trySharedFromPair, sign] using accepted
              subst original
              have words := try_into_present_preserves_words.mp converted
              exact ⟨congrArg Except.ok words, (checkPresent_ok_iff _ _ _).mp sign, words ▸ accepted⟩

/-- The declaration determines whether the exact pair supplies only a borrow
or a transferred owner token. -/
theorem same_pair_respects_declared_custody (identityAt : Nat → Option Identity) (pair : PresentPair)
    (exactId : checkPresent identityAt expected pair = .ok ()) :
    completeResult access .success (fun () => .required pair) =
      .accepted (some (.borrowed access pair)) ∧
    trySharedFromRaw identityAt expected pair.toRaw =
      .accepted (some (.owned (.shared pair))) := by
  refine ⟨?_, ?_⟩
  · rfl
  · rw [shared_from_raw_of_present_pair (try_into_present_roundtrip pair)]
    simp [trySharedFromPair, exactId]

/-- Checked conversion transfers the existing boxed owner and changes only its
table. The incoming exact identity must be checked first. -/
theorem try_box_from_raw_uses_implementation_table {tables : InterfaceTables identityAt}
    (converted : raw.tryIntoPresent = .ok pair)
    (checked : checkPresent identityAt expected pair = .ok ())
    (implementationTable : tables.lookup pair.objectWord expected = .ok table) :
    tryBoxFromRaw tables expected raw =
      .accepted (some (.owned (.boxed { pair with tableWord := table }))) := by
  simp [tryBoxFromRaw, tryBoxFromPair, converted, checked, implementationTable]

/-- Successful selection of the implementation’s table supplies the exact table on the same object. -/
theorem try_box_from_raw_preserves_selected_identity {tables : InterfaceTables identityAt}
    (boxed : tryBoxFromRaw tables expected raw =
      .accepted (some (.owned token))) :
    ∃ (original selected : PresentPair), raw = original.toRaw ∧ token = .boxed selected ∧
      selected.objectWord = original.objectWord ∧ identityAt selected.tableWord = some expected := by
  cases converted : raw.tryIntoPresent with
  | error => simp [tryBoxFromRaw, converted] at boxed
  | ok pair =>
      cases check : checkPresent identityAt expected pair with
      | error => simp [tryBoxFromRaw, tryBoxFromPair, converted, check] at boxed
      | ok passed =>
          cases passed
          cases implementationTable : tables.lookup pair.objectWord expected with
          | error =>
              simp [tryBoxFromRaw, tryBoxFromPair, converted, check, implementationTable] at boxed
          | ok selected =>
              simp [tryBoxFromRaw, tryBoxFromPair, converted, check, implementationTable] at boxed
              subst token
              exact ⟨pair, { pair with tableWord := selected }, try_into_present_preserves_words.mp converted,
                rfl, rfl, tables.exactTable implementationTable⟩

/-- Failure of lookup of the implementation’s table releases the original boxed allocation. -/
theorem implementation_table_rejection_keeps_boxed_cleanup {tables : InterfaceTables identityAt}
    (converted : raw.tryIntoPresent = .ok pair)
    (checked : checkPresent identityAt expected pair = .ok ())
    (implementationTable : tables.lookup pair.objectWord expected = .error error) :
    tryBoxFromRaw tables expected raw =
      .rejected error (some (.boxed pair)) := by
  simp [tryBoxFromRaw, tryBoxFromPair, converted, checked, implementationTable]

/-- Neither half-null box reaches the supplied identity or implementation’s interface tables,
and neither carries a boxed credit. -/
theorem boxed_half_null_skips_identity_and_table_lookup (tables : InterfaceTables identityAt) (expected : Identity)
    (word : Nat) :
    tryBoxFromRaw tables expected ⟨none, some word⟩ = .rejected .malformedPair none ∧
    tryBoxFromRaw tables expected ⟨some word, none⟩ = .rejected .malformedPair none := ⟨rfl, rfl⟩

/-- Convert a fixture's raw control word to a weak owner. The check returns its
own error. A present proposal transfers a weak credit even when the exact
lookup rejects it. Generated weak results use `completeNativeOwner`.
See [`testing::try_weak_from_raw`](../../crates/core/src/testing.rs). -/
def tryWeakFromRaw (checkWeak : Nat → Identity → Except Error Unit) (expected : Identity)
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
    tryWeakFromRaw checkWeak expected none =
      .rejected .requiredPairAbsent none := rfl

/-- Rejecting a present raw weak token on identity lookup leaves one weak cleanup. -/
theorem weak_identity_rejection_releases_weak {checkWeak : Nat → Identity → Except Error Unit}
    {expected : Identity} {addr : Nat} {err : Error}
    (rejected : checkWeak addr expected = .error err) :
    tryWeakFromRaw checkWeak expected (some addr) =
      .rejected err (some (.weakShared addr)) := by
  simp [tryWeakFromRaw, rejected]

/-- A generated input slot borrows its declared owner. The producer keeps
genuine backing and its existing credit live throughout the call. -/
inductive OwnerBorrowInput where
  | arc (pair : RawPair)
  | box (pair : RawPair)
  | weak (control : Option Nat)

/-- Admission preserves the callable pair or original weak control.
These views carry no transfer or count effect. -/
inductive OwnerBorrowView where
  | arc (pair : PresentPair)
  | box (pair : PresentPair)
  | weak (control : Nat)

/-- The pair imports check the supplied signed view. A present genuine
IUnknown weak control has the slot-zero guarantee even after value expiry. -/
def checkOwnerBorrow (tables : InterfaceTables identityAt) (expected : Identity) :
    OwnerBorrowInput → Except Error OwnerBorrowView
  | .arc pair => (checkRequiredPair identityAt expected pair).map .arc
  | .box pair => (checkRequiredPair identityAt expected pair).map .box
  | .weak none => .error .requiredPairAbsent
  | .weak (some control) =>
    if expected = iunknown then .ok (.weak control)
    else (tables.lookup control expected).map fun _ => .weak control

@[simp] theorem root_weak_owner_borrow (tables : InterfaceTables identityAt) (control : Nat) :
    checkOwnerBorrow tables iunknown (.weak (some control)) = .ok (.weak control) := by
  simp [checkOwnerBorrow]

section Examples

private def expected : Identity := ⟨7, 19⟩

private def identityAt : Nat → Option Identity
  | 1 => some iunknown
  | 20 | 21 | 22 => some expected
  | 30 => some ⟨7, 20⟩
  | 31 => some ⟨8, 19⟩
  | _ => none

-- Object 11 lists IUnknown at index zero and the (7, 19) interface at table 22.
-- The incoming callable table can be a distinct address with the same revision.
private def tables : InterfaceTables identityAt where
  iunknownVtable := fun _ => 1
  iunknownIdentity := fun _ => rfl
  facets := fun object iid =>
    if h : object = 11 ∧ iid = expected.iid then
      some ⟨expected.digest, 22, by rw [h.2]; rfl⟩
    else none

private def firstOwner : PresentPair := ⟨11, 20⟩
private def secondOwner : PresentPair := ⟨12, 21⟩

example : checkOwnerBorrow tables expected (.arc firstOwner.toRaw) = .ok (.arc firstOwner) ∧
    checkOwnerBorrow tables expected (.box firstOwner.toRaw) = .ok (.box firstOwner) ∧
    checkOwnerBorrow tables expected (.arc ⟨some 11, none⟩) = .error .malformedPair ∧
    checkOwnerBorrow tables expected (.weak none) = .error .requiredPairAbsent ∧
    checkOwnerBorrow tables expected (.weak (some 11)) = .ok (.weak 11) ∧
    checkOwnerBorrow tables ⟨7, 20⟩ (.weak (some 11)) = .error .staleDigest :=
  ⟨rfl, rfl, rfl, rfl, rfl, rfl⟩

/-!
## Completing a declared borrowed result

The caller checks native status before reading the initialized pair. A typed
optional output uses tag zero for absence. A present result carries
the implementation's exact view and borrows the actual borrow source.

[`safe_wrapper_method_body`](../../crates/idl/src/codegen/interface.rs).
-/

example : completeResult .shared .success (fun () => .optional none) = .accepted none := rfl

example : completeResult .exclusive .success (fun () => .required firstOwner) =
    .accepted (some (.borrowed .exclusive firstOwner)) := rfl

example : completeResult .shared .success (fun () => .optional (some firstOwner)) =
    .accepted (some (.borrowed .shared firstOwner)) := rfl

example (read : Unit → BorrowedSlot) : completeResult .shared (.failure 2) read =
    .rejected (.native 2) none := rfl

/-! The next examples use symbolic pairs to exercise exact identity,
declared ownership, and dispatch through the boxed allocation’s own table. -/

/-!
### Converting a raw owner

Shared rejection releases through the original common header. Checked boxed conversion
checks the supplied identity before asking for the implementation’s own table. Success
keeps the same allocation and moves its owner to the selected table. The
boxed error branch releases the transferred boxed owner.

[`testing::try_shared_from_raw`](../../crates/core/src/testing.rs),
[`ComBox::try_from_raw`](../../crates/core/src/boxed.rs).
-/

-- The same two words give different capabilities under different declarations.
example : tryBoxFromRaw tables expected firstOwner.toRaw =
    .accepted (some (.owned (.boxed ⟨11, 22⟩))) := rfl

-- The incoming identity alone cannot manufacture an implementation table.
example : tryBoxFromRaw tables expected secondOwner.toRaw =
    .rejected .wrongIdentity (some (.boxed secondOwner)) := rfl

-- Table 30 matches the request, but the implementation publishes a different revision in table 22.
example : tryBoxFromRaw tables ⟨7, 20⟩ ⟨some 11, some 30⟩ =
    .rejected .staleDigest (some (.boxed ⟨11, 30⟩)) := rfl

/-!
A null table identity on a complete pair rejects the requested interface.
A declared borrow remains with its borrow source. A declared shared transfer
consumes its credit through the common allocation header.

[`typed_and_factory_transfers_use_the_same_exact_identity_and_original_release`](../../crates/core/src/factory_result.rs).
-/

-- Table 32 is present and readable with a null identity pointer.
example : trySharedFromRaw identityAt expected (⟨11, 32⟩ : PresentPair).toRaw =
    .rejected .missingIdentity (some (.shared ⟨11, 32⟩)) := rfl

example : trySharedFromRaw identityAt expected ⟨some 11, none⟩ =
    .rejected .malformedPair none := rfl

example : trySharedFromRaw identityAt expected ⟨none, some 32⟩ =
    .rejected .malformedPair none := rfl

example : checkRequiredPair identityAt expected (⟨11, 32⟩ : PresentPair).toRaw =
    .error .missingIdentity := rfl

example : tryBoxFromRaw tables expected ⟨some 11, some 32⟩ =
    .rejected .missingIdentity (some (.boxed ⟨11, 32⟩)) := rfl

example : checkRequiredPair identityAt expected ⟨none, some 30⟩ =
    .error .malformedPair := rfl

example : tryBoxFromRaw tables expected
    ⟨some 11, some 30⟩ = .rejected .wrongIdentity (some (.boxed ⟨11, 30⟩)) := rfl

example : checkRequiredPair identityAt expected ⟨some 11, some 31⟩ =
    .error .wrongIdentity := rfl

/-!
### Converting a 1-word raw weak owner

[`testing::try_weak_from_raw`](../../crates/core/src/testing.rs)
rejects null without releasing and releases a present token once when `try_cast`
rejects its identity, including after expiration
([`shared_identity_rejection_frees_the_final_expired_weak`](../../crates/core/src/lifetime/tests/from_raw.rs#L83)).
-/

private def checkWeakControl (addr : Nat) (requested : Identity) : Except Error Unit :=
  if addr = 41 ∧ requested = expected then .ok () else .error .wrongIdentity

example : tryWeakFromRaw checkWeakControl expected (some 41) =
    .accepted (some (.owned (.weakShared 41))) := rfl

example : tryWeakFromRaw checkWeakControl expected (some 42) =
    .rejected .wrongIdentity (some (.weakShared 42)) := rfl

example : tryWeakFromRaw checkWeakControl expected none =
    .rejected .requiredPairAbsent none := rfl

/-!
## Explicit checked raw boxed conversion

A raw importer checks presence and exact identity, selects its implementation’s own
table, and cleans up a rejected complete transfer. The generated by-value
slot receives the established boxed owner directly. `Boxed.moved_pairs_settle_once`
tracks both input owners through a subsequent implementation error.
-/

example : tryBoxFromRaw tables expected
    ⟨some 11, none⟩ = .rejected .malformedPair none := rfl

end Examples

end ComProof.Wire
