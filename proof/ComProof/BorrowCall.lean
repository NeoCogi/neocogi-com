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
  | argument (call : Nat)
  | implementationBorrow (call : Nat) (scope : Scope)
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
  deriving BEq, DecidableEq, Repr, Inhabited

def Frame.find (f : Frame) (key : Nat) : Option Edge := f.edges.find? (·.key == key)

/-- The implementation's receiver, arguments, and local reborrows belong to
exactly one invocation. The caller can use a separately held or delivered edge. -/
def Edge.implementationCall (edge : Edge) : Option Nat :=
  match edge.origin with
  | .argument id | .reservation id | .implementationBorrow id _ => some id
  | .owner | .result _ _ | .reborrow _ => none

def Edge.callerVisible (edge : Edge) : Bool := edge.implementationCall.isNone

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
  /-- A fallible ordinary getter returns Err(status). A direct borrowed getter panics. -/
  returnsResult : SlotId → Bool := fun _ => false
  /-- Selected field at this particular live source. Same-place reborrows
  additionally check the source's own object and signed permissions. -/
  fieldAt : Edge → Place → Option Nat

structure Call where
  selection : Selection
  reservation : Nat
  /-- (caller source, implementation reborrow) for each present argument. -/
  arguments : List (Nat × Nat) := []
  deriving BEq, DecidableEq, Repr

/-- Reborrow every present argument in order, as rustc does when preparing a call.
The new edges exclude conflicting uses of their sources. Absent optional arguments
create no edge. Mismatched arity, missing required arguments, and alias conflicts
leave the caller's original immutable frame available. -/
private def reserveArguments (call : Nat) (frame : Frame) :
    List Parameter → List (Option Nat) → Option (List (Nat × Nat) × Frame)
  | [], [] => some ([], frame)
  | param :: ps, none :: args => do
      guard param.optional
      reserveArguments call frame ps args
  | param :: ps, some key :: args => do
      let source ← frame.find key
      guard (source.callerVisible && frame.available source param.access)
      let reserved := frame.install { source.view with access := param.access } (.argument call) [(key, some param.access)]
      let (rest, after) ← reserveArguments call reserved ps args
      return ((key, frame.next) :: rest, after)
  | _, _ => none

def beginCall (context : Context) (f : Frame) (call : Nat) : Option (Call × Frame) := do
  let selected ← context.selected call
  let g := selected.grant
  let receiver ← f.find selected.receiver
  guard (context.results.invokedSlot call == some g.slot &&
    context.results.slots g.slot == some (g.declaration selected.delivery) &&
    (selected.delivery != .callback || g.optional) &&
    !f.issued.contains call && call == g.invocation && receiver.callerVisible && receiver.view.place == g.receiver &&
    receiver.view.object == g.receiverObject && receiver.view.mode == g.receiverMode &&
    f.available receiver g.receiverAccess)
  let next := f.install { receiver.view with access := g.receiverAccess } (.reservation call)
    [(receiver.key, some g.receiverAccess)]
  let (arguments, after) ← reserveArguments call next (context.parameters g.slot) selected.arguments
  return (⟨selected, f.next, arguments⟩, { after with issued := call :: f.issued })

