import ComProof.Shared
import ComProof.Output

/-!
# Shared custody at one allocation

The native producer declares a transferred credit or a held weak token and
supplies matching backing. This module composes the checked wire decision
with the existing local count transition. A symbolic key denotes the object or control word for the modeled lifetime, including retained expired
storage. The shared header remains the same when another image operates on it.
The frame describes a count step, before any separate destructor side effects.
-/

namespace ComProof.SharedCustody

/-- Snapshots indexed by the allocation word. -/
abbrev World := Nat → Shared.State

/-- One existing count step at its allocation key. -/
structure StepAt (limit key : Nat) (action : Shared.Action) (before after : World) : Prop where
  /-- The shared engine determines the selected allocation's count effect. -/
  localStep : Shared.Step limit (before key) action (after key)
  /-- This count step affects only the selected key. -/
  frame : ∀ other, other ≠ key → after other = before other

/-- Replace the selected allocation snapshot. -/
def update (before : World) (key : Nat) (next : Shared.State) : World :=
  fun other => if other = key then next else before other

/-- Embed a lawful local event and retain all other snapshots. -/
theorem StepAt.ofLocal (step : Shared.Step limit (before key) action next) :
    StepAt limit key action before (update before key next) := by
  refine ⟨?_, ?_⟩
  · simpa [update] using step
  · intro other different
    simp [update, different]

/-- The frame lifts local validity preservation pointwise. -/
theorem StepAt.preserves (step : StepAt limit key action before after)
    (valid : ∀ object, Shared.Valid limit (before object)) : ∀ object, Shared.Valid limit (after object) := by
  intro object
  by_cases same : object = key
  · subst object
    exact Shared.step_valid step.localStep (valid key)
  · rw [step.frame object same]
    exact valid object

private theorem local_release_decrements (step : Shared.Step limit before .releaseStrong after) :
    after.strong + 1 = before.strong := by
  cases step with
  | releaseStrong owner =>
    rw [Shared.State.strong_closeIfLast]
    unfold Shared.State.strong
    simp only
    omega

/-- A release consumes one strong credit at the selected allocation. -/
theorem StepAt.release_decrements (step : StepAt limit key .releaseStrong before after) :
    (after key).strong + 1 = (before key).strong :=
  local_release_decrements step.localStep

/-- Clone, including a cloned child and a same-exact query, retains the very
pair supplied by the live ordinary owner. `retainStrong` itself requires this owner. -/
structure CloneStrong (limit : Nat) (source : Wire.PresentPair) (before : World)
    (result : Wire.PresentPair) (after : World) : Prop where
  original : result = source
  retained : StepAt limit source.objectWord .retainStrong before after

/-- Checked selection and copied-field decoding run preflight before obtaining
a new credit. The operation's borrowed ordinary owner must exist on either path. -/
inductive StrongAcquisition (limit : Nat) (source : Wire.PresentPair)
    (checked : Except Wire.Error Wire.PresentPair) (before : World) :
    Except Wire.Error Wire.PresentPair → World → Prop where
  | reject (live : 0 < (before source.objectWord).owners) (failed : checked = .error e) :
      StrongAcquisition limit source checked before (.error e) before
  | acquire (passed : checked = .ok result) (sameObject : result.objectWord = source.objectWord)
      (retained : StepAt limit source.objectWord .retainStrong before after) :
      StrongAcquisition limit source checked before (.ok result) after

theorem StrongAcquisition.ordinary_source
    (acq : StrongAcquisition limit source checked before result after) :
    0 < (before source.objectWord).owners := by
  cases acq with
  | reject live _ => exact live
  | acquire _ _ step =>
    have h := step.localStep
    generalize before source.objectWord = first at h ⊢
    generalize after source.objectWord = next at h
    cases h <;> assumption

theorem StrongAcquisition.rejected (acq : StrongAcquisition limit source checked before (.error e) after) :
    checked = .error e ∧ after = before := by cases acq <;> exact ⟨‹_›, rfl⟩

theorem StrongAcquisition.retained (acq : StrongAcquisition limit source checked before (.ok pair) after) :
    pair.objectWord = source.objectWord ∧ checked = .ok pair ∧
      StepAt limit source.objectWord .retainStrong before after := by
  cases acq <;> exact ⟨‹_›, ‹_›, ‹_›⟩

theorem StepAt.retain_counts (step : StepAt limit key .retainStrong before after) :
    (after key).strong = (before key).strong + 1 ∧ (after key).weak = (before key).weak := by
  have localStep := step.localStep
  generalize before key = first at localStep ⊢
  generalize after key = next at localStep ⊢
  cases localStep
  exact ⟨by simp [Shared.State.strong, Nat.add_right_comm], rfl⟩

/-- The statically known source and target signatures choose same-view clone,
fixed root lookup or dynamic selection. Only the latter can reject a facet. -/
def selectStrong (tables : Wire.InterfaceTables identityAt) (source : Shared.SharedBorrow identityAt signed)
    (requested : Wire.Identity) : Except Wire.Error Wire.PresentPair :=
  if requested = signed then .ok source.pair
  else if requested = Wire.iunknown then .ok (tables.erase source.pair)
  else Wire.selectSharedView identityAt tables requested source.pair

abbrev QueryStrong (limit : Nat) (tables : Wire.InterfaceTables identityAt)
    (source : Shared.SharedBorrow identityAt signed) (requested : Wire.Identity) :=
  StrongAcquisition limit source.pair (selectStrong tables source requested)

theorem successful_query_retains_original {tables : Wire.InterfaceTables identityAt}
    {source : Shared.SharedBorrow identityAt signed}
    (query : QueryStrong limit tables source requested before (.ok pair) after) :
    identityAt pair.tableWord = some requested ∧ pair.objectWord = source.pair.objectWord ∧
    StepAt limit source.pair.objectWord .retainStrong before after := by
  obtain ⟨origin, chosen, retained⟩ := query.retained
  refine ⟨?_, origin, retained⟩
  unfold selectStrong at chosen
  split at chosen
  · rename_i same
    cases chosen
    exact same ▸ source.exactIdentity
  · split at chosen
    · rename_i root
      cases chosen
      exact root ▸ tables.iunknownIdentity _
    · exact (Wire.selected_view_keeps_origin _ chosen).2

abbrev DecodeStrong (limit : Nat) (borrow : Shared.SharedBorrow identityAt expected) (values depth : Nat) :=
  StrongAcquisition limit borrow.pair ((Shared.spendDecodedValue values depth).map fun _ => borrow.pair)

theorem shared_borrow_retains_original (borrow : Shared.SharedBorrow identityAt expected)
    (decode : DecodeStrong limit borrow values depth before (.ok pair) after) :
    pair = borrow.pair ∧ StepAt limit borrow.pair.objectWord .retainStrong before after := by
  obtain ⟨_, checked, retained⟩ := decode.retained
  cases h : Shared.spendDecodedValue values depth <;> simp [h, Except.map] at checked
  exact ⟨checked.symm, retained⟩

/-- Checked retain requires a source credit of the appropriate kind. A weak
source may keep an expired control alive. -/
inductive RetainCredit where
  | strong
  | weak

/-- Today's successful count step, shared with the infallible wrappers. -/
def RetainCredit.action : RetainCredit → Shared.Action
  | .strong => .retainStrong
  | .weak => .retainWeak

/-- The caller retains the relevant owner or token throughout the call. -/
def RetainCredit.held : RetainCredit → Shared.State → Prop
  | .strong, state => 0 < state.owners
  | .weak, state => 0 < state.weakOwners

/-- The native limit includes implicit and pending credits. -/
def RetainCredit.count : RetainCredit → Shared.State → Nat
  | .strong, state => state.strong
  | .weak, state => state.weak

/-- A fallible retain changes only its selected count on success. Exhaustion
publishes no new credit and preserves the entire world. -/
inductive CheckedRetain (limit key : Nat) (credit : RetainCredit) (before : World) :
    Except Wire.Error Unit → World → Prop where
  | retained (held : credit.held (before key)) (step : StepAt limit key credit.action before after) :
      CheckedRetain limit key credit before (.ok ()) after
  | exhausted (held : credit.held (before key)) (full : limit ≤ credit.count (before key)) :
      CheckedRetain limit key credit before (.error .retainExhausted) before

/-- The successful outcome uses exactly the existing framed retain step. -/
theorem CheckedRetain.retained_step
    (retain : CheckedRetain limit key credit before (.ok ()) after) :
    StepAt limit key credit.action before after := by
  cases retain with | retained _ step => exact step

/-- A refused checked retain keeps every existing credit. -/
theorem CheckedRetain.refusal_preserves_world
    (retain : CheckedRetain limit key credit before (.error error) after) :
    after = before := by cases retain; rfl

/-- The retained owner and the temporary dispatch borrow name the same object.
The borrow uses the selected persistence table. -/
structure SaveRootViews where
  owner : Wire.PresentPair
  dispatch : Wire.PresentPair

/-- Ordered signed identities from one admitted registration. Registration
has checked the class GUID, schema, slot zero and the required persistence
member. Table addresses play no part in the subsequent comparison. -/
structure PersistenceClass where
  members : List Wire.Identity
  unique : (members.map (·.iid)).Nodup
  persistable : Wire.Identity
  registered : persistable ∈ members

/-- The first failing required member determines the error. Lookup uses
the live allocation's tables, independently of their order and addresses. -/
def checkRequired (live : Wire.InterfaceTables identityAt) (object : Nat) :
    List Wire.Identity → Except Wire.Error Unit
  | [] => .ok ()
  | member :: rest =>
    match live.lookup object member with
    | .error error => .error error
    | .ok _ => checkRequired live object rest

/-- An admitted set of required lookups supplies a table for each member. -/
theorem checkRequired.select {live : Wire.InterfaceTables identityAt}
    {members : List Wire.Identity} (checked : checkRequired live object members = .ok ())
    (member : signed ∈ members) : ∃ table, live.lookup object signed = .ok table := by
  induction members with
  | nil => simp at member
  | cons first rest ih =>
    cases located : live.lookup object first with
    | error error => simp [checkRequired, located] at checked
    | ok table =>
      rcases List.mem_cons.mp member with eq | later
      · exact ⟨table, eq.symm ▸ located⟩
      · exact ih (by simpa [checkRequired, located] using checked) later

/-- With one entry per IID, the native length equality after all required
lookups succeed is equivalent to excluding every extra live member. -/
def PersistenceClass.covers (registration : PersistenceClass)
    (live : Wire.InterfaceTables identityAt) (object : Nat) : Prop :=
  ∀ iid, (live.entry object iid).isSome → iid ∈ registration.members.map (·.iid)

/-- Admission needs both the ordered signature checks and exact membership. -/
def PersistenceClass.matches (registration : PersistenceClass)
    (live : Wire.InterfaceTables identityAt) (object : Nat) : Prop :=
  checkRequired live object registration.members = .ok () ∧ registration.covers live object

/-- Required errors precede extra members. Native code -4 is NC_E_INVALID_ARG. -/
inductive PersistenceClass.Refusal (registration : PersistenceClass)
    (live : Wire.InterfaceTables identityAt) (object : Nat) : Wire.Error → Prop where
  | required (failed : checkRequired live object registration.members = .error error) :
      registration.Refusal live object error
  | extra (checked : checkRequired live object registration.members = .ok ())
      (unexpected : ¬ registration.covers live object) :
      registration.Refusal live object (.native 4)

/-- Every mismatch refuses before a retain, even when persistence lookup works. -/
theorem PersistenceClass.refuse_mismatch {registration : PersistenceClass}
    {live : Wire.InterfaceTables identityAt} (mismatch : ¬ registration.matches live object) :
    ∃ error, registration.Refusal live object error := by
  cases checked : checkRequired live object registration.members with
  | error error => exact ⟨error, .required checked⟩
  | ok => exact ⟨.native 4, .extra checked (fun covered => mismatch ⟨checked, covered⟩)⟩

/-- Dispatch uses the current allocation's signed persistence member. -/
theorem PersistenceClass.select (registration : PersistenceClass)
    (live : Wire.InterfaceTables identityAt) (source : Wire.PresentPair)
    (matched : registration.matches live source.objectWord) :
    ∃ dispatch, Wire.selectSharedView identityAt live registration.persistable source = .ok dispatch := by
  obtain ⟨table, found⟩ := checkRequired.select matched.1 registration.registered
  exact ⟨{ source with tableWord := table }, by simp [Wire.selectSharedView, found, Except.map]⟩

