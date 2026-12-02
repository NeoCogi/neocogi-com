// Run from the repository root with dotnet fsi --warnaserror+ --exec proof/ABI_V4_CONSTRAINTS.fsx
//
// Start at WireExamples for ABI values, BorrowExamples for ComRef/ComMut and
// ComBox, or SharedExamples for ComArc/ComWeak. Read each Rust excerpt with the
// F# constraint beside it. The check below the pair executes that constraint.
// The Lean build checks the corresponding quantified rules.
// Addresses and IDs are symbolic. Readable metadata, actual lender authority,
// ownership on transfer, and atomic publication are premises of both models.
//
// Rust handle       | Dispatch data             | Ownership or borrow bookkeeping
// ComBox<I>         | Wire.PresentPair          | Wire.OwnerToken.Boxed and Boxed.State
// ComArc<I>         | Wire.PresentPair          | Wire.OwnerToken.Shared and Shared.State.Owners
// ComWeak<I>        | Wire.RawWeak control      | Wire.OwnerToken.WeakShared and Shared.State.WeakOwners
// ComRef<'a, I>     | Wire.PresentPair          | Borrow loan with Access.Shared
// ComMut<'a, I>     | Wire.PresentPair          | Borrow loan with Access.Exclusive
//
// I gives the signed interface identity and thread permissions. A borrow
// reserves the lender for its scope. A counted owner acts on its allocation.
// Wire owns the status, tag and shape decisions. Output publishes checked
// prefixes. Borrow and Boxed own loan dependencies. Shared owns one header's
// arithmetic and SharedCustody relates it to concrete addresses and calls.
open System

/// Access to a live target. Mirrors ComProof.Borrow.Access in Access.lean.
[<RequireQualifiedAccess>]
type Access = Shared | Exclusive

/// Raw slot selection, signed identity and custody from ComProof.Wire.
module Wire =
    /// The exact 32-byte ABI revision signature.
    type Digest = private Digest of byte list

    let digest bytes =
        if List.length bytes = 32 then Digest bytes
        else invalidArg "bytes" "An ABI signature has 32 bytes."

    /// The nominal interface and its exact revision.
    type Identity = { Iid: Guid; Digest: Digest }

    /// Object address and selected method table. A zero word represents null.
    type RawPair = { ObjectWord: nativeint; TableWord: nativeint }

    /// A raw weak transfer carries its shared control address alone.
    type RawWeak = { ControlWord: nativeint }

    /// Both raw words have passed a presence check. Identity follows separately.
    type PresentPair =
        private
        | PresentPair of objectWord: nativeint * tableWord: nativeint
        member this.ObjectWord = let (PresentPair (objectWord, _)) = this in objectWord
        member this.TableWord = let (PresentPair (_, tableWord)) = this in tableWord

    let toRaw (pair: PresentPair) : RawPair =
        { ObjectWord = pair.ObjectWord; TableWord = pair.TableWord }

    /// The three shapes shared by all raw two-word slots.
    type PairShape = Absent | Malformed | Complete of PresentPair

    let shape (raw: RawPair) =
        match raw.ObjectWord, raw.TableWord with
        | 0n, 0n -> Absent
        | 0n, _ | _, 0n -> Malformed
        | objectWord, tableWord -> Complete (PresentPair (objectWord, tableWord))

    /// Errors have the same granularity as Lean. Both wrong IID and stale
    /// digest use WrongIdentity. The native status is stored by magnitude.
    type Error =
        | Native of uint32
        | MalformedPair
        | InvalidTag
        | MissingIdentity
        | WrongIdentity
        | RequiredPairAbsent
        | VisitorCardinality
        | BudgetOutOfRange

    let admitRequired raw =
        match shape raw with
        | Absent -> Error RequiredPairAbsent
        | Malformed -> Error MalformedPair
        | Complete pair -> Ok pair

    /// Sign chooses the active method result. Every nonnegative code succeeds.
    type NativeStatus = Success | Failure of uint32

    let classifyNativeStatus (status: int32) =
        if status < 0 then Failure (uint32 (-int64 status)) else Success

    /// Its deferred read represents the storage selected only by tag 1.
    type Tagged<'a> = { Tag: byte; Read: unit -> 'a }

    let present value = { Tag = 1uy; Read = fun () -> value }

    let decodeTagged slot =
        match slot.Tag with
        | 0uy -> Ok None
        | 1uy -> Ok (Some (slot.Read ()))
        | _ -> Error InvalidTag

    let checkPresent (identityAt: nativeint -> Identity option) expected (pair: PresentPair) =
        match identityAt pair.TableWord with
        | None -> Error MissingIdentity
        | Some identity when identity = expected -> Ok ()
        | Some _ -> Error WrongIdentity

    let checkRequiredPair identityAt expected raw =
        admitRequired raw
        |> Result.bind (fun pair -> checkPresent identityAt expected pair |> Result.map (fun () -> pair))

    /// Only the optional loan form has a byte tag.
    type BorrowedSlot =
        | Required of RawPair
        | Optional of Tagged<RawPair>

    let encodeOptional inactive value =
        match value with
        | None -> { Tag = 0uy; Read = inactive }
        | Some pair -> present (toRaw pair)

    let checkBorrowedPair identityAt expected slot =
        let selected =
            match slot with
            | Required raw -> Ok (Some raw)
            | Optional tagged -> decodeTagged tagged
        selected
        |> Result.bind (function
            | None -> Ok None
            | Some raw -> checkRequiredPair identityAt expected raw |> Result.map Some)

    /// The owner carried by the declared slot. Count arithmetic belongs to Shared.
    type OwnerToken =
        | Boxed of PresentPair
        | Shared of PresentPair
        | WeakShared of nativeint

    /// A checked value held for publication.
    type Capability =
        | Borrowed of Access * PresentPair
        | Owned of OwnerToken

    /// Main result adoption finishes before companion output checks.
    type ResultCompletion =
        | Accepted of Capability option
        | Rejected of Error * OwnerToken option

    let private acceptOwner token = Accepted (Some (Owned token))

    let readResult status read decode =
        match status with
        | Failure code -> Rejected (Native code, None)
        | Success -> decode (read ())

    /// Each case fixes both the authority and the native payload type.
    /// These readers already carry the producer's typed-owner premise.
    type OwnerSlot =
        | RequiredShared of (unit -> PresentPair)
        | OptionalShared of (unit -> Tagged<PresentPair>)
        | RequiredBoxed of (unit -> PresentPair)
        | RequiredWeak of (unit -> nativeint)

    let completeNativeOwner status slot =
        let readSelected () =
            match slot with
            | RequiredShared read -> Ok (Some (Shared (read ())))
            | OptionalShared read -> decodeTagged (read ()) |> Result.map (Option.map Shared)
            | RequiredBoxed read -> Ok (Some (Boxed (read ())))
            | RequiredWeak read -> Ok (Some (WeakShared (read ())))
        readResult (classifyNativeStatus status) readSelected (function
            | Ok owner -> Accepted (Option.map Owned owner)
            | Error error -> Rejected (error, None))

    let completeResult identityAt expected access status read =
        readResult status read (fun slot ->
            match checkBorrowedPair identityAt expected slot with
            | Ok pair -> Accepted (pair |> Option.map (fun pair -> Borrowed (access, pair)))
            | Error error -> Rejected (error, None))

    /// Raw receiver admission recovers one present address before dispatch.
    let withReceiver word recover =
        if word = 0n then Error RequiredPairAbsent else recover word

    /// Readable supplied metadata and canonical selection on genuine boxed backing.
    /// A successful canonical lookup supplies a nonzero table address.
    type TableLookup =
        { SuppliedIdentity: nativeint -> Identity option
          BoxedCanonical: nativeint -> Identity -> Result<nativeint, Error> }

    let adoptBoxedInput tables expected raw =
        match admitRequired raw with
        | Error error -> Rejected (error, None)
        | Ok pair ->
            // An error before or during lookup still owes the original box.
            let canonical =
                checkPresent tables.SuppliedIdentity expected pair
                |> Result.bind (fun () -> tables.BoxedCanonical pair.ObjectWord expected)
            match canonical with
            | Ok table -> acceptOwner (Boxed (PresentPair (pair.ObjectWord, table)))
            | Error error -> Rejected (error, Some (Boxed pair))

    let adoptSharedInput identityAt expected raw =
        match admitRequired raw with
        | Error error -> Rejected (error, None)
        | Ok pair ->
            match checkPresent identityAt expected pair with
            | Ok () -> acceptOwner (Shared pair)
            | Error error -> Rejected (error, Some (Shared pair))

    let adoptWeakInput (checkWeak: nativeint -> Identity -> Result<unit, Error>) expected raw =
        if raw.ControlWord = 0n then Rejected (RequiredPairAbsent, None)
        else
            let token = WeakShared raw.ControlWord
            match checkWeak raw.ControlWord expected with
            | Ok () -> acceptOwner token
            | Error error -> Rejected (error, Some token)

    /// Catalog lookup has Lean's premise that each success returns an exact table.
    /// A selected table is a nonzero address under the native slot contract.
    let selectSharedView (lookup: nativeint -> Identity -> Result<nativeint, Error>) expected (source: PresentPair) =
        lookup source.ObjectWord expected
        |> Result.map (fun table -> PresentPair (source.ObjectWord, table))

    let selectRawSharedView lookup expected raw =
        admitRequired raw |> Result.bind (selectSharedView lookup expected)

    /// The sign-selected factory arm is a raw transfer with required presence.
    let completeNativeFactory identityAt expected status read =
        readResult (classifyNativeStatus status) read (adoptSharedInput identityAt expected)

    /// Erased projection can change the selected table while carrying the original credit.
    let completeFactoryProjection lookup expected (owner: PresentPair) =
        match selectSharedView lookup expected owner with
        | Ok pair -> acceptOwner (Shared pair)
        | Error error -> Rejected (error, Some (Shared owner))

    /// Summary of one completed scoped delivery.
    [<RequireQualifiedAccess>]
    type Delivery = Absent | Visited

    /// One invocation's callback progress. A duplicate remains terminal on return.
    type VisitorProgress =
        | Unvisited
        | Visiting
        | Finished of Result<Delivery, Error>
        | Duplicate

    type VisitorEvent =
        | Attempt of Tagged<RawPair>
        | Finish

    let advanceVisitor identityAt expected progress event =
        match progress, event with
        | Unvisited, Attempt wire ->
            match checkBorrowedPair identityAt expected (Optional wire) with
            | Ok (Some _) -> Some Visiting
            | Ok None -> Some (Finished (Ok Delivery.Absent))
            | Error error -> Some (Finished (Error error))
        | _, Attempt _ -> Some Duplicate
        | Visiting, Finish -> Some (Finished (Ok Delivery.Visited))
        | Duplicate, Finish -> Some Duplicate
        | _, Finish -> None

    let replayVisitor identityAt expected progress events =
        events
        |> List.fold (fun state event -> state |> Option.bind (fun prior -> advanceVisitor identityAt expected prior event))
            (Some progress)

    let completeVisitor status progress =
        match status, progress with
        | Success, Finished result -> result
        | Failure code, Unvisited -> Error (Native code)
        | _ -> Error VisitorCardinality

/// Companion prefix acquisition and group publication from ComProof.Output.
module Output =
    /// Capacity and the provider's reported length in elements.
    /// The checker supplies the illustrative codec outcome at each index.
    type Prefix =
        { Capacity: uint64
          Written: uint64
          Check: uint64 -> Result<unit, uint32> }

    [<RequireQualifiedAccess>]
    type Error =
        | Result of Wire.Error
        | CountOutOfRange
        | Element of uint32

    type Completion =
        | Success of result: Wire.Capability option * published: uint64 list
        | Failure of error: Error * release: Wire.OwnerToken option

    /// Reject a bad count before accessing any elements, then stop at the first error.
    let acquirePrefix (prefix: Prefix) =
        let rec check index =
            if index = prefix.Written then Ok prefix.Written
            else
                match prefix.Check index with
                | Ok () -> check (index + 1UL)
                | Error code -> Error (Error.Element code)
        if prefix.Written > prefix.Capacity then Error Error.CountOutOfRange
        else check 0UL

    let complete checkedResult prefixes =
        match checkedResult with
        | Wire.Rejected (error, owner) -> Failure (Error.Result error, owner)
        | Wire.Accepted result ->
            let failed =
                prefixes
                |> List.tryPick (fun prefix ->
                    match acquirePrefix prefix with Ok _ -> None | Error error -> Some error)
            match failed with
            | Some error ->
                let owner =
                    match result with Some (Wire.Owned token) -> Some token | _ -> None
                Failure (error, owner)
            | None -> Success (result, List.map (fun prefix -> prefix.Written) prefixes)

    /// A forwarded call's single private count is visible only on success.
    let forwardedCount completion =
        match completion with
        | Success (_, [count]) -> count
        | _ -> 0UL
