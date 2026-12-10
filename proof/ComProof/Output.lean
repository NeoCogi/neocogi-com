import ComProof.Wire

/-!
# Grouped output completion

This model starts after output preparation. The caller has fresh, exclusively
borrowed destinations. On native success with a count that fits, the reported
active prefix is initialized. For a converted buffer, the codec supplies a
checked outcome for each index in that prefix. Identity-wire checks succeed.

The model uses [Wire](Wire.lean) for typed boxed, strong shared, and weak shared
result transfers. Successful status-only and decoded copied results supply
`.accepted none` and no cleanup obligation. Copied-result decoding happens
before this group model. NCIDL requires a checked `Result` for writable buffers
and excludes borrowed and scoped returns with buffers. The implementation contract
initializes the exact required or present owner on success, and both null words
for absent shared success. A negative status leaves the output unread. The model proves when the caller reads and settles that
owner. Rust and C tests check the actual storage and owner destruction.

## Rust correspondence

[`PreparedOutput::convert_output`](../../crates/core/src/output.rs)
checks the reported count against capacity before decoding. The proofs
`acquirePrefix_ok_iff` and `acquirePrefix_agree` describe the validated prefix.
[`safe_wrapper_method_body`](../../crates/idl/src/codegen/interface.rs)
generates the following order for the two-output boxed return. `owned_return`
is a `MaybeUninit<ComBox<IItemAbi>>`. `words` and `flags` are the exclusive
prepared output guards.

```rust,ignore
if status.is_err() {
    return Err(status);
}
let returned = unsafe { owned_return.assume_init() };
let words = unsafe { words.convert_output()? };
let flags = unsafe { flags.convert_output()? };
words.publish();
flags.publish();
Ok(returned)
```

`complete_success_iff` and `complete_first_buffer_error` describe what this
sequence exposes. On a late error the public output lengths remain zero and Rust drops `returned`. The earlier move into the implementation is
outside the completion rule.
-/

namespace ComProof.Output

/-- A capacity accepted during preparation, an implementation-reported count, and symbolic codec outcomes. -/
structure Prefix where
  capacity : Nat
  written : Nat
  check : Nat → Except Nat Unit

/-- Validity stated over the original count and element outcomes. -/
def Prefix.Valid (buffer : Prefix) : Prop :=
  buffer.written ≤ buffer.capacity ∧ ∀ i, i < buffer.written → buffer.check i = .ok ()

/-- Result validation precedes count and restricted-element checks. -/
inductive Error where
  | result (cause : Wire.Error)
  | countOutOfRange
  | element (code : Nat)
  deriving DecidableEq, Repr

/-- The checked caller returns all counts, or an error with any local cleanup. -/
inductive Completion where
  | success (result : Option Wire.Capability) (published : List Nat)
  | failure (error : Error) (release : Option Wire.OwnerToken)
  deriving DecidableEq, Repr

private def errorCode : Except ε α → Option ε
  | .ok _ => none
  | .error code => some code

private theorem errorCode_none_iff {answer : Except ε α} :
    errorCode answer = none ↔ ∃ value, answer = .ok value := by
  cases answer <;> simp [errorCode]

/-- Check capacity before validating the reported prefix. Stop on its first error. -/
def acquirePrefix (buffer : Prefix) : Except Error Nat :=
  if buffer.written ≤ buffer.capacity then
    match (List.range buffer.written).findSome? (errorCode ∘ buffer.check) with
    | none => .ok buffer.written
    | some code => .error (.element code)
  else .error .countOutOfRange

/-- Successful acquisition checks the entire reported prefix and keeps its count. -/
theorem acquirePrefix_ok_iff {buffer : Prefix} {count : Nat} :
    acquirePrefix buffer = .ok count ↔ buffer.Valid ∧ count = buffer.written := by
  have noError : (List.range buffer.written).findSome? (errorCode ∘ buffer.check) = none ↔
      ∀ i, i < buffer.written → buffer.check i = .ok () := by
    simp only [List.findSome?_eq_none_iff, List.mem_range, Function.comp_apply]
    apply forall_congr'
    intro i
    cases buffer.check i <;> simp [errorCode]
  by_cases fit : buffer.written ≤ buffer.capacity
  · simp only [acquirePrefix, if_pos fit, Prefix.Valid, fit, true_and, ← noError]
    cases (List.range buffer.written).findSome? (errorCode ∘ buffer.check) <;> simp [eq_comm]
  · simp [acquirePrefix, Prefix.Valid, fit]

