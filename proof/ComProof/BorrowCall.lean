import ComProof.Borrow

/-!
# Receiver reservations and live borrow sources

A call can borrow the receiver and a separate source. Each live edge has a
stable name until it ends. Immediate reservations determine the access still
available through an edge. Rust supplies the initial live roots, valid field
projections, compatible physical aliasing for separately borrowed roots, and lexical worker
joins. Separate shared handles may designate the same allocation.
The edge and invocation identifiers are proof data.
-/
namespace ComProof.Borrow.Call

structure View where
  place : Place
  object : Nat
  mode : Threading
  access : Access
  deriving BEq, DecidableEq, Repr

inductive Origin where
  | owner
  | reborrow (scope : Scope)
  | reservation (call : Nat)
  | argument (call : Nat)
  | implementationBorrow (call : Nat) (scope : Scope)
  /-- A result belongs to the Rust scope that invoked the method. -/
  | result (grant : ResultGrant) (delivery : ResultDelivery) (recipient : Option Nat := none)
  deriving BEq, DecidableEq, Repr

structure Edge where
  key : Nat
  view : View
  origin : Origin
  /-- A lifetime dependency may keep a reservation alive without borrowing its value. -/
  depends : List (Nat × Option Access)
  deriving BEq, DecidableEq, Repr

structure Frame where
  edges : List Edge
  next : Nat
  /-- Invocations are issued once, including calls that return without a result. -/
  issued : List Nat := []
  /-- Invocations that returned a present borrow, including completed inner calls. -/
  delivered : List Nat := []
  deriving BEq, DecidableEq, Repr, Inhabited

def Frame.find (f : Frame) (key : Nat) : Option Edge := f.edges.find? (·.key == key)

private theorem Frame.find_key {f : Frame} {edge : Edge} (found : f.find key = some edge) : edge.key = key :=
  beq_iff_eq.mp (List.find?_some (p := fun edge : Edge => edge.key == key) found)

/-- Receiver and argument reservations, local reborrows, and results held
privately by a Rust implementation belong to that invocation. -/
def Edge.implementationCall (edge : Edge) : Option Nat :=
  match edge.origin with
  | .argument id | .reservation id | .implementationBorrow id _ => some id
  | .result _ _ recipient => recipient
  | .owner | .reborrow _ => none

/-- Owner roots denote available borrow sources supplied by the example. Borrow and
result edges belong to the Rust scope that received them. -/
def Edge.visibleTo (actor : Option Nat) (edge : Edge) : Bool :=
  match edge.origin with
  | .owner => true
  | _ => edge.implementationCall == actor

/-- A reborrow taken by an implementation belongs to that invocation. -/
private def borrowOrigin (actor : Option Nat) (scope : Scope) : Origin :=
  match actor with
  | some id => .implementationBorrow id scope
  | none => .reborrow scope

private def Edge.uses (edge : Edge) (key : Nat) : List Access :=
  edge.depends.filterMap fun (parent, access) => if parent == key then access else none

/-- The actual access reservations on a source. Lifetime-only dependencies
are still visible to `hasDependent`. -/
def Frame.uses (f : Frame) (key : Nat) : List Access := f.edges.flatMap (·.uses key)

def Frame.hasDependent (f : Frame) (key : Nat) : Bool :=
  f.edges.any fun e => e.depends.any fun dep => dep.1 == key

/-- Exclusive reservations suspend all source access. Readers still permit
shared access. Empty reservation lists use the original access. -/
def accessAfterUses (original : Access) (uses : List Access) : Option Access :=
  if uses.any (· == .exclusive) then none
  else if uses.isEmpty then some original
  else some .shared

/-- Direct reservations consist of a sole writer or any number of readers. -/
def ValidUses (uses : List Access) : Prop :=
  uses = [.exclusive] ∨ ∀ a ∈ uses, a = .shared

/-- Every borrow source in the frame follows the same reservation rule. -/
def Frame.validReservations (f : Frame) : Prop := ∀ key, ValidUses (f.uses key)

def permitsAccess (held taken : Access) : Bool := taken == .shared || held == .exclusive

def Frame.available (f : Frame) (edge : Edge) (taken : Access) : Bool :=
  (accessAfterUses edge.view.access (f.uses edge.key)).any (permitsAccess · taken)

/-- Install an edge after its source access has been checked. -/
private def Frame.install (f : Frame) (view : View) (origin : Origin) (dependencies : List (Nat × Option Access)) : Frame :=
  { f with next := f.next + 1, edges := ⟨f.next, view, origin, dependencies⟩ :: f.edges }

/-- The shared-only nonempty case has the same remaining access as the
reader branch of the single-tree model. -/
theorem accessAfterUses_readers {original : Access} {a : Access} {uses : List Access}
    (readers : ∀ reader ∈ a :: uses, reader = .shared) :
    accessAfterUses original (a :: uses) = some .shared := by
  have noWriter : (a :: uses).any (· == .exclusive) = false := List.any_eq_false.mpr fun reader member => by
    simp [readers reader member]
  simp [accessAfterUses, noWriter]

private theorem exclusive_available {original : Access} {uses : List Access}
    (allowed : (accessAfterUses original uses).any (permitsAccess · .exclusive) = true) :
    uses = [] ∧ original = .exclusive := by
  cases uses with
  | nil => cases original <;> simp_all [accessAfterUses, permitsAccess, Option.any]
  | cons a uses =>
    unfold accessAfterUses at allowed
    split at allowed <;> simp [permitsAccess, Option.any] at allowed

private theorem ValidUses.prepend {original taken : Access}
    (valid : ValidUses uses)
    (allowed : (accessAfterUses original uses).any (permitsAccess · taken) = true) :
    ValidUses (taken :: uses) := by
  cases taken with
  | exclusive => exact .inl (by rw [(exclusive_available allowed).1])
  | shared =>
    rcases valid with writer | readers
    · simp [writer, accessAfterUses, Option.any] at allowed
    · exact .inr (by simpa using readers)

private theorem ValidUses.sublist (valid : ValidUses uses) (subset : List.Sublist remaining uses) :
    ValidUses remaining := by
  rcases valid with writer | readers
  · subst uses
    cases remaining with
    | nil => exact .inr (by simp)
    | cons a remaining =>
      have same : a = .exclusive := by simpa using subset.subset List.mem_cons_self
      have empty : remaining = [] := by
        have length := subset.length_le
        simp at length
        exact length
      exact .inl (by simp [same, empty])
  · exact .inr (fun a member => readers a (subset.subset member))

private theorem Frame.install_preserves {f : Frame} {source : Edge}
    (valid : f.validReservations) (allowed : f.available source taken = true)
    (single : ∀ key, (Edge.mk f.next view origin dependencies).uses key =
      if key = source.key then [taken] else []) :
    (f.install view origin dependencies).validReservations := by
  intro key
  simp only [Frame.install, Frame.uses, List.flatMap_cons, single]
  split
  · rename_i same
    subst key
    exact (valid source.key).prepend allowed
  · exact valid key

private theorem Frame.install_borrow_preserves {f : Frame} {source : Edge}
    (valid : f.validReservations) (allowed : f.available source taken = true) :
    (f.install view origin [(source.key, some taken)]).validReservations := by
  apply Frame.install_preserves valid allowed
  intro key
  by_cases same : key = source.key <;> simp [Edge.uses, same, Ne.symm]

private theorem guard_passed {condition : Bool} {next : Option α}
    (step : (do guard condition; next) = some after) :
    condition = true ∧ next = some after := by
  cases condition with
  | false =>
    change (none : Option α) = some after at step
    contradiction
  | true => exact ⟨rfl, by simpa [guard, Option.bind_eq_bind] using step⟩

/-- A scope ends only when every dependent edge, including a joined worker, has ended. -/
def Frame.finish (f : Frame) (key : Nat) (origin : Origin) : Option Frame := do
  let edge ← f.find key
  guard (edge.origin == origin && !f.hasDependent key)
  return { f with edges := f.edges.filter (·.key != key) }

theorem finish_needs_no_dependents (done : Frame.finish f key origin = some after) :
    f.hasDependent key = false := by
  unfold Frame.finish at done
  cases h : f.find key <;> simp [h, Option.bind_eq_bind] at done
  cases dependent : f.hasDependent key
  · rfl
  · simp [dependent, guard] at done
    contradiction

private theorem uses_filter_sublist (edges : List Edge) (keep : Edge → Bool) (key : Nat) :
    List.Sublist ((edges.filter keep).flatMap (·.uses key)) (edges.flatMap (·.uses key)) := by
  induction edges with
  | nil => exact .slnil
  | cons edge rest ih =>
    by_cases kept : keep edge
    · simp only [List.filter_cons, kept, if_true, List.flatMap_cons]
      exact (List.Sublist.refl _).append ih
    · simp only [List.filter_cons, kept, if_false, List.flatMap_cons]
      exact ih.trans (List.sublist_append_right _ _)

