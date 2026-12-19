import ComProof.Borrow

/-!
# Receiver reservations and live borrow sources

A call reserves its receiver and any borrowed arguments. Each live edge has a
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
  | result (grant : ResultGrant) (receiver : Nat) (recipient : Option Nat := none)
  deriving BEq, DecidableEq, Repr

structure Edge where
  key : Nat
  view : View
  origin : Origin
  /-- Each non-root edge borrows one live parent at the recorded access. -/
  depends : Option (Nat × Access)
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
  match edge.depends with
  | some (parent, access) => if parent == key then [access] else []
  | none => []

/-- The actual access reservations on a source. -/
def Frame.uses (f : Frame) (key : Nat) : List Access := f.edges.flatMap (·.uses key)

/-- A result always keeps the caller's receiver reservation live. Its actual
borrow may also depend on a separate owner with a sufficiently long lifetime. -/
def Frame.hasDependent (f : Frame) (key : Nat) : Bool :=
  f.edges.any fun edge =>
    (edge.depends.any fun dep => dep.1 == key) ||
      match edge.origin with
      | .result _ receiver _ => receiver == key
      | _ => false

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
private def Frame.install (f : Frame) (view : View) (origin : Origin) (dependencies : Option (Nat × Access)) : Frame :=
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
    (f.install view origin (some (source.key, taken))).validReservations := by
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
  return f.install { source.view with access := taken } (borrowOrigin actor scope) (some (key, taken))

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

/-- A declaration, its receiver and the signed projection requested by this invocation.
The result remains tied to the receiver until its last use. -/
structure Selection where
  receiver : Nat
  grant : ResultGrant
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
  /-- Native evidence for an independently held object whose lifetime covers
  the receiver borrow, as with an immutable static owner. -/
  stableOwner : ResultGrant → Option Nat := fun _ => none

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
      let reserved := frame.install { source.view with access := param.access } (.argument call) (some (key, param.access))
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
    context.results.select g == some g.borrowCase &&
    !f.issued.contains call && call == g.invocation && receiver.visibleTo actor && receiver.view.place == g.receiver &&
    receiver.view.object == g.receiverObject && receiver.view.mode == g.receiverMode &&
    f.available receiver g.receiverAccess)
  let next := f.install { receiver.view with access := g.receiverAccess } (.reservation call)
    (some (receiver.key, g.receiverAccess))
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

/-- A result can borrow the receiver, a field, or a separate stable owner.
Its caller always retains the receiver reservation, even for the separate owner. -/
private def resultSource (context : Context) (f : Frame) (call : Call) : Option Edge := do
  let g := call.selection.grant
  let receiver ← f.find call.reservation
  guard (receiver.origin == .reservation g.invocation)
  match context.stableOwner g with
  | none => return receiver
  | some key =>
    let owner ← f.find key
    guard (owner.origin == .owner)
    return owner

/-- A field projection requires the current object at that path. A same-place
projection can only weaken the source's threading permissions. -/
def installResult (context : Context) (call : Call) (f : Frame) : Option Frame := do
  let s := call.selection
  let g := s.grant
  guard (context.selected g.invocation == some s && !f.delivered.contains g.invocation)
  let source ← resultSource context f call
  guard (permitsAccess g.receiverAccess g.access && f.available source g.access)
  guard (if source.view.place == g.borrowSource then
      source.view.object == g.borrowSourceObject &&
        (!g.mode.send || source.view.mode.send) && (!g.mode.sync || source.view.mode.sync)
    else source.view.place.rootId == g.borrowSource.rootId &&
      source.view.place.fields.isPrefixOf g.borrowSource.fields &&
      context.fieldAt source g.borrowSource == some g.borrowSourceObject)
  let result := f.install ⟨g.borrowSource, g.borrowSourceObject, g.mode, g.access⟩
    (.result g call.reservation call.invokedBy) (some (source.key, g.access))
  return { result with delivered := g.invocation :: f.delivered }

/-- The supplier guarantees the invocation's exact signed pair and declared
slot. A dependent native reader can only provide through that actual source. -/
structure Deliver (context : Context) (call : Call) (before after : Frame) : Prop where
  signed : context.results.MatchesGrant call.selection.grant
  step : installResult context call before = some after