/-- Bounds are checked before any element can affect the result. -/
theorem acquirePrefix_over_capacity {buffer : Prefix} (over : buffer.capacity < buffer.written) :
    acquirePrefix buffer = .error .countOutOfRange := by
  simp [acquirePrefix, Nat.not_le.mpr over]

/-- In a fitting prefix the earliest invalid index determines the error. -/
theorem acquirePrefix_first_element_error {buffer : Prefix} {index code : Nat}
    (fit : buffer.written ≤ buffer.capacity) (within : index < buffer.written)
    (earlier : ∀ i, i < index → buffer.check i = .ok ())
    (failed : buffer.check index = .error code) :
    acquirePrefix buffer = .error (.element code) := by
  obtain ⟨rest, size⟩ := Nat.exists_eq_add_of_le (Nat.succ_le_of_lt within)
  have split : List.range buffer.written =
      List.range index ++ index :: (List.range rest).map (Nat.succ index + ·) := by
    rw [size, List.range_add, List.range_succ, List.append_assoc]
    rfl
  have first : (List.range buffer.written).findSome? (errorCode ∘ buffer.check) = some code :=
    List.findSome?_eq_some_iff.mpr ⟨_, _, _, split,
      by simp [Function.comp_apply, failed, errorCode],
      fun i hi => by simp [Function.comp_apply, earlier i (List.mem_range.mp hi), errorCode]⟩
  simp [acquirePrefix, fit, first]

/-- With the same bounds, only checks at indices within the reported prefix matter.
This includes empty prefixes, for which agreement is vacuous. -/
theorem acquirePrefix_agree {buffer other : Prefix}
    (capacity : buffer.capacity = other.capacity) (written : buffer.written = other.written)
    (agree : ∀ i, i < buffer.written → buffer.check i = other.check i) :
    acquirePrefix buffer = acquirePrefix other := by
  have mapped : (List.range buffer.written).map buffer.check = (List.range buffer.written).map other.check :=
    List.map_congr_left (fun i hi => agree i (List.mem_range.mp hi))
  simp only [acquirePrefix, ← capacity, ← written, ← List.findSome?_map, mapped]

private def ownerOf : Option Wire.Capability → Option Wire.OwnerToken
  | some (.owned token) => some token
  | _ => none

private def firstBufferError (prefixes : List Prefix) : Option Error :=
  prefixes.findSome? (errorCode ∘ acquirePrefix)

private theorem firstBufferError_none_iff {prefixes : List Prefix} :
    firstBufferError prefixes = none ↔ ∀ buffer ∈ prefixes, buffer.Valid := by
  simp [firstBufferError, errorCode_none_iff, acquirePrefix_ok_iff, Function.comp_apply]

/-- Successful local conversion creates the acquired output stage. A prepared
prefix supplies storage. Only an acquired guard supplies a published count. -/
structure AcquiredOutput (buffer : Prefix) where
  count : Nat
  checked : acquirePrefix buffer = .ok count

def convertOutput (buffer : Prefix) : Except Error (AcquiredOutput buffer) :=
  match checked : acquirePrefix buffer with
  | .error e => .error e
  | .ok count => .ok ⟨count, checked⟩

def AcquiredOutput.publish (guard : AcquiredOutput buffer) := guard.count

theorem AcquiredOutput.publish_checked (guard : AcquiredOutput buffer) :
    guard.publish = buffer.written ∧ buffer.Valid :=
  ⟨(acquirePrefix_ok_iff.mp guard.checked).2, (acquirePrefix_ok_iff.mp guard.checked).1⟩

/-- Grouped evidence acquired before the generator can publish any member.
Individual prepared and acquired guards are consuming Rust types. Lean's
ordinary values are reusable; this type states exactly what publication needs. -/
structure Acquired (buffers : List Prefix) : Prop where
  ready : ∀ buffer ∈ buffers, Nonempty (AcquiredOutput buffer)

