import Std

/-!
# Shared ownership

This model describes one allocation backed by `NcSharedLifetimeState` at the
linearization points of its strong and weak operations. Standalone strong-only
providers have their own representation. It splits a promotion into acquisition and lookup so
ordinary owners may release while the lookup is pending. The caller's borrowed
weak token stays live through that operation. The model tracks aggregate counts
under lawful handle use. Atomic ordering, pointer validity, and execution of
provider code are outside this model.
-/

namespace ComProof.Shared

/-- The last strong release starts destruction. Returning from the destructor
leaves the implicit storage reference in place until its weak decrement.
`.destroyed` starts at that decrement. Explicit weak tokens may remain. -/
inductive Phase where
  | live
  | destroying
  | destroyed
  deriving DecidableEq, Repr

/-!
## Rust allocation header and Lean state

This is the actual C-layout header in `crates/core/src/lifetime.rs`.
The first field points to the provider's callbacks and interface catalog.
The next two fields are the counters stored in the allocation.

```rust
#[repr(C)]
pub struct NcObjectTypeInfo {
    pub destroy_value: unsafe extern "C" fn(*mut c_void),
    pub deallocate: unsafe extern "C" fn(*mut c_void),
    pub interfaces: *const *const IUnknownVTable,
    pub interface_count: usize,
}

#[repr(C)]
pub struct NcSharedLifetimeState {
    type_info: *const NcObjectTypeInfo,
    strong_count: AtomicUsize,
    weak_count: AtomicUsize,
}

impl NcSharedLifetimeState {
    pub const fn new(type_info: &'static NcObjectTypeInfo) -> Self {
        Self {
            type_info,
            strong_count: AtomicUsize::new(1),
            weak_count: AtomicUsize::new(1),
        }
    }
}
```

The Lean `State` immediately below separates the contents of each counter
into its sources.

| Runtime field | Lean expression | What the count includes |
| --- | --- | --- |
| `strong_count` | `owners + pending` | Ordinary counted owners, including query results in transit, plus counts acquired during promotion. |
| `weak_count` | `weakOwners + implicitWeak` | Explicit tokens plus the storage reference kept through destruction. |
| `type_info` | Provider premise | The live callbacks and interface tables for this allocation. |

The Rust header stores each count as one integer. The Lean model records
`phase` separately to track the last strong decrement and the later implicit
weak decrement. At construction
there is one published strong owner and one implicit weak, so the two
atomics start at `1` and `1` while Lean starts at `⟨1, 0, 0, .live⟩`.
-/

/-- Split the common shared header's counters by the operation that holds each
count. `phase` determines whether the implicit weak still contributes. -/
structure State where
  /-- Ordinary counts from retain or promotion handoff, including query output in transit. -/
  owners : Nat
  /-- Counts acquired by a successful promotion CAS, up to handoff or rollback. -/
  pending : Nat
  /-- Explicit weak tokens. -/
  weakOwners : Nat
  /-- Phase of the last strong decrement and subsequent implicit weak decrement. -/
  phase : Phase
  deriving DecidableEq, Repr

namespace State

/-- Strong count represented in the shared allocation header. -/
def strong (s : State) : Nat := s.owners + s.pending

/-- The implicit weak reference protects storage through the destructor. -/
def implicitWeak (s : State) : Nat :=
  match s.phase with
  | .live | .destroying => 1
  | .destroyed => 0

/-- Weak count in the shared header. Zero ends token-authorized access.
The final releaser still reads cleanup metadata and invokes the deallocator. -/
def weak (s : State) : Nat := s.weakOwners + s.implicitWeak

/-- Initialization publishes one strong owner and the implicit weak reference.
`NcSharedLifetimeState::new` initializes both Rust header counts to one. -/
def initial : State := ⟨1, 0, 0, .live⟩

/-- A strong release enters destruction exactly when its decrement leaves zero. -/
def closeIfLast (s : State) : State :=
  { s with phase := if s.strong = 0 then .destroying else .live }

@[simp] theorem strong_closeIfLast (s : State) : s.closeIfLast.strong = s.strong := rfl

@[simp] theorem weak_closeIfLast (s : State) : s.closeIfLast.weak = s.weakOwners + 1 := by
  unfold closeIfLast weak implicitWeak
  split <;> rfl

@[simp] theorem closeIfLast_live (s : State) :
    s.closeIfLast.phase = .live ↔ 0 < s.strong := by
  unfold closeIfLast
  split <;> simp_all <;> omega

end State

/-! One published owner, one acquired promotion, and one explicit weak token
give a header with strong count 2 and weak count 2. When lookup publishes the
promotion, the first two Lean fields change and the header counts stay equal. -/
example :
    (State.strong ⟨1, 1, 1, .live⟩, State.weak ⟨1, 1, 1, .live⟩) = (2, 2) ∧
    (State.strong ⟨2, 0, 1, .live⟩, State.weak ⟨2, 0, 1, .live⟩) = (2, 2) :=
  ⟨rfl, rfl⟩

/-- The externally relevant events and the promotion and destructor boundaries. -/
inductive Action where
  | retainStrong
  | releaseStrong
  | retainWeak
  | releaseWeak
  | acquireForUpgrade
  | lookupSucceeded
  | lookupFailed
  | finishDestruction
  deriving DecidableEq, Repr

