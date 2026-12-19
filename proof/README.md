# NeoCogi COM proofs

This Lean 4 project checks boxed, shared, and weak COM ownership and the ABI v4 WIP borrow model.
The [ABI specification](../docs/abi.md) describes the native implementation.

## Run the checks

From this directory, run:

```sh
lake build
python3 -B tests/run.py
python3 -B -m unittest discover -s tests
```

Elan selects the Lean release in [lean-toolchain](lean-toolchain). The Lake
project uses Lean's standard library and treats warnings as errors. The
[Rust probes](tests/README.md) use installed Rust stable and 1.85.0, with
artifacts in a temporary directory. They compile and run positive examples and
require each invalid example to produce its expected diagnostic.

The Linux SDK CI job builds this project with the checked-in Lean toolchain.
The default Lake build compiles `ComProof` and every module beneath it,
including modules absent from the aggregate's explicit public imports.
The native Linux, macOS, and Windows jobs run the Rust probes independently.
The [proof boundary](#proof-boundary) describes the manual correspondence.

## Run the F# examples

The [F# constraints script](ABI_V4_CONSTRAINTS.fsx) runs concrete traces of the
same ABI v4 models as the Lean project. Linux CI selects .NET SDK 10.0.300
without SDK roll-forward and treats F# warnings as errors. Run the same script
locally from the repository root.

```sh
dotnet fsi --warnaserror+ --exec proof/ABI_V4_CONSTRAINTS.fsx
```

| Lean model | What the F# examples check |
| --- | --- |
| [Wire](ComProof/Wire.lean) and [Output](ComProof/Output.lean) | Declared errors, active result cases, separate factory status, two-word transport for borrowed references and owners, checked conversion from raw pairs and owner borrows, preservation of a transferred view or its cleanup obligation, and grouped output publication after the first-result and prefix checks |
| [Borrow](ComProof/Borrow.lean), [call dependencies](ComProof/BorrowCall.lean), [Borrow examples](ComProof/BorrowExamples.lean), and [Boxed](ComProof/Boxed.lean) | Receiver reservations, signed result permissions, required and optional borrows, joined workers, and transfer or destruction of an idle boxed owner |
| [Shared](ComProof/Shared.lean) and [Shared custody](ComProof/SharedCustody.lean) | Bounded local counts and terminal expiration, allocation-indexed weak acquisition, signed selection and budget gates, typed and erased result settlement, and pending-credit conservation and one-time promotion completion across interleavings |

The script evaluates wire and output decisions and checks each transition or
supplied evidence record in the example traces. Lean proves the stated
properties for every input or trace satisfying its premises. The
correspondence between the models is maintained by hand.

Both models use symbolic addresses and assume live storage, readable active
fields, the implementation's actual borrow source or transferred ownership credit, exact
implementation interface tables, and signed thread permissions. A generated borrowed
reference carries the signed pair declared by its slot. An optional borrowed
reference selects presence by its tag. A shared-owner result enum also uses
a tag. A half-null or inexact typed pair
violates the slot's producer contract. Checked raw conversions reject incomplete
pairs before reading interface metadata. The [proof boundary](#proof-boundary)
lists the Rust obligations, including
pointer validity and layout, lexical scope, and atomic ordering. The native
tests exercise the Rust implementation.

Every generated NCIDL method returns void. Normal return initializes the
declared result in the caller's exclusive slot. Plain unit has no slot. A
bundled root `ComResult<T, Status>` initializes one tagged value, including
on refusal. Only this root admits recoverable failure. The proof starts at
the initialized return and assumes a valid active payload. It cannot detect
an unwritten slot. Fixed inline conversion has no private work budget.
Codec capability, storage representability and actual reservation are
implementation obligations. Intentional acquisition of dynamic or
credit-bearing data retains its separate fallible checks.

The grouped output model starts after preparation and assumes each output
has a distinct, valid, exclusively borrowed destination and count storage.
With a successful result and a count within capacity,
each reported prefix is initialized. Lean and F# check the resulting prefix
descriptions in parameter order and report all counts on success or the first
error and any transferred owner's cleanup obligation. Equal descriptions can
represent separate destinations. Rust uses a consuming guard for each
destination and its own initialized storage and aliasing rules. Plain
writers take `PreparedOutput`. A fallible wrapper may prepare `NcOutput`
internally. The caller ignores every count on a tagged error.

The allocation-indexed [custody model](ComProof/SharedCustody.lean) uses the
original pair or weak control for each count operation. The [call model](ComProof/BorrowCall.lean)
reserves the receiver and the actual implementation borrow source. The
examples include nested getters, a separate static owner, early release of
input arguments, and workers joined while a result remains live.

## Find the proof from the Rust code

The links below identify the Rust operations that correspond to the model.
The Lean files include short Rust excerpts, theorem names beside their source
references, and the assumptions each comparison relies on. The Rust sources
point back to the named Lean definitions and theorems.

| Behavior | Lean statement | Rust implementation |
| --- | --- | --- |
| A usable whole-value writer excludes every other live claim in the same valid tree | [Borrow](ComProof/Borrow.lean) `BorrowStep.preserves`, `writer_is_only_claim`, `Trace.shared_never_writes` | `ComBox::{as_com_ref, as_com_mut, query_ref, query_mut}` in [boxed.rs](../crates/core/src/boxed.rs), `ComRef` and `ComMut` in [arc.rs](../crates/core/src/arc.rs) |
| A returned reference keeps the receiver borrowed, even for a read-only child of an exclusive receiver | [Borrow](ComProof/Borrow.lean) `exclusive_source_suspends_source_access` and the [example traces](ComProof/BorrowExamples.lean) | `safe_wrapper_method_body` in [interface.rs](../crates/idl/src/codegen/interface.rs), `Container::child_read` in [exclusive_com.rs](../tests/com/integration-tests/exclusive_com.rs) |
| An owner cannot move or drop until dependent borrows end | [Boxed](ComProof/Boxed.lean) `owner_action_requires_idle`, `destroyed_is_terminal` | Consuming `ComBox::{into_raw, query}`, its `Drop` in [boxed.rs](../crates/core/src/boxed.rs), and `NcBoxedLifetimeState::release` in [lifetime.rs](../crates/core/src/lifetime.rs) |
| A direct reborrow keeps its interface mode. Same-place selection may weaken it. A result edge recovers its exact declaring slot, invocation, borrow source, access and signed mode. | [Borrow](ComProof/Borrow.lean) `BorrowOrigin.same_place`, `BorrowOrigin.result_matches_grant`, `read_worker_requires_sync`, `writing_worker_checks_returned_permission` and the [example traces](ComProof/BorrowExamples.lean) | `Send` in [arc.rs](../crates/core/src/arc.rs) and `ComBox::query_ref` in [boxed.rs](../crates/core/src/boxed.rs), [`local_shared_owner_borrows_two_interfaces_from_one_boxed_child`](../tests/com/integration-tests/exclusive_com.rs) and [`mutable_child_borrow_lasts_through_joined_worker`](../tests/com/integration-tests/exclusive_com.rs) and the [generated compiler checks](../tests/com/integration-tests/interface_wrapper_type_checks.rs) |
| Shared siblings can end independently. A child with a live worker cannot end. | [Borrow](ComProof/Borrow.lean) `Valid`, `Trace.preserves`, `ending_exclusive`, `finishing_with_live_read_child` and [Boxed](ComProof/Boxed.lean) `reachable_borrows_valid` | [Joined workers](tests/pass.rs), [worker lifetime check](tests/fail/outer_scope.rs) |
| Shared counts stay bounded. Strong zero stays terminal. The implicit weak retains storage through destruction. | [Shared](ComProof/Shared.lean) `published_bounds`, `terminal_zero`, `destructor_retains_storage`, `finish_destruction_releases_implicit_weak` | `retain` and `NcSharedLifetimeState::{release, weak_release}` in [lifetime.rs](../crates/core/src/lifetime.rs) |
| Strong clone, same-exact query and child clone retain the source pair. Dynamic query selects a signed facet on that allocation. Refusal preserves all counts. | [Shared custody](ComProof/SharedCustody.lean) `CloneStrong`, `StrongAcquisition.rejected`, `successful_query_retains_original`, `StepAt.retain_counts`, `face_views_share_one_owner_domain` | [Shared handle](../crates/core/src/arc.rs) and [common header](../crates/core/src/lifetime.rs) |
| Signed strong and weak queries can weaken permissions; `ComArc`/`ComWeak` transfer requires both `Send` and `Sync` while `as_com_ref` uses `Sync`. Each successful query acquires an independent owner of the same allocation. Downgrade retains one weak credit on the same control and carries the strong producer’s signed membership into the typed observer. Weak selection also works after expiration. | [Shared](ComProof/Shared.lean) `canTransferShared`, `canTransferShared_weakens`, `canTransferShared_implies_canSend`, and [Shared custody](ComProof/SharedCustody.lean) `Downgrade.observer`, `expired_weak_query_preserves_control` | [`ComArc::query`](../crates/core/src/arc.rs), [`ComWeak::query`](../crates/core/src/weak.rs), [`signed_weak_promotion_keeps_the_last_strong_owner_on_the_worker`](../tests/com/integration-tests/implementation_state.rs), [`final_shared_weak_frees_the_expired_allocation_on_another_thread`](../crates/core/src/lifetime/tests.rs) |
| Weak promotion competes with last release and acquires before lookup. The internal selector can reject an independent raw request. Its final rollback retains a weak anchor through the implicit weak decrement. | [Shared](ComProof/Shared.lean) `acquisition_adds_pending_owner`, `successful_lookup_transfers_acquired_owner`, `failed_lookup_releases_acquired_owner`, `rollback_destruction_retains_weak_anchor`, `last_release_races_with_promotion` | `NcSharedLifetimeState::upgrade` in [lifetime.rs](../crates/core/src/lifetime.rs), `ComWeak::upgrade` in [weak.rs](../crates/core/src/weak.rs) |
| A tagged optional borrow selects absence or preserves both words of a present pair. Checked raw conversions reject missing words before reading identity. | [Wire](ComProof/Wire.lean) `absent_tagged_borrow`, `invalid_tagged_borrow`, `try_into_present_preserves_words`, and `raw_selection_half_null_skips_table_lookup` | `ComRaw` in [raw_handle.rs](../crates/core/src/raw_handle.rs), checked `try_from_raw` in [arc.rs](../crates/core/src/arc.rs), and the tagged enum match in [lower.rs](../crates/idl/src/generate/lower.rs) |
| One signed method grants the selected case's exact access and pair or transfers a shared credit. An invalid tag opens no payload. Copied cases carry no pair. | [Wire](ComProof/Wire.lean) `Cases.select`, `invalid_case_ignores_payload`, `selected_case_transfers_owner`, [Borrow](ComProof/Borrow.lean) `CheckedResults.MatchesGrant.wire` and [NativeAccess](ComProof/BorrowExamples.lean) `read_own_edit`, `own_settles_once` | [Tagged enum emission](../crates/idl/src/generate/lower.rs), [Rust provider](../tests/com/integration-tests/fixtures/native-c-abi/src/lib.rs) and [independent C cases](../tests/com/integration-tests/fixtures/native-c-abi/native/caller.c) |
| A native constructor receives a required scoped reader pair. A shared field can acquire one independent strong credit for an earlier definition. | [Wire](ComProof/Wire.lean) `BorrowedSlot.selected_preserves_words` and [Shared custody](ComProof/SharedCustody.lean) `CloneStrong` | [Reader call and shared definitions](../crates/host/src/persistence/graph_restore.rs) and [native C callback](../tests/com/integration-tests/fixtures/native-c-abi/native/caller.c) |
| Normal return establishes the declared value. A tagged error skips the success pair. A present result carries the original pair, its declared access, and no ownership effect. Exact identity and borrow source authority are producer premises. | [Wire](ComProof/Wire.lean) `method_error_skips_success`, `absent_tagged_borrow`, `invalid_tagged_borrow_result`, `borrowed_result_preserves_words_and_identity`, and `borrowed_result_has_no_owned_effect` | `from_raw` and checked `try_from_raw` in [arc.rs](../crates/core/src/arc.rs), `safe_wrapper_method_body` in [interface.rs](../crates/idl/src/codegen/interface.rs) |
| Generated owning results transfer an existing typed owner. A tagged error skips the owner. On success an optional shared owner moves its existing credit, or the absent tag selects no owner. Both outcomes complete companion buffers. | [Wire](ComProof/Wire.lean) `completeNativeOwner`, `method_invalid_tag_ignores_payload`, `tagged_shared_absent`, `tagged_shared_invalid`, `required_owner_never_absent`, `typed_owner_success_preserves_transfer`, and [Output](ComProof/Output.lean) `complete_native_owner_absent` | Owning result publication and completion in [interface.rs](../crates/idl/src/codegen/interface.rs), [native C test](../tests/com/integration-tests/fixtures/native-c-abi/native/caller.c), and [companion-output regression](../tests/com/integration-tests/borrowed_calls.rs) |
| A thunk passes a present receiver address to storage recovery. Fallible methods can reject conflicting borrows. A plain provider must guarantee access. | [Wire](ComProof/Wire.lean) `present_receiver_passes_original_address` | [Generated thunk](../crates/idl/src/codegen/interface.rs), [boxed storage](../crates/com/src/object/storage.rs), and [scoped gate](../crates/core/src/serialization/scope.rs) |
| A fixture raw weak borrow source check establishes the exact control or returns an error. Successful typed decode and expired query return one weak credit on the original control, with no strong count change. Budget or lookup rejection leaves every count unchanged. | [Shared](ComProof/Shared.lean) `weakBorrowFromRaw`, and [Shared custody](ComProof/SharedCustody.lean) `DecodeWeak`, `QueryWeak`, `QueryWeak.exact_identity`, `WeakAcquisition.acquired_effect`, `WeakAcquisition.rejected_effect`, and `expired_weak_query_preserves_control` | [`testing::weak_borrow_from_raw`](../crates/core/src/testing.rs), `ComWeak::query` in [weak.rs](../crates/core/src/weak.rs), weak decoding in [value.rs](../crates/core/src/value.rs), and [`expired_query_retains_a_second_weak_owner`](../crates/core/src/lifetime/tests.rs) |
| The explicit `try_into_raw_owner` and `check_raw` factory helpers check status, both words and exact identity. The shared-owner fixture checks its raw pair directly. Complete rejection releases the transferred credit at its original allocation. Converting a raw borrow source returns the original exact pair or an error. A shared field decoder and the unsafe clone entry acquire one credit from the established pair. | [Wire](ComProof/Wire.lean) `trySharedFromRaw`, `malformed_shared_has_no_custody`, `rejected_shared_releases_original` and [Shared](ComProof/Shared.lean) `shared_borrow_from_raw_preserves_words`, `incomplete_input_cannot_supply_borrow`, and [Shared custody](ComProof/SharedCustody.lean) `shared_borrow_retains_original` | `NcFactoryResult` in [factory_result.rs](../crates/core/src/factory_result.rs), `testing::{try_shared_from_raw, shared_borrow_from_raw, clone_shared_from_raw}` in [testing.rs](../crates/core/src/testing.rs) and shared `ComValue::decode_value` in [value.rs](../crates/core/src/value.rs) |
| Shared save checks the four nonzero entry bounds before discovery. Given a matching class GUID, an admitted schema and sufficient framing space, the host checks each registered IID and digest in declaration order, then rejects extra live interfaces. Only the signed identities must match. The allocation supplies its own dispatch table. Successful discovery retains the original IUnknown pair once. Gate, catalog and retain refusal preserve counts. | [Shared](ComProof/Shared.lean) `checkGraphRoot` and [Shared custody](ComProof/SharedCustody.lean) `PersistenceClass.select`, `SaveRoot.of_mismatch`, `SaveRoot.of_retain`, `SaveRoot.preserves_views`, `SaveRoot.refusal_preserves_world` | [Graph entry bounds](../crates/host/src/persistence/graph_limits.rs), [constructor and live catalog admission](../crates/host/src/persistence/constructor_registry.rs), and [save traversal](../crates/host/src/persistence/graph_save.rs) |
| A checked clone of a held strong or weak credit can refuse at the count limit. Refusal leaves the count world unchanged. A held weak token can retain expired storage. | [Shared custody](ComProof/SharedCustody.lean) `CheckedRetain.refusal_preserves_world` and [Shared](ComProof/Shared.lean) `Step` | [Checked borrow retention](../crates/core/src/owner_borrow.rs), [lifetime operations and allocator boundary](../crates/core/src/lifetime.rs), and [checked counter tests](../crates/core/src/lifetime/tests.rs) |
| A generated owner borrow admits a complete exact Arc or Box pair or a present weak control. Exact IUnknown weak inputs use slot zero. A signed non-root weak input uses the catalog. Import acquires no credit. | [Wire](ComProof/Wire.lean) `checkOwnerBorrow` and `root_weak_owner_borrow` | [Owner borrow importers](../crates/core/src/owner_borrow.rs), [generated caller cases](../tests/com/integration-tests/borrowed_calls.rs), and [native C cases](../tests/com/integration-tests/fixtures/native-c-abi/native/caller.c) |
| A bound registration compares its signed root once. The host forwards the signed status, including +1, and the exact success credit. Typed acquisition preserves the supplied table. Erased acquisition selects the implementation’s `IUnknown` vtable at index zero on the original allocation. A separate raw importer can reject a complete proposal and release its credit once. | [Shared custody](ComProof/SharedCustody.lean) `bindRoot`, `BoundRoot.acquire`, `bound_factory_returns_implementation_iunknown`, `PublishFactory`, `settle_rejected_factory_transfer`, `SettleAt.no_replay` | [Factory result](../crates/core/src/factory_result.rs), [host acquisition](../crates/host/src/factory_acquisition.rs), [SDK acquisition](../crates/com/src/runtime/plugin.rs) |
| The weak-owner fixture checks its raw control word and reports its own error. Identity rejection consumes a present transfer at the original control. Generated weak results move the typed owner supplied by the implementation. | [Wire](ComProof/Wire.lean) `tryWeakFromRaw`, `weak_null_has_no_owner`, and `weak_identity_rejection_releases_weak` | [`testing::try_weak_from_raw`](../crates/core/src/testing.rs) and [generated weak fixture](../crates/idl/tests/fixtures/weak_shared.rs) |
| An explicit raw box import first checks the supplied vtable’s signed identity. The allocation’s interface lookup then selects its own exact table, reports a missing IID, or reports an incompatible digest. Either rejection of a complete box owes one drop at the original pair. | [Wire](ComProof/Wire.lean) `boxed_missing_identity_keeps_cleanup`, `boxed_identity_rejection_keeps_cleanup`, `implementation_table_rejection_keeps_boxed_cleanup`, `try_box_from_raw_preserves_selected_identity` | `ComBox::try_from_raw` in [boxed.rs](../crates/core/src/boxed.rs) |
| A matched shared layout needs only a count bound. A late buffer error keeps every prefix unpublished and records cleanup for a transferred owner. An inner call with one fresh forwarded output publishes only its checked count. | [Output](ComProof/Output.lean) `checkPrefix_matched`, `checkPrefix_ok_iff`, `checkPrefix_first_element_error`, `complete_success_iff`, `complete_first_buffer_error`, `complete_transferred_owner`, `method_error_skips_buffers`, `complete_native_owner_first_error`, `complete_native_owner_success`, and `forward_checked_count`. [Wire](ComProof/Wire.lean) models typed owner transfer with `completeNativeOwner` and also models checked raw conversions. | `PreparedOutput::acquire_from_call`, `PreparedOutput::convert_output` and `NcOutputWriter::forward` in [output.rs](../crates/core/src/output.rs), `safe_wrapper_method_body` in [interface.rs](../crates/idl/src/codegen/interface.rs). Actual settlement is exercised in [`boxed_return_drops_on_late_output_error`](../tests/com/integration-tests/support/output_completion_fixture.rs), [`unit_calls_and_malformed_storage`](../crates/idl/tests/fixtures/unit_values.rs), [generated borrowed-call cases](../tests/com/integration-tests/borrowed_calls.rs), and [`returned_weak_owner_drops_on_late_output_error`](../crates/idl/tests/fixtures/weak_shared.rs). |
| A late failure releases a typed shared result's original credit and frames other allocations. Successful publication preserves counts. The factory checks native status before converting the active result. The raw conversion fixture takes a pair directly. | [Shared custody](ComProof/SharedCustody.lean) `settle_typed_late_output`, `publish_typed_output`, `TransferStep.released_effect`, and `no_repeat_settlement` | [Generated caller](../crates/idl/src/codegen/interface.rs), [borrowed-call fixture](../tests/com/integration-tests/borrowed_calls.rs), and [raw conversion fixtures](../crates/core/src/testing.rs) |
| Each typed weak upgrade requests the handle’s fixed interface. Two calls on one live observer can publish two independent owners of the same view, even when the counts repeat. Terminal expiration skips lookup. | [Shared custody](ComProof/SharedCustody.lean) `FinishPromotion.from_acquisition`, `FinishPromotion.handoff_effect`, `FinishPromotion.rollback_effect`, `FinishPromotion.no_replay`, `typed_promotion_cannot_reject`, `interleaved_promotions_cannot_replay`, and `downgraded_observer_live_and_expired` | `ComWeak::upgrade` in [weak.rs](../crates/core/src/weak.rs), [promotion and rollback tests](../crates/core/src/lifetime/tests.rs), [alternate-table round trip](../tests/com/integration-tests/interface_wrappers.rs), and [cross-image invocation](../tests/com/integration-tests/plugin_abi_admission.rs) |
| A generated method can store, drop, or return a moved box. Returning or forwarding the same box preserves both incoming words and removes the sole owner from local cleanup. The caller publishes it after all companion buffers validate, or drops it once on the first error. | [Boxed](ComProof/Boxed.lean) `moved_pairs_settle_once`, `returned_input_leaves_locals`, `returned_input_published`, and `returned_input_released_on_buffer_error` | [Boxed owner](../crates/core/src/boxed.rs) with [stored and forwarded inputs](../tests/com/integration-tests/exclusive_com.rs) and [returned-input success and failure](../tests/com/integration-tests/foundation_values.rs) |
| Moving an owner requires an idle borrow tree. A tagged error leaves the success arm inactive. Rust fixtures check cross-call forwarding, storage across errors and exact drop counts. | [Boxed](ComProof/Boxed.lean) `owner_action_requires_idle`, `Step.transfer`, [Wire](ComProof/Wire.lean) `method_error_skips_success` | [`forwarded_owners_drop_or_remain_stored_after_error`](../tests/com/integration-tests/exclusive_com.rs), `safe_wrapper_method_body` in [interface.rs](../crates/idl/src/codegen/interface.rs) |
| Storing a moved box in the receiver can provide a reference for the receiver lifetime. An argument alone cannot. | [Borrow examples](ComProof/BorrowExamples.lean) and [Borrow](ComProof/Borrow.lean) `BorrowOrigin.result_within_receiver` | [Moved inputs and receiver borrows](../tests/com/integration-tests/exclusive_com.rs) and [input lifetime check](tests/fail/return_argument_borrow.rs) |
| The receiver reservation survives a present result. Method arguments end on return. | [Call dependencies](ComProof/BorrowCall.lean) `Return.present_matches`, `RustSteps.preserves_reservations`, `finish_needs_no_dependents` | `nested_result_borrows_receiver_and_releases_input` and `ordinary_result_borrows_static_owner` in [exclusive_com.rs](../tests/com/integration-tests/exclusive_com.rs) |
| A derived mutable borrow reaches both inherited child getters through its first base. | [Borrow examples](ComProof/BorrowExamples.lean) | `derived_mutable_borrow_uses_inherited_child_results` in [exclusive_com.rs](../tests/com/integration-tests/exclusive_com.rs) and [compiler probes](../tests/com/integration-tests/interface_wrapper_type_checks.rs) |

## Proof boundary

The correspondence is maintained by hand. Lean checks the model, and `rustc`
and the test suites independently check the probes and implementation. A
machine-checked link would require proving that the Rust implementation's
operations match the Lean transitions.

`Borrow.lean` checks the authority and dependency order of lawful borrows. The
model reserves the whole source when it is borrowed. It leaves lifetime inference,
disjoint-place borrowing and two-phase borrowing to rustc.
[Aeneas](https://github.com/AeneasVerif/aeneas#targeted-subset-and-current-limitations)
uses Rust's borrow discipline for its safe sequential translation. RustBelt
provides a [lifetime logic in Iris/Coq](https://people.mpi-sws.org/~dreyer/papers/rustbelt/paper.pdf).
Neither supplies a drop-in Lean proof of this native ownership and worker
contract.

`BorrowOrigin.result_matches_grant` recovers the declaration and live grant from a
result edge. The declaration fixes receiver access, fallibility and
successful cases. The selected case supplies its
access, threading evidence, IID and digest. The `NativeAccess` examples use
one method and three invocations. Ordinals 0 and 1 select Read and Edit
respectively. Ordinal 2 transfers the provider’s cloned credit once and
leaves the original owner live after release. An owning alternative
excludes the entire enum from borrowed inputs. The grant
binds the incoming object and table, the actual selected borrow source, and the
calling receiver to the invocation. Two slots can return different signed
facets at one child path. A second invocation of the same slot needs its own
grant. Receiver-bound results reserve the borrow taken on the receiver,
including an exclusive borrow through an inherited base slot.

[BorrowCall](ComProof/BorrowCall.lean) models invocations with stable edge
identities. Entry reserves the receiver and separately reborrows each
present interface argument according to its declared access. An absent
optional argument creates no edge. A source with shared readers permits
more readers. An exclusive reservation prevents other use until it ends.

Rust passes `ComMut<'_, I>` by value. Passing a named handle moves it.
Passing `arg.as_com_mut()` creates a shorter reborrow. Any workers using
a method argument must join before the provider returns. The caller can
then reuse a reborrowed argument even while a child result remains live.
A nested getter retains its own receiver, so the caller ends the inner
result before ending the outer one.

`Return` models a single initialized method result. A required borrow
needs a live pair. An optional getter can return absence. A declared
error can carry any status code, including zero. Absence and errors
release the receiver immediately. A plain getter has no recoverable
error path. Caller panics and non-returning provider violations are
outside the normal return model.

The single-tree [borrow examples](ComProof/BorrowExamples.lean) project
from a receiver or its fields. The multi-root call model also permits an
independent owner when the provider proves that it lives for the entire
receiver borrow. In `ordinary_result_borrows_static_owner`, an exclusive
receiver supplies a shared reference from a static owner. The result
requires both the receiver reservation and access to the actual owner.
Workers using the result must join before either dependency can end.
The implementation supplies physical aliasing guarantees across separate
roots, actual worker completion, and the no-unwind boundary.

The boxed proof assumes every valid route to the value derives from its sole
owner or a genuine reborrow. The transition system tracks that contractual
authority. A copied native address carries no authority. Generated Rust
bindings and native implementations still have to establish readable storage,
valid pointer provenance, exact layout and thread permissions. The shared
model checks transitions at their abstract linearization points and proves
shared-handle transfer weakening (`canTransferShared_weakens`) separately from
aggregate allocation counts. It leaves Rust atomic ordering and allocator
behavior to implementation validation. The [Miri ordering tests](../crates/core/src/lifetime/tests/ordering.rs)
check that final strong cleanup observes a retiring owner's payload write and
that final weak cleanup observes the destructor's allocation-only write.
Their Relaxed count polls order the test's two decrements without supplying
an independent acquire. The rollback proof covers the anchor up to the
implicit weak decrement. Rust borrows the actual weak token until
`ComWeak::upgrade(&self)` returns.

`SharedCustody.lean` applies count transitions at original object and control
addresses. The save custody proof begins with the fixed signed persistence
member admitted at registration. The live-class catalog check lets dispatch
use the live table, even when the registered table has another address. The
four nonzero graph entry bounds establish only the initial gate. Native
class framing additionally requires codec depth of at least four and admits
element and value allowances. The proof treats the resource checks
as premises of the retain step. The host opens the format after all discovery
writers have returned. The [graph regression tests](../tests/com/integration-tests/object_persistence.rs)
cover the second writer call, ordered pointer checks and file membership.
The custody theorem covers the original retained credit through dispatch.

A checked shared transfer starts with a credit declared for that
invocation and counted on the genuine shared header at the original address.
For promotion, a proof-only ledger keys the credit by the allocation lifetime
and the invocation ID. The CAS records the requested identity in a fresh entry.
Handoff and rollback consume that same entry and leave a terminal marker.
Ordinary strong and weak count changes and completion of destruction preserve
the ledger. Two concurrent calls to `weak.upgrade()` borrow the same
`ComWeak<T>` issued by downgrading an alternate strong view. Both handoffs select
the allocation’s own table for T. A third invocation acquires on a neighboring
allocation before either call and settles after both. Each of the three entries
then records its own completion. Once both promoted owners drop, a fresh call
on the original observer sees strong zero before lookup. A missing or stale request and
its rollback belong to the internal selector exercised by the raw tests.
The ledger proves attribution even when the same
numeric count state recurs. Each atomic count step frames every other
allocation. Implementation destructors may independently affect other allocations.

`PromotionTrace.pending_credits` starts with zero pending counts and an unused
ledger. At every reached snapshot, `PendingCredits` witnesses the finite set of
pending invocation keys. Each key belongs to the active epoch at its control.
Each allocation's pending count equals the number of those keys at that
control. Acquisition inserts its key, either lookup outcome removes that key
from the witness, and ordinary events preserve the witness. To start a trace
suffix with in-flight calls, `PromotionTrace.preserves_pending_credits` takes
that same accounting invariant as a premise in the fixed epoch context.
Attribution from an earlier CAS still needs a trace in which the specific
invocation starts unused. The F# examples check conservation after each event
and reject inconsistent snapshots, including a pending key from a stale
epoch with the same numeric count.

Rust uses the header's numeric atomics. Native tests check the backing
lifetime, cleanup and operation across images.

Root and granted facet modes come from Rust trait bounds or the native
implementation's signed guarantees. Lean checks the delivered mode against the exact
slot, and checks facet weakening and permission to send a borrowed reference to
a worker. The Local facet in the signed selection example is a same-place borrow
dependent on the Shared owner. Completion of an actual worker is
a premise of its join. A consuming boxed projection requires an
idle owner and may weaken the signed mode. The boxed traces keep one mode
fixed. Rust tests cover the combined worker transfer, projection and destruction.

`Wire.lean` uses one shape classifier for checked conversions from raw pairs.
A generated required borrow carries both words of the exact view declared by its
slot. For an optional borrowed result, tag zero
selects absence. The producer supplies tag zero or tag one and both words
of the selected view. The declared slot and its producer or borrow source establish
authority, as in
`same_pair_respects_declared_custody`. The checked raw identity predicate groups IID and signature errors. Dynamic
interface table lookup distinguishes a missing nominal IID from a stale digest.

The checked production owner-borrow importers use the slot's declared backing.
Arc and Box preserve a complete exact signed pair. A nonnull IUnknown weak control
has the slot-zero guarantee even when its value has expired. Other weak views
use signed lookup. These imports borrow the caller's existing custody. The
fixture helpers for aggregate transports exercise their own checked paths.

The [validation pass](../crates/host/src/persistence/graph_restore/validate.rs)
checks every record and completes the format before construction. The
[restore tests](../tests/com/integration-tests/two_phase_restore.rs) check
that malformed documents run zero application constructors. This is an
executable property outside the custody model.
[Reconstruction](../crates/host/src/persistence/graph_restore/rebuild.rs)
passes a scoped reader to each constructor. An owning shared field
retrieves an earlier definition and takes one credit. After a successful native
constructor callback, the host checks the raw owner pair and declared custody,
then checks its registered class before keeping the owner privately. The host
publishes a validated root after document checks and weak assignment. The Rust
facade checks the returned raw owner before its typed projection. The typed
completion model applies once the corresponding transfer has been established.
The graph tests exercise definition order, scope closure, deferred weak
assignment and cleanup.

Typed queries and erased factory projection start from the existing typed pair.
Dynamic selection consults the original allocation. Erasure substitutes the
implementation’s `IUnknown` vtable at index zero on that allocation. Each allocation publishes an implementation vtable per nominal IID
with its exact signature, including `IUnknown`. A successful query or
retention from a shared borrow adds one strong credit. The graph entry checks
types, objects, owning depth and codec depth before opening a format. Value
decoder accounting has its own budget. Discovery keeps the original IUnknown
pair for each shared definition and separately borrows the persistence projection.
The checked-retain model covers recoverable capacity refusal when cloning
a held strong or explicit weak credit. The separate downgrade model covers
successful weak issuance. Checked first issuance from a strong owner is
outside the current retain proof. Under the native contract this refusal returns
`NC_E_OUT_OF_RANGE`. Infallible retain and promotion retain their own behavior.
Erased factory projection moves its existing credit. Rust and C
supply the actual backing, metadata, code lifetime, and cleanup. The Rust
suites check those boundaries and these cases.

- Borrowed weak value decoding (`ComWeak::decode_value`) and concrete expired-allocation free checks. [`checked_weak_wire_preserves_expiration_and_rejects_wrong_contracts`](../tests/com/integration-tests/weak_com.rs), [`shared_identity_rejection_frees_the_final_expired_weak`](../crates/core/src/lifetime/tests/from_raw.rs).
- Weak release while the destructor holds the implicit weak, and competing explicit weak drops. [`last_explicit_weak_drop_during_destruction_keeps_storage_live`](../crates/core/src/lifetime/tests.rs), [`concurrent_explicit_weak_releases_free_once`](../crates/core/src/lifetime/tests.rs).
- Caller preparation and settlement of every moved input before a thunk
  returns. [`input_preparation_failure_settles_the_moved_owner_locally`](../tests/com/integration-tests/support/output_completion_fixture.rs), [`boxed_inputs_drop_on_early_rejection`](../tests/com/integration-tests/exclusive_com.rs).
- Exact signed lookup, acquisition without leaks, and rejected transfer release at the original address. [Shared lifetime tests](../crates/core/src/lifetime/tests.rs), [factory and typed transfer tests](../crates/core/src/factory_result.rs).