// The authority tree and per-invocation visitor ledger follow Borrow.lean.
module Borrow =
    /// RootId identifies a lending handle. Fields identify a place in that
    /// handle's authority tree, including child objects stored separately.
    type Place = { RootId: uint64; Fields: uint64 list }

    let root id = { RootId = id; Fields = [] }
    let descend parent fields = { parent with Fields = parent.Fields @ fields }

    let within outer inner =
        let rec isPrefix prefix path =
            match prefix, path with
            | [], _ -> true
            | head :: rest, field :: fields -> head = field && isPrefix rest fields
            | _ -> false

        outer.RootId = inner.RootId && isPrefix outer.Fields inner.Fields

    /// Send authorizes an exclusive worker loan. Sync authorizes a shared one.
    type Threading = { Send: bool; Sync: bool }

    let canSend mode = function
        | Access.Shared -> mode.Sync
        | Access.Exclusive -> mode.Send

    let weakensTo source target =
        (not target.Send || source.Send) && (not target.Sync || source.Sync)

    [<RequireQualifiedAccess>]
    type Scope = Ordinary | Visitor | Worker

    [<RequireQualifiedAccess>]
    type Delivery = Ordinary | Visitor

    let deliveryScope = function
        | Delivery.Ordinary -> Scope.Ordinary
        | Delivery.Visitor -> Scope.Visitor

    /// An inherited call uses the slot of the exact signed declaring interface.
    type SlotId = { DeclaringInterface: uint64; Ordinal: uint64 }

    /// The declaring method fixes both the borrow it takes and the loan it returns.
    type ResultSlot =
        { ReceiverAccess: Access
          ResultAccess: Access
          ResultMode: Threading
          Delivery: Delivery
          Identity: Wire.Identity }

    /// Checked call and actual lender. A receiver and a lender may name the
    /// same allocation while belonging to distinct authority trees.
    type ResultGrant =
        { /// The call instance and the signed method actually invoked.
          Invocation: uint64
          Slot: SlotId
          /// The receiver's place, reserved access and signed mode.
          Receiver: Place
          ReceiverAccess: Access
          ReceiverMode: Threading
          ReceiverObject: nativeint
          /// The target's place and allocation. The pair must name this object.
          Lender: Place
          LenderObject: nativeint
          /// Access available at the independent lender's guard.
          LenderAccess: Access
          /// Access, thread permissions, and exact interface granted to the result.
          Access: Access
          Mode: Threading
          Identity: Wire.Identity
          Pair: Wire.PresentPair
          /// Guard mode and root before projecting the selected lender.
          LenderMode: Threading
          Guard: Place }

    /// Granted supplies the native premise that this invocation selected this
    /// live lender. The slot and wire pair are still checked independently.
    type CheckedResults =
        { Slots: SlotId -> ResultSlot option
          Granted: ResultGrant -> Delivery -> bool
          IdentityAt: nativeint -> Wire.Identity option
          InvokedSlot: uint64 -> SlotId option }

    let empty =
        { Slots = fun _ -> None
          Granted = fun _ _ -> false
          IdentityAt = fun _ -> None
          InvokedSlot = fun _ -> None }

    let declaration (grant: ResultGrant) delivery =
        { ReceiverAccess = grant.ReceiverAccess
          ResultAccess = grant.Access
          ResultMode = grant.Mode
          Delivery = delivery
          Identity = grant.Identity }

    let admits context grant delivery =
        context.Slots grant.Slot = Some (declaration grant delivery)
        && context.Granted grant delivery
        && grant.Pair.ObjectWord = grant.LenderObject
        && Wire.checkRequiredPair context.IdentityAt grant.Identity (Wire.toRaw grant.Pair) = Ok grant.Pair
        && context.InvokedSlot grant.Invocation = Some grant.Slot

    let independent grant = grant.Receiver.RootId <> grant.Lender.RootId

    type Authority = { Access: Access; Place: Place; Mode: Threading }

    // Borrow.ResultGrant.fitsRoot checks the original guard before navigating
    // to its selected lender, even after a shared edge has narrowed access.
    let fitsRoot (authority: Authority) grant =
        not (independent grant)
        || (grant.LenderAccess = authority.Access
            && grant.Guard = authority.Place
            && grant.LenderMode = authority.Mode
            && within grant.Guard grant.Lender)

    [<RequireQualifiedAccess>]
    type Source =
        | Reborrow
        | FacetSelection
        | GuardProjection of ResultGrant
        | Result of ResultGrant

    type Loan = { Scope: Scope; Mode: Threading; Source: Source }

    /// A reading node keeps a tree of its own reborrows and a branch of its
    /// older shared siblings. A writing node reserves its lender and has one
    /// dependency tree, even when the granted result only reads.
    [<RequireQualifiedAccess>]
    type Tree =
        | Idle
        | Reading of target: Place * loan: Loan * child: Tree * older: Tree
        | Writing of target: Place * returned: Access * loan: Loan * child: Tree

    // A shared edge leaves shared use with the lender and its older siblings.
    // An exclusive edge reserves the lender even when its result is read-only.
    let lenderAccess access = function
        | Tree.Idle -> Some access
        | Tree.Reading _ -> Some Access.Shared
        | Tree.Writing _ -> None

    let rec claims access place = function
        | Tree.Idle -> [(access, place)]
        | Tree.Reading (target, _, child, older) ->
            claims Access.Shared target child @ claims Access.Shared place older
        | Tree.Writing (target, returned, _, child) -> claims returned target child

    // Borrow.LoanOrigin stipulates the actual source for every edge.
    let private origin context (authority: Authority) target returned (loan: Loan) =
        let samePlace = target = authority.Place
        let sameAccess = returned = authority.Access

        match loan.Source with
        | Source.Reborrow -> samePlace && sameAccess && loan.Mode = authority.Mode
        | Source.FacetSelection ->
            loan.Scope = Scope.Ordinary && samePlace && sameAccess && weakensTo authority.Mode loan.Mode
        | Source.GuardProjection grant ->
            loan.Scope = Scope.Ordinary
            && independent grant
            && authority.Place = grant.Guard
            && authority.Mode = grant.LenderMode
            && authority.Access = grant.LenderAccess
            && target = grant.Lender
            && within grant.Guard target
            && not samePlace
            && returned = grant.Access
            && loan.Mode = grant.Mode
            && admits context grant Delivery.Visitor
        | Source.Result grant ->
            let compatibleLender =
                if independent grant then
                    loan.Scope = Scope.Visitor && samePlace && sameAccess && loan.Mode = authority.Mode
                else
                    authority.Place = grant.Receiver
                    && authority.Access = grant.ReceiverAccess
                    && authority.Mode = grant.ReceiverMode
                    && within grant.Receiver target
                    && (not samePlace || weakensTo authority.Mode loan.Mode)

            target = grant.Lender
            && returned = grant.Access
            && loan.Mode = grant.Mode
            && compatibleLender
            && (match loan.Scope with
                | Scope.Ordinary -> admits context grant Delivery.Ordinary
                | Scope.Visitor -> admits context grant Delivery.Visitor
                | Scope.Worker -> false)

    let private permitted context authority target returned loan =
        origin context authority target returned loan
        && (loan.Scope <> Scope.Worker || canSend loan.Mode returned)

    // Borrow.Valid is checked independently of the concrete trace runner.
    let rec valid context (authority: Authority) = function
        | Tree.Idle -> true
        | Tree.Reading (target, loan, child, older) ->
            let reader = { authority with Access = Access.Shared }
            permitted context reader target Access.Shared loan
            && valid context { reader with Place = target; Mode = loan.Mode } child
            && valid context reader older
        | Tree.Writing (target, returned, loan, child) ->
            authority.Access = Access.Exclusive
            && permitted context authority target returned loan
            && valid context { Access = returned; Place = target; Mode = loan.Mode } child

    /// An issue supplies the witnesses implicit in Lean LoanStep. Direct
    /// reborrows choose the reserved access and inherit the current mode.
    [<RequireQualifiedAccess>]
    type Request =
        | Reborrow of Scope * Access
        | SelectFacet of Access * Threading
        | ProjectGuard of ResultGrant
        | ReturnResult of Delivery * ResultGrant

    [<RequireQualifiedAccess>]
    type LoanEvent =
        | Issue of Request
        | Finish of Scope
        | FinishResult of ResultGrant

    /// Navigate a dependent child or the older shared-reader branch.
    [<RequireQualifiedAccess>]
    type Branch = Child | OlderReader

    [<RequireQualifiedAccess>]
    type Event =
        | At of Branch list * LoanEvent
        | NoLoan of invocation: uint64 * slot: SlotId * wire: Wire.Tagged<Wire.RawPair>

    let private issueEdge (authority: Authority) = function
        | Request.Reborrow (scope, access) ->
            access, authority.Place, access, { Scope = scope; Mode = authority.Mode; Source = Source.Reborrow }
        | Request.SelectFacet (access, mode) ->
            access, authority.Place, access, { Scope = Scope.Ordinary; Mode = mode; Source = Source.FacetSelection }
        | Request.ProjectGuard grant ->
            grant.LenderAccess, grant.Lender, grant.Access,
            { Scope = Scope.Ordinary; Mode = grant.Mode; Source = Source.GuardProjection grant }
        | Request.ReturnResult (delivery, grant) ->
            let scope = deliveryScope delivery
            let taken = if independent grant then grant.Access else grant.ReceiverAccess
            taken, grant.Lender, grant.Access, { Scope = scope; Mode = grant.Mode; Source = Source.Result grant }

    let private finishEvent loan =
        match loan.Scope, loan.Source with
        | Scope.Visitor, Source.Result grant -> LoanEvent.FinishResult grant
        | scope, _ -> LoanEvent.Finish scope

    // Borrow.Event.canNest permits a visit down an ordinary guard projection
    // and ordinary reborrows/selections. A result loan supplies no independent
    // relay. A projected lender's original object must still match.
    let private canNest parent = function
        | LoanEvent.Issue (Request.ReturnResult (Delivery.Visitor, grant)) when independent grant ->
            parent.Scope = Scope.Ordinary
            && (match parent.Source with
                | Source.Reborrow | Source.FacetSelection -> true
                | Source.GuardProjection selected -> selected.LenderObject = grant.LenderObject
                | Source.Result _ -> false)
        | _ -> true

    // The explicit path and request make each LoanStep deterministic.
    let rec private loanStep context (authority: Authority) tree path event =
        match path, tree with
        | [], _ ->
            match event with
            | LoanEvent.Issue request ->
                let taken, target, returned, loan = issueEdge authority request
                let source = { authority with Access = taken }

                match tree, taken, returned with
                | (Tree.Idle | Tree.Reading _), Access.Shared, Access.Shared
                    when permitted context source target returned loan ->
                    Some (Tree.Reading (target, loan, Tree.Idle, tree))
                | Tree.Idle, Access.Exclusive, _ when authority.Access = Access.Exclusive
                    && permitted context source target returned loan ->
                    Some (Tree.Writing (target, returned, loan, Tree.Idle))
                | _ -> None
            | _ ->
                match tree with
                | Tree.Reading (_, loan, Tree.Idle, older) when finishEvent loan = event -> Some older
                | Tree.Writing (_, _, loan, Tree.Idle) when authority.Access = Access.Exclusive
                    && finishEvent loan = event -> Some Tree.Idle
                | _ -> None
        | Branch.Child :: rest, Tree.Reading (target, loan, child, older) when canNest loan event ->
            loanStep context { Access = Access.Shared; Place = target; Mode = loan.Mode } child rest event
            |> Option.map (fun next -> Tree.Reading (target, loan, next, older))
        | Branch.OlderReader :: rest, Tree.Reading (target, loan, child, older) ->
            loanStep context { authority with Access = Access.Shared } older rest event
            |> Option.map (fun next -> Tree.Reading (target, loan, child, next))
        | Branch.Child :: rest, Tree.Writing (target, returned, loan, child)
            when authority.Access = Access.Exclusive && canNest loan event ->
            loanStep context { Access = returned; Place = target; Mode = loan.Mode } child rest event
            |> Option.map (fun next -> Tree.Writing (target, returned, loan, next))
        | _ -> None

    /// The visitor ledger survives removal of the matching loan edge.
    type State = { Loans: Tree; Progress: Map<uint64, Wire.VisitorProgress> }

    let start = { Loans = Tree.Idle; Progress = Map.empty }

    let progress invocation state =
        state.Progress |> Map.tryFind invocation |> Option.defaultValue Wire.VisitorProgress.Unvisited

    let private record invocation next state =
        { state with Progress = Map.add invocation next state.Progress }

    // Borrow.Step joins loan placement to Wire's first-entry and finish
    // transitions. The ordinary result issue represents one checked call
    // already acquired by the adapter. Only visitors use this ledger.
    let advance context authority state = function
        | Event.At (path, (LoanEvent.Issue (Request.ReturnResult (Delivery.Visitor, grant)) as event)) ->
            let previous = progress grant.Invocation state

            if previous = Wire.VisitorProgress.Unvisited && fitsRoot authority grant then
                loanStep context authority state.Loans path event
                |> Option.bind (fun loans ->
                    let payload = Wire.present (Wire.toRaw grant.Pair)
                    match Wire.advanceVisitor context.IdentityAt grant.Identity previous (Wire.VisitorEvent.Attempt payload) with
                    | Some Wire.VisitorProgress.Visiting ->
                        Some (record grant.Invocation Wire.VisitorProgress.Visiting { state with Loans = loans })
                    | _ -> None)
            else None
        | Event.At (path, (LoanEvent.FinishResult grant as event)) ->
            loanStep context authority state.Loans path event
            |> Option.bind (fun loans ->
                Wire.advanceVisitor context.IdentityAt grant.Identity (progress grant.Invocation state)
                    Wire.VisitorEvent.Finish
                |> Option.map (fun next -> record grant.Invocation next { state with Loans = loans }))
        | Event.At (path, event) ->
            loanStep context authority state.Loans path event
            |> Option.map (fun loans -> { state with Loans = loans })
        | Event.NoLoan (invocation, slot, wire) when context.InvokedSlot invocation = Some slot ->
            match context.Slots slot with
            | Some declared when declared.Delivery = Delivery.Visitor ->
                match Wire.advanceVisitor context.IdentityAt declared.Identity (progress invocation state)
                          (Wire.VisitorEvent.Attempt wire) with
                | Some Wire.VisitorProgress.Visiting | None -> None
                | Some next -> Some (record invocation next state)
            | _ -> None
        | Event.NoLoan _ -> None

// The owner and entry-custody rules follow Boxed.lean.
module Boxed =
    [<RequireQualifiedAccess>]
    type State =
        | Owned of holder: uint64 * borrows: Borrow.State
        | Destroyed

    [<RequireQualifiedAccess>]
    type Action =
        | Borrow of Borrow.Event
        | Transfer of destination: uint64
        | Destroy

    let start holder = State.Owned (holder, Borrow.start)

    // Boxed.Step keeps the allocation identity fixed for this trace.
    // Consuming interface selection supplies the subsequent signed mode.
    let advance context mode root state action =
        match state, action with
        | State.Owned (holder, borrows), Action.Borrow event ->
            let authority: Borrow.Authority = { Access = Access.Exclusive; Place = root; Mode = mode }
            Borrow.advance context authority borrows event
            |> Option.map (fun next -> State.Owned (holder, next))
        | State.Owned (holder, borrows), Action.Transfer destination
            when borrows.Loans = Borrow.Tree.Idle && (holder = destination || mode.Send) ->
            Some (State.Owned (destination, borrows))
        | State.Owned (_, borrows), Action.Destroy when borrows.Loans = Borrow.Tree.Idle ->
            Some State.Destroyed
        | _ -> None

    // Each declared input is admitted before an early error. Cleanup keeps
    // both adopted owners and original complete transfers rejected on entry.
    let rejectedEntryCleanup tables inputs =
        inputs
        |> List.choose (fun (expected, raw) ->
            match Wire.adoptBoxedInput tables expected raw with
            | Wire.ResultCompletion.Accepted (Some (Wire.Capability.Owned (Wire.OwnerToken.Boxed owner)))
            | Wire.ResultCompletion.Rejected (_, Some (Wire.OwnerToken.Boxed owner)) -> Some owner
            | _ -> None)