private theorem installResult_preserves (step : installResult context call f = some after)
    (valid : f.validReservations) : after.validReservations := by
  simp only [installResult, Option.bind_eq_bind] at step
  obtain ⟨_, step⟩ := guard_passed step
  obtain ⟨receiver, _, step⟩ := Option.bind_eq_some.mp step
  obtain ⟨allowed, step⟩ := guard_passed step
  simp only [Bool.and_eq_true] at allowed
  obtain ⟨_, done⟩ := guard_passed step
  obtain rfl := Option.some.inj done
  exact Frame.install_borrow_preserves valid allowed.2

/-- Delivery attaches the borrow to its receiver while preserving the other roots. -/
theorem Deliver.preserves_reservations (delivery : Deliver context call before after)
    (valid : before.validReservations) : after.validReservations :=
  installResult_preserves delivery.step valid

/-- An owner can move or drop only when it has no live dependents. -/
abbrev moveOwner (f : Frame) (key : Nat) := f.finish key .owner
/-- A method's borrowed parameters end on native return. Any outstanding
implementation reborrow must finish first. An ordinary result still borrows
its receiver after native return, independently of those parameters. -/
def releaseArguments (f : Frame) (call : Call) : Option Frame :=
  call.arguments.foldlM (fun frame arg => frame.finish arg.2 (.argument call.selection.grant.invocation)) f

def endReceiver (f : Frame) (call : Call) : Option Frame :=
  f.finish call.reservation (.reservation call.selection.grant.invocation)

/-- The implementation must release every private reborrow and nested result.
A live receiver reservation can remain for the caller's returned borrow. -/
def finishBody (f : Frame) (call : Call) : Option Frame := do
  let released ← releaseArguments f call
  guard (!(released.edges.any fun edge => edge.key != call.reservation &&
    edge.implementationCall == some call.selection.grant.invocation))
  return released

/-- Only the recipient may end a result and release its receiver. -/
def endResult (f : Frame) (key : Nat) (actor : Option Nat := none) : Option Frame := do
  let edge ← f.find key
  let .result grant receiver recipient := edge.origin | none
  guard (recipient == actor)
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

private theorem finishBody_preserves (step : finishBody f call = some after)
    (valid : f.validReservations) : after.validReservations := by
  simp only [finishBody, Option.bind_eq_bind] at step
  obtain ⟨_, arguments, step⟩ := Option.bind_eq_some.mp step
  obtain rfl := Option.some.inj (guard_passed step).2
  exact releaseArguments_preserves arguments valid

private theorem endResult_preserves (step : endResult f key actor = some after)
    (valid : f.validReservations) : after.validReservations := by
  simp only [endResult, Option.bind_eq_bind] at step
  obtain ⟨edge, _, step⟩ := Option.bind_eq_some.mp step
  split at step <;> try contradiction
  obtain ⟨_, step⟩ := guard_passed step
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

/-- A method returns one initialized value. Only a present result keeps its
receiver reserved. Optional absence and tagged errors release that reservation. -/
inductive Return (context : Context) (call : Call) (f : Frame) :
    Wire.Delivery (Option Wire.PresentPair) → Frame → Prop where
  | present (joined : finishBody f call = some ready) (entered : Deliver context call ready after) :
      Return context call f (.value (some call.selection.grant.pair)) after
  | absent (declared : call.admitsEmpty context (.value ()) = true)
      (joined : finishBody f call = some ready) (ended : endReceiver ready call = some after) :
      Return context call f (.value none) after
  | error (declared : call.admitsEmpty context (.error status) = true)
      (joined : finishBody f call = some ready) (ended : endReceiver ready call = some after) :
      Return context call f (.error status) after

/-- A present result supplies its exact signed pair and a checked live grant. -/
theorem Return.present_matches (returned : Return context call f (.value (some pair)) after) :
    pair = call.selection.grant.pair ∧ context.results.MatchesGrant call.selection.grant := by
  cases returned with
  | present _ entered => exact ⟨rfl, entered.signed⟩

/-- Every way of completing the method preserves the exclusion rules. -/
theorem Return.preserves_reservations (returned : Return context call f event after)
    (valid : f.validReservations) : after.validReservations := by
  cases returned with
  | present joined entered => exact entered.preserves_reservations (finishBody_preserves joined valid)
  | absent _ joined ended | error _ joined ended =>
    exact Frame.finish_preserves ended (finishBody_preserves joined valid)