/-- The result borrows the actual implementation lender and keeps the caller reservation alive.
If they are the same original edge, project through the reservation exactly once. -/
def installResult (context : Context) (call : Call) (f : Frame) : Option Frame := do
  let s := call.selection
  let g := s.grant
  guard (context.selected g.invocation == some s && !f.delivered.contains g.invocation)
  let reserved ← f.find call.reservation
  guard (reserved.origin == .reservation g.invocation)
  let sharedEdge := s.receiver == s.lender
  let source ← if sharedEdge then some reserved else f.find ((call.arguments.lookup s.lender).getD s.lender)
  -- A grant from an independent source cannot expose another invocation's
  -- private argument, receiver, or worker to this implementation.
  guard (source.implementationCall.all (· == g.invocation) && source.view.access == g.lenderAccess && source.view.mode == g.lenderMode &&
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
/-- A method's borrowed parameters end on native return. Any outstanding
implementation reborrow must finish first. An ordinary result still borrows
its receiver after native return, independently of those parameters. -/
def releaseArguments (f : Frame) (call : Call) : Option Frame :=
  call.arguments.foldlM (fun frame arg => frame.finish arg.2 (.argument call.selection.grant.invocation)) f

def endReceiver (f : Frame) (call : Call) : Option Frame :=
  f.finish call.reservation (.reservation call.selection.grant.invocation)

def returnFrom (f : Frame) (call : Call) : Option Frame := do
  endReceiver (← releaseArguments f call) call

/-- End an ordinary result at its last use and release the receiver it borrowed.
The first dependency installed for every result is its invocation's receiver. -/
def endOrdinary (f : Frame) (key : Nat) : Option Frame := do
  let edge ← f.find key
  let .result grant .ordinary := edge.origin | none
  let (receiver, _) :: _ := edge.depends | none
  let closed ← f.finish key edge.origin
  closed.finish receiver (.reservation grant.invocation)

/-- Scoped implementations may hold their own reborrows across delivery, e.g.
a worker reading an argument which the user callback can also read. -/
inductive LocalEvent where
  | borrow (key : Nat) (scope : Scope) (access : Access)
  | finish (key : Nat) (scope : Scope)

def localSteps (call : Call) (f : Frame) (steps : List LocalEvent) : Option Frame :=
  steps.foldlM (fun frame step => match step with
    | .borrow key scope access => do
        let edge ← frame.find key
        guard (edge.implementationCall == some call.selection.grant.invocation &&
          frame.available edge access && (scope != .worker || canSend edge.view.mode access))
        return frame.install { edge.view with access } (.implementationBorrow call.selection.grant.invocation scope) [(key, some access)]
    | .finish key scope => frame.finish key (.implementationBorrow call.selection.grant.invocation scope)) f

/-- Normal return of an ordinary getter with no borrow. Generated direct borrowed
getters panic on an ABI error. Only a Rust Result-returning method can return that
error to a callback that continues executing. -/
def ordinaryWithoutBorrow (context : Context) (call : Call) : Wire.NativeStatus → Bool
  | .success => call.selection.grant.optional
  | .failure _ => context.returnsResult call.selection.grant.slot

mutual
/-- During callback execution reborrows and joins can touch the live result
and other edges. Nested native calls must also return against their own grant. -/
inductive CallbackBody (context : Context) : Frame → Frame → Prop where
  | done : CallbackBody context f f
  | reborrow (visible : (f.find key).any Edge.callerVisible)
      (step : f.reborrow key scope access = some next) (rest : CallbackBody context next last) :
      CallbackBody context f last
  | finish (step : f.finish key (.reborrow scope) = some next) (rest : CallbackBody context next last) :
      CallbackBody context f last
  /-- An ordinary getter returns a borrow, which the callback can use after
  the getter returns. Only its receiver and actual lender stay borrowed
  through the result's last use. Its original arguments are released. -/
  | ordinaryPresent (began : beginCall context f invocation = some (call, reserved))
      (ordinary : call.selection.delivery = .ordinary)
      (entered : Deliver context call reserved live)
      (returned : releaseArguments live call = some ready)
      (rest : CallbackBody context ready last) : CallbackBody context f last
  | endOrdinary (ended : ComProof.Borrow.Call.endOrdinary f key = some next)
      (rest : CallbackBody context next last) : CallbackBody context f last
  /-- Error and successful optional absence leave no ordinary result borrow. -/
  | ordinaryEmpty (began : beginCall context f invocation = some (call, reserved))
      (ordinary : call.selection.delivery = .ordinary)
      (empty : ordinaryWithoutBorrow context call status = true)
      (ended : returnFrom reserved call = some next) (rest : CallbackBody context next last) :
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
      (beforeDelivery : localSteps call f prepare = some prepared)
      (entered : Deliver context call prepared running)
      (callback : CallbackBody context running busy)
      (closed : busy.finish prepared.next (.result call.selection.grant .callback) = some finished)
      (afterDelivery : localSteps call finished cleanup = some joined)
      (ended : returnFrom joined call = some after) :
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
  let c := { contextFor s s.grant.lenderObject with
    parameters := fun _ => s.arguments.map fun _ => ⟨.exclusive, false⟩ }
  let (call, reserved) ← beginCall c f s.grant.invocation
  let delivered ← installResult c call reserved
  return (call, delivered)

private def staticRead : Selection := make 0 0 1 .exclusive .shared .shared (root 1 .exclusive).view .ordinary
private def relay (invocation lender : Nat) (v : View) : Selection :=
  { make invocation 2 lender .shared .exclusive .exclusive v .callback with arguments := [some lender] }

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
example : ¬ NormalReturn ctx call f [] .success after := by intro completed; cases completed
example : ¬ NormalReturn ctx call f [a, b] .success after := by intro completed; cases completed
example : ¬ NormalReturn ctx call f [a] (.failure code) after := by intro completed; cases completed

private def scopedCall : Call := ⟨guardedRead, 3, []⟩
private def scopedCtx := contextFor guardedRead 42
private def reserved : Frame := ((beginCall scopedCtx start 5).map Prod.snd).getD start

example : ∃ after, NormalReturn scopedCtx scopedCall reserved [some guardedRead.grant.pair] .success after := by
  exact ⟨_, .present (prepare := []) (cleanup := []) rfl rfl ⟨⟨rfl, ⟨rfl, rfl⟩, rfl, rfl, rfl⟩, rfl⟩ .done rfl rfl rfl⟩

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


/-- Rust: the implementation receives a mutable argument and lends its own
container. Inside the callback, an ordinary getter returns that container's
separately allocated child. No return value extends the mutable input borrow. -/
private def containerView : View := ⟨(Place.root 0).descend [0], 84, both, .shared⟩
private def inspectContainer : Selection :=
  { make 20 0 0 .shared .shared .shared containerView .callback with
    arguments := [some 1], grant.lenderAccess := .shared, grant.slot := ⟨2, 20⟩ }

private def childView : View := ⟨containerView.place.descend [0], 42, both, .shared⟩
private def childOfContainer : Selection :=
  { make 21 5 5 .shared .shared .shared childView .ordinary with
    grant.receiver := containerView.place, grant.receiverObject := 84, grant.lenderAccess := .shared,
    grant.optional := true, grant.identity := ⟨5, 10⟩, grant.pair := ⟨42, 43⟩ }

private def nestedContext : Context where
  selected n := if n == 20 then some inspectContainer else if n == 21 then some childOfContainer else none
  parameters slot := if slot == inspectContainer.grant.slot then [⟨.exclusive, false⟩] else []
  fieldAt edge place := if edge.view.place == containerView.place && place == childView.place then some 42
    else if edge.view.place == Place.root 0 && place == containerView.place then some 84 else none
  results := {
    slots := fun slot => if slot == inspectContainer.grant.slot then some (inspectContainer.grant.declaration .callback)
      else if slot == childOfContainer.grant.slot then some (childOfContainer.grant.declaration .ordinary) else none
    invokedSlot := fun n => if n == 20 then some inspectContainer.grant.slot else if n == 21 then some childOfContainer.grant.slot else none
    granted := fun g d => (g = inspectContainer.grant ∧ d = .callback) ∨ (g = childOfContainer.grant ∧ d = .ordinary)
    identityAt := fun table => if table == 42 then some signature else if table == 43 then some ⟨5, 10⟩ else none }

private def outerCall : Call := ⟨inspectContainer, 3, [(1, 4)]⟩
private def innerCall : Call := ⟨childOfContainer, 6, []⟩
private def outerReserved := ((beginCall nestedContext start 20).map Prod.snd).get!
private def containerLive := (installResult nestedContext outerCall outerReserved).get!
private def innerReserved := ((beginCall nestedContext containerLive 21).map Prod.snd).get!
private def childLive := (installResult nestedContext innerCall innerReserved).get!

private theorem outerDelivered : Deliver nestedContext outerCall outerReserved containerLive :=
  ⟨⟨rfl, Or.inl ⟨rfl, rfl⟩, rfl, rfl, rfl⟩, rfl⟩
private theorem childDelivered : Deliver nestedContext innerCall innerReserved childLive :=
  ⟨⟨rfl, Or.inr ⟨rfl, rfl⟩, rfl, rfl, rfl⟩, rfl⟩

set_option maxHeartbeats 1000000 in
/-- A worker reads the ordinary child after the inner method returns. Its
outstanding reborrow prevents ending the child; the live child prevents
returning the outer callback. The caller regains its argument on final return. -/
example : ∃ after, Completed nestedContext 20 start [some inspectContainer.grant.pair] .success after ∧
    (after.reborrow 1 .ordinary .exclusive).isSome := by
  let joined := ((childLive.reborrow 7 .worker .shared).get!.finish 8 (.reborrow .worker)).get!
  have body : CallbackBody nestedContext containerLive (endOrdinary joined 7).get! := by
    exact .ordinaryPresent (invocation := 21) (call := innerCall) (reserved := innerReserved) rfl rfl childDelivered rfl
      (.reborrow (key := 7) (scope := .worker) (access := .shared) rfl rfl
        (.finish (key := 8) (scope := .worker) rfl (.endOrdinary (key := 7) rfl .done)))
  exact ⟨_, ⟨outerCall, outerReserved, rfl, .present (prepare := []) (cleanup := []) rfl rfl outerDelivered body rfl rfl rfl⟩, rfl⟩

example : (childLive.finish 5 (.result inspectContainer.grant .callback)).isNone ∧
    (endOrdinary (childLive.reborrow 7 .worker .shared).get! 7).isNone := ⟨rfl, rfl⟩

set_option maxHeartbeats 1000000 in
/-- Successful absence on an optional ordinary getter creates no child edge. -/
example : ∃ after, Completed nestedContext 20 start [some inspectContainer.grant.pair] .success after := by
  exact ⟨_, ⟨outerCall, outerReserved, rfl, .present (prepare := []) (cleanup := []) rfl rfl outerDelivered
    (.ordinaryEmpty (invocation := 21) (call := innerCall) (reserved := innerReserved) (status := .success) rfl rfl rfl rfl .done)
    rfl rfl rfl⟩⟩

/-- A nested getter with a separate receiver and no arguments cannot borrow
the outer implementation's private ComMut, even with the same signed pair. -/
private def hiddenArgument := make 23 2 4 .shared .shared .shared (root 1 .exclusive).view .ordinary
private def hiddenCall : Call := ⟨hiddenArgument, 6, []⟩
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

/-- For inner native failure a direct getter cannot return normally. An
otherwise identical Result-returning getter can hand Err to its caller. -/
example :
    ordinaryWithoutBorrow nestedContext innerCall (.failure 7) = false ∧
    ordinaryWithoutBorrow { nestedContext with returnsResult := (· == childOfContainer.grant.slot) }
      innerCall (.failure 7) = true := ⟨rfl, rfl⟩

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
    ∃ after, Completed ctx 22 start [some s.grant.pair] .success after ∧
      (after.reborrow 1 .ordinary .exclusive).isSome := by
  dsimp only
  refine ⟨_, ⟨_, _, rfl, .present (prepare := [.borrow 4 .worker .shared]) (cleanup := [.finish 5 .worker])
    rfl rfl ⟨⟨rfl, ⟨rfl, rfl⟩, rfl, rfl, rfl⟩, rfl⟩ .done rfl rfl rfl⟩, rfl⟩

end ComProof.Borrow.Call