/-- Shared discovery first checks its entry limits and verifies the registered
class against the live catalog. A missing, stale or extra member refuses
before retain. Graph and class admission are premises of custody. The host
opens the serializer after discovery succeeds.
The later dispatch uses the admitted member without another ownership credit. -/
inductive SaveRoot (limit : Nat) (registration : PersistenceClass)
    (live : Wire.InterfaceTables identityAt) (root : Shared.SharedBorrow identityAt Wire.iunknown)
    (limits : Shared.RootLimits) (before : World) :
    Except Wire.Error SaveRootViews → World → Prop where
  | gateRefused (held : 0 < (before root.pair.objectWord).owners)
      (gate : Shared.checkGraphRoot limits = .error error) :
      SaveRoot limit registration live root limits before (.error error) before
  | classRefused (held : 0 < (before root.pair.objectWord).owners)
      (gate : Shared.checkGraphRoot limits = .ok ())
      (refused : registration.Refusal live root.pair.objectWord error) :
      SaveRoot limit registration live root limits before (.error error) before
  | exhausted (gate : Shared.checkGraphRoot limits = .ok ())
      (matched : registration.matches live root.pair.objectWord)
      (retain : CheckedRetain limit root.pair.objectWord .strong before (.error error) after) :
      SaveRoot limit registration live root limits before (.error error) after
  | admitted (gate : Shared.checkGraphRoot limits = .ok ())
      (matched : registration.matches live root.pair.objectWord)
      (retain : CheckedRetain limit root.pair.objectWord .strong before (.ok ()) after)
      (selected : Wire.selectSharedView identityAt live registration.persistable root.pair = .ok dispatch) :
      SaveRoot limit registration live root limits before (.ok ⟨root.pair, dispatch⟩) after

/-- Once the entry gate passes, any catalog mismatch has a refusal
transition even if a checked retain would also fail at this count. -/
theorem SaveRoot.of_mismatch {before : World} {registration : PersistenceClass}
    {live : Wire.InterfaceTables identityAt}
    {root : Shared.SharedBorrow identityAt Wire.iunknown}
    (held : 0 < (before root.pair.objectWord).owners)
    (gate : Shared.checkGraphRoot limits = .ok ())
    (mismatch : ¬ registration.matches live root.pair.objectWord) :
    ∃ error, SaveRoot limit registration live root limits before (.error error) before := by
  obtain ⟨error, refused⟩ := PersistenceClass.refuse_mismatch mismatch
  exact ⟨error, .classRefused held gate refused⟩

/-- A successful retain after class admission always has a dispatch view. -/
theorem SaveRoot.of_retain {registration : PersistenceClass}
    {live : Wire.InterfaceTables identityAt}
    {root : Shared.SharedBorrow identityAt Wire.iunknown}
    (gate : Shared.checkGraphRoot limits = .ok ()) (matched : registration.matches live root.pair.objectWord)
    (retain : CheckedRetain limit root.pair.objectWord .strong before (.ok ()) after) :
    ∃ dispatch, SaveRoot limit registration live root limits before (.ok ⟨root.pair, dispatch⟩) after := by
  obtain ⟨dispatch, selected⟩ := registration.select live root.pair matched
  exact ⟨dispatch, .admitted gate matched retain selected⟩

/-- Successful dispatch preserves the source pair and uses the same object
with the registered signature. One framed count step accounts for the retain. -/
theorem SaveRoot.preserves_views {identityAt : Nat → Option Wire.Identity}
    {registration : PersistenceClass}
    {live : Wire.InterfaceTables identityAt}
    {root : Shared.SharedBorrow identityAt Wire.iunknown}
    (save : SaveRoot limit registration live root limits before (.ok views) after) :
    views.owner = root.pair ∧ views.dispatch.objectWord = root.pair.objectWord ∧
      identityAt views.dispatch.tableWord = some registration.persistable ∧
      StepAt limit root.pair.objectWord .retainStrong before after := by
  cases save with
  | admitted _ _ retain selected =>
    have exactView := Wire.selected_view_keeps_origin _ selected
    exact ⟨rfl, exactView.1, exactView.2, retain.retained_step⟩

/-- Discovery acquires exactly one strong credit at the source and leaves its
weak count and every other allocation unchanged. -/
theorem SaveRoot.retain_counts (save : SaveRoot limit registration live root limits before (.ok views) after) :
    (after root.pair.objectWord).strong = (before root.pair.objectWord).strong + 1 ∧
      (after root.pair.objectWord).weak = (before root.pair.objectWord).weak ∧
      ∀ other, other ≠ root.pair.objectWord → after other = before other := by
  have retain := save.preserves_views.2.2.2
  exact ⟨retain.retain_counts.1, retain.retain_counts.2, retain.frame⟩

/-- Gate refusal, catalog refusal and checked count exhaustion keep
the entire count world unchanged. -/
theorem SaveRoot.refusal_preserves_world (save : SaveRoot limit registration live root limits before (.error error) after) :
    after = before := by
  cases save with
  | gateRefused | classRefused => rfl
  | exhausted _ _ retain => exact retain.refusal_preserves_world

/-- A downgrade borrows the strong source; its weaker low-level operation alone
also allows weak-only anchors and cannot establish this precondition. -/
structure Downgrade (limit : Nat) (source : Wire.PresentPair) (before : World)
    (control : Nat) (after : World) : Prop where
  live : 0 < (before source.objectWord).owners
  original : control = source.objectWord
  retained : StepAt limit source.objectWord .retainWeak before after

/-- Downgrade carries the strong producer's signed membership to the retained
control. An alternate incoming table may implement the same signed interface. -/
def Downgrade.observer {control : Nat} {tables : Wire.InterfaceTables identityAt}
    (source : Shared.SharedBorrow identityAt signed)
    (retained : Downgrade limit source.pair before control after)
    (member : ∃ table, tables.lookup source.pair.objectWord signed = .ok table) :
    Shared.WeakBorrow tables signed :=
  ⟨control, retained.original.symm ▸ member⟩

/-- Acquire a weak token after the preceding fallible check. A successful
typed operation borrows a genuine explicit token at this control through
its check and any retain. The infallible retain is represented only by its successful step. -/
inductive WeakAcquisition (limit control : Nat) (checked : Except Wire.Error Unit)
    (before : World) : Except Wire.Error Nat → World → Prop where
  /-- Failed preflight leaves the count world untouched. -/
  | rejected (failed : checked = .error error) (liveToken : 0 < (before control).weakOwners) :
      WeakAcquisition limit control checked before (.error error) before
  /-- Retain and return a weak credit on the source control. -/
  | acquired (passed : checked = .ok ()) (liveToken : 0 < (before control).weakOwners)
      (retained : StepAt limit control .retainWeak before after) :
      WeakAcquisition limit control checked before (.ok control) after

/-- A successful acquisition returns the retained control and frames all
other allocations for this count step. -/
theorem WeakAcquisition.acquired_effect {control : Nat}
    (acquisition : WeakAcquisition limit control checked before (.ok owner) after) :
    owner = control ∧ (after control).strong = (before control).strong ∧
      (after control).weak = (before control).weak + 1 ∧
      ∀ other, other ≠ control → after other = before other := by
  cases acquisition with
  | acquired _ _ retained =>
      obtain ⟨strong, weak⟩ := Shared.retain_weak_counts retained.localStep
      exact ⟨rfl, strong, weak, retained.frame⟩

/-- A rejected preflight returns its original error and changes no counts. -/
theorem WeakAcquisition.rejected_effect {control : Nat}
    (acquisition : WeakAcquisition limit control checked before (.error error) after) :
    checked = .error error ∧ after = before := by
  cases acquisition with
  | rejected failed _ => exact ⟨failed, rfl⟩

/-- Both typed outcomes require the source token to stay live. -/
theorem WeakAcquisition.source_retained {control : Nat}
    (acquisition : WeakAcquisition limit control checked before result after) :
    0 < (before control).weakOwners := by
  cases acquisition <;> assumption

/-- A copied-value decode checks its depth and value budget before retaining
the control block named by its typed weak borrow source. -/
abbrev DecodeWeak {tables : Wire.InterfaceTables identityAt} (limit : Nat) (borrow : Shared.WeakBorrow tables expected)
    (budget : Except Wire.Error Unit) (before : World) :=
  WeakAcquisition limit borrow.control budget before

/-- The fixture can check a raw weak borrow before exercising the typed decoder.
A rejected borrowed proposal transfers no credit and never reaches the decoder. -/
def decodeFixtureWeak (limit : Nat) (tables : Wire.InterfaceTables identityAt)
    (expected : Wire.Identity) (raw : Option Nat) (budget : Except Wire.Error Unit)
    (before : World) (result : Except Wire.Error Nat) (after : World) : Prop :=
  match Shared.weakBorrowFromRaw tables expected raw with
  | .error error => result = .error error ∧ after = before
  | .ok borrow => DecodeWeak limit borrow budget before result after

/-- Both known identities avoid a search because the weak result carries only a control word. -/
def checkWeakQuery (source : Shared.WeakBorrow tables sourceIdentity) (requested : Wire.Identity) :
    Except Wire.Error Unit :=
  if requested = sourceIdentity ∨ requested = Wire.iunknown then .ok ()
  else (tables.lookup source.control requested).map (fun _ => ())

abbrev QueryWeak {tables : Wire.InterfaceTables identityAt} (limit : Nat) (source : Shared.WeakBorrow tables sourceIdentity)
    (requested : Wire.Identity) (before : World) :=
  WeakAcquisition limit source.control (checkWeakQuery source requested) before

theorem QueryWeak.exact_identity {tables : Wire.InterfaceTables identityAt}
    {source : Shared.WeakBorrow tables sourceIdentity}
    (query : QueryWeak limit source requested before (.ok owner) after) :
    ∃ table, tables.lookup source.control requested = .ok table ∧ identityAt table = some requested := by
  have membership : ∃ table, tables.lookup source.control requested = .ok table := by
    by_cases static : requested = sourceIdentity ∨ requested = Wire.iunknown
    · rcases static with rfl | rfl
      · exact source.exact
      · exact ⟨_, tables.lookup_iunknown _⟩
    · cases query with
      | acquired passed _ _ =>
        cases choice : tables.lookup source.control requested with
        | error => simp [checkWeakQuery, static, choice, Except.map] at passed
        | ok table => exact ⟨table, rfl⟩
  obtain ⟨table, found⟩ := membership
  exact ⟨table, found, tables.exactTable found⟩

/-- Consuming weak erasure moves its existing credit and one-word control.
No counter or interface table lookup runs on this path. -/
def intoIUnknown (borrow : Shared.WeakBorrow tables signed) : Shared.WeakBorrow tables Wire.iunknown :=
  ⟨borrow.control, tables.iunknownVtable borrow.control, tables.lookup_iunknown borrow.control⟩

theorem weak_erasure_moves_credit (borrow : Shared.WeakBorrow tables signed) (before : World)
    (live : 0 < (before borrow.control).weakOwners) :
    (intoIUnknown borrow).control = borrow.control ∧ 0 < (before (intoIUnknown borrow).control).weakOwners :=
  ⟨rfl, live⟩

/-- An expired weak source can acquire another token at the same address
while the strong count remains zero. -/
theorem expired_weak_query_preserves_control {tables : Wire.InterfaceTables identityAt}
    {source : Shared.WeakBorrow tables sourceIdentity}
    (query : QueryWeak limit source requested before (.ok owner) after)
    (expired : (before source.control).strong = 0) :
    owner = source.control ∧ (after source.control).strong = 0 ∧
      (after source.control).weak = (before source.control).weak + 1 ∧
      ∀ other, other ≠ source.control → after other = before other := by
  obtain ⟨same, strong, weak, frame⟩ := query.acquired_effect
  exact ⟨same, strong.trans expired, weak, frame⟩

/-- Stages of a single result transfer in the caller. -/
inductive Settlement where
  | inFlight
  | published
  | released
  | noTransfer
  deriving DecidableEq, Repr

/-- An invocation ID is scoped to its issuing host. Its receipt is ghost state;
the native caller's local ownership implements the consumption. -/
abbrev Invocation := Nat × Nat
abbrev Receipts := Invocation → Settlement

inductive SettleAt (id : Invocation) (receipts : Receipts) : Settlement → Receipts → Prop where
  | settle (openCall : receipts id = .inFlight) (terminal : phase ≠ .inFlight) :
      SettleAt id receipts phase (fun key => if key = id then phase else receipts key)

theorem SettleAt.finished {id : Invocation} (step : SettleAt id before phase after) : after id = phase ∧ phase ≠ .inFlight := by
  cases step <;> simp_all

theorem SettleAt.other_call {id : Invocation} (step : SettleAt id before phase after) (other : key ≠ id) : after key = before key := by
  cases step <;> simp_all

theorem SettleAt.no_replay {id : Invocation} (step : SettleAt id before phase after) : ¬ SettleAt id after again later := by
  intro second
  cases second with
  | settle openCall => exact step.finished.2 (step.finished.1.symm.trans openCall)

/-- A factory call with a status-selected raw shared owner. -/
structure FactoryCall where
  invocation : Invocation
  /-- Exact identity lookup for readable table prefixes. -/
  identityAt : Nat → Option Wire.Identity
  /-- The factory's expected signed interface. -/
  expected : Wire.Identity
  /-- Native status selecting the result union arm. -/
  status : Int32
  /-- The raw owner words, read only when the owner arm is active. -/
  read : Unit → Wire.RawPair
  /-- The implementation declares the credit moved by the active owner arm. -/
  transfers : Wire.PresentPair → Shared.State → Prop

