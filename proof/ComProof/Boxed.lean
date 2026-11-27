import ComProof.Borrow

/-!
# Unique boxed ownership

One machine follows a single allocation identity. The owner has one holding
thread, and all value access depends on its Rust borrow tree. Retained raw bits
and a previous owner cannot add transitions. In particular there is no callable
boxed weak token.

The destroy step represents one logical destruction and reclamation. The
allocating provider still has to implement both effects with valid pointers.

## Rust correspondence

`ComBox` in `crates/core/src/boxed.rs` is the sole owner. For an ordinary safe
caller, `as_com_ref`, `as_com_mut`, `query_ref`, and `query_mut` tie the returned
loan to the owner. The borrow checker prevents moving it into `into_raw`, a
consuming `query`, or `drop` while a dependent loan is still in use.

The COM test
`abi_container_transfer_and_removal_preserve_exclusive_ownership` in
`tests/com/integration-tests/exclusive_com.rs` exercises loan use after native
return and checks destruction when the container removes the child.

The `Send` implementations of `ComBox` admit an owner move across threads
when the provider permits use and destruction there. The model records a thread
change in `.transfer`. A consuming `query` or ABI transfer can also move the
same token on the same thread. The model tracks ownership, without representing
interface-selection success or failure. For exact rollback, see `Wire.lean`.
-/

namespace ComProof.Boxed

open Borrow

/-- One live owner with its loans, or a terminal allocation identity. -/
inductive State where
  | owned (holder : Nat) (loans : Tree)
  | destroyed
  deriving DecidableEq, Repr

/-- Transfer moves the unique owner without changing the allocation identity. -/
inductive Action where
  | borrow (event : Event)
  | transfer (destination : Nat)
  | destroy
  deriving DecidableEq, Repr

/-- Moves and drops change the holder or consume ownership, unlike an event
inside the borrow tree. -/
def Action.changesOwner : Action → Bool
  | .borrow _ => false
  | .transfer _ | .destroy => true

/-- Ownership cannot be transferred or consumed while a loan is outstanding.
A move across threads requires Send evidence from this Rust owning handle.
A same-thread move needs only an idle tree. -/
inductive Step (ownerMode : Threading) (root : Place) :
    State → Action → State → Prop where
  | borrow : Borrow.Step .exclusive root before event after →
      Step ownerMode root (.owned holder before) (.borrow event) (.owned holder after)
  | transfer : (holder = destination ∨ ownerMode.send = true) →
      Step ownerMode root (.owned holder .idle) (.transfer destination) (.owned destination .idle)
  | destroy : Step ownerMode root (.owned holder .idle) .destroy .destroyed

/-- Moves and drops require that all owner-dependent loans end, including
read-only loans of separately allocated child fields. The `.idle` check is a
premise of the model's move and destroy rules. The Rust implementation uses
consuming ownership and borrowed types, with no per-owner borrow counter. -/
theorem owner_action_requires_idle (step : Step ownerMode root (.owned holder loans) action next)
    (ownerAction : action.changesOwner = true) : loans = .idle := by
  cases step with
  | borrow => cases ownerAction
  | transfer => rfl
  | destroy => rfl

/-- A freed identity cannot be reused or destroyed again. Any new allocation
that happens to occupy the same address needs a separate identity. In Rust,
`ComBox::drop` delegates to `NcBoxedLifetimeState::release` in
`crates/core/src/lifetime.rs`. The model assumes that the real provider runs
the destructor and deallocates exactly once for the transferred token. -/
theorem destroyed_is_terminal : ¬ Step ownerMode root .destroyed action next := by
  intro step
  cases step

/-- Execution starts from a freshly initialized, uniquely owned value. The
trace observes one static mode of its owning handle. Rust supplies the mode. -/
inductive Reachable (ownerMode : Threading) (root : Place) (creator : Nat) :
    State → Prop where
  | publish : Reachable ownerMode root creator (.owned creator .idle)
  | next : Reachable ownerMode root creator before → Step ownerMode root before action after →
      Reachable ownerMode root creator after

/-- Every reachable live allocation retains a well-formed borrow tree. This
composes the ordinary loan rules with transfers and drops. Raw callers must
establish the same provenance and active-loan assumptions as safe callers. -/
theorem reachable_loans_valid
    (reach : Reachable ownerMode root creator state) :
    match state with
    | .destroyed => True
    | .owned _ loans => Valid .exclusive root loans := by
  induction reach with
  | publish => exact .idle
  | next _ step ih =>
      cases step with
      | borrow change => exact change.preserves ih
      | transfer => exact .idle
      | destroy => trivial

