//! Shared postorder discovery with counted emission or codec-owned value assembly.

use std::collections::HashMap;
use core::{ffi::c_void, ptr::NonNull};
use neocogi_com_sdk::{
    BoxBorrow, ComArc, ComBox, ComMut, ComRef, ComSerialize, ComWeak, IUnknown, NC_E_NOINTERFACE, NC_E_INVALID_ARG, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE,
    NcCopyFromBufferOffset, NcGuid, NcStatus, SharedBorrow, TypeId, WeakBorrow,
};
use neocogi_com_sdk::persistence::{GraphLimits, IObjectWriter, IPersistableAbi, ScopedObjectWriter};
use neocogi_com_sdk::serialization::{
    Format, ISerializationFormatAbi, ISerializationOutputAbi, ISerializationSequenceAssemblyAbi, ISerializer, ISerializerAbi, Serializer,
    scope::ScopedComObject,
};
use super::{
    ObjectId,
    constructor_registry::ConstructorRegistry,
    graph_limits::GraphBudget,
    graph_paths::{MAX_ACTIVE_DEPTH, OwningFrame, OwningPaths},
};

/// The root's input slot declares its backing policy.
pub(crate) enum SaveRoot<'a> {
    Arc(SharedBorrow<'a, IUnknown>),
    Box(BoxBorrow<'a, IPersistableAbi>),
}

/// Slot for one allocation, also the source of its document-local ID.
#[derive(Clone, Copy, Eq, PartialEq)]
struct Index(usize);

impl Index {
    fn id(self) -> ObjectId {
        ObjectId(NcGuid::from_uuid_bytes((self.0 as u128 + 1).to_be_bytes()))
    }
}

/// Retains the original shared owner and the class GUID admitted at first sight.
struct Retained {
    owner: ComArc<IUnknown>,
    class: TypeId,
    /// Ordinal at which the codec captured this definition during discovery.
    capture: u32,
}

/// One owning occurrence and the path cost before reaching its shared target.
#[derive(Clone, Copy, Eq, PartialEq)]
struct ArcReference {
    target: Index,
    prefix: OwningPaths,
}

impl ArcReference {
    /// Subtracts the enclosing path before invoking or validating the child.
    fn allowance(self, limits: OwningPaths) -> Result<OwningPaths, NcStatus> {
        let objects = limits.objects.checked_sub(self.prefix.objects).filter(|n| *n != 0).ok_or(NC_E_OUT_OF_RANGE)?;
        let release = limits.release.checked_sub(self.prefix.release).filter(|n| *n != 0).ok_or(NC_E_OUT_OF_RANGE)?;
        Ok(OwningPaths { objects, release })
    }

    /// Folds the child's completed paths using this occurrence's own allowance.
    fn include(self, body: &mut Body, limits: OwningPaths, child: OwningPaths) -> Result<(), NcStatus> {
        let available = self.allowance(limits)?;
        if child.objects > available.objects || child.release > available.release {
            return Err(NC_E_OUT_OF_RANGE);
        }
        body.paths.objects = body.paths.objects.max(self.prefix.objects + child.objects);
        body.paths.release = body.paths.release.max(self.prefix.release + child.release);
        Ok(())
    }
}

/// A completed provider call. The host later folds its shared children's paths.
struct Body {
    paths: OwningPaths,
    references: Vec<ArcReference>,
}

impl Body {
    /// Keeps occurrences after the final path fold only for a counted replay.
    fn complete(self, counted: bool) -> CompletedBody {
        CompletedBody {
            paths: self.paths,
            replay: counted.then_some(self.references),
        }
    }
}

/// A postorder body whose measured paths are available to later parents.
struct CompletedBody {
    paths: OwningPaths,
    /// Present for counted emission, including a body with zero occurrences.
    replay: Option<Vec<ArcReference>>,
}

/// A weak pin keeps the address stable until a strong credit is acquired.
/// During a visit the host frame holds the strong credit instead of the entry.
enum Entry {
    WeakOnly { _pin: ComWeak<IUnknown> },
    Queued(Retained),
    Visiting,
    Complete { retained: Retained, body: CompletedBody },
}

/// The only allocation lookup in save. The same slot supplies custody and file ID.
#[derive(Default)]
struct Graph {
    by_address: HashMap<NonNull<c_void>, Index>,
    entries: Vec<Entry>,
    order: Vec<Index>,
    shared_count: usize,
    /// Counts independent provider calls, excluding the optional boxed root.
    captured: u32,
    /// Distinct classes discovered through owning references and their discovery indices.
    classes: HashMap<TypeId, u32>,
}

impl Graph {
    /// Charges a class only once, before reserving it or invoking its writer.
    fn admit_class(&mut self, class: TypeId, maximum: usize, budget: &mut GraphBudget) -> Result<(), NcStatus> {
        if self.classes.contains_key(&class) {
            return Ok(());
        }
        if self.classes.len() >= maximum {
            return Err(NC_E_OUT_OF_RANGE);
        }
        budget.reserve_values(TYPE_VALUES)?;
        self.classes.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        self.classes.insert(class, self.classes.len() as u32);
        Ok(())
    }

    /// Final wire order is independent of callback and registry ordering.
    fn sorted_classes(&self) -> Result<Vec<TypeId>, NcStatus> {
        let mut classes = Vec::new();
        classes.try_reserve_exact(self.classes.len()).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        classes.extend(self.classes.keys().copied());
        classes.sort_unstable_by_key(|id| id.guid.to_uuid_bytes());
        Ok(classes)
    }

    fn insert(&mut self, key: NonNull<c_void>, entry: Entry) -> Result<Index, NcStatus> {
        self.by_address.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        self.entries.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        let index = Index(self.entries.len());
        self.by_address.insert(key, index);
        self.entries.push(entry);
        Ok(index)
    }

    /// Emission may reference only completed definitions.
    fn completed_index(&self, key: NonNull<c_void>) -> Result<Index, NcStatus> {
        let index = *self.by_address.get(&key).ok_or(NC_E_INVALID_ARG)?;
        match self.entries[index.0] {
            Entry::Complete { .. } => Ok(index),
            _ => Err(NC_E_INVALID_ARG),
        }
    }
}

/// The body start stays the same across all synchronous inline box writers.
struct Dependencies<'a> {
    start: OwningPaths,
    references: References<'a>,
}