/-- A successful transition. The configured limit represents the maximum usable
header count. Exhaustion has no transition because it terminates the process.
Expiration has no upgrade acquisition. Only an acquired pending owner can
negotiate. -/
inductive Step (limit : Nat) : State → Action → State → Prop where
  | retainStrong {s : State} (owner : 0 < s.owners) (room : s.strong < limit) :
      Step limit s .retainStrong { s with owners := s.owners + 1 }
  | releaseStrong {s : State} (owner : 0 < s.owners) :
      Step limit s .releaseStrong ({ s with owners := s.owners - 1 } : State).closeIfLast
  | retainWeak {s : State} (anchor : 0 < s.owners ∨ 0 < s.weakOwners) (room : s.weak < limit) :
      Step limit s .retainWeak { s with weakOwners := s.weakOwners + 1 }
  -- Aggregate accounting keeps a weak anchor through every outstanding lookup.
  | releaseWeak {s : State} (token : 0 < s.weakOwners)
      (keepsAnchor : s.pending = 0 ∨ 1 < s.weakOwners) :
      Step limit s .releaseWeak { s with weakOwners := s.weakOwners - 1 }
  | acquireForUpgrade {s : State} (token : 0 < s.weakOwners) (live : 0 < s.strong)
      (room : s.strong < limit) :
      Step limit s .acquireForUpgrade { s with pending := s.pending + 1 }
  | lookupSucceeded {s : State} (acquired : 0 < s.pending) :
      Step limit s .lookupSucceeded { s with owners := s.owners + 1, pending := s.pending - 1 }
  | lookupFailed {s : State} (acquired : 0 < s.pending) :
      Step limit s .lookupFailed ({ s with pending := s.pending - 1 } : State).closeIfLast
  | finishDestruction {s : State} (destroying : s.phase = .destroying) :
      Step limit s .finishDestruction { s with phase := .destroyed }

/-- A finite sequence of successful events for the same allocation identity. -/
inductive Trace (limit : Nat) : State → List Action → State → Prop where
  | nil (s : State) : Trace limit s [] s
  | cons {s t u : State} {action : Action} {rest : List Action}
      (first : Step limit s action t) (later : Trace limit t rest u) :
      Trace limit s (action :: rest) u

/-- Header counts fit the configured bound. Zero strong count ends value access,
and an in-progress promotion requires the caller's weak anchor. -/
structure Valid (limit : Nat) (s : State) : Prop where
  strongBound : s.strong ≤ limit
  weakBound : s.weak ≤ limit
  liveIffStrong : s.phase = .live ↔ 0 < s.strong
  pendingAnchored : 0 < s.pending → 0 < s.weakOwners

theorem initial_valid {limit : Nat} (capacity : 0 < limit) : Valid limit State.initial := by
  refine ⟨?_, ?_, ?_, ?_⟩ <;> simp [State.initial, State.strong, State.weak, State.implicitWeak] <;> omega

theorem step_valid {limit : Nat} {s t : State} {action : Action}
    (transition : Step limit s action t) (before : Valid limit s) : Valid limit t := by
  rcases before with ⟨strongBound, weakBound, live, pendingAnchored⟩
  cases transition with
  | retainStrong owner room =>
      refine ⟨?_, weakBound, ?_, pendingAnchored⟩
      · simp [State.strong] at room ⊢
        omega
      · have wasLive := live.mpr (by change 0 < _ + _; omega)
        change s.phase = .live ↔ 0 < s.owners + 1 + s.pending
        simp [wasLive]
        omega
  | releaseStrong owner =>
      refine ⟨?_, ?_, State.closeIfLast_live _, pendingAnchored⟩
      · rw [State.strong_closeIfLast]
        change s.owners - 1 + s.pending ≤ limit
        unfold State.strong at strongBound
        omega
      · rw [State.weak_closeIfLast]
        have wasLive := live.mpr (by change 0 < _ + _; omega)
        simpa [State.weak, State.implicitWeak, wasLive] using weakBound
  | retainWeak anchor room =>
      refine ⟨strongBound, ?_, live, ?_⟩
      · change s.weakOwners + 1 + s.implicitWeak ≤ limit
        unfold State.weak at room
        omega
      · simp
  | releaseWeak token keepsAnchor =>
      refine ⟨strongBound, ?_, live, ?_⟩
      · change s.weakOwners - 1 + s.implicitWeak ≤ limit
        unfold State.weak at weakBound
        omega
      · change 0 < s.pending → 0 < s.weakOwners - 1
        omega
  | acquireForUpgrade token positive room =>
      refine ⟨?_, weakBound, ?_, fun _ => token⟩
      · simp [State.strong] at room ⊢
        omega
      · have wasLive := live.mpr positive
        change s.phase = .live ↔ 0 < s.owners + (s.pending + 1)
        simp [wasLive]
        omega
  | lookupSucceeded acquired =>
      have count : s.owners + 1 + (s.pending - 1) = s.strong := by
        unfold State.strong
        omega
      refine ⟨?_, weakBound, ?_, fun _ => pendingAnchored acquired⟩
      · change s.owners + 1 + (s.pending - 1) ≤ limit
        rwa [count]
      · change s.phase = .live ↔ 0 < s.owners + 1 + (s.pending - 1)
        rwa [count]
  | lookupFailed acquired =>
      refine ⟨?_, ?_, State.closeIfLast_live _, fun _ => pendingAnchored acquired⟩
      · rw [State.strong_closeIfLast]
        change s.owners + (s.pending - 1) ≤ limit
        unfold State.strong at strongBound
        omega
      · rw [State.weak_closeIfLast]
        have wasLive := live.mpr (by change 0 < _ + _; omega)
        simpa [State.weak, State.implicitWeak, wasLive] using weakBound
  | finishDestruction destroying =>
      refine ⟨strongBound, ?_, ?_, pendingAnchored⟩
      · simp [State.weak, State.implicitWeak, destroying] at weakBound ⊢
        omega
      · simp [destroying] at live
        simpa [State.strong] using live

