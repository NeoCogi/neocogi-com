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
same ABI v4 models as the Lean project. Run it from the repository root with
the .NET SDK.

```sh
dotnet fsi --warnaserror+ --exec proof/ABI_V4_CONSTRAINTS.fsx
```

| Lean model | What the F# examples check |
| --- | --- |
| [Wire](ComProof/Wire.lean) and [Output](ComProof/Output.lean) | Status gating, two-word transport for borrowed references and owners, checked conversion from raw pairs, the scoped delivery protocol, preservation of a transferred view or its cleanup obligation, and grouped output publication after the first-result and prefix checks |
| [Borrow](ComProof/Borrow.lean), [Borrow examples](ComProof/BorrowExamples.lean), and [Boxed](ComProof/Boxed.lean) | Evidence for each declared result and its actual lender, the order in which borrowers and workers can enter and finish, retained progress after a scoped edge ends, and transfer or destruction of an idle boxed owner |
| [Shared](ComProof/Shared.lean) and [Shared custody](ComProof/SharedCustody.lean) | Bounded local counts and terminal expiration, allocation-indexed weak acquisition, signed selection and budget gates, typed and erased result settlement, and one-time promotion completion across interleavings |

The script evaluates wire and output decisions and checks each transition or
supplied evidence record in the example traces. Lean proves the stated
properties for every input or trace satisfying its premises. The
correspondence between the models is maintained by hand.