module Shared =
    /// These phases distinguish final strong release from the implicit weak decrement.
    type Phase =
        | Live
        | Destroying of fromRollback: bool
        | Destroyed

    /// The shared header splits strong into ordinary and pending owners and weak into
    /// explicit owners and the phase-dependent implicit storage credit. Counts are natural numbers.
    type State =
        private
            { Ordinary: bigint
              Promoting: bigint
              ExplicitWeak: bigint
              Lifecycle: Phase }
        member this.Owners = this.Ordinary
        member this.Pending = this.Promoting
        member this.WeakOwners = this.ExplicitWeak
        member this.Phase = this.Lifecycle
        member this.Strong = this.Ordinary + this.Promoting
        member this.Weak =
            this.ExplicitWeak + (if this.Lifecycle = Destroyed then 0I else 1I)

    /// Build a count snapshot. Validity is checked separately, as in Shared.Valid.
    let state owners pending weakOwners phase =
        if owners < 0I || pending < 0I || weakOwners < 0I then
            invalidArg "counts" "Shared count snapshots require natural numbers."
        { Ordinary = owners; Promoting = pending; ExplicitWeak = weakOwners; Lifecycle = phase }

    let initial = state 1I 0I 0I Live

    let private hasWeakAnchor (before: State) =
        before.Pending > 0I || before.Phase = Destroying true

    let valid limit (before: State) =
        before.Strong <= limit && before.Weak <= limit
        && ((before.Phase = Live) = (before.Strong > 0I))
        && (not (hasWeakAnchor before) || before.WeakOwners > 0I)

    /// Ordinary count events preserve any promotion ledger.
    type OrdinaryAction =
        | RetainStrong
        | ReleaseStrong
        | RetainWeak
        | ReleaseWeak
        | FinishDestruction

    /// Local promotion events account for aggregate pending counts. SharedCustody
    /// attributes these events to individual invocations.
    type Action =
        | Ordinary of OrdinaryAction
        | AcquireForUpgrade
        | LookupSucceeded
        | LookupFailed

    let private closeIfLast fromRollback (after: State) =
        { after with Lifecycle = if after.Strong = 0I then Destroying fromRollback else Live }

    /// Shared.Step at one allocation. None means no successful count event at these
    /// premises. Capacity exhaustion is fail-stop in Rust.
    let step limit action (before: State) =
        match action with
        | Ordinary RetainStrong when before.Owners > 0I && before.Strong < limit ->
            Some { before with Ordinary = before.Owners + 1I }
        | Ordinary ReleaseStrong when before.Owners > 0I ->
            Some (closeIfLast false { before with Ordinary = before.Owners - 1I })
        | Ordinary RetainWeak when (before.Owners > 0I || before.WeakOwners > 0I) && before.Weak < limit ->
            Some { before with ExplicitWeak = before.WeakOwners + 1I }
        | Ordinary ReleaseWeak when before.WeakOwners > 0I && (not (hasWeakAnchor before) || before.WeakOwners > 1I) ->
            Some { before with ExplicitWeak = before.WeakOwners - 1I }
        | Ordinary FinishDestruction ->
            match before.Phase with
            | Destroying _ -> Some { before with Lifecycle = Destroyed }
            | Live | Destroyed -> None
        | AcquireForUpgrade when before.WeakOwners > 0I && before.Strong > 0I && before.Strong < limit ->
            Some { before with Promoting = before.Pending + 1I }
        | LookupSucceeded when before.Pending > 0I ->
            Some { before with Ordinary = before.Owners + 1I; Promoting = before.Pending - 1I }
        | LookupFailed when before.Pending > 0I ->
            Some (closeIfLast true { before with Promoting = before.Pending - 1I })
        | _ -> None

    /// Shared.Trace runs a finite sequence at the same local count snapshot.
    let trace limit before actions =
        actions |> List.fold (fun current action -> Option.bind (step limit action) current) (Some before)

    /// Shared.CheckedAcquisition consumes a checked result and retains on success.
    /// Rejection leaves the local snapshot alone and has no retain premises.
    let acquireChecked limit checkedResult before =
        match checkedResult with
        | Error _ -> Some (checkedResult, before)
        | Ok _ ->
            step limit (Ordinary RetainStrong) before |> Option.map (fun after -> checkedResult, after)

    /// Clone and same-exact query both retain the existing typed pair without lookup.
    let clone limit (source: Wire.PresentPair) before =
        acquireChecked limit (Ok source) before

    /// Local effect of querying a live shared source with its established exact
    /// identity and coherent catalog. The snapshot belongs to the source object.
    let query limit lookup sourceIdentity requested source before =
        if requested = sourceIdentity then clone limit source before
        else acquireChecked limit (Wire.selectSharedView lookup requested source) before

    let checkSupport before selection =
        Result.map ignore selection, before

    type AdmittedLender =
        private { Pair: Wire.PresentPair; Identity: Wire.Identity }

    /// Admit exact words for a borrowed shared lender. The producer supplies its live backing.
    let lenderFromRaw identityAt expected raw =
        Wire.checkRequiredPair identityAt expected raw
        |> Result.map (fun pair -> { Pair = pair; Identity = expected })

    /// A decoded strong shared field retains the admitted exact pair.
    let decode limit (lender: AdmittedLender) before =
        clone limit lender.Pair before

    let checkRootBudget objects depth =
        if objects = 0I || depth = 0I then Error Wire.BudgetOutOfRange else Ok (objects - 1I)

    /// A save frame charges the object and checks depth before selecting its facet.
    let saveRoot limit lookup persistence (root: AdmittedLender) objects depth before =
        let chosen =
            checkRootBudget objects depth
            |> Result.bind (fun _ -> Wire.selectSharedView lookup persistence root.Pair)
        acquireChecked limit chosen before

    /// The typed caller supplies a live shared owner. Downgrade changes the weak
    /// count locally and returns the source allocation's control word.
    let downgrade limit (source: Wire.PresentPair) before =
        step limit (Ordinary RetainWeak) before
        |> Option.map (fun after -> source.ObjectWord, after)

    /// Admission binds the declared identity to the original nonzero control.
    type AdmittedWeakLender =
        private { ControlWord: nativeint; ExactIdentity: Wire.Identity }
        member this.Control = this.ControlWord
        member this.Identity = this.ExactIdentity

    let weakLenderFromRaw checkWeak expected (raw: Wire.RawWeak) =
        let control = raw.ControlWord
        if control = 0n then Error Wire.RequiredPairAbsent
        else
            checkWeak control expected
            |> Result.map (fun () -> { ControlWord = control; ExactIdentity = expected })

    /// Shared owning handles require both thread rights.
    let canTransferShared send sync = send && sync

module SharedCustody =
    /// Finite snapshots of the modeled allocations, using canonical object/control words.
    type World = Map<nativeint, Shared.State>

    /// SharedCustody.StepAt embeds one local event and frames the rest of the world.
    type CountEffect =
        { Control: nativeint
          Action: Shared.Action
          After: World }

    let stepAt limit control action (before: World) =
        Map.tryFind control before
        |> Option.bind (Shared.step limit action)
        |> Option.map (fun next ->
            { Control = control; Action = action; After = Map.add control next before })

    /// WeakAcquisition needs an actual explicit source token for both checked outcomes.
    /// The preflight only runs while that token is held. Expired values can still retain.
    let private acquireWeak limit control preflight (before: World) =
        match Map.tryFind control before with
        | Some state when state.WeakOwners > 0I ->
            match preflight () with
            | Error error -> Some (Error error, before)
            | Ok () ->
                stepAt limit control (Shared.Ordinary Shared.RetainWeak) before
                |> Option.map (fun retained -> Ok control, retained.After)
        | _ -> None

    let decodeWeak limit (lender: Shared.AdmittedWeakLender) checkBudget before =
        acquireWeak limit lender.Control checkBudget before

    /// A rejected raw borrow reaches neither the typed decoder nor its retain.
    let decodeFixtureWeak limit checkWeak expected control checkBudget before =
        match Shared.weakLenderFromRaw checkWeak expected control with
        | Error error -> Some (Error error, before)
        | Ok lender -> decodeWeak limit lender checkBudget before

    /// Exact weak queries reuse the admitted identity. Other queries consult the
    /// allocation's immutable exact catalog. Both retain the original control.
    let queryWeak limit lookup requested (lender: Shared.AdmittedWeakLender) before =
        acquireWeak limit lender.Control (fun () ->
            if requested = lender.Identity then Ok ()
            else lookup lender.Control requested |> Result.map ignore) before

    /// The provider's invocation-specific transfer declaration and shared backing
    /// are premises. An unrelated ordinary owner at the same key grants no custody.
    let private transferReady (commonBacking: nativeint -> bool) transfers (before: World) (original: Wire.PresentPair) =
        match Map.tryFind original.ObjectWord before with
        | Some state -> state.Owners > 0I && transfers original state && commonBacking original.ObjectWord
        | None -> false

    type FactoryCall =
        { IdentityAt: nativeint -> Wire.Identity option
          Expected: Wire.Identity
          Status: int32
          Read: unit -> Wire.RawPair
          Transfers: Wire.PresentPair -> Shared.State -> bool }

    /// The wire completion selects the owner arm and admits the incoming words.
    let completeFactory call =
        Wire.completeNativeFactory call.IdentityAt call.Expected call.Status call.Read

    let private releaseOriginal limit (original: Wire.PresentPair) before =
        stepAt limit original.ObjectWord (Shared.Ordinary Shared.ReleaseStrong) before

    /// FactoryRejection is one release of a genuine raw transfer named by wire
    /// rejection. This count relation has no settlement phase.
    let rejectFactory limit commonBacking call before =
        match completeFactory call with
        | Wire.Rejected (error, Some (Wire.Shared original))
            when transferReady commonBacking call.Transfers before original ->
            releaseOriginal limit original before |> Option.map (fun release -> error, release)
        | _ -> None

    /// The terminal phase belongs to one modeled invocation's returned credit.
    type Settlement =
        | InFlight
        | Published
        | Released

    type SettledTransfer<'published, 'error> =
        | Publication of 'published * World
        | Rejection of 'error * CountEffect

    let phaseOf settled =
        match settled with
        | Publication _ -> Published
        | Rejection _ -> Released

    /// Only generated shared-owner slots can enter TypedTransferStep.
    type TypedSharedSlot =
        | RequiredShared of (unit -> Wire.PresentPair)
        | OptionalShared of (unit -> Wire.Tagged<Wire.PresentPair>)

    type TypedSharedCall =
        { Status: int32
          Slot: TypedSharedSlot
          Prefixes: Output.Prefix list
          Transfers: Wire.PresentPair -> Shared.State -> bool }

    let private readTypedResult call =
        let slot =
            match call.Slot with
            | RequiredShared read -> Wire.RequiredShared read
            | OptionalShared read -> Wire.OptionalShared read
        Wire.completeNativeOwner call.Status slot

    let completeTyped call =
        Output.complete (readTypedResult call) call.Prefixes

    /// The active typed slot and group completion bind publication or cleanup
    /// to the exact transferred pair. Terminal phases have no successor.
    let settleTyped limit commonBacking call phase before =
        match phase with
        | Published | Released -> None
        | InFlight ->
            let checkedResult = readTypedResult call
            let completion = Output.complete checkedResult call.Prefixes
            match checkedResult with
            | Wire.Accepted (Some (Wire.Owned (Wire.Shared original)))
                when transferReady commonBacking call.Transfers before original ->
                match completion with
                | Output.Success (Some (Wire.Owned (Wire.Shared published)), counts) when published = original ->
                    Some (Publication ((original, counts), before))
                | Output.Failure (error, Some (Wire.Shared rejected)) when rejected = original ->
                    releaseOriginal limit original before |> Option.map (fun release -> Rejection (error, release))
                | _ -> None
            | _ -> None

    /// FactoryProjectionStep starts from factory admission. A selected table keeps
    /// the same allocation and count. Lookup failure releases the original pair.
    let settleErasedProjection limit commonBacking call lookup expected phase before =
        match phase with
        | Published | Released -> None
        | InFlight ->
            match completeFactory call with
            | Wire.Accepted (Some (Wire.Owned (Wire.Shared original)))
                when transferReady commonBacking call.Transfers before original ->
                match Wire.selectSharedView lookup expected original with
                | Ok selected -> Some (Publication (selected, before))
                | Error error ->
                    releaseOriginal limit original before |> Option.map (fun release -> Rejection (error, release))
            | _ -> None

    /// The epoch distinguishes invocation history across storage reuse. Count
    /// snapshots still use the canonical control of the currently modeled allocation.
    type AllocationLifetime =
        { Control: nativeint
          Epoch: uint64 }

    type WeakAttempt =
        { Lifetime: AllocationLifetime
          Invocation: uint64
          Expected: Wire.Identity }

    type PromotionSlot =
        | Unused
        | Pending of Wire.Identity
        | Settled

    type PromotionState =
        { Counts: World
          Ledger: Map<AllocationLifetime * uint64, PromotionSlot> }

    let private promotionKey (attempt: WeakAttempt) =
        attempt.Lifetime, attempt.Invocation

    let slotOf attempt before =
        Map.tryFind (promotionKey attempt) before.Ledger |> Option.defaultValue Unused

    /// The provider supplies held-token and backing premises and a coherent exact
    /// catalog. Two invocations can borrow one explicit token simultaneously.
    type WeakContext =
        { Lends: WeakAttempt -> bool
          CommonBacking: AllocationLifetime -> bool
          Lookup: nativeint -> Wire.Identity -> Result<nativeint, Wire.Error> }

    let private recordPromotion before attempt slot effect =
        { Counts = effect.After
          Ledger = Map.add (promotionKey attempt) slot before.Ledger }

    type PromotionStart =
        | Acquired of PromotionState
        | Expired of PromotionState

    /// A successful CAS creates a fresh pending entry. Observed expiry is a
    /// no-effect observation before lookup, leaving the entry unused.
    let startPromotion limit context attempt before =
        let control = attempt.Lifetime.Control
        if slotOf attempt before = Unused && context.Lends attempt && context.CommonBacking attempt.Lifetime then
            match Map.tryFind control before.Counts with
            | Some state when state.WeakOwners > 0I && state.Strong = 0I -> Some (Expired before)
            | _ ->
                stepAt limit control Shared.AcquireForUpgrade before.Counts
                |> Option.map (fun effect -> Acquired (recordPromotion before attempt (Pending attempt.Expected) effect))
        else None

    type PromotionResult =
        | Handoff of Wire.PresentPair
        | Rollback of Wire.Error

    /// FinishPromotion consumes only the entry for this lifetime, invocation and
    /// exact request. Its count event uses the original control for either outcome.
    let finishPromotion limit context attempt before =
        let control = attempt.Lifetime.Control
        match Map.tryFind control before.Counts with
        | Some state when state.Pending > 0I && slotOf attempt before = Pending attempt.Expected && context.Lends attempt ->
            let settle result action =
                stepAt limit control action before.Counts
                |> Option.map (fun effect -> result, recordPromotion before attempt Settled effect)
            match context.Lookup control attempt.Expected with
            | Error error -> settle (Rollback error) Shared.LookupFailed
            | Ok table ->
                // Coherent catalog success supplies readable, present words.
                match Wire.admitRequired { ObjectWord = control; TableWord = table } with
                | Ok owner -> settle (Handoff owner) Shared.LookupSucceeded
                | Error _ -> None
        | _ -> None

    /// CountDuringPromotion permits ordinary events at any modeled control and
    /// preserves the ledger. The action type excludes acquisition and lookup.
    let ordinaryDuringPromotion limit control action before =
        stepAt limit control (Shared.Ordinary action) before.Counts
        |> Option.map (fun effect -> { before with Counts = effect.After })