/// Records references during discovery and checks their order and path in emission.
enum References<'a> {
    Record(&'a mut Vec<ArcReference>),
    Check(&'a [ArcReference]),
}

impl Dependencies<'_> {
    fn push(&mut self, target: Index, available: OwningPaths) -> Result<(), NcStatus> {
        let reference = ArcReference {
            target,
            prefix: OwningPaths {
                objects: self.start.objects - available.objects,
                release: self.start.release - available.release,
            },
        };
        match &mut self.references {
            References::Record(record) => {
                record.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
                record.push(reference);
                Ok(())
            }
            References::Check(remaining) => {
                let (expected, tail) = remaining.split_first().ok_or(NC_E_INVALID_ARG)?;
                if *expected != reference {
                    return Err(NC_E_INVALID_ARG);
                }
                *remaining = tail;
                Ok(())
            }
        }
    }

    fn finish(self) -> Result<(), NcStatus> {
        if matches!(self.references, References::Check(remaining) if !remaining.is_empty()) {
            Err(NC_E_INVALID_ARG)
        } else {
            Ok(())
        }
    }
}

/// Owns a shared frame's retained credit until it moves back into the completed entry.
enum FrameOwner {
    Shared { index: Index, retained: Retained },
    BoxRoot,
}

/// A provider has returned. Process its recorded references with the inherited limits.
struct Frame {
    owner: FrameOwner,
    limits: OwningPaths,
    body: Body,
    next: usize,
}

/// Discovery can also feed a codec whose sequence assembly owns complete values.
/// Counted emission rechecks the ordered references discovered on the first pass.
enum Phase<'a, 'codec> {
    Discover {
        graph: &'a mut Graph,
        max_classes: usize,
        codec: Option<&'codec mut ComBox<ISerializerAbi>>,
    },
    Emit {
        graph: &'a Graph,
        classes: &'a [TypeId],
        codec: ComMut<'codec, ISerializerAbi>,
    },
}

struct Save<'a, 'codec> {
    registry: &'a ConstructorRegistry,
    phase: Phase<'a, 'codec>,
    budget: GraphBudget,
}

impl Save<'_, '_> {
    /// Keeps host-owned record and variant scopes charged while a body runs.
    fn within_envelope<R>(&mut self, levels: usize, run: impl FnOnce(&mut Self) -> Result<R, NcStatus>) -> Result<R, NcStatus> {
        self.budget.enter_write_envelope(levels)?;
        let result = run(self);
        self.budget.leave_write_envelope(levels);
        result
    }

    /// Validates the live class and charges it during discovery.
    fn class(&mut self, info: &neocogi_com_sdk::lifetime::NcObjectTypeInfo, boxed: bool) -> Result<TypeId, NcStatus> {
        let class = validate_class(self.registry, info, boxed)?;
        if let Phase::Discover { graph, max_classes, .. } = &mut self.phase {
            graph.admit_class(class, *max_classes, &mut self.budget)?;
        }
        Ok(class)
    }

    /// Counted emission knows the final index. Codec assembly defers it until sorting.
    fn emit_class_index(&mut self, class: TypeId) -> Result<(), NcStatus> {
        match &mut self.phase {
            Phase::Discover { codec: None, .. } => Ok(()),
            Phase::Discover { graph, codec: Some(codec), .. } => codec
                .query_mut::<ISerializationSequenceAssemblyAbi>()?
                .serialize_deferred_u32(graph.classes[&class]),
            Phase::Emit { classes, codec, .. } => {
                let index = classes
                    .binary_search_by_key(&class.guid.to_uuid_bytes(), |id| id.guid.to_uuid_bytes())
                    .map_err(|_| NC_E_INVALID_ARG)?;
                codec.serialize_u32(index as u32)
            }
        }
    }

