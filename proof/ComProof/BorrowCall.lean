import ComProof.Borrow

/-!
# Receiver reservations and live lenders

A call can borrow the receiver and a separate source. Each live edge has a
stable name until it ends. The local reader/writer tree supplies the remaining
access at each edge. Rust supplies the initial live roots, valid field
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
  | result (grant : ResultGrant) (delivery : ResultDelivery)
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
  /-- An invocation is issued once; completion never restores its first delivery. -/
  issued : List Nat := []
  delivered : List Nat := []
  deriving BEq, DecidableEq, Repr

def Frame.find (f : Frame) (key : Nat) : Option Edge := f.edges.find? (·.key == key)

def Frame.uses (f : Frame) (key : Nat) : List Access :=
  f.edges.flatMap fun e => e.depends.filterMap fun (parent, access) => if parent == key then access else none

def Frame.hasDependent (f : Frame) (key : Nat) : Bool :=
  f.edges.any fun e => e.depends.any fun dep => dep.1 == key

/-- The local borrow tree under one live edge. Immediate reborrows determine which
access the lender can still take. Their descendants keep them live. -/
def reservations (v : View) : List Access → Tree
  | [] => .idle
  | .exclusive :: _ => .writing v.place .exclusive ⟨.ordinary, v.mode, .reborrow⟩ .idle
  | .shared :: tail => .reading v.place ⟨.ordinary, v.mode, .reborrow⟩ .idle (reservations v tail)

def permitsAccess (held taken : Access) : Bool := taken == .shared || held == .exclusive

def Frame.available (f : Frame) (edge : Edge) (taken : Access) : Bool :=
  match lenderAccess edge.view.access (reservations edge.view (f.uses edge.key)) with
  | none => false
  | some access => permitsAccess access taken

def Frame.install (f : Frame) (view : View) (origin : Origin) (dependencies : List (Nat × Option Access)) : Frame :=
  { f with next := f.next + 1, edges := ⟨f.next, view, origin, dependencies⟩ :: f.edges }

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

def Frame.reborrow (f : Frame) (key : Nat) (scope : Scope) (taken : Access) : Option Frame := do
  let source ← f.find key
  guard (f.available source taken && (scope != .worker || canSend source.view.mode taken))
  return f.install { source.view with access := taken } (.reborrow scope) [(key, some taken)]

/-- Caller and implementation agree on this invocation, source edge, exact result
grant and actual source access. The selected source can be a sibling or a
separate owner. For a field, its value at the precise source is a native
premise; replacing the object at that place invalidates the grant. -/
structure Selection where
  receiver : Nat
  lender : Nat
  taken : Access
  grant : ResultGrant
  delivery : ResultDelivery
  deriving BEq, DecidableEq, Repr

structure Context where
  results : CheckedResults
  selected : Nat → Option Selection
  /-- Selected field at this particular live source. Same-place reborrows
  additionally check the source's own object and signed permissions. -/
  fieldAt : Edge → Place → Option Nat

structure Call where
  selection : Selection
  reservation : Nat
  deriving BEq, DecidableEq, Repr

def beginCall (context : Context) (f : Frame) (call : Nat) : Option (Call × Frame) := do
  let selected ← context.selected call
  let g := selected.grant
  let receiver ← f.find selected.receiver
  guard (context.results.invokedSlot call == some g.slot &&
    context.results.slots g.slot == some (g.declaration selected.delivery) &&
    (selected.delivery != .callback || g.optional) &&
    !f.issued.contains call && call == g.invocation && receiver.view.place == g.receiver &&
    receiver.view.object == g.receiverObject && receiver.view.mode == g.receiverMode &&
    f.available receiver g.receiverAccess)
  let next := f.install { receiver.view with access := g.receiverAccess } (.reservation call)
    [(receiver.key, some g.receiverAccess)]
  return (⟨selected, f.next⟩, { next with issued := call :: f.issued })

