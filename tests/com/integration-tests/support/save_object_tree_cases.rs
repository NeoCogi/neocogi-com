//! Real runtime cycle identity, ordering, provider failures and destruction.

use neocogi_com_serialization::ncb as binary;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use neocogi_com_sdk::{
    com_object, ComInterface, ComArc, ComRaw, ComWeak, IUnknown, IUnknownVTable, INcBytesAbi, NcAbiDigest, NcBytes, NcGuid, NcInterfaceId,
    NcRawSharedLender, NcStatus, NC_E_ABI_VERSION, NC_E_BUSY, NC_E_INVALID_ARG, NC_E_NOINTERFACE, NC_E_NOT_FOUND, NC_E_OUT_OF_RANGE, NC_E_POINTER,
};
use neocogi_com_sdk::persistence::{IPersistable, IPersistableAbi, IPersistableVtblFor, Limits, SavedObject};

// A valid exact IUnknown table copy for generated common-header allocations.
// It changes dispatch storage, with identical lifecycle methods and identity.
static ALTERNATE: IUnknownVTable = IUnknownVTable {
    interface_id: &<IUnknown as ComInterface>::INTERFACE_ID,
};

// Test-only view of the qualified internal header layout. No production
// introspection API is needed for this capacity witness.
#[cfg(not(miri))]
#[repr(C)]
struct CounterLayout {
    type_info: *const neocogi_com_sdk::lifetime::NcObjectTypeInfo,
    strong: std::sync::atomic::AtomicUsize,
    weak: std::sync::atomic::AtomicUsize,
}

#[cfg(not(miri))]
fn strong_count(owner: &ComArc<IUnknown>) -> &std::sync::atomic::AtomicUsize {
    assert_eq!(core::mem::size_of::<CounterLayout>(), core::mem::size_of::<neocogi_com_sdk::lifetime::NcSharedLifetimeState>());
    assert_eq!(core::mem::align_of::<CounterLayout>(), core::mem::align_of::<neocogi_com_sdk::lifetime::NcSharedLifetimeState>());
    let header = owner.as_raw().object.cast::<CounterLayout>();
    // SAFETY: The fixture's own generated root has the ABI's type-info pointer
    // followed by two initialized pointer-width atomics. The owner retains it.
    unsafe { &*core::ptr::addr_of!((*header).strong) }
}

/// Legal alternate exact IUnknown view transfers the same retained allocation.
fn alternate(owner: ComArc<IUnknown>) -> ComArc<IUnknown> {
    let mut raw = owner.into_raw();
    assert_ne!(raw.view.vtable, &ALTERNATE as *const _);
    raw.view.vtable = &ALTERNATE;
    // SAFETY: This exact duplicate table supports the same generated allocation.
    // No ownership changed: the input's one strong reference is transferred.
    unsafe { ComArc::from_raw_owned(raw) }.unwrap()
}

/// Exhaustive injected getter boundary; all other operations retain real behavior.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    /// Child count getter.
    Count,
    /// State object acquisition.
    State,
    /// Indexed child acquisition, permitting failure after earlier child completion.
    Child(usize),
    /// Type identifier after the child count is admitted.
    Type,
    /// Schema version after type identification.
    Schema,
    /// Failure while obtaining state length from its nested byte provider.
    BytesLen,
    /// Failure while copying the admitted nested provider bytes.
    BytesCopy,
    /// Foreign length beyond a sequence count even with permissive limits.
    BytesOversize,
    /// State copy probe for a complete multi-chunk read.
    ObserveChunks,
    /// State copy probe that fails during the second chunk.
    RefuseSecondChunk,
}

/// External observers use Cells because provider calls update counters through &self.
/// They observe work/drop independently of the provider and capture ownership.
#[derive(Default)]
struct Metrics {
    /// Child-count implementation entries.
    count: Cell<usize>,
    /// State acquisition entries.
    state: Cell<usize>,
    /// Indexed child implementation entries.
    child: Cell<usize>,
    /// Final type getter entries.
    type_id: Cell<usize>,
    /// Final schema getter entries.
    schema: Cell<usize>,
    /// Concrete provider destruction, independent of final weak-token release.
    drops: Cell<usize>,
    /// This targeted probe borrows the root counter only during synchronous capture.
    #[cfg(not(miri))]
    root_counter: Cell<Option<core::ptr::NonNull<std::sync::atomic::AtomicUsize>>>,
    /// Strong credits when the root's first persistence method runs.
    #[cfg(not(miri))]
    root_count_on_entry: Cell<Option<usize>>,
}
impl Metrics {
    /// Compare observable implementation work independently of the returned status.
    fn entries(&self) -> [usize; 5] {
        [self.count.get(), self.state.get(), self.child.get(), self.type_id.get(), self.schema.get()]
    }
}