/-- Configured counter bounds and lifecycle invariants hold on entire traces. -/
theorem trace_valid {limit : Nat} {s t : State} {actions : List Action}
    (trace : Trace limit s actions t) (before : Valid limit s) : Valid limit t := by
  induction trace with
  | nil => exact before
  | cons first _ later => exact later (step_valid first before)

/-- Every state in a trace from publication obeys the reference bounds. The Rust
`retain` helper and `NcSharedLifetimeState::upgrade` check capacity before an
increment. The model represents the limit symbolically and excludes aborted
operations from successful traces. -/
theorem published_bounds {limit : Nat} {s : State} {actions : List Action}
    (capacity : 0 < limit) (trace : Trace limit State.initial actions s) :
    s.strong ≤ limit ∧ s.weak ≤ limit := by
  have valid := trace_valid trace (initial_valid capacity)
  exact ⟨valid.strongBound, valid.weakBound⟩

theorem step_terminal_zero {limit : Nat} {s t : State} {action : Action}
    (transition : Step limit s action t) (zero : s.strong = 0) : t.strong = 0 := by
  cases transition <;> simp [State.strong] at * <;> omega

/-- A final release forbids resurrection, even when weak tokens retain storage.
`NcSharedLifetimeState::upgrade` returns `Ok(None)` when it observes zero. -/
theorem terminal_zero {limit : Nat} {s t : State} {actions : List Action}
    (trace : Trace limit s actions t) (zero : s.strong = 0) : t.strong = 0 := by
  induction trace with
  | nil => exact zero
  | cons first _ later => exact later (step_terminal_zero first zero)

/-- The zero-count branch of `NcSharedLifetimeState::upgrade` returns before
`try_cast`. The runtime may still hold a live allocation header. -/
theorem upgrade_expires_before_lookup {limit : Nat} {s t : State} (zero : s.strong = 0) :
    ¬ Step limit s .acquireForUpgrade t := by
  intro transition
  cases transition with
  | acquireForUpgrade _ live _ => omega

/-- The capacity branch calls `counter_exhausted` before publishing an owner. -/
theorem upgrade_at_capacity {limit : Nat} {s t : State} (full : s.strong = limit) :
    ¬ Step limit s .acquireForUpgrade t := by
  intro transition
  cases transition with
  | acquireForUpgrade _ _ room => omega

/-- The promotion transitions require an acquired owner before either lookup
outcome. In `upgrade` the loop reaches `try_cast` only after acquisition. -/
theorem no_lookup_without_acquisition {limit : Nat} {s t : State} (none : s.pending = 0) :
    (¬ Step limit s .lookupSucceeded t) ∧ (¬ Step limit s .lookupFailed t) := by
  constructor <;> intro transition <;> cases transition <;> omega

/-- Successful acquisition increases the header count before lookup publishes
any new owner. The successful compare-exchange in `upgrade` represents this
step. The theorem assumes an atomic step with this effect. -/
theorem acquisition_adds_pending_owner {limit : Nat} {s t : State}
    (transition : Step limit s .acquireForUpgrade t) :
    t.pending = s.pending + 1 ∧ t.strong = s.strong + 1 ∧ t.owners = s.owners := by
  cases transition
  simp [State.strong, Nat.add_assoc]

/-- Pending negotiation itself pins a live value, even when another owner has
released the last externally published handle. -/
theorem pending_keeps_value_live {limit : Nat} {s : State} (valid : Valid limit s)
    (acquired : 0 < s.pending) : s.phase = .live := by
  apply valid.liveIffStrong.mpr
  simp [State.strong]
  omega

/-- `WeakComPtr::upgrade` adopts the successful pair as a `ComPtr` with
`from_raw_owned`, transferring the same acquired count to the caller. -/
theorem successful_lookup_transfers_acquired_owner {limit : Nat} {s t : State}
    (transition : Step limit s .lookupSucceeded t) :
    t.owners = s.owners + 1 ∧ t.strong = s.strong := by
  cases transition
  simp [State.strong]
  omega

/-- An unsuccessful lookup consumes the pending owner. If it was the last
strong owner, rollback starts the normal destructor path. The error branch of
`NcSharedLifetimeState::upgrade` calls `Self::release` on that acquired owner. -/
theorem failed_lookup_releases_acquired_owner {limit : Nat} {s t : State}
    (transition : Step limit s .lookupFailed t) :
    t.owners = s.owners ∧ t.strong + 1 = s.strong ∧
      (t.strong = 0 → t.phase = .destroying) := by
  cases transition
  constructor
  · rfl
  constructor
  · rw [State.strong_closeIfLast]
    change s.owners + (s.pending - 1) + 1 = s.owners + s.pending
    omega
  · intro last
    simpa [State.closeIfLast] using last