/-- Select the factory's owner arm and check the exact transferred pair. -/
def FactoryCall.completion (call : FactoryCall) : Wire.ResultCompletion :=
  Wire.completeNativeFactory call.identityAt call.expected call.status call.read

/-- The producer supplies an already counted credit for the active raw owner,
including a complete transfer whose signed interface is rejected. -/
structure FactoryTransferReady (call : FactoryCall) (commonBacking : Nat → Prop)
    (original : Wire.PresentPair) (before : World) : Prop where
  /-- The nonnegative status selects the union's owner arm. -/
  active : ∃ code : Nat, call.status.toInt = .ofNat code
  /-- Both reported words must be present and match the original pair. -/
  pairPresent : (call.read ()).tryIntoPresent = .ok original
  /-- This invocation transfers its already counted credit. -/
  credit : call.transfers original (before original.objectWord)
  /-- The selected snapshot includes an ordinary owner for this transfer. -/
  counted : 0 < (before original.objectWord).owners
  /-- The producer supplies a genuine shared header at the original address. -/
  backing : commonBacking original.objectWord

/-- Settlement of the genuine owner carried by a rejected factory arm. -/
structure FactoryRejection (call : FactoryCall) (commonBacking : Nat → Prop) (limit : Nat)
    (original : Wire.PresentPair) (receipts : Receipts) (before after : World) (settled : Receipts) : Prop where
  once : SettleAt call.invocation receipts .released settled
  /-- The active raw arm supplied a genuine credit. -/
  transfer : FactoryTransferReady call commonBacking original before
  /-- Actual wire rejection named this original owner for cleanup. -/
  rejected : ∃ error, call.completion = .rejected error (some (.shared original))
  /-- Rejection consumes that credit through the selected allocation. -/
  release : StepAt limit original.objectWord .releaseStrong before after

/-- A rejected complete factory transfer owes one release on the original
allocation. The frame ends at the count step, before destructor effects. -/
theorem settle_rejected_factory_transfer (ready : FactoryTransferReady call commonBacking original before)
    (rejected : call.completion = .rejected error (some (.shared original)))
    (openCall : receipts call.invocation = .inFlight) :
    ∃ after settled, FactoryRejection call commonBacking limit original receipts before after settled ∧
      (after original.objectWord).strong + 1 = (before original.objectWord).strong ∧
      ∀ other, other ≠ original.objectWord → after other = before other := by
  let release := StepAt.ofLocal (Shared.Step.releaseStrong (limit := limit) ready.counted)
  exact ⟨_, _, ⟨.settle openCall (by decide), ready, ⟨error, rejected⟩, release⟩, release.release_decrements, release.frame⟩

/-- A generated method returns a typed strong owner. A successful optional
slot carries a tag and its active payload. A declared error carries only its code. -/
structure TypedSharedCall where
  /-- Whether the declared shared slot permits absence. -/
  optional : Bool
  /-- The declared delivery supplies an error or a reader for the active owner. -/
  result : Wire.Delivery (Unit → (Wire.OwnerSlot.shared optional).ResultWire)
  /-- Companion outputs in caller acquisition order. -/
  prefixes : List Output.Prefix
  /-- The producer declares the credit moved by this call's active slot. -/
  transfers : Wire.PresentPair → Shared.State → Prop

/-- The outer tag and any optional absence select the typed owner before companion buffers. -/
def TypedSharedCall.readResult (call : TypedSharedCall) : Wire.ResultCompletion :=
  call.result.complete (Wire.completeNativeOwner (.shared call.optional))

/-- The generated caller keeps the typed result local until the whole group is ready. -/
def TypedSharedCall.completion (call : TypedSharedCall) : Output.Completion :=
  Output.complete call.readResult call.prefixes

/-- A present typed slot transfers its existing credit. The
producer supplies the signed view and shared backing at the original object. -/
structure TypedTransferReady (call : TypedSharedCall) (commonBacking : Nat → Prop)
    (original : Wire.PresentPair) (before : World) : Prop where
  /-- The active result selects this exact pair. -/
  accepted : call.readResult = .accepted (some (.owned (.shared original)))
  /-- The producer moves this invocation's credit on the original allocation. -/
  credit : call.transfers original (before original.objectWord)
  /-- The transferred credit is included in that allocation's ordinary owners. -/
  counted : 0 < (before original.objectWord).owners
  /-- The original allocation carries a genuine shared header. -/
  backing : commonBacking original.objectWord

/-- A registration binds its stable issuing host, callable and signed root.
The reader abstracts the active C union arm. The bootstrap's typed result
supplies the table signature and credit at the original allocation. -/
structure Registration (identityAt : Nat → Option Wire.Identity) where
  issuer : Nat
  root : Wire.Identity
  tables : Wire.InterfaceTables identityAt
  status : Nat → Int32
  read : Nat → Unit → Wire.PresentPair
  signed : ∀ invocation, Wire.classifyNativeStatus (status invocation) = .success →
    identityAt (read invocation ()).tableWord = some root
  member : ∀ invocation, Wire.classifyNativeStatus (status invocation) = .success →
    ∃ implementationTable, tables.lookup (read invocation ()).objectWord root = .ok implementationTable
  transfers : Nat → Wire.PresentPair → Shared.State → Prop

structure BoundRoot (identityAt : Nat → Option Wire.Identity) (expected : Wire.Identity) where
  registration : Registration identityAt
  exact : registration.root = expected

def bindRoot (r : Registration identityAt) (expected : Wire.Identity) :
    Except Wire.Error (BoundRoot identityAt expected) :=
  if r.root.iid ≠ expected.iid then .error .wrongIdentity
  else if exact : r.root = expected then .ok ⟨r, exact⟩ else .error .staleDigest

inductive FactoryView where
  | typed
  | erased

/-- The host forwards the original signed status, including positive success.
Negative status selects no owner. A generated success uses the exact incoming
pair or selects the implementation’s IUnknown vtable at index zero on that allocation for erased dispatch. -/
def BoundRoot.acquire (b : BoundRoot identityAt expected)
    (invocation : Nat) (view : FactoryView) : Int32 × Option Wire.PresentPair :=
  let r := b.registration
  let status := r.status invocation
  (status, match Wire.classifyNativeStatus status with
    | .failure _ => none
    | .success =>
      let original := r.read invocation ()
      some (match view with | .typed => original | .erased => r.tables.erase original))

/-- On a bound success the one published owner has the selected pair, unchanged
counts and the receipt of this issuer and invocation. -/
inductive PublishFactory (b : BoundRoot identityAt expected)
    (invocation : Nat) (view : FactoryView) (before : World) (receipts : Receipts) :
    Wire.PresentPair → World → Receipts → Prop where
  | publish (selected : b.acquire invocation view = (status, some result))
      (credit : b.registration.transfers invocation (b.registration.read invocation ())
        (before (b.registration.read invocation ()).objectWord))
      (counted : 0 < (before (b.registration.read invocation ()).objectWord).owners)
      (once : SettleAt (b.registration.issuer, invocation) receipts .published settled) :
      PublishFactory b invocation view before receipts result before settled

theorem bound_factory_returns_implementation_iunknown (b : BoundRoot identityAt expected)
    (success : Wire.classifyNativeStatus (b.registration.status invocation) = .success) :
    let original := b.registration.read invocation ()
    b.acquire invocation .typed = (b.registration.status invocation, some original) ∧
    b.acquire invocation .erased = (b.registration.status invocation,
      some ⟨original.objectWord, b.registration.tables.iunknownVtable original.objectWord⟩) ∧
    identityAt (b.registration.tables.iunknownVtable original.objectWord) = some Wire.iunknown := by
  exact ⟨by simp [BoundRoot.acquire, success], by simp [BoundRoot.acquire, success, Wire.InterfaceTables.erase],
    b.registration.tables.iunknownIdentity _⟩

/-- A native refusal ends this invocation. It cannot publish or release a credit. -/
theorem bound_factory_failure (b : BoundRoot identityAt expected) (invocation : Nat)
    (failed : Wire.classifyNativeStatus (b.registration.status invocation) = .failure code)
    (fresh : receipts (b.registration.issuer, invocation) = .inFlight) :
    b.acquire invocation view = (b.registration.status invocation, none) ∧
      ∃ settled, SettleAt (b.registration.issuer, invocation) receipts .noTransfer settled :=
  ⟨by simp [BoundRoot.acquire, failed], _, .settle fresh (by decide)⟩

/-- Settle one incoming credit using the boundary's custody witness and grouped
completion. Publication and release both end the invocation's custody. -/
inductive TransferStep (completion : Output.Completion) (custody : World → Prop)
    (limit : Nat) (original : Wire.PresentPair) : Settlement → World → Settlement → World → Prop where
  | publish (ready : custody before)
      (completed : completion = .success (some (.owned (.shared original))) counts) :
      TransferStep completion custody limit original .inFlight before .published before
  | reject (ready : custody before)
      (completed : completion = .failure error (some (.shared original)))
      (step : StepAt limit original.objectWord .releaseStrong before after) :
      TransferStep completion custody limit original .inFlight before .released after

/-- A generated typed transfer obtains its custody from the active typed slot. -/
abbrev TypedTransferStep (call : TypedSharedCall) (commonBacking : Nat → Prop) (limit : Nat)
    (original : Wire.PresentPair) :=
  TransferStep call.completion (TypedTransferReady call commonBacking original) limit original

/-- A first bad buffer leaves the complete group unpublished. Release the
typed owner using the credit and object address from the active slot. -/
theorem settle_typed_late_output (ready : TypedTransferReady call commonBacking original before)
    (validEarlier : ∀ buffer ∈ earlier, buffer.Valid)
    (badCheck : Output.checkPrefix bad = .error error)
    (prefixes : call.prefixes = earlier ++ bad :: later) :
    ∃ after, call.completion = .failure error (some (.shared original)) ∧
      TypedTransferStep call commonBacking limit original .inFlight before .released after := by
  have failed : call.completion = .failure error (some (.shared original)) := by
    rw [TypedSharedCall.completion, ready.accepted, prefixes]
    exact Output.complete_first_buffer_error validEarlier badCheck later
  exact ⟨_, failed, .reject ready failed (StepAt.ofLocal (.releaseStrong ready.counted))⟩

/-- Valid companion buffers publish their checked counts and the transferred
pair, leaving the credit on the original allocation. -/
theorem publish_typed_output (ready : TypedTransferReady call commonBacking original before)
    (valid : ∀ buffer ∈ call.prefixes, buffer.Valid) :
    call.completion = .success (some (.owned (.shared original))) (call.prefixes.map Output.Prefix.written) ∧
      TypedTransferStep call commonBacking limit original .inFlight before .published before := by
  have completed := Output.complete_success_iff.mpr ⟨ready.accepted, valid, rfl⟩
  exact ⟨completed, .publish ready completed⟩

/-- Releasing this result decrements one credit on its own key and frames
all other allocation states for this count transition. -/
theorem TransferStep.released_effect (settled : TransferStep completion custody limit original start before .released after) :
    (after original.objectWord).strong + 1 = (before original.objectWord).strong ∧
      ∀ other, other ≠ original.objectWord → after other = before other := by
  cases settled with
  | reject _ _ step => exact ⟨step.release_decrements, step.frame⟩

/-- No later settlement can consume the same transfer after either outcome. -/
theorem no_repeat_settlement (ended : start ≠ .inFlight) :
    ¬ TransferStep completion custody limit original start before next after := by
  intro step
  cases step <;> exact ended rfl

/-- Publication moves the original credit without adding a count. -/
theorem TransferStep.published_keeps_counts
    (settled : TransferStep completion custody limit original start before .published after) : after = before := by
  cases settled
  rfl

/-- Calls without successful complete transfers cannot settle a strong credit. -/
theorem no_untransferred_settlement (noCredit : ¬ custody before) :
    ¬ TransferStep completion custody limit original start before next after := by
  intro step
  cases step with
  | publish ready _ => exact noCredit ready
  | reject ready _ _ => exact noCredit ready

/-- A control address and its modeled allocation lifetime. The epoch is ghost
state distinguishing later storage at a reused address. -/
structure AllocationLifetime where
  control : Nat
  epoch : Nat
  deriving DecidableEq, Repr

/-- One invocation's retained control and exact signed request. -/
structure WeakAttempt where
  invocation : Nat
  lifetime : AllocationLifetime
  expected : Wire.Identity
  deriving DecidableEq, Repr

/-- A call to `ComWeak<T>::upgrade` borrows this control and requests its fixed T.
The lower-level selector also accepts independent identities in its rollback tests. -/
def WeakAttempt.fromBorrow (borrow : Shared.WeakBorrow tables signed) (epoch invocation : Nat) : WeakAttempt :=
  ⟨invocation, ⟨borrow.control, epoch⟩, signed⟩

abbrev PromotionKey := AllocationLifetime × Nat