    /// Runs one checked write operation in the emission codec.
    fn relay(&mut self, write: impl FnOnce(&mut ComMut<'_, ISerializerAbi>) -> Result<(), NcStatus>) -> Result<(), NcStatus> {
        match &mut self.phase {
            Phase::Discover { codec: None, .. } => Ok(()),
            Phase::Discover { codec: Some(codec), .. } => write(&mut codec.as_com_mut()),
            Phase::Emit { codec, .. } => write(codec),
        }
    }

    /// Charges the known GUID before visiting or pinning its target. The caller
    /// supplies any enclosing variant or record scope that is not yet charged.
    fn charge_guid(&mut self, depth: usize, enclosing: usize) -> Result<(), NcStatus> {
        self.depth(depth + 1)?;
        self.within_envelope(enclosing + 1, |save| {
            save.budget.value()?; // GUID array
            save.budget.container(16, 1, 1)?;
            for _ in 0..16 {
                save.budget.value()?;
            }
            Ok(())
        })
    }

    /// Emits a previously charged GUID through the format's ordinary array operations.
    fn emit_guid(&mut self, id: ObjectId) -> Result<(), NcStatus> {
        self.relay(|codec| id.0.com_serialize(&mut Serializer::new(codec.as_com_mut())))
    }

    /// Checks logical wire nesting independently of active provider depth.
    fn depth(&self, depth: usize) -> Result<(), NcStatus> {
        if depth > self.budget.codec.depth { Err(NC_E_OUT_OF_RANGE) } else { Ok(()) }
    }

    /// Writes the host-owned portion before calling the definition's provider.
    fn begin_definition(&mut self, index: Index, class: TypeId) -> Result<(), NcStatus> {
        self.relay(|codec| {
            codec.begin_record(3)?;
            codec.field(text("id"))
        })?;
        self.emit_guid(index.id())?;
        self.relay(|codec| codec.field(text("type_index")))?;
        self.emit_class_index(class)?;
        self.relay(|codec| codec.field(text("fields")))
    }

    /// A separate shared definition always starts in the document's definitions
    /// array. Check its wire shape independently of the writer that schedules it.
    fn charge_definition(&mut self) -> Result<(), NcStatus> {
        self.depth(5)?;
        self.budget.container(16, 0, 0)?;
        self.budget.reserve_values(1 + (1 + 16) + 1) // record, GUID array and bytes, type index
    }

    fn discovery_graph(&mut self) -> &mut Graph {
        let Phase::Discover { graph, .. } = &mut self.phase else {
            unreachable!("discovery-only operation")
        };
        graph
    }

    /// Keeps one strong credit for the allocation. The host calls its writer
    /// later, after the scope that supplied this borrow has ended.
    fn schedule_arc(&mut self, source: SharedBorrow<'_, IUnknown>) -> Result<Index, NcStatus> {
        let key = source.allocation_key();
        let graph = self.discovery_graph();
        let previous = graph.by_address.get(&key).copied();
        if let Some(index) = previous {
            match graph.entries[index.0] {
                Entry::Queued(_) | Entry::Complete { .. } => return Ok(index),
                Entry::Visiting => return Err(NC_E_INVALID_ARG),
                Entry::WeakOnly { .. } => {}
            }
        }
        let count = graph.shared_count.checked_add(1).ok_or(NC_E_OUT_OF_RANGE)?;
        self.budget.container(count, 0, 0)?;
        self.budget.object()?;
        self.charge_definition()?;
        let class = self.class(source.type_info(), false)?;
        let owner = source.try_retain()?;
        let graph = self.discovery_graph();
        let entry = Entry::Queued(Retained { owner, class, capture: 0 });
        let index = if let Some(index) = previous {
            // Release the weak pin after the checked strong retain.
            graph.entries[index.0] = entry;
            index
        } else {
            graph.insert(key, entry)?
        };
        graph.shared_count = count;
        Ok(index)
    }

    /// Runs one independent writer under the document, definition list and record.
    fn shared_frame(&mut self, index: Index, limits: OwningPaths) -> Result<Frame, NcStatus> {
        let graph = self.discovery_graph();
        let entry = &mut graph.entries[index.0];
        let Entry::Queued(mut retained) = core::mem::replace(entry, Entry::Visiting) else {
            unreachable!("queued definition")
        };
        retained.capture = graph.captured;
        graph.captured += 1;
        self.begin_definition(index, retained.class)?;
        let source = SharedBorrow::from_arc(&retained.owner);
        let view = source.query_ref::<IPersistableAbi>()?;
        let mut references = Vec::new();
        let mut dependencies = Dependencies {
            start: limits,
            references: References::Record(&mut references),
        };
        let paths = self.within_envelope(2, |save| save.body(view, 3, limits, &mut dependencies))?;
        self.relay(|codec| codec.end_record())?;
        Ok(Frame {
            owner: FrameOwner::Shared { index, retained },
            limits,
            body: Body { paths, references },
            next: 0,
        })
    }

    /// Completes the root and shared definitions in postorder without nesting
    /// independently owned provider calls. The stack contains only returned writers.
    fn discover(&mut self, root: &SaveRoot<'_>) -> Result<RootPlan, NcStatus> {
        let counted = matches!(&self.phase, Phase::Discover { codec: None, .. });
        let limits = self.budget.paths();
        let mut stack = Vec::new();
        let frame = match root {
            SaveRoot::Arc(root) => {
                self.budget.reference()?;
                self.budget.value()?; // root variant
                self.charge_guid(3, 1)?;
                let index = self.schedule_arc(root.project()?)?;
                stack.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
                self.shared_frame(index, limits)?
            }
            SaveRoot::Box(root) => {
                self.budget.object()?;
                self.budget.value()?; // root variant
                self.charge_box(3)?;
                stack.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
                let mut references = Vec::new();
                let mut dependencies = Dependencies {
                    start: limits,
                    references: References::Record(&mut references),
                };
                self.relay(|codec| codec.begin_variant(2, text("InlineBox")))?;
                let paths = self.boxed(root.project()?, 3, limits, &mut dependencies)?;
                self.relay(|codec| codec.end_variant())?;
                Frame {
                    owner: FrameOwner::BoxRoot,
                    limits,
                    body: Body { paths, references },
                    next: 0,
                }
            }
        };
        stack.push(frame);
        loop {
            let frame = stack.last_mut().expect("discovery has a root frame");
            let Some(reference) = frame.body.references.get(frame.next).copied() else {
                let Frame { owner, body, .. } = stack.pop().expect("finishing an active frame");
                let body = body.complete(counted);
                match owner {
                    FrameOwner::BoxRoot => return Ok(RootPlan::Box(body)),
                    FrameOwner::Shared { index, retained } => {
                        let graph = self.discovery_graph();
                        graph.order.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
                        graph.entries[index.0] = Entry::Complete { retained, body };
                        graph.order.push(index);
                        if stack.is_empty() {
                            return Ok(RootPlan::Arc(index));
                        }
                    }
                }
                continue;
            };
            match &self.discovery_graph().entries[reference.target.0] {
                Entry::Complete { body, .. } => {
                    reference.include(&mut frame.body, frame.limits, body.paths)?;
                    frame.next += 1;
                }
                Entry::Queued(_) => {
                    let limits = reference.allowance(frame.limits)?;
                    stack.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
                    // Fold the child into this same occurrence on return.
                    stack.push(self.shared_frame(reference.target, limits)?);
                }
                // Queuing makes every owning occurrence strong, even if the
                // address was originally found through a weak reference.
                Entry::WeakOnly { .. } => unreachable!("owning reference without a retained credit"),
                Entry::Visiting => return Err(NC_E_INVALID_ARG),
            }
        }
    }

    /// Reserves a weak target without scheduling a definition for it.
    fn weak(&mut self, source: WeakBorrow<'_, IUnknown>) -> Result<Index, NcStatus> {
        let key = source.allocation_key();
        match &mut self.phase {
            Phase::Discover { graph, .. } => match graph.by_address.get(&key) {
                Some(&index) => Ok(index),
                None => graph.insert(key, Entry::WeakOnly { _pin: source.try_query::<IUnknown>()? }),
            },
            Phase::Emit { graph, .. } => graph.completed_index(key),
        }
    }

    /// Charges the fixed inline record and its type index before writing a body.
    fn charge_box(&mut self, depth: usize) -> Result<(), NcStatus> {
        self.depth(depth + 1)?;
        self.budget.value()?; // inline record
        self.budget.container(2, 1, 1)?;
        self.budget.value() // type index
    }

    /// Writes the already admitted inline record for one live box.
    fn boxed(
        &mut self,
        source: BoxBorrow<'_, IPersistableAbi>,
        depth: usize,
        limits: OwningPaths,
        dependencies: &mut Dependencies<'_>,
    ) -> Result<OwningPaths, NcStatus> {
        let class = self.class(source.type_info(), true)?;
        self.relay(|codec| {
            codec.begin_record(2)?;
            codec.field(text("type_index"))
        })?;
        self.emit_class_index(class)?;
        self.relay(|codec| codec.field(text("fields")))?;
        let paths = self.within_envelope(2, |save| save.body(source.as_com_ref(), depth, limits, dependencies))?;
        self.relay(|codec| codec.end_record())?;
        Ok(paths)
    }

    /// Calls a provider with a fresh nonretainable writer and charges its active body.
    fn body(
        &mut self,
        view: ComRef<'_, IPersistableAbi>,
        base: usize,
        limits: OwningPaths,
        dependencies: &mut Dependencies<'_>,
    ) -> Result<OwningPaths, NcStatus> {
        self.depth(base + 1)?;
        // One provider scope and the outer record the provider must open.
        self.budget.container(1, 1, 2)?;
        self.budget.enter_provider()?;
        let enclosing = OwningFrame::new(limits)?;
        let mut scoped = ScopedComObject::new(Writer {
            save: self,
            base,
            enclosing,
            dependencies,
            shape: Shape::new(),
            failure: None,
        });
        let result = view.write(ScopedObjectWriter::borrow_mut(&mut scoped));
        let Writer { save, shape, failure, enclosing, .. } = scoped.into_inner();
        save.budget.leave_provider();
        if let Some(status) = failure {
            return Err(status);
        }
        result?;
        if !shape.finished {
            return Err(NC_E_INVALID_ARG);
        }
        Ok(enclosing.finish())
    }
}

/// Each opened container admits the count it promised and its specific field rules.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Kind {
    Record,
    Sequence,
    Map,
    Option,
    Variant,
}