/// Weak graph edge avoids fixture-owned cycles except in explicit strong-cycle cases.
struct Edge {
    /// Header-retaining weak reference to the target allocation.
    target: ComWeak<IUnknown>,
    /// Return the exact alternate IUnknown dispatch table for the same allocation.
    alternate: bool,
}
/// Provider graph with its own field-level borrowing policy.
#[com_object(interfaces(IPersistable))]
struct Node {
    /// Ordered child graph exposed by getters.
    edges: Rc<RefCell<Vec<Edge>>>,
    /// One exact injected boundary; every other operation is real.
    fail: Option<Stage>,
    /// Selected state byte count for resource admission tests.
    state_len: usize,
    /// External observers outlive this concrete provider.
    metrics: Rc<Metrics>,
    /// Distinct state/type identity for decoded-tree controls.
    tag: u8,
    /// Explicit provider-owned strong cycles, broken only by fixture teardown.
    _keepalive: Rc<RefCell<Vec<ComArc<IUnknown>>>>,
}
impl Node {
    /// Record the actual provider entry before selecting its injected error.
    fn enter(&self, stage: Stage, counter: &Cell<usize>) -> Result<(), NcStatus> {
        counter.set(counter.get() + 1);
        if self.fail == Some(stage) { Err(NC_E_NOT_FOUND) } else { Ok(()) }
    }
}
impl Drop for Node {
    fn drop(&mut self) {
        self.metrics.drops.set(self.metrics.drops.get() + 1);
    }
}
impl IPersistable for Node {
    fn type_id(&self) -> Result<NcGuid, NcStatus> {
        self.enter(Stage::Type, &self.metrics.type_id)?;
        Ok(NcGuid::from_uuid_bytes([self.tag; 16]))
    }
    fn schema_version(&self) -> Result<u32, NcStatus> {
        self.enter(Stage::Schema, &self.metrics.schema)?;
        Ok(1)
    }
    fn save_state(&self) -> Result<ComArc<INcBytesAbi>, NcStatus> {
        self.enter(Stage::State, &self.metrics.state)?;
        let bytes = NcBytes::from_vec(vec![self.tag; self.state_len]);
        Ok(match self.fail {
            Some(Stage::BytesLen) => failing_bytes(bytes, 0),
            Some(Stage::BytesCopy) => failing_bytes(bytes, 1),
            Some(Stage::BytesOversize) => failing_bytes(bytes, 2),
            Some(Stage::ObserveChunks) => failing_bytes(bytes, 3),
            Some(Stage::RefuseSecondChunk) => failing_bytes(bytes, 4),
            _ => bytes,
        })
    }
    fn child_count(&self) -> Result<u32, NcStatus> {
        #[cfg(not(miri))]
        if let Some(counter) = self.metrics.root_counter.get() {
            // SAFETY: The targeted capture installs this pointer only while
            // lending its own live root and clears it after synchronous return.
            let live = unsafe { counter.as_ref() }.load(std::sync::atomic::Ordering::Relaxed);
            self.metrics.root_count_on_entry.set(Some(live));
        }
        self.enter(Stage::Count, &self.metrics.count)?;
        Ok(self.edges.try_borrow().map_err(|_| NC_E_BUSY)?.len() as u32)
    }
    fn child(&self, index: u32) -> Result<ComArc<IUnknown>, NcStatus> {
        self.enter(Stage::Child(index as usize), &self.metrics.child)?;
        let (target, alternate_table) = {
            let edges = self.edges.try_borrow().map_err(|_| NC_E_BUSY)?;
            let edge = edges.get(index as usize).ok_or(NC_E_OUT_OF_RANGE)?;
            (edge.target.clone(), edge.alternate)
        };
        let owner = target.upgrade()?.ok_or(NC_E_NOT_FOUND)?;
        Ok(if alternate_table { alternate(owner) } else { owner })
    }
}

// These immutable alternate tables retain the real byte provider's allocation,
// identity and lifecycle functions. The selected operation fails or reports
// oversized length content; backing storage and every pointer remain valid.
// They outlive every returned byte owner on this test thread; no registry or
// production implementation participates in this test-only dispatch substitution.
/// Exact raw byte copy slot used by the live NcBytes object.
type CopyBytes = unsafe extern "C" fn(*mut core::ffi::c_void, u64, u64, *mut u8) -> NcStatus;

thread_local! {
    /// Thread-confined immutable tables; each capture releases byte owners before
    /// thread teardown. OnceCell supplies stable addresses without a Send promise.
    static BYTE_TABLES: std::cell::OnceCell<[neocogi_com_sdk::INcBytesVTable; 5]> = const { std::cell::OnceCell::new() };
    /// Synchronous capture stays on this thread; independent tests cannot alter counts.
    static BYTE_ERRORS: Cell<[usize; 2]> = const { Cell::new([0, 0]) };
    /// Real storage copy reused by the observed alternate views.
    static ORIGINAL_COPY: Cell<Option<CopyBytes>> = const { Cell::new(None) };
    /// The three requested ranges of an 8195-byte payload. Zero length is unused.
    static COPY_RANGES: Cell<[(u64, u64); 3]> = const { Cell::new([(0, 0); 3]) };
}