def WeakAttempt.key (attempt : WeakAttempt) : PromotionKey :=
  (attempt.lifetime, attempt.invocation)

def WeakAttempt.control (attempt : WeakAttempt) : Nat := attempt.lifetime.control

/-- A successful acquisition records which request owns the pending credit.
Settlement removes that credit and keeps a terminal marker for replay safety. -/
inductive PromotionSlot where
  | unused
  | pending (expected : Wire.Identity)
  | settled
  deriving DecidableEq, Repr

abbrev PromotionLedger := PromotionKey → PromotionSlot

/-- The ledger is a proof history over the same numeric runtime counters. -/
structure PromotionState where
  counts : World
  ledger : PromotionLedger

/-- Replace one invocation's ledger entry around one atomic count event. -/
def recordSlot (ledger : PromotionLedger) (key : PromotionKey) (slot : PromotionSlot) :
    PromotionLedger :=
  fun other => if other = key then slot else ledger other

@[simp] theorem recordSlot_self (ledger : PromotionLedger) (key : PromotionKey) (slot : PromotionSlot) :
    recordSlot ledger key slot key = slot := by
  simp [recordSlot]

theorem recordSlot_other (ledger : PromotionLedger) (slot : PromotionSlot) (different : other ≠ key) :
    recordSlot ledger key slot other = ledger other := by
  simp [recordSlot, different]

/-- Each attempted promotion has a real weak borrow source for the named lifetime.
Two simultaneous invocations can borrow the same explicit weak token. The
implementation supplies its immutable interface tables and genuine shared header. -/
structure WeakContext where
  borrowsToken : WeakAttempt → Prop
  activeEpoch : Nat → Option Nat
  identityAt : Nat → Option Wire.Identity
  tables : Wire.InterfaceTables identityAt

/-- The borrow source pins the one active generation at its control for this trace. -/
def WeakContext.hasBorrow (context : WeakContext) (attempt : WeakAttempt) : Prop :=
  context.borrowsToken attempt ∧ context.activeEpoch attempt.control = some attempt.lifetime.epoch

theorem WeakContext.pinned_epoch {context : WeakContext} {first second : WeakAttempt} (a : context.hasBorrow first) (b : context.hasBorrow second)
    (same : first.control = second.control) : first.lifetime.epoch = second.lifetime.epoch := by
  have aEpoch := a.2
  rw [same, b.2] at aEpoch
  exact (Option.some.inj aEpoch).symm

/-- A successful CAS can create a pending entry only for a fresh invocation.
The arithmetic step and entry creation occur together in the model. -/
structure PromotionAcquired (context : WeakContext) (limit : Nat)
    (attempt : WeakAttempt) (before after : PromotionState) : Prop where
  held : context.hasBorrow attempt
  fresh : before.ledger attempt.key = .unused
  step : StepAt limit attempt.control .acquireForUpgrade before.counts after.counts
  recorded : after.ledger = recordSlot before.ledger attempt.key (.pending attempt.expected)

/-- Lookup uses the exact requested interface and can publish or roll back. -/
inductive PromotionResult where
  | published (owner : Wire.PresentPair)
  | rejected (error : Wire.Error)

/-- Only a pending entry for this invocation and request grants a lookup.
Handoff and rollback both consume that entry and mark the invocation settled. -/
inductive FinishPromotion (context : WeakContext) (limit : Nat)
    (attempt : WeakAttempt) (before : PromotionState) : PromotionResult → PromotionState → Prop where
  | handoff
      (held : context.hasBorrow attempt)
      (pending : before.ledger attempt.key = .pending attempt.expected)
      (found : context.tables.lookup attempt.control attempt.expected = .ok table)
      (step : StepAt limit attempt.control .lookupSucceeded before.counts after.counts)
      (recorded : after.ledger = recordSlot before.ledger attempt.key .settled) :
      FinishPromotion context limit attempt before (.published ⟨attempt.control, table⟩) after
  | rollback
      (held : context.hasBorrow attempt)
      (pending : before.ledger attempt.key = .pending attempt.expected)
      (failed : context.tables.lookup attempt.control attempt.expected = .error error)
      (step : StepAt limit attempt.control .lookupFailed before.counts after.counts)
      (recorded : after.ledger = recordSlot before.ledger attempt.key .settled) :
      FinishPromotion context limit attempt before (.rejected error) after

/-- The immutable interface tables already contain T for a lawful typed weak
handle. After acquiring a strong count its own lookup cannot take the rollback path. -/
theorem typed_promotion_cannot_reject (context : WeakContext) (borrow : Shared.WeakBorrow context.tables signed) :
    ¬ FinishPromotion context limit (.fromBorrow borrow epoch invocation) before (.rejected error) after := by
  intro step
  obtain ⟨table, found⟩ := borrow.exact
  cases step with
  | rollback _ _ missing _ _ =>
    change context.tables.lookup borrow.control signed = .error error at missing
    rw [found] at missing
    cases missing

/-- Count and destructor events that do not create or consume a pending credit. -/
def ledgerNeutral : Shared.Action → Prop
  | .retainStrong | .releaseStrong | .retainWeak | .releaseWeak | .finishDestruction => True
  | .acquireForUpgrade | .lookupSucceeded | .lookupFailed => False

/-- An ordinary event uses the existing local count and anchor rules at its
allocation, with no change to the invocation ledger. -/
structure CountDuringPromotion (limit control : Nat) (action : Shared.Action)
    (before after : PromotionState) : Prop where
  /-- Only acquisition or completion may operate on pending credits. -/
  neutral : ledgerNeutral action
  /-- Other allocations keep their count snapshots. -/
  step : StepAt limit control action before.counts after.counts
  /-- Ordinary events leave every invocation's ledger entry unchanged. -/
  ledgerUnchanged : after.ledger = before.ledger

/-- The ordinary event route cannot bypass the invocation ledger for a CAS
or either lookup outcome. -/
theorem promotion_actions_require_ledger {limit control : Nat} {before after : PromotionState} :
    (¬ CountDuringPromotion limit control .acquireForUpgrade before after) ∧
    (¬ CountDuringPromotion limit control .lookupSucceeded before after) ∧
    (¬ CountDuringPromotion limit control .lookupFailed before after) :=
  ⟨fun event => event.neutral, fun event => event.neutral, fun event => event.neutral⟩

theorem expired_cannot_acquire (zero : (before.counts attempt.control).strong = 0) :
    ¬ PromotionAcquired context limit attempt before after :=
  fun acquired => Shared.upgrade_expires_before_lookup zero acquired.step.localStep

theorem PromotionAcquired.creates_entry
    (acquired : PromotionAcquired context limit attempt before after) :
    after.ledger attempt.key = .pending attempt.expected := by
  rw [acquired.recorded, recordSlot_self]

private theorem acquisition_keeps_weak (step : Shared.Step limit before .acquireForUpgrade after) :
    after.weak = before.weak := by
  cases step
  rfl

private theorem handoff_keeps_weak (step : Shared.Step limit before .lookupSucceeded after) :
    after.weak = before.weak := by
  cases step
  rfl

theorem PromotionAcquired.counts (acquired : PromotionAcquired context limit attempt before after) :
    (after.counts attempt.control).strong = (before.counts attempt.control).strong + 1 ∧
      (after.counts attempt.control).weak = (before.counts attempt.control).weak :=
  ⟨(Shared.acquisition_adds_pending_owner acquired.step.localStep).2.1,
    acquisition_keeps_weak acquired.step.localStep⟩

theorem FinishPromotion.pending_entry
    (finished : FinishPromotion context limit attempt before result after) :
    before.ledger attempt.key = .pending attempt.expected := by
  cases finished with
  | handoff _ pending | rollback _ pending => exact pending

theorem FinishPromotion.consumes_entry
    (finished : FinishPromotion context limit attempt before result after) :
    after.ledger = recordSlot before.ledger attempt.key .settled := by
  cases finished with
  | handoff _ _ _ _ recorded | rollback _ _ _ _ recorded => exact recorded

theorem FinishPromotion.settled_entry
    (finished : FinishPromotion context limit attempt before result after) :
    after.ledger attempt.key = .settled := by
  rw [finished.consumes_entry, recordSlot_self]

/-- Completing another invocation preserves this invocation's ledger slot,
even when both invocations refer to the same control. -/
theorem FinishPromotion.frames_entry
    (finished : FinishPromotion context limit attempt before result after)
    (different : other ≠ attempt.key) : after.ledger other = before.ledger other := by
  rw [finished.consumes_entry, recordSlot_other _ _ different]

/-- An unused invocation at a terminal strong count has neither a CAS nor a
lookup authorized by a pending ledger entry. -/
theorem expired_cannot_negotiate (zero : (before.counts attempt.control).strong = 0)
    (fresh : before.ledger attempt.key = .unused) :
    (¬ PromotionAcquired context limit attempt before acquired) ∧
      ¬ FinishPromotion context limit attempt before result after := by
  refine ⟨expired_cannot_acquire zero, ?_⟩
  intro finished
  have pending := finished.pending_entry
  rw [fresh] at pending
  cases pending

structure ExpiredPromotion (context : WeakContext) (attempt : WeakAttempt) (before : PromotionState) : Prop where
  held : context.hasBorrow attempt
  anchored : 0 < (before.counts attempt.control).weakOwners
  zero : (before.counts attempt.control).strong = 0
  fresh : before.ledger attempt.key = .unused

theorem ExpiredPromotion.no_lookup (observed : ExpiredPromotion context attempt before) :
    ¬ FinishPromotion context limit attempt before result after :=
  (expired_cannot_negotiate (limit := limit) (acquired := before) observed.zero observed.fresh).2

/-- A settled call cannot retry acquisition or consume a different pending
strong count, even if the numerical snapshot has returned to an old value. -/
theorem settled_cannot_replay (settled : before.ledger attempt.key = .settled) :
    (¬ PromotionAcquired context limit attempt before acquired) ∧
      ¬ FinishPromotion context limit attempt before result finished := by
  constructor
  · intro replay
    have fresh := replay.fresh
    rw [settled] at fresh
    cases fresh
  · intro replay
    have pending := replay.pending_entry
    rw [settled] at pending
    cases pending

/-- Publication uses the original control and exact interface table entry. The
acquired credit becomes an ordinary owner while the weak count is unchanged. -/
theorem FinishPromotion.handoff_effect
    (finished : FinishPromotion context limit attempt before (.published owner) after) :
    owner.objectWord = attempt.control ∧
      context.identityAt owner.tableWord = some attempt.expected ∧
      (after.counts attempt.control).strong = (before.counts attempt.control).strong ∧
      (after.counts attempt.control).weak = (before.counts attempt.control).weak ∧
      ∀ other, other ≠ attempt.control → after.counts other = before.counts other := by
  cases finished with
  | handoff _ _ found step _ =>
    exact ⟨rfl, context.tables.exactTable found,
      (Shared.successful_lookup_transfers_acquired_owner step.localStep).2,
      handoff_keeps_weak step.localStep, step.frame⟩

/-- Rollback decrements one count on the acquired control. If it is final,
the shared engine starts destruction under the caller's borrowed anchor. -/
theorem FinishPromotion.rollback_effect
    (finished : FinishPromotion context limit attempt before (.rejected error) after) :
    (after.counts attempt.control).strong + 1 = (before.counts attempt.control).strong ∧
      ((after.counts attempt.control).strong = 0 →
        (after.counts attempt.control).phase = .destroying true) ∧
      ∀ other, other ≠ attempt.control → after.counts other = before.counts other := by
  cases finished with
  | rollback _ _ _ step _ =>
    have outcome := Shared.failed_lookup_releases_acquired_owner step.localStep
    exact ⟨outcome.2.1, outcome.2.2, step.frame⟩

/-- Final rollback keeps the sole borrowed weak token through destruction. -/
theorem FinishPromotion.rollback_retains_weak_anchor
    (finished : FinishPromotion context limit attempt before (.rejected error) after)
    (zero : (after.counts attempt.control).strong = 0) (sole : (after.counts attempt.control).weakOwners = 1) :
    ¬ StepAt limit attempt.control .releaseWeak after.counts next :=
  fun released => Shared.rollback_destruction_retains_weak_anchor
    (finished.rollback_effect.2.1 zero) sole released.localStep

/-- Interleavings relevant to promotion attribution. Each step embeds the
existing count model and states its entire ledger effect. -/
inductive PromotionStep (context : WeakContext) (limit : Nat) : PromotionState → PromotionState → Prop where
  | acquire (acquired : PromotionAcquired context limit attempt before after) :
      PromotionStep context limit before after
  | count {control : Nat} {action : Shared.Action}
      (counted : CountDuringPromotion limit control action before after) :
      PromotionStep context limit before after
  | finish (finished : FinishPromotion context limit attempt before result after) :
      PromotionStep context limit before after