#[derive(Clone, Copy)]
struct Container {
    kind: Kind,
    left: u64,
    ready: bool,
}

struct Shape {
    stack: [Container; MAX_ACTIVE_DEPTH],
    depth: usize,
    finished: bool,
}

impl Shape {
    fn new() -> Self {
        Self {
            stack: [Container {
                kind: Kind::Record,
                left: 0,
                ready: false,
            }; MAX_ACTIVE_DEPTH],
            depth: 0,
            finished: false,
        }
    }

    fn parent(&mut self) -> Result<&mut Container, NcStatus> {
        self.depth.checked_sub(1).map(|index| &mut self.stack[index]).ok_or(NC_E_INVALID_ARG)
    }

    fn value(&mut self) -> Result<(), NcStatus> {
        let parent = self.parent()?;
        if parent.left == 0 || (parent.kind == Kind::Record && !parent.ready) {
            return Err(NC_E_INVALID_ARG);
        }
        parent.left -= 1;
        parent.ready = false;
        Ok(())
    }

    fn field(&mut self) -> Result<(), NcStatus> {
        let parent = self.parent()?;
        if parent.kind != Kind::Record || parent.ready || parent.left == 0 {
            return Err(NC_E_INVALID_ARG);
        }
        parent.ready = true;
        Ok(())
    }
}