/// Length rejection must stop before runtime allocates/copies provider state.
/// # Safety
/// Same live byte allocation contract as INcBytesVTable::len; no output is written.
unsafe extern "C" fn reject_length(_: *mut core::ffi::c_void, _: *mut u64) -> NcStatus {
    BYTE_ERRORS.with(|value| {
        let mut counts = value.get();
        counts[0] += 1;
        value.set(counts);
    });
    NC_E_NOT_FOUND
}

/// Copy rejection must discard private runtime storage and deliver no document.
/// # Safety
/// Same admitted initialized destination contract as INcBytesVTable::copy_to.
unsafe extern "C" fn reject_copy(_: *mut core::ffi::c_void, _: u64, _: u64, _: *mut u8) -> NcStatus {
    BYTE_ERRORS.with(|value| {
        let mut counts = value.get();
        counts[1] += 1;
        value.set(counts);
    });
    NC_E_NOT_FOUND
}

/// Records the requested range before delegating to the real byte provider.
/// # Safety
/// The pair and output must satisfy the original NcBytes copy slot.
unsafe extern "C" fn observe_copy(object: *mut core::ffi::c_void, offset: u64, len: u64, out: *mut u8) -> NcStatus {
    let recorded = COPY_RANGES.with(|ranges| {
        let mut entries = ranges.get();
        let Some(slot) = entries.iter_mut().find(|(_, len)| *len == 0) else {
            return false;
        };
        *slot = (offset, len);
        ranges.set(entries);
        true
    });
    if !recorded {
        return NC_E_OUT_OF_RANGE;
    }
    // SAFETY: The test only changes the table and forwards the original contract.
    unsafe { ORIGINAL_COPY.with(|copy| copy.get().unwrap()(object, offset, len, out)) }
}

/// Injects failure after the previous chunk was already delivered to the writer.
/// # Safety
/// The pair and output must satisfy the original NcBytes copy slot.
unsafe extern "C" fn refuse_second_chunk(object: *mut core::ffi::c_void, offset: u64, len: u64, out: *mut u8) -> NcStatus {
    if offset == 4096 {
        COPY_RANGES.with(|ranges| {
            let mut entries = ranges.get();
            entries[1] = (offset, len);
            ranges.set(entries);
        });
        return NC_E_NOT_FOUND;
    }
    // SAFETY: The unchanged request grants the original slot's backing.
    unsafe { observe_copy(object, offset, len, out) }
}

/// Reports an unrepresentable foreign length through valid output storage.
/// The test never grants a read/copy of that fictitious byte range: admission
/// must reject the length before touching the real provider's byte payload.
/// # Safety
/// `out` is writable for one u64, as required by the byte length slot.
unsafe extern "C" fn oversized_length(_: *mut core::ffi::c_void, out: *mut u64) -> NcStatus {
    BYTE_ERRORS.with(|value| {
        let mut counts = value.get();
        counts[0] += 1;
        value.set(counts);
    });
    // SAFETY: The checked COM caller lends a live, writable length output.
    unsafe { out.write(u64::from(u32::MAX) + 1) };
    neocogi_com_sdk::NC_OK
}

/// Transfers one actual NcBytes owner through a table with one selected probe.
fn failing_bytes(owner: ComArc<INcBytesAbi>, stage: usize) -> ComArc<INcBytesAbi> {
    let mut raw = owner.into_raw();
    raw.view.vtable = BYTE_TABLES.with(|cell| {
        let tables = cell.get_or_init(|| {
            // SAFETY: this owned actual byte object protects its immutable static table.
            let original = unsafe { &*raw.view.vtable };
            ORIGINAL_COPY.with(|copy| copy.set(Some(original.copy_to)));
            let table = |len, copy_to| neocogi_com_sdk::INcBytesVTable {
                unknown: IUnknownVTable {
                    interface_id: original.unknown.interface_id,
                },
                len,
                byte_at: original.byte_at,
                copy_to,
            };
            [
                table(reject_length, original.copy_to),
                table(original.len, reject_copy),
                table(oversized_length, reject_copy),
                table(original.len, observe_copy),
                table(original.len, refuse_second_chunk),
            ]
        });
        &tables[stage] as *const _
    });
    // SAFETY: same allocation/identity/lifecycle and one transferred strong owner;
    // only the selected byte operation fails or returns malformed length content.
    unsafe { ComArc::from_raw_owned(raw) }.unwrap()
}