/-- The result borrows the actual implementation lender and keeps the caller reservation alive.
If they are the same original edge, project through the reservation exactly once. -/
def installResult (context : Context) (call : Call) (f : Frame) : Option Frame := do
  let s := call.selection
  let g := s.grant
  guard (context.selected g.invocation == some s && !f.delivered.contains g.invocation)
  let reserved ← f.find call.reservation
  guard (reserved.origin == .reservation g.invocation)
  let sharedEdge := s.receiver == s.lender
  let source ← if sharedEdge then some reserved else f.find s.lender
  guard (source.view.access == g.lenderAccess && source.view.mode == g.lenderMode &&
    f.available source s.taken && permitsAccess s.taken g.access)
  let samePlace := source.view.place == g.lender
  if samePlace then
    guard (source.view.object == g.lenderObject &&
      (!g.mode.send || source.view.mode.send) && (!g.mode.sync || source.view.mode.sync))
  else
    guard (source.view.place.rootId == g.lender.rootId &&
      source.view.place.fields.isPrefixOf g.lender.fields &&
      context.fieldAt source g.lender == some g.lenderObject)
  let deps := if sharedEdge then [(reserved.key, some s.taken)]
    else [(reserved.key, none), (source.key, some s.taken)]
  let result := f.install ⟨g.lender, g.lenderObject, g.mode, g.access⟩ (.result g s.delivery) deps
  return { result with delivered := g.invocation :: f.delivered }

/-- The supplier guarantees the invocation's exact signed pair and declared
slot. A dependent native reader can only lend through that actual source. -/
structure Deliver (context : Context) (call : Call) (before after : Frame) : Prop where
  signed : context.results.MatchesGrant call.selection.grant call.selection.delivery
  step : installResult context call before = some after

/-- Owner move/drop and callback return use the same leaf rule with their
own origin; a result or its worker prevents either dependency from ending. -/
abbrev moveOwner (f : Frame) (key : Nat) := f.finish key .owner
abbrev returnFrom (f : Frame) (call : Call) := f.finish call.reservation (.reservation call.selection.grant.invocation)

mutual
/-- During callback execution reborrows and joins can touch the live result
and other edges. Nested native calls must also return against their own grant. -/
inductive CallbackBody (context : Context) : Frame → Frame → Prop where
  | done : CallbackBody context f f
  | reborrow (step : f.reborrow key scope access = some next) (rest : CallbackBody context next last) :
      CallbackBody context f last
  | finish (step : f.finish key (.reborrow scope) = some next) (rest : CallbackBody context next last) :
      CallbackBody context f last
  | nested (began : beginCall context f invocation = some (call, reserved))
      (returned : NormalReturn context call reserved events status next) (rest : CallbackBody context next last) :
      CallbackBody context f last

/-- The generated continuation produces one invocation's branded normal return:
failure before delivery, absence, or a live borrow whose callback has finished. -/
inductive NormalReturn (context : Context) : Call → Frame → List (Option Wire.PresentPair) → Wire.NativeStatus → Frame → Prop where
  | refuse (callbackSlot : call.selection.delivery = .callback) (unused : call.selection.grant.invocation ∉ f.delivered)
      (ended : returnFrom f call = some after) :
      NormalReturn context call f [] (.failure code) after
  | absent (optional : call.selection.grant.optional = true) (unused : call.selection.grant.invocation ∉ f.delivered)
      (callbackSlot : call.selection.delivery = .callback)
      (ended : returnFrom f call = some after) :
      NormalReturn context call f [none] .success after
  | present (callbackSlot : call.selection.delivery = .callback)
      (entered : Deliver context call f running)
      (callback : CallbackBody context running busy)
      (closed : busy.finish f.next (.result call.selection.grant .callback) = some finished)
      (ended : returnFrom finished call = some after) :
      NormalReturn context call f [some call.selection.grant.pair] .success after
end