/-- Rust code can reborrow, join workers, make nested calls and end returned
borrows. A nested implementation has its own private argument and receiver edges. -/
inductive RustSteps (context : Context) : Option Nat → Frame → Frame → Prop where
  | done : RustSteps context actor f f
  | reborrow (step : f.reborrow key scope access actor = some next) (rest : RustSteps context actor next last) :
      RustSteps context actor f last
  | finish (step : f.finish key (borrowOrigin actor scope) = some next) (rest : RustSteps context actor next last) :
      RustSteps context actor f last
  | invoke (began : beginCallFrom actor context f invocation = some (call, reserved))
      (body : RustSteps context (some invocation) reserved ready)
      (returned : Return context call ready result next)
      (rest : RustSteps context actor next last) : RustSteps context actor f last
  | endResult (ended : ComProof.Borrow.Call.endResult f key actor = some next)
      (rest : RustSteps context actor next last) : RustSteps context actor f last

/-- Arbitrary sequences of local steps and nested calls preserve exclusion. -/
theorem RustSteps.preserves_reservations (steps : RustSteps context actor f after)
    (valid : f.validReservations) : after.validReservations := by
  induction steps with
  | done => exact valid
  | reborrow step _ ih => exact ih (Frame.reborrow_preserves step valid)
  | finish step _ ih => exact ih (Frame.finish_preserves step valid)
  | invoke began _ returned _ body rest =>
    exact rest (returned.preserves_reservations (body (beginCallFrom_preserves began valid)))
  | endResult ended _ ih => exact ih (endResult_preserves ended valid)

private def both : Threading := ⟨true, true⟩
private def root (key : Nat) (access : Access) : Edge :=
  ⟨key, ⟨Place.root key, key + 10, both, access⟩, .owner, none⟩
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

private def signature : Wire.Identity := ⟨4, 9⟩

/-- Inspect an owned container while borrowing a separate mutable argument.
The inspector's selection remains tied to the inspector when that argument ends. -/
private def inspect : Selection where
  receiver := 0
  arguments := [some 1]
  grant :=
    { invocation := 10, slot := ⟨4, 0⟩, receiver := Place.root 0, receiverAccess := .shared
      receiverMode := both, receiverObject := 10, borrowSource := (Place.root 0).descend [0]
      borrowSourceObject := 42, access := .shared, mode := both, identity := signature
      pair := ⟨42, 74⟩, tag := some 1 }

/-- A second getter projects from the first returned container. This example
uses a required, fallible slot to exercise the rules for absence and error. -/
private def child : Selection where
  receiver := 5
  grant :=
    { invocation := 11, slot := ⟨5, 0⟩, receiver := inspect.grant.borrowSource, receiverAccess := .shared
      receiverMode := both, receiverObject := 42, borrowSource := inspect.grant.borrowSource.descend [1]
      borrowSourceObject := 84, access := .shared, mode := both, identity := signature
      pair := ⟨84, 74⟩, tag := none }

/-- The signed slots are distinct, even though the example grants the same
interface on two different allocations. -/
private def fixture (outer : Selection := inspect) : Context where
  results :=
    { slots := fun key =>
        if key == outer.grant.slot then some (outer.grant.borrowSlot .plain)
        else if key == child.grant.slot then some (child.grant.borrowSlot .fallible) else none
      granted := fun g => g = outer.grant ∨ g = child.grant
      identityAt := fun table => if table == 74 then some signature else none
      invokedSlot := fun call =>
        if call == 10 then some outer.grant.slot else if call == 11 then some child.grant.slot else none }
  selected := fun key => if key == 10 then some outer else if key == 11 then some child else none
  parameters := fun slot => if slot == outer.grant.slot then [⟨.exclusive, false⟩] else []
  fieldAt := fun _ place =>
    if place == inspect.grant.borrowSource then some 42
    else if place == child.grant.borrowSource then some 84 else none

private def ctx := fixture inspect
private def outer : Call := ⟨inspect, 3, [(1, 4)], none⟩
private def inner : Call := ⟨child, 6, [], none⟩
private def reserved := ((beginCall ctx start 10).map Prod.snd).get!
private def ready := (finishBody reserved outer).get!
private def containerLive := (installResult ctx outer ready).get!
private def innerReserved := ((beginCall ctx containerLive 11).map Prod.snd).get!
private def childLive := (installResult ctx inner innerReserved).get!

private theorem outerReturned : Return ctx outer reserved (.value (some inspect.grant.pair)) containerLive :=
  .present (ready := ready) rfl ⟨⟨rfl, .inl rfl, rfl, rfl, rfl⟩, rfl⟩
private theorem childReturned : Return ctx inner innerReserved (.value (some child.grant.pair)) childLive :=
  .present (ready := innerReserved) rfl ⟨⟨rfl, .inr rfl, rfl, rfl, rfl⟩, rfl⟩