/-- Ending a leaf removes some immediate reservations and cannot create one. -/
theorem Frame.finish_preserves (done : Frame.finish f key origin = some after)
    (valid : f.validReservations) : after.validReservations := by
  unfold Frame.finish at done
  cases found : f.find key with
  | none => simp [found, Option.bind_eq_bind] at done
  | some edge =>
    simp only [found, Option.bind_eq_bind, Option.some_bind] at done
    have same := Option.some.inj (guard_passed done).2
    subst after
    exact fun parent => (valid parent).sublist (uses_filter_sublist _ _ parent)

/-- Reborrow a borrow source visible to the acting Rust scope, checking access and
signed worker permissions. -/
def Frame.reborrow (f : Frame) (key : Nat) (scope : Scope) (taken : Access) (actor : Option Nat := none) : Option Frame := do
  let source ← f.find key
  guard (source.visibleTo actor && f.available source taken && (scope != .worker || canSend source.view.mode taken))
  return f.install { source.view with access := taken } (borrowOrigin actor scope) [(key, some taken)]

/-- A successful reborrow preserves the reader/writer rule on each source. -/
theorem Frame.reborrow_preserves {f : Frame}
    (step : f.reborrow key scope taken actor = some after) (valid : f.validReservations) :
    after.validReservations := by
  unfold Frame.reborrow at step
  cases found : f.find key with
  | none => simp [found, Option.bind_eq_bind] at step
  | some source =>
    simp only [found, Option.bind_eq_bind, Option.some_bind] at step
    obtain ⟨allowed, done⟩ := guard_passed step
    simp only [Bool.and_eq_true] at allowed
    have same := Option.some.inj done
    subst after
    rw [← Frame.find_key found]
    exact Frame.install_borrow_preserves valid allowed.1.2

/-- Caller and implementation agree on this invocation, source edge, exact result
grant and actual source access. The selected source can be a sibling or a
separate owner. For a field, its value at the precise source is a native
premise; replacing the object at that place invalidates the grant. -/
structure Selection where
  receiver : Nat
  borrowSource : Nat
  taken : Access
  grant : ResultGrant
  delivery : ResultDelivery
  /-- Source edges of the borrowed interface arguments, in signature order. -/
  arguments : List (Option Nat) := []
  deriving BEq, DecidableEq, Repr

/-- Borrowed interface parameter of a generated method. A present argument supplies
the interface declared by the signature; this model checks access and duration. -/
structure Parameter where
  access : Access
  optional : Bool := false

structure Context where
  results : CheckedResults
  selected : Nat → Option Selection
  parameters : SlotId → List Parameter := fun _ => []
  /-- Selected field at this particular live source. Same-place reborrows
  additionally check the source's own object and signed permissions. -/
  fieldAt : Edge → Place → Option Nat

structure Call where
  selection : Selection
  reservation : Nat
  /-- (caller source, implementation reborrow) for each present argument. -/
  arguments : List (Nat × Nat) := []
  /-- The implementation running the invoking Rust code, or the top-level caller. -/
  invokedBy : Option Nat := none
  deriving BEq, DecidableEq, Repr

/-- Reserve access to each present argument's source for the duration of the call.
Rust moves a named by-value `ComMut` or accepts an explicit `arg.as_com_mut()`
reborrow. The frame describes the underlying borrow source in either case.
The new edges exclude conflicting uses of their sources. Absent optional arguments
create no edge. Mismatched arity, missing required arguments, and alias conflicts
leave the caller's original immutable frame available. -/
private def reserveArguments (actor : Option Nat) (call : Nat) (frame : Frame) :
    List Parameter → List (Option Nat) → Option (List (Nat × Nat) × Frame)
  | [], [] => some ([], frame)
  | param :: ps, none :: args => do
      guard param.optional
      reserveArguments actor call frame ps args
  | param :: ps, some key :: args => do
      let source ← frame.find key
      guard (source.visibleTo actor && frame.available source param.access)
      let reserved := frame.install { source.view with access := param.access } (.argument call) [(key, some param.access)]
      let (rest, after) ← reserveArguments actor call reserved ps args
      return ((key, frame.next) :: rest, after)
  | _, _ => none

private theorem reserveArguments_preserves
    (step : reserveArguments actor call f parameters sources = some (reserved, after))
    (valid : f.validReservations) : after.validReservations := by
  induction parameters generalizing f sources reserved after with
  | nil =>
    cases sources with
    | nil =>
      simp only [reserveArguments, Option.some.injEq, Prod.mk.injEq] at step
      exact step.2 ▸ valid
    | cons => simp [reserveArguments] at step
  | cons param ps ih =>
    cases sources with
    | nil => simp [reserveArguments] at step
    | cons selection sources =>
      cases selection with
      | none =>
        simp only [reserveArguments, Option.bind_eq_bind] at step
        exact ih (guard_passed step).2 valid
      | some key =>
        simp only [reserveArguments, Option.bind_eq_bind] at step
        obtain ⟨source, found, step⟩ := Option.bind_eq_some.mp step
        obtain ⟨allowed, step⟩ := guard_passed step
        simp only [Bool.and_eq_true] at allowed
        obtain ⟨⟨_, _⟩, tail, done⟩ := Option.bind_eq_some.mp step
        obtain rfl := (Prod.mk.inj (Option.some.inj done)).2
        have nextValid := Frame.install_borrow_preserves (view := { source.view with access := param.access })
          (origin := .argument call) valid allowed.2
        exact ih tail (by simpa only [Frame.find_key found] using nextValid)

/-- The execution rule supplies the invoking scope. Parameter reservation uses
the same scope for every source and issues a fresh invocation only on success. -/
private def beginCallFrom (actor : Option Nat) (context : Context) (f : Frame) (call : Nat) : Option (Call × Frame) := do
  let selected ← context.selected call
  let g := selected.grant
  let receiver ← f.find selected.receiver
  guard (context.results.invokedSlot call == some g.slot &&
    context.results.select g selected.delivery == some g.borrowCase &&
    !f.issued.contains call && call == g.invocation && receiver.visibleTo actor && receiver.view.place == g.receiver &&
    receiver.view.object == g.receiverObject && receiver.view.mode == g.receiverMode &&
    f.available receiver g.receiverAccess)
  let next := f.install { receiver.view with access := g.receiverAccess } (.reservation call)
    [(receiver.key, some g.receiverAccess)]
  let (arguments, after) ← reserveArguments actor call next (context.parameters g.slot) selected.arguments
  return (⟨selected, f.next, arguments, actor⟩, { after with issued := call :: f.issued })

/-- Entry from the top-level Rust caller, which holds no implementation's private edges. -/
def beginCall (context : Context) (f : Frame) (call : Nat) := beginCallFrom none context f call

private theorem beginCallFrom_preserves
    (step : beginCallFrom actor context f invocation = some (call, after))
    (valid : f.validReservations) : after.validReservations := by
  simp only [beginCallFrom, Option.bind_eq_bind] at step
  obtain ⟨_, _, step⟩ := Option.bind_eq_some.mp step
  obtain ⟨receiver, _, step⟩ := Option.bind_eq_some.mp step
  obtain ⟨allowed, step⟩ := guard_passed step
  simp only [Bool.and_eq_true] at allowed
  obtain ⟨⟨_, _⟩, arguments, done⟩ := Option.bind_eq_some.mp step
  obtain rfl := (Prod.mk.inj (Option.some.inj done)).2
  have reserved := reserveArguments_preserves arguments (Frame.install_borrow_preserves valid allowed.2)
  exact reserved

private def resultSource (f : Frame) (call : Call) (reserved : Edge) : Option Edge :=
  let s := call.selection
  if s.receiver == s.borrowSource then some reserved
  else f.find ((call.arguments.lookup s.borrowSource).getD s.borrowSource)

/-- The result borrows the actual implementation borrow source and keeps the caller reservation alive.
If they are the same original edge, project through the reservation exactly once. -/
def installResult (context : Context) (call : Call) (f : Frame) : Option Frame := do
  let s := call.selection
  let g := s.grant
  guard (context.selected g.invocation == some s && !f.delivered.contains g.invocation)
  let reserved ← f.find call.reservation
  guard (reserved.origin == .reservation g.invocation)
  let source ← resultSource f call reserved
  -- A signed grant also needs the source in the supplying implementation's scope.
  guard (source.visibleTo (some g.invocation) && source.view.access == g.borrowSourceAccess && source.view.mode == g.borrowSourceMode &&
    f.available source s.taken && permitsAccess s.taken g.access)
  guard (if source.view.place == g.borrowSource then
      source.view.object == g.borrowSourceObject &&
        (!g.mode.send || source.view.mode.send) && (!g.mode.sync || source.view.mode.sync)
    else source.view.place.rootId == g.borrowSource.rootId &&
      source.view.place.fields.isPrefixOf g.borrowSource.fields &&
      context.fieldAt source g.borrowSource == some g.borrowSourceObject)
  let deps := if s.receiver == s.borrowSource then [(reserved.key, some s.taken)]
    else [(reserved.key, none), (source.key, some s.taken)]
  let result := f.install ⟨g.borrowSource, g.borrowSourceObject, g.mode, g.access⟩ (.result g s.delivery call.invokedBy) deps
  return { result with delivered := g.invocation :: f.delivered }