/// Concrete Wire and Output traces. Throwing readers make bypass checks observable.
module WireExamples =
    let private check name condition =
        if not condition then failwith name

    let private get = function
        | Ok value -> value
        | Error error -> failwithf "Unexpected wire rejection %A" error

    // Put unread in a slot, table, or element reader to assert it is skipped.
    let private unread _ = failwith "Inactive storage was read."

    let run () =
        let identity : Wire.Identity = { Iid = Guid.Empty; Digest = Wire.digest (List.replicate 32 0uy) }
        let stale = { identity with Digest = Wire.digest (List.replicate 32 1uy) }
        let wrong = { identity with Iid = Guid("00000000-0000-0000-0000-000000000001") }
        let identityAt = function
            | 10n | 11n -> Some identity
            | 12n -> Some stale
            | 13n -> Some wrong
            | 14n -> None
            | _ -> unread ()
        let raw : Wire.RawPair = { ObjectWord = 7n; TableWord = 10n }
        let empty : Wire.RawPair = { ObjectWord = 0n; TableWord = 0n }
        let halfObject = { raw with ObjectWord = 0n }
        let halfTable = { raw with TableWord = 0n }
        let pair = Wire.admitRequired raw |> get
        let alternate = Wire.admitRequired { raw with TableWord = 11n } |> get
        let stalePair = Wire.admitRequired { raw with TableWord = 12n } |> get
        let absent : Wire.Tagged<Wire.RawPair> = Wire.encodeOptional unread None

        // Rust in crates/core/src/arc.rs (nullable_slots_and_header_free_borrows).
        //     let borrow = unsafe { ComRef::try_from_raw(view) }.unwrap();
        //     assert_eq!(borrow.as_raw(), view);
        //     let missing = ComRaw { vtable: core::ptr::null(), ..view };
        //     assert_eq!(unsafe { ComRef::try_from_raw(missing) }.unwrap_err(), NC_E_POINTER);
        // F# constraint (Lean Wire.checkRequiredPair). The exact view keeps
        // (object 7, table 10). Either missing word stops before identity
        // lookup. Wire distinguishes two nulls from a single missing word.
        check "required absent" (Wire.checkRequiredPair unread identity empty = Error Wire.RequiredPairAbsent)
        for half in [halfObject; halfTable] do
            check "required half-null skips table" (Wire.checkRequiredPair unread identity half = Error Wire.MalformedPair)
            check "raw selection half-null skips catalog" (Wire.selectRawSharedView (fun _ _ -> unread ()) identity half = Error Wire.MalformedPair)
        check "required exact pair preserves words" (Wire.checkRequiredPair identityAt identity raw = Ok pair)
        // Rust in crates/host/src/persistence/children/tests.rs.
        //     let adapter = Children { values: &[] };
        //     let list = adapter.as_com_ref();
        //     assert_eq!(list.count(), Ok(0));
        //     assert_eq!(list.get(0).unwrap_err(), NC_E_OUT_OF_RANGE);
        // F# constraint (Lean Wire.checkRequiredPair). (20, 21) is the required
        // list loan. The list's count is zero after successful admission.
        // A missing word, another interface, or a stale digest skips count.
        let childrenIdentity = { identity with Iid = Guid("00000000-0000-0000-0000-000000000002") }
        let children : Wire.RawPair = { ObjectWord = 20n; TableWord = 21n }
        let childListIdentityAt = function
            | 21n -> Some childrenIdentity
            | 22n -> Some { childrenIdentity with Digest = stale.Digest }
            | table -> identityAt table
        let countChildren (from: Wire.PresentPair) =
            if from.ObjectWord = 20n then 0 else unread ()
        check "required leaf dispatches a live empty list"
            (Wire.checkRequiredPair childListIdentityAt childrenIdentity children |> Result.map countChildren = Ok 0)
        for table in [10n; 22n] do
            check "wrong leaf IID or digest skips count"
                (Wire.checkRequiredPair childListIdentityAt childrenIdentity { children with TableWord = table }
                 |> Result.map unread = Error Wire.WrongIdentity)
        for missing, error in
            [ empty, Wire.RequiredPairAbsent
              { children with ObjectWord = 0n }, Wire.MalformedPair
              { children with TableWord = 0n }, Wire.MalformedPair ] do
            check "incomplete leaf skips table and count"
                (Wire.checkRequiredPair unread childrenIdentity missing |> Result.map unread = Error error)

        // A Rust method thunk recovers its receiver before dispatch.
        // F# constraint (Lean Wire.withReceiver). Zero skips recovery. A live
        // receiver supplies the original object address to recovery.
        check "receiver recovery sees the original address" (Wire.withReceiver raw.ObjectWord Ok = Ok 7n)
        check "null receiver skips recovery" (Wire.withReceiver 0n unread = Error Wire.RequiredPairAbsent)

        // Rust in crates/core/src/arc.rs (nullable_slots_and_header_free_borrows).
        //     let raw_absent = ValueOption::<ComRaw<IUnknown>>::from_option(None);
        //     let raw_null = ValueOption::from_option(Some(ComRaw::<IUnknown>::null()));
        //     let raw_invalid = ValueOption { present: 2, payload: MaybeUninit::uninit() };
        //     unsafe {
        //         assert!(ComRef::<IUnknown>::try_from_optional_raw(raw_absent).unwrap().is_none());
        //         assert_eq!(ComRef::<IUnknown>::try_from_optional_raw(raw_null).unwrap_err(), NC_E_POINTER);
        //         assert_eq!(ComRef::<IUnknown>::try_from_optional_raw(raw_invalid).unwrap_err(), NC_E_INVALID_TAG);
        //     }
        // F# constraint (Lean Wire.checkBorrowedPair and Wire.Tagged.decode).
        // Tag 0 returns Ok None without reading the pair. Tag 1 reads it and
        // requires both words. Every other tag returns InvalidTag without a read.
        for tag in [0uy .. 255uy] do
            let wire : Wire.Tagged<Wire.RawPair> =
                { Tag = tag; Read = if tag = 1uy then (fun () -> raw) else unread }
            let expected =
                match tag with
                | 0uy -> Ok None
                | 1uy -> Ok (Some pair)
                | _ -> Error Wire.InvalidTag
            check "all 256 optional loan tags" (Wire.checkBorrowedPair identityAt identity (Wire.Optional wire) = expected)
        check "selected both-null is a required-pair error"
            (Wire.checkBorrowedPair unread identity (Wire.Optional (Wire.present empty)) = Error Wire.RequiredPairAbsent)
        for half in [halfObject; halfTable] do
            check "selected half-null skips identity lookup"
                (Wire.checkBorrowedPair unread identity (Wire.Optional (Wire.present half)) = Error Wire.MalformedPair)
        check "optional round trip keeps the alternative exact table"
            (Wire.checkBorrowedPair identityAt identity (Wire.Optional (Wire.encodeOptional unread (Some alternate))) = Ok (Some alternate))
        // Rust in crates/core/src/arc.rs (validate_present_table).
        // A mismatched IID returns NC_E_NOINTERFACE. A stale digest for the
        // same IID returns NC_E_ABI_VERSION. Missing metadata returns NC_E_POINTER.
        // F# constraint (Lean Wire.checkPresent). Table 12 has a stale digest,
        // table 13 a different IID. Lean groups these under WrongIdentity.
        for tableWord, error in [12n, Wire.WrongIdentity; 13n, Wire.WrongIdentity; 14n, Wire.MissingIdentity] do
            check "signed rejection after shape"
                (Wire.checkRequiredPair identityAt identity { raw with TableWord = tableWord } = Error error)
        // F# constraint (Lean Wire.completeResult). The Rust caller checks
        // status before reading its output slot. On success the IDL declaration
        // supplies Access.Exclusive for a returned ComMut.
        check "negative status skips even the tag and table readers"
            (Wire.completeResult unread identity Access.Exclusive (Wire.Failure 4u) unread = Wire.Rejected (Wire.Native 4u, None))
        check "typed ordinary result records declared access and exact pair"
            (Wire.completeResult identityAt identity Access.Exclusive Wire.Success (fun () -> Wire.Required raw) =
              Wire.Accepted (Some (Wire.Borrowed (Access.Exclusive, pair))))
        check "native minimum status magnitude" (Wire.classifyNativeStatus Int32.MinValue = Wire.Failure 2147483648u)

        // Rust in crates/core/src/boxed.rs (ComBox::try_from_raw).
        //     let wire = boxed.into_raw();  // moves the right to drop the box
        //     let child = unsafe { ComBox::<IValueAbi>::try_from_raw(wire) }?;
        // F# constraint (Lean Wire.adoptBoxedInput). Exact alternate (7, 11)
        // becomes canonical (7, 10). A rejected complete transfer still owes
        // one drop for its original object and carries those original words.
        let lookup objectWord requested =
            if objectWord = 7n && requested = identity then Ok 10n else Error Wire.WrongIdentity
        let tables : Wire.TableLookup = { SuppliedIdentity = identityAt; BoxedCanonical = lookup }
        let token = Wire.Shared pair
        let sharedResult = Wire.Accepted (Some (Wire.Owned token))
        check "box canonicalizes but keeps original object"
            (Wire.adoptBoxedInput tables identity (Wire.toRaw alternate) = Wire.Accepted (Some (Wire.Owned (Wire.Boxed pair))))
        let earlyTables = { tables with BoxedCanonical = fun _ _ -> unread () }
        check "wrong boxed identity skips lookup and owes original box"
            (Wire.adoptBoxedInput earlyTables identity (Wire.toRaw stalePair) =
              Wire.Rejected (Wire.WrongIdentity, Some (Wire.Boxed stalePair)))
        let rejectingTables = { tables with BoxedCanonical = fun _ _ -> Error Wire.WrongIdentity }
        check "boxed canonical rejection owes original table"
            (Wire.adoptBoxedInput rejectingTables identity (Wire.toRaw alternate) =
              Wire.Rejected (Wire.WrongIdentity, Some (Wire.Boxed alternate)))
        // Rust raw weak transfer (crates/core/src/weak.rs and testing.rs).
        //     let weak_wire = observer.into_raw();  // one control word
        //     let missing = NcSharedWeakRaw { control: core::ptr::null_mut() };
        //     assert_eq!(unsafe { testing::try_weak_from_raw::<IValueAbi>(missing) }.unwrap_err(), NC_E_POINTER);
        // F# constraint (Lean Wire.adoptWeakInput). Zero carries no credit and
        // skips identity checks. A complete rejected transfer still owes one
        // weak release at its original control address.
        check "raw null weak has no cleanup"
            (Wire.adoptWeakInput (fun _ _ -> unread ()) identity { ControlWord = 0n } =
              Wire.Rejected (Wire.RequiredPairAbsent, None))
        check "raw complete rejected weak owes its control"
            (Wire.adoptWeakInput (fun _ _ -> Error Wire.WrongIdentity) identity { ControlWord = 7n } =
              Wire.Rejected (Wire.WrongIdentity, Some (Wire.WeakShared 7n)))
        check "raw exact weak carries its control"
            (Wire.adoptWeakInput (fun control expected -> if control = 7n && expected = identity then Ok () else unread ())
                identity { ControlWord = 7n } = Wire.Accepted (Some (Wire.Owned (Wire.WeakShared 7n))))
        // Rust in crates/core/src/factory_result.rs (complete_present).
        //     if self.status.is_err() { return Err(self.status); }
        //     let owner = ManuallyDrop::into_inner(unsafe { self.payload.owner });
        // F# constraint (Lean Wire.completeNativeFactory). A negative status
        // skips the owner arm. Positive status 1 selects a required transfer.
        // A complete stale transfer still owes its original strong release.
        check "negative factory status skips the raw arm"
            (Wire.completeNativeFactory unread identity -4 unread = Wire.Rejected (Wire.Native 4u, None))
        check "factory code one forwards original exact pair"
            (Wire.completeNativeFactory identityAt identity 1 (fun () -> Wire.toRaw alternate) =
              Wire.Accepted (Some (Wire.Owned (Wire.Shared alternate))))
        check "complete factory rejection owes original pair"
            (Wire.completeNativeFactory identityAt identity 1 (fun () -> Wire.toRaw stalePair) =
              Wire.Rejected (Wire.WrongIdentity, Some (Wire.Shared stalePair)))
        check "erased projection selects another table at the same address"
            (Wire.completeFactoryProjection lookup identity alternate = sharedResult)
        check "erased projection rejection names original transfer"
            (Wire.completeFactoryProjection lookup stale alternate = Wire.Rejected (Wire.WrongIdentity, Some (Wire.Shared alternate)))

        // Rust in tests/com/integration-tests/borrowed_calls.rs, scenario 0.
        //     let mut good = NcOutputBuffer::new();
        //     let mut bad = NcOutputBuffer::new();
        //     let result = borrowed.malformed_output(good.output(0, 1), bad.output(0, 1), 0);
        //     assert_eq!(result.unwrap_err(), NC_E_INVALID_ARG);
        //     assert!(good.is_empty() && bad.is_empty());
        //     assert_eq!(events.destroyed.get(), 1);
        // F# constraint (Lean Output.complete). Read the main result first.
        // If an element in the second prefix fails, publish no lengths and
        // return the original transferred owner for release. Code 4 is the
        // magnitude of NC_E_INVALID_ARG. A returned loan owes no release.
        let good : Output.Prefix = { Capacity = 1UL; Written = 1UL; Check = fun _ -> Ok () }
        let late : Output.Prefix =
            { Capacity = 3UL; Written = 3UL
              Check = function 0UL -> Ok () | 1UL -> Error 4u | _ -> unread () }
        let countError : Output.Prefix = { Capacity = 1UL; Written = 2UL; Check = unread }
        let unreachable : Output.Prefix = { good with Check = unread }
        let mismatched = Wire.Rejected (Wire.WrongIdentity, Some token)
        check "main result error wins over all output errors"
            (Output.complete mismatched [unreachable; countError] = Output.Failure (Output.Error.Result Wire.WrongIdentity, Some token))
        check "first failing element retains typed owner custody"
            (Output.complete sharedResult [good; late; unreachable] = Output.Failure (Output.Error.Element 4u, Some token))
        check "borrowed result owes no owner cleanup on failure"
            (Output.complete (Wire.Accepted (Some (Wire.Borrowed (Access.Shared, pair)))) [countError] =
              Output.Failure (Output.Error.CountOutOfRange, None))
        check "single forwarded prefix publishes its checked length"
            (Output.complete sharedResult [good] |> Output.forwardedCount = 1UL)
        check "a rejected prefix leaves the forwarded count at zero"
            (Output.complete sharedResult [countError] |> Output.forwardedCount = 0UL)
        // Rust generated methods return ComArc, ComBox, or ComWeak by value.
        // F# constraint (Lean Wire.completeNativeOwner and Output.complete). These slots
        // carry one owner each. Valid outputs publish the owner. A later
        // failure returns the same owner as a cleanup obligation.
        let slots =
            [ Wire.RequiredShared (fun () -> pair), token
              Wire.RequiredBoxed (fun () -> pair), Wire.Boxed pair
              Wire.RequiredWeak (fun () -> 7n), Wire.WeakShared 7n
              Wire.OptionalShared (fun () -> Wire.present pair), token ]
        for slot, credit in slots do
            let owned = Some (Wire.Owned credit)
            check "all selected typed owner forms publish with valid buffers"
                (Output.complete (Wire.completeNativeOwner 1 slot) [good; good] = Output.Success (owned, [1UL; 1UL]))
            check "all selected typed owner forms owe their original credit on late failure"
                (Output.complete (Wire.completeNativeOwner 0 slot) [good; countError] = Output.Failure (Output.Error.CountOutOfRange, Some credit))
        for slot in [Wire.RequiredShared unread; Wire.RequiredBoxed unread; Wire.RequiredWeak unread; Wire.OptionalShared unread] do
            check "negative method status gates every owner slot"
                (Output.complete (Wire.completeNativeOwner -4 slot) [unreachable] = Output.Failure (Output.Error.Result (Wire.Native 4u), None))
        // Rust Option<ComArc<I>> and companion NcOutputBuffer values.
        // Rust in borrowed_calls.rs, scenario 2, writes an optional None
        // while the second output still contains an invalid bool.
        //     unsafe { out.write(ValueOption::from_option(None)) };
        //     return NcStatus::from_code(1);
        // F# constraint (Lean Wire.completeNativeOwner and Output.complete).
        // With status 1 and tag 0, valid companion lengths still publish and
        // a bad prefix still rejects the call. An invalid tag skips all prefixes.
        let optional tag = Wire.OptionalShared (fun () -> { Tag = tag; Read = unread })
        check "tag zero still publishes both valid nonempty prefixes"
            (Output.complete (Wire.completeNativeOwner 1 (optional 0uy)) [good; good] = Output.Success (None, [1UL; 1UL]))
        check "absent still checks capacity"
            (Output.complete (Wire.completeNativeOwner 1 (optional 0uy)) [countError] = Output.Failure (Output.Error.CountOutOfRange, None))
        check "invalid tag skips payload and buffers"
            (Output.complete (Wire.completeNativeOwner 0 (optional 255uy)) [unreachable] = Output.Failure (Output.Error.Result Wire.InvalidTag, None))

        // Rust in examples/com-host/src/main.rs (empty caption).
        //     assert_eq!(ExampleObjectAbi::with_caption(object.as_com_ref(), |_| ()), Ok(None));
        // F# constraint (Lean Wire.replayVisitor). One absent delivery
        // completes without opening a loan. A present delivery completes
        // only after the visitor returns.
        let visit status events =
            Wire.replayVisitor identityAt identity Wire.Unvisited events
            |> Option.map (Wire.completeVisitor status)
        let deliver = Wire.Attempt (Wire.present raw)
        check "first absent delivery completes without visitor"
            (visit Wire.Success [Wire.Attempt absent] = Some (Ok Wire.Delivery.Absent))
        check "present delivery completes after one finish"
            (visit Wire.Success [deliver; Wire.Finish] = Some (Ok Wire.Delivery.Visited))
        // Rust in crates/core/src/scoped_result/tests.rs (reentrant duplicate).
        //     assert!(matches!(result, Err(NC_E_INVALID_ARG)));
        //     assert_eq!(visits.get(), 1);
        //     assert_eq!(drops.get(), 1);
        // F# constraint (Lean Wire.later_delivery_does_not_validate and
        // Wire.replay_duplicate). The second Attempt ignores the payload,
        // even inside a visit. Finish preserves the duplicate error.
        check "duplicate skips payload and stays terminal on finish"
            (visit Wire.Success [deliver; Wire.Attempt { Tag = 1uy; Read = unread }; Wire.Finish] =
              Some (Error Wire.VisitorCardinality))
        check "missing callback on successful status is a protocol error"
            (visit Wire.Success [] = Some (Error Wire.VisitorCardinality))
        check "native failure before delivery is preserved"
            (visit (Wire.Failure 11u) [] = Some (Error (Wire.Native 11u)))
        check "native failure after absent callback is a protocol error"
            (visit (Wire.Failure 11u) [Wire.Attempt absent] = Some (Error Wire.VisitorCardinality))
        check "invalid tag consumes the first attempt without using its reader"
            (visit Wire.Success [Wire.Attempt { Tag = 2uy; Read = unread }] = Some (Error Wire.InvalidTag))