struct Writer<'body, 'graph, 'codec, 'deps> {
    save: &'body mut Save<'graph, 'codec>,
    base: usize,
    enclosing: OwningFrame,
    dependencies: &'body mut Dependencies<'deps>,
    shape: Shape,
    failure: Option<NcStatus>,
}

impl Writer<'_, '_, '_, '_> {
    /// Retains the first native failure even if the provider catches a call result.
    fn attempt<R>(&mut self, run: impl FnOnce(&mut Self) -> Result<R, NcStatus>) -> Result<R, NcStatus> {
        if let Some(status) = self.failure {
            return Err(status);
        }
        run(self).map_err(|status| {
            let status = status.normalize_error();
            self.failure = Some(status);
            status
        })
    }

    fn open(&mut self, kind: Kind, count: u64) -> Result<(), NcStatus> {
        let child_required = count != 0 && kind != Kind::Variant;
        self.save.depth(self.base + self.shape.depth + 1 + usize::from(child_required))?;
        self.save.budget.enter_write_level()?;
        self.shape.stack[self.shape.depth] = Container { kind, left: count, ready: false };
        self.shape.depth += 1;
        self.enclosing.aggregates(self.shape.depth - 1)
    }

    fn close(&mut self, kind: Kind) -> Result<(), NcStatus> {
        let container = self.shape.parent()?;
        if container.kind != kind || container.ready || (container.left != 0 && kind != Kind::Variant) {
            return Err(NC_E_INVALID_ARG);
        }
        self.shape.depth -= 1;
        self.save.budget.leave_write_level();
        Ok(())
    }

    fn value(&mut self) -> Result<(), NcStatus> {
        self.shape.value()?;
        self.save.depth(self.base + self.shape.depth + 1)?;
        self.save.budget.enter_write_level()?;
        self.save.budget.leave_write_level();
        Ok(())
    }

    /// Validates a text argument. Only string values have a host byte bound.
    fn checked_text(value: NcCopyFromBufferOffset<'_, u8>, max_bytes: Option<usize>) -> Result<(), NcStatus> {
        if value.offset() != 0 {
            return Err(NC_E_INVALID_ARG);
        }
        if max_bytes.is_some_and(|maximum| value.as_slice().len() > maximum) {
            return Err(NC_E_OUT_OF_RANGE);
        }
        core::str::from_utf8(value.as_slice()).map(|_| ()).map_err(|_| NC_E_INVALID_ARG)
    }

    fn reference(&mut self, index: u32, name: &str, id: ObjectId) -> Result<(), NcStatus> {
        self.save.relay(|codec| codec.begin_variant(index, text(name)))?;
        self.save.emit_guid(id)?;
        self.save.relay(|codec| codec.end_variant())
    }
}

macro_rules! scalar_writer {
    ($($method:ident ($($arg:ident : $ty:ty),*)),* $(,)?) => {$ (
        fn $method(&mut self, $($arg: $ty),*) -> Result<(), NcStatus> {
            self.attempt(|this| { this.value()?; this.save.relay(|codec| codec.$method($($arg),*)) })
        }
    )*};
}

macro_rules! end_container {
    ($($method:ident => $kind:ident),* $(,)?) => {$ (
        fn $method(&mut self) -> Result<(), NcStatus> {
            self.attempt(|this| {
                if this.shape.depth <= 1 { return Err(NC_E_INVALID_ARG); }
                this.close(Kind::$kind)?;
                this.save.relay(|codec| codec.$method())
            })
        }
    )*};
}

impl ISerializer for Writer<'_, '_, '_, '_> {
    scalar_writer!(
        serialize_unit(),
        serialize_bool(value: bool),
        serialize_u8(value: u8),
        serialize_u16(value: u16),
        serialize_u32(value: u32),
        serialize_u64(value: u64),
        serialize_i8(value: i8),
        serialize_i16(value: i16),
        serialize_i32(value: i32),
        serialize_i64(value: i64),
        serialize_f32(value: f32),
        serialize_f64(value: f64)
    );
    end_container!(end_record => Record, end_sequence => Sequence, end_map => Map, end_option => Option, end_variant => Variant);