/-- A present child keeps both receiver reservations. The mutable method
argument may move immediately after the outer getter returns. -/
example : RustSteps ctx none start childLive ∧ childLive.validReservations ∧
    (moveOwner childLive 0).isNone ∧ (moveOwner childLive 1).isSome ∧
    (endResult childLive 5).isNone ∧ (beginCall ctx childLive 10).isNone := by
  have steps : RustSteps ctx none start childLive :=
    .invoke (invocation := 10) rfl .done outerReturned
      (.invoke (invocation := 11) rfl .done childReturned .done)
  exact ⟨steps, steps.preserves_reservations start_valid, rfl, rfl, rfl, rfl⟩

/-- Last use unwinds the receiver chain in reverse order after a joined worker. -/
example :
    let worker := (childLive.reborrow 7 .worker .shared).get!
    (endResult worker 7).isNone ∧ (do
      let joined ← worker.finish 8 (.reborrow .worker)
      let released ← endResult joined 7
      let settled ← endResult released 5
      moveOwner settled 0).isSome := ⟨rfl, rfl⟩

/-- The implementation may use an argument on a worker. Neither the caller
nor the implementation can finish the call while that worker still borrows it. -/
example :
    let worker := (reserved.reborrow 4 .worker .shared (some 10)).get!
    (reserved.reborrow 4 .worker .shared).isNone ∧ (finishBody worker outer).isNone ∧
      (do
        let joined ← worker.finish 5 (.implementationBorrow 10 .worker)
        finishBody joined outer).isSome := ⟨rfl, rfl, rfl⟩

/-- Only declared optional absence or an explicit error can avoid returning
a borrow. Error status sign never changes which arm was selected. -/
example (code : Int32) :
    (∃ after, Return ctx outer reserved (.value none) after) ∧
    outer.admitsEmpty ctx (.error code) = false ∧ inner.admitsEmpty ctx (.value ()) = false ∧
    (∃ after, Return ctx inner innerReserved (.error code) after) :=
  ⟨⟨_, .absent (ready := ready) rfl rfl rfl⟩, rfl, rfl,
    ⟨_, .error (ready := innerReserved) (by simp [Call.admitsEmpty, ctx, fixture, inner, child,
      inspect, Wire.ReturnMode.admits, ResultGrant.borrowSlot]) rfl rfl⟩⟩

/-- A matching table alone cannot justify returning the mutable argument or
an unrelated owner. Even a grant for that exact object fails the receiver check. -/
example :
    let wrong := { inspect with grant := { inspect.grant with
      borrowSource := Place.root 1, borrowSourceObject := 11, pair := ⟨11, 74⟩ } }
    let call := { outer with selection := wrong }
    (installResult (fixture wrong) call ready).isNone := rfl

/-- Required arguments cannot be absent or alias a reserved receiver. -/
example : beginCall (fixture { inspect with arguments := [none] }) start 10 = none ∧
    beginCall (fixture { inspect with arguments := [some 0] }) start 10 = none := ⟨rfl, rfl⟩

/-- The ordinary_result_borrows_static_owner fixture returns a shared reference
to an independently held allocation from an exclusive receiver. Both sources
stay live until the read worker joins and the result ends. -/
private def outside : Selection :=
  { inspect with arguments := [], grant := { inspect.grant with
      receiverAccess := .exclusive, borrowSource := Place.root 1, borrowSourceObject := 11,
      pair := ⟨11, 74⟩, tag := none } }

private def stable : Context :=
  { fixture outside with parameters := fun _ => [], stableOwner := fun _ => some 1 }

private def externalCall : Call := ⟨outside, 3, [], none⟩
private def externalReserved := ((beginCall stable start 10).map Prod.snd).get!
private def externalLive := (installResult stable externalCall externalReserved).get!

example : Return stable externalCall externalReserved (.value (some outside.grant.pair)) externalLive :=
  .present (ready := externalReserved) rfl ⟨⟨rfl, .inl rfl, rfl, rfl, rfl⟩, rfl⟩

example : (do
    let (call, active) ← beginCall stable start 10
    let ready ← finishBody active call
    let live ← installResult stable call ready
    guard ((moveOwner live 0).isNone && (moveOwner live 1).isNone && (moveOwner live 2).isSome)
    let worker ← live.reborrow 4 .worker .shared
    guard ((endResult worker 4).isNone)
    let joined ← worker.finish 5 (.reborrow .worker)
    let settled ← endResult joined 4
    return (moveOwner settled 0).isSome && (moveOwner settled 1).isSome) = some true := rfl

end ComProof.Borrow.Call