/-- The supplier guarantees the invocation's exact signed pair and declared
slot. A dependent native reader can only provide through that actual source. -/
structure Deliver (context : Context) (call : Call) (before after : Frame) : Prop where
  signed : context.results.MatchesGrant call.selection.grant call.selection.delivery
  step : installResult context call before = some after

private theorem installResult_preserves (step : installResult context call f = some after)
    (valid : f.validReservations) : after.validReservations := by
  simp only [installResult, Option.bind_eq_bind] at step
  obtain ⟨_, step⟩ := guard_passed step
  obtain ⟨receiver, _, step⟩ := Option.bind_eq_some.mp step
  obtain ⟨_, step⟩ := guard_passed step
  obtain ⟨source, selected, step⟩ := Option.bind_eq_some.mp step
  obtain ⟨allowed, step⟩ := guard_passed step
  simp only [Bool.and_eq_true] at allowed
  obtain ⟨_, done⟩ := guard_passed step
  obtain rfl := Option.some.inj done
  apply Frame.install_preserves valid allowed.1.2
  intro key
  by_cases sameSource : call.selection.receiver == call.selection.borrowSource
  · have same : receiver = source := Option.some.inj (by simpa only [resultSource, sameSource, if_true] using selected)
    subst source
    by_cases sameKey : key = receiver.key <;> simp [sameSource, Edge.uses, sameKey, Ne.symm]
  · by_cases sameKey : key = source.key <;> simp [sameSource, Edge.uses, sameKey, Ne.symm]

/-- A delivered result adds one checked access dependency. Its separate
receiver dependency, when present, only keeps the receiver live. -/
theorem Deliver.preserves_reservations (delivery : Deliver context call before after)
    (valid : before.validReservations) : after.validReservations :=
  installResult_preserves delivery.step valid

/-- Owner move/drop and callback return use the same leaf rule with their
own origin; a result or its worker prevents either dependency from ending. -/
abbrev moveOwner (f : Frame) (key : Nat) := f.finish key .owner
/-- A method's borrowed parameters end on native return. Any outstanding
implementation reborrow must finish first. An ordinary result still borrows
its receiver after native return, independently of those parameters. -/
def releaseArguments (f : Frame) (call : Call) : Option Frame :=
  call.arguments.foldlM (fun frame arg => frame.finish arg.2 (.argument call.selection.grant.invocation)) f

def endReceiver (f : Frame) (call : Call) : Option Frame :=
  f.finish call.reservation (.reservation call.selection.grant.invocation)

/-- Release the invocation's parameters and receiver, then check that its own
Rust result borrows and reborrows have ended. The caller retains its live edges. -/
def returnFrom (f : Frame) (call : Call) : Option Frame := do
  let released ← endReceiver (← releaseArguments f call) call
  guard (!(released.edges.any fun edge => edge.implementationCall == some call.selection.grant.invocation))
  return released

/-- End an ordinary result at its last use and release the receiver it borrowed.
The first dependency installed for every result is its invocation's receiver. -/
def endOrdinary (f : Frame) (key : Nat) (actor : Option Nat := none) : Option Frame := do
  let edge ← f.find key
  let .result grant .ordinary recipient := edge.origin | none
  guard (recipient == actor)
  let (receiver, _) :: _ := edge.depends | none
  let closed ← f.finish key edge.origin
  closed.finish receiver (.reservation grant.invocation)

private theorem releaseArguments_preserves (step : releaseArguments f call = some after)
    (valid : f.validReservations) : after.validReservations := by
  simp only [releaseArguments] at step
  generalize call.arguments = arguments at step
  induction arguments generalizing f with
  | nil => simpa using Option.some.inj step ▸ valid
  | cons argument arguments ih =>
    simp only [List.foldlM_cons, Option.bind_eq_bind] at step
    obtain ⟨next, finished, rest⟩ := Option.bind_eq_some.mp step
    exact ih (Frame.finish_preserves finished valid) rest

private theorem returnFrom_preserves (step : returnFrom f call = some after)
    (valid : f.validReservations) : after.validReservations := by
  simp only [returnFrom, endReceiver, Option.bind_eq_bind] at step
  obtain ⟨_, arguments, step⟩ := Option.bind_eq_some.mp step
  obtain ⟨_, receiver, step⟩ := Option.bind_eq_some.mp step
  obtain rfl := Option.some.inj (guard_passed step).2
  exact Frame.finish_preserves receiver (releaseArguments_preserves arguments valid)

private theorem endOrdinary_preserves (step : endOrdinary f key actor = some after)
    (valid : f.validReservations) : after.validReservations := by
  simp only [endOrdinary, Option.bind_eq_bind] at step
  obtain ⟨edge, _, step⟩ := Option.bind_eq_some.mp step
  split at step <;> try contradiction
  obtain ⟨_, step⟩ := guard_passed step
  split at step <;> try contradiction
  obtain ⟨_, finished, receiver⟩ := Option.bind_eq_some.mp step
  exact Frame.finish_preserves receiver (Frame.finish_preserves finished valid)

/-- Non-borrowing alternatives of a borrow getter. A successful absence needs
its own case. A tagged error needs a fallible root even if its code is zero.
Neither causes an ordinary method to return a separate native status. -/
def Call.admitsEmpty (call : Call) (context : Context) (event : Wire.Delivery Unit) : Bool :=
  (context.results.slots call.selection.grant.slot).any fun slot =>
    slot.returns.admits event && match event with
      | .value () => slot.permitsAbsence
      | .error _ => true

/-- Native refusal has no ABI delivery. Only an explicitly fallible scoped
method lets its Rust caller continue normally after such a refusal. -/
def Call.canContinue (call : Call) (context : Context) : Wire.NativeStatus → Bool
  | .success => true
  | .failure _ => (context.results.slots call.selection.grant.slot).any (·.returns == .fallible)

/-- The event list counts ABI deliveries. A value includes optional absence.
Only a present pair creates a new live edge in the frame. -/
abbrev CallbackEvent := Wire.Delivery (Option Wire.PresentPair)

/-- A delivered error completes the ABI callback without calling the user. -/
def runsUser : CallbackEvent → Bool
  | .value _ => true
  | .error _ => false

mutual
/-- Rust statements run under the authority of the acting scope. A native
implementation acts as its own invocation, and a callback acts for the Rust
code that invoked the method. Both may use their own private edges. -/
inductive RustSteps (context : Context) : Option Nat → Frame → Frame → Prop where
  | done : RustSteps context actor f f
  | reborrow (step : f.reborrow key scope access actor = some next) (rest : RustSteps context actor next last) :
      RustSteps context actor f last
  | finish (step : f.finish key (borrowOrigin actor scope) = some next) (rest : RustSteps context actor next last) :
      RustSteps context actor f last
  /-- The getter's result survives native return until its last use. -/
  | ordinaryPresent (began : beginCallFrom actor context f invocation = some (call, reserved))
      (ordinary : call.selection.delivery = .ordinary)
      (entered : Deliver context call reserved live)
      (returned : releaseArguments live call = some ready)
      (rest : RustSteps context actor ready last) : RustSteps context actor f last
  | endOrdinary (ended : ComProof.Borrow.Call.endOrdinary f key actor = some next)
      (rest : RustSteps context actor next last) : RustSteps context actor f last
  | ordinaryEmpty (began : beginCallFrom actor context f invocation = some (call, reserved))
      (ordinary : call.selection.delivery = .ordinary)
      (empty : call.admitsEmpty context event = true)
      (ended : returnFrom reserved call = some next) (rest : RustSteps context actor next last) :
      RustSteps context actor f last
  | nested (began : beginCallFrom actor context f invocation = some (call, reserved))
      (returned : NormalReturn context [] call reserved events status next)
      (continues : call.canContinue context status = true) (rest : RustSteps context actor next last) :
      RustSteps context actor f last

/-- A forwarding implementation captures its own continuation when starting the
inner call. Each pending continuation receives the inner callback's exact pair
through its live result edge. Only the final recipient runs the user body. -/
inductive Resume (context : Context) : List Call → Call → Nat → Frame → Frame → Prop where
  | user (body : RustSteps context call.invokedBy f after) : Resume context [] call key f after
  | give (source : outer.selection.borrowSource = key) (samePair : outer.selection.grant.pair = inner.selection.grant.pair)
      (entered : Deliver context outer f live) (callback : Resume context rest outer f.next live busy)
      (closed : busy.finish f.next (.result outer.selection.grant .callback outer.invokedBy) = some after) :
      Resume context (outer :: rest) inner key f after