/-- Finite interleaving of promotion and ledger-neutral count events. -/
inductive PromotionTrace (context : WeakContext) (limit : Nat) : PromotionState → PromotionState → Prop where
  | nil : PromotionTrace context limit state state
  | append (trace : PromotionTrace context limit start before) (step : PromotionStep context limit before after) :
      PromotionTrace context limit start after

/-- A closed trace begins before any of its invocations have acquired a credit.
No pending count at any modeled control comes from outside the trace. -/
structure PromotionState.ClosedStart (state : PromotionState) : Prop where
  fresh : ∀ key, state.ledger key = .unused
  noPending : ∀ control, (state.counts control).pending = 0

/-- A finite, duplicate-free witness for the pending entries in the ledger.
Each pending entry belongs to the active lifetime at its control. The
aggregate count at that control is exactly the number of these entries. -/
structure PendingCredits (context : WeakContext) (state : PromotionState)
    (keys : List PromotionKey) : Prop where
  unique : keys.Nodup
  entries : ∀ key, key ∈ keys ↔ ∃ expected, state.ledger key = .pending expected
  active : ∀ key ∈ keys, context.activeEpoch key.1.control = some key.1.epoch
  counts : ∀ control, (state.counts control).pending =
    keys.countP (fun key => key.1.control == control)

/-- The empty witness accounts for every control in the initial snapshot. -/
theorem PromotionState.ClosedStart.pending_credits (closed : start.ClosedStart) :
    PendingCredits context start [] := by
  refine ⟨List.nodup_nil, ?_, by simp, by simpa using closed.noPending⟩
  intro key
  simp [closed.fresh key]

/-- A fresh acquisition adds exactly its own key and one credit at its control. -/
theorem PromotionAcquired.adds_pending_credit
    (acquired : PromotionAcquired context limit attempt before after)
    (credits : PendingCredits context before keys) :
    PendingCredits context after (attempt.key :: keys) := by
  have fresh : attempt.key ∉ keys := by
    simp [credits.entries, acquired.fresh]
  refine ⟨List.nodup_cons.mpr ⟨fresh, credits.unique⟩, ?_, ?_, ?_⟩
  · intro key
    by_cases same : key = attempt.key
    · simp [same, acquired.creates_entry]
    · simp [List.mem_cons, same, credits.entries, acquired.recorded, recordSlot_other _ _ same]
  · intro key member
    rcases List.mem_cons.mp member with rfl | previous
    · exact acquired.held.2
    · exact credits.active key previous
  · intro control
    by_cases same : control = attempt.control
    · subst control
      rw [(Shared.acquisition_adds_pending_owner acquired.step.localStep).1, credits.counts]
      simp [List.countP_cons, WeakAttempt.key, WeakAttempt.control]
    · rw [acquired.step.frame control same, credits.counts]
      have other : attempt.lifetime.control ≠ control := Ne.symm same
      simp [List.countP_cons, WeakAttempt.key, other]

/-- Both lookup outcomes subtract one pending count at the selected control.
A rollback may also enter destruction through the existing count step. -/
private theorem FinishPromotion.pending_delta
    (finished : FinishPromotion context limit attempt before result after) :
    (after.counts attempt.control).pending + 1 = (before.counts attempt.control).pending ∧
      ∀ control, control ≠ attempt.control → after.counts control = before.counts control := by
  cases finished with
  | handoff _ _ _ step =>
    refine ⟨?_, step.frame⟩
    have localStep := step.localStep
    generalize before.counts attempt.control = s at localStep ⊢
    generalize after.counts attempt.control = t at localStep ⊢
    cases localStep
    simp
    omega
  | rollback _ _ _ step =>
    refine ⟨?_, step.frame⟩
    have localStep := step.localStep
    generalize before.counts attempt.control = s at localStep ⊢
    generalize after.counts attempt.control = t at localStep ⊢
    cases localStep
    simp [Shared.State.closeIfLast]
    omega

section

-- Use the same decidable equality for erase and its permutation theorem.
local instance : BEq PromotionKey := instBEqOfDecidableEq

/-- Settlement removes precisely the named pending credit. The terminal
ledger marker survives for replay checks, even though the credit is gone. -/
theorem FinishPromotion.consumes_pending_credit
    (finished : FinishPromotion context limit attempt before result after)
    (credits : PendingCredits context before keys) :
    PendingCredits context after (keys.erase attempt.key) := by
  have member := (credits.entries attempt.key).mpr ⟨_, finished.pending_entry⟩
  refine ⟨credits.unique.erase _, ?_, ?_, ?_⟩
  · intro key
    rw [credits.unique.mem_erase_iff]
    by_cases same : key = attempt.key
    · simp [same, finished.settled_entry]
    · simp [same, credits.entries, finished.frames_entry same]
  · intro key present
    exact credits.active key (List.mem_of_mem_erase present)
  · intro control
    have count := credits.counts control
    rw [(List.perm_cons_erase member).countP_eq (fun key => key.1.control == control),
      List.countP_cons] at count
    by_cases same : control = attempt.control
    · subst control
      simp only [WeakAttempt.key, WeakAttempt.control, beq_self_eq_true, ↓reduceIte] at count
      exact Nat.add_right_cancel (finished.pending_delta.1.trans count)
    · rw [finished.pending_delta.2 control same]
      have other : attempt.lifetime.control ≠ control := Ne.symm same
      simpa [WeakAttempt.key, other] using count

end

/-- The local ordinary count events leave the pending portion of the header untouched. -/
private theorem CountDuringPromotion.pending_unchanged
    (counted : CountDuringPromotion limit allocation action before after) :
    ∀ other, (after.counts other).pending = (before.counts other).pending := by
  intro other
  by_cases same : other = allocation
  · subst other
    have localStep := counted.step.localStep
    have neutral := counted.neutral
    generalize before.counts allocation = s at localStep ⊢
    generalize after.counts allocation = t at localStep ⊢
    cases localStep <;> simp_all [ledgerNeutral, Shared.State.closeIfLast]
  · rw [counted.step.frame other same]

/-- Ordinary events keep the same pending-credit witness for all allocations. -/
theorem CountDuringPromotion.preserves_pending_credits
    (counted : CountDuringPromotion limit allocation action before after)
    (credits : PendingCredits context before keys) :
    PendingCredits context after keys :=
  ⟨credits.unique, by rw [counted.ledgerUnchanged]; exact credits.entries, credits.active,
    fun other => (counted.pending_unchanged other).trans (credits.counts other)⟩

/-- Each modeled event preserves the equality with finite pending ledger support. -/
theorem PromotionStep.preserves_pending_credits (step : PromotionStep context limit before after)
    (credits : ∃ keys, PendingCredits context before keys) :
    ∃ keys, PendingCredits context after keys := by
  obtain ⟨keys, accounted⟩ := credits
  cases step with
  | acquire acquired => exact ⟨_, acquired.adds_pending_credit accounted⟩
  | count counted => exact ⟨keys, counted.preserves_pending_credits accounted⟩
  | finish finished => exact ⟨_, finished.consumes_pending_credit accounted⟩

/-- A suffix can start with in-flight calls when its starting witness accounts
for all of them in the same active epochs. -/
theorem PromotionTrace.preserves_pending_credits (trace : PromotionTrace context limit start after)
    (credits : ∃ keys, PendingCredits context start keys) :
    ∃ keys, PendingCredits context after keys := by
  induction trace with
  | nil => exact credits
  | append _ step previous => exact step.preserves_pending_credits previous

/-- Every snapshot reached from a closed start conserves the pending count at
each control and accounts for all credits in that control's active epoch. -/
theorem PromotionTrace.pending_credits (trace : PromotionTrace context limit start after)
    (closed : start.ClosedStart) :
    ∃ keys, PendingCredits context after keys :=
  trace.preserves_pending_credits ⟨[], closed.pending_credits⟩

private theorem settled_update (previous : ledger key = .settled) :
    recordSlot ledger changed .settled key = .settled := by
  by_cases same : key = changed
  · simp [same]
  · rw [recordSlot_other _ _ same, previous]

/-- Settlement is terminal through all subsequent steps at any invocation or
allocation. In particular a new CAS cannot reuse an old invocation ID for the
same lifetime even when count snapshots coincide. -/
theorem PromotionStep.keeps_settled (step : PromotionStep context limit before after)
    (settled : before.ledger key = .settled) : after.ledger key = .settled := by
  cases step with
  | acquire acquired =>
    rw [acquired.recorded]
    apply Eq.trans (recordSlot_other _ _ ?_) settled
    intro same
    rw [same, acquired.fresh] at settled
    cases settled
  | count counted => rw [counted.ledgerUnchanged, settled]
  | finish finished => rw [finished.consumes_entry]; exact settled_update settled

theorem PromotionTrace.keeps_settled (trace : PromotionTrace context limit start after)
    (settled : start.ledger key = .settled) : after.ledger key = .settled := by
  induction trace with
  | nil => exact settled
  | append _ step induction => exact step.keeps_settled induction

private theorem pending_after_settle
    (entry : recordSlot ledger changed .settled key = .pending expected) :
    ledger key = .pending expected := by
  by_cases same : key = changed
  · rw [same, recordSlot_self] at entry
    cases entry
  · rwa [recordSlot_other _ _ same] at entry

private theorem PromotionStep.pending_origin
    (step : PromotionStep context limit before after)
    (entry : after.ledger attempt.key = .pending attempt.expected) :
    before.ledger attempt.key = .pending attempt.expected ∨
      PromotionAcquired context limit attempt before after := by
  cases step with
  | @acquire issued _ _ acquired =>
    by_cases same : attempt.key = issued.key
    · have request := entry
      rw [same, acquired.creates_entry] at request
      have ids := congrArg Prod.snd same
      have lifetimes := congrArg Prod.fst same
      have expected := PromotionSlot.pending.inj request
      have equal : attempt = issued := by
        cases attempt
        cases issued
        simp_all [WeakAttempt.key]
      exact Or.inr (equal ▸ acquired)
    · exact Or.inl (by simpa [acquired.recorded, recordSlot_other _ _ same] using entry)
  | count counted =>
    rw [counted.ledgerUnchanged] at entry
    exact Or.inl entry
  | finish finished =>
    rw [finished.consumes_entry] at entry
    exact Or.inl (pending_after_settle entry)

/-- With a fresh initial ledger entry, a pending credit in a reachable state
comes from an acquisition by this exact lifetime, invocation, and request. -/
theorem PromotionTrace.pending_from_acquisition
    (trace : PromotionTrace context limit start current)
    (fresh : start.ledger attempt.key = .unused)
    (entry : current.ledger attempt.key = .pending attempt.expected) :
    ∃ before acquired, PromotionTrace context limit start before ∧
      PromotionAcquired context limit attempt before acquired ∧
      PromotionTrace context limit acquired current := by
  induction trace with
  | nil => rw [fresh] at entry; cases entry
  | append trace step induction =>
    rcases step.pending_origin entry with previous | acquired
    · obtain ⟨origin, pending, head, cas, tail⟩ := induction previous
      exact ⟨origin, pending, head, cas, .append tail step⟩
    · exact ⟨_, _, trace, acquired, .nil⟩

/-- Each completion in a trace from a fresh entry has its own actual CAS. -/
theorem FinishPromotion.from_acquisition
    (finished : FinishPromotion context limit attempt current result after)
    (trace : PromotionTrace context limit start current)
    (fresh : start.ledger attempt.key = .unused) :
    ∃ before acquired, PromotionTrace context limit start before ∧
      PromotionAcquired context limit attempt before acquired ∧
      PromotionTrace context limit acquired current :=
  trace.pending_from_acquisition fresh finished.pending_entry

/-- Completion remains single use after any number of intervening events. -/
theorem FinishPromotion.no_replay
    (finished : FinishPromotion context limit attempt before result after)
    (later : PromotionTrace context limit after current) :
    (¬ PromotionAcquired context limit attempt current acquired) ∧
      ¬ FinishPromotion context limit attempt current replay next :=
  settled_cannot_replay (later.keeps_settled finished.settled_entry)

/-!
## Two allocations that share a method table

The examples use keys 7 and 8. Both use the same table. The original object
or control word distinguishes the allocations. The native
[generated release fixture](../../tests/com/integration-tests/borrowed_calls.rs)
checks reference balance at the declared allocation.
-/

private def identity : Wire.Identity := ⟨1, 2⟩
private def tableIdentity (table : Nat) : Option Wire.Identity :=
  if table = 10 then some identity else none
private def original : Wire.PresentPair := ⟨7, 10⟩
private def sharedBacking (key : Nat) : Prop := key = 7 ∨ key = 8
private def shortPrefix : Output.Prefix := ⟨2, 1, fun _ => .ok ()⟩
private def badPrefix : Output.Prefix := ⟨2, 1, fun _ => .error 7⟩

private theorem shortPrefix_valid : ∀ buffer ∈ [shortPrefix], buffer.Valid := by
  intro buffer member
  rcases List.mem_singleton.mp member with rfl
  exact ⟨by decide, fun _ _ => rfl⟩