/-- The last ordinary strong release starts destruction as soon as the count
reaches zero. The `previous == 1` branch in `NcSharedLifetimeState::release`
runs the allocating provider's `destroy_value` callback. -/
theorem final_strong_release_starts_destruction {limit : Nat} {s t : State}
    (transition : Step limit s .releaseStrong t) (last : s.strong = 1) :
    t.strong = 0 ∧ t.phase = .destroying := by
  cases transition with
  | releaseStrong owner =>
      have noRemaining : s.owners - 1 + s.pending = 0 := by
        unfold State.strong at last
        omega
      simp [State.closeIfLast, State.strong, noRemaining]

/-- Storage remains retained until the implicit weak decrement. It stays held
through `destroy_value`, including a weak-to-self drop, and after the callback
returns until `weak_release` decrements it. -/
theorem destructor_retains_storage {s : State} (destroying : s.phase = .destroying) :
    0 < s.weak := by
  simp [State.weak, State.implicitWeak, destroying]

/-- `release` calls `weak_release` after `destroy_value` returns. The Lean
transition corresponds to the decrement in `release_weak_count`. -/
theorem finish_destruction_releases_implicit_weak {limit : Nat} {s t : State}
    (transition : Step limit s .finishDestruction t) :
    t.phase = .destroyed ∧ t.weak + 1 = s.weak := by
  cases transition with
  | finishDestruction destroying => simp [State.weak, State.implicitWeak, destroying]

/-- After the implicit weak decrement, operations on remaining tokens cannot
return to a live value or start another destructor. -/
theorem destroyed_stays_destroyed {limit : Nat} {s t : State} {action : Action}
    (transition : Step limit s action t) (before : Valid limit s)
    (destroyed : s.phase = .destroyed) : t.phase = .destroyed := by
  have zero : s.strong = 0 := by
    have live := before.liveIffStrong
    simp [destroyed] at live
    omega
  cases transition <;> simp_all [State.strong] <;> omega

/-- Once no storage anchors remain, neither kind of token can be recovered.
`NcSharedLifetimeState::weak_release` invokes the provider's deallocator when
the final weak count is consumed. Zero rules out later token operations.
The final releaser can still read the cleanup callback and reclaim storage. -/
theorem reclaimed_has_no_successful_step {limit : Nat} {s t : State} {action : Action}
    (valid : Valid limit s) (reclaimed : s.weak = 0) : ¬ Step limit s action t := by
  have destroyed : s.phase = .destroyed := by
    cases h : s.phase <;> simp_all [State.weak, State.implicitWeak]
  have zero : s.strong = 0 := by
    have live := valid.liveIffStrong
    simp [destroyed] at live
    omega
  intro transition
  cases transition <;> simp_all [State.strong, State.weak, State.implicitWeak] <;> omega

/-!
## A retained query result before publication

The shared query resolves the immutable table under the original owner's
strong reference. Its successful retain increments `owners` immediately.
Writing the result transfers that same count to the caller. It leaves the
counters unchanged. The source is `nc_shared_query_interface` in
`crates/core/src/lifetime.rs`.

```rust
unsafe extern "C" fn nc_shared_query_interface(object: *mut c_void, requested: *const NcInterfaceId, out: *mut ComRaw<IUnknown>) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    unsafe { *out = ComRaw::null() };
    if requested.is_null() {
        return NC_E_POINTER;
    }
    let Some(header) = (unsafe { object.cast::<NcSharedLifetimeState>().as_ref() }) else {
        return NC_E_POINTER;
    };
    match unsafe { header.try_cast(&*requested) } {
        Ok(vtable) => {
            unsafe {
                header.retain();
                *out = ComRaw { object, vtable };
            }
            NC_OK
        }
        Err(status) => status,
    }
}
```

Start with a sole strong owner and no explicit weak tokens. At the successful
retain the output still contains `ComRaw::null()`. The Lean step already
counts the outgoing owner, and the header snapshot is `(2, 1)`.
-/

example (limit : Nat) (room : 1 < limit) :
    Step limit State.initial .retainStrong ⟨2, 0, 0, .live⟩ ∧
    (State.strong ⟨2, 0, 0, .live⟩, State.weak ⟨2, 0, 0, .live⟩) = (2, 1) := by
  exact ⟨.retainStrong (by decide) room, rfl⟩

/-!
## Observing expiration after promotion

`ComPtr` holds a non-null object/table pair. `WeakComPtr` holds a pointer to
the allocation header. The Rust definitions below show the representations
and the calls that create a weak owner, acquire a strong owner, and publish
it as a `ComPtr`. They come from `crates/core/src/ptr.rs`,
`crates/core/src/weak.rs`, and `crates/core/src/lifetime.rs`.