/-- A completed generated call begins from its actual receiver in the same
world. This couples its callable declaration and the receipt used on return. -/
structure Completed (context : Context) (invocation : Nat) (before : Frame)
    (events : List (Option Wire.PresentPair)) (status : Wire.NativeStatus) (after : Frame) : Prop where
  execution : ∃ call reserved, beginCall context before invocation = some (call, reserved) ∧
    NormalReturn context call reserved events status after

theorem normal_return_delivery (completed : NormalReturn context call f events status after) :
    match status with | .success => events.length = 1 | .failure _ => events = [] := by
  cases completed <;> rfl

theorem Completed.delivery (completed : Completed context invocation before events status after) :
    match status with | .success => events.length = 1 | .failure _ => events = [] := by
  obtain ⟨_, _, _, complete⟩ := completed.execution
  cases complete <;> rfl

private def both : Threading := ⟨true, true⟩
private def root (key : Nat) (access : Access) : Edge :=
  ⟨key, ⟨Place.root key, key + 10, both, access⟩, .owner, []⟩
private def start : Frame := ⟨[root 0 .exclusive, root 1 .exclusive, root 2 .shared], 3, [], []⟩

private def signature : Wire.Identity := ⟨4, 9⟩
private def make (call receiver lender : Nat) (recvAccess take returned : Access)
    (target : View) (delivery : ResultDelivery) : Selection where
  receiver := receiver
  lender := lender
  taken := take
  delivery := delivery
  grant :=
    { invocation := call, slot := ⟨4, call⟩, receiver := Place.root receiver, receiverAccess := recvAccess
      receiverMode := both, receiverObject := receiver + 10, lender := target.place, lenderObject := target.object
      lenderAccess := .exclusive, access := returned, mode := target.mode, identity := signature
      pair := ⟨target.object, 42⟩, lenderMode := both, guard := target.place, optional := delivery == .callback }

/-- The harness's declaration and actual selected field agree on each invocation. -/
private def contextFor (s : Selection) (field : Nat) : Context where
  results :=
    { slots := fun _ => some (s.grant.declaration s.delivery)
      granted := fun g d => g = s.grant ∧ d = s.delivery
      identityAt := fun _ => some s.grant.identity, invokedSlot := fun _ => some s.grant.slot }
  selected key := if key = s.grant.invocation then some s else none
  fieldAt _ _ := some field

private def opened (s : Selection) (f : Frame) : Option (Call × Frame) := do
  let c := contextFor s s.grant.lenderObject
  let (call, reserved) ← beginCall c f s.grant.invocation
  let delivered ← installResult c call reserved
  return (call, delivered)

private def staticRead : Selection := make 0 0 1 .exclusive .shared .shared (root 1 .exclusive).view .ordinary
private def relay (invocation lender : Nat) (v : View) : Selection :=
  make invocation 2 lender .shared .exclusive .exclusive v .callback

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

/-- A scoped implementation can lend an independent source while a worker holds its
mutable receiver. The result keeps the receiver alive. Only the worker takes
receiver access, so a second reader or writer cannot enter before it joins. -/
example : (do
    let s := make 0 0 1 .exclusive .shared .shared (root 1 .exclusive).view .callback
    let c := contextFor s s.grant.lenderObject
    let (call, reserved) ← beginCall c start 0
    let working ← reserved.reborrow call.reservation .worker .exclusive
    let live ← installResult c call working
    let joined ← live.finish 4 (.reborrow .worker)
    return (live.uses call.reservation == [.exclusive] &&
      (live.reborrow call.reservation .ordinary .shared).isNone &&
      (live.reborrow call.reservation .ordinary .exclusive).isNone &&
      (returnFrom joined call).isNone &&
      (joined.reborrow call.reservation .ordinary .shared).isSome)) = some true := rfl

private def mutableChild : Selection := make 1 0 0 .exclusive .exclusive .exclusive
  ⟨(Place.root 0).descend [0], 51, both, .exclusive⟩ .ordinary