/// Both real runtime entrypoints use the SDK byte-copy policy. Empty state still
/// queries length but never calls copy_to; nonempty failures publish no document.
/// Even permissive limits reject lengths outside the sequence count's width
/// before copying. Provider owners are released on every outcome.
#[test]
fn snapshot_state_uses_the_sdk_bounded_copy_contract() {
    let defaults = Limits::default();
    let permissive = Limits {
        binary: binary::Limits {
            bytes: usize::MAX,
            elements: usize::MAX,
            ..defaults.binary
        },
        ..defaults
    };
    for which in [Entry::Safe, Entry::Raw] {
        for (fail, state_len, limits, expected, byte_calls) in [
            (None, 2, defaults, None, [0, 0]),
            (Some(Stage::BytesCopy), 0, defaults, None, [0, 0]),
            (Some(Stage::BytesLen), 0, defaults, Some(NC_E_NOT_FOUND), [1, 0]),
            (Some(Stage::BytesCopy), 2, defaults, Some(NC_E_NOT_FOUND), [0, 1]),
            (Some(Stage::BytesOversize), 0, permissive, Some(NC_E_OUT_OF_RANGE), [1, 0]),
        ] {
            let metrics = Rc::new(Metrics::default());
            let root = ComArc::<IUnknown>::new(Node {
                edges: Rc::default(),
                fail,
                state_len,
                metrics: metrics.clone(),
                tag: 7,
                _keepalive: Rc::default(),
            });
            let before = BYTE_ERRORS.with(Cell::get);
            let result = which.capture(&root, limits);
            let after = BYTE_ERRORS.with(Cell::get);
            assert_eq!(result.as_ref().err().copied(), expected, "{which:?} {fail:?} state={state_len}");
            assert_eq!([after[0] - before[0], after[1] - before[1]], byte_calls);
            assert_eq!(metrics.entries(), [1, 1, 0, 1, 1]);
            if let Ok(bytes) = result {
                let record: SavedObject = binary::from_slice(&bytes).unwrap();
                assert_eq!(record.state, vec![7; state_len]);
                assert!(record.children.is_empty());
            }
            drop(root);
            assert_eq!(metrics.drops.get(), 1);
        }
    }
}

/// Chunk boundaries apply equally through the raw service and safe SDK.
#[test]
fn save_checks_chunk_offsets_and_discards_partial_writes() {
    for entry in [Entry::Safe, Entry::Raw] {
        for stage in [Stage::ObserveChunks, Stage::RefuseSecondChunk] {
            let root: ComArc<IUnknown> = ComArc::<IUnknown>::new(Node {
                edges: Rc::default(),
                fail: Some(stage),
                state_len: 8195,
                metrics: Rc::new(Metrics::default()),
                tag: 7,
                _keepalive: Rc::default(),
            });
            COPY_RANGES.with(|ranges| ranges.set([(0, 0); 3]));
            let result = entry.capture(&root, Limits::default());
            let tail = if stage == Stage::ObserveChunks {
                let restored = binary::from_slice::<SavedObject>(&result.unwrap()).unwrap();
                assert_eq!(restored.state, vec![7; 8195]);
                (8192, 3)
            } else {
                assert_eq!(result, Err(NC_E_NOT_FOUND));
                (0, 0)
            };
            assert_eq!(COPY_RANGES.with(Cell::get), [(0, 4096), (4096, 4096), tail]);
        }
    }
}

/// Both entrypoints reach the actual linked runtime, never a copied algorithm.
#[derive(Clone, Copy, Debug)]
enum Entry {
    /// Facade method validates and owns the complete returned document.
    Safe,
    /// Fixed ABI table publishes bytes through a synchronous typed sink.
    Raw,
}
impl Entry {
    /// Raw delivery stays untouched on capture failure and matches safe bytes on success.
    fn capture(self, root: &ComArc<IUnknown>, limits: Limits) -> Result<Vec<u8>, NcStatus> {
        match self {
            Self::Safe => neocogi_com_sdk::persistence::save_object_tree_with_limits(&crate::host_runtime(), root, limits),
            Self::Raw => {
                let mut sink = Sink { bytes: Vec::new(), calls: 0 };
                // SAFETY: linked table is static; root and exclusive sink outlive the call.
                let status = unsafe {
                    ((*neocogi_com_host::initialize_process().persistence).save_object_tree)(
                        root.as_raw_lender(),
                        limits.into(),
                        Some(deliver),
                        core::ptr::from_mut(&mut sink).cast(),
                    )
                };
                if status.is_err() {
                    assert_eq!(sink.calls, 0);
                    Err(status)
                } else {
                    assert_eq!(sink.calls, 1);
                    Ok(sink.bytes)
                }
            }
        }
    }
}