def publish (buffers : List Prefix) (_ : Acquired buffers) : List Nat := buffers.map Prefix.written

/-- Keep acquired results local until every destination passes its check. -/
def complete (checked : Wire.ResultCompletion) (prefixes : List Prefix) : Completion :=
  match checked with
  | .rejected error owner => .failure (.result error) owner
  | .accepted result =>
      match h : firstBufferError prefixes with
      | some error => .failure error (ownerOf result)
      | none => .success result (publish prefixes ⟨fun buffer m => ⟨⟨_, acquirePrefix_ok_iff.mpr ⟨firstBufferError_none_iff.mp h buffer m, rfl⟩⟩⟩⟩)

private theorem complete_accepted (result : Option Wire.Capability) (buffers : List Prefix) :
    complete (.accepted result) buffers = match firstBufferError buffers with
      | some e => .failure e (ownerOf result)
      | none => .success result (buffers.map Prefix.written) := by
  simp only [complete]
  split <;> simp_all [publish]

/-- Publication requires a successful result and a valid prefix for every output buffer.
The published counts follow the vtable parameter order. -/
theorem complete_success_iff {checked : Wire.ResultCompletion} {prefixes : List Prefix}
    {result : Option Wire.Capability} {counts : List Nat} :
    complete checked prefixes = .success result counts ↔
      checked = .accepted result ∧ (∀ buffer ∈ prefixes, buffer.Valid) ∧
      counts = prefixes.map Prefix.written := by
  rw [← firstBufferError_none_iff]
  cases checked with
  | rejected => simp [complete]
  | accepted => rw [complete_accepted]; cases hs : firstBufferError prefixes <;> simp [eq_comm]

/-- A rejected declared result preserves its error and cleanup without using any buffer. -/
theorem complete_rejected_result (error : Wire.Error) (owner : Option Wire.OwnerToken)
    (prefixes : List Prefix) :
    complete (.rejected error owner) prefixes = .failure (.result error) owner := rfl

private theorem firstBufferError_append {earlier : List Prefix} {bad : Prefix} {error : Error}
    (validEarlier : ∀ buffer ∈ earlier, buffer.Valid) (badCheck : acquirePrefix bad = .error error)
    (later : List Prefix) :
    firstBufferError (earlier ++ bad :: later) = some error := by
  have early := firstBufferError_none_iff.mpr validEarlier
  unfold firstBufferError at early ⊢
  simp [List.findSome?_append, early, badCheck, Function.comp_apply, errorCode]

/-- A bad buffer keeps the first error and discards every new prefix regardless
of later buffers. The only local cleanup is the returned result, if owned. -/
theorem complete_first_buffer_error {result : Option Wire.Capability}
    {earlier : List Prefix} {bad : Prefix} {error : Error}
    (validEarlier : ∀ buffer ∈ earlier, buffer.Valid)
    (badCheck : acquirePrefix bad = .error error) (later : List Prefix) :
    complete (.accepted result) (earlier ++ bad :: later) = .failure error (ownerOf result) := by
  simp [complete_accepted, firstBufferError_append validEarlier badCheck later]

/-- A negative native status skips the typed owner slot and every buffer. -/
theorem complete_native_owner_error (slot : Wire.OwnerSlot) (status : Int32)
    (negative : status.toInt = .negSucc code) (read : Unit → slot.ResultWire) (prefixes : List Prefix) :
    complete (Wire.completeNativeOwner slot status read) prefixes =
      .failure (.result (.native (code + 1))) none := by
  rw [Wire.typed_owner_error_ignores_output slot status negative]
  rfl

/-- Two null words select shared-owner absence and still complete buffers. -/
theorem complete_native_owner_absent (status : Int32)
    (success : Wire.classifyNativeStatus status = .success) (prefixes : List Prefix) :
    complete (Wire.completeNativeOwner (.shared true) status (fun () => none)) prefixes =
      complete (.accepted none) prefixes := by
  rw [Wire.optional_owner_absent status success]