private def factory : FactoryCall :=
  ⟨(1, 0), tableIdentity, identity, 1, fun () => original.toRaw,
    fun record _ => record = original⟩

/-- Both modeled allocations begin with an ordinary owner and a weak token when owners = 1. -/
private def world (owners : Nat) : World :=
  fun key => if key = 7 then ⟨owners, 0, 1, .live⟩ else
    if key = 8 then ⟨1, 0, 1, .live⟩ else Shared.State.initial

private theorem factory_ready (nonzero : 0 < owners) :
    FactoryTransferReady factory sharedBacking original (world owners) :=
  ⟨⟨1, rfl⟩, rfl, rfl, nonzero, Or.inl rfl⟩

example : ¬ FactoryRejection factory sharedBacking 4 original receipts (world 1) after settled := by
  intro settlement
  obtain ⟨_, rejected⟩ := settlement.rejected
  cases rejected

private def wrongIdentityFactory : FactoryCall := { factory with expected := ⟨3, 2⟩ }

example : ∃ after settled,
    FactoryRejection wrongIdentityFactory sharedBacking 4 original (fun _ => .inFlight) (world 1) after settled ∧
    (after 7).strong + 1 = (world 1 7).strong ∧ after 8 = world 1 8 := by
  have ready : FactoryTransferReady wrongIdentityFactory sharedBacking original (world 1) :=
    ⟨⟨1, rfl⟩, rfl, rfl, by decide, Or.inl rfl⟩
  obtain ⟨after, settled, release, strong, frame⟩ :=
    settle_rejected_factory_transfer (limit := 4) (receipts := fun _ => .inFlight) ready (error := .wrongIdentity) rfl rfl
  exact ⟨after, settled, release, strong, frame 8 (by decide)⟩

private def expiredWorld : World := update (world 1) 7 ⟨0, 0, 1, .destroyed⟩

private def failedFactory : FactoryCall := { factory with status := -5 }
private def incompleteFactory : FactoryCall :=
  { factory with read := fun () => { original.toRaw with tableWord := none } }
private def nullFactory : FactoryCall := { factory with read := fun () => Wire.RawPair.null }

example : failedFactory.completion = .rejected (.native 5) none ∧
    incompleteFactory.completion = .rejected .malformedPair none ∧
    nullFactory.completion = .rejected .requiredPairAbsent none := ⟨rfl, rfl, rfl⟩

example : ¬ FactoryTransferReady failedFactory sharedBacking original before := by
  rintro ⟨⟨code, active⟩, _⟩
  change Int.negSucc 4 = Int.ofNat code at active
  cases active
example : ¬ FactoryTransferReady incompleteFactory sharedBacking original before :=
  fun ready => by cases ready.pairPresent
example : ¬ FactoryTransferReady nullFactory sharedBacking original before :=
  fun ready => by cases ready.pairPresent

/-!
The generated fixture dispatches through a separate receiver. The typed
return carries the implementation's selected table on key 7. Key 8 holds its own ordinary owner and weak token throughout the call.
-/

private def typedOriginal : Wire.PresentPair := ⟨7, 11⟩

private def typedCall : TypedSharedCall :=
  ⟨true, .value (fun () => some typedOriginal), [shortPrefix, badPrefix], fun pair _ => pair = typedOriginal⟩

private theorem typed_ready : TypedTransferReady typedCall sharedBacking typedOriginal (world 1) :=
  ⟨rfl, rfl, by decide, Or.inl rfl⟩

/-- The bad conversion releases the returned owner while the earlier prefix
stays unpublished. The count event frames the other live allocation. -/
example : ∃ after,
    typedCall.completion = .failure (.element 7) (some (.shared typedOriginal)) ∧
    (after 7).strong + 1 = (world 1 7).strong ∧ after 8 = world 1 8 ∧
    (∀ next, ¬ TypedTransferStep typedCall sharedBacking 4 typedOriginal .released after .released next) := by
  obtain ⟨after, failed, settled⟩ :=
    settle_typed_late_output (limit := 4) typed_ready shortPrefix_valid (bad := badPrefix) rfl (later := []) rfl
  exact ⟨after, failed, settled.released_effect.1, settled.released_effect.2 8 (by decide),
    fun _ => no_repeat_settlement (by decide)⟩

private def typedSuccess : TypedSharedCall := { typedCall with prefixes := [shortPrefix] }

/-- Success preserves both words of the selected pair and the incoming count. -/
example : typedSuccess.completion = .success (some (.owned (.shared typedOriginal))) [1] ∧
    TypedTransferStep typedSuccess sharedBacking 4 typedOriginal .inFlight (world 1) .published (world 1) :=
  publish_typed_output ⟨rfl, rfl, typed_ready.counted, typed_ready.backing⟩ shortPrefix_valid

/-- Absence still checks the bad buffer. A declared error skips the
owner arm and the buffers. Neither outcome can settle an owner. -/
example :
    let absent := { typedCall with result := .value (fun () => none) }
    let failed := { typedCall with result := .error (-5) }
    absent.completion = .failure (.element 7) none ∧
      failed.completion = .failure (.result (.application (-5))) none ∧
      (∀ next, ¬ TypedTransferStep absent sharedBacking 4 typedOriginal .inFlight (world 1) .released next) ∧
      (∀ next, ¬ TypedTransferStep failed sharedBacking 4 typedOriginal .inFlight (world 1) .released next) := by
  refine ⟨rfl, rfl, ?_, ?_⟩
  all_goals
    intro next
    exact no_untransferred_settlement (fun ready => by cases ready.accepted)

/-!
## Weak decode and query at the original control

Both retained allocations start expired with the same count. The borrowed
borrow source denotes 7. A retain at 8 cannot justify a successful decode at 7.
-/

private def expiredPair : World := fun _ => ⟨0, 0, 1, .destroyed⟩

private def implementationIdentityAt (table : Nat) : Option Wire.Identity :=
  match table with
  | 9 | 19 => some Wire.iunknown
  | 10 | 20 => some identity
  | 11 => some ⟨2, 3⟩
  | 21 => some ⟨1, 3⟩
  | 22 => some ⟨2, 4⟩
  | _ => none

private def tables : Wire.InterfaceTables implementationIdentityAt where
  iunknownVtable _ := 9
  iunknownIdentity _ := rfl
  facets control iid :=
    if control = 7 ∨ control = 8 then
      match iid with
      | 1 => some ⟨2, 10, rfl⟩
      | 2 => some ⟨3, 11, rfl⟩
      | _ => none
    else none

private def weakBorrow : Shared.WeakBorrow tables identity := ⟨7, 10, rfl⟩

private def field : Shared.SharedBorrow implementationIdentityAt identity := ⟨original, rfl⟩

private def saveSource : Shared.SharedBorrow implementationIdentityAt Wire.iunknown :=
  ⟨⟨7, 19⟩, rfl⟩

/-- The registered non-root members appear in reverse order. The live
allocation supplies the actual tables after admission. -/
private def saveClass : PersistenceClass where
  members := [Wire.iunknown, ⟨2, 3⟩, identity]
  unique := by decide
  persistable := identity
  registered := by simp

private theorem save_class_matches : saveClass.matches tables 7 := by
  refine ⟨rfl, ?_⟩
  intro iid
  match iid with
  | 0 | 1 | 2 => exact fun _ => by decide
  | n + 3 => exact fun present => by contradiction

private def saveLimits : Shared.RootLimits := ⟨1, 1, 1, 4⟩

example : SaveRoot 2 saveClass tables saveSource saveLimits (world 1)
    (.ok ⟨⟨7, 19⟩, ⟨7, 10⟩⟩) (update (world 1) 7 ((world 2) 7)) :=
  .admitted rfl save_class_matches
    (.retained (by change 0 < 1; decide) (StepAt.ofLocal (.retainStrong (by decide) (by decide)))) rfl

example : SaveRoot 2 saveClass tables saveSource saveLimits (world 2)
    (.error .retainExhausted) (world 2) :=
  .exhausted rfl save_class_matches (.exhausted (by change 0 < 2; decide) (by change 2 ≤ 2; decide))

private def stalePersistence : Wire.InterfaceTables implementationIdentityAt :=
  { tables with facets := fun object iid =>
    match iid with
    | 1 => some ⟨3, 21, rfl⟩
    | other => tables.facets object other }

example : SaveRoot 2 saveClass stalePersistence saveSource saveLimits (world 2)
    (.error .staleDigest) (world 2) :=
  .classRefused (by decide) rfl (.required rfl)

example : SaveRoot 2 saveClass { tables with facets := fun _ _ => none } saveSource saveLimits (world 1)
    (.error .wrongIdentity) (world 1) :=
  .classRefused (by decide) rfl (.required rfl)

/-- Missing and stale non-persistence members fail before both retention
and checking for extra IIDs. The live writer itself is still callable. -/
private def missingFacet : Wire.InterfaceTables implementationIdentityAt :=
  { tables with facets := fun object iid => if iid = 2 then none else tables.facets object iid }

private def staleFacet : Wire.InterfaceTables implementationIdentityAt :=
  { tables with facets := fun object iid =>
    match iid with
    | 2 => some ⟨4, 22, rfl⟩
    | other => tables.facets object other }

/-- The registration omits one live member. All required lookups succeed. -/
private def smallerClass : PersistenceClass where
  members := [Wire.iunknown, identity]
  unique := by decide
  persistable := identity
  registered := by simp

private theorem extra_facet : ¬ smallerClass.covers tables 7 := by
  intro covers
  have unexpected := covers 2 rfl
  exact (by decide : 2 ∉ smallerClass.members.map (·.iid)) unexpected

/-- One free credit and a full count give the same three class errors. -/
example (count : Nat) (held : 0 < (world count 7).owners) :
    SaveRoot 2 saveClass missingFacet saveSource saveLimits (world count) (.error .wrongIdentity) (world count) ∧
    SaveRoot 2 saveClass staleFacet saveSource saveLimits (world count) (.error .staleDigest) (world count) ∧
    SaveRoot 2 smallerClass tables saveSource saveLimits (world count) (.error (.native 4)) (world count) :=
  ⟨.classRefused held rfl (.required rfl), .classRefused held rfl (.required rfl),
    .classRefused held rfl (.extra rfl extra_facet)⟩

/-- A nonzero codec depth passes the entry gate even if native class framing
will refuse it. This example exercises the gate alone. -/
example : Shared.checkGraphRoot ⟨1, 1, 1, 1⟩ = .ok () := rfl

example : CheckedRetain 2 7 .weak (world 1) (.error .retainExhausted) (world 1) :=
  .exhausted (by change 0 < 1; decide) (by change 2 ≤ 2; decide)

example : CheckedRetain 1 7 .weak expiredPair (.error .retainExhausted) expiredPair :=
  .exhausted (by change 0 < 1; decide) (by change 1 ≤ 1; decide)

example : CheckedRetain 2 7 .weak expiredPair (.ok ())
    (update expiredPair 7 ⟨0, 0, 2, .destroyed⟩) :=
  .retained (by change 0 < 1; decide) (StepAt.ofLocal (.retainWeak (.inr (by decide)) (by decide)))

/-- All allocations are within the common strong and weak limit. Allocation 7
has two ordinary owners and an explicit weak in addition to its implicit weak. -/
private theorem saturated_world_valid (key : Nat) : Shared.Valid 2 (world 2 key) := by
  unfold world
  split
  · exact ⟨by decide, by decide, by decide, fun _ => by decide⟩
  · split
    · exact ⟨by decide, by decide, by decide, fun _ => by decide⟩
    · exact Shared.initial_valid (by decide)

/-- Both independent budget refusals precede retain in a valid saturated world.
With one credit available, successful decoding spends precisely that last credit. -/
example : (∀ key, Shared.Valid 2 (world 2 key)) ∧ ((world 2) 7).strong = 2 ∧
    DecodeStrong 2 field 0 1 (world 2) (.error .budgetOutOfRange) (world 2) ∧
    DecodeStrong 2 field 1 0 (world 2) (.error .budgetOutOfRange) (world 2) ∧
    SaveRoot 2 saveClass stalePersistence saveSource ⟨1, 0, 1, 4⟩ (world 2) (.error .budgetOutOfRange) (world 2) ∧
    DecodeStrong 2 field 1 1 (world 1) (.ok original) (update (world 1) 7 ⟨2, 0, 1, .live⟩) :=
  ⟨saturated_world_valid, rfl, .reject (by decide) rfl, .reject (by decide) rfl, .gateRefused (by decide) rfl,
    .acquire rfl rfl (StepAt.ofLocal (.retainStrong (by decide) (by decide)))⟩

example : ¬ DecodeStrong 4 field 1 1 (world 1) (.ok original) (update (world 1) 8 ⟨2, 0, 1, .live⟩) := by
  intro decoded
  have counts := decoded.retained.2.2.retain_counts.1
  change 1 = 2 at counts
  contradiction

example : ¬ DecodeStrong 4 field 0 0 (fun _ => ⟨0, 1, 1, .live⟩) (.error .budgetOutOfRange) after :=
  fun decoded => (by decide : ¬ 0 < 0) decoded.ordinary_source