/-- A scoped method may refuse natively with zero deliveries. Native success
delivers exactly once. A tagged error skips the user closure. A value,
including absence, runs the user closure before implementation cleanup. On delegation, the
inner callback and method finish before the outer method can return. -/
inductive NormalReturn (context : Context) : List Call → Call → Frame → List CallbackEvent → Wire.NativeStatus → Frame → Prop where
  | refuse (callbackSlot : call.selection.delivery = .callback)
      (body : RustSteps context (some call.selection.grant.invocation) f joined)
      (unused : call.selection.grant.invocation ∉ joined.delivered)
      (ended : returnFrom joined call = some after) :
      NormalReturn context pending call f [] (.failure code) after
  | application (declared : call.admitsEmpty context (.error code) = true)
      (callbackSlot : call.selection.delivery = .callback)
      (beforeDelivery : RustSteps context (some call.selection.grant.invocation) f prepared)
      (unused : call.selection.grant.invocation ∉ prepared.delivered)
      (afterDelivery : RustSteps context (some call.selection.grant.invocation) prepared joined)
      (ended : returnFrom joined call = some after) :
      NormalReturn context [] call f [.error code] .success after
  | absent (optional : call.admitsEmpty context (.value ()) = true)
      (callbackSlot : call.selection.delivery = .callback)
      (beforeDelivery : RustSteps context (some call.selection.grant.invocation) f prepared)
      (unused : call.selection.grant.invocation ∉ prepared.delivered)
      (callback : RustSteps context call.invokedBy prepared finished)
      (afterDelivery : RustSteps context (some call.selection.grant.invocation) finished joined)
      (ended : returnFrom joined call = some after) :
      NormalReturn context [] call f [.value none] .success after
  | present (callbackSlot : call.selection.delivery = .callback)
      (beforeDelivery : RustSteps context (some call.selection.grant.invocation) f prepared)
      (entered : Deliver context call prepared running)
      (callback : Resume context pending call prepared.next running busy)
      (closed : busy.finish prepared.next (.result call.selection.grant .callback call.invokedBy) = some finished)
      (afterDelivery : RustSteps context (some call.selection.grant.invocation) finished joined)
      (ended : returnFrom joined call = some after) :
      NormalReturn context pending call f [.value (some call.selection.grant.pair)] .success after
  | forward (callbackSlot : call.selection.delivery = .callback)
      (beforeCall : RustSteps context (some call.selection.grant.invocation) f prepared)
      (began : beginCallFrom (some call.selection.grant.invocation) context prepared invocation = some (inner, reserved))
      (returned : NormalReturn context (call :: pending) inner reserved [.value (some inner.selection.grant.pair)] .success next)
      (afterCall : RustSteps context (some call.selection.grant.invocation) next joined)
      (ended : returnFrom joined call = some after) :
      NormalReturn context pending call f [.value (some call.selection.grant.pair)] .success after
end

/-- A native return preserves immediate reservation validity through Rust
steps, result forwarding and callback completion. The three traces are proved
together because they can execute inside each other. -/
theorem NormalReturn.preserves_reservations
    (returned : NormalReturn context pending call before events status after) :
    before.validReservations → after.validReservations :=
  NormalReturn.rec
    (motive_1 := fun _ f after _ => f.validReservations → after.validReservations)
    (motive_2 := fun _ _ _ f after _ => f.validReservations → after.validReservations)
    (motive_3 := fun _ _ f _ _ after _ => f.validReservations → after.validReservations)
    (done := fun valid => valid)
    (reborrow := fun step _ rest valid => rest (Frame.reborrow_preserves step valid))
    (finish := fun step _ rest valid => rest (Frame.finish_preserves step valid))
    (ordinaryPresent := fun began _ entered released _ rest valid =>
      rest (releaseArguments_preserves released (entered.preserves_reservations (beginCallFrom_preserves began valid))))
    (endOrdinary := fun ended _ rest valid => rest (endOrdinary_preserves ended valid))
    (ordinaryEmpty := fun began _ _ ended _ rest valid =>
      rest (returnFrom_preserves ended (beginCallFrom_preserves began valid)))
    (nested := fun began _ _ _ run rest valid => rest (run (beginCallFrom_preserves began valid)))
    (user := fun _ run => run)
    (give := fun _ _ entered _ closed run valid =>
      Frame.finish_preserves closed (run (entered.preserves_reservations valid)))
    (refuse := fun _ _ _ ended run valid => returnFrom_preserves ended (run valid))
    (application := fun _ _ _ _ _ ended prepare run valid => returnFrom_preserves ended (run (prepare valid)))
    (absent := fun _ _ _ _ _ _ ended prepare callback run valid =>
      returnFrom_preserves ended (run (callback (prepare valid))))
    (present := fun _ _ entered _ closed _ ended prepare callback run valid =>
      let live := entered.preserves_reservations (prepare valid)
      let finished := Frame.finish_preserves closed (callback live)
      returnFrom_preserves ended (run finished))
    (forward := fun _ _ began _ _ ended prepare inner run valid =>
      let reserved := beginCallFrom_preserves began (prepare valid)
      returnFrom_preserves ended (run (inner reserved)))
    returned

/-- Forwarding preserves both pair words, even when another table has the same signed identity. -/
theorem Resume.forwarded_pair (ran : Resume context (outer :: pending) inner key before after) :
    outer.selection.grant.pair = inner.selection.grant.pair := by
  cases ran with
  | give _ samePair _ _ _ => exact samePair

/-- A completed generated call begins from its actual receiver in the same
world. This couples its callable declaration and the receipt used on return. -/
structure Completed (context : Context) (invocation : Nat) (before : Frame)
    (events : List CallbackEvent) (status : Wire.NativeStatus) (after : Frame) : Prop where
  execution : ∃ call reserved, beginCall context before invocation = some (call, reserved) ∧
    NormalReturn context [] call reserved events status after

/-- Beginning and completing a generated call preserves the reader/writer
rule on all live sources. -/
theorem Completed.preserves_reservations (completed : Completed context invocation before events status after)
    (valid : before.validReservations) : after.validReservations := by
  obtain ⟨_, _, began, returned⟩ := completed.execution
  exact returned.preserves_reservations (beginCallFrom_preserves began valid)

theorem normal_return_delivery (completed : NormalReturn context pending call f events status after) :
    match status with | .success => events.length = 1 | .failure _ => events = [] := by
  cases completed <;> rfl

theorem Completed.delivery (completed : Completed context invocation before events status after) :
    match status with | .success => events.length = 1 | .failure _ => events = [] := by
  obtain ⟨_, _, _, complete⟩ := completed.execution
  cases complete <;> rfl

/-- An ABI delivery that skips the user can only be a declared error.
Successful absence executes a user body under the invoking scope. -/
theorem NormalReturn.skips_user_iff (returned : NormalReturn context pending call before [event] status after) :
    runsUser event = false ↔ ∃ code, event = .error code ∧ status = .success ∧
      call.admitsEmpty context (.error code) = true := by
  cases returned with
  | application declared => simp [runsUser, declared]
  | present | forward | absent => simp [runsUser]

private def both : Threading := ⟨true, true⟩
private def root (key : Nat) (access : Access) : Edge :=
  ⟨key, ⟨Place.root key, key + 10, both, access⟩, .owner, []⟩
private def start : Frame := ⟨[root 0 .exclusive, root 1 .exclusive, root 2 .shared], 3, [], []⟩

private theorem start_valid : start.validReservations := by
  intro key
  exact .inr (by simp [start, root, Frame.uses, Edge.uses])

example : accessAfterUses .exclusive [] = some .exclusive ∧
    accessAfterUses .exclusive [.shared, .shared] = some .shared ∧
    accessAfterUses .exclusive [.exclusive] = none := ⟨rfl, rfl, rfl⟩

example : accessAfterUses .exclusive [.shared, .exclusive] = none ∧
    accessAfterUses .exclusive [.exclusive, .shared] = none ∧
    accessAfterUses .exclusive [.exclusive, .exclusive] = none := ⟨rfl, rfl, rfl⟩

example :
    let kept := start.install (root 0 .shared).view (.reborrow .ordinary) [(0, none)]
    kept.available (root 0 .exclusive) .exclusive = true ∧ (moveOwner kept 0).isNone := ⟨rfl, rfl⟩

example (completed : Completed context invocation start events status after) :
    after.validReservations :=
  completed.preserves_reservations start_valid

private def signature : Wire.Identity := ⟨4, 9⟩
private def make (call receiver borrowSource : Nat) (recvAccess take returned : Access)
    (target : View) (delivery : ResultDelivery) : Selection where
  receiver := receiver
  borrowSource := borrowSource
  taken := take
  delivery := delivery
  grant :=
    { invocation := call, slot := ⟨4, call⟩, receiver := Place.root receiver, receiverAccess := recvAccess
      receiverMode := both, receiverObject := receiver + 10, borrowSource := target.place, borrowSourceObject := target.object
      borrowSourceAccess := .exclusive, access := returned, mode := target.mode, identity := signature
      pair := ⟨target.object, 42⟩, borrowSourceMode := both, guard := target.place, tag := if delivery == .callback then some 1 else none }