/-- Every reachable whole-value writer excludes all other usable claims. -/
theorem reachable_writer_is_alone
    (reach : Reachable ownerMode root creator (.owned holder loans))
    (writer : (.exclusive, target) ∈ claims .exclusive root loans) :
    claims .exclusive root loans = [(.exclusive, target)] :=
  writer_is_only_claim (reachable_loans_valid reach) writer

/-!
## Dropping a box after its loan ends

The Rust owner, allocation prefix, and destructor are below. `raw` is
the owner’s selected object and table pair. `type_info` belongs to the
allocation prefix and contains the provider's destruction and free
callbacks. `ComBox::drop` consumes the token by calling the release
function. This is the implementation in `crates/core/src/boxed.rs`
and `crates/core/src/lifetime.rs`.

```rust
#[repr(transparent)]
pub struct ComBox<T: ComInterface + ?Sized, M: ThreadingModel = ThreadLocal> {
    raw: NonNullComRaw<T>,
    mode: PhantomData<M>,
}

#[repr(C)]
pub struct NcObjectTypeInfo {
    pub destroy_value: unsafe extern "C" fn(*mut c_void),
    pub deallocate: unsafe extern "C" fn(*mut c_void),
    pub interfaces: *const *const IUnknownVTable,
    pub interface_count: usize,
}

#[repr(C)]
pub struct NcBoxedLifetimeState {
    type_info: *const NcObjectTypeInfo,
}

impl<T: ComInterface + ?Sized, M: ThreadingModel> ComBox<T, M> {
    pub fn as_com_ref(&self) -> ComRef<'_, T, M> {
        // SAFETY: this owner keeps the initialized value alive throughout the borrow.
        unsafe { ComRef::from_raw_borrowed(self.as_raw()) }.expect("present exclusive owner")
    }

    pub fn into_raw(self) -> ComRaw<T> {
        core::mem::ManuallyDrop::new(self).raw.as_raw()
    }
}

impl<T: ComInterface + ?Sized, M: ThreadingModel> Drop for ComBox<T, M> {
    fn drop(&mut self) {
        // SAFETY: Drop consumes the sole owner after its loans have ended.
        unsafe { NcBoxedLifetimeState::release(self.raw.as_raw().object.cast()) };
    }
}

impl NcBoxedLifetimeState {
    pub(crate) unsafe fn release(control: *mut Self) {
        if control.is_null() {
            return;
        }
        // SAFETY: ownership proves initialized storage and matching static metadata.
        // Copy both callbacks before destruction and deallocation touch the allocation.
        let type_info = unsafe { &*(*control).type_info };
        let destroy = type_info.destroy_value;
        let deallocate = type_info.deallocate;
        unsafe {
            destroy(control.cast());
            deallocate(control.cast());
        }
    }
}
```

`as_com_ref` takes `&self`, while `into_raw` and `drop(owner)` consume the
owner. Rust rejects a consume that would invalidate a live loan. The Lean
tree represents those loans, and its terminal state represents both
provider callbacks completing.

```rust
use neocogi_com::{ComBox, IUnknown};

fn read_then_drop(owner: ComBox<IUnknown>) {
    {
        let loan = owner.as_com_ref();            // 1. Lend from the live owner.
        assert!(loan.as_raw().is_present());      // Use the live loan.
    }                                           // 2. End the loan.
    drop(owner);                                // 3. Destroy the allocation.
}
```

Moving `drop(owner)` immediately before the assertion creates a conflicting
move, like `proof/tests/fail/ancestor_move.rs`. The first Lean check rejects
destruction with the reader still in the tree. The next check starts at
publication and follows the three labeled events. The destroy transition
represents the provider's destructor and deallocation as one logical event.
-/

private def localThread : Threading := ⟨false, false⟩
private def liveReader : Tree := .reading [] .ordinary .idle .idle

example : ¬ Step localThread [] (.owned 0 liveReader) .destroy .destroyed := by
  intro destroy
  have idle := owner_action_requires_idle destroy (by decide)
  contradiction

example : Reachable localThread [] 0 .destroyed := by
  have issue : Step localThread [] (.owned 0 .idle) (.borrow (.issue .ordinary)) (.owned 0 liveReader) :=
    .borrow (.readIdle (within_self []) trivial)
  have finish : Step localThread [] (.owned 0 liveReader) (.borrow (.finish .ordinary)) (.owned 0 .idle) :=
    .borrow .endRead
  exact .next (.next (.next .publish issue) finish) .destroy

end ComProof.Boxed