    fn serialize_string(&mut self, value: NcCopyFromBufferOffset<'_, u8>) -> Result<(), NcStatus> {
        self.attempt(|this| {
            Self::checked_text(value, Some(this.save.budget.codec.bytes))?;
            this.value()?;
            this.save.relay(|codec| codec.serialize_string(value))
        })
    }
    fn field(&mut self, name: NcCopyFromBufferOffset<'_, u8>) -> Result<(), NcStatus> {
        self.attempt(|this| {
            Self::checked_text(name, None)?;
            this.shape.field()?;
            this.save.relay(|codec| codec.field(name))
        })
    }
    fn begin_record(&mut self, fields: u32) -> Result<(), NcStatus> {
        self.attempt(|this| {
            this.shape.value()?;
            this.open(Kind::Record, fields.into())?;
            this.save.budget.container(fields as usize, 1, 1)?;
            this.save.relay(|codec| codec.begin_record(fields))
        })
    }
    fn begin_sequence(&mut self, length: u32) -> Result<(), NcStatus> {
        self.attempt(|this| {
            this.shape.value()?;
            this.open(Kind::Sequence, length.into())?;
            this.save.budget.container(length as usize, 1, 1)?;
            this.save.relay(|codec| codec.begin_sequence(length))
        })
    }
    fn begin_map(&mut self, pairs: u32) -> Result<(), NcStatus> {
        self.attempt(|this| {
            this.shape.value()?;
            this.open(Kind::Map, u64::from(pairs) * 2)?;
            this.save.budget.container(pairs as usize, 2, 1)?;
            this.save.relay(|codec| codec.begin_map(pairs))
        })
    }
    fn begin_option(&mut self, present: bool) -> Result<(), NcStatus> {
        self.attempt(|this| {
            this.shape.value()?;
            this.open(Kind::Option, u64::from(present))?;
            this.save.relay(|codec| codec.begin_option(present))
        })
    }
    fn begin_variant(&mut self, index: u32, name: NcCopyFromBufferOffset<'_, u8>) -> Result<(), NcStatus> {
        self.attempt(|this| {
            Self::checked_text(name, None)?;
            this.shape.value()?;
            this.open(Kind::Variant, 1)?;
            this.save.relay(|codec| codec.begin_variant(index, name))
        })
    }
    fn fail(&mut self, status: NcStatus, _: NcCopyFromBufferOffset<'_, u8>) -> Result<(), NcStatus> {
        self.attempt(|_| Err(status))
    }
    fn finish(&mut self) -> Result<(), NcStatus> {
        self.attempt(|_| Err(NC_E_INVALID_ARG))
    }
}

impl IObjectWriter for Writer<'_, '_, '_, '_> {
    fn begin_object(&mut self, fields: u32) -> Result<(), NcStatus> {
        self.attempt(|this| {
            if this.shape.depth != 0 || this.shape.finished {
                return Err(NC_E_INVALID_ARG);
            }
            this.open(Kind::Record, fields.into())?;
            this.save.budget.container(fields as usize, 1, 1)?;
            this.save.relay(|codec| codec.begin_record(fields))
        })
    }
    fn end_object(&mut self) -> Result<(), NcStatus> {
        self.attempt(|this| {
            if this.shape.depth != 1 {
                return Err(NC_E_INVALID_ARG);
            }
            this.close(Kind::Record)?;
            this.shape.finished = true;
            this.save.relay(|codec| codec.end_record())
        })
    }
    fn write_arc(&mut self, source: SharedBorrow<'_, IUnknown>) -> Result<(), NcStatus> {
        self.attempt(|this| {
            this.value()?;
            this.save.budget.reference()?;
            this.save.charge_guid(this.base + this.shape.depth + 2, 1)?;
            let aggregate_depth = this.shape.depth - 1;
            let available = this.enclosing.for_child(aggregate_depth)?;
            match &this.save.phase {
                Phase::Discover { .. } => {
                    let index = this.save.schedule_arc(source)?;
                    this.dependencies.push(index, available)?;
                    this.reference(0, "ArcRef", index.id())
                }
                Phase::Emit { graph, .. } => {
                    let index = graph.completed_index(source.allocation_key())?;
                    let Entry::Complete { body, .. } = &graph.entries[index.0] else {
                        unreachable!("completed index")
                    };
                    this.dependencies.push(index, available)?;
                    this.enclosing.include_child(aggregate_depth, body.paths)?;
                    this.reference(0, "ArcRef", index.id())
                }
            }
        })
    }
    fn write_weak(&mut self, source: WeakBorrow<'_, IUnknown>) -> Result<(), NcStatus> {
        self.attempt(|this| {
            this.value()?;
            this.save.budget.reference()?;
            this.save.budget.weak()?;
            this.save.charge_guid(this.base + this.shape.depth + 2, 1)?;
            let index = this.save.weak(source)?;
            this.reference(1, "WeakRef", index.id())
        })
    }
    fn write_box(&mut self, source: BoxBorrow<'_, IPersistableAbi>) -> Result<(), NcStatus> {
        self.attempt(|this| {
            this.value()?;
            let limits = this.enclosing.for_child(this.shape.depth - 1)?;
            this.save.budget.object()?;
            let depth = this.base + this.shape.depth + 2;
            this.save.charge_box(depth)?;
            this.save.relay(|codec| codec.begin_variant(2, text("InlineBox")))?;
            let paths = this.save.boxed(source, depth, limits, this.dependencies)?;
            this.enclosing.include_child(this.shape.depth - 1, paths)?;
            this.save.relay(|codec| codec.end_variant())
        })
    }
}