/-- The harness's declaration and actual selected field agree on each invocation. -/
private def contextFor (s : Selection) (field : Nat) : Context where
  results :=
    { slots := fun _ => some (s.grant.borrowSlot s.delivery)
      granted := fun g d => g = s.grant ∧ d = s.delivery
      identityAt := fun _ => some s.grant.identity, invokedSlot := fun _ => some s.grant.slot }
  selected key := if key = s.grant.invocation then some s else none
  fieldAt _ _ := some field

private def opened (s : Selection) (f : Frame) : Option (Call × Frame) := do
  let c := { contextFor s s.grant.borrowSourceObject with
    parameters := fun _ => s.arguments.map fun _ => ⟨.exclusive, false⟩ }
  let (call, reserved) ← beginCall c f s.grant.invocation
  let delivered ← installResult c call reserved
  return (call, delivered)

private def staticRead : Selection := make 0 0 1 .exclusive .shared .shared (root 1 .exclusive).view .ordinary
private def relay (invocation borrowSource : Nat) (v : View) : Selection :=
  { make invocation 2 borrowSource .shared .exclusive .exclusive v .callback with arguments := [some borrowSource] }

/-- An ordinary mutable receiver reserves its own root and the independent
source. An unrelated owner can move, and the worker must join before the
result and its dependencies can end. The generated Rust control returns 123. -/
example : (do
    let (call, active) ← opened staticRead start
    guard ((moveOwner active 0).isNone && (moveOwner active 1).isNone && (moveOwner active 2).isSome)
    let worker ← active.reborrow 4 .worker .shared
    guard ((worker.finish 4 (.result staticRead.grant .ordinary)).isNone)
    let joined ← worker.finish 5 (.reborrow .worker)
    let released ← joined.finish 4 (.result staticRead.grant .ordinary)
    let ended ← returnFrom released call
    return (moveOwner ended 0).isSome) = some true := rfl

/-- A scoped implementation can provide an independent source while a worker holds its
mutable receiver. The result keeps the receiver alive. Only the worker takes
receiver access, so a second reader or writer cannot enter before it joins. -/
example : (do
    let s := make 0 0 1 .exclusive .shared .shared (root 1 .exclusive).view .callback
    let c := contextFor s s.grant.borrowSourceObject
    let (call, reserved) ← beginCall c start 0
    let working ← reserved.reborrow call.reservation .worker .exclusive (some 0)
    let live ← installResult c call working
    let joined ← live.finish 4 (.implementationBorrow 0 .worker)
    return (live.uses call.reservation == [.exclusive] &&
      (live.reborrow call.reservation .ordinary .shared (some 0)).isNone &&
      (live.reborrow call.reservation .ordinary .exclusive (some 0)).isNone &&
      (returnFrom joined call).isNone &&
      (joined.reborrow call.reservation .ordinary .shared (some 0)).isSome)) = some true := rfl

private def mutableChild : Selection := make 1 0 0 .exclusive .exclusive .exclusive
  ⟨(Place.root 0).descend [0], 51, both, .exclusive⟩ .ordinary

/-- An ordinary result, an enclosing callback result and its worker reborrow
are all valid borrow sources for the next relay. The Rust cases write 55, 61 and 73. -/
example : (do
    let (_, ordinary) ← opened mutableChild start
    let v := (← ordinary.find 4).view
    let (first, active) ← opened (relay 2 4 v) ordinary
    let (second, nested) ← opened (relay 3 7 v) active
    let worker ← nested.reborrow 10 .worker .exclusive
    let (_, third) ← opened (relay 4 11 v) worker
    return ((returnFrom third first).isNone && (returnFrom third second).isNone &&
      (third.finish 10 (.result second.selection.grant .callback)).isNone &&
      (third.find 14).map (·.view.object) == some 51)) = some true := rfl

private def guardField : View := ⟨(Place.root 1).descend [0], 42, both, .shared⟩
private def guardedRead : Selection := make 5 0 1 .shared .shared .shared guardField .callback

/-- An exclusive guard can take shared field access alongside a whole-guard
reader. Replacing the field object or asking for a conflicting writer fails. -/
example : (do
    let f ← start.reborrow 1 .worker .shared
    let c := contextFor guardedRead 42
    let (call, reserved) ← beginCall c f 5
    let result ← installResult c call reserved
    let writer := { guardedRead with taken := .exclusive }
    return ((installResult (contextFor guardedRead 43) call reserved).isNone &&
      (opened writer f).isNone && (installResult c call result).isNone &&
      (returnFrom result call).isNone && (result.find 5).map (·.view.object) == some 42)) = some true := rfl

/-- Omitted or repeated delivery cannot produce a trusted success; error after
delivery cannot produce a trusted refusal. -/
example : ¬ NormalReturn ctx [] call f [] .success after := by intro completed; cases completed
example : ¬ NormalReturn ctx [] call f [a, b] .success after := by intro completed; cases completed
example : ¬ NormalReturn ctx [] call f [a] (.failure code) after := by intro completed; cases completed

private def scopedCall : Call := ⟨guardedRead, 3, [], none⟩
private def scopedCtx := contextFor guardedRead 42
private def reserved : Frame := ((beginCall scopedCtx start 5).map Prod.snd).getD start

example : ∃ after, NormalReturn scopedCtx [] scopedCall reserved [.value (some guardedRead.grant.pair)] .success after := by
  exact ⟨_, .present rfl .done ⟨⟨rfl, ⟨rfl, rfl⟩, rfl, rfl, rfl⟩, rfl⟩ (.user .done) rfl .done rfl⟩

example : ∃ after, NormalReturn scopedCtx [] scopedCall reserved [.value none] .success after :=
  ⟨_, .absent rfl rfl .done (by decide) .done .done rfl⟩
example : ∃ after, NormalReturn scopedCtx [] scopedCall reserved [] (.failure 7) after :=
  ⟨_, .refuse rfl .done (by decide) rfl⟩

/-- A refusal on a plain callback has no normal Rust continuation. On successful
absence the callback may still run a worker on another captured owner. -/
example : scopedCall.canContinue scopedCtx (.failure 7) = false ∧
    scopedCall.admitsEmpty scopedCtx (.error 0) = false ∧
    ∃ after, Completed scopedCtx 5 start [.value none] .success after ∧
      after.edges = start.edges ∧ after.next = 5 ∧ after.delivered = [] := by
  exact ⟨rfl, rfl, _, ⟨scopedCall, reserved, rfl,
    .absent rfl rfl .done (by decide)
      (.reborrow (key := 2) (scope := .worker) (access := .shared) rfl
        (.finish (key := 4) (scope := .worker) rfl .done)) .done rfl⟩, rfl, rfl, rfl⟩

/-- IVisit.visit in the standard library fixture is inherited, fallible and
required. The grant uses the declaring base slot for both receiver views. -/
private def visit : Selection :=
  { guardedRead with
    borrowSource := 0, grant.tag := none, grant.slot := ⟨7, 0⟩,
    grant.borrowSource := (Place.root 0).descend [0], grant.borrowSourceAccess := .shared }
private def visitContext : Context :=
  { contextFor visit 42 with results.slots := fun slot =>
      if slot == visit.grant.slot then some (visit.grant.borrowSlot .callback .fallible) else none }
private def visitCall : Call := ⟨visit, 3, [], none⟩
private def visitReserved := ((beginCall visitContext start 5).map Prod.snd).get!

/-- A direct scoped success still needs its outer status-result declaration. -/
example : beginCall (contextFor visit 42) start 5 = none := rfl

/-- A required borrow reaches its user and releases its source after use.
No successful absence is admissible, even if a live grant exists. -/
example : visitCall.admitsEmpty visitContext (.value ()) = false ∧
    ∃ after, Completed visitContext 5 start [.value (some visit.grant.pair)] .success after ∧
      after.edges = start.edges ∧ after.delivered = [5] := by
  exact ⟨rfl, _, ⟨visitCall, visitReserved, rfl,
    .present rfl .done ⟨⟨rfl, ⟨rfl, rfl⟩, rfl, rfl, rfl⟩, rfl⟩
      (.user (.reborrow (key := 4) (scope := .ordinary) (access := .shared) rfl
        (.finish (key := 5) (scope := .ordinary) rfl .done))) rfl .done rfl⟩, rfl, rfl⟩