/-- The first failing buffer leaves the original typed owner as the exact
cleanup obligation, for any declared owning slot. -/
theorem complete_native_owner_first_error {slot : Wire.OwnerSlot} {status : Int32}
    {read : Unit → slot.ResultWire} {owner : slot.Payload}
    (success : Wire.classifyNativeStatus status = .success)
    (selected : slot.select (read ()) = some owner)
    {earlier : List Prefix} {bad : Prefix} {error : Error}
    (validEarlier : ∀ buffer ∈ earlier, buffer.Valid)
    (badCheck : acquirePrefix bad = .error error) (later : List Prefix) :
    complete (Wire.completeNativeOwner slot status read) (earlier ++ bad :: later) =
      .failure error (some (slot.token owner)) := by
  rw [Wire.typed_owner_success_preserves_transfer success selected]
  exact complete_first_buffer_error validEarlier badCheck later

/-- A present typed owner and valid companion buffers publish the exact
owner and the checked prefix counts. -/
theorem complete_native_owner_success {slot : Wire.OwnerSlot} {status : Int32}
    {read : Unit → slot.ResultWire} {owner : slot.Payload}
    (success : Wire.classifyNativeStatus status = .success)
    (selected : slot.select (read ()) = some owner)
    (valid : ∀ buffer ∈ prefixes, buffer.Valid) :
    complete (Wire.completeNativeOwner slot status read) prefixes =
      .success (some (.owned (slot.token owner))) (prefixes.map Prefix.written) :=
  complete_success_iff.mpr ⟨Wire.typed_owner_success_preserves_transfer success selected, valid, rfl⟩

/-- The acquired owner becomes the caller's result on success or the exact
    drop obligation on error. -/
theorem complete_transferred_owner (token : Wire.OwnerToken) (prefixes : List Prefix) :
    match complete (.accepted (some (.owned token))) prefixes with
    | .success result _ => result = some (.owned token)
    | .failure _ release => release = some token := by
  cases acquired : firstBufferError prefixes <;> simp [complete_accepted, acquired, ownerOf]

/-- The outer writer starts with a private count of zero and provides exactly one
destination. Inner completion publishes only that destination's checked count. -/
def forwardedCount : Completion → Nat
  | .success _ [count] => count
  | _ => 0

/-- Once the inner call has returned a successful result, forwarding publishes exactly the count
from the single prefix check. It remains zero if that check fails. The bound
for a published count follows from `acquirePrefix_ok_iff`. -/
theorem forward_checked_count (result : Option Wire.Capability) (buffer : Prefix) :
    forwardedCount (complete (.accepted result) [buffer]) = (acquirePrefix buffer).toOption.getD 0 := by
  cases check : acquirePrefix buffer with
  | error error =>
      have failed := complete_first_buffer_error (result := result) (earlier := []) (by simp) check []
      rw [List.nil_append] at failed
      simp [failed, check, forwardedCount, Except.toOption]
  | ok count =>
      obtain ⟨valid, rfl⟩ := acquirePrefix_ok_iff.mp check
      have accepted : complete (.accepted result) [buffer] = .success result [buffer.written] :=
        complete_success_iff.mpr ⟨rfl, by simpa using valid, rfl⟩
      simp [accepted, check, forwardedCount, Except.toOption]

/-!
## Boxed return and a late conversion error

In [`boxed_return_drops_on_late_output_error`](../../tests/com/integration-tests/support/output_completion_fixture.rs),
the caller and implementation exchange distinct boxes. The implementation stores the input
and returns the old box. It writes one value to each of two capacity-two
outputs. The fixture's forwarding slot passes through the real thunk, then
changes the initialized boolean wire byte to 7 after native success.

```rust,ignore
let mut words = [MaybeUninit::<u64>::uninit(); 2];
let mut written = 0;
let mut flags = NcOutputBuffer::<bool>::new();
let result = caller.exchange_with_outputs(
    input,
    NcOutput::from_slots(0, &mut words, &mut written).unwrap(),
    flags.output(0, 2),
);
assert_eq!(result.unwrap_err(), NC_E_INVALID_ARG);
assert_eq!(written, 0);
assert!(flags.is_empty());
assert_eq!(return_drops.load(SeqCst), 1);
assert_eq!(input_drops.load(SeqCst), 0);
```

The Lean examples use symbolic error 1 for the boolean rejection. The implementation
already supplied an exact boxed owner with table 20.
-/