/-- An ordinary result, an enclosing callback result and its worker reborrow
are all valid lenders for the next relay. The Rust cases write 55, 61 and 73. -/
example : (do
    let (_, ordinary) ← opened mutableChild start
    let v := (← ordinary.find 4).view
    let (first, active) ← opened (relay 2 4 v) ordinary
    let (second, nested) ← opened (relay 3 6 v) active
    let worker ← nested.reborrow 8 .worker .exclusive
    let (_, third) ← opened (relay 4 9 v) worker
    return ((returnFrom third first).isNone && (returnFrom third second).isNone &&
      (third.finish 8 (.result second.selection.grant .callback)).isNone &&
      (third.find 11).map (·.view.object) == some 51)) = some true := rfl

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
example : ¬ NormalReturn ctx call f [] .success after := by intro completed; cases completed
example : ¬ NormalReturn ctx call f [a, b] .success after := by intro completed; cases completed
example : ¬ NormalReturn ctx call f [a] (.failure code) after := by intro completed; cases completed

private def scopedCall : Call := ⟨guardedRead, 3⟩
private def scopedCtx := contextFor guardedRead 42
private def reserved : Frame := ((beginCall scopedCtx start 5).map Prod.snd).getD start

example : ∃ after, NormalReturn scopedCtx scopedCall reserved [some guardedRead.grant.pair] .success after := by
  exact ⟨_, .present rfl ⟨⟨rfl, ⟨rfl, rfl⟩, rfl, rfl, rfl⟩, rfl⟩ .done rfl rfl⟩

example : ∃ after, NormalReturn scopedCtx scopedCall reserved [none] .success after :=
  ⟨_, .absent rfl (by decide) rfl rfl⟩
example : ∃ after, NormalReturn scopedCtx scopedCall reserved [] (.failure 7) after :=
  ⟨_, .refuse rfl (by decide) rfl⟩

/-- Native refusal and absence still require the invoked declaring slot.
The absence arm needs no live implementation source or readable returned table. -/
example : ∀ events status after, ¬ Completed { scopedCtx with results := CheckedResults.empty } 5 start events status after := by
  rintro events status after ⟨_, _, began, _⟩
  cases began

example :
    let mismatched := { scopedCtx with results.invokedSlot := fun _ => some ⟨4, 99⟩ }
    let missing := { scopedCtx with results.slots := fun _ => none }
    let otherDecl := { (guardedRead.grant.declaration .callback) with resultAccess := .exclusive }
    let wrongSlot := { scopedCtx with results.slots := fun _ => some otherDecl }
    let required := { guardedRead with grant.optional := false }
    beginCall mismatched start 5 = none ∧ beginCall missing start 5 = none ∧
      beginCall wrongSlot start 5 = none ∧ beginCall (contextFor required 42) start 5 = none :=
  ⟨rfl, rfl, rfl, rfl⟩

example :
    let noPair := { scopedCtx with results.granted := fun _ _ => False, results.identityAt := fun _ => none }
    ∃ after, Completed noPair 5 start [none] .success after := by
  exact ⟨_, ⟨scopedCall, reserved, rfl, .absent rfl (by decide) rfl rfl⟩⟩

/-- Receiver and lender are shared borrows of sibling fields of the same owner;
one edge's place and object cannot substitute for the other. -/
example :
    let owner := root 0 .exclusive
    let sibling (key object : Nat) := { (root key .shared) with
      view := ⟨owner.view.place.descend [key], object, both, .shared⟩
      origin := .reborrow .ordinary, depends := [(0, some .shared)] }
    let left := sibling 1 51
    let right := sibling 2 42
    let f := { start with edges := [owner, left, right] }
    let s := make 8 1 2 .shared .shared .shared right.view .callback
    let g := { s.grant with receiver := left.view.place, receiverObject := 51, lenderAccess := .shared }
    let s := { s with grant := g }
    (do
      let (call, live) ← opened s f
      let result ← live.find 4
      return (result.origin == .result g .callback && result.view.object == 42 &&
        (moveOwner live 0).isNone && (returnFrom live call).isNone &&
        (live.finish 2 (.reborrow .ordinary)).isNone)) = some true := rfl

end ComProof.Borrow.Call