/// Raw save reports sink and root admission errors before checking object limits.
#[test]
fn raw_save_checks_sink_and_root_before_budget() {
    let metrics = Rc::new(Metrics::default());
    let root = ComArc::<IUnknown>::new(Node {
        edges: Rc::default(),
        fail: None,
        state_len: 0,
        metrics: metrics.clone(),
        tag: 0,
        _keepalive: Rc::default(),
    });
    let persistence = root.query::<IPersistableAbi>().unwrap();
    let wrong_interface = persistence.as_raw_lender().cast();
    let stale_identity = NcInterfaceId::new(IUnknown::IID, NcAbiDigest::from_static(&[0; NcAbiDigest::SHA256_LEN]));
    let stale_table = IUnknownVTable { interface_id: &stale_identity };
    let stale_view = NcRawSharedLender {
        view: ComRaw { vtable: &stale_table, ..root.as_raw() },
    };
    // SAFETY: The linked host exposes a process-lived persistence table.
    let save = unsafe { (*neocogi_com_host::initialize_process().persistence).save_object_tree };
    let mut sink = Sink { bytes: Vec::new(), calls: 0 };
    let context = core::ptr::from_mut(&mut sink).cast();
    let limits = Limits { objects: 0, ..Limits::default() }.into();

    // SAFETY: The live persistence loan supplies a readable table prefix.
    // Missing-sink validation precedes the IID check.
    assert_eq!(unsafe { save(wrong_interface, limits, None, context) }, NC_E_POINTER);

    let missing_table = NcRawSharedLender {
        view: ComRaw {
            object: core::ptr::dangling_mut(),
            vtable: core::ptr::null(),
        },
    };
    let missing_object = NcRawSharedLender {
        view: ComRaw {
            object: core::ptr::null_mut(),
            vtable: core::ptr::dangling(),
        },
    };
    for (candidate, expected) in [
        (NcRawSharedLender::null(), NC_E_POINTER),
        (missing_table, NC_E_POINTER),
        (missing_object, NC_E_POINTER),
        (wrong_interface, NC_E_NOINTERFACE),
        (stale_view, NC_E_ABI_VERSION),
        (root.as_raw_lender(), NC_E_OUT_OF_RANGE),
    ] {
        // SAFETY: Complete pairs lend the live root and a readable table. The
        // incomplete pairs require no pointee access. The sink is live and exclusive.
        assert_eq!(unsafe { save(candidate, limits, Some(deliver), context) }, expected);
    }
    assert_eq!(sink.calls, 0);
    assert_eq!(metrics.entries(), [0; 5]);
    drop(persistence);
    drop(root);
    assert_eq!(metrics.drops.get(), 1);
}

/// At capacity, even a balanced temporary retain would abort the subprocess.
#[cfg(not(miri))]
#[test]
fn snapshot_checks_root_budget_before_retaining() {
    use std::sync::atomic::Ordering::Relaxed;
    const CHILD: &str = "NC_TEST_SAVE_ROOT_CAPACITY";
    if std::env::var_os(CHILD).is_none() {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("snapshot_checks_root_budget_before_retaining")
            .env(CHILD, "1")
            .status()
            .unwrap();
        assert!(status.success(), "root budget witness returned {status}");
        return;
    }

    let metrics = Rc::new(Metrics::default());
    let root = ComArc::<IUnknown>::new(Node {
        edges: Rc::default(),
        fail: None,
        state_len: 0,
        metrics: metrics.clone(),
        tag: 0,
        _keepalive: Rc::default(),
    });
    let limits = Limits::default();
    let count = strong_count(&root);
    assert_eq!(count.load(Relaxed), 1);
    // Stand in for outstanding credits while only this process can observe
    // the private root. Restore the original count before its sole real drop.
    count.store(isize::MAX as usize, Relaxed);
    for entry in [Entry::Safe, Entry::Raw] {
        assert_eq!(entry.capture(&root, Limits { objects: 0, ..limits }), Err(NC_E_OUT_OF_RANGE));
        assert_eq!(entry.capture(&root, Limits { depth: 0, ..limits }), Err(NC_E_OUT_OF_RANGE));
    }
    assert_eq!(count.load(Relaxed), isize::MAX as usize);
    count.store(1, Relaxed);
    for entry in [Entry::Safe, Entry::Raw] {
        metrics.root_counter.set(Some(core::ptr::NonNull::from(count)));
        let result = entry.capture(&root, limits);
        metrics.root_counter.set(None);
        assert!(result.is_ok());
        // Caller, independent retained root, then exact persistence projection.
        assert_eq!(metrics.root_count_on_entry.take(), Some(3));
        assert_eq!(count.load(Relaxed), 1);
    }
}

