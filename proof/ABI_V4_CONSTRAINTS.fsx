// Run from the repository root with dotnet fsi --warnaserror+ --exec proof/ABI_V4_CONSTRAINTS.fsx
//
// Start at WireExamples for ABI values, BorrowExamples for ComRef/ComMut and
// ComBox, or SharedExamples for ComArc/ComWeak. Read each Rust excerpt with the
// F# constraint beside it. The check below the pair executes that constraint.
// The Lean build checks the corresponding quantified rules.
// Addresses and IDs are symbolic. Readable metadata, actual borrow source authority,
// ownership on transfer, and atomic publication are premises of both models.
//
// Rust handle       | Dispatch data             | Ownership or borrow bookkeeping
// ComBox<I>         | Wire.PresentPair          | Wire.OwnerToken.Boxed and Boxed.State
// ComArc<I>         | Wire.PresentPair          | Wire.OwnerToken.Shared and Shared.State.Owners
// ComWeak<I>        | Wire.RawWeak control      | Wire.OwnerToken.WeakShared and Shared.State.WeakOwners
// ComRef<'a, I>     | Wire.PresentPair          | Borrow with Access.Shared
// ComMut<'a, I>     | Wire.PresentPair          | Borrow with Access.Exclusive
//
// Borrow models Rust `&T` and `&mut T` access for COM targets through `ComRef`
// and `ComMut`, respectively. `Scope.Callback` marks a borrow delivered by a
// `#[scoped]` method. The generated Rust helper takes an `FnOnce` that receives
// the borrowed handle for the duration of the callback.
//
// I gives the signed interface identity and thread permissions. A borrow
// reserves the borrow source for its scope. A counted owner acts on its allocation.
// Wire selects active cases and checks raw conversions. Output publishes checked
// prefixes. Borrow and Boxed own borrow dependencies. Shared owns one header's
// arithmetic and SharedCustody relates it to concrete addresses and calls.
open System

/// Access to a live target. Mirrors ComProof.Borrow.Access in Access.lean.
[<RequireQualifiedAccess>]
type Access = Shared | Exclusive

/// Send authorizes an exclusive worker borrow. Sync authorizes a shared one.
type Threading = { Send: bool; Sync: bool }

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

    /// A non-null table pointer, like Rust's NonNull<IUnknownVTable>. Only raw
    /// pair conversion and construction of immutable interface tables create one.
    type TableAddress = private TableAddress of nativeint with
        member this.Word = let (TableAddress address) = this in address

    /// Both raw words have passed a presence check. Identity follows separately.
    type PresentPair =
        private
        | PresentPair of objectWord: nativeint * table: TableAddress
        member this.ObjectWord = let (PresentPair (objectWord, _)) = this in objectWord
        member this.TableWord = let (PresentPair (_, table)) = this in table.Word

    let withTable (pair: PresentPair) (table: TableAddress) = PresentPair (pair.ObjectWord, table)

    let toRaw (pair: PresentPair) : RawPair =
        { ObjectWord = pair.ObjectWord; TableWord = pair.TableWord }

    /// The three shapes shared by all raw two-word slots.
    type PairShape = Absent | Malformed | Complete of PresentPair

    let shape (raw: RawPair) =
        match raw.ObjectWord, raw.TableWord with
        | 0n, 0n -> Absent
        | 0n, _ | _, 0n -> Malformed
        | objectWord, tableWord -> Complete (PresentPair (objectWord, TableAddress tableWord))

    /// Incoming identity checks group wrong IID and digest. Allocation lookup
    /// distinguishes WrongIdentity from StaleDigest. Native errors use magnitudes.
    type Error =
        | Native of uint32
        | Application of int32
        | MalformedPair
        | InvalidTag
        | MissingIdentity
        | WrongIdentity
        | StaleDigest
        | RequiredPairAbsent
        | RetainExhausted
        | BudgetOutOfRange

    let tryIntoPresent raw =
        match shape raw with
        | Absent -> Error RequiredPairAbsent
        | Malformed -> Error MalformedPair
        | Complete pair -> Ok pair

    /// Native status applies to scoped delivery and separate factory protocols.
    type NativeStatus = Success | Failure of uint32

    let classifyNativeStatus (status: int32) =
        if status < 0 then Failure (uint32 (-int64 status)) else Success

    let checkPresent (identityAt: nativeint -> Identity option) expected (pair: PresentPair) =
        match identityAt pair.TableWord with
        | None -> Error MissingIdentity
        | Some identity when identity = expected -> Ok ()
        | Some _ -> Error WrongIdentity

    let checkRequiredPair identityAt expected raw =
        tryIntoPresent raw
        |> Result.bind (fun pair -> checkPresent identityAt expected pair |> Result.map (fun () -> pair))

    /// Required owner-borrow slots carry source authority and gain no credit.
    type OwnerBorrowInput =
        | ArcInput of RawPair
        | WeakInput of RawWeak
        | BoxInput of RawPair

    type OwnerBorrowView =
        | ArcView of PresentPair
        | WeakView of nativeint
        | BoxView of PresentPair

    let checkOwnerBorrow identityAt iunknown lookup expected = function
        | ArcInput raw -> checkRequiredPair identityAt expected raw |> Result.map ArcView
        | WeakInput raw when raw.ControlWord = 0n -> Error RequiredPairAbsent
        | WeakInput raw when expected = iunknown -> Ok (WeakView raw.ControlWord)
        | WeakInput raw -> lookup raw.ControlWord expected |> Result.map (fun _ -> WeakView raw.ControlWord)
        | BoxInput raw -> checkRequiredPair identityAt expected raw |> Result.map BoxView

    /// A generated optional borrow checks its tag before reading the pair.
    let checkTaggedBorrow identityAt expected tag read =
        match tag with
        | 0L -> Ok None
        | 1L -> checkRequiredPair identityAt expected (read ()) |> Result.map Some
        | _ -> Error InvalidTag

    /// A nullable helper pair uses two null words for absence.
    let encodeOptional = function
        | None -> { ObjectWord = 0n; TableWord = 0n }
        | Some pair -> toRaw pair

    /// Generated borrows already carry a present exact pair or lawful absence.
    type BorrowedSlot =
        | Required of PresentPair
        | Optional of PresentPair option

    let selectBorrowed = function
        | Required pair -> Some pair
        | Optional pair -> pair

    /// The owner carried by the declared slot. Count arithmetic belongs to Shared.
    type OwnerToken =
        | Boxed of PresentPair
        | Shared of PresentPair
        | WeakShared of nativeint

    /// A checked value held for publication.
    type Capability =
        | Borrowed of Access * PresentPair
        | Owned of OwnerToken

    /// The caller processes its main result before companion output checks.
    type ResultCompletion =
        | Accepted of Capability option
        | Rejected of Error * OwnerToken option

    let private acceptOwner token = Accepted (Some (Owned token))

    /// Only a bundled outer status result admits a recoverable error.
    type ReturnMode = Plain | Fallible

    /// An initialized ordinary result or one ABI callback delivery.
    type Delivery<'value> = Value of 'value | DeclaredError of int32

    let admits mode = function
        | Value _ -> true
        | DeclaredError _ -> mode = Fallible

    /// Never run the successful payload decoder on an error, even Err(0).
    let completeDelivery decode = function
        | Value value -> decode value
        | DeclaredError code -> Rejected (Application code, None)

    /// Each case fixes both the authority and the native payload type.
    /// These readers already carry the producer's typed-owner premise.
    type OwnerSlot =
        | RequiredShared of (unit -> PresentPair)
        | OptionalShared of (unit -> PresentPair option)
        | RequiredBoxed of (unit -> PresentPair)
        | RequiredWeak of (unit -> nativeint)

    let completeNativeOwner slot =
        let selected =
            match slot with
            | RequiredShared read -> Some (Shared (read ()))
            | OptionalShared read -> Option.map Shared (read ())
            | RequiredBoxed read -> Some (Boxed (read ()))
            | RequiredWeak read -> Some (WeakShared (read ()))
        selected |> Option.map Owned |> Accepted

    /// The active tag selects the only initialized union arm.
    let completeMethodResult tag readOk readErr =
        match tag with
        | 0L -> completeDelivery id (Value (readOk ()))
        | 1L -> completeDelivery id (DeclaredError (readErr ()))
        | _ -> Rejected (InvalidTag, None)

    let completeTaggedShared tag readOwner =
        match tag with
        | 0L -> Accepted None
        | 1L -> completeNativeOwner (RequiredShared readOwner)
        | _ -> Rejected (InvalidTag, None)

    let completeResult access read =
        read () |> selectBorrowed |> Option.map (fun pair -> Borrowed (access, pair)) |> Accepted

    /// A present receiver address passes to storage recovery before dispatch.
    let withReceiver (view: PresentPair) recover = recover view.ObjectWord

    /// The allocation's IUnknown vtable and one immutable entry per interface ID.
    /// All successful lookups carry the non-null table established at construction.
    type InterfaceTables =
        private { IUnknown: Identity
                  IdentityAt: nativeint -> Identity option
                  Allocations: Map<nativeint, (Identity * TableAddress) list> }
        member this.IUnknownIdentity = this.IUnknown
        member this.IUnknownVtable control = this.Allocations[control] |> List.head |> snd
        /// Preserve registration order so the first failing required IID determines status.
        member this.Members control = this.Allocations[control] |> List.map fst
        member this.Lookup control (requested: Identity) =
            match Map.tryFind control this.Allocations |> Option.bind (List.tryFind (fun (signed, _) -> signed.Iid = requested.Iid)) with
            | None -> Error WrongIdentity
            | Some (signed, _) when signed <> requested -> Error StaleDigest
            | Some (_, table) -> Ok table

    let interfaceTables (identityAt: nativeint -> Identity option) (iunknown: Identity) allocations =
        let entry address =
            if address = 0n then invalidArg "tables" "A vtable pointer must be non-null."
            match identityAt address with
            | Some signed -> signed, TableAddress address
            | None -> invalidArg "tables" "Every vtable needs a signed interface identity."
        let index (control, addresses) =
            match List.map entry addresses with
            | (root, _) :: _ as entries when root = iunknown ->
                if (entries |> List.distinctBy (fun (signed, _) -> signed.Iid)).Length <> entries.Length then
                    invalidArg "tables" "Duplicate interface ID."
                control, entries
            | _ -> invalidArg "tables" "Expected the implementation's IUnknown vtable at index zero."
        { IUnknown = iunknown; IdentityAt = identityAt; Allocations = allocations |> List.map index |> Map.ofList }

    /// The incoming exact identity is checked before looking up the allocation's
    /// own table. Both rejections owe the original, transferred box.
    let tryBoxFromRaw (tables: InterfaceTables) expected raw =
        match tryIntoPresent raw with
        | Error error -> Rejected (error, None)
        | Ok pair ->
            match checkPresent tables.IdentityAt expected pair |> Result.bind (fun () -> tables.Lookup pair.ObjectWord expected) with
            | Ok table -> acceptOwner (Boxed (withTable pair table))
            | Error error -> Rejected (error, Some (Boxed pair))

    let trySharedFromRaw identityAt expected raw =
        match tryIntoPresent raw with
        | Error error -> Rejected (error, None)
        | Ok pair ->
            match checkPresent identityAt expected pair with
            | Ok () -> acceptOwner (Shared pair)
            | Error error -> Rejected (error, Some (Shared pair))

    /// Only ordinary result enums can include shared transfers.
    type Direction = Input | Ordinary | Callback

    /// Each result case selects access, signed permissions and exact identity
    /// or its own non-borrowing custody. Copied values satisfy their codec.
    type ResultCase =
        | AbsentCase
        | Copied
        | BorrowCase of Access * Threading * Identity
        | SharedOwner of Identity

    /// Direct pairs have no tag. Tagged cases use zero-based ordinals.
    type Cases = Direct of ResultCase | Tagged of ResultCase list

    let select direction cases tag =
        let alternatives = match cases with Direct item -> [item] | Tagged items -> items
        let transfers = function SharedOwner _ -> true | _ -> false
        if direction <> Ordinary && List.exists transfers alternatives then None
        else
            match cases, tag with
            | Direct item, None -> Some item
            | Tagged items, Some ordinal when 0L <= ordinal && ordinal < int64 items.Length -> Some items[int ordinal]
            | _ -> None

    /// Read the pair only for the selected case. Shared rejection preserves
    /// the original credit owed cleanup after a failed identity check.
    let completeCase direction cases tag identityAt read =
        match select direction cases tag with
        | None -> Rejected (InvalidTag, None)
        | Some AbsentCase | Some Copied -> Accepted None
        | Some (SharedOwner expected) -> trySharedFromRaw identityAt expected (read ())
        | Some (BorrowCase (access, _, expected)) ->
            match checkRequiredPair identityAt expected (read ()) with
            | Ok pair -> Accepted (Some (Borrowed (access, pair)))
            | Error error -> Rejected (error, None)

    let tryWeakFromRaw (checkWeak: nativeint -> Identity -> Result<unit, Error>) expected raw =
        if raw.ControlWord = 0n then Rejected (RequiredPairAbsent, None)
        else
            let token = WeakShared raw.ControlWord
            match checkWeak raw.ControlWord expected with
            | Ok () -> acceptOwner token
            | Error error -> Rejected (error, Some token)

    /// A successful lookup returns the implementation’s table for the exact requested interface.
    /// A selected table is a nonzero address under the native slot contract.
    let selectSharedView (lookup: nativeint -> Identity -> Result<TableAddress, Error>) expected (source: PresentPair) =
        lookup source.ObjectWord expected
        |> Result.map (withTable source)

    let selectRawSharedView lookup expected raw =
        tryIntoPresent raw |> Result.bind (selectSharedView lookup expected)

    /// The sign-selected factory arm is a raw transfer with required presence.
    let completeNativeFactory identityAt expected status read =
        match classifyNativeStatus status with
        | Failure code -> Rejected (Native code, None)
        | Success -> trySharedFromRaw identityAt expected (read ())

/// Grouped output checks from ComProof.Output. Each prefix describes its own
/// valid exclusive destination and an initialized active prefix on fitting success.
module Output =
    /// Capacity and the implementation's reported length in elements.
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
    let checkPrefix (prefix: Prefix) =
        let rec check index =
            if index = prefix.Written then Ok ()
            else
                match prefix.Check index with
                | Ok () -> check (index + 1UL)
                | Error code -> Error (Error.Element code)
        if prefix.Written > prefix.Capacity then Error Error.CountOutOfRange
        else check 0UL

    let private firstBufferError =
        List.tryPick (fun buffer ->
            match checkPrefix buffer with
            | Ok () -> None
            | Error error -> Some error)

    /// After the main result passes, check buffers in parameter order before
    /// returning any count. On the first error preserve the local cleanup obligation.
    let complete checkedResult prefixes =
        match checkedResult with
        | Wire.Rejected (error, owner) -> Failure (Error.Result error, owner)
        | Wire.Accepted result ->
            match firstBufferError prefixes with
            | None -> Success (result, List.map (fun buffer -> buffer.Written) prefixes)
            | Some error ->
                let owner = match result with Some (Wire.Owned token) -> Some token | _ -> None
                Failure (error, owner)

    /// A forwarded call's single private count is visible only on success.
    let forwardedCount completion =
        match completion with
        | Success (_, [count]) -> count
        | _ -> 0UL