module BorrowExamples =
    open Borrow

    let private require description condition =
        if not condition then failwith description

    let private expect description = function
        | Some state -> state
        | None -> failwith description

    let private local = { Send = false; Sync = false }
    let private send = { Send = true; Sync = false }
    let private sync = { Send = false; Sync = true }
    let private shared = { Send = true; Sync = true }
    let private receiverRoot = root 1UL
    let private field = descend receiverRoot [0UL]

    let private identity nominal signature : Wire.Identity =
        { Iid = System.Guid(nominal, 0s, 0s, 0uy, 0uy, 0uy, 0uy, 0uy, 0uy, 0uy, 0uy)
          Digest = Wire.digest (List.replicate 32 signature) }

    let private raw objectWord tableWord : Wire.RawPair =
        { ObjectWord = objectWord; TableWord = tableWord }

    let private pair objectWord tableWord =
        match Wire.admitRequired (raw objectWord tableWord) with
        | Ok found -> found
        | Error error -> failwithf "Fixture pair is incomplete: %A" error

    let private fieldGrant invocation slot receiverAccess receiverMode access mode =
        { Invocation = invocation
          Slot = slot
          Receiver = receiverRoot
          ReceiverAccess = receiverAccess
          ReceiverMode = receiverMode
          ReceiverObject = 10n
          Lender = field
          LenderObject = 11n
          LenderAccess = access
          Access = access
          Mode = mode
          Identity = identity (int slot.DeclaringInterface) (byte slot.Ordinal)
          Pair = pair 11n (100n + nativeint slot.Ordinal)
          LenderMode = mode
          Guard = receiverRoot }

    let private fixtures declarations grants =
        let matching property value =
            List.tryFind (fun (grant, _) -> property grant = value) grants
            |> Option.map fst

        let slots = Map.ofList declarations

        { Slots = fun slot -> Map.tryFind slot slots
          Granted = fun grant delivery -> List.contains (grant, delivery) grants
          IdentityAt = fun table -> matching (fun grant -> grant.Pair.TableWord) table |> Option.map (fun grant -> grant.Identity)
          InvokedSlot = fun call -> matching (fun grant -> grant.Invocation) call |> Option.map (fun grant -> grant.Slot) }

    let private issue path request = Event.At (path, LoanEvent.Issue request)
    let private finish path scope = Event.At (path, LoanEvent.Finish scope)
    let private finishResult path grant = Event.At (path, LoanEvent.FinishResult grant)
    let private reborrow path scope access = issue path (Request.Reborrow (scope, access))
    let private result path delivery grant = issue path (Request.ReturnResult (delivery, grant))
    let private child = Branch.Child
    let private older = Branch.OlderReader

    // accepted runs Borrow.advance and expects Some nextState. refused expects
    // None. Each accepted transition also checks the claims and tree validity
    // from Borrow.Trace.preserves, claim_within, and writer_is_only_claim.
    let private accepted context authority state event =
        let next = advance context authority state event |> expect "Borrow event should advance."
        let active = claims authority.Access authority.Place next.Loans
        require "Every installed edge must remain valid." (valid context authority next.Loans)
        require "Every active claim must stay in the authority tree."
            (active |> List.forall (fun (_, place) -> within authority.Place place))
        require "An active writer must have sole access." (List.length active = 1 || List.forall (fun (access, _) -> access = Access.Shared) active)
        next

    let private refused context authority state event =
        require "Borrow event must be refused." (advance context authority state event |> Option.isNone)

    let private completion grant state =
        Wire.completeVisitor Wire.NativeStatus.Success (progress grant.Invocation state)

    // Rust with a ComBox owner.
    //     let mut writer = owner.as_com_mut();
    //     { let reader = writer.as_com_ref(); let _ = reader.as_raw(); }
    //     let writer_again = writer.as_com_mut();
    // F# constraint (Lean Borrow.LoanStep). While the nested reader is
    // live, a new writer and ending the outer writer both fail. Finish
    // the reader at [child] to permit the next mutable reborrow there.
    let private reborrowScopes () =
        let authority = { Access = Access.Exclusive; Place = receiverRoot; Mode = local }
        let advance = accepted empty authority
        let writer = advance start (reborrow [] Scope.Ordinary Access.Exclusive)
        let reading = advance writer (reborrow [child] Scope.Ordinary Access.Shared)
        require "A writer's shared reborrow leaves only readers."
            (claims authority.Access authority.Place reading.Loans = [(Access.Shared, receiverRoot); (Access.Shared, receiverRoot)])
        refused empty authority reading (reborrow [child] Scope.Ordinary Access.Exclusive)
        refused empty authority reading (finish [] Scope.Ordinary)
        let writing = advance (advance reading (finish [child] Scope.Ordinary))
                            (reborrow [child] Scope.Ordinary Access.Exclusive)
        require "The nested writer becomes the only active claim."
            (claims authority.Access authority.Place writing.Loans = [(Access.Exclusive, receiverRoot)])
        refused empty authority writer (reborrow [child] Scope.Worker Access.Exclusive)

        let syncOnly = { authority with Mode = sync }
        accepted empty syncOnly start (reborrow [] Scope.Worker Access.Shared) |> ignore
        refused empty { authority with Mode = send } start (reborrow [] Scope.Worker Access.Shared)
        refused empty authority start (issue [] (Request.SelectFacet (Access.Exclusive, shared)))

    // Rust in exclusive_com.rs (Container::child_read takes &mut self).
    //     let read = container.child_read().unwrap();
    //     assert!(read.value().is_ok()); // last use of the child loan
    //     container.remove().unwrap();
    // The proof/tests/fail/read_mutably_borrowed_source.rs probe places a
    // receiver access before the child's last use and gets E0502.
    // F# constraint (Lean Borrow.exclusive_source_suspends_lender). The
    // grant's ReceiverAccess is Exclusive while Access is Shared. That
    // leaves one read claim on the child and no access to the receiver.
    let private receiverReservationAndOwner () =
        let grant = fieldGrant 1UL { DeclaringInterface = 1UL; Ordinal = 6UL } Access.Exclusive local Access.Shared shared
        let context = fixtures [(grant.Slot, declaration grant Delivery.Ordinary)] [(grant, Delivery.Ordinary)]
        let authority = { Access = Access.Exclusive; Place = receiverRoot; Mode = local }
        let issue = result [] Delivery.Ordinary grant
        let borrowed = accepted context authority start issue
        require "The read result of a mutable receiver still reserves the receiver." (lenderAccess authority.Access borrowed.Loans = None)
        require "The read result refers to the separately allocated child."
            (grant.ReceiverObject <> grant.LenderObject
             && claims authority.Access authority.Place borrowed.Loans = [(Access.Shared, field)])
        refused context authority borrowed (reborrow [] Scope.Ordinary Access.Shared)

        // Rust compiler probe in interface_wrapper_type_checks.rs.
        //     let view = input.as_com_ref();
        //     parent.store(input); // E0505 while view is still used
        //     let _ = view.value();
        // F# constraint (Lean Boxed.owner_action_requires_idle). Transfer
        // and Destroy both fail on active. Finish the loan to permit either.
        let owner = Boxed.start 1UL
        let apply = Boxed.advance context local receiverRoot
        let active = apply owner (Boxed.Action.Borrow issue) |> expect "The owner lends its child."
        require "A live loan prevents move or drop." (apply active Boxed.Action.Destroy = None && apply active (Boxed.Action.Transfer 1UL) = None)
        let idle = apply active (Boxed.Action.Borrow (finish [] Scope.Ordinary)) |> expect "Child loan should end."
        let sameThread = apply idle (Boxed.Action.Transfer 1UL) |> expect "An idle Local box can move on its thread."
        let destroyed = apply sameThread Boxed.Action.Destroy |> expect "An idle box can drop."
        require "Destruction is terminal." (apply destroyed Boxed.Action.Destroy = None && apply destroyed (Boxed.Action.Borrow issue) = None)
        require "Cross-thread movement takes Send." (Boxed.advance context send receiverRoot idle (Boxed.Action.Transfer 2UL) = Some (Boxed.start 2UL))
        require "Sync alone supplies no owner transfer." (Boxed.advance context sync receiverRoot idle (Boxed.Action.Transfer 2UL) = None)

    // Rust in exclusive_com.rs (abi_container_transfer_and_removal_preserve_exclusive_ownership).
    //     let first = container.child().unwrap();
    //     let second = container.child().unwrap();
    //     assert!(first.same_object(second));
    //     let mut child = container.child_mut().unwrap(); // after both reads
    // F# constraint (Lean Borrow.Tree and Borrow.LoanStep). Two edges can
    // name the same field. Finish [older] to remove just the first one.
    // A writer needs both edges to end.
    let private siblingsAndModes () =
        let make invocation ordinal receiverAccess access mode =
            fieldGrant invocation { DeclaringInterface = 3UL; Ordinal = ordinal } receiverAccess local access mode
        let left = make 2UL 2UL Access.Shared Access.Shared shared
        let right = make 3UL 3UL Access.Shared Access.Shared send
        let writer = make 4UL 4UL Access.Exclusive Access.Exclusive shared
        let grants = [left; right; writer]
        let context = fixtures
                            (grants |> List.map (fun grant -> grant.Slot, declaration grant Delivery.Ordinary))
                            (grants |> List.map (fun grant -> grant, Delivery.Ordinary))
        let authority = { Access = Access.Exclusive; Place = receiverRoot; Mode = local }
        let advance = accepted context authority
        let readers = advance (advance start (result [] Delivery.Ordinary left)) (result [] Delivery.Ordinary right)
        require "Both child readers coexist with the lender's residual read."
            (claims authority.Access authority.Place readers.Loans = [(Access.Shared, field); (Access.Shared, field); (Access.Shared, receiverRoot)])
        refused context authority readers (result [] Delivery.Ordinary writer)
        // Rust in local_shared_owner_lends_two_interfaces_from_one_boxed_child.
        //     let shared = receiver.shared_child();
        //     let transfer = receiver.transfer_child();
        //     assert_eq!(shared.as_raw().object, transfer.as_raw().object);
        //     std::thread::scope(|scope| {
        //         assert_eq!(scope.spawn(move || shared.value()).join().unwrap(), Ok(42));
        //     });
        // F# constraint (Lean Borrow.read_worker_requires_sync). The newest
        // edge is Send-only, so its read cannot go to a worker. The older
        // Shared facet has Sync. Its worker must join before that edge ends.
        refused context authority readers (reborrow [child] Scope.Worker Access.Shared)
        let running = advance readers (reborrow [older; child] Scope.Worker Access.Shared)
        refused context authority running (finish [older] Scope.Ordinary)
        let joined = advance running (finish [older; child] Scope.Worker)
        let stillReading = advance joined (finish [older] Scope.Ordinary)
        refused context authority stillReading (result [] Delivery.Ordinary writer)
        let idle = advance stillReading (finish [] Scope.Ordinary)
        advance idle (result [] Delivery.Ordinary writer) |> ignore

        let stronger = { right with Mode = shared }
        let widenedContext = { context with Granted = fun _ _ -> true }
        refused widenedContext authority start (result [] Delivery.Ordinary stronger)

    // Rust in exclusive_com.rs (scoped_mutable_result_holds_field_guard_through_joined_worker).
    //     IGuardedCellAbi::with_child_mut(provider.as_com_ref(), |mut loan| {
    //         std::thread::scope(|scope| {
    //             let mut loan = loan.as_com_mut();
    //             scope.spawn(move || loan.set(84)).join().unwrap().unwrap();
    //         });
    //         assert_eq!(loan.value(), Ok(84));
    //     }).unwrap().unwrap();
    // F# constraint (Lean Borrow.Step and Borrow.writing_worker_checks_returned_permission).
    // The provider's RefCell guard owns the selected field projection. The
    // path is guard -> field -> reborrow -> visitor -> worker. The returned
    // facet has Send and no Sync, so the worker can write. Join it before
    // finishing the visit, then end the reborrow and the field projection.
    let private independentGuard () =
        let guard = root 2UL
        let selected = descend guard [0UL]
        let sibling = descend guard [1UL]
        let initial = fieldGrant 5UL { DeclaringInterface = 2UL; Ordinal = 9UL } Access.Shared local Access.Exclusive send
        let grant = { initial with Lender = selected; LenderMode = local; Guard = guard }
        let other = { grant with Invocation = 6UL; Lender = sibling; LenderObject = 12n; Pair = pair 12n grant.Pair.TableWord }
        let replacement = { other with Invocation = 7UL; Lender = selected }
        let relay =
            { grant with Invocation = 8UL; Slot = { grant.Slot with Ordinal = 10UL }
                         Receiver = guard; ReceiverMode = local; ReceiverAccess = Access.Exclusive }
        let external =
            { grant with Invocation = 9UL; Slot = { grant.Slot with Ordinal = 11UL } }
        let context = fixtures
                            [(grant.Slot, declaration grant Delivery.Visitor)
                             (relay.Slot, declaration relay Delivery.Ordinary)
                             (external.Slot, declaration external Delivery.Ordinary)]
                            [(grant, Delivery.Visitor); (other, Delivery.Visitor); (replacement, Delivery.Visitor)
                             (relay, Delivery.Ordinary); (external, Delivery.Ordinary)]
        let authority = { Access = Access.Exclusive; Place = guard; Mode = local }
        let advance = accepted context authority
        let project value = advance start (issue [] (Request.ProjectGuard value))
        let projected = project grant
        let narrowed = advance projected (reborrow [child] Scope.Ordinary Access.Exclusive)
        let entering = result [child; child] Delivery.Visitor grant
        let visiting = advance narrowed entering
        let workerPath = [child; child; child]
        let running = advance visiting (reborrow workerPath Scope.Worker Access.Exclusive)
        refused context authority running (finishResult [child; child] grant)
        refused context authority running (finish [child] Scope.Ordinary)
        refused context authority running (finish [] Scope.Ordinary)
        refused context authority visiting (reborrow workerPath Scope.Worker Access.Shared)
        let joined = advance running (finish workerPath Scope.Worker)
        let visited = advance joined (finishResult [child; child] grant)
        let idle = advance (advance visited (finish [child] Scope.Ordinary)) (finish [] Scope.Ordinary)
        require "Joined worker and guard complete the call." (idle.Loans = Tree.Idle && completion grant idle = Ok Wire.Delivery.Visited)

        refused context authority (project other) (result [child] Delivery.Visitor grant)
        refused context authority (project replacement) (result [child] Delivery.Visitor grant)
        refused context { authority with Place = sibling } start (result [] Delivery.Visitor grant)

        // F# constraint (Lean Borrow.Event.canNest). The projection and its
        // reborrow above can relay the visit. An ordinary result edge has
        // no rule for relaying an independent visit.
        let carriedThroughResult = advance start (result [] Delivery.Ordinary relay)
        refused context authority carriedThroughResult (result [child] Delivery.Visitor grant)
        // Rust analogue with an independent lender that covers the full
        // receiver-bounded lifetime.
        //     static EXTERNAL: u32 = 63;
        //     fn ordinary_result(_receiver: &mut ()) -> &u32 { &EXTERNAL }
        // F# constraint (Lean Borrow.LoanOrigin). There is no ordinary
        // result case with a different authority root. This refusal exposes
        // an existing limit of the model for the valid Rust lifetime above.
        refused context authority projected (result [child] Delivery.Ordinary external)

    // Rust in exclusive_com.rs (local_receiver_lends_an_independently_owned_facet_of_its_allocation).
    // In ISameAllocationLenderAbi::with_lend's callback:
    //     let raw_loan = loan.as_raw();
    //     assert_eq!(raw_loan, exact_shared);
    //     assert_eq!(raw_loan.object, raw_local.object);
    //     assert_ne!(raw_loan.vtable.cast::<c_void>(), raw_local.vtable.cast::<c_void>());
    // F# constraint (Lean Borrow.LoanOrigin and Borrow.Step.enter_admitted).
    // Receiver and Lender share an allocation address. Their RootId values
    // differ because the retained guard supplies the loan. The visitor
    // records the invocation and exact table, which must match at entry.
    let private visitorLedger () =
        let guard = root 3UL
        let baseSlot = { DeclaringInterface = 6UL; Ordinal = 0UL }
        let initial = fieldGrant 10UL baseSlot Access.Shared local Access.Shared shared
        let grant =
            { initial with Lender = guard; LenderObject = initial.ReceiverObject
                           Pair = pair initial.ReceiverObject 41n; Guard = guard }
        let retry = { grant with Invocation = 11UL }
        let localFacet = { grant with Invocation = 12UL; Slot = { baseSlot with Ordinal = 1UL }
                                      Identity = identity 6 1uy; Pair = pair grant.LenderObject 44n; Mode = local }
        let fixtures = fixtures
                            [(baseSlot, declaration grant Delivery.Visitor)
                             (localFacet.Slot, declaration localFacet Delivery.Visitor)]
                            [(grant, Delivery.Visitor); (retry, Delivery.Visitor); (localFacet, Delivery.Visitor)]
        let otherIdentity = identity 7 0uy
        let staleIdentity = identity 6 7uy
        let context =
            { fixtures with IdentityAt = function 42n -> Some otherIdentity | 43n -> Some staleIdentity | table -> fixtures.IdentityAt table }
        let authority = { Access = Access.Shared; Place = guard; Mode = shared }
        let advance = accepted context authority
        let entry = result [] Delivery.Visitor grant
        let visited = advance start entry
        refused context authority visited entry
        refused context authority visited (finishResult [] retry)
        let finished = advance visited (finishResult [] grant)
        refused context authority finished entry
        refused context authority start (result [] Delivery.Visitor { grant with Invocation = 13UL })
        let finishedTwice = advance (advance finished (result [] Delivery.Visitor retry)) (finishResult [] retry)
        require "A later invocation has its own first delivery."
            (completion grant finishedTwice = Ok Wire.Delivery.Visited && completion retry finishedTwice = Ok Wire.Delivery.Visited)

        let wrongAccess = { authority with Access = Access.Exclusive }
        let sharedPath = accepted context wrongAccess start (reborrow [] Scope.Ordinary Access.Shared)
        refused context wrongAccess sharedPath (result [child] Delivery.Visitor grant)
        refused context { Access = Access.Shared; Place = receiverRoot; Mode = local } start entry
        let unrelatedSlot = { baseSlot with DeclaringInterface = 7UL }
        let forgedSlot = { grant with Slot = unrelatedSlot }
        let generous =
            { context with Granted = fun _ _ -> true
                           Slots = fun slot -> if slot = unrelatedSlot then Some (declaration grant Delivery.Visitor) else context.Slots slot }
        refused generous authority start (result [] Delivery.Visitor forgedSlot)
        for table in [42n; 43n] do
            refused generous authority start (result [] Delivery.Visitor { grant with Pair = pair grant.LenderObject table })
        refused generous authority start (result [] Delivery.Visitor { grant with Identity = otherIdentity; Pair = pair grant.LenderObject 42n })
        refused generous authority start (result [] Delivery.Visitor { grant with Pair = pair 12n grant.Pair.TableWord })

        // Rust in scoped_result/tests.rs (reentrant duplicate).
        //     assert!(matches!(result, Err(NC_E_INVALID_ARG)));
        //     assert_eq!(visits.get(), 1);
        //     assert_eq!(drops.get(), 1);
        // F# constraint (Lean Borrow.Step.noLoan and Borrow.Step.finish).
        // The duplicate opens no loan and the first loan stays installed
        // until its visitor returns. After that, the invocation remains failed.
        let unread () = failwith "An inactive or duplicate callback read its payload."
        let duplicate = advance visited (Event.NoLoan (grant.Invocation, baseSlot, { Tag = 1uy; Read = unread }))
        require "A duplicate leaves the original callback's loan live." (duplicate.Loans = visited.Loans)
        let closed = advance duplicate (finishResult [] grant)
        require "Duplicate survives callback return."
            (closed.Loans = Tree.Idle && completion grant closed = Error Wire.Error.VisitorCardinality)

        // Rust's empty caption example returns Ok(None) without a visit.
        // F# constraint (Lean Borrow.Step.noLoan). An absent or invalid
        // first delivery leaves Tree.Idle and consumes the invocation.
        let firstNonLoans: (Wire.Tagged<Wire.RawPair> * Result<Wire.Delivery, Wire.Error>) list =
            [({ Tag = 0uy; Read = unread }, Ok Wire.Delivery.Absent)
             ({ Tag = 2uy; Read = unread }, Error Wire.Error.InvalidTag)
             (Wire.present (raw 0n 41n), Error Wire.Error.MalformedPair)]

        for slot, expected in firstNonLoans do
            let absentOrRejected = advance start (Event.NoLoan (grant.Invocation, baseSlot, slot))
            require "An absent or rejected first delivery owns no loan."
                (absentOrRejected.Loans = Tree.Idle && completion grant absentOrRejected = expected)
            refused context authority absentOrRejected entry
        refused context authority start (Event.NoLoan (grant.Invocation, unrelatedSlot, { Tag = 0uy; Read = unread }))
        refused context authority start (Event.NoLoan (grant.Invocation, baseSlot, Wire.present (Wire.toRaw grant.Pair)))

        // A Shared guard can first select a Local view, then keep that mode
        // through the scoped visit. The worker cannot inherit the guard's Sync.
        refused context authority start (result [] Delivery.Visitor localFacet)
        let selected = advance start (issue [] (Request.SelectFacet (Access.Shared, local)))
        let localVisit = advance selected (result [child] Delivery.Visitor localFacet)
        refused context authority localVisit (reborrow [child; child] Scope.Worker Access.Shared)
        refused context authority localVisit (finish [] Scope.Ordinary)
        let localFinished = advance localVisit (finishResult [child] localFacet)
        require "The selected view can end after its callback returns."
            ((advance localFinished (finish [] Scope.Ordinary)).Loans = Tree.Idle)

    // Rust in exclusive_com.rs (derived_mutable_loan_uses_inherited_ordinary_and_scoped_lenders).
    //     let read = derived.child_read().unwrap();
    //     std::thread::scope(|scope| scope.spawn(move || assert_eq!(read.value(), Ok(42))).join().unwrap());
    //     derived.reset().unwrap();
    //     let written = IExclusiveLenderAbi::with_child_visit(derived.as_com_mut(), |mut child| {
    //         std::thread::scope(|scope| scope.spawn(move || child.set(73)).join().unwrap())
    //     });
    //     assert_eq!(written, Ok(Some(Ok(()))));
    // F# constraint (Lean BorrowExamples.lean). Both grants use slots from
    // the base interface and reserve the derived receiver. Its next use
    // waits for the worker and result loan to finish.
    let private inheritedLoans () =
        let baseSlot = { DeclaringInterface = 5UL; Ordinal = 0UL }
        let read = fieldGrant 14UL baseSlot Access.Exclusive local Access.Shared shared
        let visit = fieldGrant 15UL { baseSlot with Ordinal = 1UL } Access.Exclusive local Access.Exclusive shared
        let context = fixtures
                            [(read.Slot, declaration read Delivery.Ordinary); (visit.Slot, declaration visit Delivery.Visitor)]
                            [(read, Delivery.Ordinary); (visit, Delivery.Visitor)]
        let authority = { Access = Access.Exclusive; Place = receiverRoot; Mode = local }
        let advance = accepted context authority
        let reading = advance start (result [] Delivery.Ordinary read)
        let runningReader = advance reading (reborrow [child] Scope.Worker Access.Shared)
        refused context authority runningReader (finish [] Scope.Ordinary)
        let readFinished = advance (advance runningReader (finish [child] Scope.Worker)) (finish [] Scope.Ordinary)
        let visiting = advance readFinished (result [] Delivery.Visitor visit)
        let runningWriter = advance visiting (reborrow [child] Scope.Worker Access.Exclusive)
        refused context authority runningWriter (finishResult [] visit)
        require "An inherited call keeps the exclusive receiver reserved."
            (lenderAccess authority.Access runningWriter.Loans = None)
        let joined = advance runningWriter (finish [child] Scope.Worker)
        let finished = advance joined (finishResult [] visit)
        require "Ordinary and visitor results release the same receiver after their workers join."
            (finished.Loans = Tree.Idle && completion visit finished = Ok Wire.Delivery.Visited)

    // Rust in exclusive_com.rs (moved_inputs_support_receiver_and_scoped_loans).
    //     assert_eq!(
    //         IContainerAbi::with_visit_input(container.as_com_ref(), child, |loan| {
    //             assert_eq!(local_drops.load(Ordering::SeqCst), 0);
    //             loan.value().unwrap()
    //         }),
    //         Some(42)
    //     );
    //     assert_eq!(local_drops.load(Ordering::SeqCst), 1);
    // F# constraint (Lean BorrowExamples.provider_local_loan_ends_before_moved_input_drops).
    // The call owns the moved box. Its local authority root lends to the
    // visitor. Destroy can succeed only after the callback loan ends.
    let private movedInputLoan () =
        let providerBox = root 4UL
        let slot = { DeclaringInterface = 1UL; Ordinal = 7UL }
        let initial = fieldGrant 16UL slot Access.Shared local Access.Shared shared
        let grant =
            { initial with Lender = providerBox; Guard = providerBox; LenderAccess = Access.Exclusive }
        let context = fixtures [(slot, declaration grant Delivery.Visitor)] [(grant, Delivery.Visitor)]
        let apply = Boxed.advance context shared providerBox
        let entering = Boxed.Action.Borrow (result [] Delivery.Visitor grant)
        let active = apply (Boxed.start 2UL) entering |> expect "The provider-owned input lends through its own tree."
        require "The provider-local input must survive the callback." (apply active Boxed.Action.Destroy = None)
        let finished = apply active (Boxed.Action.Borrow (finishResult [] grant)) |> expect "The provider callback returns."
        require "The provider can drop after callback return." (apply finished Boxed.Action.Destroy = Some Boxed.State.Destroyed)

    // Rust in exclusive_com.rs (boxed_inputs_drop_on_early_rejection).
    //     let status = unsafe { ((*raw.vtable).offer)(raw.object, half, 0, right.into_raw(), &mut output) };
    //     assert_eq!(status, NC_E_POINTER);
    //     assert_eq!(drops.load(Ordering::SeqCst), 1);
    //     assert_eq!(calls.get(), 0);
    // F# constraint (Lean Boxed.malformed_moved_input_preserves_other_cleanup).
    // The half-null slot contributes no box. The other slot still owes
    // its drop, whichever parameter came first. A valid import can
    // canonicalize its table while preserving the original allocation.
    let private movedInputCustody () =
        let exact = identity 8 0uy
        let stale = identity 8 1uy
        let actual = raw 70n 71n
        let canonical = pair 70n 72n
        let original = pair 70n 71n
        let lookup : Wire.TableLookup =
            { SuppliedIdentity = fun table -> if table = 71n then Some exact else None
              BoxedCanonical = fun address expected ->
                    if address = 70n && expected = exact then Ok 72n else Error Wire.Error.MissingIdentity }
        let cleanup = Boxed.rejectedEntryCleanup lookup
        for malformed in [raw 0n 71n; raw 70n 0n] do
            require "Half-null inputs cannot skip another parameter's adopted box."
                (cleanup [(exact, malformed); (exact, actual)] = [canonical]
                 && cleanup [(exact, actual); (exact, malformed)] = [canonical])
            require "A rejected complete box owes its original pair in either parameter order."
                (cleanup [(stale, actual); (exact, malformed)] = [original]
                 && cleanup [(exact, malformed); (stale, actual)] = [original])
        let missing = { lookup with BoxedCanonical = fun _ _ -> Error Wire.Error.MissingIdentity }
        require "Failed canonical lookup still owes original boxed custody."
            (Boxed.rejectedEntryCleanup missing [(exact, actual)] = [original])

    let run () =
        reborrowScopes ()
        receiverReservationAndOwner ()
        siblingsAndModes ()
        independentGuard ()
        visitorLedger ()
        inheritedLoans ()
        movedInputLoan ()
        movedInputCustody ()