/-- The same method can deliver Err(NC_OK), a positive code or a negative
code without opening a result borrow. Refusal has zero deliveries. -/
example (code : Int32) :
    runsUser (.error code) = false ∧
    ∃ after, Completed visitContext 5 start [.error code] .success after ∧
      Completed visitContext 5 start [] (.failure 7) after ∧
      after.delivered = [] ∧ after.edges = start.edges := by
  exact ⟨rfl, _, ⟨visitCall, visitReserved, rfl, .application rfl rfl .done (by decide) .done rfl⟩,
    ⟨visitCall, visitReserved, rfl, .refuse rfl .done (by decide) rfl⟩, rfl, rfl⟩

example : (Call.mk staticRead 3 [] none).admitsEmpty (contextFor staticRead 11) (.error (-7)) = false := rfl

/-- Native refusal and absence still require the invoked declaring slot.
The absence arm needs no live implementation source or readable returned table. -/
example : ∀ events status after, ¬ Completed { scopedCtx with results := CheckedResults.empty } 5 start events status after := by
  rintro events status after ⟨_, _, began, _⟩
  cases began

example :
    let mismatched := { scopedCtx with results.invokedSlot := fun _ => some ⟨4, 99⟩ }
    let missing := { scopedCtx with results.slots := fun _ => none }
    let otherDecl := { (guardedRead.grant.borrowSlot .callback) with cases := .direct (.borrowed .exclusive both signature) }
    let wrongSlot := { scopedCtx with results.slots := fun _ => some otherDecl }
    beginCall mismatched start 5 = none ∧ beginCall missing start 5 = none ∧
      beginCall wrongSlot start 5 = none :=
  ⟨rfl, rfl, rfl⟩

example :
    let noPair := { scopedCtx with results.granted := fun _ _ => False, results.identityAt := fun _ => none }
    ∃ after, Completed noPair 5 start [.value none] .success after := by
  exact ⟨_, ⟨scopedCall, reserved, rfl, .absent rfl rfl .done (by decide) .done .done rfl⟩⟩

/-- The caller borrows two sibling fields, uses one as the receiver and passes
the other as the argument. The implementation provides that argument. -/
example :
    let owner := root 0 .exclusive
    let sibling (key object : Nat) := { (root key .shared) with
      view := ⟨owner.view.place.descend [key], object, both, .shared⟩
      origin := .reborrow .ordinary, depends := [(0, some .shared)] }
    let left := sibling 1 51
    let right := sibling 2 42
    let f := { start with edges := [owner, left, right] }
    let s := make 8 1 2 .shared .shared .shared right.view .callback
    let g := { s.grant with receiver := left.view.place, receiverObject := 51, borrowSourceAccess := .shared }
    let s := { s with grant := g, arguments := [some 2] }
    let context := { contextFor s g.borrowSourceObject with parameters := fun _ => [⟨.shared, false⟩] }
    (do
      let (call, reserved) ← beginCall context f 8
      let live ← installResult context call reserved
      let result ← live.find 5
      return (result.origin == .result g .callback && result.view.object == 42 &&
        (moveOwner live 0).isNone && (returnFrom live call).isNone &&
        (live.finish 2 (.reborrow .ordinary)).isNone)) = some true := rfl


/-- Rust: the implementation receives a mutable argument and provides its own
container. Inside the callback, an ordinary getter returns that container's
separately allocated child. No return value extends the mutable input borrow. -/
private def containerView : View := ⟨(Place.root 0).descend [0], 84, both, .shared⟩
private def inspectContainer : Selection :=
  { make 20 0 0 .shared .shared .shared containerView .callback with
    arguments := [some 1], grant.borrowSourceAccess := .shared, grant.slot := ⟨2, 20⟩ }

private def childView : View := ⟨containerView.place.descend [0], 42, both, .shared⟩
private def childOfContainer : Selection :=
  { make 21 5 5 .shared .shared .shared childView .ordinary with
    grant.receiver := containerView.place, grant.receiverObject := 84, grant.borrowSourceAccess := .shared,
    grant.tag := some 1, grant.identity := ⟨5, 10⟩, grant.pair := ⟨42, 43⟩ }

private def nestedContext : Context where
  selected n := if n == 20 then some inspectContainer else if n == 21 then some childOfContainer else none
  parameters slot := if slot == inspectContainer.grant.slot then [⟨.exclusive, false⟩] else []
  fieldAt edge place := if edge.view.place == containerView.place && place == childView.place then some 42
    else if edge.view.place == Place.root 0 && place == containerView.place then some 84 else none
  results := {
    slots := fun slot => if slot == inspectContainer.grant.slot then some (inspectContainer.grant.borrowSlot .callback)
      else if slot == childOfContainer.grant.slot then some (childOfContainer.grant.borrowSlot .ordinary .fallible) else none
    invokedSlot := fun n => if n == 20 then some inspectContainer.grant.slot else if n == 21 then some childOfContainer.grant.slot else none
    granted := fun g d => (g = inspectContainer.grant ∧ d = .callback) ∨ (g = childOfContainer.grant ∧ d = .ordinary)
    identityAt := fun table => if table == 42 then some signature else if table == 43 then some ⟨5, 10⟩ else none }

private def outerCall : Call := ⟨inspectContainer, 3, [(1, 4)], none⟩
private def innerCall : Call := ⟨childOfContainer, 6, [], none⟩
private def outerReserved := ((beginCall nestedContext start 20).map Prod.snd).get!
private def containerLive := (installResult nestedContext outerCall outerReserved).get!
private def innerReserved := ((beginCall nestedContext containerLive 21).map Prod.snd).get!
private def childLive := (installResult nestedContext innerCall innerReserved).get!

private theorem outerDelivered : Deliver nestedContext outerCall outerReserved containerLive :=
  ⟨⟨rfl, Or.inl ⟨rfl, rfl⟩, rfl, rfl, rfl⟩, rfl⟩
private theorem childDelivered : Deliver nestedContext innerCall innerReserved childLive :=
  ⟨⟨rfl, Or.inr ⟨rfl, rfl⟩, rfl, rfl, rfl⟩, rfl⟩

/-- An unrelated nested method receives only its receiver. The caller's result
remains in its own scope. The nested implementation cannot read that result. -/
example : (do
    let inner := make 27 2 2 .shared .shared .shared (root 2 .shared).view .callback
    let (call, reserved) ← beginCall (contextFor inner inner.grant.borrowSourceObject) containerLive 27
    guard ((returnFrom reserved call).isSome)
    return ((reserved.reborrow 5 .ordinary .shared).isSome &&
      (reserved.reborrow 5 .worker .shared (some 27)).isNone)) = some true := rfl

set_option maxHeartbeats 1000000 in
/-- A worker reads the ordinary child after the inner method returns. Its
outstanding reborrow prevents ending the child; the live child prevents
returning the outer callback. The caller can borrow the original borrow source again after final return. -/
example : ∃ after, Completed nestedContext 20 start [.value (some inspectContainer.grant.pair)] .success after ∧
    (after.reborrow 1 .ordinary .exclusive).isSome := by
  let joined := ((childLive.reborrow 7 .worker .shared).get!.finish 8 (.reborrow .worker)).get!
  have body : RustSteps nestedContext none containerLive (endOrdinary joined 7).get! := by
    exact .ordinaryPresent (invocation := 21) (call := innerCall) (reserved := innerReserved) rfl rfl childDelivered rfl
      (.reborrow (key := 7) (scope := .worker) (access := .shared) rfl
        (.finish (key := 8) (scope := .worker) rfl (.endOrdinary (key := 7) rfl .done)))
  exact ⟨_, ⟨outerCall, outerReserved, rfl, .present rfl .done outerDelivered (.user body) rfl .done rfl⟩, rfl⟩

example : (childLive.finish 5 (.result inspectContainer.grant .callback)).isNone ∧
    (endOrdinary (childLive.reborrow 7 .worker .shared).get! 7).isNone := ⟨rfl, rfl⟩

set_option maxHeartbeats 1000000 in
/-- Successful absence on an optional ordinary getter creates no child edge. -/
example : ∃ after, Completed nestedContext 20 start [.value (some inspectContainer.grant.pair)] .success after := by
  exact ⟨_, ⟨outerCall, outerReserved, rfl, .present rfl .done outerDelivered
    (.user (.ordinaryEmpty (invocation := 21) (call := innerCall) (reserved := innerReserved) (event := .value ()) rfl rfl rfl rfl .done))
    rfl .done rfl⟩⟩

/-- A nested getter with a separate receiver and no arguments cannot borrow
the outer implementation's private ComMut, even with the same signed pair. -/
private def hiddenArgument := make 23 2 4 .shared .shared .shared (root 1 .exclusive).view .ordinary
private def hiddenCall : Call := ⟨hiddenArgument, 6, [], none⟩
private def hiddenReserved := ((beginCall (contextFor hiddenArgument 11) containerLive 23).map Prod.snd).get!

example :
    (contextFor hiddenArgument 11).results.MatchesGrant hiddenArgument.grant .ordinary ∧
    ¬ ∃ f, Deliver (contextFor hiddenArgument 11) hiddenCall hiddenReserved f := by
  refine ⟨⟨rfl, ⟨rfl, rfl⟩, rfl, rfl, rfl⟩, ?_⟩
  rintro ⟨_, delivery⟩
  have refused : installResult (contextFor hiddenArgument 11) hiddenCall hiddenReserved = none := rfl
  have step := delivery.step
  rw [refused] at step
  contradiction