// The authority tree and per-invocation callback ledger follow Borrow.lean.
module Borrow =
    /// RootId identifies a providing handle. Fields identify a place in that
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

    let canSend mode = function
        | Access.Shared -> mode.Sync
        | Access.Exclusive -> mode.Send

    let weakensTo source target =
        (not target.Send || source.Send) && (not target.Sync || source.Sync)

    [<RequireQualifiedAccess>]
    type Scope = Ordinary | Callback | Worker

    [<RequireQualifiedAccess>]
    type Delivery = Ordinary | Callback

    let deliveryScope = function
        | Delivery.Ordinary -> Scope.Ordinary
        | Delivery.Callback -> Scope.Callback

    /// An inherited call uses the slot of the exact signed declaring interface.
    type SlotId = { DeclaringInterface: uint64; Ordinal: uint64 }

    /// The receiver and fallibility are common to every successful case.
    type ResultSlot =
        { ReceiverAccess: Access
          Delivery: Delivery
          Returns: Wire.ReturnMode
          Cases: Wire.Cases }

    let direction = function
        | Delivery.Callback -> Wire.Callback
        | Delivery.Ordinary -> Wire.Ordinary

    let permitsAbsence slot =
        Wire.select (direction slot.Delivery) slot.Cases (Some 0L) = Some Wire.AbsentCase

    /// A direct scoped borrow must be the success arm of a status result.
    let permitsShape slot =
        match slot.Delivery, slot.Cases with
        | Delivery.Callback, Wire.Direct _ -> slot.Returns = Wire.Fallible
        | _ -> true

    /// Checked call and actual borrow source. A receiver and a borrow source may name the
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
          BorrowSource: Place
          BorrowSourceObject: nativeint
          /// Access available at the independent borrow source's guard.
          BorrowSourceAccess: Access
          /// Access, thread permissions, and exact interface granted to the result.
          Access: Access
          Mode: Threading
          Identity: Wire.Identity
          Pair: Wire.PresentPair
          /// Guard mode and root before projecting the selected borrow source.
          BorrowSourceMode: Threading
          Guard: Place
          /// Zero-based ordinal, absent for a direct borrow.
          Tag: int64 option }

    /// Granted supplies the native premise that this invocation selected this
    /// live borrow source. The slot and wire pair are still checked independently.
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

    let borrowCase (grant: ResultGrant) = Wire.BorrowCase (grant.Access, grant.Mode, grant.Identity)

    /// Direct and optional fixture declarations. General enums supply a case table.
    let declaration (grant: ResultGrant) delivery =
        let present = borrowCase grant
        { ReceiverAccess = grant.ReceiverAccess
          Delivery = delivery
          Returns = Wire.Plain
          Cases = if grant.Tag.IsSome then Wire.Tagged [Wire.AbsentCase; present] else Wire.Direct present }

    /// Use the same signed table for wire decoding and permission checks.
    let selectCase context grant delivery =
        context.Slots grant.Slot
        |> Option.filter (fun slot -> slot.ReceiverAccess = grant.ReceiverAccess && slot.Delivery = delivery && permitsShape slot)
        |> Option.bind (fun slot -> Wire.select (direction delivery) slot.Cases grant.Tag)

    let matchesGrant context grant delivery =
        selectCase context grant delivery = Some (borrowCase grant)
        && context.Granted grant delivery
        && grant.Pair.ObjectWord = grant.BorrowSourceObject
        && context.IdentityAt grant.Pair.TableWord = Some grant.Identity
        && context.InvokedSlot grant.Invocation = Some grant.Slot

    let independent grant = grant.Receiver.RootId <> grant.BorrowSource.RootId

    type Authority = { Access: Access; Place: Place; Mode: Threading }

    // Borrow.ResultGrant.fitsRoot checks the original guard before navigating
    // to its selected borrow source, even after a shared edge has narrowed access.
    let fitsRoot (authority: Authority) grant =
        not (independent grant)
        || (grant.BorrowSourceAccess = authority.Access
            && grant.Guard = authority.Place
            && grant.BorrowSourceMode = authority.Mode
            && within grant.Guard grant.BorrowSource)

    [<RequireQualifiedAccess>]
    type Source =
        | Reborrow
        | FacetSelection
        | GuardProjection of ResultGrant
        | Result of ResultGrant

    type Borrow = { Scope: Scope; Mode: Threading; Source: Source }

    /// A reading node keeps a tree of its own reborrows and a branch of its
    /// older shared siblings. A writing node reserves its borrow source and has one
    /// dependency tree, even when the granted result only reads.
    [<RequireQualifiedAccess>]
    type Tree =
        | Idle
        | Reading of target: Place * borrow: Borrow * child: Tree * older: Tree
        | Writing of target: Place * returned: Access * borrow: Borrow * child: Tree

    // A shared edge leaves shared use with the borrow source and its older siblings.
    // An exclusive edge reserves the borrow source even when its result is read-only.
    let borrowSourceAccess access = function
        | Tree.Idle -> Some access
        | Tree.Reading _ -> Some Access.Shared
        | Tree.Writing _ -> None

    let rec claims access place = function
        | Tree.Idle -> [(access, place)]
        | Tree.Reading (target, _, child, older) ->
            claims Access.Shared target child @ claims Access.Shared place older
        | Tree.Writing (target, returned, _, child) -> claims returned target child

    // Borrow.BorrowOrigin stipulates the actual source for every edge.
    let private origin context (authority: Authority) target returned (borrow: Borrow) =
        let samePlace = target = authority.Place
        let sameAccess = returned = authority.Access

        match borrow.Source with
        | Source.Reborrow -> samePlace && sameAccess && borrow.Mode = authority.Mode
        | Source.FacetSelection ->
            borrow.Scope = Scope.Ordinary && samePlace && sameAccess && weakensTo authority.Mode borrow.Mode
        | Source.GuardProjection grant ->
            borrow.Scope = Scope.Ordinary
            && independent grant
            && authority.Place = grant.Guard
            && authority.Mode = grant.BorrowSourceMode
            && authority.Access = grant.BorrowSourceAccess
            && target = grant.BorrowSource
            && within grant.Guard target
            && not samePlace
            && returned = grant.Access
            && borrow.Mode = grant.Mode
            && matchesGrant context grant Delivery.Callback
        | Source.Result grant ->
            let compatibleBorrowSource =
                if independent grant then
                    borrow.Scope = Scope.Callback && samePlace && sameAccess && borrow.Mode = authority.Mode
                else
                    authority.Place = grant.Receiver
                    && authority.Access = grant.ReceiverAccess
                    && authority.Mode = grant.ReceiverMode
                    && within grant.Receiver target
                    && (not samePlace || weakensTo authority.Mode borrow.Mode)

            target = grant.BorrowSource
            && returned = grant.Access
            && borrow.Mode = grant.Mode
            && compatibleBorrowSource
            && (match borrow.Scope with
                | Scope.Ordinary -> matchesGrant context grant Delivery.Ordinary
                | Scope.Callback -> matchesGrant context grant Delivery.Callback
                | Scope.Worker -> false)

    let private permitted context authority target returned borrow =
        origin context authority target returned borrow
        && (borrow.Scope <> Scope.Worker || canSend borrow.Mode returned)

    // Borrow.Valid is checked independently of the concrete trace runner.
    let rec valid context (authority: Authority) = function
        | Tree.Idle -> true
        | Tree.Reading (target, borrow, child, older) ->
            let reader = { authority with Access = Access.Shared }
            permitted context reader target Access.Shared borrow
            && valid context { reader with Place = target; Mode = borrow.Mode } child
            && valid context reader older
        | Tree.Writing (target, returned, borrow, child) ->
            authority.Access = Access.Exclusive
            && permitted context authority target returned borrow
            && valid context { Access = returned; Place = target; Mode = borrow.Mode } child

    /// An issue supplies the witnesses implicit in Lean BorrowStep. Direct
    /// reborrows choose the reserved access and inherit the current mode.
    [<RequireQualifiedAccess>]
    type Request =
        | Reborrow of Scope * Access
        | SelectFacet of Access * Threading
        | ProjectGuard of ResultGrant
        | ReturnResult of Delivery * ResultGrant

    [<RequireQualifiedAccess>]
    type BorrowEvent =
        | Issue of Request
        | Finish of Scope
        | FinishResult of ResultGrant

    /// Navigate a dependent child or the older shared-reader branch.
    [<RequireQualifiedAccess>]
    type Branch = Child | OlderReader

    [<RequireQualifiedAccess>]
    type Event =
        | At of Branch list * BorrowEvent
        | Absence of invocation: uint64 * slot: SlotId

    let private issueEdge (authority: Authority) = function
        | Request.Reborrow (scope, access) ->
            access, authority.Place, access, { Scope = scope; Mode = authority.Mode; Source = Source.Reborrow }
        | Request.SelectFacet (access, mode) ->
            access, authority.Place, access, { Scope = Scope.Ordinary; Mode = mode; Source = Source.FacetSelection }
        | Request.ProjectGuard grant ->
            grant.BorrowSourceAccess, grant.BorrowSource, grant.Access,
            { Scope = Scope.Ordinary; Mode = grant.Mode; Source = Source.GuardProjection grant }
        | Request.ReturnResult (delivery, grant) ->
            let scope = deliveryScope delivery
            let taken = if independent grant then grant.Access else grant.ReceiverAccess
            taken, grant.BorrowSource, grant.Access, { Scope = scope; Mode = grant.Mode; Source = Source.Result grant }

    let private finishEvent borrow =
        match borrow.Scope, borrow.Source with
        | Scope.Callback, Source.Result grant -> BorrowEvent.FinishResult grant
        | scope, _ -> BorrowEvent.Finish scope

    // Preserve the identity of an already projected object through every scope.
    let private canNest parent = function
        | BorrowEvent.Issue (Request.ReturnResult (Delivery.Callback, grant)) ->
            match parent.Source with
            | Source.GuardProjection selected | Source.Result selected ->
                selected.BorrowSource <> grant.BorrowSource || selected.BorrowSourceObject = grant.BorrowSourceObject
            | Source.Reborrow | Source.FacetSelection -> true
        | _ -> true

    // The explicit path and request make each BorrowStep deterministic.
    let rec private borrowStep context (authority: Authority) tree path event =
        match path, tree with
        | [], _ ->
            match event with
            | BorrowEvent.Issue request ->
                let taken, target, returned, borrow = issueEdge authority request
                let source = { authority with Access = taken }

                match tree, taken, returned with
                | (Tree.Idle | Tree.Reading _), Access.Shared, Access.Shared
                    when permitted context source target returned borrow ->
                    Some (Tree.Reading (target, borrow, Tree.Idle, tree))
                | Tree.Idle, Access.Exclusive, _ when authority.Access = Access.Exclusive
                    && permitted context source target returned borrow ->
                    Some (Tree.Writing (target, returned, borrow, Tree.Idle))
                | _ -> None
            | _ ->
                match tree with
                | Tree.Reading (_, borrow, Tree.Idle, older) when finishEvent borrow = event -> Some older
                | Tree.Writing (_, _, borrow, Tree.Idle) when authority.Access = Access.Exclusive
                    && finishEvent borrow = event -> Some Tree.Idle
                | _ -> None
        | Branch.Child :: rest, Tree.Reading (target, borrow, child, older) when canNest borrow event ->
            borrowStep context { Access = Access.Shared; Place = target; Mode = borrow.Mode } child rest event
            |> Option.map (fun next -> Tree.Reading (target, borrow, next, older))
        | Branch.OlderReader :: rest, Tree.Reading (target, borrow, child, older) ->
            borrowStep context { authority with Access = Access.Shared } older rest event
            |> Option.map (fun next -> Tree.Reading (target, borrow, child, next))
        | Branch.Child :: rest, Tree.Writing (target, returned, borrow, child)
            when authority.Access = Access.Exclusive && canNest borrow event ->
            borrowStep context { Access = returned; Place = target; Mode = borrow.Mode } child rest event
            |> Option.map (fun next -> Tree.Writing (target, returned, borrow, next))
        | _ -> None

    /// A receipt survives removal of its matching borrow. Native status and
    /// whole invocation histories belong to BorrowCall.
    type CallbackReceipt = NotCalled | Running | Finished

    type State = { Borrows: Tree; Progress: Map<uint64, CallbackReceipt> }

    let start = { Borrows = Tree.Idle; Progress = Map.empty }

    let progress invocation state =
        state.Progress |> Map.tryFind invocation |> Option.defaultValue NotCalled

    let private record invocation next state =
        { state with Progress = Map.add invocation next state.Progress }

    let advance context authority state = function
        | Event.At (path, (BorrowEvent.Issue (Request.ReturnResult (Delivery.Callback, grant)) as event)) ->
            if fitsRoot authority grant && progress grant.Invocation state = NotCalled then
                borrowStep context authority state.Borrows path event
                |> Option.map (fun borrows -> record grant.Invocation Running { state with Borrows = borrows })
            else None
        | Event.At (path, (BorrowEvent.FinishResult grant as event)) ->
            if progress grant.Invocation state = Running then
                borrowStep context authority state.Borrows path event
                |> Option.map (fun borrows -> record grant.Invocation Finished { state with Borrows = borrows })
            else None
        | Event.At (path, event) ->
            borrowStep context authority state.Borrows path event
            |> Option.map (fun borrows -> { state with Borrows = borrows })
        | Event.Absence (invocation, slot)
            when context.InvokedSlot invocation = Some slot && progress invocation state = NotCalled ->
            match context.Slots slot with
            | Some declared when declared.Delivery = Delivery.Callback && permitsAbsence declared ->
                Some (record invocation Finished state)
            | _ -> None
        | Event.Absence _ -> None

/// Stable edge identities and receiver/borrow source obligations from BorrowCall.lean.
module BorrowCall =
    open Borrow
    // Reservation and Argument identify the ComRef/ComMut reborrows passed to one
    // invocation. ImplementationBorrow brands a Rust reborrow with the invocation
    // running that code, including any worker it starts.
    type Origin =
        | Owner | Reborrow of Scope | Result of ResultGrant * Delivery * recipient: uint64 option
        | Reservation of invocation: uint64 | Argument of invocation: uint64
        | ImplementationBorrow of invocation: uint64 * Scope
    type View = { Place: Place; Object: nativeint; Mode: Threading; Access: Access }
    type Edge = { Key: uint64; View: View; Origin: Origin; Depends: (uint64 * Access option) list }
    type Frame = { Edges: Map<uint64, Edge>; Next: uint64; Issued: Set<uint64>; Delivered: Set<uint64> }
    // Arguments names the caller's source edge for each borrowed interface
    // parameter in declaration order. E.g. Option<ComMut<I>> uses
    // { Access = Exclusive; Optional = true } and None or Some source.
    type Selection =
        { Receiver: uint64; BorrowSource: uint64; Taken: Access; Grant: ResultGrant; Delivery: Delivery
          Arguments: uint64 option list }
    type Parameter = { Access: Access; Optional: bool }
    type Context =
        { Results: CheckedResults; Selected: uint64 -> Selection option
          Parameters: SlotId -> Parameter list
          FieldAt: Edge -> Place -> nativeint option }
    type Call =
        // Each pair records a present caller argument and its invocation-local reborrow.
        private { CalledSelection: Selection; Reserved: uint64; Arguments: (uint64 * uint64) list; InvokedBy: uint64 option }
        member this.Selection = this.CalledSelection
        member this.Reservation = this.Reserved

    let private implementationCall edge =
        match edge.Origin with
        | Argument id | Reservation id | ImplementationBorrow (id, _) -> Some id
        | Result (_, _, recipient) -> recipient
        | Owner | Reborrow _ -> None

    // Owner roots stand for available borrow sources. A borrow or returned reference
    // belongs to its Rust scope, including a top-level caller (actor = None).
    let private visibleTo actor edge =
        match edge.Origin with
        | Owner -> true
        | _ -> implementationCall edge = actor

    let private borrowOrigin actor scope =
        match actor with
        | Some invocation -> ImplementationBorrow (invocation, scope)
        | None -> Reborrow scope

    let private uses key frame =
        frame.Edges |> Map.values |> Seq.collect _.Depends |> Seq.choose (fun (parent, taken) -> if parent = key then taken else None)
        |> Seq.toList

    let private hasDependent key frame =
        frame.Edges |> Map.values |> Seq.exists (fun edge -> edge.Depends |> List.exists (fun (parent, _) -> parent = key))

    let private permits held taken = taken = Access.Shared || held = Access.Exclusive

    // Lifetime-only edges are omitted by uses. Even a malformed list with
    // both kinds of reservation refuses further access in either order.
    let private accessAfterUses declared = function
        | [] -> Some declared
        | uses when List.contains Access.Exclusive uses -> None
        | _ -> Some Access.Shared

    let private available frame edge taken =
        accessAfterUses edge.View.Access (uses edge.Key frame)
        |> Option.exists (fun current -> permits current taken)

    /// Each source has one writer or any number of readers.
    let validReservations frame =
        frame.Edges |> Map.values |> Seq.collect _.Depends
        |> Seq.choose (fun (key, access) -> Option.map (fun _ -> key) access)
        |> Seq.distinct
        |> Seq.forall (fun key ->
            let children = uses key frame
            children = [Access.Exclusive] || List.forall ((=) Access.Shared) children)

    let private install frame view origin parents =
        let edge = { Key = frame.Next; View = view; Origin = origin; Depends = parents }
        { frame with Next = frame.Next + 1UL; Edges = Map.add edge.Key edge frame.Edges }

    let finish key origin frame =
        match Map.tryFind key frame.Edges with
        | Some edge when edge.Origin = origin && not (hasDependent key frame) ->
            Some { frame with Edges = Map.remove key frame.Edges }
        | _ -> None

    /// Reborrow an edge visible to the Rust scope. A worker also needs the
    /// signed transfer permission for its access.
    let reborrowFor actor key scope taken frame =
        match Map.tryFind key frame.Edges with
        | Some edge when visibleTo actor edge && available frame edge taken
                         && (scope <> Scope.Worker || canSend edge.View.Mode taken) ->
            Some (install frame { edge.View with Access = taken } (borrowOrigin actor scope) [(key, Some taken)])
        | _ -> None

    let reborrow key scope taken frame = reborrowFor None key scope taken frame

    // Each present interface argument reserves access to its source for this call.
    // Rust moves a named ComMut passed by value. The frame tracks the underlying borrow source.
    // Sequential reservation also checks conflicts among arguments and the receiver.
    let rec private reserveArguments actor invocation frame parameters inputs =
        match parameters, inputs with
        | [], [] -> Some ([], frame)
        | param :: ps, None :: args when param.Optional -> reserveArguments actor invocation frame ps args
        | param :: ps, Some key :: args ->
            match Map.tryFind key frame.Edges with
            | Some source when visibleTo actor source && available frame source param.Access ->
                let next = install frame { source.View with Access = param.Access } (Argument invocation) [(key, Some param.Access)]
                reserveArguments actor invocation next ps args |> Option.map (fun (rest, after) -> (key, frame.Next) :: rest, after)
            | _ -> None
        | _ -> None

    let private beginFrom actor context invocation frame =
        context.Selected invocation
        |> Option.bind (fun s ->
            let g = s.Grant
            match Map.tryFind s.Receiver frame.Edges with
            | Some edge when visibleTo actor edge && context.Results.InvokedSlot invocation = Some g.Slot
                             && selectCase context.Results g s.Delivery = Some (borrowCase g)
                             && not (Set.contains invocation frame.Issued) && g.Invocation = invocation
                             && edge.View.Place = g.Receiver && edge.View.Object = g.ReceiverObject
                             && edge.View.Mode = g.ReceiverMode && available frame edge g.ReceiverAccess ->
                let next = install frame { edge.View with Access = g.ReceiverAccess } (Reservation invocation) [(edge.Key, Some g.ReceiverAccess)]
                reserveArguments actor invocation next (context.Parameters g.Slot) s.Arguments
                |> Option.map (fun (args, after) ->
                    { CalledSelection = s; Reserved = frame.Next; Arguments = args; InvokedBy = actor }, { after with Issued = Set.add invocation frame.Issued })
            | _ -> None)

    let beginCall context invocation frame = beginFrom None context invocation frame

    let deliver context (call: Call) frame =
        let s = call.Selection
        let g = s.Grant
        let one = s.Receiver = s.BorrowSource
        let sourceKey =
            if one then call.Reservation
            else call.Arguments |> List.tryPick (fun (source, reserved) -> if source = s.BorrowSource then Some reserved else None)
                                |> Option.defaultValue s.BorrowSource
        match Map.tryFind call.Reservation frame.Edges, Map.tryFind sourceKey frame.Edges with
        | Some reserved, Some source
            when reserved.Origin = Reservation g.Invocation && context.Selected g.Invocation = Some s
                 && not (Set.contains g.Invocation frame.Delivered) && matchesGrant context.Results g s.Delivery
                 && visibleTo (Some g.Invocation) source
                 && source.View.Mode = g.BorrowSourceMode && source.View.Access = g.BorrowSourceAccess
                 && available frame source s.Taken && permits s.Taken g.Access ->
            let actual =
                if source.View.Place = g.BorrowSource then source.View.Object = g.BorrowSourceObject && weakensTo source.View.Mode g.Mode
                else within source.View.Place g.BorrowSource && context.FieldAt source g.BorrowSource = Some g.BorrowSourceObject
            if not actual then None
            else
                let parents = if one then [(reserved.Key, Some s.Taken)] else [reserved.Key, None; source.Key, Some s.Taken]
                let next = install frame { Place = g.BorrowSource; Object = g.BorrowSourceObject; Mode = g.Mode; Access = g.Access }
                                         (Result (g, s.Delivery, call.InvokedBy)) parents
                Some { next with Delivered = Set.add g.Invocation frame.Delivered }
        | _ -> None

    let private releaseArguments (call: Call) frame =
        (Some frame, call.Arguments) ||> List.fold (fun next (_, arg) ->
            next |> Option.bind (finish arg (Argument call.Selection.Grant.Invocation)))

    let private endReceiver (call: Call) frame = finish call.Reservation (Reservation call.Selection.Grant.Invocation) frame

    /// A normal native return releases its inputs and receiver, then verifies that
    /// every implementation-private edge, including ordinary getter results, ended.
    let returnFrom (call: Call) frame =
        let actor = Some call.Selection.Grant.Invocation
        releaseArguments call frame
        |> Option.bind (endReceiver call)
        |> Option.filter (fun after ->
            after.Edges |> Map.values |> Seq.forall (fun edge -> implementationCall edge <> actor))

    /// Every successful scoped return carries one delivery. Only a present
    /// pair adds an edge. Errors skip the user, even for status zero.
    type CallbackEvent = Wire.Delivery<Wire.PresentPair option>
    type Receipt = private Receipt of Call * int32 * CallbackEvent list * Frame

    let runsUser = function
        | Wire.Value _ -> true
        | Wire.DeclaredError _ -> false

    /// Ordinary absence and tagged errors both release the receiver immediately.
    let admitsEmpty context (call: Call) event =
        context.Results.Slots call.Selection.Grant.Slot
        |> Option.exists (fun slot ->
            Wire.admits slot.Returns event &&
            match event with Wire.Value () -> permitsAbsence slot | Wire.DeclaredError _ -> true)

    /// A plain Rust getter cannot resume after a native refusal.
    let canContinue context (call: Call) status =
        status >= 0 || (context.Results.Slots call.Selection.Grant.Slot |> Option.exists (fun slot -> slot.Returns = Wire.Fallible))

    /// An implementation body and a Rust callback both run these steps with
    /// their own scope's authority. An ordinary result lives through EndOrdinary.
    type RustStep =
        | BorrowFrom of uint64 * Scope * Access
        | EndReborrow of uint64 * Scope
        | OrdinaryPresent of invocation: uint64
        | EndOrdinary of resultKey: uint64
        | OrdinaryEmpty of invocation: uint64 * event: Wire.Delivery<unit>
        | Nested of invocation: uint64 * status: int32 * ScopedReturn
    and ScopedReturn =
        | Refusal of beforeReturn: RustStep list
        | Application of code: int32 * beforeDelivery: RustStep list * afterDelivery: RustStep list
        | Absence of beforeDelivery: RustStep list * callback: RustStep list * afterDelivery: RustStep list
        | Present of beforeDelivery: RustStep list * callback: RustStep list * afterDelivery: RustStep list
        // The inner callback passes its live view to this implementation's continuation.
        // A present inner outcome carries the final recipient's callback body.
        | Forward of beforeCall: RustStep list * invocation: uint64 * innerStatus: int32 * inner: ScopedReturn * afterCall: RustStep list

    let private endOrdinary actor key frame =
        match Map.tryFind key frame.Edges with
        | Some { Origin = Result (g, Delivery.Ordinary, recipient) as origin; Depends = (receiver, _) :: _ } when actor = recipient ->
            finish key origin frame |> Option.bind (finish receiver (Reservation g.Invocation))
        | _ -> None

    // A pending outer continuation belongs to the forwarding implementation.
    // Resume it inside the inner callback, with the result edge still live.
    let rec private scopedReturnTo pending ctx (call: Call) status outcome frame =
        let grant = call.Selection.Grant
        let actor = Some grant.Invocation
        let run = runSteps actor ctx
        let unused prepared = not (Set.contains grant.Invocation prepared.Delivered)
        let returned deliveries next = returnFrom call next |> Option.map (fun after -> Receipt (call, status, deliveries, after))
        match call.Selection.Delivery, status < 0, outcome with
        | Delivery.Callback, true, Refusal steps ->
            run steps frame |> Option.filter unused |> Option.bind (returned [])
        | Delivery.Callback, false, Application (code, prepare, cleanup) when admitsEmpty ctx call (Wire.DeclaredError code) ->
            run prepare frame |> Option.filter unused |> Option.bind (run cleanup)
            |> Option.bind (returned [Wire.DeclaredError code])
        | Delivery.Callback, false, Absence (prepare, body, cleanup) when admitsEmpty ctx call (Wire.Value ()) ->
            run prepare frame |> Option.filter unused |> Option.bind (runSteps call.InvokedBy ctx body)
            |> Option.bind (run cleanup) |> Option.bind (returned [Wire.Value None])
        | Delivery.Callback, false, Present (prepare, body, cleanup) ->
            run prepare frame |> Option.bind (fun prepared ->
                deliver ctx call prepared |> Option.bind (resume pending ctx call prepared.Next body)
                |> Option.bind (finish prepared.Next (Result (grant, Delivery.Callback, call.InvokedBy))))
            |> Option.bind (run cleanup)
            |> Option.bind (returned [Wire.Value (Some grant.Pair)])
        | Delivery.Callback, false, Forward (prepare, invocation, innerStatus, innerOutcome, cleanup) ->
            run prepare frame |> Option.bind (beginFrom actor ctx invocation)
            |> Option.bind (fun (inner, reserved) ->
                scopedReturnTo (call :: pending) ctx inner innerStatus innerOutcome reserved
                |> Option.bind (fun (Receipt (_, _, deliveries, next)) ->
                    if deliveries = [Wire.Value (Some inner.Selection.Grant.Pair)] then Some next else None))
            |> Option.bind (run cleanup)
            |> Option.bind (returned [Wire.Value (Some grant.Pair)])
        | _ -> None
    and private resume pending ctx (inner: Call) key body frame =
        match pending with
        | [] -> runSteps inner.InvokedBy ctx body frame
        | outer :: rest when outer.Selection.BorrowSource = key && outer.Selection.Grant.Pair = inner.Selection.Grant.Pair ->
            deliver ctx outer frame |> Option.bind (resume rest ctx outer frame.Next body)
            |> Option.bind (finish frame.Next (Result (outer.Selection.Grant, Delivery.Callback, outer.InvokedBy)))
        | _ -> None
    and private runSteps actor ctx events frame =
        let step current = function
            | BorrowFrom (key, scope, taken) -> reborrowFor actor key scope taken current
            | EndReborrow (key, scope) -> finish key (borrowOrigin actor scope) current
            | EndOrdinary key -> endOrdinary actor key current
            | OrdinaryPresent invocation ->
                beginFrom actor ctx invocation current |> Option.bind (fun (call, reserved) ->
                    if call.Selection.Delivery <> Delivery.Ordinary then None
                    else deliver ctx call reserved |> Option.bind (releaseArguments call))
            | OrdinaryEmpty (invocation, event) ->
                beginFrom actor ctx invocation current |> Option.bind (fun (call, reserved) ->
                    if call.Selection.Delivery = Delivery.Ordinary && admitsEmpty ctx call event then
                        returnFrom call reserved
                    else None)
            | Nested (invocation, status, outcome) ->
                beginFrom actor ctx invocation current |> Option.bind (fun (nested, reserved) ->
                    scopedReturnTo [] ctx nested status outcome reserved
                    |> Option.filter (fun _ -> canContinue ctx nested status)
                    |> Option.map (fun (Receipt (_, _, _, after)) -> after))
        events |> List.fold (fun state event -> state |> Option.bind (fun current -> step current event)) (Some frame)

    let scopedReturn ctx call status outcome frame = scopedReturnTo [] ctx call status outcome frame

    let complete call (Receipt (matching, status, deliveries, after)) =
        if matching = call then Some (status, deliveries, after) else None

    /// The full call starts against this invocation's declaration even when no pair is delivered.
    let runCall ctx invocation status outcome frame =
        beginCall ctx invocation frame
        |> Option.bind (fun (call, reserved) -> scopedReturn ctx call status outcome reserved |> Option.bind (complete call))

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
            when borrows.Borrows = Borrow.Tree.Idle && (holder = destination || mode.Send) ->
            Some (State.Owned (destination, borrows))
        | State.Owned (_, borrows), Action.Destroy when borrows.Borrows = Borrow.Tree.Idle ->
            Some State.Destroyed
        | _ -> None

    /// A successful boxed result can return one of the transferred inputs.
    /// Earlier and later argument lists identify its original position.
    type BoxExit = LocalOnly of Wire.PresentPair list
                 | ReturnInput of earlier: Wire.PresentPair list * box: Wire.PresentPair * later: Wire.PresentPair list

    type MovedBoxes = { Stored: Wire.PresentPair list; Dropped: Wire.PresentPair list; Returned: Wire.PresentPair option }

    let settleMoved keep exit =
        let locals, returned =
            match exit with
            | LocalOnly inputs -> inputs, None
            | ReturnInput (earlier, box, later) -> earlier @ later, Some box
        let stored, dropped = List.partition keep locals
        { Stored = stored; Dropped = dropped; Returned = returned }

    /// Output completion either publishes the returned box or owes its one drop.
    let completeReturn settled buffers =
        settled.Returned |> Option.map (fun box ->
            Output.complete (Wire.completeNativeOwner (Wire.RequiredBoxed (fun () -> box))) buffers)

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

    let checkSupport before selection =
        Result.map ignore selection, before

    type SharedBorrow =
        private { Pair: Wire.PresentPair; Identity: Wire.Identity }
        member this.View = this.Pair
        member this.Signed = this.Identity

    /// Check both words and the interface when converting a raw shared borrow source. The producer supplies its live backing.
    let sharedBorrowFromRaw identityAt expected raw =
        Wire.checkRequiredPair identityAt expected raw
        |> Result.map (fun pair -> { Pair = pair; Identity = expected })

    /// Checks the four independent bounds before opening a graph codec.
    type RootLimits = { Types: bigint; Objects: bigint; ObjectDepth: bigint; CodecDepth: bigint }

    let checkGraphRoot limits =
        if limits.Types > 0I && limits.Objects > 0I && limits.ObjectDepth > 0I && limits.CodecDepth > 0I
        then Ok ()
        else Error Wire.BudgetOutOfRange

    /// Shared field decode spends a logical value and requires available depth.
    let spendDecodedValue values depth =
        if values <= 0I || depth <= 0I then Error Wire.BudgetOutOfRange else Ok (values - 1I)

    type WeakBorrow =
        private { ControlWord: nativeint; ExactIdentity: Wire.Identity; Header: Wire.InterfaceTables }
        member this.Control = this.ControlWord
        member this.Identity = this.ExactIdentity
        member this.InterfaceTables = this.Header

    /// The producer establishes that this strong view's signed interface
    /// belongs to the allocation. The incoming and installed tables may differ.
    type SharedOwner =
        private { Source: SharedBorrow; Header: Wire.InterfaceTables }
        member this.View = this.Source.View

    /// The fixture checks the producer premise at strong construction, before downgrade.
    let ownerWithMembership (tables: Wire.InterfaceTables) (borrowSource: SharedBorrow) =
        tables.Lookup borrowSource.View.ObjectWord borrowSource.Signed
        |> Result.map (fun _ -> { Source = borrowSource; Header = tables })

    /// Downgrade returns a typed weak token only after retaining a weak credit
    /// on the strong owner's control. The producer has already supplied its membership.
    let downgrade limit (owner: SharedOwner) (before: Map<nativeint, State>) =
        let control = owner.View.ObjectWord
        match Map.tryFind control before with
        | Some source when source.Owners > 0I ->
            step limit (Ordinary RetainWeak) source
            |> Option.map (fun next ->
                { ControlWord = control; ExactIdentity = owner.Source.Signed; Header = owner.Header },
                Map.add control next before)
        | _ -> None

    let weakBorrowFromRaw (tables: Wire.InterfaceTables) expected (raw: Wire.RawWeak) =
        if raw.ControlWord = 0n then Error Wire.RequiredPairAbsent
        else
            tables.Lookup raw.ControlWord expected
            |> Result.map (fun _ -> { ControlWord = raw.ControlWord; ExactIdentity = expected; Header = tables })

    let intoIUnknown (source: WeakBorrow) =
        { source with ExactIdentity = source.InterfaceTables.IUnknownIdentity }

    /// Shared owning handles require both thread rights.
    let canTransferShared send sync = send && sync