```rust
pub struct ComPtr<T: ComInterface + ?Sized, M: ThreadingModel = ThreadLocal> {
    raw: NonNullComRaw<T>,
    _interface: PhantomData<T>,
    _mode: PhantomData<M>,
}

#[repr(transparent)]
pub struct WeakComPtr<T: ComInterface + ?Sized, M: ThreadingModel = ThreadLocal> {
    control: NonNull<NcSharedLifetimeState>,
    marker: PhantomData<(*const T, M)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NcSharedWeakRaw {
    pub control: *mut NcSharedLifetimeState,
}

impl<T: ComInterface + ?Sized, M: ThreadingModel> ComPtr<T, M> {
    pub fn downgrade(&self) -> Result<crate::WeakComPtr<T, M>, NcStatus> {
        // SAFETY: self retains/borrows the live source and preserves its capability.
        let raw = unsafe { crate::weak::downgrade(self.as_raw().cast()) }?;
        // SAFETY: successful downgrade transfers a token for this exact source.
        unsafe { crate::WeakComPtr::from_raw_owned(raw) }.ok_or(NC_E_POINTER)
    }
}

pub(crate) unsafe fn downgrade(source: ComRaw<IUnknown>) -> Result<NcSharedWeakRaw, NcStatus> {
    // SAFETY: caller grants access to the current native ABI's common table prefix.
    let operation = unsafe { (*source.vtable).downgrade }.ok_or(NC_E_NOINTERFACE)?;
    let mut out = NcSharedWeakRaw::null();
    // SAFETY: source remains strong-owned for this synchronous operation.
    let status = unsafe { operation(source.object, &mut out) };
    if status.is_err() {
        return Err(status);
    }
    if !out.is_present() {
        return Err(NC_E_POINTER);
    }
    Ok(out)
}

unsafe extern "C" fn nc_shared_downgrade(object: *mut c_void, out: *mut crate::NcSharedWeakRaw) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    unsafe { *out = crate::NcSharedWeakRaw::null() };
    let Some(header) = (unsafe { object.cast::<NcSharedLifetimeState>().as_ref() }) else {
        return NC_E_POINTER;
    };
    unsafe {
        header.weak_retain();
        *out = crate::NcSharedWeakRaw { control: object.cast() };
    }
    NC_OK
}

impl<T: ComInterface + ?Sized, M: ThreadingModel> WeakComPtr<T, M> {
    pub fn upgrade(&self) -> Result<Option<ComPtr<T, M>>, NcStatus> {
        // SAFETY: self retains the provider token and its original threading mode.
        let raw = unsafe { NcSharedLifetimeState::upgrade(self.control.as_ptr(), &T::INTERFACE_ID) }?;
        match raw {
            Some(raw) => {
                // SAFETY: the shared helper validated T and transfers one strong owner.
                Ok(unsafe {
                    ComPtr::from_raw_owned(ComRaw::<T> {
                        object: raw.object,
                        vtable: raw.vtable.cast(),
                    })
                })
            }
            None => Ok(None),
        }
    }
}
```

The runtime implementation below handles the reference count and lookup.
The successful compare-exchange adds one pending owner. Returning the
pair publishes that owner. The error arm releases the acquired strong
owner. The test-only hook is shown because it produces the rollback
schedule in the following Lean examples.

```rust
impl NcSharedLifetimeState {
    pub(crate) unsafe fn upgrade(control: *mut Self, requested: &NcInterfaceId) -> Result<Option<ComRaw<IUnknown>>, NcStatus> {
        let header = unsafe { &*control };
        let mut count = header.strong_count.load(Ordering::Relaxed);
        loop {
            if count == 0 {
                return Ok(None);
            }
            if count >= isize::MAX as usize {
                counter_exhausted();
            }
            match header
                .strong_count
                .compare_exchange_weak(count, count + 1, Ordering::Acquire, Ordering::Relaxed)
            {
                Ok(_) => break,
                Err(observed) => count = observed,
            }
        }
        // Test-only scheduling models another owner's release after the acquire
        // and before negotiation. It adds no callback or state to production.
        #[cfg(test)]
        tests::RELEASE_OWNER_AFTER_PROMOTION.with(|release| {
            if release.replace(false) {
                unsafe { Self::release(control) };
            }
        });
        match unsafe { header.try_cast(requested) } {
            Ok(vtable) => Ok(Some(ComRaw { object: control.cast(), vtable })),
            Err(status) => {
                // This acquired owner may now be final. Consume a raw pointer,
                // preserving the implicit weak through the entire destructor.
                unsafe { Self::release(control) };
                Err(status)
            }
        }
    }
}
```

The last strong decrement enters `.destroying`. Entering or returning
from `destroy_value` changes neither counter by itself. The successful
decrement inside `release_weak_count` removes the implicit weak and enters
`.destroyed`. If that was the last weak, the final releaser reads the provider's
`deallocate` callback and frees the storage.