example (control : Nat) : ¬ Downgrade 4 original expiredWorld control after :=
  fun downgraded => (by decide : ¬ 0 < 0) downgraded.live

example :
    let first := world 1
    let retained := update first 7 ⟨2, 0, 1, .live⟩
    let stillLive := update retained 7 ⟨1, 0, 1, .live⟩
    let final := update first 7 ⟨0, 0, 1, .destroying false⟩
    DecodeStrong 4 field 1 1 first (.ok original) retained ∧
    StepAt 4 7 .releaseStrong retained stillLive ∧ (stillLive 7).strong = 1 ∧
    DecodeStrong 4 field 1 0 first (.error .budgetOutOfRange) first ∧
    StepAt 4 7 .releaseStrong first final ∧ (final 7).strong = 0 ∧ (final 7).weakOwners = 1 := by
  exact ⟨.acquire rfl rfl (StepAt.ofLocal (.retainStrong (by decide) (by decide))),
    StepAt.ofLocal (.releaseStrong (by decide)), rfl, .reject (by decide) rfl,
    StepAt.ofLocal (.releaseStrong (by decide)), rfl, rfl⟩

private def rootRegistration : Registration implementationIdentityAt where
  issuer := 5
  root := Wire.iunknown
  tables := tables
  status invocation := if invocation = 2 then -7 else 1
  read _ _ := ⟨7, 19⟩
  signed _ _ := rfl
  member _ _ := ⟨_, tables.lookup_iunknown _⟩
  transfers _ pair _ := pair = ⟨7, 19⟩

private def boundRoot : BoundRoot implementationIdentityAt Wire.iunknown := ⟨rootRegistration, rfl⟩
example : bindRoot rootRegistration ⟨0, 1⟩ = .error .staleDigest ∧
    boundRoot.acquire 1 .typed = (1, some ⟨7, 19⟩) ∧
    boundRoot.acquire 3 .erased = (1, some ⟨7, 9⟩) ∧
    boundRoot.acquire 2 .typed = (-7, none) := ⟨rfl, rfl, rfl, rfl⟩

example :
    ∃ once twice, PublishFactory boundRoot 1 .typed (world 2) (fun _ => .inFlight)
      ⟨7, 19⟩ (world 2) once ∧
    PublishFactory boundRoot 3 .erased (world 2) once ⟨7, 9⟩ (world 2) twice ∧
    ∀ again, ¬ SettleAt (5, 1) twice .released again := by
  refine ⟨_, _, .publish rfl rfl (by decide) (.settle rfl (by decide)),
    .publish rfl rfl (by decide) (.settle rfl (by decide)), ?_⟩
  intro again repeated
  cases repeated with | settle start => cases start

example :
    let alternate : Shared.SharedBorrow implementationIdentityAt Wire.iunknown := ⟨⟨7, 19⟩, rfl⟩
    selectStrong tables alternate Wire.iunknown = .ok ⟨7, 19⟩ ∧
    selectStrong tables field Wire.iunknown = .ok ⟨7, 9⟩ := ⟨rfl, rfl⟩

private def weakRetainedAt (control : Nat) : World :=
  update expiredPair control ⟨0, 0, 2, .destroyed⟩

private theorem weak_retains_at_source : StepAt 4 7 .retainWeak expiredPair (weakRetainedAt 7) :=
  StepAt.ofLocal (.retainWeak (.inr (by decide)) (by decide))

example : DecodeWeak 4 weakBorrow (.ok ()) expiredPair (.ok 7) (weakRetainedAt 7) :=
  .acquired rfl (by decide) weak_retains_at_source

example (result : Nat) : ¬ DecodeWeak 4 weakBorrow (.ok ()) expiredPair (.ok result) (weakRetainedAt 8) := by
  intro decoded
  have count := decoded.acquired_effect.2.2.1
  change 1 = 2 at count
  cases count

example : DecodeWeak 4 weakBorrow (.error .budgetOutOfRange) expiredPair (.error .budgetOutOfRange) expiredPair :=
  .rejected rfl (by decide)

example : decodeFixtureWeak 4 tables identity none (.ok ()) expiredPair (.error .requiredPairAbsent) expiredPair ∧
    decodeFixtureWeak 4 tables ⟨9, 9⟩ (some 7) (.ok ()) expiredPair (.error .wrongIdentity) expiredPair :=
  ⟨⟨rfl, rfl⟩, ⟨rfl, rfl⟩⟩

example (result : Nat) :
    ¬ decodeFixtureWeak 4 tables identity (some 7) (.ok ()) expiredPair (.ok result) (weakRetainedAt 8) := by
  intro decoded
  have typed : DecodeWeak 4 weakBorrow (.ok ()) expiredPair (.ok result) (weakRetainedAt 8) := decoded
  have count := typed.acquired_effect.2.2.1
  change 1 = 2 at count
  cases count

example : QueryWeak 4 weakBorrow identity expiredPair (.ok 7) (weakRetainedAt 7) ∧
    QueryWeak 4 weakBorrow ⟨2, 3⟩ expiredPair (.ok 7) (weakRetainedAt 7) ∧
    QueryWeak 4 weakBorrow Wire.iunknown expiredPair (.ok 7) (weakRetainedAt 7) :=
  ⟨.acquired rfl (by decide) weak_retains_at_source, .acquired rfl (by decide) weak_retains_at_source,
    .acquired rfl (by decide) weak_retains_at_source⟩

example : QueryWeak 4 weakBorrow ⟨9, 9⟩ expiredPair (.error .wrongIdentity) expiredPair ∧
    QueryWeak 4 weakBorrow ⟨1, 3⟩ expiredPair (.error .staleDigest) expiredPair :=
  ⟨.rejected rfl (by decide), .rejected rfl (by decide)⟩

/-- A signed source label cannot authorize a lookup after the last token departs. -/
example : ¬ QueryWeak 4 weakBorrow ⟨9, 9⟩
    (fun _ => ⟨0, 0, 0, .destroyed⟩) (.error .wrongIdentity) after :=
  fun query => (by decide : ¬ 0 < 0) query.source_retained

/-!
## Interleaved promotions borrowing one weak token

The native [cross-image fixture](../../tests/com/integration-tests/plugin_abi_admission.rs)
holds the same control while another image promotes it. The examples add a
schedule where two invocations borrow the same typed weak handle, request its
fixed interface, and each acquire a count. Both return the same signed view.
An ordinary release and a successful handoff restore a previous numeric
snapshot while the second invocation still has a pending credit. A third call
on allocation 8 acquires first and finishes last.
-/

private def lifetime : AllocationLifetime := ⟨7, 0⟩

/-- The producer supplies an alternate callable table and membership of the same
IID and digest in this allocation's immutable tables. -/
private def alternate : Shared.SharedBorrow implementationIdentityAt identity := ⟨⟨7, 20⟩, rfl⟩
private theorem alternate_member : ∃ table, tables.lookup alternate.pair.objectWord identity = .ok table :=
  ⟨10, rfl⟩

private def beforeDowngrade : World := update (world 1) 7 Shared.State.initial
private def start : PromotionState := ⟨world 1, fun _ => .unused⟩

private theorem start_closed : start.ClosedStart := by
  refine ⟨fun _ => rfl, ?_⟩
  intro control
  change (world 1 control).pending = 0
  unfold world
  split
  · rfl
  · split <;> rfl

private theorem downgraded : Downgrade 4 alternate.pair beforeDowngrade 7 start.counts :=
  ⟨by decide, rfl, .retainWeak (.inl (by decide)) (by decide),
    fun other different => by
      change other ≠ 7 at different
      simp [start, beforeDowngrade, update, different]⟩

private def observer : Shared.WeakBorrow tables identity := downgraded.observer alternate alternate_member
private def attempt : WeakAttempt := .fromBorrow observer lifetime.epoch 1
private def secondAttempt : WeakAttempt := .fromBorrow observer lifetime.epoch 2

private def weakContext : WeakContext where
  borrowsToken _ := True
  activeEpoch control := if control = 7 ∨ control = 8 then some 0 else none
  identityAt := implementationIdentityAt
  tables := tables

example : ¬ weakContext.hasBorrow { attempt with lifetime := ⟨7, 1⟩ } := fun held => by cases held.2
private def otherWeak : Shared.WeakBorrow tables Wire.iunknown := ⟨8, 9, rfl⟩
private def neighbor : WeakAttempt := .fromBorrow otherWeak 0 1

/-- Apply an already justified local step and write only the named ledger entry. -/
private def recordAt (state : PromotionState) (issued : WeakAttempt) (next : Shared.State)
    (slot : PromotionSlot) : PromotionState :=
  ⟨update state.counts issued.control next, recordSlot state.ledger issued.key slot⟩

private def neighborPending : PromotionState :=
  recordAt start neighbor ⟨1, 1, 1, .live⟩ (.pending neighbor.expected)

private def onePending : PromotionState :=
  recordAt neighborPending attempt ⟨1, 1, 1, .live⟩ (.pending identity)

private def twoPending : PromotionState :=
  recordAt onePending secondAttempt ⟨1, 2, 1, .live⟩ (.pending secondAttempt.expected)

private def released : PromotionState :=
  { twoPending with counts := update twoPending.counts 7 ⟨0, 2, 1, .live⟩ }

private def firstFinished : PromotionState :=
  recordAt released attempt ⟨1, 1, 1, .live⟩ .settled

private def bothFinished : PromotionState :=
  recordAt firstFinished secondAttempt ⟨2, 0, 1, .live⟩ .settled

private def allFinished : PromotionState :=
  recordAt bothFinished neighbor ⟨2, 0, 1, .live⟩ .settled

private theorem neighbor_acquired : PromotionAcquired weakContext 4 neighbor start neighborPending :=
  ⟨⟨trivial, rfl⟩, rfl, StepAt.ofLocal (.acquireForUpgrade (by decide) (by decide) (by decide)), rfl⟩

private theorem first_acquired : PromotionAcquired weakContext 4 attempt neighborPending onePending :=
  ⟨⟨trivial, rfl⟩, rfl, StepAt.ofLocal (.acquireForUpgrade (by decide) (by decide) (by decide)), rfl⟩

private theorem second_acquired : PromotionAcquired weakContext 4 secondAttempt onePending twoPending :=
  ⟨⟨trivial, rfl⟩, rfl, StepAt.ofLocal (.acquireForUpgrade (by decide) (by decide) (by decide)), rfl⟩

private theorem ordinary_released : CountDuringPromotion 4 7 .releaseStrong twoPending released :=
  ⟨trivial, StepAt.ofLocal (.releaseStrong (by decide)), rfl⟩

private theorem first_published :
    FinishPromotion weakContext 4 attempt released (.published original) firstFinished :=
  .handoff ⟨trivial, rfl⟩ rfl rfl (StepAt.ofLocal (.lookupSucceeded (by decide))) rfl

private theorem second_published :
    FinishPromotion weakContext 4 secondAttempt firstFinished (.published original) bothFinished :=
  .handoff ⟨trivial, rfl⟩ rfl rfl (StepAt.ofLocal (.lookupSucceeded (by decide))) rfl

private theorem neighbor_published :
    FinishPromotion weakContext 4 neighbor bothFinished (.published ⟨8, 9⟩) allFinished :=
  .handoff ⟨trivial, rfl⟩ rfl rfl (StepAt.ofLocal (.lookupSucceeded (by decide))) rfl

private theorem first_two_acquisitions : PromotionTrace weakContext 4 start onePending :=
  .append (.append .nil (.acquire neighbor_acquired)) (.acquire first_acquired)

/-- The repeated count snapshot has different pending invocations on control
7. Settling the first call removes exactly its key while the neighbor remains. -/
example :
    PendingCredits weakContext onePending [attempt.key, neighbor.key] ∧
    PendingCredits weakContext firstFinished [secondAttempt.key, neighbor.key] ∧
    firstFinished.counts = onePending.counts := by
  have one := first_acquired.adds_pending_credit
    (neighbor_acquired.adds_pending_credit start_closed.pending_credits)
  have two := second_acquired.adds_pending_credit one
  have finished := first_published.consumes_pending_credit
    (ordinary_released.preserves_pending_credits two)
  refine ⟨one, finished, ?_⟩
  funext control
  by_cases same : control = 7
  · subst control
    rfl
  · rw [first_published.handoff_effect.2.2.2.2 control same,
      ordinary_released.step.frame control same, second_acquired.step.frame control same]