private def exchangeResult : Wire.ResultCompletion :=
  Wire.completeNativeOwner .boxed 0 (fun () => ⟨11, 20⟩)

private def shortPrefix : Prefix := ⟨2, 1, fun _ => .ok ()⟩
/-- A successful two-null owner transfers no credit and completes both buffers. -/
example : complete (Wire.completeNativeOwner (.shared true) 1 (fun () => none))
    [shortPrefix, { shortPrefix with written := 2 }] = .success none [1, 2] := rfl

private def invalidFlag : Prefix := { shortPrefix with check := fun _ => .error 1 }

example : complete exchangeResult [shortPrefix, shortPrefix] =
    .success (some (.owned (.boxed ⟨11, 20⟩))) [1, 1] := rfl

example : complete exchangeResult [shortPrefix, invalidFlag] =
    .failure (.element 1) (some (.boxed ⟨11, 20⟩)) := rfl

/-!
## Shared return and a late conversion error

The complete pair transfers one credit on its declared common backing.
Late conversion settles that original credit and publishes no prefix.
-/

private def sharedReturn : Wire.ResultCompletion :=
  Wire.completeNativeOwner (.shared false) 0 (fun () => ⟨11, 20⟩)

example : complete sharedReturn [shortPrefix, shortPrefix] =
    .success (some (.owned (.shared ⟨11, 20⟩))) [1, 1] := rfl

example : complete sharedReturn [shortPrefix, invalidFlag] =
    .failure (.element 1) (some (.shared ⟨11, 20⟩)) := rfl

example :
    complete (Wire.completeNativeOwner (.shared true) 1 (fun () => none)) [shortPrefix] =
      .success none [1] := rfl

example :
    complete (Wire.completeNativeOwner (.shared true) 1 (fun () => none)) [shortPrefix, invalidFlag] =
      .failure (.element 1) none := rfl

/-!
## Weak shared return and a late conversion error

In [`returned_weak_owner_drops_on_late_output_error`](../../crates/idl/tests/fixtures/weak_shared.rs#L268),
the generated caller takes the returned one-word weak owner before
validating the companion boolean output buffer. A late boolean conversion error
leaves the output buffer unpublished and drops the returned `ComWeak` once,
even when the underlying allocation has already expired.
-/

private def weakReturn : Wire.ResultCompletion :=
  Wire.completeNativeOwner .weakShared 0 (fun () => (41 : Nat))

example : complete weakReturn [shortPrefix] =
    .success (some (.owned (.weakShared 41))) [1] := rfl

example : complete weakReturn [invalidFlag] =
    .failure (.element 1) (some (.weakShared 41)) := rfl

/-!
## Forwarding one output

[`NcOutputWriter::forward`](../../crates/core/src/output.rs) provides the
same capacity and wire slots to the inner call. It provides a private count
starting at zero. The outer implementation can return its own error even after
the inner call successfully updates that count.

```rust,ignore
fn get(&self, reject: bool, output: NcOutputWriter<'_, Choice>) -> Result<u32, NcStatus> {
    let inner = self.source.get(reject, output.forward()?);
    match (self.mode, inner) {
        (Forwarding::Recover, Err(NC_E_INVALID_TAG)) => Ok(101),
        (Forwarding::Recover, Err(NC_E_OUT_OF_RANGE)) => Ok(102),
        (Forwarding::RefuseAfterSuccess, Ok(37)) => Err(NC_E_CLOSED),
        (_, other) => other,
    }
}
```

The [delegating implementation](../../tests/com/integration-tests/output_completion.rs)
uses a successful scalar to show that it can recover from a checked inner error.
Another case observes the inner success and returns `NC_E_CLOSED` without
publishing the outer count. The examples model both cases.
-/

private def copiedSuccess : Wire.ResultCompletion := .accepted none

example : forwardedCount (complete copiedSuccess [invalidFlag]) = 0 := rfl

example :
    let innerCount := forwardedCount (complete copiedSuccess [shortPrefix])
    let outerError : Wire.ResultCompletion := .rejected (.native 2) none
    innerCount = 1 ∧ complete outerError [{ shortPrefix with written := innerCount }] =
      .failure (.result (.native 2)) none := ⟨rfl, rfl⟩

end ComProof.Output