```rust
impl<T: ComInterface + ?Sized, M: ThreadingModel> Drop for ComPtr<T, M> {
    fn drop(&mut self) {
        // SAFETY: construction/clone established exactly one owned reference.
        unsafe { raw::release(self.as_raw()) };
    }
}

unsafe extern "C" fn nc_shared_release(object: *mut c_void) -> u32 {
    unsafe { NcSharedLifetimeState::release(object.cast()) }
}

impl<T: ComInterface + ?Sized, M: ThreadingModel> Drop for WeakComPtr<T, M> {
    fn drop(&mut self) {
        // SAFETY: the owned token is consumed once and never accessed afterwards.
        unsafe { NcSharedLifetimeState::weak_release(self.control.as_ptr()) };
    }
}

fn retain(counter: &AtomicUsize) -> Option<usize> {
    let mut current = counter.load(Ordering::Relaxed);
    loop {
        if current == 0 || current >= isize::MAX as usize {
            return None;
        }
        match counter.compare_exchange_weak(current, current + 1, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return Some(current + 1),
            Err(observed) => current = observed,
        }
    }
}

#[cold]
extern "C" fn counter_exhausted() -> ! {
    panic!("COM lifetime counter exhausted or unowned")
}

fn release_weak_count(count: &AtomicUsize) -> bool {
    let previous = count.fetch_sub(1, Ordering::Release);
    assert!(previous > 0, "COM weak release without an owner");
    if previous == 1 {
        fence(Ordering::Acquire);
        true
    } else {
        false
    }
}

impl NcSharedLifetimeState {
    pub(crate) unsafe fn release(control: *mut Self) -> u32 {
        let object = control.cast::<c_void>();
        if object.is_null() {
            return 0;
        }
        let header = unsafe { &*control };
        let previous = header.strong_count.fetch_sub(1, Ordering::Release);
        assert!(previous > 0, "COM strong release without an owner");
        match previous {
            1 => {
                fence(Ordering::Acquire);
                // The implicit weak protects storage during reentrant weak-field Drop.
                unsafe { ((*header.type_info).destroy_value)(object) };
                unsafe { Self::weak_release(control) };
                0
            }
            _ => (previous - 1).min(u32::MAX as usize) as u32,
        }
    }

    pub(crate) unsafe fn weak_retain(&self) {
        retain(&self.weak_count).unwrap_or_else(|| counter_exhausted());
    }

    pub(crate) unsafe fn weak_release(control: *mut Self) {
        if control.is_null() {
            return;
        }
        // The arithmetic borrow returns before a callback can free its backing.
        if release_weak_count(unsafe { &(*control).weak_count }) {
            let deallocate = unsafe { (*(*control).type_info).deallocate };
            unsafe { deallocate(control.cast()) };
        }
    }
}
```

```rust
use neocogi_com::{ComPtr, IUnknown, NcStatus};

// Start with the sole strong owner of a weak-capable value.
fn observe_promotion(owner: ComPtr<IUnknown>) -> Result<(), NcStatus> {
    let weak = owner.downgrade()?;                     // 1. Retain a weak token.
    let promoted = weak.upgrade()?.expect("live owner"); // 2. Acquire and look up.
    assert_eq!(owner.as_raw().object, promoted.as_raw().object);
    drop(owner);                                       // 3. Release one strong owner.
    drop(promoted);                                    // 4. Destroy on final strong release.
    assert!(weak.upgrade()?.is_none());                 // 5. Observe expiration.
    Ok(())
}
```

This schedule assumes no other strong owner appears. Step 2 consists of
`.acquireForUpgrade` followed by `.lookupSucceeded`. Step 4 consists of the
last `.releaseStrong` followed by `.finishDestruction`, which removes the
implicit weak. The first example reaches step 5 with one explicit weak and
zero strong owners. The second example rules out another acquisition from
that state. The observed expiry is the Rust `Ok(None)` path. `weak` still
keeps the allocation header live until the end of the function.
-/

example : Trace 2 State.initial
    [.retainWeak, .acquireForUpgrade, .lookupSucceeded, .releaseStrong, .releaseStrong, .finishDestruction]
    ⟨0, 0, 1, .destroyed⟩ := by
  exact .cons (.retainWeak (by decide) (by decide))
    (.cons (.acquireForUpgrade (by decide) (by decide) (by decide))
      (.cons (.lookupSucceeded (by decide))
        (.cons (.releaseStrong (by decide))
          (.cons (.releaseStrong (by decide))
            (.cons (.finishDestruction (by decide)) (.nil _))))))

example {s : State} : ¬ Step 2 ⟨0, 0, 1, .destroyed⟩ .acquireForUpgrade s :=
  upgrade_expires_before_lookup (by decide)


/-!
## Rolling back a failed promotion

The Rust fixture below uses two explicit weak owners. One belongs to the
value itself and is dropped in the destructor. The other is retained outside
the value so the test can inspect the header after destruction. The concrete
allocation and test body come from `crates/core/src/lifetime/tests.rs`.

```rust
struct Observations {
    destroyed: AtomicUsize,
    freed: AtomicUsize,
}

struct Value<Weak> {
    observations: Arc<Observations>,
    self_weak: Option<Weak>,
}

#[repr(C)]
struct Allocation<Lifetime = NcSharedLifetimeState, Weak = crate::WeakComPtr<IUnknown>> {
    control: Lifetime,
    value: MaybeUninit<Value<Weak>>,
    observations: Arc<Observations>,
}

#[test]
fn failed_promotion_rollback_destroys_the_final_owner() {
    for requested in [
        crate::INcBytesAbi::INTERFACE_ID,
        NcInterfaceId::new(crate::IID_IUNKNOWN, crate::NcAbiDigest::from_static(&[0; 32])),
    ] {
        let (control, observed) = allocation();
        unsafe {
            (*control).weak_retain();
            (*control.cast::<Allocation>()).value.assume_init_mut().self_weak = crate::WeakComPtr::from_raw_owned(crate::NcSharedWeakRaw { control });
            (*control).weak_retain();
            RELEASE_OWNER_AFTER_PROMOTION.with(|release| release.set(true));
            let expected = if requested.iid == crate::IID_IUNKNOWN {
                crate::NC_E_ABI_VERSION
            } else {
                crate::NC_E_NOINTERFACE
            };
            assert_eq!(NcSharedLifetimeState::upgrade(control, &requested).unwrap_err(), expected);
            assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
            assert_eq!(observed.freed.load(Ordering::SeqCst), 0);
            assert_eq!((*control).strong_count.load(Ordering::Relaxed), 0);
            assert_eq!((*control).weak_count.load(Ordering::Relaxed), 1);
            assert_eq!(NcSharedLifetimeState::upgrade(control, &requested).unwrap(), None);
            NcSharedLifetimeState::weak_release(control);
        }
        assert_eq!(observed.freed.load(Ordering::SeqCst), 1);
    }
}
```