/// Caller-owned synchronous byte sink; runtime never retains its address.
struct Sink {
    /// Owned copy of runtime-published bytes.
    bytes: Vec<u8>,
    /// Zero until capture and final encoding have both succeeded.
    calls: usize,
}
/// Copies published bytes only while the callback's source and destination are live.
/// # Safety
/// Context exclusively points to Sink; bytes is readable for length during this call.
unsafe extern "C" fn deliver(context: *mut core::ffi::c_void, bytes: *const u8, length: usize) -> NcStatus {
    // SAFETY: the runtime and Entry::capture establish the stated storage obligations.
    let sink = unsafe { &mut *context.cast::<Sink>() };
    sink.calls += 1;
    sink.bytes.extend_from_slice(unsafe { core::slice::from_raw_parts(bytes, length) });
    neocogi_com_sdk::NC_OK
}

/// Run an identified graph through each real API and assert status/work/final cleanup.
fn run_graph(
    name: &str,
    edges: &[&[(usize, bool)]],
    fail: Option<(usize, Stage)>,
    state_len: usize,
    limits: Limits,
    expected: Option<NcStatus>,
    expected_entries: &[[usize; 5]],
) {
    for which in [Entry::Safe, Entry::Raw] {
        let metrics: Vec<_> = edges.iter().map(|_| Rc::new(Metrics::default())).collect();
        let fields: Vec<_> = metrics.iter().map(|_| (Rc::default(), Rc::default())).collect();
        let owners: Vec<_> = metrics
            .iter()
            .zip(&fields)
            .enumerate()
            .map(|(index, (metrics, (edges, keepalive)))| {
                ComArc::<IUnknown>::new(Node {
                    edges: Rc::clone(edges),
                    fail: fail.filter(|(target, _)| *target == index).map(|(_, stage)| stage),
                    state_len,
                    metrics: metrics.clone(),
                    tag: index as u8,
                    _keepalive: Rc::clone(keepalive),
                })
            })
            .collect();
        let weak: Vec<_> = owners.iter().map(|owner| owner.downgrade()).collect();
        for (index, targets) in edges.iter().enumerate() {
            *fields[index].0.borrow_mut() = targets
                .iter()
                .map(|(target, alt)| Edge {
                    target: weak[*target].clone(),
                    alternate: *alt,
                })
                .collect();
            if name.starts_with("strong cycle") {
                *fields[index].1.borrow_mut() = targets.iter().map(|(target, _)| owners[*target].clone()).collect();
            }
        }
        // Real projection queries have one allocation identity. Exact query of
        // the alternate table deliberately preserves the selected table address.
        let persistence = owners[0].query::<IPersistableAbi>().unwrap();
        assert!(owners[0].as_com_ref().same_object(persistence.as_com_ref()));
        drop(persistence);
        let alias = alternate(owners[0].clone());
        assert!(alias.as_com_ref().same_object(owners[0].as_com_ref()));
        assert_eq!(alias.query::<IUnknown>().unwrap().as_raw(), alias.as_raw());
        drop(alias);

        let root = if name.starts_with("alternate root") {
            alternate(owners[0].clone())
        } else {
            owners[0].clone()
        };
        let before_bytes = BYTE_ERRORS.with(Cell::get);
        let result = which.capture(&root, limits);
        let after_bytes = BYTE_ERRORS.with(Cell::get);
        if let Some((_, stage)) = fail {
            match stage {
                Stage::BytesLen => assert_eq!(after_bytes, [before_bytes[0] + 1, before_bytes[1]]),
                Stage::BytesCopy => assert_eq!(after_bytes, [before_bytes[0], before_bytes[1] + 1]),
                _ => assert_eq!(after_bytes, before_bytes),
            }
        }
        drop(root);
        assert_eq!(result.as_ref().err().copied(), expected, "{name} {which:?}");
        if let Ok(bytes) = &result {
            let record: SavedObject = binary::from_slice_with_limits(bytes, limits.binary).unwrap();
            assert_eq!(record.children.len(), edges[0].len());
            if name == "repeated sibling" {
                assert_eq!(record.children[0], record.children[1]);
            }
        }
        let observed: Vec<_> = metrics.iter().map(|m| m.entries()).collect();
        assert_eq!(observed, expected_entries, "{name} {which:?} provider entries");
        println!("{name} {which:?}: status={expected:?} entries={observed:?}");
        // All temporary capture owners must have gone away on success or error.
        // This explicit fixture teardown breaks provider-owned strong cycles;
        // A failed save leaves ownership with the application.
        for (_, keepalive) in &fields {
            let owners = std::mem::take(&mut *keepalive.borrow_mut());
            drop(owners);
        }
        drop(fields);
        drop(owners);
        assert!(weak.iter().all(|w| w.upgrade().unwrap().is_none()), "{name} {which:?} leaked strong ownership");
        assert!(metrics.iter().all(|m| m.drops.get() == 1), "{name} {which:?} final destruction");
    }
}