/-- From an empty ledger and zero pending counts, the neighbor's CAS precedes
both main calls. Its count and entry survive until its own successful handoff.
Every invocation then has a terminal entry and both pending counts are zero. -/
theorem interleaved_promotions_cannot_replay :
    PromotionTrace weakContext 4 start allFinished ∧
    firstFinished.counts 7 = onePending.counts 7 ∧
    firstFinished.ledger secondAttempt.key = .pending secondAttempt.expected ∧
    (∀ result after, ¬ FinishPromotion weakContext 4 attempt firstFinished result after) ∧
    (∀ state ∈ [onePending, twoPending, released, firstFinished, bothFinished],
      state.counts 8 = neighborPending.counts 8 ∧ state.ledger neighbor.key = .pending neighbor.expected) ∧
    allFinished.counts 7 = ⟨2, 0, 1, .live⟩ ∧ allFinished.counts 8 = ⟨2, 0, 1, .live⟩ ∧
    (∀ call ∈ [attempt, secondAttempt, neighbor], allFinished.ledger call.key = .settled) := by
  have releasedBoth := (first_two_acquisitions.append (.acquire second_acquired)).append (.count ordinary_released)
  have publishedBoth := (releasedBoth.append (.finish first_published)).append (.finish second_published)
  refine ⟨publishedBoth.append (.finish neighbor_published), rfl, second_published.pending_entry,
    fun _ _ => (first_published.no_replay (acquired := start) .nil).2, ?_, rfl, rfl, ?_⟩
  · intro state member
    simp only [List.mem_cons, List.not_mem_nil, or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl <;> exact ⟨rfl, rfl⟩
  · intro call member
    simp only [List.mem_cons, List.not_mem_nil, or_false] at member
    rcases member with rfl | rfl | rfl <;> rfl

private def oneOwnerLeft : PromotionState :=
  { allFinished with counts := update allFinished.counts 7 ⟨1, 0, 1, .live⟩ }

private def noOwnersLeft : PromotionState :=
  { oneOwnerLeft with counts := update oneOwnerLeft.counts 7 ⟨0, 0, 1, .destroying false⟩ }

/-- Both live handoffs selected table 10 on the original control, although the
strong view used table 20. After dropping both owners the same issued observer
makes a fresh attempt, observes expiration and cannot negotiate a table. -/
theorem downgraded_observer_live_and_expired :
    let retry := WeakAttempt.fromBorrow observer lifetime.epoch 3
    selectStrong tables alternate identity = .ok ⟨7, 20⟩ ∧
    FinishPromotion weakContext 4 attempt released (.published ⟨7, 10⟩) firstFinished ∧
    FinishPromotion weakContext 4 secondAttempt firstFinished (.published ⟨7, 10⟩) bothFinished ∧
    PromotionTrace weakContext 4 start noOwnersLeft ∧ ExpiredPromotion weakContext retry noOwnersLeft ∧
    (∀ result after, ¬ FinishPromotion weakContext 4 retry noOwnersLeft result after) := by
  have dropFirst : CountDuringPromotion 4 7 .releaseStrong allFinished oneOwnerLeft :=
    ⟨trivial, StepAt.ofLocal (.releaseStrong (by decide)), rfl⟩
  have dropLast : CountDuringPromotion 4 7 .releaseStrong oneOwnerLeft noOwnersLeft :=
    ⟨trivial, StepAt.ofLocal (.releaseStrong (by decide)), rfl⟩
  have expired : ExpiredPromotion weakContext (.fromBorrow observer lifetime.epoch 3) noOwnersLeft :=
    ⟨⟨trivial, rfl⟩, by decide, rfl, rfl⟩
  exact ⟨rfl, first_published, second_published,
    (interleaved_promotions_cannot_replay.1.append (.count dropFirst)).append (.count dropLast),
    expired, fun _ _ => expired.no_lookup⟩

/-- Changing the request on the same invocation cannot reuse its pending entry. -/
example : ¬ FinishPromotion weakContext 4 { attempt with expected := ⟨3, 2⟩ }
    onePending result after := by
  intro wrongRequest
  have invalid := wrongRequest.pending_entry
  cases invalid

/-- Reusing an address after its lifetime cannot transfer that lifetime's
settled entry to an invocation on new storage. The epoch is proof-only. -/
example : firstFinished.ledger (⟨7, 1⟩, attempt.invocation) = .unused := rfl

private def clonedOwner : PromotionState :=
  { onePending with counts := update onePending.counts 7 ⟨2, 1, 1, .live⟩ }

private def clonedWeak : PromotionState :=
  { clonedOwner with counts := update clonedOwner.counts 7 ⟨2, 1, 2, .live⟩ }

private def droppedWeak : PromotionState :=
  { clonedWeak with counts := update clonedWeak.counts 7 ⟨2, 1, 1, .live⟩ }

private def finishedAfterClones : PromotionState :=
  recordAt droppedWeak attempt ⟨3, 0, 1, .live⟩ .settled

private def droppedClone : PromotionState :=
  { finishedAfterClones with counts := update finishedAfterClones.counts 7 ⟨2, 0, 1, .live⟩ }

/-- A strong clone, a weak clone and the release of that extra weak can
interleave with a successful promotion. The original borrow source remains held.
Another ordinary release after handoff leaves the settled entry terminal. -/
example :
    PromotionTrace weakContext 4 start droppedClone ∧
    (∃ before acquired, PromotionTrace weakContext 4 start before ∧
      PromotionAcquired weakContext 4 attempt before acquired ∧
      PromotionTrace weakContext 4 acquired droppedWeak) ∧
    (∀ result next, ¬ FinishPromotion weakContext 4 attempt droppedClone result next) ∧
    droppedClone.counts 8 = neighborPending.counts 8 := by
  have strongClone : CountDuringPromotion 4 7 .retainStrong onePending clonedOwner :=
    ⟨trivial, StepAt.ofLocal (.retainStrong (by decide) (by decide)), rfl⟩
  have weakClone : CountDuringPromotion 4 7 .retainWeak clonedOwner clonedWeak :=
    ⟨trivial, StepAt.ofLocal (.retainWeak (Or.inr (by decide)) (by decide)), rfl⟩
  have weakDrop : CountDuringPromotion 4 7 .releaseWeak clonedWeak droppedWeak :=
    ⟨trivial, StepAt.ofLocal (.releaseWeak (by decide) (Or.inr (by decide))), rfl⟩
  have finished : FinishPromotion weakContext 4 attempt droppedWeak (.published original) finishedAfterClones :=
    .handoff ⟨trivial, rfl⟩ rfl rfl (StepAt.ofLocal (.lookupSucceeded (by decide))) rfl
  have strongDrop : CountDuringPromotion 4 7 .releaseStrong finishedAfterClones droppedClone :=
    ⟨trivial, StepAt.ofLocal (.releaseStrong (by decide)), rfl⟩
  have beforeFinish := ((first_two_acquisitions.append (.count strongClone)).append (.count weakClone)).append (.count weakDrop)
  exact ⟨.append (.append beforeFinish (.finish finished)) (.count strongDrop),
    finished.from_acquisition beforeFinish rfl,
    fun _ _ => (finished.no_replay (acquired := start) (.append .nil (.count strongDrop))).2, rfl⟩

/-- The internal selector in the Rust lifetime tests takes a control and a
separate requested identity. Here the request is absent from this allocation. -/
private def rejectedAttempt : WeakAttempt := ⟨2, lifetime, ⟨3, 2⟩⟩

private def rejectedPending : PromotionState :=
  recordAt start rejectedAttempt ⟨1, 1, 1, .live⟩ (.pending rejectedAttempt.expected)

private def pendingAlone : PromotionState :=
  { rejectedPending with counts := update rejectedPending.counts 7 ⟨0, 1, 1, .live⟩ }

private def finalRollback : PromotionState :=
  recordAt pendingAlone rejectedAttempt ⟨0, 0, 1, .destroying true⟩ .settled

private def destroyedAfterRollback : PromotionState :=
  { finalRollback with counts := update finalRollback.counts 7 ⟨0, 0, 1, .destroyed⟩ }

/-- Releasing the last ordinary owner leaves a pending credit. Its failed
lookup starts destruction while the sole borrowed weak token remains held. -/
example :
    PromotionTrace weakContext 4 start destroyedAfterRollback ∧
    (∃ keys, PendingCredits weakContext destroyedAfterRollback keys) ∧
    (∀ next, ¬ StepAt 4 7 .releaseWeak finalRollback.counts next) ∧
    destroyedAfterRollback.counts 8 = start.counts 8 := by
  have acquired : PromotionAcquired weakContext 4 rejectedAttempt start rejectedPending :=
    ⟨⟨trivial, rfl⟩, rfl, StepAt.ofLocal (.acquireForUpgrade (by decide) (by decide) (by decide)), rfl⟩
  have lastOwner : CountDuringPromotion 4 7 .releaseStrong rejectedPending pendingAlone :=
    ⟨trivial, StepAt.ofLocal (.releaseStrong (by decide)), rfl⟩
  have finished : FinishPromotion weakContext 4 rejectedAttempt pendingAlone (.rejected .wrongIdentity) finalRollback :=
    .rollback ⟨trivial, rfl⟩ rfl rfl (StepAt.ofLocal (.lookupFailed (by decide))) rfl
  have destroyed : CountDuringPromotion 4 7 .finishDestruction finalRollback destroyedAfterRollback :=
    ⟨trivial, StepAt.ofLocal (.finishDestruction rfl), rfl⟩
  have trace : PromotionTrace weakContext 4 start destroyedAfterRollback :=
    .append (.append (.append (.append .nil (.acquire acquired)) (.count lastOwner)) (.finish finished)) (.count destroyed)
  exact ⟨trace, trace.pending_credits start_closed, fun _ => finished.rollback_retains_weak_anchor rfl rfl, rfl⟩

example : ¬ PromotionAcquired weakContext 4 attempt { start with counts := expiredWorld } pending :=
  expired_cannot_acquire rfl

/-!
A Face allocation advertises two additional facets. Selection returns two
different method tables. Each acquisition retains through the same common
header. Releasing both acquired views leaves the
original owner and the other allocation intact.
-/

private def faceRootIdentity : Wire.Identity := ⟨19, 39⟩
private def faceAIdentity : Wire.Identity := ⟨20, 40⟩
private def faceBIdentity : Wire.Identity := ⟨21, 41⟩

private def faceIdentityAt (table : Nat) : Option Wire.Identity :=
  match table with
  | 9 => some Wire.iunknown
  | 10 => some faceRootIdentity
  | 11 => some faceAIdentity
  | 12 => some faceBIdentity
  | _ => none

private def faceTables : Wire.InterfaceTables faceIdentityAt where
  iunknownVtable _ := 9
  iunknownIdentity _ := rfl
  facets object iid :=
    if object ≠ 7 then none else
    match iid with
    | 19 => some ⟨39, 10, rfl⟩
    | 20 => some ⟨40, 11, rfl⟩
    | 21 => some ⟨41, 12, rfl⟩
    | _ => none

private def faceRoot : Wire.PresentPair := ⟨7, 10⟩
private def faceSource : Shared.SharedBorrow faceIdentityAt faceRootIdentity := ⟨faceRoot, rfl⟩
private def facetA : Wire.PresentPair := ⟨7, 11⟩
private def facetB : Wire.PresentPair := ⟨7, 12⟩

/-- A known nominal IID with a different digest is a recoverable dynamic failure. -/
example : QueryStrong 3 faceTables faceSource ⟨20, 99⟩ (world 1) (.error .staleDigest) (world 1) :=
  .reject (by decide) rfl

/-- The two checked Face acquisitions and their two releases all affect the
same key, even though the selected method tables differ. Another allocation
can use the same tables and stays unchanged during these count steps. -/
theorem face_views_share_one_owner_domain :
    let before := world 1
    let one := update before 7 ⟨2, 0, 1, .live⟩
    let two := update one 7 ⟨3, 0, 1, .live⟩
    let droppedA := update two 7 ⟨2, 0, 1, .live⟩
    let droppedB := update droppedA 7 ⟨1, 0, 1, .live⟩
    StepAt 4 faceRoot.objectWord .retainStrong before one ∧
      StepAt 4 faceRoot.objectWord .retainStrong one two ∧
      StepAt 4 facetA.objectWord .releaseStrong two droppedA ∧
      StepAt 4 facetB.objectWord .releaseStrong droppedA droppedB ∧
      facetA.tableWord ≠ facetB.tableWord ∧
      facetA.objectWord = faceRoot.objectWord ∧ facetB.objectWord = faceRoot.objectWord ∧
      droppedB 8 = before 8 := by
  intro before one two droppedA droppedB
  have acquiredA : QueryStrong 4 faceTables faceSource faceAIdentity before (.ok facetA) one :=
    .acquire rfl rfl (StepAt.ofLocal (.retainStrong (by decide) (by decide)))
  have acquiredB : QueryStrong 4 faceTables faceSource faceBIdentity one (.ok facetB) two :=
    .acquire rfl rfl (StepAt.ofLocal (.retainStrong (by decide) (by decide)))
  exact ⟨acquiredA.retained.2.2, acquiredB.retained.2.2,
    StepAt.ofLocal (.releaseStrong (by decide)), StepAt.ofLocal (.releaseStrong (by decide)),
    by decide, acquiredA.retained.1, acquiredB.retained.1, rfl⟩

end ComProof.SharedCustody