The test hook releases the published owner after acquisition and before
lookup. A rejected lookup then consumes the pending owner and starts
destruction. In the Lean trace the inner weak release occurs between
`.lookupFailed` and `.finishDestruction`. The last `.releaseWeak` models
the test dropping its external token.
-/

example : Trace 3 State.initial
    [.retainWeak, .retainWeak, .acquireForUpgrade, .releaseStrong, .lookupFailed,
      .releaseWeak, .finishDestruction, .releaseWeak]
    ⟨0, 0, 0, .destroyed⟩ := by
  refine .cons (.retainWeak (by decide) (by decide)) ?_
  refine .cons (.retainWeak (by decide) (by decide)) ?_
  refine .cons (.acquireForUpgrade (by decide) (by decide) (by decide)) ?_
  refine .cons (.releaseStrong (by decide)) ?_
  refine .cons (.lookupFailed (by decide)) ?_
  refine .cons (.releaseWeak (by decide) (by decide)) ?_
  refine .cons (.finishDestruction (by decide)) ?_
  exact .cons (.releaseWeak (by decide) (by decide)) (.nil _)

/-!
## The interval before releasing the implicit weak

After `destroy_value` returns and before `Self::weak_release` decrements,
the caller above still holds the implicit weak. A different thread with
an explicit weak may clone and drop a token during this interval. Start at
strong zero with one explicit weak, pass from weak count 2 to 3 to 2, then
take the implicit decrement to 1. The destructor return is a milestone
between actual counter operations. It leaves the first snapshot intact.
-/

example (limit : Nat) (room : 2 < limit) :
    let before : State := ⟨0, 0, 1, .destroying⟩
    let cloned : State := ⟨0, 0, 2, .destroying⟩
    let after : State := ⟨0, 0, 1, .destroyed⟩
    (before.strong, before.weak) = (0, 2) ∧
    Step limit before .retainWeak cloned ∧ cloned.weak = 3 ∧
    Step limit cloned .releaseWeak before ∧
    Step limit before .finishDestruction after ∧ (after.strong, after.weak) = (0, 1) := by
  exact ⟨rfl, .retainWeak (Or.inr (by decide)) room, rfl,
    .releaseWeak (by decide) (Or.inl rfl), .finishDestruction rfl, rfl⟩

/-!
## Dropping the last explicit weak in the destructor

The fixture's destructor drops the weak-to-self token and observes that the
allocation is still present before the destructor returns. In the next Lean
example the self token is the only explicit weak. The implicit weak alone
keeps the header count at one through that release.

```rust
impl<Weak> Drop for Value<Weak> {
    fn drop(&mut self) {
        if let Some(control) = self.self_weak.take() {
            drop(control);
            assert_eq!(self.observations.freed.load(Ordering::SeqCst), 0);
        }
        self.observations.destroyed.fetch_add(1, Ordering::SeqCst);
    }
}

/// Dropping the only explicit weak in the destructor leaves the implicit weak
/// to free storage after the destructor completes.
#[test]
fn final_strong_frees_after_destructor_releases_its_sole_weak() {
    let (control, observed) = allocation();
    // SAFETY: the sole strong owner keeps the initialized value live. Move
    // exactly one newly retained weak into it before consuming the strong owner.
    unsafe {
        (*control).weak_retain();
        (*control.cast::<Allocation>()).value.assume_init_mut().self_weak = crate::WeakComPtr::from_raw_owned(crate::NcSharedWeakRaw { control });
        assert_eq!((*control).weak_count.load(Ordering::Relaxed), 2);
        assert_eq!(nc_shared_release(control.cast()), 0);
    }
    // The independent observers survive the allocation. Value::drop checked
    // that dropping the only explicit weak did not free the header early.
    assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
    assert_eq!(observed.freed.load(Ordering::SeqCst), 1);
}
```
-/

/-- Dropping the last explicit weak token during value destruction does not free
storage before the implicit weak reference is released. -/
example : Trace 2 State.initial [.retainWeak, .releaseStrong, .releaseWeak]
    ⟨0, 0, 0, .destroying⟩ := by
  exact .cons (.retainWeak (by decide) (by decide))
    (.cons (.releaseStrong (by decide)) (.cons (.releaseWeak (by decide) (by decide)) (.nil _)))

/-!
## Selecting an interface on an expired weak token

`WeakComPtr::query` checks the requested identity through metadata retained
by the source weak. Its successful `weak_retain` maps to `Step.retainWeak`
even at strong zero. The returned token holds the same control address and
one separate count. The source and selected types can both observe expiration.
The existing core allocation provides both interfaces for this test.