fn text(value: &str) -> NcCopyFromBufferOffset<'_, u8> {
    NcCopyFromBufferOffset::new(0, value.as_bytes())
}

/// Root information carried from discovery into the counted write.
enum RootPlan {
    Arc(Index),
    Box(CompletedBody),
}

/// Checks the reader for the class named by the live allocation's metadata.
/// Callers obtain the metadata from a live admitted shared or boxed owning borrow.
fn validate_class(registry: &ConstructorRegistry, info: &neocogi_com_sdk::lifetime::NcObjectTypeInfo, boxed: bool) -> Result<TypeId, NcStatus> {
    // SAFETY: The owning borrow keeps its extended class table and catalog live.
    let class = TypeId { guid: unsafe { info.class_table() }.type_id };
    let entry = registry.current(class, boxed)?;
    // SAFETY: The same borrow retains every immutable table for comparison.
    unsafe { entry.verify_class(info) }?;
    Ok(class)
}

/// Emits the canonical GUID sequence through the caller-selected codec.
fn write_classes(mut codec: ComMut<'_, ISerializerAbi>, classes: &[TypeId]) -> Result<(), NcStatus> {
    codec.begin_sequence(classes.len() as u32)?;
    for class in classes {
        class.guid.com_serialize(&mut Serializer::new(codec.as_com_mut()))?;
    }
    codec.end_sequence()
}

/// Discovers the object order and used concrete classes, then publishes one completed document.
pub(crate) fn save(
    registry: &ConstructorRegistry,
    format: ComRef<'_, ISerializationFormatAbi>,
    root: SaveRoot<'_>,
    codec_limits: neocogi_com_sdk::serialization::Limits,
    limits: GraphLimits,
) -> Result<ComBox<ISerializationOutputAbi>, NcStatus> {
    let mut discovery_budget = GraphBudget::new(codec_limits, limits);
    discovery_budget.check_root()?;
    let (info, boxed) = match &root {
        SaveRoot::Arc(owner) => (owner.type_info(), false),
        SaveRoot::Box(owner) => (owner.type_info(), true),
    };
    let class = validate_class(registry, info, boxed)?;
    let max_classes = class_capacity(&discovery_budget)?;
    let mut graph = Graph::default();
    discovery_budget.reserve_values(DOCUMENT_VALUES)?;
    graph.admit_class(class, max_classes, &mut discovery_budget)?;
    discovery_budget.enter_write_envelope(1)?;
    let mut codec = Format::open_serializer(format, discovery_budget.codec)?;
    codec.as_com_mut().begin_sequence(3)?;
    let assembly = match codec.query_mut::<ISerializationSequenceAssemblyAbi>() {
        Ok(mut assembly) => assembly.begin_sequence_assembly(boxed)?,
        Err(NC_E_NOINTERFACE) => false,
        Err(status) => return Err(status),
    };
    let plan = Save {
        registry,
        phase: Phase::Discover {
            graph: &mut graph,
            max_classes,
            codec: assembly.then_some(&mut codec),
        },
        budget: discovery_budget,
    }
    .discover(&root)?;
    if graph.entries.len() != graph.order.len() {
        // Discovery has drained its stack. Any remaining slot is weak-only.
        return Err(NC_E_INVALID_ARG);
    }
    let classes = graph.sorted_classes()?;

    if assembly {
        let mut order = Vec::new();
        order.try_reserve_exact(graph.order.len()).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        for Index(index) in graph.order {
            let Entry::Complete { retained, .. } = &graph.entries[index] else {
                unreachable!("postorder entry")
            };
            order.push(retained.capture);
        }
        let mut indices = Vec::new();
        indices.try_reserve_exact(classes.len()).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        indices.resize(classes.len(), 0);
        for (index, class) in classes.iter().enumerate() {
            indices[graph.classes[class] as usize] = index as u32;
        }
        codec.query_mut::<ISerializationSequenceAssemblyAbi>()?.end_sequence_assembly(
            NcCopyFromBufferOffset::new(0, &order),
            NcCopyFromBufferOffset::new(0, &indices),
        )?;
        if let RootPlan::Arc(index) = plan {
            let mut writer = codec.as_com_mut();
            writer.begin_variant(0, text("ArcRef"))?;
            index.id().0.com_serialize(&mut Serializer::new(writer.as_com_mut()))?;
            writer.end_variant()?;
        }
        write_classes(codec.as_com_mut(), &classes)?;
        codec.query_mut::<ISerializationSequenceAssemblyAbi>()?.end_sequence_with_last_first()?;
    } else {
        write_classes(codec.as_com_mut(), &classes)?;
        emit_counted(
            registry,
            &classes,
            root,
            &graph,
            plan,
            codec.as_com_mut(),
            GraphBudget::new(codec_limits, limits),
        )?;
        codec.as_com_mut().end_sequence()?;
    }
    codec.as_com_mut().finish()?;
    let output = codec.query::<ISerializationOutputAbi>().map_err(|(status, _)| status)?;
    let len = output.byte_len()?;
    if usize::try_from(len).map_err(|_| NC_E_OUT_OF_RANGE)? > codec_limits.bytes {
        return Err(NC_E_OUT_OF_RANGE);
    }
    neocogi_com::check_buffer_output::<u8>(len)?;
    Ok(output)
}