/// Exact cycle/budget/error semantics, provider work and owner destruction.
#[test]
fn retained_allocation_identity_through_actual_safe_and_raw_runtime() {
    let defaults = Limits::default();
    let completed_leaf = [1, 1, 0, 1, 1];
    run_graph("leaf", &[&[]], None, 2, Limits { objects: 1, depth: 1, ..defaults }, None, &[completed_leaf]);
    run_graph(
        "repeated sibling",
        &[&[(1, false), (1, true)], &[]],
        None,
        2,
        Limits { objects: 3, depth: 2, ..defaults },
        None,
        &[[1, 1, 2, 1, 1], [2, 2, 0, 2, 2]],
    );
    run_graph(
        "diamond DAG",
        &[&[(1, false), (2, false)], &[(3, true)], &[(3, false)], &[]],
        None,
        2,
        Limits { objects: 5, depth: 3, ..defaults },
        None,
        &[[1, 1, 2, 1, 1], [1, 1, 1, 1, 1], [1, 1, 1, 1, 1], [2, 2, 0, 2, 2]],
    );
    for depth in [0, 1, 2, 3] {
        let limits = Limits { depth, ..defaults };
        let status = Some(if depth < 2 { NC_E_OUT_OF_RANGE } else { NC_E_INVALID_ARG });
        let entries = match depth {
            0 => [0; 5],
            1 => [1, 0, 0, 0, 0],
            _ => [1, 1, 1, 1, 1],
        };
        run_graph(&format!("same-table self depth={depth}"), &[&[(0, false)]], None, 2, limits, status, &[entries]);
        run_graph(
            &format!("duplicate-table self depth={depth}"),
            &[&[(0, true)]],
            None,
            2,
            limits,
            status,
            &[entries],
        );
    }
    run_graph(
        "indirect cycle",
        &[&[(1, true)], &[(0, true)]],
        None,
        2,
        defaults,
        Some(NC_E_INVALID_ARG),
        &[[1, 1, 1, 1, 1]; 2],
    );
    run_graph(
        "strong cycle self",
        &[&[(0, true)]],
        None,
        2,
        defaults,
        Some(NC_E_INVALID_ARG),
        &[[1, 1, 1, 1, 1]],
    );
    run_graph(
        "strong cycle indirect",
        &[&[(1, true)], &[(0, true)]],
        None,
        2,
        defaults,
        Some(NC_E_INVALID_ARG),
        &[[1, 1, 1, 1, 1]; 2],
    );
    run_graph(
        "alternate root canonical child",
        &[&[(0, false)]],
        None,
        2,
        Limits { depth: 2, ..defaults },
        Some(NC_E_INVALID_ARG),
        &[[1, 1, 1, 1, 1]],
    );
    for objects in [0, 1, 2] {
        let limits = Limits { objects, ..defaults };
        let (status, entries) = match objects {
            0 => (NC_E_OUT_OF_RANGE, [0; 5]),
            1 => (NC_E_OUT_OF_RANGE, [1, 0, 0, 0, 0]),
            _ => (NC_E_INVALID_ARG, [1, 1, 1, 1, 1]),
        };
        run_graph(
            &format!("duplicate-table self objects={objects}"),
            &[&[(0, true)]],
            None,
            2,
            limits,
            Some(status),
            &[entries],
        );
    }
    for (stage, entries) in [
        (Stage::Count, [[1, 0, 0, 0, 0], [0; 5], [0; 5]]),
        (Stage::State, [[1, 1, 0, 1, 1], [0; 5], [0; 5]]),
        (Stage::Child(1), [[1, 1, 2, 1, 1], completed_leaf, [0; 5]]),
        (Stage::Type, [[1, 0, 0, 1, 0], [0; 5], [0; 5]]),
        (Stage::Schema, [[1, 0, 0, 1, 1], [0; 5], [0; 5]]),
        (Stage::BytesLen, [[1, 1, 0, 1, 1], [0; 5], [0; 5]]),
        (Stage::BytesCopy, [[1, 1, 0, 1, 1], [0; 5], [0; 5]]),
    ] {
        run_graph(
            &format!("provider error {stage:?}"),
            &[&[(1, false), (2, true)], &[], &[]],
            Some((0, stage)),
            2,
            defaults,
            Some(NC_E_NOT_FOUND),
            &entries,
        );
    }
    run_graph(
        "child provider error",
        &[&[(1, false)], &[]],
        Some((1, Stage::State)),
        2,
        defaults,
        Some(NC_E_NOT_FOUND),
        &[[1, 1, 1, 1, 1], [1, 1, 0, 1, 1]],
    );
    run_graph(
        "object budget before provider error",
        &[&[]],
        Some((0, Stage::Count)),
        2,
        Limits { objects: 0, ..defaults },
        Some(NC_E_OUT_OF_RANGE),
        &[[0; 5]],
    );
    run_graph(
        "depth budget before provider error",
        &[&[]],
        Some((0, Stage::Count)),
        2,
        Limits { depth: 0, ..defaults },
        Some(NC_E_OUT_OF_RANGE),
        &[[0; 5]],
    );
    run_graph(
        "count beyond object budget",
        &[&[(1, false), (1, true)], &[]],
        None,
        2,
        Limits { objects: 2, ..defaults },
        Some(NC_E_OUT_OF_RANGE),
        &[[1, 0, 0, 0, 0], [0; 5]],
    );
    let many_children = [(1, false); 17];
    run_graph(
        "count beyond element budget",
        &[&many_children, &[]],
        None,
        2,
        Limits {
            binary: binary::Limits { elements: 16, ..defaults.binary },
            ..defaults
        },
        Some(NC_E_OUT_OF_RANGE),
        &[[1, 1, 0, 1, 1], [0; 5]],
    );
    run_graph(
        "child depth before failing getter",
        &[&[(1, false)], &[]],
        Some((0, Stage::Child(0))),
        2,
        Limits { objects: 2, depth: 1, ..defaults },
        Some(NC_E_OUT_OF_RANGE),
        &[[1, 0, 0, 0, 0], [0; 5]],
    );
    run_graph(
        "getter failure at admitted depth and count",
        &[&[(1, false)], &[]],
        Some((0, Stage::Child(0))),
        2,
        Limits { objects: 2, depth: 2, ..defaults },
        Some(NC_E_NOT_FOUND),
        &[[1, 1, 1, 1, 1], [0; 5]],
    );
    // After the first child advertises its grandchild, the root's pending second
    // child already accounts for the last slot. Neither getter may run.
    let with_grandchild: &[&[(usize, bool)]] = &[&[(1, false), (2, false)], &[(3, false)], &[], &[]];
    run_graph(
        "grandchild exceeds count with pending sibling",
        with_grandchild,
        Some((0, Stage::Child(1))),
        2,
        Limits { objects: 3, depth: 3, ..defaults },
        Some(NC_E_OUT_OF_RANGE),
        &[[1, 1, 1, 1, 1], [1, 0, 0, 0, 0], [0; 5], [0; 5]],
    );
    run_graph(
        "grandchild and pending sibling exactly fit",
        with_grandchild,
        None,
        2,
        Limits { objects: 4, depth: 3, ..defaults },
        None,
        &[[1, 1, 2, 1, 1], [1, 1, 1, 1, 1], completed_leaf, completed_leaf],
    );
    run_graph(
        "provider-state bytes",
        &[&[]],
        None,
        100,
        Limits {
            binary: binary::Limits { bytes: 32, ..defaults.binary },
            ..defaults
        },
        Some(NC_E_OUT_OF_RANGE),
        &[[1, 1, 0, 1, 1]],
    );
    run_graph(
        "final codec budget",
        &[&[]],
        None,
        2,
        Limits {
            binary: binary::Limits { values: 1, ..defaults.binary },
            ..defaults
        },
        Some(NC_E_OUT_OF_RANGE),
        &[[0; 5]],
    );
    for which in [Entry::Safe, Entry::Raw] {
        let edges = Rc::new(RefCell::new(Vec::new()));
        let root = ComArc::<IUnknown>::new(Node {
            edges: edges.clone(),
            fail: None,
            state_len: 2,
            metrics: Rc::new(Metrics::default()),
            tag: 0,
            _keepalive: Rc::default(),
        });
        let mutable = edges.borrow_mut();
        assert_eq!(which.capture(&root, defaults), Err(NC_E_BUSY));
        drop(mutable);
        assert!(which.capture(&root, defaults).is_ok());
        println!("edge field {which:?}: BUSY while mutable, success after release");
    }
}

/// The writer sees the child's known UUID prefix before the host fetches it.
#[test]
fn writer_rejects_an_impossible_child_before_acquisition() {
    for (fits, value_depth) in [(31, 64), (63, 129)] {
        let mut limits = Limits { depth: fits + 1, ..Limits::default() };
        limits.binary.depth = value_depth;
        for (len, expected_status) in [(fits, None), (fits + 1, Some(NC_E_OUT_OF_RANGE))] {
            let edges = (0..len)
                .map(|index| if index + 1 < len { vec![(index + 1, false)] } else { Vec::new() })
                .collect::<Vec<_>>();
            let edges = edges.iter().map(Vec::as_slice).collect::<Vec<_>>();
            let mut entries = vec![[1, 1, 1, 1, 1]; fits];
            entries[fits - 1][2] = 0;
            if len > fits {
                entries.push([0; 5]);
            }
            run_graph("writer depth boundary", &edges, None, 0, limits, expected_status, &entries);
        }
    }
}