/-- Pre-established mutable argument reborrows are live through the whole
callback. The receiver's independent field grants no access to the argument. -/
example : (do
    let before ← start.reborrow 1 .ordinary .exclusive
    let s := { inspectContainer with arguments := [some 3] }
    let ctx := { nestedContext with selected := fun _ => some s }
    let (call, reserved) ← beginCall ctx before 20
    let live ← installResult ctx call reserved
    guard ((live.finish 3 (.reborrow .ordinary)).isNone && (live.reborrow 1 .ordinary .shared).isNone &&
      (live.reborrow 3 .ordinary .shared).isNone)
    let closed ← live.finish reserved.next (.result s.grant .callback)
    let after ← returnFrom closed call
    let resumed ← after.finish 3 (.reborrow .ordinary)
    return (resumed.reborrow 1 .ordinary .shared).isSome) = some true := rfl

example :
    let selectArgs (args : List (Option Nat)) (decl : List Parameter) : Context :=
      { nestedContext with selected := fun _ => some { inspectContainer with arguments := args }, parameters := fun _ => decl }
    (beginCall (selectArgs [] [⟨.exclusive, false⟩]) start 20).isNone ∧
    (beginCall (selectArgs [none] [⟨.exclusive, false⟩]) start 20).isNone ∧
    (beginCall (selectArgs [none] [⟨.exclusive, true⟩]) start 20).isSome ∧
    (beginCall (selectArgs [some 1, some 1] [⟨.exclusive, false⟩, ⟨.exclusive, false⟩]) start 20).isNone ∧
    (beginCall (selectArgs [some 1, some 1] [⟨.shared, false⟩, ⟨.shared, false⟩]) start 20).isSome :=
  ⟨rfl, rfl, rfl, rfl, rfl⟩

/-- An implementation may reborrow its mutable input twice for shared access.
Its own worker lives across the ABI delivery and joins before native return. -/
example :
    let s := { make 22 0 1 .shared .shared .shared (root 1 .exclusive).view .callback with arguments := [some 1] }
    let ctx := { contextFor s 11 with parameters := fun _ => [⟨.exclusive, true⟩] }
    ∃ after, Completed ctx 22 start [.value (some s.grant.pair)] .success after ∧
      (after.reborrow 1 .ordinary .exclusive).isSome := by
  dsimp only
  refine ⟨_, ⟨_, _, rfl, .present rfl (.reborrow (key := 4) (scope := .worker) (access := .shared) rfl .done)
    ⟨⟨rfl, ⟨rfl, rfl⟩, rfl, rfl, rfl⟩, rfl⟩ (.user .done) rfl (.finish (key := 5) (scope := .worker) rfl .done) rfl⟩, rfl⟩

/-- Both implementations implement the same scoped relay. The outer receives
source 1 as argument 4. It starts reader 5 before delegating. The inner
receives argument 7, then supplies result 8 to the outer continuation. -/
private def relayInput (id receiver borrowSource argument : Nat) : Selection :=
  { make id receiver borrowSource .shared .shared .shared (root 1 .shared).view .callback with
    arguments := [some argument], grant.slot := ⟨4, 30⟩, grant.borrowSourceAccess := .shared }

private def forwardOuter := relayInput 30 0 8 1
private def forwardInner := relayInput 31 2 4 4
private def forwardAgain := relayInput 32 2 4 4

private def relayContext : Context where
  selected id := [forwardOuter, forwardInner, forwardAgain].find? (fun s => s.grant.invocation == id)
  results := {
    slots := fun slot => if slot == forwardOuter.grant.slot then some (forwardOuter.grant.borrowSlot .callback .fallible) else none
    granted := fun g d => g ∈ [forwardOuter.grant, forwardInner.grant, forwardAgain.grant] ∧ d = .callback
    identityAt := fun t => if t == 42 then some signature else none
    invokedSlot := fun id => if [30, 31, 32].contains id then some forwardOuter.grant.slot else none }
  parameters _ := [⟨.shared, false⟩]
  fieldAt _ _ := none

private def forwardCall : Call := ⟨forwardOuter, 3, [(1, 4)], none⟩
private def receivingCall : Call := ⟨forwardInner, 6, [(4, 7)], some 30⟩
private def forwardReserved := ((beginCall relayContext start 30).map Prod.snd).get!
private def readerLive := (forwardReserved.reborrow 4 .worker .shared (some 30)).get!
private def receivingReserved := ((beginCallFrom (some 30) relayContext readerLive 31).map Prod.snd).get!
private def receivingLive := (installResult relayContext receivingCall receivingReserved).get!
private def forwardedLive := (installResult relayContext forwardCall receivingLive).get!

private theorem received : Deliver relayContext receivingCall receivingReserved receivingLive :=
  ⟨⟨rfl, ⟨by decide, rfl⟩, rfl, rfl, rfl⟩, rfl⟩
private theorem forwarded : Deliver relayContext forwardCall receivingLive forwardedLive :=
  ⟨⟨rfl, ⟨by decide, rfl⟩, rfl, rfl, rfl⟩, rfl⟩

/-- A fresh inner invocation explicitly borrows the private outer argument.
The ultimate caller reads through the forwarded pair while both methods live.
Closing the outer result precedes inner callback return and both method exits. -/
example : ∃ after, Completed relayContext 30 start [.value (some forwardInner.grant.pair)] .success after ∧
    after.edges = start.edges ∧ after.issued = [31, 30] ∧ after.delivered = [30, 31] := by
  exact ⟨_, ⟨forwardCall, forwardReserved, rfl, .forward rfl
    (.reborrow (key := 4) (scope := .worker) (access := .shared) rfl .done) (inner := receivingCall) (invocation := 31) rfl
    (.present rfl .done received (.give rfl rfl forwarded (.user
      (.reborrow (key := 9) (scope := .ordinary) (access := .shared) rfl
        (.finish (key := 10) (scope := .ordinary) rfl .done))) rfl) rfl .done rfl)
    (.finish (key := 5) (scope := .worker) rfl .done) rfl⟩, rfl, rfl, rfl⟩

/-- Only the supplying implementation can pass argument 4 or use inner result
8. Both method returns and closing the inner result are blocked during the
outer callback, even though the two results designate the same pair. -/
example : beginCall relayContext forwardReserved 31 = none ∧
    beginCallFrom (some 99) relayContext forwardReserved 31 = none ∧
    beginCallFrom (some 30) relayContext receivingLive 31 = none ∧
    (forwardedLive.find 8).any (Edge.visibleTo none) = false ∧
    (forwardedLive.finish 8 (.result forwardInner.grant .callback (some 30))).isNone ∧
    (returnFrom forwardedLive receivingCall).isNone ∧ (returnFrom forwardedLive forwardCall).isNone :=
  ⟨rfl, rfl, rfl, rfl, rfl, rfl, rfl⟩

/-- A nested method supplies its argument to the invoking implementation's
local callback, which finishes reading before that method returns. -/
private theorem readInnerRelay : RustSteps relayContext (some 30) forwardReserved
    { forwardReserved with next := 9, issued := [31, 30], delivered := [31] } := by
  exact .nested (invocation := 31) rfl
    (.present rfl .done ⟨⟨rfl, ⟨by decide, rfl⟩, rfl, rfl, rfl⟩, rfl⟩
      (.user (.reborrow (key := 7) (scope := .ordinary) (access := .shared) rfl
        (.finish (key := 8) (scope := .ordinary) rfl .done))) rfl .done rfl) rfl .done

/-- ForwardingRelay in exclusive_com.rs observes the inner tagged error and
delivers it once to the outer ABI callback. Neither user closure runs. -/
example : ∃ after, Completed relayContext 30 start [.error (-11)] .success after ∧
    after.edges = start.edges ∧ after.issued = [31, 30] ∧ after.delivered = [] ∧
    (after.reborrow 1 .ordinary .exclusive).isSome := by
  exact ⟨_, ⟨forwardCall, forwardReserved, rfl, .application rfl rfl
    (.nested (invocation := 31) rfl
      (.application (code := -11) rfl rfl
        (.reborrow (key := 6) (scope := .ordinary) (access := .shared) rfl
          (.finish (key := 7) (scope := .ordinary) rfl .done)) (by decide) .done rfl) rfl .done)
    (by decide) .done rfl⟩, rfl, rfl, rfl, rfl⟩

/-- RefusingRelay first runs the successful inner closure. The outer error
is one ABI delivery with no outer user invocation or additional borrow. -/
example : ∃ after, Completed relayContext 30 start [.error (-11)] .success after ∧
    after.edges = start.edges ∧ after.issued = [31, 30] ∧ after.delivered = [31] ∧
    (after.reborrow 1 .ordinary .exclusive).isSome := by
  exact ⟨_, ⟨forwardCall, forwardReserved, rfl,
    .application rfl rfl readInnerRelay (by decide) .done rfl⟩, rfl, rfl, rfl, rfl⟩