/// Writes a counted document's shared definitions and root from validated postorder.
fn emit_counted(
    registry: &ConstructorRegistry,
    classes: &[TypeId],
    root: SaveRoot<'_>,
    graph: &Graph,
    plan: RootPlan,
    codec: ComMut<'_, ISerializerAbi>,
    mut budget: GraphBudget,
) -> Result<(), NcStatus> {
    let boxed = matches!(root, SaveRoot::Box(_));
    charge_envelope(&mut budget, classes.len())?;
    let known_objects = graph.order.len().checked_add(usize::from(boxed)).ok_or(NC_E_OUT_OF_RANGE)?;
    budget.reserve_objects(known_objects)?;
    budget.enter_write_envelope(2)?;
    let mut emission = Save {
        registry,
        phase: Phase::Emit { graph, classes, codec },
        budget,
    };
    // Reserve the fixed root and shared definition frames before any second
    // callback. A provider cannot use their value allowance for its fields.
    emission.budget.value()?; // root variant
    if boxed {
        emission.charge_box(3)?;
    } else {
        emission.budget.reference()?;
        emission.charge_guid(3, 1)?;
    }
    emission.budget.container(graph.order.len(), 0, 1)?;
    for _ in &graph.order {
        emission.charge_definition()?;
    }
    emission.relay(|codec| codec.begin_sequence(graph.order.len() as u32))?;
    for &index in &graph.order {
        let Entry::Complete { retained, body } = &graph.entries[index.0] else {
            unreachable!("postorder entry")
        };
        let source = SharedBorrow::from_arc(&retained.owner);
        emission.begin_definition(index, retained.class)?;
        let limits = emission.budget.paths();
        let mut dependencies = Dependencies {
            start: limits,
            references: References::Check(body.replay.as_deref().expect("counted body keeps its references")),
        };
        let view = source.query_ref::<IPersistableAbi>()?;
        let paths = emission.within_envelope(1, |save| save.body(view, 3, limits, &mut dependencies))?;
        dependencies.finish()?;
        if paths != body.paths {
            return Err(NC_E_INVALID_ARG);
        }
        emission.relay(|codec| codec.end_record())?;
    }
    emission.relay(|codec| codec.end_sequence())?;
    emission.budget.leave_write_envelope(1);
    match (root, plan) {
        (SaveRoot::Arc(_), RootPlan::Arc(index)) => {
            emission.relay(|codec| codec.begin_variant(0, text("ArcRef")))?;
            emission.emit_guid(index.id())?;
        }
        (SaveRoot::Box(source), RootPlan::Box(body)) => {
            emission.relay(|codec| codec.begin_variant(2, text("InlineBox")))?;
            let limits = emission.budget.paths();
            let mut dependencies = Dependencies {
                start: limits,
                references: References::Check(body.replay.as_deref().expect("counted boxed root keeps its references")),
            };
            let measured = emission.boxed(source, 3, limits, &mut dependencies)?;
            dependencies.finish()?;
            if body.paths != measured {
                return Err(NC_E_INVALID_ARG);
            }
        }
        _ => unreachable!("the declared root policy remains fixed"),
    }
    emission.relay(|codec| codec.end_variant())
}

/// The document array, type array and definitions array are each one value.
const DOCUMENT_VALUES: usize = 3;
const GUID_BYTES: usize = 16;
const TYPE_VALUES: usize = 1 + GUID_BYTES;

/// Derives the collector bound before reserving a type or opening the codec.
fn class_capacity(budget: &GraphBudget) -> Result<usize, NcStatus> {
    // Document array, type array, GUID array, then the first UUID byte.
    if budget.codec.depth < 4 || budget.codec.elements < GUID_BYTES {
        return Err(NC_E_OUT_OF_RANGE);
    }
    let values = budget.codec.values.checked_sub(DOCUMENT_VALUES).ok_or(NC_E_OUT_OF_RANGE)?;
    let cap = budget.limits.types.min(budget.codec.elements).min(values / TYPE_VALUES);
    if cap == 0 {
        return Err(NC_E_OUT_OF_RANGE);
    }
    Ok(cap)
}

/// Charges the document envelope and the final class table before counted emission.
fn charge_envelope(budget: &mut GraphBudget, classes: usize) -> Result<(), NcStatus> {
    let values = classes
        .checked_mul(TYPE_VALUES)
        .and_then(|n| n.checked_add(DOCUMENT_VALUES))
        .ok_or(NC_E_OUT_OF_RANGE)?;
    budget.reserve_values(values)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completed_bodies_keep_path_depths_and_only_counted_bodies_keep_replay() {
        let paths = OwningPaths { objects: 3, release: 5 };
        let reference = ArcReference {
            target: Index(1),
            prefix: OwningPaths { objects: 1, release: 2 },
        };
        for counted in [false, true] {
            let completed = Body { paths, references: vec![reference; 16] }.complete(counted);
            assert!(completed.paths == paths);
            if counted {
                assert!(completed.replay.as_deref().is_some_and(|references| references == [reference; 16]));
            } else {
                assert!(completed.replay.is_none());
            }
        }
        let empty = Body { paths, references: Vec::new() }.complete(true);
        assert!(empty.replay.as_deref().is_some_and(|references| references.is_empty()));
    }
}