module SharedExamples =
    open Shared
    open SharedCustody

    let private require name condition =
        if not condition then failwith name

    let private some name = function
        | Some value -> value
        | None -> failwith name

    let private ok = function
        | Ok value -> value
        | Error cause -> failwithf "Unexpected checked error %A" cause

    let private identity iid byte : Wire.Identity =
        { Iid = iid; Digest = Wire.digest (List.replicate 32 byte) }

    let private rootIdentity = identity (System.Guid "00000000-0000-0000-0000-000000000001") 1uy
    let private facetAIdentity = identity (System.Guid "00000000-0000-0000-0000-000000000002") 2uy
    let private facetBIdentity = identity (System.Guid "00000000-0000-0000-0000-000000000003") 3uy
    let private stale = identity rootIdentity.Iid 4uy

    let private pair control table =
        Wire.admitRequired { ObjectWord = control; TableWord = table } |> ok

    let private identityAt = function
        | 10n | 13n -> Some rootIdentity
        | 11n -> Some facetAIdentity
        | 12n -> Some facetBIdentity
        | _ -> None

    let private knownControl control = control = 7n || control = 8n

    let private lookup control requested =
        if knownControl control && requested = rootIdentity then Ok 10n
        elif knownControl control && requested = facetAIdentity then Ok 11n
        elif knownControl control && requested = facetBIdentity then Ok 12n
        else Error Wire.WrongIdentity

    let private root = pair 7n 10n
    let private alternateRoot = pair 7n 13n
    // state owners pending weakOwners phase counts one allocation's handles.
    // An ordinary owner and a pending upgrade each supply one strong count.
    // weakOwners counts ComWeak handles. Shared.State adds the implicit weak
    // count that keeps the allocation in place during value destruction.
    let private world = Map.ofList [ 7n, state 1I 0I 1I Live; 8n, state 1I 1I 1I Live ]
    let private expired = state 0I 0I 1I Destroyed
    let private expiredWorld = Map.ofList [ 7n, expired; 8n, expired ]

    let private checkLocal () =
        // Shared.step_valid, terminal_zero, and reclaimed_has_no_successful_step
        // checked over this finite set of valid snapshots.
        let actions =
            [ Ordinary RetainStrong; Ordinary ReleaseStrong; Ordinary RetainWeak
              Ordinary ReleaseWeak; Ordinary FinishDestruction
              AcquireForUpgrade; LookupSucceeded; LookupFailed ]
        for owners in 0 .. 3 do
            for pending in 0 .. 3 do
                for weakOwners in 0 .. 3 do
                    for phase in [ Live; Destroying false; Destroying true; Destroyed ] do
                        let before = state (bigint owners) (bigint pending) (bigint weakOwners) phase
                        if valid 3I before then
                            for action in actions do
                                match step 3I action before with
                                | None -> ()
                                | Some after ->
                                    require "local validity preserved" (valid 3I after)
                                    require "zero strong is terminal" (before.Strong > 0I || after.Strong = 0I)
                                    require "zero weak admits no transition" (before.Weak > 0I)
                                    require "destroyed stays destroyed" (before.Phase <> Destroyed || after.Phase = Destroyed)

        // Rust with one live ComArc and a ComWeak, using the successful branch.
        //     let promoted = weak.upgrade().unwrap().unwrap();
        //     drop(owner);
        //     assert_eq!(promoted.as_raw().object, weak.as_raw().control.cast());
        //     drop(promoted);
        //     assert!(weak.upgrade().unwrap().is_none());
        // F# constraint (Lean Shared.Step and Shared.terminal_zero). If last
        // release wins, upgrade cannot acquire. If the upgrade CAS wins,
        // its pending count survives release and becomes the published owner.
        let anchored = world[7n]
        let ownerWins = trace 2I anchored [ Ordinary ReleaseStrong; Ordinary FinishDestruction ]
        let promotionWins = trace 2I anchored [ AcquireForUpgrade; Ordinary ReleaseStrong; LookupSucceeded ]
        require "final release race" (ownerWins = Some expired && promotionWins = Some anchored)
        require "zero strong cannot acquire" (step 2I AcquireForUpgrade expired = None)
        require "retain can reach the limit"
            (step 2I (Ordinary RetainStrong) anchored = Some (state 2I 0I 1I Live))
        require "promotion can reach the limit"
            (trace 2I anchored [ AcquireForUpgrade; LookupSucceeded ] = Some (state 2I 0I 1I Live))
        require "weak retain at capacity has no success" (step 2I (Ordinary RetainWeak) anchored = None)
        require "pending at capacity cannot acquire again"
            (step 2I AcquireForUpgrade (state 1I 1I 1I Live) = None)
        require "lookup requires acquisition"
            (step 2I LookupSucceeded anchored = None && step 2I LookupFailed anchored = None)
        // Rust's value destructor may drop a weak-to-self field.
        // F# constraint (Lean Shared.finish_destruction_releases_implicit_weak).
        // Dropping that field during Destroying removes an explicit count.
        // FinishDestruction releases the implicit count after the value is gone.
        let droppedSelf = trace 2I initial [ Ordinary RetainWeak; Ordinary ReleaseStrong; Ordinary ReleaseWeak ]
        require "ordinary destructor keeps implicit storage after its sole weak drops"
            (droppedSelf = Some (state 0I 0I 0I (Destroying false)))
        require "ordinary destructor permits weak clone and drop before its implicit decrement"
            (trace 3I (state 0I 0I 1I (Destroying false))
                [ Ordinary RetainWeak; Ordinary ReleaseWeak; Ordinary FinishDestruction ] = Some expired)
        let rollbackFreed =
            trace 3I initial
                [ Ordinary RetainWeak; Ordinary RetainWeak; AcquireForUpgrade; Ordinary ReleaseStrong
                  LookupFailed; Ordinary ReleaseWeak; Ordinary FinishDestruction; Ordinary ReleaseWeak ]
        require "failed promotion permits destructor to drop its separate weak-to-self"
            (rollbackFreed = Some (state 0I 0I 0I Destroyed))
        require "only Shared has both owner transfer rights"
            (canTransferShared true true && not (canTransferShared true false)
             && not (canTransferShared false true) && not (canTransferShared false false))

    // Rust in interface_wrappers.rs (shared_identity_queries_preserve_the_exact_adapter_view).
    //     let original = owner.as_raw();
    //     let cloned = owner.clone();
    //     assert_eq!(cloned.as_raw(), original);
    //     let equivalent = owner.query::<EquivalentDerived>().unwrap();
    //     assert_eq!(equivalent.as_raw().cast::<IDerivedAbi>(), original);
    //     assert_eq!(owner.query::<OtherDerivedRevision>().unwrap_err(), NC_E_ABI_VERSION);
    // F# constraint (Lean Shared.CheckedAcquisition). The exact
    // query keeps alternateRoot (7, 13) and increments strong once, like
    // clone. The canonical table is 10. A stale digest does not retain.
    let private checkStrongSelection () =
        let before = world[7n]
        let refused = query 3I lookup rootIdentity stale root before
        require "failed selection has no retain" (refused = Some (Error Wire.WrongIdentity, before))
        let unreadableCatalog _ _ = failwith "same-exact query reached catalog"
        let same = query 3I unreadableCatalog rootIdentity rootIdentity alternateRoot before
        require "same-exact query retains the incoming alternate view without lookup"
            (same = Some (Ok alternateRoot, state 2I 0I 1I Live) && same = clone 3I alternateRoot before)
        require "supports only reports selector status"
            (checkSupport before (Wire.selectSharedView lookup facetAIdentity root) = (Ok (), before))
        let partialLender =
            lenderFromRaw (fun _ -> failwith "inactive table") rootIdentity { ObjectWord = 7n; TableWord = 0n }
        require "shared lender rejects half-null shape" (partialLender = Error Wire.MalformedPair)
        let lender = lenderFromRaw identityAt rootIdentity (Wire.toRaw alternateRoot) |> ok
        require "strong decode retains the exact original pair"
            (decode 3I lender before = Some (Ok alternateRoot, state 2I 0I 1I Live))
        // Rust in crates/host/src/persistence/save_object_tree.rs.
        //     let remaining_after_root = limits.objects.checked_sub(1).ok_or(NC_E_OUT_OF_RANGE)?;
        //     if limits.depth == 0 { return Err(NC_E_OUT_OF_RANGE); }
        // Later, the writer can call object.query::<IPersistableAbi>().
        // F# constraint (Lean Shared.checkRootBudget and Shared.selectSaveRoot).
        // A zero object or depth budget returns BudgetOutOfRange before the
        // catalog or strong retain. A valid budget allows one facet retain.
        let full = state 3I 0I 1I Live
        let inactive _ _ = failwith "budget refusal reached catalog lookup"
        for objects, depth in [ 0I, 1I; 1I, 0I ] do
            require "save refuses a depleted budget even at count capacity"
                (saveRoot 3I inactive facetAIdentity lender objects depth full = Some (Error Wire.BudgetOutOfRange, full))
        require "save budgets before retaining one active facet"
            (checkRootBudget 2I 1I = Ok 1I
             && saveRoot 3I lookup facetAIdentity lender 2I 1I before = Some (Ok (pair 7n 11n), state 2I 0I 1I Live))
        require "downgrade retains the original control"
            (downgrade 4I root before = Some (7n, state 1I 0I 2I Live))

        // Rust example with one Face implementing IFaceA and IFaceB.
        //     let a = owner.query::<IFaceAAbi>().unwrap();
        //     let b = owner.query::<IFaceBAbi>().unwrap();
        //     assert_eq!(a.as_raw().object, b.as_raw().object);
        //     drop(a);
        //     drop(b);
        // F# constraint (Lean SharedCustody.face_views_share_one_owner_domain).
        // Tables 11 and 12 share object 7. The count goes 1 -> 2 -> 3
        // on query, then back to 1 on drop. Object 8 never changes.
        let acquire requested (current: World) =
            let result, next = query 4I lookup rootIdentity requested root current[7n] |> some "facet retain"
            let selected = ok result
            selected, Map.add selected.ObjectWord next current
        let selectedA, one = acquire facetAIdentity world
        let selectedB, two = acquire facetBIdentity one
        let droppedA = stepAt 4I selectedA.ObjectWord (Ordinary ReleaseStrong) two |> some "first facet release"
        let droppedB = stepAt 4I selectedB.ObjectWord (Ordinary ReleaseStrong) droppedA.After |> some "second facet release"
        require "two facets share one owner domain"
            (selectedA = pair 7n 11n && selectedB = pair 7n 12n && two[7n].Strong = 3I
             && one[8n] = world[8n] && two[8n] = world[8n] && droppedB.After = world)

    let private checkWeak () =
        // Rust with one live ComArc.
        //     let weak = owner.downgrade();
        //     let copy = weak.clone();
        //     assert_eq!(copy.as_raw().control.cast(), owner.as_raw().object);
        //     let promoted = copy.upgrade().unwrap().unwrap();
        //     assert_eq!(promoted.as_raw().object, owner.as_raw().object);
        // F# constraint (Lean Shared.Step). Downgrade and weak clone give
        // two explicit weak counts. AcquireForUpgrade adds a pending
        // strong count. LookupSucceeded turns it into an ordinary owner
        // while leaving the total strong count at two.
        let withCopy = trace 4I initial [ Ordinary RetainWeak; Ordinary RetainWeak ] |> some "two weak owners"
        let acquiring = step 4I AcquireForUpgrade withCopy |> some "upgrade acquired"
        let promoted = step 4I LookupSucceeded acquiring |> some "upgrade published"
        require "downgrade and clone preserve strong while upgrade publishes once"
            (withCopy.Strong = 1I && withCopy.WeakOwners = 2I && withCopy.Weak = 3I
             && acquiring.Pending = 1I && acquiring.Strong = 2I
             && promoted.Pending = 0I && promoted.Owners = 2I && promoted.Strong = 2I)

        // Rust in lifetime/tests.rs (checked_weak_transport_balances_tokens_before_and_after_destruction).
        //     let acquired = unsafe { ComWeak::<IUnknown>::decode_value(&lender, &mut ValueBudget::default()) }.unwrap();
        // F# constraint (Lean SharedCustody.WeakAcquisition). With an
        // explicit token still held, a decoded weak can retain even after
        // strong reaches zero. Only the original control changes. A
        // budget error keeps both counts unchanged.
        let check control requested =
            if knownControl control && requested = rootIdentity then Ok () else Error Wire.WrongIdentity
        let lender = weakLenderFromRaw check rootIdentity { ControlWord = 7n } |> ok
        let retained = Map.add 7n (state 0I 0I 2I Destroyed) expiredWorld
        let incorrectLocation = Map.add 8n (state 0I 0I 2I Destroyed) expiredWorld
        let decoded = decodeWeak 4I lender (fun () -> Ok ()) expiredWorld
        require "expired weak decode retains only its original control"
            (decoded = Some (Ok 7n, retained) && decoded <> Some (Ok 7n, incorrectLocation))
        let refused = decodeWeak 4I lender (fun () -> Error Wire.BudgetOutOfRange) expiredWorld
        require "weak decode budget refusal preserves both allocations"
            (refused = Some (Error Wire.BudgetOutOfRange, expiredWorld))
        let inactiveBudget () = failwith "raw rejection reached typed decoder"
        let unreadableCatalog _ _ = failwith "inactive catalog lookup"
        let nullDecode =
            decodeFixtureWeak 4I unreadableCatalog rootIdentity { ControlWord = 0n } inactiveBudget expiredWorld
        require "null weak fixture skips its check and decoder"
            (nullDecode = Some (Error Wire.RequiredPairAbsent, expiredWorld))
        let staleDecode = decodeFixtureWeak 4I check stale { ControlWord = 7n } inactiveBudget expiredWorld
        require "weak fixture cannot decode a mismatched signature"
            (staleDecode = Some (Error Wire.WrongIdentity, expiredWorld))
        // Rust in lifetime/tests.rs (expired_query_retains_a_second_weak_owner).
        //     let selected = ManuallyDrop::new(source.query::<AlternateInterface>().unwrap());
        //     assert!(source.same_object(&*selected));
        // F# constraint (Lean SharedCustody.expired_weak_query_preserves_control).
        // A query for another exact facet uses the original catalog. It takes
        // one weak count on control 7 with strong still zero. Same-exact
        // queries reuse the identity without a catalog search.
        let same = queryWeak 4I unreadableCatalog rootIdentity lender expiredWorld
        require "same exact weak query skips catalog" (same = Some (Ok 7n, retained))
        require "expired weak re-query retains the original allocation"
            (queryWeak 4I lookup facetAIdentity lender expiredWorld = Some (Ok 7n, retained))
        require "weak query refusal preserves counts"
            (queryWeak 4I lookup stale lender expiredWorld = Some (Error Wire.WrongIdentity, expiredWorld))
        let freed = Map.add 7n (state 0I 0I 0I Destroyed) expiredWorld
        require "typed weak operations require the explicit source token even on failure"
            (queryWeak 4I (fun _ _ -> failwith "reclaimed storage reached catalog") stale lender freed = None
             && decodeWeak 4I lender (fun () -> Error Wire.BudgetOutOfRange) freed = None)

    // Rust in factory_result.rs (typed_and_factory_transfers_use_the_same_exact_identity_and_original_release).
    // The test runs the following branch with status NcStatus::from_code(1).
    //     let accepted = result.unwrap();
    //     assert_eq!(accepted.view, view);
    // The stale branch instead observes one destruction and the weak
    // token still holding the storage.
    // F# constraint (Lean SharedCustody.settle_rejected_factory_transfer).
    // Exact raw adoption keeps the incoming alternate table. A rejected
    // complete transfer releases control 7, leaving control 8 alone.
    // Negative status or an incomplete pair supplies no release obligation.
    let private checkFactory () =
        let declares (original: Wire.PresentPair) _ = original = alternateRoot
        let call =
            { IdentityAt = identityAt; Expected = rootIdentity; Status = 1
              Read = fun () -> Wire.toRaw alternateRoot
              Transfers = declares }
        require "accepted factory preserves caller-selected table"
            (completeFactory call = Wire.Accepted (Some (Wire.Owned (Wire.Shared alternateRoot)))
             && rejectFactory 4I knownControl call world = None)
        let wrong = { call with Expected = stale }
        let error, release = rejectFactory 4I knownControl wrong world |> some "factory rejection release"
        require "raw factory rejection consumes one original credit"
            (error = Wire.WrongIdentity && release.Control = 7n && release.After[7n].Strong = 0I
             && release.After[7n].Phase = Destroying false && release.After[8n] = world[8n])
        require "a complete rejection needs a genuine transfer and backing"
            (rejectFactory 4I knownControl { wrong with Transfers = fun _ _ -> false } world = None
             && rejectFactory 4I (fun _ -> false) wrong world = None)
        let failed = { call with Status = -5; Read = fun () -> failwith "negative status read owner" }
        let partial = { call with Read = fun () -> { ObjectWord = 7n; TableWord = 0n } }
        let nullArm = { call with Read = fun () -> { ObjectWord = 0n; TableWord = 0n } }
        for inactive, cause in [ failed, Wire.Native 5u; partial, Wire.MalformedPair; nullArm, Wire.RequiredPairAbsent ] do
            require "inactive or incomplete factory arm transfers no owner"
                (completeFactory inactive = Wire.Rejected (cause, None)
                 && rejectFactory 4I knownControl inactive world = None)

        // Rust in factory_result.rs (erased factory result).
        //     let pair = unsafe { self.complete_present(&expected) }?;
        //     let pair = unsafe { raw::select_shared_owner(pair, &IUnknown::INTERFACE_ID) }?;
        // F# constraint (Lean SharedCustody.FactoryProjectionStep). The
        // model projects to facet A. Success swaps only the table and
        // transfers the existing strong count. Failure releases it once.
        let published = settleErasedProjection 4I knownControl call lookup facetAIdentity InFlight world
        require "erased publication substitutes only the table and moves its credit"
            (published = Some (Publication (pair 7n 11n, world)))
        let failedProjection = settleErasedProjection 4I knownControl call lookup stale InFlight world
        require "erased rejection releases the original factory credit"
            (failedProjection = Some (Rejection (Wire.WrongIdentity, release)))
        for settled in [ some "projected transfer" published; some "rejected transfer" failedProjection ] do
            require "erased transfer cannot settle from either terminal phase"
                (settleErasedProjection 4I knownControl call (fun _ _ -> failwith "terminal phase looked up catalog")
                    stale (phaseOf settled) world = None)

    // Rust in borrowed_calls.rs (scenario 0, returned Some(owner) and bad bool).
    //     let result = borrowed.malformed_output(good.output(0, 1), bad.output(0, 1), 0);
    //     assert_eq!(result.unwrap_err(), NC_E_INVALID_ARG);
    //     assert!(good.is_empty() && bad.is_empty());
    //     assert_eq!(events.destroyed.get(), 1);
    // F# constraint (Lean SharedCustody.settle_typed_late_output). The typed
    // slot transfers the pair (7, 11). After the bad output, the release is
    // on object 7 once. On success, publish that pair and the checked
    // lengths without changing any count.
    let private checkTypedOutput () =
        let original = pair 7n 11n
        let shortPrefix : Output.Prefix = { Capacity = 2UL; Written = 1UL; Check = fun _ -> Ok () }
        let badPrefix : Output.Prefix = { shortPrefix with Check = fun _ -> Error 4u }
        let skippedPrefix : Output.Prefix = { shortPrefix with Check = fun _ -> failwith "inactive buffer checked" }
        let call =
            { Status = 1
              Slot = OptionalShared (fun () -> Wire.present original)
              Prefixes = [shortPrefix; badPrefix; skippedPrefix]
              Transfers = fun proposal _ -> proposal = original }
        let settle call phase = settleTyped 4I knownControl call phase world
        require "late typed output error exposes only cleanup of the original owner"
            (completeTyped call = Output.Failure (Output.Error.Element 4u, Some (Wire.Shared original)))
        match settle call InFlight |> some "typed output release" with
        | Rejection (Output.Error.Element 4u, release) ->
            require "typed rejection releases only the transferred allocation"
                (release.Control = 7n && release.After[7n].Strong = 0I && release.After[8n] = world[8n])
        | other -> failwithf "Unexpected typed settlement %A" other
        let success = { call with Prefixes = [shortPrefix] }
        require "typed output publishes the original pair and valid lengths without retaining"
            (settle success InFlight = Some (Publication ((original, [1UL]), world)))
        require "required typed output also releases the original pair on late failure"
            (settle { call with Slot = RequiredShared (fun () -> original) } InFlight = settle call InFlight)
        require "typed transfer cannot settle from either terminal phase"
            (settle { call with Prefixes = [skippedPrefix] } Released = None
             && settle { call with Prefixes = [skippedPrefix] } Published = None)
        require "another transfer declaration cannot settle this invocation's typed credit"
            (settle { call with Transfers = fun proposal _ -> proposal = root } InFlight = None)
        let tagged tag = OptionalShared (fun () -> { Tag = tag; Read = fun () -> failwith "inactive typed owner read" })
        let absent = { call with Slot = tagged 0uy; Prefixes = [badPrefix] }
        let invalid = { call with Slot = tagged 2uy; Prefixes = [skippedPrefix] }
        let failed =
            { call with Status = -5; Slot = OptionalShared (fun () -> failwith "negative status read tag")
                        Prefixes = [skippedPrefix] }
        for inactive, cause in
            [ absent, Output.Error.Element 4u; invalid, Output.Error.Result Wire.InvalidTag; failed, Output.Error.Result (Wire.Native 5u) ] do
            require "without an active typed owner there is no settlement"
                (completeTyped inactive = Output.Failure (cause, None) && settle inactive InFlight = None)

    let private checkPromotion () =
        let lifetime = { Control = 7n; Epoch = 0UL }
        let first = { Lifetime = lifetime; Invocation = 1UL; Expected = rootIdentity }
        let second = { first with Invocation = 2UL; Expected = stale }
        let context =
            { Lends = fun attempt -> attempt.Lifetime = lifetime
              CommonBacking = fun allocation -> knownControl allocation.Control
              Lookup = lookup }
        let start = { Counts = world; Ledger = Map.empty }
        let acquire attempt before =
            match startPromotion 4I context attempt before with
            | Some (Acquired after) -> after
            | other -> failwithf "Expected acquisition, got %A" other
        let ordinary control action before =
            ordinaryDuringPromotion 4I control action before |> some "ledger-neutral count"
        let finish attempt before =
            finishPromotion 4I context attempt before |> some "pending promotion completion"

        // Rust calls weak.upgrade() once per invocation. Its CAS acquires a
        // strong count and lookup either returns ComArc or rolls it back.
        // F# constraint (Lean SharedCustody.interleaved_promotions_cannot_replay).
        // Two calls on one weak can have pending credits at once. With the
        // same count snapshot as after the first CAS, the first invocation
        // may already be settled and only the second may finish.
        let one = acquire first start
        let two = acquire second one
        require "two invocations may share one explicit weak anchor"
            (two.Counts[7n].Strong = 3I && two.Counts[7n].WeakOwners = 1I
             && slotOf first two = Pending rootIdentity && slotOf second two = Pending stale)
        require "a changed request cannot reuse an invocation"
            (finishPromotion 4I context { first with Expected = stale } two = None)
        let released = ordinary 7n ReleaseStrong two
        let handed, firstFinished = finish first released
        require "handoff consumes only its own entry and preserves header counts"
            (handed = Handoff root && firstFinished.Counts = one.Counts
             && slotOf second firstFinished = Pending stale && slotOf first firstFinished = Settled)
        let rejected, bothFinished = finish second firstFinished
        require "second attempt rolls back and frames the other allocation"
            (rejected = Rollback Wire.WrongIdentity && bothFinished.Counts = start.Counts
             && slotOf second bothFinished = Settled && slotOf first bothFinished = Settled)
        require "settled invocation cannot replay against another invocation's pending count"
            (finishPromotion 4I context first firstFinished = None
             && startPromotion 4I context first bothFinished = None)
        // F# constraint (Lean SharedCustody.PromotionKey). An allocation at
        // a reused address still has its own lifetime key. Epoch here
        // models that distinction for call history.
        require "a reused native address gets a distinct lifetime key"
            (slotOf { first with Lifetime = { lifetime with Epoch = 1UL } } bothFinished = Unused)

        let cloned = one |> ordinary 7n RetainStrong |> ordinary 7n RetainWeak |> ordinary 7n ReleaseWeak
        let otherCloned = ordinary 8n RetainStrong cloned
        require "an independent ordinary event leaves the pending ledger intact"
            (otherCloned.Ledger = one.Ledger && otherCloned.Counts[7n] = cloned.Counts[7n]
             && otherCloned.Counts[8n].Strong = world[8n].Strong + 1I)
        let _, handedAfterClones = finish first (ordinary 8n ReleaseStrong otherCloned)
        let droppedClone = ordinary 7n ReleaseStrong handedAfterClones
        require "interleaved clones preserve the settled marker through later releases"
            (droppedClone.Counts[7n] = state 2I 0I 1I Live && droppedClone.Counts[8n] = world[8n]
             && finishPromotion 4I context first droppedClone = None)

        // Rust in lifetime/tests.rs (failed_promotion_rollback_destroys_the_final_owner).
        // With expected = NC_E_ABI_VERSION for the stale digest:
        //     assert_eq!(upgrade(control, &requested).unwrap_err(), expected);
        //     assert_eq!(observed.destroyed.load(Ordering::SeqCst), 1);
        //     assert_eq!(observed.freed.load(Ordering::SeqCst), 0);
        //     assert_eq!(upgrade(control, &requested).unwrap(), None);
        //     NcSharedLifetimeState::weak_release(present(control));
        //     // After weak_release, observed.freed is 1.
        // F# constraint (Lean SharedCustody.FinishPromotion.rollback_retains_weak_anchor
        // and expired_cannot_negotiate). If the last ordinary owner has
        // dropped, a stale lookup rolls the pending count back to zero
        // and starts destruction. Expired upgrade skips negotiation.
        // The final explicit weak release reclaims the storage.
        let pendingAlone = acquire second start |> ordinary 7n ReleaseStrong
        let rejected, destroying = finish second pendingAlone
        require "failed final lookup starts rollback destruction with borrowed weak anchor"
            (rejected = Rollback Wire.WrongIdentity && destroying.Counts[7n] = state 0I 0I 1I (Destroying true)
             && ordinaryDuringPromotion 4I 7n ReleaseWeak destroying = None)
        let destroyed = ordinary 7n FinishDestruction destroying
        let noLookup = { context with Lookup = fun _ _ -> failwith "expired request looked up" }
        require "expiry before negotiation leaves no ledger entry"
            (startPromotion 4I noLookup first destroyed = Some (Expired destroyed)
             && finishPromotion 4I noLookup first destroyed = None && slotOf first destroyed = Unused)
        let freed = ordinary 7n ReleaseWeak destroyed
        require "implicit decrement releases storage only when the last explicit weak also drops"
            (destroyed.Counts[7n].Weak = 1I && freed.Counts[7n].Weak = 0I
             && freed.Counts[8n] = world[8n])

    let run () =
        checkLocal ()
        checkStrongSelection ()
        checkWeak ()
        checkFactory ()
        checkTypedOutput ()
        checkPromotion ()

WireExamples.run ()
BorrowExamples.run ()
SharedExamples.run ()
printfn "ABI v4 constraint examples passed."