Both models use symbolic addresses and assume live storage, readable active
fields, the provider's actual lender or transferred ownership credit, exact
catalog metadata, and signed thread permissions. A generated borrowed
reference carries the signed pair declared by its slot. An optional borrowed
reference or shared owner encodes absence in both words. A half-null or inexact typed pair
violates the slot's producer contract. Checked raw conversions reject incomplete
pairs before reading interface metadata. The [proof boundary](#proof-boundary)
lists the Rust obligations, including
pointer validity and layout, lexical scope, and atomic ordering. The native
tests exercise the Rust implementation.

The F# traces use Lean's current boundaries. Shared count operations use a
local snapshot except where [Shared custody](ComProof/SharedCustody.lean)
indexes them by allocation. Raw factory rejection models one release, and the
catalog supplies canonical selection as a premise. The borrow model checks
ordinary results and scoped relays using the lender and nesting rules in
[Borrow](ComProof/Borrow.lean).

## Find the proof from the Rust code

The links below identify the Rust operations that correspond to the model.
The Lean files include short Rust excerpts, theorem names beside their source
references, and the assumptions each comparison relies on. The Rust sources
point back to the named Lean definitions and theorems.

| Behavior | Lean statement | Rust implementation |
| --- | --- | --- |
| A usable whole-value writer excludes every other live claim in the same valid tree | [Borrow](ComProof/Borrow.lean) `Step.preserves`, `writer_is_only_claim`, `Trace.shared_never_writes` | `ComBox::{as_com_ref, as_com_mut, query_ref, query_mut}` in [boxed.rs](../crates/core/src/boxed.rs), `ComRef` and `ComMut` in [arc.rs](../crates/core/src/arc.rs) |
| An acquired ordinary result keeps the receiver borrowed, even for a read-only child of an exclusive receiver | [Borrow](ComProof/Borrow.lean) `exclusive_source_suspends_lender` and the [example traces](ComProof/BorrowExamples.lean) | `safe_wrapper_method_body` in [interface.rs](../crates/idl/src/codegen/interface.rs), `Container::child_read` in [exclusive_com.rs](../tests/com/integration-tests/exclusive_com.rs) |
| An owner cannot move or drop until dependent borrows end | [Boxed](ComProof/Boxed.lean) `owner_action_requires_idle`, `destroyed_is_terminal` | Consuming `ComBox::{into_raw, query}`, its `Drop` in [boxed.rs](../crates/core/src/boxed.rs), and `NcBoxedLifetimeState::release` in [lifetime.rs](../crates/core/src/lifetime.rs) |
| A direct reborrow keeps its interface mode. Same-place selection may weaken it. A result edge recovers its exact declaring slot, invocation, lender, access and delivery. | [Borrow](ComProof/Borrow.lean) `BorrowOrigin.same_place`, `BorrowOrigin.result_matches_grant`, `read_worker_requires_sync`, `writing_worker_checks_returned_permission` and the [example traces](ComProof/BorrowExamples.lean) | `Send` in [arc.rs](../crates/core/src/arc.rs) and `ComBox::query_ref` in [boxed.rs](../crates/core/src/boxed.rs), [`local_shared_owner_lends_two_interfaces_from_one_boxed_child`](../tests/com/integration-tests/exclusive_com.rs) and [`scoped_mutable_result_holds_field_guard_through_joined_worker`](../tests/com/integration-tests/exclusive_com.rs) and the [generated compiler checks](../tests/com/integration-tests/interface_wrapper_type_checks.rs) |
| Reachable borrows retain their issuance evidence. A callback returns only after workers using its reference finish. Shared siblings can end independently. | [Borrow](ComProof/Borrow.lean) `Valid`, `Trace.preserves`, `finishing_with_live_read_child`, [Boxed](ComProof/Boxed.lean) `reachable_borrows_valid`, and [shared callback examples](ComProof/BorrowExamples.lean) | [Compiler probes for workers using a reference from the callback](../tests/com/integration-tests/interface_wrapper_type_checks.rs) and the [standard Rust example for an independent sibling](ComProof/BorrowExamples.lean) |
| Shared counts stay bounded. Strong zero stays terminal. The implicit weak retains storage through destruction. | [Shared](ComProof/Shared.lean) `published_bounds`, `terminal_zero`, `destructor_retains_storage`, `finish_destruction_releases_implicit_weak` | `retain` and `NcSharedLifetimeState::{release, weak_release}` in [lifetime.rs](../crates/core/src/lifetime.rs) |
| Shared selection checks the exact view before retaining. A failed selection leaves the count unchanged. Two Face facets retain and discard credits through one shared header. Clone and exact query retain once and preserve the view. Support checks preserve counts. | [Wire](ComProof/Wire.lean) `selected_view_keeps_origin`, [Shared](ComProof/Shared.lean) `rejected_selection_leaves_counts_unchanged`, `successful_query_retains_original`, `clone_retains_original_view`, `same_exact_query_retains_without_lookup`, `support_keeps_state`, and [Shared custody](ComProof/SharedCustody.lean) `face_views_share_one_owner_domain` | `ComArc::clone`, `query`, `supports_interface_id` in [arc.rs](../crates/core/src/arc.rs) and the [`testing::select_shared` fixture](../crates/core/src/testing.rs) use the common header in [lifetime.rs](../crates/core/src/lifetime.rs). |
| Signed strong and weak queries can weaken permissions; `ComArc`/`ComWeak` transfer requires both `Send` and `Sync` while `as_com_ref` uses `Sync`. Each successful query acquires an independent owner of the same allocation. Downgrade retains the same control. Weak selection also works after expiration. | [Shared](ComProof/Shared.lean) `canTransferShared`, `canTransferShared_weakens`, `canTransferShared_implies_canSend`, `downgrade_retains_same_control`, and [Shared custody](ComProof/SharedCustody.lean) `expired_weak_query_preserves_control` | [`ComArc::query`](../crates/core/src/arc.rs), [`ComWeak::query`](../crates/core/src/weak.rs), [provider worker promotion](../tests/com/integration-tests/provider_state.rs#L109), [`final_shared_weak_frees_the_expired_allocation_on_another_thread`](../crates/core/src/lifetime/tests.rs) |
| Weak promotion competes with last release and acquires before lookup. A final rollback retains a weak anchor through the implicit weak decrement. | [Shared](ComProof/Shared.lean) `acquisition_adds_pending_owner`, `successful_lookup_transfers_acquired_owner`, `failed_lookup_releases_acquired_owner`, `rollback_destruction_retains_weak_anchor`, `last_release_races_with_promotion` | `NcSharedLifetimeState::upgrade` in [lifetime.rs](../crates/core/src/lifetime.rs), `ComWeak::upgrade` in [weak.rs](../crates/core/src/weak.rs) |
| An optional typed slot writes two null words for absence or preserves both words of a present pair. Checked raw conversions reject missing words before reading identity. | [Wire](ComProof/Wire.lean) `optional_wire_shape`, `optional_absence_iff_null_object`, `try_into_present_preserves_words`, and `raw_selection_half_null_ignores_catalog` | `ComRaw` in [raw_handle.rs](../crates/core/src/raw_handle.rs), and `from_optional_raw` and checked `try_from_raw` in [arc.rs](../crates/core/src/arc.rs) |
| A persistence factory receives its declared required reference, preserving the exact pair. A live empty child list still supplies both words. Reading a child with `get` clones the chosen child's original view once. | [Wire](ComProof/Wire.lean) `BorrowedSlot.select`, `BorrowedSlot.selected_preserves_words`, and [Shared](ComProof/Shared.lean) `clone_retains_original_view` | [Built-in factory thunk](../crates/com/src/persistence/providers.rs), [restore frame](../crates/host/src/persistence/factory_registry.rs), and [child-list adapter](../crates/host/src/persistence/children.rs) |
| An ordinary borrowed result is read only on successful status. A present result carries the original pair, its declared access, and no ownership effect. Exact identity and lender authority are producer premises. | [Wire](ComProof/Wire.lean) `failed_status_skips_result_reader`, `borrowed_absence_iff_successful_null_pair`, `borrowed_result_preserves_words_and_identity`, and `borrowed_result_has_no_owned_effect` | `from_raw` and `from_optional_raw` in [arc.rs](../crates/core/src/arc.rs), `safe_wrapper_method_body` in [interface.rs](../crates/idl/src/codegen/interface.rs) |
| Generated owning results and host restore transfer an existing typed owner. Negative status skips the result. On success an optional shared owner moves its existing credit, or two null words select absence. Both outcomes complete companion buffers. | [Wire](ComProof/Wire.lean) `completeNativeOwner`, `typed_owner_error_ignores_output`, `optional_owner_absence_iff`, `required_owner_never_absent`, `typed_owner_success_preserves_transfer`, and [Output](ComProof/Output.lean) `complete_native_owner_absent` | Owning result publication and completion in [interface.rs](../crates/idl/src/codegen/interface.rs), [host restore](../crates/host/src/api/persistence.rs), [native C test](../tests/com/integration-tests/fixtures/native-c-abi/native/caller.c), and [companion-output regression](../tests/com/integration-tests/borrowed_calls.rs) |
| A thunk passes a present receiver address to storage recovery. A provider can still reject a conflicting borrow. | [Wire](ComProof/Wire.lean) `missing_receiver_skips_storage` and `present_receiver_passes_original_address` | [Generated thunk](../crates/idl/src/codegen/interface.rs), [boxed storage](../crates/com/src/object/storage.rs), and [scoped gate](../crates/core/src/serialization/scope.rs) |
| A fixture raw weak lender check establishes the exact control or returns an error. Successful typed decode and expired query return one weak credit on the original control, with no strong count change. Budget or lookup rejection leaves every count unchanged. | [Shared](ComProof/Shared.lean) `weakLenderFromRaw`, and [Shared custody](ComProof/SharedCustody.lean) `DecodeWeak`, `QueryWeak`, `QueryWeak.exact_identity`, `WeakAcquisition.acquired_effect`, `WeakAcquisition.rejected_effect`, and `expired_weak_query_preserves_control` | [`testing::weak_lender_from_raw`](../crates/core/src/testing.rs), `ComWeak::query` in [weak.rs](../crates/core/src/weak.rs), weak decoding in [value.rs](../crates/core/src/value.rs), and [expired weak query regression](../crates/core/src/lifetime/tests.rs#L417) |
| The factory checks status, both words and exact identity. The shared-owner fixture checks its raw pair directly. Complete rejection releases the transferred credit at its original allocation. Converting a raw lender returns the original exact pair or an error. A shared field decoder and the unsafe clone entry acquire one credit from the established pair. | [Wire](ComProof/Wire.lean) `trySharedFromRaw`, `malformed_shared_has_no_custody`, `rejected_shared_releases_original` and [Shared](ComProof/Shared.lean) `shared_lender_from_raw_preserves_words`, `incomplete_input_cannot_supply_lender`, `shared_lender_retains_original` | `NcFactoryResult` in [factory_result.rs](../crates/core/src/factory_result.rs), `testing::{try_shared_from_raw, shared_lender_from_raw, clone_shared_from_raw}` in [testing.rs](../crates/core/src/testing.rs) and shared `ComValue::decode_value` in [value.rs](../crates/core/src/value.rs) |
| Save borrows the caller's root. Budget refusal leaves counts unchanged even at capacity. Selection of the active frame's persistence projection adds one credit. | [Shared](ComProof/Shared.lean) `selectSaveRoot`, `persistence_budget_refusal_skips_retain`, `persistence_budget_refusal_at_capacity`, `persistence_frame_retains_projection_once` | [Persistence call contract](../crates/core/src/runtime_abi/persistence.rs) and [root save](../crates/host/src/persistence/save_object_tree.rs) |
| A negative native factory status skips the owner arm. Every nonnegative status, including code 1, selects the owner. Complete rejection owes one release at the original allocation. Host forwarding preserves both words. Erased selection moves the same credit or releases it on failure. | [Wire](ComProof/Wire.lean) `completeNativeFactory`, `negative_factory_skips_output`, `factory_code_one_reads_owner`, `factory_identity_rejection_has_one_owner`, `accepted_factory_forward_preserves_record`, `successful_factory_projection_preserves_owner` and `failed_factory_projection_releases_original`, and [Shared custody](ComProof/SharedCustody.lean) `settle_rejected_factory_transfer` and `settle_erased_factory_projection` | `NcFactoryResult::{__nc_complete, __nc_complete_typed, __nc_complete_erased, __nc_from_validated_raw}` in [factory_result.rs](../crates/core/src/factory_result.rs), [host acquisition](../crates/host/src/factory_acquisition.rs) and [SDK acquisition](../crates/com/src/runtime/plugin.rs) |
| The weak-owner fixture checks its raw control word and reports its own error. Identity rejection consumes a present transfer at the original control. Generated weak results move the typed owner supplied by the provider. | [Wire](ComProof/Wire.lean) `tryWeakFromRaw`, `weak_null_has_no_owner`, and `weak_identity_rejection_releases_weak` | [Checked weak conversion](../crates/core/src/testing.rs#L29) and [generated weak fixture](../crates/idl/tests/fixtures/weak_shared.rs) |
| A boxed transfer with missing or wrong identity owes its declared boxed cleanup. Successful checked conversion selects the exact canonical table. | [Wire](ComProof/Wire.lean) `boxed_missing_identity_keeps_cleanup`, `boxed_identity_rejection_keeps_cleanup`, `try_box_from_raw_preserves_selected_identity` | `ComBox::try_from_raw` in [boxed.rs](../crates/core/src/boxed.rs) |
| A late buffer error keeps every prefix unpublished and records cleanup for a transferred owner. An inner call with one fresh forwarded output publishes only its checked count. | [Output](ComProof/Output.lean) `acquirePrefix_ok_iff`, `acquirePrefix_first_element_error`, `complete_success_iff`, `complete_first_buffer_error`, `complete_transferred_owner`, `complete_native_owner_error`, `complete_native_owner_first_error`, `complete_native_owner_success`, and `forward_checked_count`. [Wire](ComProof/Wire.lean) models typed owner transfer with `completeNativeOwner` and also models checked raw conversions. | `PreparedOutput::convert_output` and `NcOutputWriter::forward` in [output.rs](../crates/core/src/output.rs), `safe_wrapper_method_body` in [interface.rs](../crates/idl/src/codegen/interface.rs). Actual settlement is exercised in [`boxed_return_drops_on_late_output_error`](../tests/com/integration-tests/support/output_completion_fixture.rs), [`unit_calls_and_malformed_storage`](../crates/idl/tests/fixtures/unit_values.rs), [generated borrowed-call cases](../tests/com/integration-tests/borrowed_calls.rs), and [`returned_weak_owner_drops_on_late_output_error`](../crates/idl/tests/fixtures/weak_shared.rs). |
| A late failure releases a typed shared result's original credit and frames other allocations. Successful publication preserves counts. The factory checks native status before converting the active result. The raw conversion fixture takes a pair directly. | [Shared custody](ComProof/SharedCustody.lean) `settle_typed_late_output`, `publish_typed_output`, `TransferStep.released_effect`, and `no_repeat_settlement` | [Generated caller](../crates/idl/src/codegen/interface.rs), [borrowed-call fixture](../tests/com/integration-tests/borrowed_calls.rs), and [raw conversion fixtures](../crates/core/src/testing.rs) |
| A promotion completion settles the credit from its own CAS at most once, even when two calls borrow one weak on the same control and the numerical counts repeat. Terminal expiration never negotiates. A final rollback keeps the weak anchor through destruction. | [Shared custody](ComProof/SharedCustody.lean) `FinishPromotion.from_acquisition`, `FinishPromotion.handoff_effect`, `FinishPromotion.rollback_effect`, `FinishPromotion.no_replay`, `interleaved_promotions_cannot_replay`, `expired_cannot_negotiate`, and `FinishPromotion.rollback_retains_weak_anchor` | `ComWeak::upgrade` in [weak.rs](../crates/core/src/weak.rs), [promotion and rollback tests](../crates/core/src/lifetime/tests.rs), and [cross-image invocation](../tests/com/integration-tests/plugin_abi_generation.rs) |
| Converting a raw boxed input requires both words and selects the canonical table. An incomplete moved input carries no credit, while another genuine transfer still owes its drop on rejected entry. | [Wire](ComProof/Wire.lean) `tryBoxFromRaw`, `try_box_from_raw_uses_canonical_table`, `boxed_identity_rejection_keeps_cleanup` and [Boxed](ComProof/Boxed.lean) `malformed_moved_input_preserves_other_cleanup` | `ComBox::try_from_raw` in [boxed.rs](../crates/core/src/boxed.rs), `boxed_inputs_drop_on_early_rejection` in [exclusive_com.rs](../tests/com/integration-tests/exclusive_com.rs) |
| Moving an owner requires an idle borrow tree, and a caller checks result status before reading output; cross-call forwarding, storage across errors, and exact drop counts are established by the generated Rust fixtures. | [Boxed](ComProof/Boxed.lean) `owner_action_requires_idle`, `Step.transfer`, [Wire](ComProof/Wire.lean) `failed_result_ignores_output` | [`forwarded_owners_drop_or_remain_stored_after_error`](../tests/com/integration-tests/exclusive_com.rs), `safe_wrapper_method_body` in [interface.rs](../crates/idl/src/codegen/interface.rs) |
| A moved input can supply a receiver-bound borrow after being stored or a scoped borrow while still local. | [Borrow examples](ComProof/BorrowExamples.lean) | `moved_inputs_support_receiver_and_scoped_borrows` in [exclusive_com.rs](../tests/com/integration-tests/exclusive_com.rs) |
| The wrapper runs the scoped callback when the first delivery supplies an exact, live reference. Absence consumes the first entry. A duplicate creates no reference and overrides the first outcome. | [Borrow](ComProof/Borrow.lean) `Step.enter_fresh`, `Trace.no_reentry`, `BorrowOrigin.result_matches_grant`, and [Wire](ComProof/Wire.lean) `callback_success_iff_one_delivery`, `later_delivery_skips_borrow`, and `replay_duplicate` | `CallbackState::deliver` and `run_callback` in [scoped_result.rs](../crates/core/src/scoped_result.rs) |
| A derived mutable borrow reaches an ordinary or scoped lender through its first base. | [Borrow examples](ComProof/BorrowExamples.lean) | Runtime test in [exclusive_com.rs](../tests/com/integration-tests/exclusive_com.rs) and compiler probes in [interface_wrapper_type_checks.rs](../tests/com/integration-tests/interface_wrapper_type_checks.rs) |

## Proof boundary

The correspondence is maintained by hand. Lean checks the model, and `rustc`
and the test suites independently check the probes and implementation. A
machine-checked link would require proving that the Rust implementation's
operations match the Lean transitions.

`Borrow.lean` checks the authority and dependency order of lawful borrows. The
model reserves the whole source when lending. It leaves lifetime inference,
disjoint-place borrowing and two-phase borrowing to rustc.
[Aeneas](https://github.com/AeneasVerif/aeneas#targeted-subset-and-current-limitations)
uses Rust's borrow discipline for its safe sequential translation. RustBelt
provides a [lifetime logic in Iris/Coq](https://people.mpi-sws.org/~dreyer/papers/rustbelt/paper.pdf).
Neither supplies a drop-in Lean proof of this native ownership and worker
contract.

`BorrowOrigin.result_matches_grant` recovers the declaration and live grant from a
result edge. The declaration supplies the expected IID and digest. The grant
binds the incoming object and table, the actual selected lender, and the
calling receiver to the invocation. Two slots can return different signed
facets at one child path. A second invocation of the same slot needs its own
grant. Receiver-bound results reserve the borrow taken on the receiver,
including the inherited callback through an exclusive first base.

A scoped result lent through an independent guard starts from that guard's tree.
The Local receiver and mutex-held Shared owner in
[`local_receiver_lends_an_independently_owned_facet_of_its_allocation`](../tests/com/integration-tests/exclusive_com.rs)
name the same object and have separate authority roots. The provider supplies
the live grant and available root access. One trace can retain a Shared guard
as the parent of a selected Local facet and its callback. Root checks preserve
the actual guard's access, place and signed mode. A guarded exclusive child
of a shared receiver borrows through the tree of its live guard.
The guarded child fixture holds a Local parent guard, projects its boxed
child, and reborrows that reference for the callback. The
Lean trace keeps both edges live through the callback and the joined worker.
A different child place or a different object occupying the same place
cannot stand in for the live projection. The writer exclusion theorem
applies to one tree. Cross-root aliasing, native lender liveness, and Rust's
lexical worker scopes remain implementation premises.

`Borrow.Step` uses the Wire first-entry transition to install the scoped
borrow when the callback begins.
Its invocation progress survives removal of that edge. A duplicate or failing
status can reject the call later, after the first callback and its worker have run.
Native invocations have distinct keys. The trace follows the authority tree
of the lender and keeps that invocation's progress throughout the call.
Native callback nesting follows the call stack. The generated ordinary
caller publishes one reference when the call succeeds with a present result
and supplies one modeled result event per invocation. Failure and absence
supply no reference. The caller can reborrow the published reference. Only
scoped entry uses the modeled invocation ledger.

The boxed proof assumes every valid route to the value derives from its sole
owner or a genuine reborrow. The transition system tracks that contractual
authority. A copied native address carries no authority. Generated Rust
bindings and native implementations still have to establish readable storage,
valid pointer provenance, exact layout and callback threading. The shared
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

`SharedCustody.lean` applies count transitions at canonical object and control
addresses. A checked shared transfer starts with a credit declared for that
invocation and counted on the genuine shared header at the original address.
For promotion, a proof-only ledger keys the credit by the allocation lifetime
and the invocation ID. The CAS records the requested identity in a fresh entry.
Handoff and rollback consume that same entry and leave a terminal marker.
Ordinary strong and weak count changes and completion of destruction preserve
the ledger. Two concurrent invocations can borrow one explicit weak token.
The ledger proves attribution even when the same
numeric count state recurs. Each atomic count step frames every other
allocation. Provider destructors may independently affect other allocations.
Rust uses the header's numeric atomics. Native tests check the backing
lifetime, cleanup and operation across images.

Root and granted facet modes come from Rust trait bounds or the native
provider's signed guarantees. Lean checks the delivered mode against the exact
slot, and checks facet weakening and permission to send a borrowed reference to
a worker. The Local facet in the signed selection example is a same-place borrow
dependent on the Shared owner. Completion of an actual worker is
a premise of its join. A consuming boxed projection requires an
idle owner and may weaken the signed mode. The boxed traces keep one mode
fixed. Rust tests cover the combined worker transfer, projection and destruction.

`Wire.lean` uses one shape classifier for checked conversions from raw pairs.
A generated required borrow carries both words of the exact view declared by its
slot. For an optional ordinary result or scoped delivery, a null object word
selects absence. The producer supplies two null words for absence or both words
of the selected view. The declared slot and its producer or lender establish
authority, as in
`same_pair_respects_declared_custody`. The model groups IID and signature
mismatches, and Rust checks their separate statuses.

The restore frame lends its ordered children through a call-local `IObjectChildren`
adapter. The bare pair is the required input even for a leaf, where the
list has zero entries. The frame keeps the stored owners live through the
factory call. `BorrowedSlot.selected_preserves_words` covers the borrowed pair
and `clone_retains_original_view` covers the independent owner returned by `get`.
The host tests check the adapter's lifetime, child order, and cleanup.

Typed queries and erased factory projection start from the existing typed pair.
Canonical lookup uses its original allocation and substitutes only the
selected table. Each immutable catalog has a canonical table per nominal IID
with its exact signature, including `IUnknown`. A successful query or
retainable-lender acquisition adds one strong credit. Persistence borrows
the caller's existing owner to check and charge the root budget. The active
frame acquires the exact persistence projection after the writer opens.
Erased factory projection moves its existing credit. Rust and C
supply the actual backing, metadata, code lifetime, and cleanup. The Rust
suites check those boundaries and these cases.

- Borrowed weak value decoding (`ComWeak::decode_value`) and concrete expired-allocation free checks. [`checked_weak_wire_preserves_expiration_and_rejects_wrong_contracts`](../tests/com/integration-tests/weak_com.rs), [expired weak rejection](../crates/core/src/lifetime/tests/from_raw.rs#L83).
- Weak release while the destructor holds the implicit weak, and competing explicit weak drops. [Core lifetime regressions](../crates/core/src/lifetime/tests.rs#L280).
- Caller preparation and settlement of every moved input before a thunk
  returns. [Preparation fixture](../tests/com/integration-tests/support/output_completion_fixture.rs#L153), [thunk fixture](../tests/com/integration-tests/exclusive_com.rs#L468).
- Exact signed lookup, acquisition without leaks, and rejected transfer release at the original address. [Shared lifetime tests](../crates/core/src/lifetime/tests.rs), [factory and typed transfer tests](../crates/core/src/factory_result.rs).
