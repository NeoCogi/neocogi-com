// Run from the repository root with dotnet fsi --warnaserror+ --exec proof/ABI_V4_CONSTRAINTS.fsx
//
// Start with the examples at the bottom. Each require runs one concrete
// example. The Lean references above the functions name the corresponding
// definitions and theorems, which quantify over all inputs or valid traces.
// The correspondence is manual. The paired comments give Rust expressions
// from the named fixtures or operations, with their fixture types and values
// in scope. The F# expressions use the inert words and IDs defined below.
// See proof/README.md for the proof map.
// Each transition returns the state for the next step. Rust's consuming
// owners and borrowed handles supply the custody and lifetime premises.
//
// The required persistence list lends the bare object/table pair. Its checked
// slot admits shape and exact interface before the factory may call count.
// A leaf supplies a live list whose count is zero.
//
// Follow an ordinary optional loan in this order
//   native status -> tag -> raw pointer shape -> exact interface -> loan
// Follow an ordinary optional owner result through status and tag, then move
// the typed owner into companion-buffer completion. Scoped callbacks have
// their own entry and completion rules. The ownership section then tracks
// what keeps the provider value and its allocation alive.
//
// Addresses here are inert numbers. The native contract supplies live
// storage, initialized active fields, actual lender authority and signed
// thread permissions. Catalogs supply immutable, non-null tables. The count
// steps describe the outcomes of atomic operations at their linearization
// points. Rust layout, pointer validity and atomic ordering are implementation
// obligations. The F# examples and Lean theorems use those premises.
open System

// ABI words and interface identity (proof/ComProof/Wire.lean)

/// The two machine words received in a raw COM slot. F# uses 0n for a null word.
type RawPair =
    { /// Original object address passed to every method on this view.
      ObjectWord: nativeint
      /// Address of the selected vtable. Its prefix supplies the signed identity.
      TableWord: nativeint }

/// Raw weak input. The declared slot supplies the expected interface.
type RawWeak =
    { /// A present word names the shared lifetime header kept live by a weak credit.
      ControlWord: nativeint }

/// Both words after fromRawShape has checked presence. Exact identity and
/// lender or owner authority are separate checks and premises.
/// This corresponds to Lean Wire.PresentPair.
type Pair = private Pair of objectWord: nativeint * tableWord: nativeint

/// One allocation lifetime, like SharedCustody.AllocationLifetime in Lean.
type Key =
    { /// Object or control address during this lifetime.
      Address: nativeint
      /// Model-only generation that changes if the address is reused.
      Generation: uint64 }

/// Exact 32-byte ABI signature. The digest function below checks its length.
type Digest = private Digest of byte list

/// The full identity required by a signed interface slot.
type Identity =
    { /// Nominal interface ID shared by its ABI revisions.
      Iid: Guid
      /// Signature of the exact ABI revision.
      Digest: Digest }

/// A handle's current interface projection. It can use an alternate table
/// carrying the same exact identity as the catalog's canonical table.
type View =
    { /// Complete object and selected vtable addresses.
      Pair: Pair
      /// Exact identity established for the selected table.
      Identity: Identity }

/// Canonical table and exact digest for each nominal IID on one allocation.
/// See Wire.SharedCatalog for the Lean lookup abstraction.
type Catalog = Map<Guid, Digest * nativeint>

/// Immutable catalogs indexed by the allocation lifetime that owns them.
type Catalogs = Map<Key, Catalog>

/// Failure causes used by the executable model. Lean uses one wrongIdentity
/// case for both nominal IID and digest mismatch.
type Error =
    | Pointer       // Required pointer word or table identity is missing.
    | NoInterface   // The nominal interface is absent or wrong.
    | StaleDigest   // The IID matches and the ABI signature differs.
    | InvalidTag    // The optional slot's tag is outside 0 and 1.
    | Protocol      // An operation violates the modeled transition rules.
    | Borrow        // A loan cannot begin or end with the given authority.
    | Capacity      // A provider reported more buffer elements than fit.
    | Budget        // A preflight limit rejects the operation before retain.
    | Native of int32  // Negative status returned by the native call itself.

// Transfer and output custody (Wire.lean, Output.lean, SharedCustody.lean)

/// The ownership obligation represented by a credit.
type Kind =
    | Box    // The sole ComBox owner.
    | Strong // One ComArc owner that keeps the value alive.
    | Weak   // One ComWeak token that keeps shared allocation storage alive.

/// One genuine ownership token supplied by the native slot or its owner.
type Credit =
    { /// Model ID used to distinguish tokens when their identity matters.
      Id: uint64
      /// Original allocation whose ownership this token represents.
      Key: Key
      /// Determines whether cleanup consumes a box, strong or weak credit.
      Kind: Kind }

/// A transfer can supply its credit once. settle moves InFlight to Settled.
type Settlement =
    | InFlight of Credit
    | Settled

/// Result of decoding or checking the main return value before companion buffers.
/// For example, a wrong table on a complete raw owner is Refused with Some credit.
type Received =
    | Accepted of Credit option          // Some gives an owner, None gives no owner.
    | Refused of Error * Credit option   // Some records an owner still owed cleanup.

/// Final outcome of completing a call. Publication requires all selected checks.
type Completion =
    | Published of Credit option * unativeint list  // Owner and written lengths exposed together.
    | Rejected of Error * Credit option             // Error and any owner that must be cleaned up.

/// One companion output buffer. Capacity and written length count elements.
type Buffer =
    { /// Number of elements the caller's storage can accept.
      Capacity: unativeint
      /// Prefix length reported by the provider.
      Written: unativeint
      /// Checks a single element of that prefix after the length bound passes.
      Check: unativeint -> Result<unit, Error> }