/-- An implementation worker may still be active at error delivery. It
must join before the invocation can give its argument back to the caller. -/
example : returnFrom readerLive forwardCall = none ∧
    ∃ after, Completed relayContext 30 start [.error 7] .success after ∧
      after.edges = start.edges ∧ (after.reborrow 1 .ordinary .exclusive).isSome := by
  exact ⟨rfl, _, ⟨forwardCall, forwardReserved, rfl, .application rfl rfl
    (.reborrow (key := 4) (scope := .worker) (access := .shared) rfl .done)
    (by decide) (.finish (key := 5) (scope := .worker) rfl .done) rfl⟩, rfl, rfl⟩

/-- The implementation can read the inner method's result both before and after
delivering absence. The user closure runs without a new borrow grant. -/
example : ∃ after, Completed relayContext 30 start [.value none] .success after ∧
    after.edges = start.edges ∧ after.issued = [32, 31, 30] ∧ after.delivered = [32, 31] := by
  exact ⟨_, ⟨forwardCall, forwardReserved, rfl, .absent rfl rfl readInnerRelay (by decide) .done
    (.nested (invocation := 32) rfl
      (.present rfl .done ⟨⟨rfl, ⟨by decide, rfl⟩, rfl, rfl, rfl⟩, rfl⟩
        (.user (.reborrow (key := 11) (scope := .ordinary) (access := .shared) rfl
          (.finish (key := 12) (scope := .ordinary) rfl .done))) rfl .done rfl) rfl .done)
    rfl⟩, rfl, rfl, rfl⟩

/-- An ordinary getter invoked within a nested implementation cannot take
the enclosing implementation's argument as an independent borrow source. -/
example : (do
    let stolen := { hiddenArgument with grant.borrowSourceAccess := .shared }
    let context := contextFor stolen 11
    let (call, reserved) ← beginCallFrom (some 31) context receivingReserved 23
    return ((reserved.reborrow 4 .ordinary .shared (some 31)).isNone &&
      (installResult context call reserved).isNone)) = some true := rfl

private def getterChild : View := ⟨(Place.root 2).descend [0], 42, both, .shared⟩
private def ordinaryGetter : Selection :=
  { make 26 2 2 .shared .shared .shared getterChild .ordinary with
    grant.borrowSourceAccess := .shared, grant.tag := some 1, grant.pair := ⟨42, 43⟩ }

private def getterSupplier : Selection :=
  { make 25 0 6 .shared .shared .shared getterChild .callback with
    arguments := [some 1], grant.borrowSourceAccess := .shared, grant.pair := ordinaryGetter.grant.pair }

private def getterContext : Context where
  selected id := if id == 25 then some getterSupplier else if id == 26 then some ordinaryGetter else none
  parameters slot := if slot == getterSupplier.grant.slot then [⟨.shared, false⟩] else []
  fieldAt edge place := if edge.view.place == Place.root 2 && place == getterChild.place then some 42 else none
  results := {
    slots := fun slot => if slot == getterSupplier.grant.slot then some (getterSupplier.grant.borrowSlot .callback)
      else if slot == ordinaryGetter.grant.slot then some (ordinaryGetter.grant.borrowSlot .ordinary) else none
    invokedSlot := fun id => if id == 25 then some getterSupplier.grant.slot else if id == 26 then some ordinaryGetter.grant.slot else none
    granted := fun g d => (g = getterSupplier.grant ∧ d = .callback) ∨ (g = ordinaryGetter.grant ∧ d = .ordinary)
    identityAt := fun table => if table == 43 then some signature else none }

private def supplierCall : Call := ⟨getterSupplier, 3, [(1, 4)], none⟩
private def getterCall : Call := ⟨ordinaryGetter, 5, [], some 25⟩
private def supplierReserved := ((beginCall getterContext start 25).map Prod.snd).get!
private def getterReserved := ((beginCallFrom (some 25) getterContext supplierReserved 26).map Prod.snd).get!
private def getterLive := (installResult getterContext getterCall getterReserved).get!
private def supplierLive := (installResult getterContext supplierCall getterLive).get!

private theorem getterDelivered : Deliver getterContext getterCall getterReserved getterLive :=
  ⟨⟨rfl, Or.inr ⟨rfl, rfl⟩, rfl, rfl, rfl⟩, rfl⟩
private theorem supplierDelivered : Deliver getterContext supplierCall getterLive supplierLive :=
  ⟨⟨rfl, Or.inl ⟨rfl, rfl⟩, rfl, rfl, rfl⟩, rfl⟩

/-- `OrdinaryGetterRelay::relay_read` provides the exact pair obtained from the
ordinary getter. The caller reads it before the implementation closes the
getter result and releases its receiver. -/
example : ∃ after, Completed getterContext 25 start [.value (some ordinaryGetter.grant.pair)] .success after ∧
    after.edges = start.edges ∧ after.issued = [26, 25] ∧ after.delivered = [25, 26] ∧
    (moveOwner after 2).isSome := by
  exact ⟨_, ⟨supplierCall, supplierReserved, rfl, .present rfl
    (.ordinaryPresent (invocation := 26) rfl rfl getterDelivered rfl .done)
    supplierDelivered (.user (.reborrow (key := 7) (scope := .ordinary) (access := .shared) rfl
      (.finish (key := 8) (scope := .ordinary) rfl .done))) rfl
    (.endOrdinary (key := 6) rfl .done) rfl⟩, rfl, rfl, rfl, rfl⟩

/-- The getter retains its receiver and cannot end while the scoped callback
depends on its result. The caller cannot use or end the private getter result. -/
example : (endReceiver getterLive getterCall).isNone ∧
    (moveOwner getterLive 2).isNone ∧
    (endOrdinary supplierLive 6 (some 25)).isNone ∧
    (endOrdinary getterLive 6).isNone ∧
    (getterLive.reborrow 6 .ordinary .shared).isNone :=
  ⟨rfl, rfl, rfl, rfl, rfl⟩

/-- Ending the getter first releases the receiver and removes the outer
delivery's required source. -/
example : (do
    let ended ← endOrdinary getterLive 6 (some 25)
    return ((ended.find 5).isNone && (moveOwner ended 2).isSome &&
      (installResult getterContext supplierCall ended).isNone)) = some true := rfl

/-- Releasing the outer receiver and argument alone cannot end a getter result
or a worker that borrows a separate source. The implementation must end both
kinds of private edge before it returns. -/
example : (do
    let worker ← supplierReserved.reborrow 2 .worker .shared (some 25)
    let _ ← endReceiver (← releaseArguments getterLive supplierCall) supplierCall
    let _ ← endReceiver (← releaseArguments worker supplierCall) supplierCall
    return ((returnFrom getterLive supplierCall).isNone &&
      (returnFrom worker supplierCall).isNone)) = some true := rfl

/-- Another callee can finish while the invoking implementation retains
its getter result. The recipient still has authority to end that result. -/
example : (do
    let (callee, entered) ← beginCallFrom (some 25) scopedCtx getterLive 5
    let returned ← returnFrom entered callee
    return (returned.edges == getterLive.edges && (endOrdinary returned 6 (some 25)).isSome)) = some true := rfl

/-- A second invocation of the same getter has its own receipt. -/
private def secondChild : Selection :=
  { childOfContainer with grant.invocation := 24 }

private def repeatedGetters : Context :=
  { nestedContext with
    selected := fun id => if id == 24 then some secondChild else nestedContext.selected id
    results.invokedSlot := fun id => if id == 24 then some childOfContainer.grant.slot else nestedContext.results.invokedSlot id }

private def secondCall : Call := ⟨secondChild, 6, [], none⟩

/-- Both fallible getters deliver their declared errors and release their reservations. -/
example : secondChild.grant.slot = childOfContainer.grant.slot ∧
    secondCall.admitsEmpty repeatedGetters (.error (-7)) = true ∧
    innerCall.admitsEmpty repeatedGetters (.error (-7)) = true ∧
    ∃ after, Completed repeatedGetters 20 start [.value (some inspectContainer.grant.pair)] .success after ∧
      after.issued = [21, 24, 20] ∧ after.edges = start.edges := by
  exact ⟨rfl, rfl, rfl, _, ⟨outerCall, outerReserved, rfl, .present rfl .done ⟨outerDelivered.signed, rfl⟩
    (.user (.ordinaryEmpty (invocation := 24) (call := secondCall) (event := .error (-7)) rfl rfl rfl rfl
      (.ordinaryEmpty (invocation := 21) (event := .error (-7)) rfl rfl rfl rfl .done)))
    rfl .done rfl⟩, rfl, rfl⟩

end ComProof.Borrow.Call
