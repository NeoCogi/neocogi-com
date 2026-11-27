# NeoCogi COM proofs

This Lean 4 project checks the Box-like COM ownership model used by ABI v4 WIP.
The [ABI specification](../docs/abi.md) describes the native implementation.

## Run the checks

From this directory, run:

```sh
lake build
python3 tests/run.py
```

Elan selects the Lean release in [lean-toolchain](lean-toolchain). The Lake
project uses Lean's standard library and treats warnings as errors. The
[Rust probes](tests/README.md) use installed Rust stable and 1.85.0, with
artifacts in a temporary directory. They compile and run positive examples and
require each invalid example to produce its expected diagnostic.

## Find the proof from the Rust code

The links below identify the Rust operations that correspond to the model.
The Lean files include Rust examples, theorem names beside the implementation
references, and the assumptions each comparison relies on. The Rust sources
point back to the named Lean definitions and theorems.

| Behavior | Lean statement | Rust implementation |
| --- | --- | --- |
| One usable whole-value writer in a valid ownership root | [Borrow](ComProof/Borrow.lean) `Step.preserves`, `writer_is_only_claim`, `Trace.shared_never_writes` | `ComBox::{as_com_ref, as_com_mut, query_ref, query_mut}` in [boxed.rs](../crates/core/src/boxed.rs), `ComRef` and `ComMut` in [ptr.rs](../crates/core/src/ptr.rs) |
| Ordinary return keeps its receiver loan active, even for a read-only child of an exclusive receiver | [Borrow](ComProof/Borrow.lean) `exclusive_source_suspends_lender`, `Step.native_return_preserves` | `safe_wrapper_method_body` in [interface.rs](../crates/idl/src/codegen/interface.rs), `Container::child_read` in [exclusive_com.rs](../tests/com/integration-tests/exclusive_com.rs) |
| An owner cannot move or drop until dependent loans end | [Boxed](ComProof/Boxed.lean) `owner_action_requires_idle`, `destroyed_is_terminal` | Consuming `ComBox::{into_raw, query}`, its `Drop` in [boxed.rs](../crates/core/src/boxed.rs), and `NcBoxedLifetimeState::release` in [lifetime.rs](../crates/core/src/lifetime.rs) |
| A read loan needs Sync to move to a worker. An exclusive loan needs Send. A visitor waits for its nested worker. | [Borrow](ComProof/Borrow.lean) `read_worker_requires_sync`, `writing_worker_checks_returned_permission`, `ending_exclusive` and the [example traces](ComProof/BorrowExamples.lean) | `Send` implementations in [ptr.rs](../crates/core/src/ptr.rs) and the `scoped_mutable_result_holds_field_guard_through_joined_worker` test in [exclusive_com.rs](../tests/com/integration-tests/exclusive_com.rs) |
| Shared counts stay bounded. Strong zero stays terminal. The implicit weak retains storage through destruction. | [Shared](ComProof/Shared.lean) `published_bounds`, `terminal_zero`, `destructor_retains_storage`, `finish_destruction_releases_implicit_weak` | `retain` and `NcSharedLifetimeState::{release, weak_release}` in [lifetime.rs](../crates/core/src/lifetime.rs) |
| Weak promotion acquires before lookup and either transfers or releases that owner | [Shared](ComProof/Shared.lean) `acquisition_adds_pending_owner`, `successful_lookup_transfers_acquired_owner`, `failed_lookup_releases_acquired_owner` | `NcSharedLifetimeState::upgrade` in [lifetime.rs](../crates/core/src/lifetime.rs), `WeakComPtr::upgrade` in [weak.rs](../crates/core/src/weak.rs) |
| A checked result validates status, pair shape and exact identity before adoption | [Wire](ComProof/Wire.lean) `inspectPair`, `completeResult`, `checked_absence_iff_successful_optional_null` | `ComRaw` in [raw_handle.rs](../crates/core/src/raw_handle.rs), checked constructors and `raw::__nc_validate_iunknown_interface` in [ptr.rs](../crates/core/src/ptr.rs), `safe_wrapper_method_body` in [interface.rs](../crates/idl/src/codegen/interface.rs) |
| A rejected present transfer releases its declared owner. Boxed adoption uses canonical dispatch. | [Wire](ComProof/Wire.lean) `owned_identity_rejection_keeps_declared_policy`, `boxed_adoption_uses_canonical_table`, `canonical_rejection_keeps_boxed_cleanup` | `ComPtr::__nc_from_raw_owned_checked` in [ptr.rs](../crates/core/src/ptr.rs), `ComBox::__nc_from_raw_owned_checked` in [boxed.rs](../crates/core/src/boxed.rs) |
| Consuming slots clear on success and restore their exact original words on failure | [Wire](ComProof/Wire.lean) `owner_success_iff_all_slots_cleared`, `owner_failure_iff_all_original_pairs_returned` | `expand_parts` and `safe_wrapper_method_body` in [interface.rs](../crates/idl/src/codegen/interface.rs), with rejection and retry cases in [exclusive_com.rs](../tests/com/integration-tests/exclusive_com.rs) |
| A successful scoped call delivers once. Native error requires zero deliveries. | [Wire](ComProof/Wire.lean) `recordDelivery`, `visitor_success_iff_one_checked_delivery`, `visitor_failure_iff_zero_deliveries` | `VisitorState::deliver` and `run_visitor` in [scoped_result.rs](../crates/core/src/scoped_result.rs) |

## Proof boundary

The correspondence is maintained by hand. Lean checks the model, and `rustc`
and the test suites independently check the probes and implementation. A
machine-checked link would require proving that the Rust implementation's
operations match the Lean transitions.

`Borrow.lean` is a standalone model of the scoped Rust borrowing rules this ABI
needs. Rustc still supplies lifetime inference. The model reserves the whole
source when lending and does not enumerate all of Rust's legal disjoint-place
or two-phase borrow patterns. [Aeneas](https://github.com/AeneasVerif/aeneas#targeted-subset-and-current-limitations)
uses Rust's borrow discipline for its safe sequential translation. RustBelt
provides a [lifetime logic in Iris/Coq](https://people.mpi-sws.org/~dreyer/papers/rustbelt/paper.pdf).
Neither supplies a drop-in Lean proof of this native ownership and worker
contract.

The boxed proof assumes every valid route to the value derives from its sole
owner or a genuine reborrow. The transition system tracks that contractual
authority. A copied native address carries no authority. Generated Rust
bindings and native implementations still have to establish readable storage,
valid pointer provenance, exact layout and callback threading. The shared
model checks transitions at their abstract linearization points. It leaves
Rust atomic ordering and allocator behavior to implementation validation.
Worker completion remains a premise of a join. The proof does not establish
scheduler progress or verify an arbitrary native plugin.