/// Models ValueOption after the slot becomes available. A selected loan
/// carries RawPair. A selected shared result carries a typed owner as Credit.
type Tagged<'a> =
    { /// 0 means absent, 1 selects the payload, and other bytes are rejected.
      Tag: byte
      /// Deferred read models storage that is initialized only for tag 1.
      ReadPayload: unit -> 'a }

// Borrow authority (proof/ComProof/Borrow.lean and Boxed.lean)

/// Identifies a scoped invocation or a weak-promotion attempt in its ledger.
type CallId = uint64

/// Identifies the particular loan edge that endLoan should remove.
type LoanId = uint64

/// Identifies the join that ends a worker's borrow.
type JoinId = uint64

/// Access to the target as a whole, analogous to Rust &T or &mut T.
type Access =
    | Read  // Shared access can support multiple shared reborrows.
    | Write // Exclusive access is reserved while any reborrow is live.

/// Thread permissions of the exact interface view at this loan.
type Rights =
    { /// Allows transfer to another thread, as required by a writing worker.
      Send: bool
      /// Allows shared use on another thread, as required by a reading worker.
      Sync: bool }

/// Position reached through a lender's authority tree.
type Place =
    { /// Allocation that contains the target. A boxed field can have its own key.
      Key: Key
      /// Field path from the lender. [] is the root and [0; 2] is a nested field.
      Path: int list }

/// Event that can end this loan after its dependents have ended.
type Scope =
    | Ordinary          // End of the ordinary borrow inferred by rustc.
    | Visitor of CallId // Return from this scoped callback.
    | Worker of JoinId  // Join of this worker.

/// One live borrow in an authority tree. A child can itself lend another
/// borrow, so the model records the whole dependency chain.
type Loan =
    { /// Identity used to finish this loan independently of its siblings.
      Id: LoanId
      /// Actual target reached through the lender.
      Place: Place
      /// Shared or exclusive access granted to this loan.
      Access: Access
      /// Signed thread permissions of the loan's interface.
      Rights: Rights
      /// End event for this loan.
      Scope: Scope
      /// Active direct reborrows that depend on this loan.
      Children: Loan list }

// Why Children is a list of Loans
//
// Two shared borrows may both name the very same target. Each has its own
// ID and end event. A count can say how many are live. A list identifies
// which can end and which still has reborrows of its own.
//
// Example 1. Two ordinary shared reads of the same boxed child.
// Rust, using the nonempty container in exclusive_com.rs
// let second_read = container.child().unwrap();
// {
//     let first_read = container.child().unwrap();
//     assert_eq!(first_read.as_raw(), second_read.as_raw());
// }
// assert!(second_read.value().is_ok());
//
// F# after lend and endLoan are defined. The source is a shared borrow.
// let shared : Loan =
//     { Id = 1UL; Place = { Key = { Address = 7n; Generation = 0UL }; Path = [] }
//       Access = Read; Rights = { Send = true; Sync = true }
//       Scope = Ordinary; Children = [] }
// let fieldPlace = { Key = { Address = 8n; Generation = 0UL }; Path = [0] }
// let atChild parent target = parent = shared.Place && target = fieldPlace
// let firstRead = { shared with Id = 2UL; Place = fieldPlace }
// let secondRead = { firstRead with Id = 3UL }
// let both =
//     lend atChild shared firstRead
//     |> Result.bind (fun parent -> lend atChild parent secondRead)
// let remaining =
//     both |> Result.bind (fun parent -> endLoan parent firstRead.Id Ordinary)
// both has children [secondRead; firstRead]. remaining has [secondRead].
//
// Example 2. A read-only result reserves the exclusive source borrow.
// Rust, using the populated container in exclusive_com.rs
// let read = container.child_read().unwrap(); // signature takes &mut self
// assert!(read.value().is_ok());               // last use of the child loan
// container.remove().unwrap();                 // the receiver can be used again
//
// F# with shared, firstRead and secondRead from example 1
// let exclusive = { shared with Access = Write }
// let reserved = lend atChild exclusive firstRead |> get
// lend atChild reserved secondRead = Error Borrow
// canDropBox reserved = false
// let idle = endLoan reserved firstRead.Id Ordinary |> get
// canDropBox idle = true
//
// A worker borrowing firstRead adds a further edge. The tree is
// receiver -> read -> worker. End the worker at its join, then end read.
//
// Lean Borrow.Tree encodes the same relationships with a nested child
// tree and an older-sibling tree for shared loans. Boxed.owner_action_requires_idle
// uses the idle state. Rust lifetimes and native guards enforce the
// corresponding dependencies in the implementation.

/// Progress of one scoped invocation, corresponding to Wire.VisitorProgress.
type Visit =
    | Fresh                            // The callback has yet to enter.
    | Visiting                         // An exact loan was admitted and the visitor is running.
    | Returned of Result<bool, Error>  // Ok true means visited, Ok false means absent, Error means rejected.
    | Duplicate                        // A later callback entry overrides the first outcome.

// Shared allocation lifetime (proof/ComProof/Shared.lean and SharedCustody.lean)

/// Separates provider value lifetime from the backing allocation lifetime.
type Phase =
    | Live                               // A strong owner or pending acquisition keeps the value live.
    | Destroying of borrowedWeak: uint64 option // Final strong release is running the destructor.
    | Destroyed                          // The value is gone. Explicit weak tokens still anchor storage.
    | Freed                              // No weak anchors remain. Reclamation is terminal.

/// Snapshot of one shared allocation. strong adds Owners and Pending.Count.
/// weak adds the implicit weak during Live and Destroying to Weaks.Count.
type Counts =
    { /// Current value and storage phase. Destroying (Some id) records the weak
      /// token still borrowed if a failed promotion caused final strong release.
      Phase: Phase
      /// Number of published strong owners.
      Owners: int
      /// IDs of explicit weak tokens.
      Weaks: Set<uint64>
      /// One acquired strong credit per promotion, keyed by invocation.
      /// The tuple holds the actual borrowed weak ID and requested identity.
      Pending: Map<CallId, uint64 * Identity>
      /// Settled invocations, which cannot consume another pending credit.
      Finished: Set<CallId> }

/// Snapshots for distinct allocation lifetimes. stepAt updates one of them.
type World = Map<Key, Counts>

/// One event in the shared lifetime transition model.
type Action =
    | RetainStrong                             // Acquire an additional published owner.
    | ReleaseStrong                            // Consume one owner and start destruction at strong zero.
    | RetainWeak of newWeakId: uint64           // Create another explicit weak token.
    | ReleaseWeak                              // Consume one explicit weak token.
    | Promote of CallId * requested: Identity  // Acquire a pending strong credit before lookup.
    | FinishPromotion of CallId                // Publish the acquired owner or roll back its credit.
    | FinishDestruction                        // End value lifetime and release the implicit weak.

/// Observable outcome of a permitted action. The next Counts is returned separately.
type Effect =
    | CountChanged                    // A retain, release, acquisition or destruction step completed.
    | Expired                         // Promotion observed strong zero before lookup.
    | Negotiated of Result<Pair, Error> // Exact view returned on handoff, error returned on rollback.

// Wire and output completion
let digest (bytes: byte list) : Digest =
    if bytes.Length = 32 then Digest bytes else invalidArg "bytes" "The digest must be 32 bytes."

// Wire.Tagged.decode_absent_iff and decode_present_iff characterize the two
// successful arms. Wire.Tagged.decode_invalid covers every other byte.
let decodeTagged (slot: Tagged<'a>) : Result<'a option, Error> =
    match slot.Tag with
    | 0uy -> Ok None
    | 1uy -> Ok (Some (slot.ReadPayload ()))
    | _ -> Error InvalidTag

let present payload = { Tag = 1uy; ReadPayload = fun () -> payload }

// Wire.RawPair.admitRequired checks shape before table access and preserves
// both words on success. Either null word selects Pointer, even when the
// pair was selected by an optional tag.
let fromRawShape (raw: RawPair) : Result<Pair, Error> =
    match raw.ObjectWord, raw.TableWord with
    | 0n, _ | _, 0n -> Error Pointer
    | obj, table -> Ok (Pair (obj, table))

// Wire.checkRequiredPair composes shape with the supplied identity read.
// Wire.checkRequiredPair_ok_iff gives the exact roundtrip for a bare pair.
// Wire.checkBorrowedPair uses the same check for a selected optional payload.
let fromRawBorrow check raw =
    fromRawShape raw |> Result.bind (fun pair -> check pair |> Result.map (fun () -> pair))

let optionalRawBorrow check slot =
    decodeTagged slot
    |> Result.bind (function
        | None -> Ok None
        | Some raw -> fromRawBorrow check raw |> Result.map Some)

// Wire.checkPresent reads the supplied table's identity. Selection instead
// looks up the requested identity in the original allocation's catalog.
// Wire.selected_view_keeps_origin proves that selection keeps its address.
let exact (expected: Identity) (actual: Identity option) : Result<unit, Error> =
    match actual with
    | None -> Error Pointer
    | Some id when id.Iid <> expected.Iid -> Error NoInterface
    | Some id when id.Digest <> expected.Digest -> Error StaleDigest
    | Some _ -> Ok ()

let select (catalogs: Catalogs) (key: Key) (expected: Identity) : Result<Pair, Error> =
    match Map.tryFind key catalogs |> Option.bind (Map.tryFind expected.Iid) with
    | None -> Error NoInterface
    | Some (digest, _) when digest <> expected.Digest -> Error StaleDigest
    | Some (_, tableWord) -> Ok (Pair (key.Address, tableWord))

// A complete raw owner arrives with a producer-supplied credit. If its
// identity check fails, that credit still needs cleanup at the original
// allocation. A missing word leaves no credit to consume. Lean spells out
// the separate Wire.adoptSharedInput and Wire.adoptBoxedInput rules.
// Wire.boxed_adoption_uses_canonical_table additionally models replacing the
// boxed table on raw import. This F# function records custody only.
let fromRawOwner (raw: RawPair) (credit: Credit) (check: Pair -> Result<unit, Error>) : Received =
    match fromRawShape raw with
    | Ok pair ->
        match check pair with
        | Ok () -> Accepted (Some credit)
        | Error e -> Refused (e, Some credit)
    | Error e -> Refused (e, None)

// Wire.adoptWeakInput checks one control word. See weak_null_has_no_owner
// and weak_identity_rejection_releases_weak for the two cleanup outcomes.
let fromRawWeak (raw: RawWeak) (credit: Credit) (check: nativeint -> Result<unit, Error>) : Received =
    match raw.ControlWord with
    | 0n -> Refused (Pointer, None)
    | control -> match check control with Ok () -> Accepted (Some credit) | Error e -> Refused (e, Some credit)

// Lean Wire.classifyNativeStatus and readResult implement this sign gate.
// Wire.failed_status_skips_result_reader holds for any reader. Every
// nonnegative status, including 1, makes the declared result slot available.
let readResult (status: int32) (read: unit -> 'a) : Result<'a, Error> =
    if status < 0 then Error (Native status) else Ok (read ())

// Once successful status makes a loan result available, it uses the same
// admission as input loans. Wire.completeResult models both required and
// optional results. See checked_absence_iff_successful_zero_tag.
let completeOptionalLoan status check read =
    readResult status read |> Result.bind (optionalRawBorrow check)

// Check each reported prefix against its capacity before reading elements.
// The first failure stops completion and preserves any owner owed cleanup.
// Output.acquirePrefix_ok_iff characterizes an accepted prefix.
// Output.complete_first_buffer_error covers the grouped failure.
let completeBuffers (owner: Credit option) (buffers: Buffer list) : Completion =
    let firstError buffer =
        if buffer.Written > buffer.Capacity then Some Capacity
        else
            let rec check index =
                if index = buffer.Written then None
                else match buffer.Check index with Error e -> Some e | Ok () -> check (index + 1un)
            check 0un
    match List.tryPick firstError buffers with
    | Some e -> Rejected (e, owner)
    | None -> Published (owner, List.map (fun b -> b.Written) buffers)

// Shared completion for an already decoded result. For a required typed
// ComBox, ComArc or ComWeak result, read supplies Accepted (Some credit).
// Lean Wire.completeNativeOwner and required_owner_never_absent express that
// rule in the slot type. Wire.completeNativeFactory models the separate raw
// factory check and can supply a rejection with custody.
let complete status read buffers =
    match readResult status read with
    | Error e -> Rejected (e, None)
    | Ok (Accepted owner) -> completeBuffers owner buffers
    | Ok (Refused (e, owner)) -> Rejected (e, owner)

// The native producer already established the typed ComArc for tag 1.
// Output.complete_native_owner_absent and complete_native_owner_invalid_tag
// distinguish absence, which still checks buffers, from tag rejection.
// SharedCustody.settle_typed_late_output proves that a selected owner's
// late rejection releases one credit at its original allocation.
let completeOptionalShared (status: int32) (read: unit -> Tagged<Credit>) buffers =
    match readResult status read |> Result.bind decodeTagged with
    | Error e -> Rejected (e, None)
    | Ok owner -> completeBuffers owner buffers

// Borrow rules and scoped delivery
//
// lend checks one edge in the actual lender's tree. A same-place edge may
// weaken thread permission. A descendant edge needs the supplied field
// relation, which attests that the target is the actual occupant.
// Borrow.LoanOrigin and LoanStep carry the richer evidence in Lean. In
// particular, Borrow.LoanOrigin.result_admitted ties a result to its declared
// slot, invocation and lender. Borrow.Trace.preserves proves validity of
// reachable trees and writer_is_only_claim describes exclusive use.
let lend (field: Place -> Place -> bool) (parent: Loan) (child: Loan) : Result<Loan, Error> =
    let same = parent.Place = child.Place
    let hasPrefix = List.take (min parent.Place.Path.Length child.Place.Path.Length) child.Place.Path = parent.Place.Path
    let authorized = if same then
                         (not child.Rights.Send || parent.Rights.Send) &&
                         (not child.Rights.Sync || parent.Rights.Sync)
                     else hasPrefix && child.Place.Path.Length > parent.Place.Path.Length && field parent.Place child.Place
    let workerAllowed = match child.Scope, child.Access with
                        | Worker _, Read -> child.Rights.Sync
                        | Worker _, Write -> child.Rights.Send
                        | _ -> true
    match parent.Access, child.Access, parent.Children with
    | Read, Write, _ | Write, _, _ :: _ -> Error Borrow
    | _ when not authorized || not workerAllowed || not (List.isEmpty child.Children) -> Error Borrow
    | _ when child.Id = parent.Id || (parent.Children |> List.exists (fun loan -> loan.Id = child.Id)) -> Error Borrow
    | _ -> Ok { parent with Children = child :: parent.Children }

// An edge ends at its own scope and only after its dependent edges end.
// Borrow.finishing_with_live_read_child proves the dependent-loan restriction.
let endLoan (parent: Loan) (id: LoanId) (at: Scope) : Result<Loan, Error> =
    match List.tryFind (fun child -> child.Id = id) parent.Children with
    | Some child when child.Scope = at && List.isEmpty child.Children ->
        Ok { parent with Children = List.filter (fun loan -> loan.Id <> id) parent.Children }
    | _ -> Error Borrow

// Boxed.owner_action_requires_idle enforces the empty-tree rule for moves
// and drops. Boxed.Step also requires Send for a cross-thread move.
// Shared.canTransferShared expresses the Send and Sync requirement for
// transferring an owning ComArc or ComWeak.
let canMoveBox (root: Loan) (sameThread: bool) = List.isEmpty root.Children && (sameThread || root.Rights.Send)
let canDropBox (root: Loan) = List.isEmpty root.Children
let canSendShared (rights: Rights) = rights.Send && rights.Sync

// Wire.advanceVisitor checks the first delivery and ignores later payloads.
// Wire.later_delivery_does_not_validate and replay_duplicate make duplicate
// delivery terminal. Wire.visitor_success_iff_one_checked_delivery proves
// a successful visit had an exact first loan and one visitor return.
// Lean Borrow.Step.enter_admitted connects that checked entry to a loan edge.
let attemptVisit (progress: Visit) check slot : Visit =
    match progress with
    | Fresh ->
        match optionalRawBorrow check slot with
        | Ok (Some _) -> Visiting
        | Ok None -> Returned (Ok false)
        | Error e -> Returned (Error e)
    | _ -> Duplicate

let finishVisit (progress: Visit) : Result<Visit, Error> =
    match progress with
    | Visiting -> Ok (Returned (Ok true))
    | Duplicate -> Ok Duplicate
    | _ -> Error Protocol

// Wire.completeVisitor combines the native status and recorded delivery.
// It returns the provider's negative status only before any delivery.
// Successful completion requires nonnegative status and exactly one
// completed delivery, which may be a tag-zero delivery of absence.
let completeVisit (status: int32) (progress: Visit) : Result<bool, Error> =
    match status, progress with
    | n, Fresh when n < 0 -> Error (Native n)
    | n, Returned result when n >= 0 -> result
    | _ -> Error Protocol

// Shared ownership transitions
//
// Shared.State.strong includes both published and acquired pending owners.
// Shared.State.weak includes explicit tokens and the implicit weak. The
// implicit weak keeps storage alive until the value's destructor finishes.
let strong (s: Counts) = s.Owners + s.Pending.Count
let weak (s: Counts) = s.Weaks.Count + (match s.Phase with Live | Destroying _ -> 1 | _ -> 0)
let initial : Counts = { Phase = Live; Owners = 1; Weaks = Set.empty; Pending = Map.empty; Finished = Set.empty }

// Shared.Step describes one permitted count transition over aggregate counts.
// SharedCustody.PromotionAcquired and FinishPromotion add the per-invocation
// ledger. This function combines those layers in an executable match.
// A failed guard reports Protocol here. Counter exhaustion is fail-stop in
// Rust and excluded from successful transitions in Lean.
let private transition (limit: int) (lookup: Identity -> Result<Pair, Error>)
    (source: Credit) (s: Counts) (action: Action) : Result<Counts * Effect, Error> =
    let afterRelease anchor next = if strong next = 0 then { next with Phase = Destroying anchor } else next
    let afterWeak next = if weak next = 0 then { next with Phase = Freed } else next
    let ok next = Ok (next, CountChanged)
    let liveStrong = source.Kind = Strong && s.Owners > 0
    let liveWeak = source.Kind = Weak && s.Weaks.Contains source.Id
    let borrowed = s.Pending |> Map.exists (fun _ (id, _) -> id = source.Id)
    match s.Phase, action with
    | Live, RetainStrong when liveStrong && strong s < limit -> ok { s with Owners = s.Owners + 1 }
    | Live, ReleaseStrong when liveStrong -> ok (afterRelease None { s with Owners = s.Owners - 1 })
    | _, RetainWeak id when (liveStrong || liveWeak) && weak s < limit && not (s.Weaks.Contains id) ->
        ok { s with Weaks = s.Weaks.Add id }
    | phase, ReleaseWeak when liveWeak && not borrowed && phase <> Destroying (Some source.Id) ->
        ok (afterWeak { s with Weaks = s.Weaks.Remove source.Id })
    // Shared.upgrade_expires_before_lookup and acquisition_adds_pending_owner
    // cover zero and live acquisition. Acquisition reserves the count before
    // lookup and records the weak token and exact requested interface.
    | _, Promote _ when liveWeak && strong s = 0 -> Ok (s, Expired)
    | Live, Promote (call, wanted) when liveWeak && strong s < limit
                                       && not (s.Pending.ContainsKey call || s.Finished.Contains call) ->
        ok { s with Pending = s.Pending.Add (call, (source.Id, wanted)) }
    | Live, FinishPromotion call when liveWeak && s.Pending.ContainsKey call
                                     && fst s.Pending[call] = source.Id ->
        let id, wanted = s.Pending[call]
        let next = { s with Pending = s.Pending.Remove call; Finished = s.Finished.Add call }
        // Settling consumes this attempt once. A successful lookup moves the
        // pending count into Owners. Failure removes the count. A final
        // rollback keeps the lender alive through the implicit weak release.
        // See SharedCustody.FinishPromotion.no_replay, handoff_effect,
        // rollback_effect and rollback_retains_weak_anchor.
        match lookup wanted with
        | Ok view -> Ok ({ next with Owners = next.Owners + 1 }, Negotiated (Ok view))
        | Error e -> Ok (afterRelease (Some id) next, Negotiated (Error e))
    | Destroying _, FinishDestruction -> ok (afterWeak { s with Phase = Destroyed })
    | _ -> Error Protocol  // illegal transition, including fail-stop counter exhaustion

// The live-handle contract supplies the source credit. The model counts
// strong owners in aggregate and identifies weak tokens for active borrows.
// SharedCustody.StepAt updates only the allocation named by the source and
// proves that every other allocation keeps its state.
let stepAt (limit: int) (catalogs: Catalogs) (source: Credit) (world: World) (action: Action)
    : Result<World * Effect, Error> =
    let key = source.Key
    match Map.tryFind key world with
    | None -> Error Pointer
    | Some state ->
        transition limit (select catalogs key) source state action
        |> Result.map (fun (next, effect) -> Map.add key next world, effect)

// This consumes a transfer record once. Lean separates factory projection
// and result settlement in SharedCustody.no_repeat_factory_projection and
// no_repeat_settlement and proves the corresponding ownership effects.
let settle (transfer: Settlement) : Result<Credit * Settlement, Error> =
    match transfer with InFlight credit -> Ok (credit, Settled) | Settled -> Error Protocol

// An exact query keeps the existing pair, including an alternate table.
// A different interface comes from the original allocation's catalog.
// Shared.same_exact_query_retains_without_lookup and
// rejected_selection_leaves_counts_unchanged describe where retain occurs.
let queryStrong limit catalogs (source: Credit) (view: View) expected world =
    let (Pair (address, _)) = view.Pair
    let selected =
        if address <> source.Key.Address then Error Pointer
        elif view.Identity = expected then Ok view.Pair
        else select catalogs source.Key expected
    selected |> Result.bind (fun pair ->
        stepAt limit catalogs source world RetainStrong |> Result.map (fun (next, _) -> next, pair))

// Preflight gates retention in value decoding and persistence. The
// persistence case corresponds to Shared.persistence_budget_refusal_skips_retain.
let afterCheck (preflight: Result<unit, Error>) (retain: unit -> Result<'a, Error>) : Result<'a, Error> =
    Result.bind (fun () -> retain ()) preflight

// valid is the executable invariant checked after individual examples.
// Shared.initial_valid and step_valid establish the base and step of the Lean
// induction. Shared.trace_valid extends it to every valid sequence.
// Shared.terminal_zero proves that strong zero persists over such sequences.
let valid (limit: int) (s: Counts) =
    let phaseValid =
        match s.Phase with
        | Live -> strong s > 0
        | Destroying _ -> strong s = 0 && weak s > 0
        | Destroyed -> strong s = 0 && weak s > 0
        | Freed -> strong s = 0 && weak s = 0
    phaseValid && s.Owners >= 0 && strong s <= limit && weak s <= limit
    && (s.Pending |> Map.forall (fun call (id, _) -> s.Weaks.Contains id && not (s.Finished.Contains call)))
    && (match s.Phase with Destroying (Some id) -> s.Weaks.Contains id | _ -> true)

// Concrete executable examples
//
// These fixture words and IDs are arbitrary. checkTable interprets the
// table words 10 and 11 as different tables of the same exact interface.
// Word 12 has a stale signature and word 13 advertises a different IID.
let require name condition = if not condition then failwith name
let get = function Ok value -> value | Error e -> failwithf "Unexpected error: %A" e

let key = { Address = 7n; Generation = 0UL }
let other = { Address = 8n; Generation = 0UL }
let owner = { Id = 1UL; Key = key; Kind = Strong }
let observer = { owner with Id = 2UL; Kind = Weak }
let identity = { Iid = Guid.Empty; Digest = digest (List.replicate 32 0uy) }
let stale = { identity with Digest = digest (List.replicate 32 1uy) }
let wrong = { identity with Iid = Guid("00000000-0000-0000-0000-000000000001") }
let catalog : Catalog = Map.empty |> Map.add identity.Iid (identity.Digest, 10n)
let catalogs : Catalogs = Map.empty |> Map.add key catalog
let raw = { ObjectWord = key.Address; TableWord = 10n }

let checkTable (Pair (_, table)) =
    match table with
    | 10n | 11n -> exact identity (Some identity)
    | 12n -> exact identity (Some stale)
    | 13n -> exact identity (Some wrong)
    | _ -> failwith "table read"

// RawPair, Pair, Identity, Digest and Error
//
// Rust, with a live ComRef<IValueAbi> and readable tables for a stale
// signature and a wrong IID. The checked constructor takes no credit.
// let raw = loan.as_raw();
// let admitted = unsafe { ComRef::<IValueAbi>::try_from_raw(raw) }.unwrap();
// assert_eq!(admitted.as_raw(), raw);
// let missing = ComRaw { vtable: core::ptr::null(), ..raw };
// assert_eq!(unsafe { ComRef::<IValueAbi>::try_from_raw(missing) }.unwrap_err(), NC_E_POINTER);
// let stale = ComRaw { vtable: stale_value_table, ..raw };
// assert_eq!(unsafe { ComRef::<IValueAbi>::try_from_raw(stale) }.unwrap_err(), NC_E_ABI_VERSION);
// let wrong = ComRaw { vtable: wrong_value_table, ..raw };
// assert_eq!(unsafe { ComRef::<IValueAbi>::try_from_raw(wrong) }.unwrap_err(), NC_E_NOINTERFACE);
//
// F# models exact table 10, stale table 12 and wrong IID at table 13.
// fromRawBorrow checkTable raw = Ok (Pair (7n, 10n))
// fromRawBorrow checkTable { raw with TableWord = 0n } = Error Pointer
// fromRawBorrow checkTable { raw with TableWord = 12n } = Error StaleDigest
// fromRawBorrow checkTable { raw with TableWord = 13n } = Error NoInterface

// A required restore input can dispatch to a leaf's empty list. Its
// object address selects the fixture data after exact wire admission.
let childrenIdentity = { identity with Iid = Guid("00000000-0000-0000-0000-000000000002") }
let emptyChildren = { ObjectWord = 20n; TableWord = 21n }
let lists : Map<nativeint, nativeint list> = Map.ofList [(emptyChildren.ObjectWord, [])]
let checkChildren (Pair (_, table)) =
    match table with
    | 10n -> exact childrenIdentity (Some identity)
    | 21n -> exact childrenIdentity (Some childrenIdentity)
    | 22n -> exact childrenIdentity (Some { childrenIdentity with Digest = stale.Digest })
    | _ -> failwith "child-list table read"
let countChildren (Pair (address, _)) = List.length (Map.find address lists)
let restoreChildCount check readCount raw = fromRawBorrow check raw |> Result.map readCount

// Required child-list loan
//
// Rust inside IPersistenceFactory::restore after required admission. See
// crates/host/src/persistence/children/tests.rs for the empty adapter.
// assert_eq!(children.count(), Ok(0));
// assert_eq!(children.get(0).unwrap_err(), NC_E_OUT_OF_RANGE);
//
// F# admits the direct empty-list pair and dispatches count after admission.
// restoreChildCount checkChildren countChildren emptyChildren = Ok 0
require "required leaf list admits its exact pair"
    (fromRawBorrow checkChildren emptyChildren = Ok (Pair (20n, 21n)))
require "required leaf list is callable and empty"
    (restoreChildCount checkChildren countChildren emptyChildren = Ok 0)
let skipCount _ = failwith "child-list count read"
require "required leaf list rejects null words before table or count reads"
    ([ { emptyChildren with ObjectWord = 0n }; { emptyChildren with TableWord = 0n }; { ObjectWord = 0n; TableWord = 0n } ]
     |> List.forall (fun missing ->
         restoreChildCount (fun _ -> failwith "child-list table read") skipCount missing = Error Pointer))
require "required leaf list rejects a wrong IID before count"
    (restoreChildCount checkChildren skipCount { emptyChildren with TableWord = 10n } = Error NoInterface)
require "required leaf list rejects a stale digest before count"
    (restoreChildCount checkChildren skipCount { emptyChildren with TableWord = 22n } = Error StaleDigest)

// A throwing thunk turns a forbidden read into a failing example. These
// exercise the Wire status, tag and shape gates in order.
let inactiveLoan = { Tag = 0uy; ReadPayload = fun () -> failwith "loan payload read" }
let invalidLoan = { inactiveLoan with Tag = 255uy }

// Tagged<RawPair> maps to ValueOption<ComRaw<I>>.
//
// Rust, the inactive and selected-null cases from arc.rs::nullable_slots_and_header_free_borrows
// let absent = ValueOption::<ComRaw<IUnknown>>::from_option(None);
// assert!(unsafe { ComRef::try_from_optional_raw(absent) }.unwrap().is_none());
// let selected_null = ValueOption::from_option(Some(ComRaw::<IUnknown>::null()));
// assert_eq!(unsafe { ComRef::try_from_optional_raw(selected_null) }.unwrap_err(), NC_E_POINTER);
// let invalid = ValueOption::<ComRaw<IUnknown>> {
//     present: 255, payload: core::mem::MaybeUninit::uninit(),
// };
// assert_eq!(unsafe { ComRef::try_from_optional_raw(invalid) }.unwrap_err(), NC_E_INVALID_TAG);
//
// F# leaves the tag-0 reader inactive and checks shape for the selected pair.
// optionalRawBorrow checkTable inactiveLoan = Ok None
// optionalRawBorrow checkTable (present { ObjectWord = 0n; TableWord = 0n }) = Error Pointer
// optionalRawBorrow checkTable invalidLoan = Error InvalidTag
require "zero tag skips loan payload and table" (optionalRawBorrow checkTable inactiveLoan = Ok None)
require "invalid tag skips loan payload and table" (optionalRawBorrow checkTable invalidLoan = Error InvalidTag)
require "selected null words reject before table read"
    ([ { raw with ObjectWord = 0n }; { raw with TableWord = 0n }; { ObjectWord = 0n; TableWord = 0n } ]
     |> List.forall (fun missing ->
         optionalRawBorrow (fun _ -> failwith "table read") (present missing) = Error Pointer))
require "selected exact alternate table stays unchanged"
    (optionalRawBorrow checkTable (present { raw with TableWord = 11n }) = Ok (Some (Pair (key.Address, 11n))))
require "ordinary selected stale table fails"
    (completeOptionalLoan 1 checkTable (fun () -> present { raw with TableWord = 12n }) = Error StaleDigest)
require "selected wrong interface fails"
    (optionalRawBorrow checkTable (present { raw with TableWord = 13n }) = Error NoInterface)

// Native status gates reading the declared result.
//
// Rust from factory_result.rs::complete_present, where a nonnegative
// status selects the required transfer. Ordinary generated methods
// also check the sign before reading their result slot.
// if self.status.is_err() { return Err(self.status); }
// let owner = ManuallyDrop::into_inner(unsafe { self.payload.owner });
//
// F# uses a throwing reader to detect premature access.
// readResult -1 (fun () -> failwith "slot read") = Error (Native -1)
// readResult 1 (fun () -> raw) = Ok raw
// completeOptionalLoan 1 checkTable (fun () -> invalidLoan) = Error InvalidTag
require "negative status skips ordinary loan output"
    (completeOptionalLoan -1 checkTable (fun () -> failwith "tag read") = Error (Native -1))
require "successful ordinary loan output checks the tag"
    (completeOptionalLoan 1 checkTable (fun () -> invalidLoan) = Error InvalidTag)
require "same IID with stale digest rejected" (select catalogs key stale = Error StaleDigest)
require "negative status skips required output" (complete -1 (fun () -> failwith "slot read") [] = Rejected (Native -1, None))
require "negative status skips tagged output"
    (completeOptionalShared -1 (fun () -> failwith "tag read") [] = Rejected (Native -1, None))
require "factory status 1 reads the owner" (readResult 1 (fun () -> raw) = Ok raw)
// Output completion examples. badBuffer reports two elements in a
// one-element capacity. unreadBuffer would fail if an invalid result
// reached the buffer check at all.
let badBuffer = { Capacity = 1un; Written = 2un; Check = fun _ -> failwith "out-of-range read" }
let unreadBuffer = { badBuffer with Written = 1un; Check = fun _ -> failwith "buffer read" }
let absentOwner = { Tag = 0uy; ReadPayload = fun () -> failwith "owner read" }
let invalidOwner = { absentOwner with Tag = 2uy }

// Credit, Received and Settlement
//
// Rust moves credits across a raw transfer with into_raw. The trusted
// constructor requires the exact complete owner. A checked raw import
// such as testing::try_shared_from_raw consumes a rejected complete
// transfer's original credit as well. The incoming result is consumed by value.
// let boxed_wire = boxed.into_raw();    // Box credit
// let shared_wire = owner.into_raw();   // Strong credit
// let weak_wire = observer.into_raw();  // Weak credit and one control word
// let missing = NcSharedWeakRaw { control: core::ptr::null_mut() };
// assert_eq!(unsafe { testing::try_weak_from_raw::<IValueAbi>(missing) }.unwrap_err(), NC_E_POINTER);
//
// F# examples for a complete raw owner, a missing weak word, and a transfer.
// fromRawOwner raw owner checkTable = Accepted (Some owner)
// fromRawOwner { raw with TableWord = 12n } owner checkTable = Refused (StaleDigest, Some owner)
// fromRawWeak { ControlWord = 0n } observer (fun _ -> failwith "weak lookup") = Refused (Pointer, None)
// settle (InFlight owner) = Ok (owner, Settled)
// settle Settled = Error Protocol
//
// Buffer and Completion. The Rust fixture uses a malformed bool in the
// second prefix. F# uses an out-of-capacity second result to exercise the
// same publication and custody boundary with a different conversion error.
// Rust from borrowed_calls.rs::header_free_receiver_survives_rejected_result_and_late_output_failure
// let mut good = NcOutputBuffer::new();
// let mut bad = NcOutputBuffer::new();
// let result = borrowed.malformed_output(good.output(0, 1), bad.output(0, 1), 0);
// assert_eq!(result.unwrap_err(), NC_E_INVALID_ARG);
// assert!(good.is_empty() && bad.is_empty());
// assert_eq!(events.destroyed.get(), 1); // Already transferred owner was dropped.
//
// F# returns an explicit cleanup obligation on rejection.
// let goodPrefix = { Capacity = 1un; Written = 1un; Check = fun _ -> Ok () }
// completeOptionalShared 0 (fun () -> present owner) [goodPrefix; badBuffer] =
//     Rejected (Capacity, Some owner)
// completeOptionalShared 1 (fun () -> absentOwner) [goodPrefix] =
//     Published (None, [1un])
require "absence still checks companion buffers"
    (completeOptionalShared 1 (fun () -> absentOwner) [badBuffer] = Rejected (Capacity, None))
require "invalid tag precedes buffers and owes no owner"
    (completeOptionalShared 0 (fun () -> invalidOwner) [unreadBuffer] = Rejected (InvalidTag, None))
require "status 1 can select a present owner"
    (completeOptionalShared 1 (fun () -> present owner) [] = Published (Some owner, []))
require "status 1 can select an absent owner"
    (completeOptionalShared 1 (fun () -> absentOwner) [] = Published (None, []))
require "late error owes the original credit"
    (completeOptionalShared 0 (fun () -> present owner) [badBuffer] = Rejected (Capacity, Some owner))
require "required owner still owes its original credit on late error"
    (complete 0 (fun () -> Accepted (Some owner)) [badBuffer] = Rejected (Capacity, Some owner))
let _, settled = settle (InFlight owner) |> get
require "factory cleanup cannot settle twice" (settle settled = Error Protocol)

// The ordinary child lends to a scoped visitor. Its edge cannot end while
// the visitor depends on it, and the box cannot drop while the child is live.
let rights = { Send = true; Sync = true }
let guard = { Id = 1UL; Place = { Key = key; Path = [] }; Access = Write
              Rights = rights; Scope = Ordinary; Children = [] }
let child = { guard with Id = 2UL; Place = { Key = other; Path = [0] } }
let relay = { child with Id = 3UL; Scope = Visitor 3UL }
let guarded = lend (fun parent target -> parent = guard.Place && target = child.Place) guard child |> get
let relaying = lend (fun _ _ -> false) child relay |> get
let tree = { guarded with Children = [relaying] }

// Place, Scope and Rights. The worker borrows the exact returned facet
// and joins before the enclosing visitor releases its lender.
//
// Rust from exclusive_com.rs::scoped_mutable_result_holds_field_guard_through_joined_worker
// IGuardedCellAbi::with_child_mut(provider.as_com_ref(), |mut loan| {
//     std::thread::scope(|scope| {
//         let mut loan = loan.as_com_mut();
//         scope.spawn(move || loan.set(84)).join().unwrap().unwrap();
//     });
//     assert_eq!(loan.value(), Ok(84));
// }).unwrap().unwrap();
//
// F# models the worker as a dependent edge of the Send-only facet.
// let transfer = { relay with Rights = { Send = true; Sync = false } }
// let writer = { transfer with Id = 4UL; Scope = Worker 1UL }
// let reader = { writer with Access = Read }
// lend (fun _ _ -> false) transfer writer |> Result.map (fun loan -> loan.Children) = Ok [writer]
// lend (fun _ _ -> false) transfer { writer with Rights = { Send = false; Sync = false } } = Error Borrow
// lend (fun _ _ -> false) transfer reader = Error Borrow
// The worker edges end at Worker 1UL, the visitor edge at Visitor 3UL.
// endLoan tree child.Id Ordinary = Error Borrow while the visitor is active.
require "relay pins its ordinary lender" (endLoan tree child.Id Ordinary = Error Borrow)
require "box stays borrowed" (not (canDropBox tree))

// Ordinary result with an independent owner is a model boundary.
//
// Rust can give a result the receiver's borrow lifetime while its target
// is owned elsewhere. This plain-reference example has the same geometry
// as an ordinary COM result borrowing an independently retained ComArc.
// static EXTERNAL: u32 = 63;
// fn ordinary_result(_receiver: &mut ()) -> &u32 { &EXTERNAL }
//
// The current F# lender tree requires the same place or a strict descendant.
// let outside = { child with Place = { Key = other; Path = [] }; Access = Read }
// lend (fun _ _ -> true) guard outside = Error Borrow

// Callback entry and method return are separate events. These examples
// exercise absence, present delivery, duplicates and failure after entry.
//
// Rust in examples/com-host/src/main.rs. The empty caption is one valid
// absent delivery. The generated helper leaves the visitor uncalled.
// assert_eq!(ExampleObjectAbi::with_caption(object.as_com_ref(), |_| ()), Ok(None));
//
// F# records false for absence and true for a visitor that ran and returned.
// attemptVisit Fresh checkTable inactiveLoan |> completeVisit 0 = Ok false
// attemptVisit Fresh checkTable (present raw) |> finishVisit
//     |> Result.bind (completeVisit 0) = Ok true
//
// A later entry skips payload validation.
// duplicate_deliveries_skip_pair_validation checks that skip, and
// a_reentrant_duplicate_is_terminal_and_drops_the_result_after_return
// expects NC_E_INVALID_ARG from the wrapper.
// attemptVisit Visiting checkTable { invalidLoan with Tag = 1uy } = Duplicate
// completeVisit 0 Duplicate = Error Protocol
require "scoped absence consumes the entry without visiting"
    (attemptVisit Fresh checkTable inactiveLoan |> completeVisit 0 = Ok false)
require "scoped invalid tag consumes the entry without visiting"
    (attemptVisit Fresh checkTable invalidLoan |> completeVisit 0 = Error InvalidTag)
require "scoped present entry must finish before success"
    (attemptVisit Fresh checkTable (present raw) |> finishVisit |> Result.bind (completeVisit 0) = Ok true)
require "duplicate skips the selected payload"
    (attemptVisit Visiting checkTable { invalidLoan with Tag = 1uy } = Duplicate)
require "failure after absence is a cardinality error"
    (attemptVisit Fresh checkTable inactiveLoan |> completeVisit -1 = Error Protocol)

// Check the invariant and allocation isolation after each simulated count
// event. The general proof is SharedCustody.StepAt.preserves.
let advance (source: Credit) (event: Action) (world: World) =
    let next, effect = stepAt 8 catalogs source world event |> get
    require "count bounds and phase" (next |> Map.forall (fun _ state -> valid 8 state))
    require "other allocation framed" (next[other] = world[other])
    next, effect

let start : World = Map.ofList [ key, initial; other, initial ]
let alternate = { Pair = Pair (key.Address, 11n); Identity = identity }
let retained, sameView = queryStrong 8 catalogs owner alternate identity start |> get

// View, Catalog, Catalogs, Key and World
//
// Rust from interface_wrappers.rs::shared_identity_queries_preserve_the_exact_adapter_view.
// The owner carries an alternate exact table. Same-exact queries keep
// its pair and take one credit. The different revision is rejected.
// let original = owner.as_raw();
// let equivalent = owner.query::<EquivalentDerived>().unwrap();
// assert_eq!(equivalent.as_raw().cast::<IDerivedAbi>(), original);
// assert_eq!(owner.query::<OtherDerivedRevision>().unwrap_err(), NC_E_ABI_VERSION);
//
// F# gives the catalog's canonical view table 10 and this owner's view
// table 11. A successful same-exact query keeps 11. The other allocation
// and the catalog are untouched.
// sameView = Pair (7n, 11n)
// strong retained[key] = 2 && retained[other] = start[other]
// select catalogs key stale = Error StaleDigest
//
// Rust's allocator can reuse an address after the old lifetime ends.
// The F# generation identifies separate lifetimes even if address 7 recurs.
// let reused = { key with Generation = 1UL }
// reused <> key && reused.Address = key.Address
require "exact query retains the original view and original allocation"
    (sameView = alternate.Pair && strong retained[key] = 2 && retained[other] = start[other])

// Rust from save_object_tree.rs. A zero-object budget returns before
// selecting or retaining the active frame's persistence projection.
// let remaining_after_root = limits.objects.checked_sub(1).ok_or(NC_E_OUT_OF_RANGE)?;
//
// F# records a budget refusal and verifies that retention stays inactive.
// afterCheck (Error Budget) (fun () -> failwith "retain called") = Error Budget
require "budget refusal skips retain" (afterCheck (Error Budget) (fun () -> failwith "retain called") = Error Budget)

// Counts, Action, Effect and RawWeak
//
// Rust, with one live ComArc. Downgrade and weak clone add explicit weak
// tokens. A successful upgrade publishes a new owner of the same object.
// let weak = owner.downgrade();
// let copy = weak.clone();
// assert_eq!(copy.as_raw().control, owner.as_raw().object.cast());
// let promoted = copy.upgrade().unwrap().unwrap();
// assert_eq!(promoted.as_raw().object, owner.as_raw().object);
//
// F# uses token IDs for the two explicit weak anchors and invocation 99 for
// acquisition. Pending already counts as strong. Publishing it moves the
// pending credit into Owners and leaves strong at 2.
// let w1, _ = stepAt 8 catalogs owner start (RetainWeak observer.Id) |> get
// let copy = { observer with Id = 3UL }
// let w2, _ = stepAt 8 catalogs observer w1 (RetainWeak copy.Id) |> get
// strong w2[key] = 1 && weak w2[key] = 3
// let acquiring, _ = stepAt 8 catalogs copy w2 (Promote (99UL, identity)) |> get
// let published, effect = stepAt 8 catalogs copy acquiring (FinishPromotion 99UL) |> get
// strong acquiring[key] = 2 && strong published[key] = 2
// effect = Negotiated (Ok (Pair (7n, 10n)))

// The pending upgrade survives the last published owner. A stale lookup
// rolls back that final strong count, so it starts destruction. Its weak
// token remains borrowed through destruction. A later promotion observes
// terminal zero. Dropping the last weak then reclaims the allocation.
//
// Rust from the stale-digest case of
// lifetime/tests.rs::failed_promotion_rollback_destroys_the_final_owner.
// The fixture drops the other strong owner after the promotion CAS. A
// stale lookup rolls back the acquired owner, and the weak token keeps
// the storage live until its final release.
// assert_eq!(upgrade(control, &requested).unwrap_err(), crate::NC_E_ABI_VERSION);
// assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
// assert_eq!(observed.freed.load(Ordering::SeqCst), 0);
// assert_eq!(upgrade(control, &requested).unwrap(), None);
// NcSharedLifetimeState::weak_release(present(control));
// assert_eq!(observed.freed.load(Ordering::SeqCst), 1);
//
// F# exposes the internal split in a Rust upgrade call as Promote and
// FinishPromotion. The executable trace below checks the same release
// and expiry order. Destroyed still has an observer. Freed is terminal.
let withWeak, _ = advance owner (RetainWeak observer.Id) start
let pending, _ = advance observer (Promote (1UL, stale)) withWeak
let onlyPending, _ = advance owner ReleaseStrong pending
let destroying, result = advance observer (FinishPromotion 1UL) onlyPending
require "rollback reports the lookup error" (result = Negotiated (Error StaleDigest))
require "rollback cannot consume the same credit again"
    (stepAt 8 catalogs observer destroying (FinishPromotion 1UL) = Error Protocol)
require "rollback borrows its weak through destruction" (stepAt 8 catalogs observer destroying ReleaseWeak = Error Protocol)
let destroyed, _ = advance observer FinishDestruction destroying
require "terminal zero skips negotiation" (advance observer (Promote (2UL, identity)) destroyed = (destroyed, Expired))
let freed, _ = advance observer ReleaseWeak destroyed
require "last weak frees the destroyed allocation" (freed[key].Phase = Freed)

printfn "ABI v4 constraint examples passed."