module SharedCustody =
    /// Finite snapshots of the modeled allocations, using the input object or control words.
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

    let private withOwner (source: Wire.PresentPair) (before: World) run =
        match Map.tryFind source.ObjectWord before with
        | Some state when state.Owners > 0I -> run ()
        | _ -> None

    let clone limit (source: Wire.PresentPair) before =
        stepAt limit source.ObjectWord (Shared.Ordinary Shared.RetainStrong) before
        |> Option.map (fun effect -> Ok source, effect.After)

    let private acquireStrong limit (source: Wire.PresentPair) preflight before =
        withOwner source before (fun () ->
            match preflight () with
            | Error error -> Some (Error error, before)
            | Ok (selected: Wire.PresentPair) when selected.ObjectWord = source.ObjectWord -> clone limit selected before
            | Ok _ -> None)

    let query limit (tables: Wire.InterfaceTables) (borrowSource: Shared.SharedBorrow) requested before =
        let source = borrowSource.View
        if requested = borrowSource.Signed then clone limit source before
        elif requested = tables.IUnknownIdentity then
            acquireStrong limit source (fun () -> Ok (Wire.withTable source (tables.IUnknownVtable source.ObjectWord))) before
        else acquireStrong limit source (fun () -> Wire.selectSharedView tables.Lookup requested source) before

    let decode limit (borrowSource: Shared.SharedBorrow) values depth before =
        acquireStrong limit borrowSource.View (fun () -> Shared.spendDecodedValue values depth |> Result.map (fun _ -> borrowSource.View)) before

    type RetainCredit = Strong | Weak

    /// Missing authority has no transition. Checked exhaustion is a refusal
    /// at the held credit's control and preserves the whole world.
    let checkedRetain limit credit control (before: World) =
        match Map.tryFind control before with
        | None -> None
        | Some state ->
            let held, count, action =
                match credit with
                | Strong -> state.Owners, state.Strong, Shared.RetainStrong
                | Weak -> state.WeakOwners, state.Weak, Shared.RetainWeak
            if held = 0I then None
            elif count >= limit then Some (Error Wire.RetainExhausted, before)
            else
                stepAt limit control (Shared.Ordinary action) before
                |> Option.map (fun retained -> Ok (), retained.After)

    /// Registration stores just the signed identities in declared order.
    /// Another implementation can use a different table for each identity.
    type PersistenceClass = private PersistenceClass of Wire.Identity list * Wire.Identity

    let persistenceClass (registered: Wire.InterfaceTables) registeredKey persistence =
        registered.Lookup registeredKey persistence
        |> Result.map (fun _ -> PersistenceClass (registered.Members registeredKey, persistence))

    /// The first failed required lookup wins. Only an otherwise complete
    /// catalog can fail the final count check with NC_E_INVALID_ARG (-4).
    let private verifyCatalog (live: Wire.InterfaceTables) control required =
        let rec check = function
            | [] ->
                if (live.Members control).Length = List.length required then Ok ()
                else Error (Wire.Native 4u)
            | signed :: rest -> live.Lookup control signed |> Result.bind (fun _ -> check rest)
        check required

    /// Compare all signed members before retaining the source. Only live
    /// tables supply dispatch. The registered table addresses never escape.
    let saveRoot limit (PersistenceClass (required, persistence)) (live: Wire.InterfaceTables) (root: Shared.SharedBorrow) limits before =
        let source = root.View
        if root.Signed <> live.IUnknownIdentity then None
        else
            withOwner source before (fun () ->
                let admission =
                    Shared.checkGraphRoot limits
                    |> Result.bind (fun () -> verifyCatalog live source.ObjectWord required)
                    |> Result.bind (fun () -> Wire.selectSharedView live.Lookup persistence source)
                match admission with
                | Error error -> Some (Error error, before)
                | Ok dispatch ->
                    checkedRetain limit Strong source.ObjectWord before
                    |> Option.map (fun (retained, after) ->
                        (retained |> Result.map (fun () -> source, dispatch)), after))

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

    let decodeWeak limit (borrowSource: Shared.WeakBorrow) checkBudget before =
        acquireWeak limit borrowSource.Control checkBudget before

    /// A rejected raw borrow reaches neither the typed decoder nor its retain.
    let decodeFixtureWeak limit checkWeak expected control checkBudget before =
        match Shared.weakBorrowFromRaw checkWeak expected control with
        | Error error -> Some (Error error, before)
        | Ok borrowSource -> decodeWeak limit borrowSource checkBudget before

    /// Exact weak queries reuse the typed borrow source's identity. Other queries consult the
    /// allocation's immutable interface tables. Both retain the original control.
    let queryWeak limit requested (borrowSource: Shared.WeakBorrow) before =
        acquireWeak limit borrowSource.Control (fun () ->
            if requested = borrowSource.Identity || requested = borrowSource.InterfaceTables.IUnknownIdentity then Ok ()
            else borrowSource.InterfaceTables.Lookup borrowSource.Control requested |> Result.map ignore) before

    /// The implementation's invocation-specific transfer declaration and shared backing
    /// are premises. An unrelated ordinary owner at the same key grants no custody.
    let private transferReady (commonBacking: nativeint -> bool) transfers (before: World) (original: Wire.PresentPair) =
        match Map.tryFind original.ObjectWord before with
        | Some state -> state.Owners > 0I && transfers original state && commonBacking original.ObjectWord
        | None -> false

    /// The terminal phase belongs to one modeled invocation's returned credit.
    type Settlement =
        | InFlight
        | Published
        | Released
        | NoTransfer

    type Invocation = uint64 * uint64
    type Receipts = Map<Invocation, Settlement>

    let settleAt invocation outcome (receipts: Receipts) =
        match Map.tryFind invocation receipts, outcome with
        | Some InFlight, (Published | Released | NoTransfer) -> Some (Map.add invocation outcome receipts)
        | _ -> None

    type FactoryCall =
        { Invocation: Invocation
          IdentityAt: nativeint -> Wire.Identity option
          Expected: Wire.Identity
          Status: int32
          Read: unit -> Wire.RawPair
          Transfers: Wire.PresentPair -> Shared.State -> bool }

    /// The wire completion selects the owner arm and checks that both words are present.
    let completeFactory call =
        Wire.completeNativeFactory call.IdentityAt call.Expected call.Status call.Read

    let private releaseOriginal limit (original: Wire.PresentPair) before =
        stepAt limit original.ObjectWord (Shared.Ordinary Shared.ReleaseStrong) before

    /// FactoryRejection is one release of a genuine raw transfer named by wire
    /// rejection. A terminal receipt can never authorize a second release.
    let rejectFactory limit commonBacking call receipts before =
        match settleAt call.Invocation Released receipts with
        | None -> None
        | Some settled ->
          match completeFactory call with
          | Wire.Rejected (error, Some (Wire.Shared original))
              when transferReady commonBacking call.Transfers before original ->
              releaseOriginal limit original before |> Option.map (fun release -> error, release, settled)
          | _ -> None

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
        | OptionalShared of (unit -> Wire.PresentPair option)

    type TypedSharedCall =
        { Result: Wire.Delivery<TypedSharedSlot>
          Prefixes: Output.Prefix list
          Transfers: Wire.PresentPair -> Shared.State -> bool }

    let private readTypedResult call =
        let decode = function
            | RequiredShared read -> Wire.completeNativeOwner (Wire.RequiredShared read)
            | OptionalShared read -> Wire.completeNativeOwner (Wire.OptionalShared read)
        Wire.completeDelivery decode call.Result

    let completeTyped call =
        Output.complete (readTypedResult call) call.Prefixes

    /// The active typed slot and group completion bind publication or cleanup
    /// to the exact transferred pair. Terminal phases have no successor.
    let settleTyped limit commonBacking call phase before =
        match phase with
        | Published | Released | NoTransfer -> None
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

    type Registration =
        { Issuer: uint64
          Root: Wire.Identity
          InterfaceTables: Wire.InterfaceTables
          Invoke: uint64 -> int32 * (unit -> Wire.PresentPair)
          Transfers: uint64 -> Wire.PresentPair -> Shared.State -> bool }

    type BoundRoot = private BoundRoot of Registration
    let bindRoot (expected: Wire.Identity) registration =
        if registration.Root.Iid <> expected.Iid then Error Wire.WrongIdentity
        elif registration.Root <> expected then Error Wire.StaleDigest
        else Ok (BoundRoot registration)

    type FactoryView = Typed | Erased

    /// A bound call forwards the entire signed status and selects the active typed arm once.
    let acquireFactory (BoundRoot bound) invocation view receipts (before: World) =
        let key = bound.Issuer, invocation
        match Map.tryFind key receipts with
        | Some InFlight ->
            let status, read = bound.Invoke invocation
            if status < 0 then settleAt key NoTransfer receipts |> Option.map (fun doneCalls -> status, None, before, doneCalls)
            else
                let pair = read ()
                if not (transferReady before.ContainsKey (bound.Transfers invocation) before pair) then None
                else
                    let selected =
                        match view with
                        | Typed -> pair
                        | Erased -> Wire.withTable pair (bound.InterfaceTables.IUnknownVtable pair.ObjectWord)
                    settleAt key Published receipts |> Option.map (fun settled -> status, Some selected, before, settled)
        | _ -> None

    /// The epoch distinguishes invocation history across storage reuse. Count
    /// snapshots still use the control of the currently modeled allocation.
    type AllocationLifetime =
        { Control: nativeint
          Epoch: uint64 }

    type WeakAttempt =
        { Lifetime: AllocationLifetime
          Invocation: uint64
          Expected: Wire.Identity }

    /// Rust `weak.upgrade()` fixes both the control and the requested interface.
    /// Lean WeakAttempt.fromBorrow constructs the matching engine request.
    let attemptFromBorrow (borrowSource: Shared.WeakBorrow) epoch invocation =
        { Lifetime = { Control = borrowSource.Control; Epoch = epoch }; Invocation = invocation; Expected = borrowSource.Identity }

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

    /// The implementation supplies held-token and backing premises and a coherent exact
    /// interface tables. Two invocations can borrow one explicit token simultaneously.
    type WeakContext =
        { HasBorrow: WeakAttempt -> bool
          ActiveEpoch: Map<nativeint, uint64>
          Lookup: nativeint -> Wire.Identity -> Result<Wire.TableAddress, Wire.Error> }

    /// A closed trace starts with every invocation unused and zero pending
    /// credits at every control. The finite ledger records only used entries.
    let closedPromotionStart (snapshot: PromotionState) =
        Map.isEmpty snapshot.Ledger
        && Map.forall (fun _ (count: Shared.State) -> count.Pending = 0I) snapshot.Counts

    /// ComProof.SharedCustody.PendingCredits uses a finite witness. Here the
    /// map has unique keys, so its pending entries directly supply that set.
    let pendingCreditsConserved context (snapshot: PromotionState) =
        let pending =
            snapshot.Ledger
            |> Map.toList
            |> List.choose (function ((lifetime, _), Pending _) -> Some lifetime | _ -> None)
        let countsByControl =
            pending |> List.countBy (fun lifetime -> lifetime.Control) |> Map.ofList
        let hasActiveControl lifetime =
            Map.tryFind lifetime.Control context.ActiveEpoch = Some lifetime.Epoch
            && Map.containsKey lifetime.Control snapshot.Counts
        let matches control (count: Shared.State) =
            count.Pending = bigint (Map.tryFind control countsByControl |> Option.defaultValue 0)
        List.forall hasActiveControl pending && Map.forall matches snapshot.Counts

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
        if slotOf attempt before = Unused && context.HasBorrow attempt && Map.tryFind control context.ActiveEpoch = Some attempt.Lifetime.Epoch then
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
        | Some state when state.Pending > 0I && slotOf attempt before = Pending attempt.Expected && context.HasBorrow attempt
                          && Map.tryFind control context.ActiveEpoch = Some attempt.Lifetime.Epoch ->
            let settle result action =
                stepAt limit control action before.Counts
                |> Option.map (fun effect -> result, recordPromotion before attempt Settled effect)
            match context.Lookup control attempt.Expected with
            | Error error -> settle (Rollback error) Shared.LookupFailed
            | Ok table ->
                // A successful lookup in the allocation’s interface tables supplies a present pair.
                match Wire.tryIntoPresent { ObjectWord = control; TableWord = table.Word } with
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
        let iunknown = { identity with Iid = Guid("00000000-0000-0000-0000-000000000002") }
        let identityAt = function
            | 10n | 11n -> Some identity
            | 12n -> Some stale
            | 13n -> Some wrong
            | 14n -> None
            | 15n -> Some iunknown
            | _ -> unread ()
        let raw : Wire.RawPair = { ObjectWord = 7n; TableWord = 10n }
        let empty : Wire.RawPair = { ObjectWord = 0n; TableWord = 0n }
        let halfObject = { raw with ObjectWord = 0n }
        let halfTable = { raw with TableWord = 0n }
        let pair = Wire.tryIntoPresent raw |> get
        let alternate = Wire.tryIntoPresent { raw with TableWord = 11n } |> get
        let stalePair = Wire.tryIntoPresent { raw with TableWord = 12n } |> get

        // Rust in crates/core/src/arc.rs (ComRef::try_from_raw).
        //     let borrow = unsafe { ComRef::try_from_raw(view) }.unwrap();
        //     assert_eq!(borrow.as_raw(), view);
        //     let missing = ComRaw { vtable: core::ptr::null(), ..view };
        //     assert_eq!(unsafe { ComRef::try_from_raw(missing) }.unwrap_err(), NC_E_POINTER);
        // F# constraint (Lean Wire.checkRequiredPair). The exact view keeps
        // (object 7, table 10). Either missing word stops before identity
        // lookup. Wire distinguishes two nulls from a single missing word.
        check "required raw conversion rejects absence" (Wire.checkRequiredPair unread identity empty = Error Wire.RequiredPairAbsent)
        for half in [halfObject; halfTable] do
            check "required raw conversion skips table for half-null" (Wire.checkRequiredPair unread identity half = Error Wire.MalformedPair)
            check "raw selection half-null skips interface tables" (Wire.selectRawSharedView (fun _ _ -> unread ()) identity half = Error Wire.MalformedPair)
        check "required raw conversion preserves exact words" (Wire.checkRequiredPair identityAt identity raw = Ok pair)
        // Native graph constructors receive a live scoped reader pair.
        // Wire.BorrowedSlot.select preserves both words of the required view.
        let reader : Wire.RawPair = { ObjectWord = 20n; TableWord = 21n }
        let liveReader = Wire.tryIntoPresent reader |> get
        check "required constructor reader preserves both words"
            (Wire.selectBorrowed (Wire.Required liveReader) = Some liveReader)

        // A Rust method thunk recovers its receiver before dispatch.
        // The generated slot supplies a present receiver and can refuse actual access.
        check "receiver recovery sees the original address" (Wire.withReceiver pair Ok = Ok 7n)

        // The generated optional slot selects its payload by tag.
        // Legacy raw helper conversion still preserves a nullable pair.
        check "nullable helper produces both null words for absence"
            (Wire.encodeOptional None = empty && Wire.selectBorrowed (Wire.Optional None) = None)
        let unreadBorrow () = failwith "inactive borrow payload was read"
        check "absent borrow tag never reads payload"
            (Wire.checkTaggedBorrow unread identity 0L unreadBorrow = Ok None)
        check "invalid borrow tag never reads payload"
            (Wire.checkTaggedBorrow unread identity 19L unreadBorrow = Error Wire.InvalidTag)
        check "present borrow tag checks the exact interface"
            (Wire.checkTaggedBorrow identityAt identity 1L (fun () -> raw) = Ok (Some pair))
        let mode = { Send = false; Sync = false }
        let cases =
            Wire.Tagged [Wire.BorrowCase (Access.Shared, mode, identity); Wire.Copied; Wire.BorrowCase (Access.Exclusive, mode, wrong)]
        let decode tag = Wire.completeCase Wire.Input cases (Some tag) identityAt
        check "a selected input case grants only its exact signed borrow or carries copied data"
            (decode 0L (fun () -> raw) = Wire.Accepted (Some (Wire.Borrowed (Access.Shared, pair)))
             && decode 1L unreadBorrow = Wire.Accepted None
             && decode 2L (fun () -> raw) = Wire.Rejected (Wire.WrongIdentity, None)
             && decode -1L unreadBorrow = Wire.Rejected (Wire.InvalidTag, None))
        check "optional present encoding preserves an alternate exact view"
            (Wire.encodeOptional (Some alternate) = Wire.toRaw alternate
             && Wire.selectBorrowed (Wire.Optional (Some alternate)) = Some alternate)
        // Rust in crates/core/src/arc.rs (validate_present_table).
        // A mismatched IID returns NC_E_NOINTERFACE. A stale digest for the
        // same IID returns NC_E_ABI_VERSION. Missing metadata returns NC_E_POINTER.
        // F# constraint (Lean Wire.checkPresent). Table 12 has a stale digest,
        // table 13 a different IID. Lean groups these under WrongIdentity.
        for tableWord, error in [12n, Wire.WrongIdentity; 13n, Wire.WrongIdentity; 14n, Wire.MissingIdentity] do
            check "signed rejection after shape"
                (Wire.checkRequiredPair identityAt identity { raw with TableWord = tableWord } = Error error)
        // Normal return initializes the declared result. A tagged error
        // leaves the success pair inactive, including Err(NC_OK).
        check "declared error skips the typed borrow slot"
            (Wire.completeMethodResult 1L (fun () -> Wire.completeResult Access.Exclusive unread) (fun () -> 0) =
                Wire.Rejected (Wire.Application 0, None))
        for slot in [Wire.Required pair; Wire.Optional (Some pair)] do
            check "typed ordinary result preserves the declared access and original pair"
                (Wire.completeResult Access.Exclusive (fun () -> slot) =
                  Wire.Accepted (Some (Wire.Borrowed (Access.Exclusive, pair))))
        check "absent optional borrow completes without custody"
            (Wire.completeResult Access.Shared (fun () -> Wire.Optional None) = Wire.Accepted None)
        check "native minimum status magnitude" (Wire.classifyNativeStatus Int32.MinValue = Wire.Failure 2147483648u)

        // Rust in crates/core/src/boxed.rs (ComBox::try_from_raw).
        //     let wire = boxed.into_raw();  // moves the right to drop the box
        //     let child = unsafe { ComBox::<IValueAbi>::try_from_raw(wire) }?;
        // F# constraint (Lean Wire.tryBoxFromRaw). Exact alternate (7, 11)
        // selects the implementation’s own table (7, 10). A rejected complete transfer still owes
        // one drop for its original object and carries those original words.
        let tables = Wire.interfaceTables identityAt iunknown [7n, [15n; 10n]; 8n, [15n]]
        let lookup control expected = tables.Lookup control expected
        check "required Arc borrow preserves a complete exact alternate pair"
            (Wire.checkOwnerBorrow identityAt iunknown lookup identity (Wire.ArcInput (Wire.toRaw alternate)) = Ok (Wire.ArcView alternate))
        check "required box borrow preserves a complete exact alternate pair"
            (Wire.checkOwnerBorrow identityAt iunknown lookup identity (Wire.BoxInput (Wire.toRaw alternate)) = Ok (Wire.BoxView alternate))
        check "required weak borrow checks its exact membership without promotion"
            (Wire.checkOwnerBorrow identityAt iunknown lookup identity (Wire.WeakInput { ControlWord = 7n }) = Ok (Wire.WeakView 7n))
        check "missing weak borrow supplies no credit"
            (Wire.checkOwnerBorrow identityAt iunknown lookup identity (Wire.WeakInput { ControlWord = 0n }) = Error Wire.RequiredPairAbsent)
        let noLookup _ _ = failwith "root weak admission reached signed lookup"
        check "admitted weak root control bypasses membership lookup regardless of value liveness"
            (Wire.checkOwnerBorrow identityAt iunknown noLookup iunknown (Wire.WeakInput { ControlWord = 7n }) = Ok (Wire.WeakView 7n))
        check "non-root weak admission requires the exact signed catalog"
            (Wire.checkOwnerBorrow identityAt iunknown lookup stale
                (Wire.WeakInput { ControlWord = 7n }) = Error Wire.StaleDigest)
        let token = Wire.Shared pair
        let sharedResult = Wire.Accepted (Some (Wire.Owned token))
        check "box keeps its object and uses its implementation's table"
            (Wire.tryBoxFromRaw tables identity (Wire.toRaw alternate) = Wire.Accepted (Some (Wire.Owned (Wire.Boxed pair))))
        // The stale incoming pair fails before allocation lookup could accept the declared identity.
        check "wrong incoming identity owes the original box"
            (Wire.tryBoxFromRaw tables identity (Wire.toRaw stalePair) =
              Wire.Rejected (Wire.WrongIdentity, Some (Wire.Boxed stalePair)))
        check "exact incoming identity, stale allocation revision"
            (Wire.tryBoxFromRaw tables stale (Wire.toRaw stalePair) =
              Wire.Rejected (Wire.StaleDigest, Some (Wire.Boxed stalePair)))
        let absentMember = Wire.tryIntoPresent { raw with ObjectWord = 8n } |> get
        check "exact incoming identity, absent allocation member"
            (Wire.tryBoxFromRaw tables identity (Wire.toRaw absentMember) =
              Wire.Rejected (Wire.WrongIdentity, Some (Wire.Boxed absentMember)))
        let erased = Wire.withTable pair (tables.IUnknownVtable pair.ObjectWord)
        check "typed erasure always encodes both words"
            (Wire.shape (Wire.encodeOptional (Some erased)) = Wire.Complete erased && erased.TableWord = 15n)
        let rejectsNullTable =
            try Wire.interfaceTables unread iunknown [(7n, [0n])] |> ignore; false
            with :? ArgumentException -> true
        check "a zero word cannot enter the immutable vtables" rejectsNullTable
        // Rust raw weak transfer (crates/core/src/weak.rs and testing.rs).
        //     let weak_wire = observer.into_raw();  // one control word
        //     let missing = NcSharedWeakRaw { control: core::ptr::null_mut() };
        //     assert_eq!(unsafe { testing::try_weak_from_raw::<IValueAbi>(missing) }.unwrap_err(), NC_E_POINTER);
        // F# constraint (Lean Wire.tryWeakFromRaw). Zero carries no credit and
        // skips identity checks. A complete rejected transfer still owes one
        // weak release at its original control address.
        check "raw null weak has no cleanup"
            (Wire.tryWeakFromRaw (fun _ _ -> unread ()) identity { ControlWord = 0n } =
              Wire.Rejected (Wire.RequiredPairAbsent, None))
        check "raw complete rejected weak owes its control"
            (Wire.tryWeakFromRaw (fun _ _ -> Error Wire.WrongIdentity) identity { ControlWord = 7n } =
              Wire.Rejected (Wire.WrongIdentity, Some (Wire.WeakShared 7n)))
        check "raw exact weak carries its control"
            (Wire.tryWeakFromRaw (fun control expected -> if control = 7n && expected = identity then Ok () else unread ())
                identity { ControlWord = 7n } = Wire.Accepted (Some (Wire.Owned (Wire.WeakShared 7n))))
        // Rust in crates/core/src/factory_result.rs (try_into_raw_owner).
        //     if self.status.is_err() { return Err(self.status); }
        //     let owner = ManuallyDrop::into_inner(unsafe { self.payload.owner });
        //     let pair = NonNullComRaw::new(owner.view).ok_or(crate::NC_E_POINTER)?;
        //     unsafe { raw::check_shared_transfer(pair.object, pair.vtable, &expected) }?;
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
        // Rust in tests/com/integration-tests/borrowed_calls.rs, scenario 0.
        //     let mut good = NcOutputBuffer::new();
        //     let mut bad = NcOutputBuffer::new();
        //     let result = borrowed.malformed_output(good.output(0, 1), bad.output(0, 1), 0);
        //     assert_eq!(result.into_result().unwrap_err(), NC_E_OUT_OF_RANGE);
        //     assert!(good.is_empty() && bad.is_empty());
        //     assert_eq!(events.destroyed.get(), 1);
        // F# constraint (Lean Output.complete). Read the main result first.
        // If the second count exceeds capacity, publish no lengths and
        // release the original owner. Checked raw imports can also fail on
        // an element. A returned borrow owes no release.
        let good : Output.Prefix = { Capacity = 1UL; Written = 1UL; Check = fun _ -> Ok () }
        let late : Output.Prefix =
            { Capacity = 3UL; Written = 3UL
              Check = function 0UL -> Ok () | 1UL -> Error 4u | _ -> unread () }
        let countError : Output.Prefix = { Capacity = 1UL; Written = 2UL; Check = unread }
        let unreachable : Output.Prefix = { good with Check = unread }
        let empty : Output.Prefix = { good with Written = 0UL; Check = unread }
        let mismatched = Wire.Rejected (Wire.WrongIdentity, Some token)
        check "main result error wins over all output errors"
            (Output.complete mismatched [unreachable; countError] = Output.Failure (Output.Error.Result Wire.WrongIdentity, Some token))
        check "excessive count retains typed owner custody without reading elements"
            (Output.complete sharedResult [good; countError; unreachable] = Output.Failure (Output.Error.CountOutOfRange, Some token))
        check "first failing element retains typed owner custody"
            (Output.complete sharedResult [good; late; unreachable] = Output.Failure (Output.Error.Element 4u, Some token))
        check "borrowed result owes no owner cleanup on failure"
            (Output.complete (Wire.Accepted (Some (Wire.Borrowed (Access.Shared, pair)))) [countError] =
              Output.Failure (Output.Error.CountOutOfRange, None))
        check "single forwarded prefix publishes its checked length"
            (Output.complete sharedResult [good] |> Output.forwardedCount = 1UL)
        check "a rejected prefix leaves the forwarded count at zero"
            (Output.complete sharedResult [countError] |> Output.forwardedCount = 0UL)
        check "successful prefixes publish counts in parameter order and skip inactive elements"
            (Output.complete sharedResult [good; empty] = Output.Success (Some (Wire.Owned token), [1UL; 0UL]))
        // Rust generated methods return ComArc, ComBox, or ComWeak by value.
        // F# constraint (Lean Wire.completeNativeOwner and Output.complete). These slots
        // carry one owner each. Valid outputs publish the owner. A later
        // failure returns the same owner as a cleanup obligation.
        let slots =
            [ Wire.RequiredShared (fun () -> pair), token
              Wire.RequiredBoxed (fun () -> pair), Wire.Boxed pair
              Wire.RequiredWeak (fun () -> 7n), Wire.WeakShared 7n
              Wire.OptionalShared (fun () -> Some pair), token ]
        for slot, credit in slots do
            let owned = Some (Wire.Owned credit)
            check "all selected typed owner forms publish with valid buffers"
                (Output.complete (Wire.completeNativeOwner slot) [good; good] = Output.Success (owned, [1UL; 1UL]))
            check "all selected typed owner forms owe their original credit on late failure"
                (Output.complete (Wire.completeNativeOwner slot) [good; countError] = Output.Failure (Output.Error.CountOutOfRange, Some credit))
        for slot in [Wire.RequiredShared unread; Wire.RequiredBoxed unread; Wire.RequiredWeak unread; Wire.OptionalShared unread] do
            check "tagged method error skips every owner slot"
                (Output.complete (Wire.completeMethodResult 1L (fun () -> Wire.completeNativeOwner slot) (fun () -> -4)) [unreachable] =
                   Output.Failure (Output.Error.Result (Wire.Application -4), None))
        check "invalid method tag skips both payloads"
            (Wire.completeMethodResult 9L unread unread = Wire.Rejected (Wire.InvalidTag, None))
        check "the success arm preserves owner cleanup on late failure"
            (Output.complete (Wire.completeMethodResult 0L (fun () -> sharedResult) unread) [countError] =
               Output.Failure (Output.Error.CountOutOfRange, Some token))
        for status in [-4; 0; 1] do
            check "a plain Status remains data for every sign"
                (Wire.admits Wire.Plain (Wire.Value status) && not (Wire.admits Wire.Plain (Wire.DeclaredError status)))
            check "a delivered application error skips every buffer and preserves the status"
                (Output.complete (Wire.completeMethodResult 1L unread (fun () -> status)) [unreachable] =
                   Output.Failure (Output.Error.Result (Wire.Application status), None))
        // The active tag selects the output. A unit
        // variant still completes both companion prefixes.
        let absent = Wire.completeTaggedShared 0L unread
        let invalid = Wire.completeTaggedShared 99L unread
        let present = Wire.completeTaggedShared 1L (fun () -> pair)
        check "shared absence still publishes both valid nonempty prefixes"
            (Output.complete absent [good; good] = Output.Success (None, [1UL; 1UL]))
        check "shared absence still checks capacity"
            (Output.complete absent [countError] = Output.Failure (Output.Error.CountOutOfRange, None))
        check "invalid tag reads no payload"
            (Output.complete invalid [unreachable] = Output.Failure (Output.Error.Result Wire.InvalidTag, None))
        check "valid tag settles the owner before companion errors"
            (Output.complete present [countError] = Output.Failure (Output.Error.CountOutOfRange, Some token))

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
        match Wire.tryIntoPresent (raw objectWord tableWord) with
        | Ok found -> found
        | Error error -> failwithf "Fixture pair is incomplete: %A" error

    let private fieldGrant invocation slot receiverAccess receiverMode access mode =
        { Invocation = invocation
          Slot = slot
          Receiver = receiverRoot
          ReceiverAccess = receiverAccess
          ReceiverMode = receiverMode
          ReceiverObject = 10n
          BorrowSource = field
          BorrowSourceObject = 11n
          BorrowSourceAccess = access
          Access = access
          Mode = mode
          Identity = identity (int slot.DeclaringInterface) (byte slot.Ordinal)
          Pair = pair 11n (100n + nativeint slot.Ordinal)
          BorrowSourceMode = mode
          Guard = receiverRoot; Tag = Some 1L }

    let private fixtures declarations grants =
        let matching property value =
            List.tryFind (fun (grant, _) -> property grant = value) grants
            |> Option.map fst

        let slots = Map.ofList declarations

        { Slots = fun slot -> Map.tryFind slot slots
          Granted = fun grant delivery -> List.contains (grant, delivery) grants
          IdentityAt = fun table -> matching (fun grant -> grant.Pair.TableWord) table |> Option.map (fun grant -> grant.Identity)
          InvokedSlot = fun call -> matching (fun grant -> grant.Invocation) call |> Option.map (fun grant -> grant.Slot) }

    let private issue path request = Event.At (path, BorrowEvent.Issue request)
    let private finish path scope = Event.At (path, BorrowEvent.Finish scope)
    let private finishResult path grant = Event.At (path, BorrowEvent.FinishResult grant)
    let private reborrow path scope access = issue path (Request.Reborrow (scope, access))
    let private result path delivery grant = issue path (Request.ReturnResult (delivery, grant))
    let private child = Branch.Child
    let private older = Branch.OlderReader

    // accepted runs Borrow.advance and expects Some nextState. refused expects
    // None. Each accepted transition also checks the claims and tree validity
    // from Borrow.Trace.preserves, claim_within, and writer_is_only_claim.
    let private accepted context authority state event =
        let next = advance context authority state event |> expect "Borrow event should advance."
        let active = claims authority.Access authority.Place next.Borrows
        require "Every installed edge must remain valid." (valid context authority next.Borrows)
        require "Every active claim must stay in the authority tree."
            (active |> List.forall (fun (_, place) -> within authority.Place place))
        require "An active writer must have sole access." (List.length active = 1 || List.forall (fun (access, _) -> access = Access.Shared) active)
        next

    let private refused context authority state event =
        require "Borrow event must be refused." (advance context authority state event |> Option.isNone)

    let private receiptFinished grant state =
        progress grant.Invocation state = Finished

    // Rust with a ComBox owner.
    //     let mut writer = owner.as_com_mut();
    //     { let reader = writer.as_com_ref(); let _ = reader.as_raw(); }
    //     let writer_again = writer.as_com_mut();
    // F# constraint (Lean Borrow.BorrowStep). While the nested reader is
    // live, a new writer and ending the outer writer both fail. Finish
    // the reader at [child] to permit the next mutable reborrow there.
    let private reborrowScopes () =
        let authority = { Access = Access.Exclusive; Place = receiverRoot; Mode = local }
        let advance = accepted empty authority
        let writer = advance start (reborrow [] Scope.Ordinary Access.Exclusive)
        let reading = advance writer (reborrow [child] Scope.Ordinary Access.Shared)
        require "A writer's shared reborrow leaves only readers."
            (claims authority.Access authority.Place reading.Borrows = [(Access.Shared, receiverRoot); (Access.Shared, receiverRoot)])
        refused empty authority reading (reborrow [child] Scope.Ordinary Access.Exclusive)
        refused empty authority reading (finish [] Scope.Ordinary)
        let writing = advance (advance reading (finish [child] Scope.Ordinary))
                            (reborrow [child] Scope.Ordinary Access.Exclusive)
        require "The nested writer becomes the only active claim."
            (claims authority.Access authority.Place writing.Borrows = [(Access.Exclusive, receiverRoot)])
        refused empty authority writer (reborrow [child] Scope.Worker Access.Exclusive)

        let syncOnly = { authority with Mode = sync }
        accepted empty syncOnly start (reborrow [] Scope.Worker Access.Shared) |> ignore
        refused empty { authority with Mode = send } start (reborrow [] Scope.Worker Access.Shared)
        refused empty authority start (issue [] (Request.SelectFacet (Access.Exclusive, shared)))

    // Rust in exclusive_com.rs (Container::child_read takes &mut self).
    //     let read = rust_option(container.child_read()).unwrap();
    //     assert_eq!(read.value(), 57); // last use of the child borrow
    //     container.remove();
    // The proof/tests/fail/read_mutably_borrowed_source.rs probe places a
    // receiver access before the child's last use and gets E0502.
    // F# constraint (Lean Borrow.exclusive_source_suspends_source_access). The
    // grant's ReceiverAccess is Exclusive while Access is Shared. That
    // leaves one read claim on the child and no access to the receiver.
    let private receiverReservationAndOwner () =
        let grant = fieldGrant 1UL { DeclaringInterface = 1UL; Ordinal = 6UL } Access.Exclusive local Access.Shared shared
        let context = fixtures [(grant.Slot, declaration grant Delivery.Ordinary)] [(grant, Delivery.Ordinary)]
        let authority = { Access = Access.Exclusive; Place = receiverRoot; Mode = local }
        let issue = result [] Delivery.Ordinary grant
        let borrowed = accepted context authority start issue
        require "The read result of a mutable receiver still reserves the receiver." (borrowSourceAccess authority.Access borrowed.Borrows = None)
        require "The read result refers to the separately allocated child."
            (grant.ReceiverObject <> grant.BorrowSourceObject
             && claims authority.Access authority.Place borrowed.Borrows = [(Access.Shared, field)])
        refused context authority borrowed (reborrow [] Scope.Ordinary Access.Shared)

        // Rust compiler probe in interface_wrapper_type_checks.rs.
        //     let view = input.as_com_ref();
        //     parent.store(input); // E0505 while view is still used
        //     let _ = view.value();
        // F# constraint (Lean Boxed.owner_action_requires_idle). Transfer
        // and Destroy both fail on active. Finish the borrow to permit either.
        let owner = Boxed.start 1UL
        let apply = Boxed.advance context local receiverRoot
        let active = apply owner (Boxed.Action.Borrow issue) |> expect "The owner provides a borrow of its child."
        require "A live borrow prevents move or drop." (apply active Boxed.Action.Destroy = None && apply active (Boxed.Action.Transfer 1UL) = None)
        let idle = apply active (Boxed.Action.Borrow (finish [] Scope.Ordinary)) |> expect "Child borrow should end."
        let sameThread = apply idle (Boxed.Action.Transfer 1UL) |> expect "An idle Local box can move on its thread."
        let destroyed = apply sameThread Boxed.Action.Destroy |> expect "An idle box can drop."
        require "Destruction is terminal." (apply destroyed Boxed.Action.Destroy = None && apply destroyed (Boxed.Action.Borrow issue) = None)
        require "Cross-thread movement takes Send." (Boxed.advance context send receiverRoot idle (Boxed.Action.Transfer 2UL) = Some (Boxed.start 2UL))
        require "Sync alone supplies no owner transfer." (Boxed.advance context sync receiverRoot idle (Boxed.Action.Transfer 2UL) = None)

    // Rust in exclusive_com.rs (abi_container_transfer_and_removal_preserve_exclusive_ownership).
    //     let first = rust_option(container.child()).unwrap();
    //     let second = rust_option(container.child()).unwrap();
    //     assert!(first.same_object(second));
    //     let mut child = rust_option(container.child_mut().into_result().unwrap()).unwrap(); // after both reads
    // F# constraint (Lean Borrow.Tree and Borrow.BorrowStep). Two edges can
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
        require "Both child readers coexist with the borrow source's residual read."
            (claims authority.Access authority.Place readers.Borrows = [(Access.Shared, field); (Access.Shared, field); (Access.Shared, receiverRoot)])
        refused context authority readers (result [] Delivery.Ordinary writer)
        // Rust in local_shared_owner_borrows_two_interfaces_from_one_boxed_child.
        //     let shared = receiver.shared_child();
        //     let transfer = receiver.transfer_child();
        //     assert_eq!(shared.as_raw().object, transfer.as_raw().object);
        //     std::thread::scope(|scope| {
        //         assert_eq!(scope.spawn(move || shared.value()).join().unwrap(), 42);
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
    //     IGuardedCellAbi::with_child_mut(implementation.as_com_ref(), |borrow| {
    //         let mut borrow = rust_option(borrow).unwrap();
    //         std::thread::scope(|scope| {
    //             let mut borrow = borrow.as_com_mut();
    //             scope.spawn(move || borrow.set(84)).join().unwrap();
    //         });
    //         assert_eq!(borrow.value(), 84);
    //     }).into_result().unwrap();
    // F# constraint (Lean Borrow.Step and Borrow.writing_worker_checks_returned_permission).
    // The implementation's RefCell guard owns the selected field projection. The
    // path is guard -> field -> reborrow -> callback -> worker. The returned
    // facet has Send and no Sync, so the worker can write. Join it before
    // the callback returns, then end the reborrow and the field projection.
    let private independentGuard () =
        let guard = root 2UL
        let selected = descend guard [0UL]
        let sibling = descend guard [1UL]
        let initial = fieldGrant 5UL { DeclaringInterface = 2UL; Ordinal = 9UL } Access.Shared local Access.Exclusive send
        let grant = { initial with BorrowSource = selected; BorrowSourceMode = local; Guard = guard }
        let other = { grant with Invocation = 6UL; BorrowSource = sibling; BorrowSourceObject = 12n; Pair = pair 12n grant.Pair.TableWord }
        let replacement = { other with Invocation = 7UL; BorrowSource = selected }
        let relay =
            { grant with Invocation = 8UL; Slot = { grant.Slot with Ordinal = 10UL }
                         Receiver = guard; ReceiverMode = local; ReceiverAccess = Access.Exclusive }
        let external =
            { grant with Invocation = 9UL; Slot = { grant.Slot with Ordinal = 11UL } }
        let context = fixtures
                            [(grant.Slot, { declaration grant Delivery.Callback with Returns = Wire.Fallible })
                             (relay.Slot, declaration relay Delivery.Ordinary)
                             (external.Slot, declaration external Delivery.Ordinary)]
                            [(grant, Delivery.Callback); (other, Delivery.Callback); (replacement, Delivery.Callback)
                             (relay, Delivery.Ordinary); (external, Delivery.Ordinary)]
        let authority = { Access = Access.Exclusive; Place = guard; Mode = local }
        let advance = accepted context authority
        let project value = advance start (issue [] (Request.ProjectGuard value))
        let projected = project grant
        let narrowed = advance projected (reborrow [child] Scope.Ordinary Access.Exclusive)
        let entering = result [child; child] Delivery.Callback grant
        let inCallback = advance narrowed entering
        let workerPath = [child; child; child]
        let running = advance inCallback (reborrow workerPath Scope.Worker Access.Exclusive)
        refused context authority running (finishResult [child; child] grant)
        refused context authority running (finish [child] Scope.Ordinary)
        refused context authority running (finish [] Scope.Ordinary)
        refused context authority inCallback (reborrow workerPath Scope.Worker Access.Shared)
        let joined = advance running (finish workerPath Scope.Worker)
        let callbackFinished = advance joined (finishResult [child; child] grant)
        let idle = advance (advance callbackFinished (finish [child] Scope.Ordinary)) (finish [] Scope.Ordinary)
        require "Joined worker and guard complete the call." (idle.Borrows = Tree.Idle && receiptFinished grant idle)

        refused context authority (project other) (result [child] Delivery.Callback grant)
        refused context authority (project replacement) (result [child] Delivery.Callback grant)
        refused context { authority with Place = sibling } start (result [] Delivery.Callback grant)

        let carriedThroughResult = advance start (result [] Delivery.Ordinary relay)
        advance carriedThroughResult (result [child] Delivery.Callback grant) |> ignore

    // Rust in exclusive_com.rs (local_receiver_returns_a_borrow_of_an_independently_owned_facet).
    // In ISameAllocationBorrowAbi::with_shared_view's callback:
    //     let raw_borrow = borrow.as_raw();
    //     assert_eq!(raw_borrow, exact_shared);
    //     assert_eq!(raw_borrow.object, raw_local.object);
    //     assert_ne!(raw_borrow.vtable.cast::<c_void>(), raw_local.vtable.cast::<c_void>());
    // F# constraint (Lean Borrow.BorrowOrigin and Borrow.Step.enter_matches_grant).
    // Receiver and BorrowSource share an allocation address. Their RootId values
    // differ because the retained guard supplies the borrow. The callback
    // records the invocation and exact table, which must match at entry.
    let private callbackLedger () =
        let guard = root 3UL
        let baseSlot = { DeclaringInterface = 6UL; Ordinal = 0UL }
        let initial = fieldGrant 10UL baseSlot Access.Shared local Access.Shared shared
        let grant =
            { initial with BorrowSource = guard; BorrowSourceObject = initial.ReceiverObject
                           Pair = pair initial.ReceiverObject 41n; Guard = guard }
        let retry = { grant with Invocation = 11UL }
        let localFacet = { grant with Invocation = 12UL; Slot = { baseSlot with Ordinal = 1UL }
                                      Identity = identity 6 1uy; Pair = pair grant.BorrowSourceObject 44n; Mode = local }
        let fixtures = fixtures
                            [(baseSlot, declaration grant Delivery.Callback)
                             (localFacet.Slot, declaration localFacet Delivery.Callback)]
                            [(grant, Delivery.Callback); (retry, Delivery.Callback); (localFacet, Delivery.Callback)]
        let otherIdentity = identity 7 0uy
        let staleIdentity = identity 6 7uy
        let context =
            { fixtures with IdentityAt = function 42n -> Some otherIdentity | 43n -> Some staleIdentity | table -> fixtures.IdentityAt table }
        let authority = { Access = Access.Shared; Place = guard; Mode = shared }
        let advance = accepted context authority
        let entry = result [] Delivery.Callback grant
        let inCallback = advance start entry
        refused context authority inCallback entry
        refused context authority inCallback (finishResult [] retry)
        let finished = advance inCallback (finishResult [] grant)
        refused context authority finished entry
        refused context authority start (result [] Delivery.Callback { grant with Invocation = 13UL })
        let finishedTwice = advance (advance finished (result [] Delivery.Callback retry)) (finishResult [] retry)
        require "A later invocation has its own first delivery."
            (receiptFinished grant finishedTwice && receiptFinished retry finishedTwice)

        let wrongAccess = { authority with Access = Access.Exclusive }
        let sharedPath = accepted context wrongAccess start (reborrow [] Scope.Ordinary Access.Shared)
        refused context wrongAccess sharedPath (result [child] Delivery.Callback grant)
        refused context { Access = Access.Shared; Place = receiverRoot; Mode = local } start entry
        let unrelatedSlot = { baseSlot with DeclaringInterface = 7UL }
        let forgedSlot = { grant with Slot = unrelatedSlot }
        let generous =
            { context with Granted = fun _ _ -> true
                           Slots = fun slot -> if slot = unrelatedSlot then Some (declaration grant Delivery.Callback) else context.Slots slot }
        refused generous authority start (result [] Delivery.Callback forgedSlot)
        for table in [42n; 43n] do
            refused generous authority start (result [] Delivery.Callback { grant with Pair = pair grant.BorrowSourceObject table })
        refused generous authority start (result [] Delivery.Callback { grant with Identity = otherIdentity; Pair = pair grant.BorrowSourceObject 42n })
        refused generous authority start (result [] Delivery.Callback { grant with Pair = pair 12n grant.Pair.TableWord })

        // An optional absent delivery consumes first-entry authority without opening a borrow.
        let absent = advance start (Event.Absence (grant.Invocation, baseSlot))
        require "An absent first delivery opens no borrow."
            (absent.Borrows = Tree.Idle && receiptFinished grant absent)
        refused context authority absent entry
        refused context authority start (Event.Absence (grant.Invocation, unrelatedSlot))
        refused context authority inCallback (Event.Absence (grant.Invocation, baseSlot))

        // A Shared guard can first select a Local view, then keep that mode
        // through the scoped callback. The worker cannot inherit the guard's Sync.
        refused context authority start (result [] Delivery.Callback localFacet)
        let selected = advance start (issue [] (Request.SelectFacet (Access.Shared, local)))
        let inLocalCallback = advance selected (result [child] Delivery.Callback localFacet)
        refused context authority inLocalCallback (reborrow [child; child] Scope.Worker Access.Shared)
        refused context authority inLocalCallback (finish [] Scope.Ordinary)
        let localFinished = advance inLocalCallback (finishResult [child] localFacet)
        require "The selected view can end after its callback returns."
            ((advance localFinished (finish [] Scope.Ordinary)).Borrows = Tree.Idle)

    // Rust in exclusive_com.rs (derived_mutable_borrow_uses_inherited_ordinary_and_scoped_results).
    //     let read = rust_option(derived.child_read()).unwrap();
    //     std::thread::scope(|scope| scope.spawn(move || assert_eq!(read.value(), 42)).join().unwrap());
    //     derived.reset();
    //     IExclusiveChildAbi::with_child_visit(derived.as_com_mut(), |child| {
    //         let mut child = rust_option(child).unwrap();
    //         std::thread::scope(|scope| scope.spawn(move || child.set(73)).join().unwrap())
    //     });
    //     assert_eq!(rust_option(derived.child_read()).unwrap().value(), 73);
    // F# constraint (Lean BorrowExamples.lean). Both grants use slots from
    // the base interface and reserve the derived receiver. Its next use
    // waits for the worker and result borrow to finish.
    let private inheritedBorrows () =
        let baseSlot = { DeclaringInterface = 5UL; Ordinal = 0UL }
        let read = fieldGrant 14UL baseSlot Access.Exclusive local Access.Shared shared
        let callbackGrant = fieldGrant 15UL { baseSlot with Ordinal = 1UL } Access.Exclusive local Access.Exclusive shared
        let context = fixtures
                            [(read.Slot, declaration read Delivery.Ordinary); (callbackGrant.Slot, declaration callbackGrant Delivery.Callback)]
                            [(read, Delivery.Ordinary); (callbackGrant, Delivery.Callback)]
        let authority = { Access = Access.Exclusive; Place = receiverRoot; Mode = local }
        let advance = accepted context authority
        let reading = advance start (result [] Delivery.Ordinary read)
        let runningReader = advance reading (reborrow [child] Scope.Worker Access.Shared)
        refused context authority runningReader (finish [] Scope.Ordinary)
        let readFinished = advance (advance runningReader (finish [child] Scope.Worker)) (finish [] Scope.Ordinary)
        let running = advance readFinished (result [] Delivery.Callback callbackGrant)
        let runningWriter = advance running (reborrow [child] Scope.Worker Access.Exclusive)
        refused context authority runningWriter (finishResult [] callbackGrant)
        require "An inherited call keeps the exclusive receiver reserved."
            (borrowSourceAccess authority.Access runningWriter.Borrows = None)
        let joined = advance runningWriter (finish [child] Scope.Worker)
        let finished = advance joined (finishResult [] callbackGrant)
        require "Ordinary and callback results release the same receiver after their workers join."
            (finished.Borrows = Tree.Idle && receiptFinished callbackGrant finished)

    // The C control takes an exclusive receiver for each access call. Read and
    // Edit select distinct grants. Only Own transfers a shared credit.
    let private nativeAccess () =
        let method = { DeclaringInterface = 21UL; Ordinal = 6UL }
        let value = identity 22 31uy
        let actions = identity 21 19uy
        let cases = Wire.Tagged [ Wire.BorrowCase (Access.Shared, local, value)
                                  Wire.BorrowCase (Access.Exclusive, local, actions)
                                  Wire.SharedOwner value ]
        let slot = { ReceiverAccess = Access.Exclusive; Delivery = Delivery.Ordinary
                     Returns = Wire.Fallible; Cases = cases }
        let read =
            { fieldGrant 40UL method Access.Exclusive local Access.Shared local with
                Tag = Some 0L; Identity = value; Pair = pair 11n 71n }
        let edit =
            { fieldGrant 42UL method Access.Exclusive local Access.Exclusive local with
                Tag = Some 1L; Identity = actions; Pair = pair 12n 72n
                BorrowSource = descend receiverRoot [1UL]; BorrowSourceObject = 12n }
        let context =
            { fixtures [(method, slot)] [read, Delivery.Ordinary; edit, Delivery.Ordinary] with
                InvokedSlot = fun id -> if List.contains id [40UL; 41UL; 42UL] then Some method else None }
        let decode id tag readPair =
            let declared = context.InvokedSlot id |> Option.bind context.Slots |> expect "missing access slot"
            Wire.completeMethodResult 0L
                (fun () -> Wire.completeCase (direction declared.Delivery) declared.Cases (Some tag) context.IdentityAt readPair)
                (fun () -> failwith "read inactive error payload")
        let receiver = { Access = Access.Exclusive; Place = receiverRoot; Mode = local }
        let advance = accepted context receiver
        let borrow state grant =
            require "wire case and installed borrow agree on access and pair"
                (decode grant.Invocation grant.Tag.Value (fun () -> Wire.toRaw grant.Pair) =
                    Wire.Accepted (Some (Wire.Borrowed (grant.Access, grant.Pair))))
            let live = advance state (result [] Delivery.Ordinary grant)
            require "the result suspends the exclusive receiver"
                (borrowSourceAccess receiver.Access live.Borrows = None)
            advance live (finish [] Scope.Ordinary)
        let afterRead = borrow start read
        let before = Map.ofList [(11n, Shared.initial)]
        let _, cloned = SharedCustody.clone 2I read.Pair before |> expect "clone source for Own"
        let owner =
            match decode 41UL 2L (fun () -> Wire.toRaw read.Pair) with
            | Wire.Accepted (Some (Wire.Owned (Wire.Shared pair))) -> pair
            | other -> failwithf "expected shared transfer, received %A" other
        let call : SharedCustody.TypedSharedCall =
            { Result = Wire.Value (SharedCustody.RequiredShared (fun () -> owner))
              Transfers = fun pair _ -> pair = read.Pair
              Prefixes = [] }
        let publish phase = SharedCustody.settleTyped 2I ((=) 11n) call phase cloned
        require "Own publishes the cloned pair once without a retain"
            (publish SharedCustody.InFlight = Some (SharedCustody.Publication ((read.Pair, []), cloned))
             && publish SharedCustody.Published = None && cloned[11n].Strong = 2I)
        let released =
            SharedCustody.stepAt 2I owner.ObjectWord (Shared.Ordinary Shared.ReleaseStrong) cloned
            |> expect "release received owner"
        require "one owner remains before Edit" (released.After = before)
        require "Edit uses the same slot and receiver after Own" ((borrow afterRead edit).Borrows = Tree.Idle)
        let wrong = { edit with Tag = Some 0L }
        let permissive = { context with Granted = fun _ _ -> true }
        refused permissive receiver start (result [] Delivery.Ordinary wrong)
        for tag in [-1L; 3L; Int64.MaxValue] do
            require "an invalid ordinal reads no payload"
                (decode 41UL tag (fun () -> failwith "invalid tag read pair") = Wire.Rejected (Wire.InvalidTag, None))
        let stale = pair read.Pair.ObjectWord edit.Pair.TableWord
        require "a complete transfer rejected for identity still owes its original credit"
            (decode 41UL 2L (fun () -> Wire.toRaw stale) =
                Wire.Rejected (Wire.WrongIdentity, Some (Wire.Shared stale)))
        require "scoped and input enums exclude shared ownership even on Read"
            (Wire.select Wire.Input cases (Some 0L) = None && Wire.select Wire.Callback cases (Some 0L) = None)

    // Rust in exclusive_com.rs (moved_inputs_support_receiver_and_scoped_borrows).
    // The callback unwraps a present ComOption and reads 42 before the input drops.
    // F# constraint (Lean BorrowExamples.implementation_local_borrow_ends_before_moved_input_drops).
    // The call owns the moved box. Its local authority root provides to the
    // callback. Destroy can succeed only after the callback borrow ends.
    let private movedInputBorrow () =
        let implementationBox = root 4UL
        let slot = { DeclaringInterface = 1UL; Ordinal = 7UL }
        let initial = fieldGrant 16UL slot Access.Shared local Access.Shared shared
        let grant =
            { initial with BorrowSource = implementationBox; Guard = implementationBox; BorrowSourceAccess = Access.Exclusive }
        let context = fixtures [(slot, declaration grant Delivery.Callback)] [(grant, Delivery.Callback)]
        let apply = Boxed.advance context shared implementationBox
        let entering = Boxed.Action.Borrow (result [] Delivery.Callback grant)
        let active = apply (Boxed.start 2UL) entering |> expect "The implementation-owned input is borrowed through its own tree."
        require "The implementation-local input must survive the callback." (apply active Boxed.Action.Destroy = None)
        let finished = apply active (Boxed.Action.Borrow (finishResult [] grant)) |> expect "The implementation callback returns."
        require "The implementation can drop after callback return." (apply finished Boxed.Action.Destroy = Some Boxed.State.Destroyed)

    let private liveCallDependencies () =
        let owner key access : BorrowCall.Edge =
            { Key = key; View = { Place = root key; Object = nativeint key + 10n; Mode = shared; Access = access }
              Origin = BorrowCall.Owner; Depends = [] }
        let baseFrame : BorrowCall.Frame =
            { Edges = [owner 0UL Access.Exclusive; owner 1UL Access.Exclusive; owner 2UL Access.Shared]
                      |> List.map (fun edge -> edge.Key, edge) |> Map.ofList
              Next = 3UL; Issued = Set.empty; Delivered = Set.empty }
        let withReservations accesses =
            accesses |> List.mapi (fun index access ->
                let edge = owner (3UL + uint64 index) Access.Shared
                { edge with Origin = BorrowCall.Reborrow Scope.Ordinary; Depends = [(0UL, access)] })
            |> List.fold (fun (frame: BorrowCall.Frame) edge -> { frame with Edges = Map.add edge.Key edge frame.Edges }) baseFrame
            |> fun frame -> { frame with Next = 3UL + uint64 (List.length accesses) }
        let canBorrow access frame =
            BorrowCall.reborrow 0UL Scope.Ordinary access frame |> Option.isSome
        let lifetimeOnly = withReservations [None]
        require "a lifetime-only edge blocks finish without spending source access"
            (canBorrow Access.Exclusive lifetimeOnly && BorrowCall.finish 0UL BorrowCall.Owner lifetimeOnly = None)
        let sharedSiblings = withReservations [Some Access.Shared; Some Access.Shared]
        require "shared siblings preserve only shared access"
            (BorrowCall.validReservations sharedSiblings && canBorrow Access.Shared sharedSiblings
             && not (canBorrow Access.Exclusive sharedSiblings))
        let soleWriter = withReservations [Some Access.Exclusive]
        require "a sole writer suspends all access but is a lawful reservation"
            (BorrowCall.validReservations soleWriter && not (canBorrow Access.Shared soleWriter)
             && not (canBorrow Access.Exclusive soleWriter))
        for reservations in [[Access.Shared; Access.Exclusive]; [Access.Exclusive; Access.Shared]; [Access.Exclusive; Access.Exclusive]] do
            let frame = reservations |> List.map Some |> withReservations
            require "any malformed writer combination suspends all access in either order"
                (not (BorrowCall.validReservations frame)
                 && not (canBorrow Access.Shared frame) && not (canBorrow Access.Exclusive frame))
        let make invocation receiver borrowSource receiverAccess taken returned (target: BorrowCall.View) delivery (frame: BorrowCall.Frame) =
            let slot = { DeclaringInterface = 4UL; Ordinal = invocation }
            let recv = frame.Edges[receiver].View
            let source = frame.Edges[borrowSource].View
            let grant =
                { (fieldGrant invocation slot receiverAccess recv.Mode returned target.Mode) with
                    Receiver = recv.Place; ReceiverObject = recv.Object; BorrowSource = target.Place; BorrowSourceObject = target.Object
                    BorrowSourceMode = source.Mode; BorrowSourceAccess = source.Access; Guard = source.Place
                    Identity = identity 4 9uy; Pair = pair target.Object 42n
                    Tag = if delivery = Delivery.Callback then Some 1L else None }
            let selected: BorrowCall.Selection =
                { Receiver = receiver; BorrowSource = borrowSource; Taken = taken; Grant = grant; Delivery = delivery; Arguments = [] }
            let context: BorrowCall.Context =
                { Results = fixtures [(slot, declaration grant delivery)] [(grant, delivery)]
                  Parameters = fun _ -> []
                  Selected = fun id -> if id = invocation then Some selected else None
                  FieldAt = fun _ _ -> Some target.Object }
            context, selected
        let openCall (ctx, selected: BorrowCall.Selection) frame =
            let call, reserved = BorrowCall.beginCall ctx selected.Grant.Invocation frame |> Option.get
            let delivered = BorrowCall.deliver ctx call reserved |> Option.get
            require "call entry and delivery preserve direct reservation validity"
                (BorrowCall.validReservations reserved && BorrowCall.validReservations delivered)
            call, delivered
        let present body = BorrowCall.Present ([], body, [])
        let absence = BorrowCall.Absence ([], [], [])
        let readView key =
            [BorrowCall.BorrowFrom (key, Scope.Ordinary, Access.Shared); BorrowCall.EndReborrow (key + 1UL, Scope.Ordinary)]
        let staticSource = baseFrame.Edges[1UL].View
        let ordinary, active =
            openCall (make 0UL 0UL 1UL Access.Exclusive Access.Shared Access.Shared staticSource Delivery.Ordinary baseFrame) baseFrame
        require "static borrow source and mutable receiver are reserved while the unrelated owner can move"
            (BorrowCall.finish 0UL BorrowCall.Owner active = None && BorrowCall.finish 1UL BorrowCall.Owner active = None
             && Option.isSome (BorrowCall.finish 2UL BorrowCall.Owner active))
        let independent, borrowed = make 9UL 0UL 1UL Access.Exclusive Access.Shared Access.Shared staticSource Delivery.Callback baseFrame
        let call, reserved = BorrowCall.beginCall independent borrowed.Grant.Invocation baseFrame |> Option.get
        let borrowReceiver = BorrowCall.reborrowFor (Some borrowed.Grant.Invocation) call.Reservation
        let busy = borrowReceiver Scope.Worker Access.Exclusive reserved |> Option.get
        let withResult = BorrowCall.deliver independent call busy |> Option.get
        let joined = BorrowCall.finish 4UL (BorrowCall.ImplementationBorrow (borrowed.Grant.Invocation, Scope.Worker)) withResult |> Option.get
        require "a result from an independent borrow source keeps the receiver reserved without changing its access"
            (borrowReceiver Scope.Ordinary Access.Shared withResult = None
             && borrowReceiver Scope.Ordinary Access.Exclusive withResult = None
             && BorrowCall.returnFrom call joined = None
             && Option.isSome (borrowReceiver Scope.Ordinary Access.Shared joined))
        require "the caller cannot reborrow an implementation's private receiver reservation"
            (BorrowCall.reborrow call.Reservation Scope.Ordinary Access.Shared joined = None)
        let worker = BorrowCall.reborrow 4UL Scope.Worker Access.Shared active |> Option.get
        let result = BorrowCall.Result (ordinary.Selection.Grant, Delivery.Ordinary, None)
        require "the result cannot end before its joined worker" (BorrowCall.finish 4UL result worker = None)
        let released = worker |> BorrowCall.finish 5UL (BorrowCall.Reborrow Scope.Worker) |> Option.bind (BorrowCall.finish 4UL result)
                       |> Option.bind (BorrowCall.returnFrom ordinary) |> Option.get
        require "ordinary last use releases its mutable receiver and preserves valid reservations"
            (BorrowCall.validReservations released && Option.isSome (BorrowCall.finish 0UL BorrowCall.Owner released))

        let child = { baseFrame.Edges[0UL].View with Place = descend (root 0UL) [0UL]; Object = 51n }
        let _, carrying = openCall (make 1UL 0UL 0UL Access.Exclusive Access.Exclusive Access.Exclusive child Delivery.Ordinary baseFrame) baseFrame
        let relay id borrowSource (f: BorrowCall.Frame) =
            let ctx, s = make id 2UL borrowSource Access.Shared Access.Exclusive Access.Exclusive f.Edges[borrowSource].View Delivery.Callback f
            let s = { s with Arguments = [Some borrowSource] }
            openCall ({ ctx with Parameters = fun _ -> [{ Access = Access.Exclusive; Optional = false }]
                                 Selected = fun invocation -> if invocation = id then Some s else None }, s) f
        let first, nested = relay 2UL 4UL carrying
        let second, deeper = relay 3UL 7UL nested
        let joinedSource = BorrowCall.reborrow 10UL Scope.Worker Access.Exclusive deeper |> Option.get
        let _, deepest = relay 4UL 11UL joinedSource
        require "relays through ordinary child, callback, and worker keep the same selected object"
            (deepest.Edges[14UL].View.Object = child.Object && BorrowCall.returnFrom first deepest = None
             && BorrowCall.returnFrom second deepest = None)

        let readers = BorrowCall.reborrow 1UL Scope.Worker Access.Shared baseFrame |> Option.get
        let field = { staticSource with Place = descend staticSource.Place [0UL]; Object = 42n; Access = Access.Shared }
        let ctx, select = make 5UL 0UL 1UL Access.Shared Access.Shared Access.Shared field Delivery.Callback readers
        let call, reserved = BorrowCall.beginCall ctx 5UL readers |> Option.get
        let projected = BorrowCall.deliver ctx call reserved |> Option.get
        let normal = BorrowCall.scopedReturn ctx call 1 (present []) reserved |> Option.get
        let spawn = BorrowCall.BorrowFrom (5UL, Scope.Worker, Access.Shared)
        let join = BorrowCall.EndReborrow (6UL, Scope.Worker)
        require "a result's worker must join before the branded return completes"
            (BorrowCall.scopedReturn ctx call 1 (present [spawn]) reserved = None
             && Option.isSome (BorrowCall.scopedReturn ctx call 1 (present [spawn; join]) reserved))
        let unknownContract = { ctx with Results = Borrow.empty }
        let otherSlot = { ctx with Results = { ctx.Results with InvokedSlot = fun _ -> Some { select.Grant.Slot with Ordinal = 99UL } } }
        let otherDecl = { declaration select.Grant select.Delivery with Cases = Wire.Direct (borrowCase select.Grant) }
        let different = { ctx with Results = { ctx.Results with Slots = fun _ -> Some otherDecl } }
        require "the declaring slot, invocation and selected case must agree"
            ([unknownContract; otherSlot; different] |> List.forall (fun candidate ->
                BorrowCall.beginCall candidate select.Grant.Invocation readers |> Option.isNone))

        // Inherited IVisit.visit delivers a required token or a declared error.
        let requiredGrant =
            { select.Grant with Tag = None; Slot = { DeclaringInterface = 7UL; Ordinal = 0UL }
                                BorrowSource = descend (root 0UL) [0UL]; BorrowSourceAccess = Access.Shared }
        let required = { select with Grant = requiredGrant; BorrowSource = 0UL }
        let requiredSlot = { declaration required.Grant Delivery.Callback with Returns = Wire.Fallible }
        let requiredContext =
            { ctx with Results = fixtures [(required.Grant.Slot, requiredSlot)] [(required.Grant, Delivery.Callback)]
                       Selected = fun _ -> Some required }
        let visit status delivery = BorrowCall.runCall requiredContext required.Grant.Invocation status delivery readers
        let plainDirect = { requiredContext with Results = { requiredContext.Results with Slots = fun _ -> Some { requiredSlot with Returns = Wire.Plain } } }
        require "a direct scoped borrow needs the outer status result"
            (BorrowCall.beginCall plainDirect requiredGrant.Invocation readers = None)
        require "a required callback runs the user with the borrow and cannot deliver absence"
            ((visit 0 (present [spawn; join]) |> Option.exists (fun (_, events, after) ->
                events = [Wire.Value (Some required.Grant.Pair)] && List.forall BorrowCall.runsUser events && after.Edges = readers.Edges))
             && visit 0 absence = None)
        for code in [0; 7; -11] do
            let rejection = BorrowCall.Application (code, [], [])
            require "a declared error reaches the ABI callback once and skips the user"
                ((visit 0 rejection |> Option.exists (fun (status, events, after) ->
                    status = 0 && events = [Wire.DeclaredError code] && not (List.exists BorrowCall.runsUser events)
                    && after.Delivered.IsEmpty && after.Edges = readers.Edges))
                 && visit -7 rejection = None
                 && BorrowCall.scopedReturn ctx call 0 rejection reserved = None)
        let noPair = { ctx with Results = { ctx.Results with Granted = (fun _ _ -> false); IdentityAt = fun _ -> None } }
        require "absence requires neither a live implementation source nor readable result metadata"
            (Option.isSome (BorrowCall.runCall noPair select.Grant.Invocation 1 absence readers)
             && BorrowCall.runCall unknownContract select.Grant.Invocation 1 absence readers = None)
        let refused = BorrowCall.Refusal []
        require "trusted scoped success records one delivery including absence; refusal records none"
            (BorrowCall.complete call normal |> Option.exists (fun (status, events, _) -> status = 1 && events = [Wire.Value (Some select.Grant.Pair)])
             && (BorrowCall.scopedReturn ctx call 1 absence reserved |> Option.bind (BorrowCall.complete call)
                 |> Option.exists (fun (_, events, _) -> events = [Wire.Value None] && List.forall BorrowCall.runsUser events))
             && (BorrowCall.scopedReturn ctx call -7 refused reserved |> Option.bind (BorrowCall.complete call)
                 |> Option.exists (fun (status, events, _) -> status = -7 && events = [])))
        require "no success by omission, no delivery followed by refusal, no substituted completion"
            (BorrowCall.scopedReturn ctx call 1 refused reserved = None && BorrowCall.scopedReturn ctx call -7 refused projected = None
             && BorrowCall.complete ordinary normal = None)
        let changed = { ctx with FieldAt = fun _ _ -> Some 43n }
        let writer = { select with Taken = Access.Exclusive }
        let writerContext = { ctx with Selected = fun _ -> Some writer }
        let writerCall, writerReserved = BorrowCall.beginCall writerContext writer.Grant.Invocation readers |> Option.get
        require "only a shared projection of the actual object may overlap a whole-guard reader"
            (projected.Edges[5UL].View.Object = 42n && BorrowCall.deliver changed call reserved = None
             && BorrowCall.deliver writerContext writerCall writerReserved = None
             && BorrowCall.deliver ctx call projected = None)

        let sibling key address : BorrowCall.Edge =
            { (owner key Access.Shared) with
                View = { field with Place = descend (root 0UL) [key]; Object = address }
                Origin = BorrowCall.Reborrow Scope.Ordinary; Depends = [(0UL, Some Access.Shared)] }
        let siblings = { baseFrame with Edges = baseFrame.Edges |> Map.add 1UL (sibling 1UL 51n) |> Map.add 2UL (sibling 2UL 42n) }
        let ctx, s = make 6UL 1UL 2UL Access.Shared Access.Shared Access.Shared siblings.Edges[2UL].View Delivery.Callback siblings
        // with_relay_read(receiver, borrow source, callback) passes the second field as an argument.
        let s = { s with Arguments = [Some 2UL] }
        let ctx = { ctx with Selected = fun _ -> Some s
                             Parameters = fun _ -> [{ Access = Access.Shared; Optional = false }] }
        let call, visiting = openCall (ctx, s) siblings
        require "siblings preserve the signed pair and both stable dependencies"
            (visiting.Edges[5UL].Origin = BorrowCall.Result (call.Selection.Grant, Delivery.Callback, None)
             && call.Selection.Grant.Pair = pair 42n 42n && BorrowCall.finish 2UL (BorrowCall.Reborrow Scope.Ordinary) visiting = None)


        // Rust: with_inspect_container(receiver, input.as_com_mut(), |container| {
        //     let child = rust_option(container.child()).unwrap(); child.value()
        // }). The callback result and ordinary child have different addresses and
        // interface tables. beginCall reborrows input even though neither result uses it.
        let container = { baseFrame.Edges[0UL].View with Place = descend (root 0UL) [0UL]; Object = 84n; Access = Access.Shared }
        let _, outer = make 20UL 0UL 0UL Access.Shared Access.Shared Access.Shared container Delivery.Callback baseFrame
        let outer =
            { outer with Arguments = [Some 1UL]
                         Grant = { outer.Grant with BorrowSourceAccess = Access.Shared; Slot = { DeclaringInterface = 2UL; Ordinal = 20UL } } }
        let mutableInput : BorrowCall.Parameter = { Access = Access.Exclusive; Optional = false }
        let sharedInput = { mutableInput with Access = Access.Shared }
        let withOuter selections =
            let grants = selections |> List.map (fun (s: BorrowCall.Selection) -> s.Grant, s.Delivery)
            { Results = fixtures (grants |> List.map (fun (g, d) -> g.Slot, declaration g d)) grants
              Selected = fun invocation -> selections |> List.tryFind (fun s -> s.Grant.Invocation = invocation)
              Parameters = fun slot -> if slot = outer.Grant.Slot then [mutableInput] else []
              FieldAt = fun source place ->
                  if source.View.Place = root 0UL && place = container.Place then Some 84n
                  elif source.View.Place = container.Place && place = descend container.Place [0UL] then Some 42n
                  else None } : BorrowCall.Context
        let _, during = openCall (withOuter [outer], outer) baseFrame
        let _, unrelated = make 27UL 2UL 2UL Access.Shared Access.Shared Access.Shared baseFrame.Edges[2UL].View Delivery.Callback baseFrame
        let fallible slot (ctx: BorrowCall.Context) =
            let slots candidate =
                ctx.Results.Slots candidate
                |> Option.map (fun declared -> if candidate = slot then { declared with Returns = Wire.Fallible } else declared)
            { ctx with Results = { ctx.Results with Slots = slots } }
        let refuseInsideCallback steps =
            let outcome = present [BorrowCall.Nested (27UL, -11, BorrowCall.Refusal steps)]
            BorrowCall.runCall (withOuter [outer; unrelated] |> fallible unrelated.Grant.Slot) 20UL 0 outcome baseFrame
        // A caller can use container in its callback. An unrelated method that
        // receives no such argument cannot read that caller's variable.
        require "an unrelated implementation may refuse inside the outer callback"
            (refuseInsideCallback [] |> Option.isSome)
        require "the caller's callback borrow remains private even on inner refusal"
            (refuseInsideCallback [BorrowCall.BorrowFrom (5UL, Scope.Worker, Access.Shared); BorrowCall.EndReborrow (7UL, Scope.Worker)] = None)
        let child = { container with Place = descend container.Place [0UL]; Object = 42n }
        let _, inner = make 21UL 5UL 5UL Access.Shared Access.Shared Access.Shared child Delivery.Ordinary during
        let inner = { inner with Grant = { inner.Grant with Identity = identity 5 10uy; Pair = pair 42n 43n; Tag = Some 1L } }
        let ctx = withOuter [outer; inner]
        let run events = BorrowCall.runCall ctx 20UL 0 (present events) baseFrame
        let getter = BorrowCall.OrdinaryPresent 21UL
        let read = BorrowCall.BorrowFrom (7UL, Scope.Worker, Access.Shared)
        let join = BorrowCall.EndReborrow (8UL, Scope.Worker)
        let lastUse = BorrowCall.EndOrdinary 7UL
        require "ordinary getter returns to the callback; child is usable until its last use and cannot escape"
            (run [getter; read; join; lastUse] |> Option.exists (fun (_, _, f) -> BorrowCall.reborrow 1UL Scope.Ordinary Access.Exclusive f |> Option.isSome))
        require "outstanding ordinary child or worker prevents outer callback return"
            (run [getter] = None && run [getter; read; lastUse] = None)
        let secondChild =
            { inner with Grant = { inner.Grant with Invocation = 24UL } }
        let repeated = withOuter [outer; inner; secondChild] |> fallible inner.Grant.Slot
        let observe events = BorrowCall.runCall repeated 20UL 0 (present events) baseFrame
        let firstCall, _ = BorrowCall.beginCall repeated 21UL during |> Option.get
        let secondCall, _ = BorrowCall.beginCall repeated 24UL during |> Option.get
        let failure = Wire.DeclaredError -7
        require "only a fallible getter returns a recoverable error and releases its reservation"
            (inner.Grant.Slot = secondChild.Grant.Slot
             && BorrowCall.admitsEmpty repeated firstCall failure
             && not (BorrowCall.admitsEmpty ctx firstCall failure)
             && BorrowCall.admitsEmpty repeated secondCall failure
             && (observe [BorrowCall.OrdinaryEmpty (24UL, failure); BorrowCall.OrdinaryEmpty (21UL, failure)]
                 |> Option.exists (fun (_, _, after) ->
                    after.Edges = baseFrame.Edges && after.Issued = Set.ofList [20UL; 21UL; 24UL]))
             && (observe [BorrowCall.OrdinaryEmpty (21UL, Wire.Value ())] |> Option.isSome))

        // A nested getter can obtain its own argument or an independent borrow source.
        // It cannot steal the outer call's private ComMut, even with an exact grant.
        let _, hidden = make 23UL 2UL 4UL Access.Shared Access.Shared Access.Shared during.Edges[4UL].View Delivery.Ordinary during
        let hiddenCtx = withOuter [outer; hidden]
        require "a signed grant does not borrow another invocation's private argument"
            (matchesGrant hiddenCtx.Results hidden.Grant hidden.Delivery
             && BorrowCall.runCall hiddenCtx 20UL 0 (present [BorrowCall.OrdinaryPresent 23UL; BorrowCall.EndOrdinary 7UL]) baseFrame = None)

        // Rust in exclusive_com.rs (scoped_implementation_delivers_an_ordinary_getter_result).
        // OrdinaryGetterRelay obtains the view in its implementation before the outer callback:
        //     let child = self.0.child();
        //     deliver(Ok(child))
        // Edge 5 borrows the implementation's container field. The getter reserves
        // that edge (6) and returns the exact child pair (7). The outer callback
        // reads its own delivered edge (8). The getter result ends at last use.
        let containerField = baseFrame.Edges[2UL].View
        let fieldChild = { containerField with Place = descend containerField.Place [0UL]; Object = 42n }
        let _, getter = make 26UL 2UL 2UL Access.Shared Access.Shared Access.Shared fieldChild Delivery.Ordinary baseFrame
        let getter = { getter with Receiver = 5UL; BorrowSource = 5UL; Grant = { getter.Grant with Tag = Some 1L; Pair = pair fieldChild.Object 43n } }
        let _, usingGetter = make 25UL 0UL 2UL Access.Shared Access.Shared Access.Shared fieldChild Delivery.Callback baseFrame
        let usingGetter =
            { usingGetter with Arguments = [Some 1UL]; BorrowSource = 7UL; Grant = { usingGetter.Grant with Pair = getter.Grant.Pair } }
        let getterContext getter =
            { withOuter [usingGetter; getter] with
                Parameters = fun slot -> if slot = usingGetter.Grant.Slot then [sharedInput] else []
                FieldAt = fun source place ->
                    if source.View.Place = containerField.Place && place = fieldChild.Place then Some fieldChild.Object else None }
        let getChild =
            [BorrowCall.BorrowFrom (2UL, Scope.Ordinary, Access.Shared); BorrowCall.OrdinaryPresent 26UL]
        let endChild = BorrowCall.EndOrdinary 7UL
        let endContainer = BorrowCall.EndReborrow (5UL, Scope.Ordinary)
        let useGetter prepare body cleanup =
            BorrowCall.runCall (getterContext getter) 25UL 0 (BorrowCall.Present (prepare, body, cleanup)) baseFrame
        require "the implementation's ordinary getter preserves its exact pair until the outer callback returns"
            (useGetter getChild (readView 8UL) [endChild; endContainer] |> Option.exists (fun (status, events, after) ->
                status = 0 && events = [Wire.Value (Some getter.Grant.Pair)] && after.Edges = baseFrame.Edges
                && after.Issued = Set.ofList [25UL; 26UL] && after.Delivered = after.Issued))
        require "last use releases the getter's receiver and the callback sees only its delivered view"
            (useGetter (getChild @ [endContainer]) [] [endChild] = None
             && useGetter (getChild @ [endChild]) [] [endContainer] = None
             && useGetter getChild (readView 7UL) [endChild; endContainer] = None
             && useGetter getChild [] [] = None
             && useGetter getChild [] [endChild] = None)
        let independentGetter = { getter with Receiver = 2UL; BorrowSource = 2UL }
        let refuseWithGetter steps =
            BorrowCall.runCall (getterContext independentGetter) 25UL -11 (BorrowCall.Refusal steps) baseFrame
        let callIndependent = BorrowCall.OrdinaryPresent 26UL
        require "a getter result on an independent receiver must also end before refusal"
            (refuseWithGetter [callIndependent] = None
             && (refuseWithGetter [callIndependent; BorrowCall.EndOrdinary 6UL] |> Option.exists (fun (_, events, after) ->
                     events.IsEmpty && after.Edges = baseFrame.Edges)))

        // Rust: the callback cannot finish a reborrow supplied as an argument,
        // capture its original ComBox mutably, or name the implementation's ComMut.
        // Given a named mutable ComMut called input, compare the generated Rust calls:
        // IMutableRelayAbi::with_relay_mut(relay, input.as_com_mut(), |view| view.value()); input.value(); // passes
        // IMutableRelayAbi::with_relay_mut(relay, input, |view| view.value()); input.value(); // E0382, input moved
        // The first spelling creates edge 3 from borrow source 1. It lives through the call.
        // After return, finishing edge 3 lets borrow source 1 be borrowed again. Passing input
        // by value gives up that Rust local. The borrow source may still be borrowed afresh.
        let preborrowed = BorrowCall.reborrow 1UL Scope.Ordinary Access.Exclusive baseFrame |> Option.get
        let pre = { outer with Arguments = [Some 3UL] }
        let runPre events = BorrowCall.runCall (withOuter [pre]) 20UL 0 (present events) preborrowed
        require "this argument outlives the callback regardless of the distinct returned object"
            (runPre [BorrowCall.EndReborrow (3UL, Scope.Ordinary)] = None
             && runPre [BorrowCall.BorrowFrom (1UL, Scope.Ordinary, Access.Shared)] = None
             && runPre [BorrowCall.BorrowFrom (5UL, Scope.Ordinary, Access.Shared)] = None
             && (runPre [] |> Option.exists (fun (_, _, f) ->
                    BorrowCall.finish 3UL (BorrowCall.Reborrow Scope.Ordinary) f
                    |> Option.bind (BorrowCall.reborrow 1UL Scope.Ordinary Access.Exclusive) |> Option.isSome)))
        let beginArgs args parameters =
            let selected = { outer with Arguments = args }
            let context = { withOuter [selected] with Parameters = fun _ -> parameters }
            BorrowCall.beginCall context 20UL baseFrame |> Option.isSome
        require "borrowed parameters enforce arity, required presence, and simultaneous access"
            (not (beginArgs [] [mutableInput]) && not (beginArgs [None] [mutableInput])
             && beginArgs [None] [{ mutableInput with Optional = true }]
             && not (beginArgs [Some 1UL; Some 1UL] [mutableInput; mutableInput])
             && beginArgs [Some 1UL; Some 1UL] [sharedInput; sharedInput])

        // A relay implementation passes its own argument (4) to an inner
        // relay, with its worker (5) reading that argument. Inside the inner
        // callback it forwards the same view (8), then joins after native return.
        let sharedSource = { baseFrame.Edges[1UL].View with Access = Access.Shared }
        let relay id receiver borrowSource argument =
            let _, s = make id receiver 1UL Access.Shared Access.Shared Access.Shared sharedSource Delivery.Callback baseFrame
            { s with BorrowSource = borrowSource; Arguments = [Some argument]
                     Grant = { s.Grant with Slot = { DeclaringInterface = 4UL; Ordinal = 30UL }; BorrowSourceAccess = Access.Shared } }
        let supply = relay 30UL 0UL 8UL 1UL
        let receive = relay 31UL 2UL 4UL 4UL
        let again = relay 32UL 2UL 4UL 4UL
        let relayCtx selections = { withOuter selections with Parameters = fun _ -> [sharedInput] }
        let chain = relayCtx [supply; receive; again] |> fallible supply.Grant.Slot
        let reader = BorrowCall.BorrowFrom (4UL, Scope.Worker, Access.Shared)
        let joinReader = BorrowCall.EndReborrow (5UL, Scope.Worker)
        let forward context cleanup outcome =
            BorrowCall.runCall context 30UL 0 (BorrowCall.Forward ([reader], 31UL, 1, outcome, cleanup)) baseFrame
        require "outer callback uses the exact inner pair before both methods return"
            (forward chain [joinReader] (present (readView 9UL)) |> Option.exists (fun (_, events, after) ->
                events = [Wire.Value (Some receive.Grant.Pair)] && after.Edges = baseFrame.Edges
                && after.Issued = Set.ofList [30UL; 31UL] && after.Delivered = after.Issued))
        let _, supplyReserved = BorrowCall.beginCall chain 30UL baseFrame |> Option.get
        let changed = { supply with Grant = { supply.Grant with Pair = pair sharedSource.Object 43n } }
        require "caller cannot take private input or inner result, substitute a pair, or skip the outer callback"
            (BorrowCall.beginCall chain 31UL supplyReserved = None && forward chain [joinReader] (present (readView 8UL)) = None
             && forward chain [joinReader] (present [BorrowCall.BorrowFrom (9UL, Scope.Ordinary, Access.Shared)]) = None
             && forward chain [] (present []) = None
             && forward (relayCtx [changed; receive]) [joinReader] (present []) = None
             && forward chain [joinReader] absence = None)
        let localRead invocation key = BorrowCall.Nested (invocation, 0, present (readView key))

        // Rust in exclusive_com.rs (scoped_refusal_keeps_inner_execution_and_releases_the_argument).
        // RefusingRelay delivers Err(NC_E_BUSY) after reading directly or
        // via an inner user callback. Both traces release input for set(57).
        let busyStatus = -11
        let busy steps = BorrowCall.Application (busyStatus, steps, [])
        let innerError = BorrowCall.Nested (31UL, 0, busy (readView 6UL))
        let rejectAfter steps = BorrowCall.runCall chain 30UL 0 (busy steps) baseFrame
        let finishesWith delivered next =
            Option.exists (fun (status, events, (after: BorrowCall.Frame)) ->
                status = 0 && events = [Wire.DeclaredError busyStatus] && not (List.exists BorrowCall.runsUser events)
                && after.Issued = Set.ofList [30UL; 31UL] && after.Delivered = delivered
                && after.Edges = baseFrame.Edges && after.Next = next
                && Option.isSome (BorrowCall.reborrow 1UL Scope.Ordinary Access.Exclusive after))
        require "propagating an inner error delivers one outer error"
            (rejectAfter [innerError] |> finishesWith Set.empty 8UL)
        require "the outer error retains a successful inner delivery"
            (rejectAfter [localRead 31UL 7UL] |> finishesWith (Set.singleton 31UL) 9UL)
        require "an error still requires independent implementation workers to end"
            (rejectAfter [innerError; BorrowCall.BorrowFrom (2UL, Scope.Worker, Access.Shared)] = None)
        let withWorker cleanup =
            BorrowCall.runCall chain 30UL 0 (BorrowCall.Application (7, [reader], cleanup)) baseFrame
        require "an argument worker must join before returning from a positive error delivery"
            (withWorker [] = None && (withWorker [joinReader] |> Option.exists (fun (status, events, after) ->
                status = 0 && events = [Wire.DeclaredError 7] && after.Edges = baseFrame.Edges
                && Option.isSome (BorrowCall.reborrow 1UL Scope.Ordinary Access.Exclusive after))))
        require "a real native refusal has no delivery and preserves the nested history"
            (BorrowCall.runCall chain 30UL busyStatus (BorrowCall.Refusal [localRead 31UL 7UL]) baseFrame
             |> Option.exists (fun (status, events, after) ->
                 status = busyStatus && events.IsEmpty && after.Delivered = Set.singleton 31UL && after.Edges = baseFrame.Edges))

        let absentBetweenReads = BorrowCall.Absence ([localRead 31UL 7UL], [], [localRead 32UL 11UL])
        require "supplier reads from two distinct inner calls around absent outer delivery"
            (BorrowCall.runCall chain 30UL 0 absentBetweenReads baseFrame |> Option.exists (fun (_, events, after) ->
                events = [Wire.Value None] && List.forall BorrowCall.runsUser events && after.Edges = baseFrame.Edges && after.Issued = Set.ofList [30UL; 31UL; 32UL]
                && after.Delivered = Set.ofList [31UL; 32UL]))

        // Rust: inspect_input starts a worker with input.as_com_ref(), delivers
        // a sibling ComRef, and joins after deliver returns. The implementation
        // alone can name those reborrows; a missing join prevents method return.
        let local, argument = make 22UL 0UL 1UL Access.Shared Access.Shared Access.Shared staticSource Delivery.Callback baseFrame
        let argument = { argument with Arguments = [Some 1UL] }
        let ctx = { local with Selected = fun _ -> Some argument
                               Parameters = fun _ -> [{ mutableInput with Optional = true }] }
        let beginWorker = BorrowCall.BorrowFrom (4UL, Scope.Worker, Access.Shared)
        let joinWorker = BorrowCall.EndReborrow (5UL, Scope.Worker)
        let withWorker body cleanup =
            BorrowCall.runCall ctx 22UL 0 (BorrowCall.Present ([beginWorker], body, cleanup)) baseFrame
        require "implementation worker joins after delivery and before returning its borrowed parameter"
            ((withWorker [] [joinWorker] |> Option.isSome) && withWorker [] [] = None
             && withWorker [BorrowCall.BorrowFrom (5UL, Scope.Worker, Access.Shared)] [joinWorker] = None)

    // Forwarded implementations receive all exact boxes, including callable alternate tables.
    let private movedInputCustody () =
        let left, right = pair 7n 19n, pair 8n 13n
        require "both input boxes are locally dropped on late refusal"
            ((Boxed.settleMoved (fun _ -> false) (Boxed.LocalOnly [left; right])).Dropped = [left; right])
        let kept = Boxed.settleMoved ((=) left) (Boxed.LocalOnly [left; right])
        require "a stored box survives a later error" (kept.Stored = [left] && kept.Dropped = [right] && kept.Returned.IsNone)
        // Rust: let result = factory.consuming(input, output)?; drop(result);
        // Boxed.returned_input_published and returned_input_released_on_buffer_error
        // keep the original object's two words through either caller outcome.
        let sent = Boxed.settleMoved ((=) left) (Boxed.ReturnInput ([left], right, []))
        let badCount : Output.Prefix = { Capacity = 0UL; Written = 1UL; Check = fun _ -> failwith "over-capacity prefix was read" }
        require "return moves the exact argument out of local custody"
            (sent.Stored = [left] && sent.Dropped.IsEmpty && sent.Returned = Some right)
        require "caller publishes or releases the returned input once"
            (Boxed.completeReturn sent [] = Some (Output.Success (Some (Wire.Owned (Wire.Boxed right)), []))
             && Boxed.completeReturn sent [badCount] = Some (Output.Failure (Output.Error.CountOutOfRange, Some (Wire.Boxed right))))

    let run () =
        reborrowScopes ()
        receiverReservationAndOwner ()
        siblingsAndModes ()
        independentGuard ()
        callbackLedger ()
        inheritedBorrows ()
        nativeAccess ()
        movedInputBorrow ()
        movedInputCustody ()
        liveCallDependencies ()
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
        Wire.tryIntoPresent { ObjectWord = control; TableWord = table } |> ok

    let private identityAt = function
        | 10n | 13n -> Some rootIdentity
        | 11n | 14n -> Some facetAIdentity
        | 12n -> Some facetBIdentity
        | 15n -> Some (identity facetAIdentity.Iid 5uy)
        | 16n -> Some (identity facetBIdentity.Iid 5uy)
        | 17n -> Some (identity (Guid.Parse "00000000-0000-0000-0000-000000000017") 7uy)
        | _ -> None

    let private knownControl control = control = 7n || control = 8n

    let private tables = Wire.interfaceTables identityAt rootIdentity [7n, [10n; 11n; 12n]; 8n, [10n; 11n; 12n]]
    let private lookup control requested = tables.Lookup control requested

    let private root = pair 7n 10n
    let private alternateRoot = pair 7n 13n
    // state owners pending weakOwners phase counts one allocation's handles.
    // An ordinary owner and a pending upgrade each supply one strong count.
    // weakOwners counts ComWeak handles. Shared.State adds the implicit weak
    // count that keeps the allocation in place during value destruction.
    let private world = Map.ofList [ 7n, state 1I 0I 1I Live; 8n, state 1I 0I 1I Live ]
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
                                    require "a count transition requires a positive weak count" (before.Weak > 0I)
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
    // F# constraint (Lean SharedCustody.QueryStrong). The exact
    // query keeps alternateRoot (7, 13) and increments strong once, like
    // clone. The implementation’s own table is 10. A stale digest does not retain.
    let private checkStrongSelection () =
        let before = world
        let retained = Map.add 7n (state 2I 0I 1I Live) world
        let borrowSource = sharedBorrowFromRaw identityAt rootIdentity (Wire.toRaw alternateRoot) |> ok
        let face = sharedBorrowFromRaw identityAt facetAIdentity (Wire.toRaw (pair 7n 11n)) |> ok
        require "a non-IUnknown source selects the implementation’s IUnknown vtable at index zero"
            (query 3I tables face rootIdentity before = Some (Ok root, retained))
        let refused = query 3I tables borrowSource stale before
        require "failed selection has no retain" (refused = Some (Error Wire.StaleDigest, before))
        let same = query 3I tables borrowSource rootIdentity before
        require "same-exact query retains the incoming alternate view without lookup"
            (same = Some (Ok alternateRoot, retained) && same = clone 3I alternateRoot before)
        require "supports only reports selector status"
            (checkSupport before (Wire.selectSharedView lookup facetAIdentity root) = (Ok (), before))
        let partialBorrow =
            sharedBorrowFromRaw (fun _ -> failwith "inactive table") rootIdentity { ObjectWord = 7n; TableWord = 0n }
        require "shared borrow source rejects half-null shape" (partialBorrow = Error Wire.MalformedPair)
        require "strong decode retains the exact original pair"
            (decode 3I borrowSource 1I 1I before = Some (Ok alternateRoot, retained))
        let full = Map.add 7n (state 3I 0I 1I Live) world
        require "the saturated allocation and its neighbors satisfy both count bounds"
            (full |> Map.forall (fun _ snapshot -> valid 3I snapshot))
        for values, depth in [0I, 1I; 1I, 0I] do
            require "strong field budget precedes retain even at capacity"
                (decode 3I borrowSource values depth full = Some (Error Wire.BudgetOutOfRange, full))
        let lastCredit = Map.add 7n (state 2I 0I 1I Live) before
        require "a successful field retain spends the last available credit"
            (decode 3I borrowSource 1I 1I lastCredit = Some (Ok alternateRoot, full))
        let drop owner = stepAt 3I 7n (Ordinary ReleaseStrong) owner |> some "strong drop" |> fun e -> e.After
        let _, refusedField = decode 3I borrowSource 0I 1I before |> some "field refusal"
        require "refused field permits final drop; accepted field keeps the weak observer live"
            ((drop refusedField).[7n].Strong = 0I && (drop retained).[7n].Strong = 1I && (retained |> drop |> drop).[7n].Strong = 0I)
        let owner = ownerWithMembership tables borrowSource |> ok
        let pendingOnly = Map.add 7n (state 0I 1I 1I Live) world
        require "a pending promotion alone cannot supply a typed strong borrow source"
            (decode 3I borrowSource 0I 0I pendingOnly = None && (downgrade 3I owner expiredWorld |> Option.isNone))
        let observer, afterDowngrade = downgrade 4I owner before |> some "weak retained"
        require "downgrade retains the original control and signed interface"
            (observer.Control = 7n && observer.Identity = rootIdentity && afterDowngrade = Map.add 7n (state 1I 0I 2I Live) world)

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
            let result, next = query 4I tables borrowSource requested current |> some "facet retain"
            let selected = ok result
            selected, next
        let selectedA, one = acquire facetAIdentity world
        let selectedB, two = acquire facetBIdentity one
        let droppedA = stepAt 4I selectedA.ObjectWord (Ordinary ReleaseStrong) two |> some "first facet release"
        let droppedB = stepAt 4I selectedB.ObjectWord (Ordinary ReleaseStrong) droppedA.After |> some "second facet release"
        require "two facets share one owner domain"
            (selectedA = pair 7n 11n && selectedB = pair 7n 12n && two[7n].Strong = 3I
             && one[8n] = world[8n] && two[8n] = world[8n] && droppedB.After = world)

    // The registered signed member is at table 14. Live discovery on object 7
    // retains its original IUnknown pair and borrows the equivalent table 11.
    let private checkSaveRoot () =
        let persistence = facetAIdentity
        let registered = Wire.interfaceTables identityAt rootIdentity [(90n, [13n; 14n; 12n])]
        let registration = persistenceClass registered 90n persistence |> ok
        let missing = Wire.interfaceTables identityAt rootIdentity [(7n, [10n; 12n])]
        let staleLive = Wire.interfaceTables identityAt rootIdentity [(7n, [10n; 15n; 12n])]
        let root = sharedBorrowFromRaw identityAt rootIdentity (Wire.toRaw alternateRoot) |> ok
        let limits = { Types = 1I; Objects = 1I; ObjectDepth = 1I; CodecDepth = 4I }
        let full = Map.add 7n (state 2I 0I 1I Live) world
        let save = saveRoot 2I registration
        require "registration requires the fixed exact persistence member"
            (persistenceClass missing 7n persistence = Error Wire.WrongIdentity)
        require "the entry gate alone passes a depth too small for native class framing"
            (checkGraphRoot { limits with CodecDepth = 1I } = Ok ())
        for zero in [{ limits with Types = 0I }; { limits with Objects = 0I }
                     { limits with ObjectDepth = 0I }; { limits with CodecDepth = 0I }] do
            require "all four entry bounds precede catalog selection and acquisition"
                (save staleLive root zero full = Some (Error Wire.BudgetOutOfRange, full))
        let reordered = Wire.interfaceTables identityAt rootIdentity [(7n, [10n; 12n; 11n])]
        let missingOther = Wire.interfaceTables identityAt rootIdentity [(7n, [10n; 11n])]
        let staleOther = Wire.interfaceTables identityAt rootIdentity [(7n, [10n; 11n; 16n])]
        let extra = Wire.interfaceTables identityAt rootIdentity [(7n, [10n; 12n; 11n; 17n])]
        let missingAndStale = Wire.interfaceTables identityAt rootIdentity [(7n, [10n; 16n; 17n])]
        let otherFirst = Wire.interfaceTables identityAt rootIdentity [(90n, [13n; 12n; 14n])]
        let reversed = persistenceClass otherFirst 90n persistence |> ok
        for before in [world; full] do
            for live, expected in [missing, Wire.WrongIdentity; staleLive, Wire.StaleDigest
                                   missingOther, Wire.WrongIdentity; staleOther, Wire.StaleDigest
                                   extra, Wire.Native 4u; missingAndStale, Wire.WrongIdentity] do
                require "checking the complete catalog precedes retain exhaustion"
                    (save live root limits before = Some (Error expected, before))
            require "the first required error follows registration order"
                (saveRoot 2I reversed missingAndStale root limits before = Some (Error Wire.StaleDigest, before))
        for live in [tables; reordered] do
            require "an admitted live class can still exhaust the checked retain"
                (save live root limits full = Some (Error Wire.RetainExhausted, full))
            require "save keeps the original owner pair and selects the live persistence table"
                (save live root limits world = Some (Ok (alternateRoot, pair 7n 11n), full))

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
        //     let acquired = unsafe { ComWeak::<IUnknown>::decode_value(&borrow source, &mut ValueBudget::default()) }.unwrap();
        // F# constraint (Lean SharedCustody.WeakAcquisition). With an
        // explicit token still held, a decoded weak can retain even after
        // strong reaches zero. Only the original control changes. A
        // budget error keeps both counts unchanged.
        let borrowSource = weakBorrowFromRaw tables rootIdentity { ControlWord = 7n } |> ok
        let facet = weakBorrowFromRaw tables facetAIdentity { ControlWord = 7n } |> ok
        let moved = intoIUnknown facet
        require "consuming weak erasure moves the existing one-word token"
            (moved.Control = facet.Control && moved.Identity = rootIdentity)
        let retained = Map.add 7n (state 0I 0I 2I Destroyed) expiredWorld
        let incorrectLocation = Map.add 8n (state 0I 0I 2I Destroyed) expiredWorld
        let decoded = decodeWeak 4I borrowSource (fun () -> Ok ()) expiredWorld
        require "expired weak decode retains only its original control"
            (decoded = Some (Ok 7n, retained) && decoded <> Some (Ok 7n, incorrectLocation))
        require "live and terminal weak acquisition refuse at capacity without adding a credit"
            (checkedRetain 2I Weak 7n world = Some (Error Wire.RetainExhausted, world)
             && checkedRetain 1I Weak 7n expiredWorld = Some (Error Wire.RetainExhausted, expiredWorld))
        require "terminal weak acquisition can use the last available credit"
            (checkedRetain 2I Weak 7n expiredWorld = Some (Ok (), retained))
        let refused = decodeWeak 4I borrowSource (fun () -> Error Wire.BudgetOutOfRange) expiredWorld
        require "weak decode budget refusal preserves both allocations"
            (refused = Some (Error Wire.BudgetOutOfRange, expiredWorld))
        let inactiveBudget () = failwith "raw rejection reached typed decoder"
        let nullDecode =
            decodeFixtureWeak 4I tables rootIdentity { ControlWord = 0n } inactiveBudget expiredWorld
        require "null weak fixture skips its check and decoder"
            (nullDecode = Some (Error Wire.RequiredPairAbsent, expiredWorld))
        let staleDecode = decodeFixtureWeak 4I tables stale { ControlWord = 7n } inactiveBudget expiredWorld
        require "weak fixture cannot decode a mismatched signature"
            (staleDecode = Some (Error Wire.StaleDigest, expiredWorld))
        // Rust in lifetime/tests.rs (expired_query_retains_a_second_weak_owner).
        //     let selected = ManuallyDrop::new(source.query::<AlternateInterface>().unwrap());
        //     assert!(source.same_object(&*selected));
        // F# constraint (Lean SharedCustody.expired_weak_query_preserves_control).
        // A query for another exact facet uses the original interface tables. It takes
        // one weak count on control 7 with strong still zero. Same-exact
        // queries reuse the identity without an interface table search.
        let same = queryWeak 4I rootIdentity borrowSource expiredWorld
        require "same exact weak query skips interface tables" (same = Some (Ok 7n, retained))
        require "expired weak re-query retains the original allocation"
            (queryWeak 4I facetAIdentity borrowSource expiredWorld = Some (Ok 7n, retained))
        require "weak query refusal preserves counts"
            (queryWeak 4I stale borrowSource expiredWorld = Some (Error Wire.StaleDigest, expiredWorld))
        require "live and expired weak queries from another interface to IUnknown retain just one weak credit"
            (queryWeak 4I rootIdentity facet expiredWorld = Some (Ok 7n, retained)
             && queryWeak 4I rootIdentity facet world = Some (Ok 7n, Map.add 7n (state 1I 0I 2I Live) world))
        let freed = Map.add 7n (state 0I 0I 0I Destroyed) expiredWorld
        require "typed weak operations require the explicit source token even on failure"
            (queryWeak 4I stale borrowSource freed = None
             && decodeWeak 4I borrowSource (fun () -> Error Wire.BudgetOutOfRange) freed = None)

    // Rust in factory_result.rs (typed_and_factory_transfers_use_the_same_exact_identity_and_original_release).
    // The test runs the following branch with status NcStatus::from_code(1).
    //     let accepted = result.unwrap();
    //     assert_eq!(accepted.view, view);
    // The stale branch instead observes one destruction and the weak
    // token still holding the storage.
    // F# constraint (Lean SharedCustody.settle_rejected_factory_transfer).
    // Checked raw shared conversion keeps the incoming alternate table. A rejected
    // complete transfer releases control 7, leaving control 8 alone.
    // Negative status or an incomplete pair supplies no release obligation.
    let private checkFactory () =
        let declares (original: Wire.PresentPair) _ = original = alternateRoot
        let receipts = Map.ofList [ (1UL, 1UL), InFlight; (1UL, 2UL), InFlight; (1UL, 3UL), InFlight ]
        let call =
            { Invocation = 1UL, 1UL; IdentityAt = identityAt; Expected = rootIdentity; Status = 1
              Read = fun () -> Wire.toRaw alternateRoot
              Transfers = declares }
        require "accepted factory preserves caller-selected table"
            (completeFactory call = Wire.Accepted (Some (Wire.Owned (Wire.Shared alternateRoot)))
             && rejectFactory 4I knownControl call receipts world = None)
        let wrong = { call with Expected = stale }
        let error, release, released = rejectFactory 4I knownControl wrong receipts world |> some "factory rejection release"
        require "raw factory rejection consumes one original credit"
            (error = Wire.WrongIdentity && release.Control = 7n && release.After[7n].Strong = 0I
             && release.After[7n].Phase = Destroying false && release.After[8n] = world[8n])
        require "a complete rejection needs a genuine transfer and backing"
            (rejectFactory 4I knownControl { wrong with Transfers = fun _ _ -> false } receipts world = None
             && rejectFactory 4I (fun _ -> false) wrong receipts world = None)
        let failed = { call with Status = -5; Read = fun () -> failwith "negative status read owner" }
        let partial = { call with Read = fun () -> { ObjectWord = 7n; TableWord = 0n } }
        let nullArm = { call with Read = fun () -> { ObjectWord = 0n; TableWord = 0n } }
        for inactive, cause in [ failed, Wire.Native 5u; partial, Wire.MalformedPair; nullArm, Wire.RequiredPairAbsent ] do
            require "inactive or incomplete factory arm transfers no owner"
                (completeFactory inactive = Wire.Rejected (cause, None)
                 && rejectFactory 4I knownControl inactive receipts world = None)

        require "an imported transfer settles only once and leaves other calls open"
            (rejectFactory 4I knownControl wrong released release.After = None && released[1UL, 2UL] = InFlight)
        let calls = ResizeArray<uint64>()
        let registration =
            { Issuer = 1UL; Root = rootIdentity; InterfaceTables = tables
              Invoke = fun invocation ->
                  calls.Add invocation
                  if invocation = 3UL then -5, (fun () -> failwith "inactive bound owner")
                  else 1, (fun () -> alternateRoot)
              Transfers = fun _ -> declares }
        require "bind checks the actual signed root before bootstrap"
            (Result.isError (bindRoot stale registration) && Result.isError (bindRoot facetAIdentity registration) && calls.Count = 0)
        let bound = bindRoot rootIdentity registration |> ok
        // Rust receives one existing factory reference from each successful call.
        // The binding itself owns neither of these two references.
        let funded = Map.add 7n (state 2I 0I 1I Live) world
        let typed = acquireFactory bound 1UL Typed receipts funded |> some "bound success"
        let status, published, unchanged, once = typed
        require "typed publication preserves positive status, alternate table and all counts"
            (status = 1 && published = Some alternateRoot && unchanged = funded && once[1UL, 1UL] = Published)
        require "terminal publication cannot take another credit for that call"
            (acquireFactory bound 1UL Typed once funded = None && calls.Count = 1)
        let status, erased, unchanged, twice = acquireFactory bound 2UL Erased once funded |> some "bound erasure"
        require "a fresh call on the same binding moves the original owner using the implementation’s IUnknown vtable at index zero"
            (status = 1 && erased = Some root && unchanged = funded && twice[1UL, 2UL] = Published)
        require "negative status skips the inactive owner reader"
            (acquireFactory bound 3UL Typed twice funded = Some (-5, None, funded, Map.add (1UL, 3UL) NoTransfer twice))
        let foreign = bindRoot rootIdentity { registration with Issuer = 2UL } |> ok
        require "identical invocation numbers cannot consume a different host's receipt"
            (acquireFactory foreign 1UL Typed receipts funded = None && calls.Count = 3)

        let dropOwner (owner: Wire.PresentPair) before =
            stepAt 4I owner.ObjectWord (Ordinary ReleaseStrong) before |> some "drop published owner" |> fun step -> step.After
        let oneLeft = dropOwner (published |> some "typed owner") unchanged
        let destroying = dropOwner (erased |> some "erased owner") oneLeft
        let destroyed = stepAt 4I 7n (Ordinary FinishDestruction) destroying |> some "finish factory destruction"
        let reclaimed = stepAt 4I 7n (Ordinary ReleaseWeak) destroyed.After |> some "release final weak"
        require "two published views drop once each and the observer keeps storage until its own drop"
            (oneLeft[7n] = state 1I 0I 1I Live && destroying[7n] = state 0I 0I 1I (Destroying false)
             && destroyed.After[7n] = state 0I 0I 1I Destroyed && reclaimed.After[7n].Weak = 0I
             && stepAt 4I 7n (Ordinary FinishDestruction) destroyed.After = None
             && reclaimed.After[8n] = funded[8n])

    // Rust in borrowed_calls.rs (scenario 0, returned Some(owner) and excessive count).
    //     let result = borrowed.malformed_output(good.output(0, 1), bad.output(0, 1), 0);
    //     assert_eq!(result.into_result().unwrap_err(), NC_E_OUT_OF_RANGE);
    //     assert!(good.is_empty() && bad.is_empty());
    //     assert_eq!(events.destroyed.get(), 1);
    // F# constraint (Lean SharedCustody.settle_typed_late_output). The typed
    // slot transfers the pair (7, 11). After the bad output, the release is
    // on object 7 once. On success, publish that pair and the checked
    // lengths without changing any count.
    let private checkTypedOutput () =
        let original = pair 7n 11n
        let shortPrefix : Output.Prefix = { Capacity = 2UL; Written = 1UL; Check = fun _ -> Ok () }
        let badPrefix : Output.Prefix = { shortPrefix with Written = 3UL; Check = fun _ -> failwith "over-capacity prefix read" }
        let skippedPrefix : Output.Prefix = { shortPrefix with Check = fun _ -> failwith "inactive buffer checked" }
        let call =
            { Result = Wire.Value (OptionalShared (fun () -> Some original))
              Prefixes = [shortPrefix; badPrefix; skippedPrefix]
              Transfers = fun proposal _ -> proposal = original }
        let settle call phase = settleTyped 4I knownControl call phase world
        require "late typed output error exposes only cleanup of the original owner"
            (completeTyped call = Output.Failure (Output.Error.CountOutOfRange, Some (Wire.Shared original)))
        match settle call InFlight |> some "typed output release" with
        | Rejection (Output.Error.CountOutOfRange, release) ->
            require "typed rejection releases only the transferred allocation"
                (release.Control = 7n && release.After[7n].Strong = 0I && release.After[8n] = world[8n])
        | other -> failwithf "Unexpected typed settlement %A" other
        let success = { call with Prefixes = [shortPrefix] }
        require "typed output publishes the original pair and valid lengths without retaining"
            (settle success InFlight = Some (Publication ((original, [1UL]), world)))
        require "required typed output also releases the original pair on late failure"
            (settle { call with Result = Wire.Value (RequiredShared (fun () -> original)) } InFlight = settle call InFlight)
        require "typed transfer cannot settle from either terminal phase"
            (settle { call with Prefixes = [skippedPrefix] } Released = None
             && settle { call with Prefixes = [skippedPrefix] } Published = None)
        require "another transfer declaration cannot settle this invocation's typed credit"
            (settle { call with Transfers = fun proposal _ -> proposal = root } InFlight = None)
        let absent = { call with Result = Wire.Value (OptionalShared (fun () -> None)); Prefixes = [badPrefix] }
        let goodAbsent = { absent with Prefixes = [shortPrefix; { shortPrefix with Written = 2UL }] }
        require "success with an absent owner publishes both valid counts"
            (completeTyped goodAbsent = Output.Success (None, [1UL; 2UL]))
        let failed = { call with Result = Wire.DeclaredError -5; Prefixes = [skippedPrefix] }
        for inactive, cause in [absent, Output.Error.CountOutOfRange; failed, Output.Error.Result (Wire.Application -5)] do
            require "without an active typed owner there is no settlement"
                (completeTyped inactive = Output.Failure (cause, None) && settle inactive InFlight = None)

    let private checkPromotion () =
        // The native producer supplies an alternate callable view for facet A.
        // Its own immutable table for this IID and digest is 11.
        let alternate = pair 7n 14n
        let source = sharedBorrowFromRaw identityAt facetAIdentity (Wire.toRaw alternate) |> ok
        let rootOnly = Wire.interfaceTables identityAt rootIdentity [(7n, [10n])]
        require "an exact alternate table alone does not establish allocation membership"
            (match ownerWithMembership rootOnly source with Error Wire.WrongIdentity -> true | _ -> false)
        let owner = ownerWithMembership tables source |> ok
        let beforeDowngrade = Map.add 7n initial world
        let weak, afterDowngrade = downgrade 4I owner beforeDowngrade |> some "downgrade alternate owner"
        require "a full weak count cannot issue a typed observer"
            (downgrade 2I owner world |> Option.isNone)
        require "the typed observer borrows the newly issued weak credit"
            (source.View = alternate && weak.Control = source.View.ObjectWord && weak.Identity = source.Signed
             && afterDowngrade[7n] = state 1I 0I 1I Live)
        let otherWeak = weakBorrowFromRaw tables rootIdentity { ControlWord = 8n } |> ok
        let first = attemptFromBorrow weak 0UL 1UL
        let second = attemptFromBorrow weak 0UL 2UL
        let neighbor = attemptFromBorrow otherWeak 0UL 1UL
        let lifetime = first.Lifetime
        let context =
            { HasBorrow = fun _ -> true
              ActiveEpoch = Map.ofList [7n, 0UL; 8n, 0UL]
              Lookup = weak.InterfaceTables.Lookup }
        let start = { Counts = afterDowngrade; Ledger = Map.empty }
        let conserved = pendingCreditsConserved context
        let acquire attempt before =
            match startPromotion 4I context attempt before with
            | Some (Acquired after) ->
                require "acquisition preserves pending credit conservation" (conserved after)
                after
            | other -> failwithf "Expected acquisition, got %A" other
        let ordinary control action before =
            let after = ordinaryDuringPromotion 4I control action before |> some "ledger-neutral count"
            require "ordinary events preserve pending credit conservation" (conserved after)
            after
        let finish attempt before =
            let result, after = finishPromotion 4I context attempt before |> some "pending promotion completion"
            require "settlement preserves pending credit conservation" (conserved after)
            result, after

        // Rust: let a = weak.upgrade()?.unwrap(); let b = weak.upgrade()?.unwrap();
        // Each call acquires a strong count and selects the same T from the
        // immutable interface tables of this typed weak handle.
        // F# constraint (Lean SharedCustody.interleaved_promotions_cannot_replay).
        // Two calls on one weak can have pending credits at once. With the
        // same count snapshot as after the first CAS, the first invocation
        // may already be settled and only the second may finish.
        let reused = { first with Lifetime = { lifetime with Epoch = 1UL } }
        require "only one generation at a control may be active in the trace"
            (startPromotion 4I context reused start = None)
        require "every allocation starts with no pending credit and every invocation is fresh"
            (closedPromotionStart start && conserved start)
        let neighborPending = acquire neighbor start
        require "the neighboring invocation acquires its own pending credit first"
            (slotOf neighbor neighborPending = Pending rootIdentity && neighborPending.Counts[8n] = state 1I 1I 1I Live)
        let one = acquire first neighborPending
        let two = acquire second one
        require "an unaccounted pending count cannot start a closed trace or satisfy conservation"
            (not (closedPromotionStart { start with Counts = one.Counts })
             && not (conserved { one with Ledger = Map.empty }))
        let staleKey = reused.Lifetime, reused.Invocation
        let firstKey = first.Lifetime, first.Invocation
        let wrongEpoch = one.Ledger |> Map.remove firstKey |> Map.add staleKey (Pending first.Expected)
        require "matching counts cannot account for a pending credit in a stale epoch"
            (not (conserved { one with Ledger = wrongEpoch }))
        require "a ledger credit at a control absent from the snapshot cannot satisfy conservation"
            (not (conserved { one with Counts = Map.remove 7n one.Counts }))
        require "two invocations may share one explicit weak anchor"
            (two.Counts[7n].Strong = 3I && two.Counts[7n].WeakOwners = 1I
             && slotOf first two = Pending facetAIdentity && slotOf second two = Pending facetAIdentity)
        require "a changed request cannot reuse an invocation"
            (finishPromotion 4I context { first with Expected = stale } two = None)
        let released = ordinary 7n ReleaseStrong two
        let handed, firstFinished = finish first released
        require "handoff consumes only its own entry and preserves header counts"
            (handed = Handoff (pair 7n 11n) && firstFinished.Counts = one.Counts
             && slotOf second firstFinished = Pending facetAIdentity && slotOf first firstFinished = Settled)
        let secondOwner, bothFinished = finish second firstFinished
        require "the second call publishes the same view with its own strong reference"
            (secondOwner = Handoff (pair 7n 11n) && bothFinished.Counts[7n] = state 2I 0I 1I Live
             && slotOf second bothFinished = Settled && slotOf first bothFinished = Settled)
        require "every event on 7 preserves the neighbor's actual credit and pending entry"
            ([one; two; released; firstFinished; bothFinished] |> List.forall (fun snapshot ->
                snapshot.Counts[8n] = neighborPending.Counts[8n] && slotOf neighbor snapshot = Pending rootIdentity))
        let neighborOwner, allFinished = finish neighbor bothFinished
        require "each invocation settled exactly once on its own allocation"
            (neighborOwner = Handoff (pair 8n 10n) && allFinished.Counts[7n] = bothFinished.Counts[7n]
             && allFinished.Counts[8n] = state 2I 0I 1I Live && allFinished.Ledger.Count = 3
             && ([first; second; neighbor] |> List.forall (fun call ->
                    slotOf call allFinished = Settled && finishPromotion 4I context call allFinished = None)))
        let oneLeft = ordinary 7n ReleaseStrong allFinished
        let destroying = ordinary 7n ReleaseStrong oneLeft
        require "each promoted owner can drop once while the original weak remains"
            (oneLeft.Counts[7n] = state 1I 0I 1I Live && destroying.Counts[7n] = state 0I 0I 1I (Destroying false))
        let retry = attemptFromBorrow weak 0UL 3UL
        let noLookup = { context with Lookup = fun _ _ -> failwith "expired typed upgrade performed a lookup" }
        require "the same downgraded observer returns absence after the last strong release"
            (startPromotion 4I noLookup retry destroying = Some (Expired destroying)
             && slotOf retry destroying = Unused && finishPromotion 4I noLookup retry destroying = None)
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
             && otherCloned.Counts[8n].Strong = neighborPending.Counts[8n].Strong + 1I)
        let _, handedAfterClones = finish first (ordinary 8n ReleaseStrong otherCloned)
        let droppedClone = ordinary 7n ReleaseStrong handedAfterClones
        require "interleaved clones preserve the settled marker through later releases"
            (droppedClone.Counts[7n] = state 2I 0I 1I Live && droppedClone.Counts[8n] = neighborPending.Counts[8n]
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
        // The internal selector fixture supplies this independent stale request.
        let rawAttempt = { Lifetime = lifetime; Invocation = 2UL; Expected = stale }
        let pendingAlone = acquire rawAttempt start |> ordinary 7n ReleaseStrong
        let rejected, destroying = finish rawAttempt pendingAlone
        require "failed final lookup starts rollback destruction with borrowed weak anchor"
            (rejected = Rollback Wire.StaleDigest && destroying.Counts[7n] = state 0I 0I 1I (Destroying true)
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
        checkSaveRoot ()
        checkWeak ()
        checkFactory ()
        checkTypedOutput ()
        checkPromotion ()

WireExamples.run ()
BorrowExamples.run ()
SharedExamples.run ()
printfn "ABI v4 constraint examples passed."