```rust
fn expired_query_retains_a_second_weak_owner() {
    let (control, observed) = allocation();
    // SAFETY: the initialized shared fixture has one strong owner. Retain and
    // adopt one explicit weak before consuming that strong owner.
    let source = unsafe {
        (*control).weak_retain();
        let source = crate::WeakComPtr::<IUnknown>::from_raw_owned(crate::NcSharedWeakRaw { control }).unwrap();
        nc_shared_release(control.cast());
        source
    };
    assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
    assert_eq!(observed.freed.load(Ordering::SeqCst), 0);
    // SAFETY: source retains the genuine shared header through both loads.
    assert_eq!(unsafe { (*control).strong_count.load(Ordering::Relaxed) }, 0);
    assert_eq!(unsafe { (*control).weak_count.load(Ordering::Relaxed) }, 1);

    // Delay automatic drop until the additional count is confirmed. If query
    // omitted its retain, a failed check can unwind with only source releasing.
    let selected = core::mem::ManuallyDrop::new(source.query::<AlternateInterface>().unwrap());
    assert!(source.same_object(&*selected));
    // SAFETY: source still anchors the header.
    assert_eq!(unsafe { (*control).strong_count.load(Ordering::Relaxed) }, 0);
    assert_eq!(unsafe { (*control).weak_count.load(Ordering::Relaxed) }, 2);
    drop(source);
    assert_eq!(observed.freed.load(Ordering::SeqCst), 0);
    // SAFETY: selected now holds the confirmed last explicit weak count.
    assert_eq!(unsafe { (*control).weak_count.load(Ordering::Relaxed) }, 1);
    assert!(selected.upgrade().unwrap().is_none());
    drop(core::mem::ManuallyDrop::into_inner(selected));
    assert_eq!(observed.freed.load(Ordering::SeqCst), 1);
}
```

The trace starts after the value is destroyed with one explicit weak
remaining. It retains a second and releases both in order. On the last
decrement the Rust test observes allocator-local deallocation.
-/

example : Trace 2 ⟨0, 0, 1, .destroyed⟩ [.retainWeak, .releaseWeak, .releaseWeak]
    ⟨0, 0, 0, .destroyed⟩ := by
  exact .cons (.retainWeak (Or.inr (by decide)) (by decide))
    (.cons (.releaseWeak (by decide) (Or.inl rfl))
      (.cons (.releaseWeak (by decide) (Or.inl rfl)) (.nil _)))

/-!
## Checking the count limit

The common header allows the final increment. In
`shared_retain_and_promotion_can_take_the_last_count`, a genuine allocation
has a live weak token for promotion. The test uses synthetic strong counts
under exclusive test control. It restores the real count before teardown.

```rust
header.strong_count.store(limit - 1, Ordering::Relaxed);

let acquired = match operation {
    "retain" => nc_shared_retain(control.cast()) != 0,
    _ => matches!(
        NcSharedLifetimeState::upgrade(control, &IUnknown::INTERFACE_ID),
        Ok(Some(pair)) if pair.is_present() && pair.object == control.cast()
    ),
};
let full = header.strong_count.load(Ordering::Relaxed);
let after_release = if acquired && full == limit {
    nc_shared_release(control.cast());
    Some(header.strong_count.load(Ordering::Relaxed))
} else {
    None
};
```

At limit two, ordinary retain and promotion can both reach strong two and
release the acquired owner back to strong one. Promotion holds a pending
count until exact lookup hands off the acquired owner.
-/

example :
    let before : State := ⟨1, 0, 1, .live⟩
    let full : State := ⟨2, 0, 1, .live⟩
    Step 2 before .retainStrong full ∧
      Trace 2 before [.acquireForUpgrade, .lookupSucceeded] full ∧
      Step 2 full .releaseStrong before ∧
      full.strong = 2 ∧ before.strong = 1 := by
  exact ⟨.retainStrong (by decide) (by decide),
    .cons (.acquireForUpgrade (by decide) (by decide) (by decide))
      (.cons (.lookupSucceeded (by decide)) (.nil _)),
    .releaseStrong (by decide), rfl, rfl⟩

/-!
The full-counter test checks weak clone and promotion in separate children.
The child exits with the sentinel if the operation returns or unwinds.
The parent requires the exhaustion diagnostic and checks for abort on Unix.

```rust
let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
    if promotion {
        drop(weak.upgrade());
    } else {
        drop(weak.clone());
    }
}));
std::process::exit(97);
```

`upgrade_at_capacity` excludes a successful Lean acquisition at the bound.
The Rust test below exercises the same `retain` arithmetic used by
`weak_retain`. Rust uses `isize::MAX`. The Lean example instantiates the bound
at two, with one explicit weak plus the implicit weak. The failed increment
leaves those counts unchanged. The real `weak_retain` entry treats exhaustion
as a fatal error.

```rust
#[test]
fn count_exhaustion_never_wraps_or_changes_the_counter() {
    let count = AtomicUsize::new(isize::MAX as usize);
    assert_eq!(retain(&count), None);
    assert_eq!(retain(&AtomicUsize::new(0)), None);
    assert_eq!(count.load(Ordering::Relaxed), isize::MAX as usize);
}
```
-/

example {s : State} : ¬ Step 2 ⟨1, 0, 1, .live⟩ .retainWeak s := by
  intro transition
  cases transition with
  | retainWeak _ room => exact (by decide : ¬ 2 < 2) room

end ComProof.Shared
