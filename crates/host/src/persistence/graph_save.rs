//! Discover all owning definitions before opening the selected serializer.

use std::collections::{HashMap, HashSet};
use core::{ffi::c_void, ptr::NonNull};
use neocogi_com_sdk::{
    ComResult, BoxBorrow, ComArc, ComBox, ComMut, ComRef, ComWeak, IUnknown, NC_E_INVALID_ARG, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE, NcCopyFromBufferOffset,
    NcGuid, NcStatus, SharedBorrow, TypeId, WeakBorrow,
};
use neocogi_com_sdk::persistence::{GraphLimits, IObjectWriter, IPersistableAbi, ScopedObjectWriter};
use neocogi_com_sdk::serialization::{Format, ISerializationFormatAbi, ISerializationOutputAbi, ISerializer, ISerializerAbi, Serializer, scope::ScopedComObject};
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
    references: Vec<Reference>,
}

/// Every pointer occurrence in one writer, including its nested inline boxes.
/// Only owning shared references schedule independent definitions.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Reference {
    /// Shared allocation plus the cost of the enclosing ownership path.
    Arc(ArcReference),
    /// Shared slot, possibly reserved before the first owning reference.
    Weak(Index),
    /// Concrete class of an inline occurrence. No address escapes the borrow.
    Box(TypeId),
}

/// A weak pin keeps the address stable until a strong credit is acquired.
/// During a visit the host frame holds the strong credit instead of the entry.
enum Entry {
    WeakOnly { _pin: ComWeak<IUnknown> },
    Queued(Retained),
    Visiting,
    Complete { retained: Retained, body: Body },
}

/// The only allocation lookup in save. The same slot supplies custody and file ID.
#[derive(Default)]
struct Graph {
    by_address: HashMap<NonNull<c_void>, Index>,
    entries: Vec<Entry>,
    order: Vec<Index>,
    shared_count: usize,
    /// Classes encountered through ownership in this save, sorted before output.
    classes: HashSet<TypeId>,
}

impl Graph {
    /// Charges a class only once, before reserving it or invoking its writer.
    fn admit_class(&mut self, class: TypeId, maximum: usize, budget: &mut GraphBudget) -> Result<(), NcStatus> {
        if self.classes.contains(&class) {
            return Ok(());
        }
        if self.classes.len() >= maximum {
            return Err(NC_E_OUT_OF_RANGE);
        }
        budget.reserve_values(TYPE_VALUES)?;
        self.classes.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        self.classes.insert(class);
        Ok(())
    }

    /// Final wire order is independent of callback and registry ordering.
    fn take_sorted_classes(&mut self) -> Result<Vec<TypeId>, NcStatus> {
        let mut classes = Vec::new();
        classes.try_reserve_exact(self.classes.len()).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        classes.extend(core::mem::take(&mut self.classes));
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
    Record(&'a mut Vec<Reference>),
    Check(&'a [Reference]),
}

impl Dependencies<'_> {
    /// Count the full path from the outer writer, even through nested boxes.
    fn arc(&mut self, target: Index, available: OwningPaths) -> Result<(), NcStatus> {
        self.push(Reference::Arc(ArcReference {
            target,
            prefix: OwningPaths {
                objects: self.start.objects - available.objects,
                release: self.start.release - available.release,
            },
        }))
    }

    /// Record or require the next occurrence before emitting any of its data.
    fn push(&mut self, reference: Reference) -> Result<(), NcStatus> {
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

    /// A shorter second traversal must fail even when every earlier entry matched.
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

/// Traversal cannot call a codec. Emission borrows the completed graph.
enum Phase<'a, 'codec> {
    Discover {
        graph: &'a mut Graph,
        max_classes: usize,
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

    /// Use only the final, sorted table for every emitted class index.
    fn emit_class_index(&mut self, class: TypeId) -> Result<(), NcStatus> {
        match &mut self.phase {
            Phase::Discover { .. } => Ok(()),
            Phase::Emit { classes, codec, .. } => {
                let index = classes
                    .binary_search_by_key(&class.guid.to_uuid_bytes(), |id| id.guid.to_uuid_bytes())
                    .map_err(|_| NC_E_INVALID_ARG)?;
                codec.serialize_u32(index as u32).into_result()
            }
        }
    }

    /// Runs one checked write operation in the emission codec.
    fn relay(&mut self, write: impl FnOnce(&mut ComMut<'_, ISerializerAbi>) -> Result<(), NcStatus>) -> Result<(), NcStatus> {
        match &mut self.phase {
            Phase::Discover { .. } => Ok(()),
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
        self.relay(|codec| Serializer::new(codec.as_com_mut()).write(&id.0))
    }

    /// Checks logical wire nesting independently of active provider depth.
    fn depth(&self, depth: usize) -> Result<(), NcStatus> {
        if depth > self.budget.codec.depth { Err(NC_E_OUT_OF_RANGE) } else { Ok(()) }
    }

    /// Writes the host-owned portion before calling the definition's provider.
    fn begin_definition(&mut self, index: Index, class: TypeId) -> Result<(), NcStatus> {
        self.relay(|codec| {
            codec.write_record(3).into_result()?;
            codec.field(text("id")).into_result()
        })?;
        self.emit_guid(index.id())?;
        self.relay(|codec| codec.field(text("type_index")).into_result())?;
        self.emit_class_index(class)?;
        self.relay(|codec| codec.field(text("fields")).into_result())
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
    /// later, after the scope that supplied this borrow has ended. Only the
    /// root has already passed class validation and admission before discovery.
    fn schedule_arc(&mut self, source: SharedBorrow<'_, IUnknown>, root_class: Option<TypeId>) -> Result<Index, NcStatus> {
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
        let class = match root_class {
            Some(class) => class,
            None => self.class(source.type_info(), false)?,
        };
        let owner = source.try_retain()?;
        let graph = self.discovery_graph();
        let entry = Entry::Queued(Retained { owner, class });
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
        let Entry::Queued(retained) = core::mem::replace(entry, Entry::Visiting) else {
            unreachable!("queued definition")
        };
        let source = SharedBorrow::from_arc(&retained.owner);
        let view = source.query_ref::<IPersistableAbi>()?;
        let mut references = Vec::new();
        let mut dependencies = Dependencies {
            start: limits,
            references: References::Record(&mut references),
        };
        let paths = self.within_envelope(2, |save| save.body(view, 3, limits, &mut dependencies))?;
        Ok(Frame {
            owner: FrameOwner::Shared { index, retained },
            limits,
            body: Body { paths, references },
            next: 0,
        })
    }

    /// Completes the root and shared definitions in postorder without nesting
    /// independently owned provider calls. The stack contains only returned writers.
    fn discover(&mut self, root: &SaveRoot<'_>, root_class: TypeId) -> Result<RootPlan, NcStatus> {
        let limits = self.budget.paths();
        let mut stack = Vec::new();
        let frame = match root {
            SaveRoot::Arc(root) => {
                self.budget.reference()?;
                self.budget.value()?; // root variant
                self.charge_guid(3, 1)?;
                let index = self.schedule_arc(root.project()?, Some(root_class))?;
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
                let paths = self.boxed(root.project()?, 3, limits, &mut dependencies)?;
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
            let Reference::Arc(reference) = reference else {
                // Weak references impose no order. Inline boxes have already run.
                frame.next += 1;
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
        dependencies.push(Reference::Box(class))?;
        self.relay(|codec| codec.write_variant(2, text("InlineBox"), true).into_result())?;
        self.relay(|codec| {
            codec.write_record(2).into_result()?;
            codec.field(text("type_index")).into_result()
        })?;
        self.emit_class_index(class)?;
        self.relay(|codec| codec.field(text("fields")).into_result())?;
        self.within_envelope(2, |save| save.body(source.as_com_ref(), depth, limits, dependencies))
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
        result.into_result()?;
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
    Ordered,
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

    /// Opens a body or nested aggregate, then closes it immediately if empty.
    fn aggregate(&mut self, kind: Kind, count: u64, write: impl FnOnce(&mut Self) -> Result<(), NcStatus>) -> Result<(), NcStatus> {
        // The first record is the object's body. A nested value reserves a
        // parent slot, and the parent stays open during the child operation.
        if self.shape.depth != 0 || self.shape.finished || kind != Kind::Record {
            self.shape.value()?;
        }
        self.save.depth(self.base + self.shape.depth + 1 + usize::from(count != 0))?;
        self.save.budget.enter_write_level()?;
        self.shape.stack[self.shape.depth] = Container { kind, left: count, ready: false };
        self.shape.depth += 1;
        self.enclosing.aggregates(self.shape.depth - 1)?;
        write(self)?;
        self.complete_value();
        Ok(())
    }

    /// Retires exhausted ancestors only after their final child succeeds.
    fn complete_value(&mut self) {
        while self.shape.depth != 0 && self.shape.stack[self.shape.depth - 1].left == 0 {
            self.shape.depth -= 1;
            self.save.budget.leave_write_level();
        }
        self.shape.finished = self.shape.depth == 0;
    }

    /// Charges one provider field or element and completes it after dispatch.
    fn value(&mut self, write: impl FnOnce(&mut Self) -> Result<(), NcStatus>) -> Result<(), NcStatus> {
        self.shape.value()?;
        self.save.depth(self.base + self.shape.depth + 1)?;
        self.save.budget.enter_write_level()?;
        self.save.budget.leave_write_level();
        write(self)?;
        self.complete_value();
        Ok(())
    }

    /// Validates a text argument. Only string values have a host byte bound.
    fn checked_text(value: NcCopyFromBufferOffset<'_, u8>) -> Result<(), NcStatus> {
        if value.offset() != 0 {
            return Err(NC_E_INVALID_ARG);
        }
        core::str::from_utf8(value.as_slice()).map(|_| ()).map_err(|_| NC_E_INVALID_ARG)
    }

    fn reference(&mut self, index: u32, name: &str, id: ObjectId) -> Result<(), NcStatus> {
        self.save.relay(|codec| codec.write_variant(index, text(name), true).into_result())?;
        self.save.emit_guid(id)
    }
}

macro_rules! scalar_writer {
    ($($method:ident ($($arg:ident : $ty:ty),*)),* $(,)?) => {$ (
        fn $method(&mut self, $($arg: $ty),*) -> ComResult<(), NcStatus> {
            self.attempt(|this| this.value(|this| this.save.relay(|codec| codec.$method($($arg),*).into_result()))).into()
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

    fn serialize_string(&mut self, value: NcCopyFromBufferOffset<'_, u8>) -> ComResult<(), NcStatus> {
        self.attempt(|this| {
            this.save.budget.text(value.as_slice().len())?;
            Self::checked_text(value)?;
            this.value(|this| this.save.relay(|codec| codec.serialize_string(value).into_result()))
        })
        .into()
    }
    fn field(&mut self, name: NcCopyFromBufferOffset<'_, u8>) -> ComResult<(), NcStatus> {
        self.attempt(|this| {
            Self::checked_text(name)?;
            this.shape.field()?;
            this.save.relay(|codec| codec.field(name).into_result())
        })
        .into()
    }
    fn write_record(&mut self, fields: u32) -> ComResult<(), NcStatus> {
        self.attempt(|this| {
            this.aggregate(Kind::Record, fields.into(), |this| {
                this.save.budget.container(fields as usize, 1, 1)?;
                this.save.relay(|codec| codec.write_record(fields).into_result())
            })
        })
        .into()
    }
    fn write_sequence(&mut self, length: u32) -> ComResult<(), NcStatus> {
        self.attempt(|this| {
            this.aggregate(Kind::Ordered, length.into(), |this| {
                this.save.budget.container(length as usize, 1, 1)?;
                this.save.relay(|codec| codec.write_sequence(length).into_result())
            })
        })
        .into()
    }
    fn write_map(&mut self, pairs: u32) -> ComResult<(), NcStatus> {
        self.attempt(|this| {
            this.aggregate(Kind::Ordered, u64::from(pairs) * 2, |this| {
                this.save.budget.container(pairs as usize, 2, 1)?;
                this.save.relay(|codec| codec.write_map(pairs).into_result())
            })
        })
        .into()
    }
    fn write_option(&mut self, present: bool) -> ComResult<(), NcStatus> {
        self.attempt(|this| {
            this.aggregate(Kind::Ordered, u64::from(present), |this| {
                this.save.relay(|codec| codec.write_option(present).into_result())
            })
        })
        .into()
    }
    fn write_variant(&mut self, index: u32, name: NcCopyFromBufferOffset<'_, u8>, has_payload: bool) -> ComResult<(), NcStatus> {
        self.attempt(|this| {
            Self::checked_text(name)?;
            this.aggregate(Kind::Ordered, u64::from(has_payload), |this| {
                this.save.relay(|codec| codec.write_variant(index, name, has_payload).into_result())
            })
        })
        .into()
    }
    fn fail(&mut self, status: NcStatus, _: NcCopyFromBufferOffset<'_, u8>) -> ComResult<(), NcStatus> {
        self.attempt(|_| Err(status)).into()
    }
    fn finish(&mut self) -> ComResult<(), NcStatus> {
        self.attempt(|_| Err(NC_E_INVALID_ARG)).into()
    }
}

impl IObjectWriter for Writer<'_, '_, '_, '_> {
    fn write_arc(&mut self, source: SharedBorrow<'_, IUnknown>) -> ComResult<(), NcStatus> {
        self.attempt(|this| {
            this.value(|this| {
                this.save.budget.reference()?;
                this.save.charge_guid(this.base + this.shape.depth + 2, 1)?;
                let aggregate_depth = this.shape.depth - 1;
                let available = this.enclosing.for_child(aggregate_depth)?;
                match &this.save.phase {
                    Phase::Discover { .. } => {
                        let index = this.save.schedule_arc(source, None)?;
                        this.dependencies.arc(index, available)?;
                        this.reference(0, "ArcRef", index.id())
                    }
                    Phase::Emit { graph, .. } => {
                        let index = graph.completed_index(source.allocation_key())?;
                        let Entry::Complete { body, .. } = &graph.entries[index.0] else {
                            unreachable!("completed index")
                        };
                        this.dependencies.arc(index, available)?;
                        this.enclosing.include_child(aggregate_depth, body.paths)?;
                        this.reference(0, "ArcRef", index.id())
                    }
                }
            })
        })
        .into()
    }
    fn write_weak(&mut self, source: WeakBorrow<'_, IUnknown>) -> ComResult<(), NcStatus> {
        self.attempt(|this| {
            this.value(|this| {
                this.save.budget.reference()?;
                this.save.budget.weak()?;
                this.save.charge_guid(this.base + this.shape.depth + 2, 1)?;
                let index = this.save.weak(source)?;
                this.dependencies.push(Reference::Weak(index))?;
                this.reference(1, "WeakRef", index.id())
            })
        })
        .into()
    }
    fn write_box(&mut self, source: BoxBorrow<'_, IPersistableAbi>) -> ComResult<(), NcStatus> {
        self.attempt(|this| {
            this.value(|this| {
                let limits = this.enclosing.for_child(this.shape.depth - 1)?;
                this.save.budget.object()?;
                let depth = this.base + this.shape.depth + 2;
                this.save.charge_box(depth)?;
                let paths = this.save.boxed(source, depth, limits, this.dependencies)?;
                this.enclosing.include_child(this.shape.depth - 1, paths)
            })
        })
        .into()
    }
}

fn text(value: &str) -> NcCopyFromBufferOffset<'_, u8> {
    NcCopyFromBufferOffset::new(0, value.as_bytes())
}

/// Root information carried from discovery into the counted write.
enum RootPlan {
    Arc(Index),
    Box(Body),
}

#[cfg(test)]
thread_local! {
    /// Isolates the observation from saves running on other test workers.
    static SHARED_VALIDATIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Counts class checks performed during one synchronous test save.
#[cfg(test)]
pub(super) fn count_shared_validations<T>(save: impl FnOnce() -> T) -> (T, usize) {
    let before = SHARED_VALIDATIONS.get();
    let result = save();
    (result, SHARED_VALIDATIONS.get() - before)
}

/// Checks the reader for the class named by the live allocation's metadata.
/// Callers obtain the metadata from a live admitted shared or boxed owning borrow.
fn validate_class(registry: &ConstructorRegistry, info: &neocogi_com_sdk::lifetime::NcObjectTypeInfo, boxed: bool) -> Result<TypeId, NcStatus> {
    #[cfg(test)]
    if !boxed {
        SHARED_VALIDATIONS.set(SHARED_VALIDATIONS.get() + 1);
    }
    // SAFETY: The owning borrow keeps its extended class table and catalog live.
    let class = TypeId {
        guid: unsafe { info.class_table() }.type_id,
    };
    let entry = registry.current(class, boxed)?;
    // SAFETY: The same borrow retains every immutable table for comparison.
    unsafe { entry.verify_class(info) }?;
    Ok(class)
}

/// Emits the canonical GUID sequence through the caller-selected codec.
fn write_classes(mut codec: ComMut<'_, ISerializerAbi>, classes: &[TypeId]) -> Result<(), NcStatus> {
    codec.write_sequence(classes.len() as u32).into_result()?;
    for class in classes {
        Serializer::new(codec.as_com_mut()).write(&class.guid)?;
    }
    Ok(())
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
    let plan = Save {
        registry,
        phase: Phase::Discover { graph: &mut graph, max_classes },
        budget: discovery_budget,
    }
    .discover(&root, class)?;
    if graph.entries.len() != graph.order.len() {
        // Discovery has drained its stack. Any remaining slot is weak-only.
        return Err(NC_E_INVALID_ARG);
    }
    let classes = graph.take_sorted_classes()?;
    let budget = GraphBudget::new(codec_limits, limits);
    let mut codec = Format::open_serializer(format, budget.codec)?;
    codec.as_com_mut().write_sequence(3).into_result()?;
    write_classes(codec.as_com_mut(), &classes)?;
    emit(registry, &classes, root, &graph, plan, codec.as_com_mut(), budget)?;
    codec.as_com_mut().finish().into_result()?;
    let output = codec.query::<ISerializationOutputAbi>().map_err(|(status, _)| status)?;
    let len = output.byte_len().into_result()?;
    if usize::try_from(len).map_err(|_| NC_E_OUT_OF_RANGE)? > codec_limits.bytes {
        return Err(NC_E_OUT_OF_RANGE);
    }
    neocogi_com::check_buffer_output::<u8>(len)?;
    Ok(output)
}

/// Writes a counted document's shared definitions and root from validated postorder.
fn emit(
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
    emission.relay(|codec| codec.write_sequence(graph.order.len() as u32).into_result())?;
    for &index in &graph.order {
        let Entry::Complete { retained, body } = &graph.entries[index.0] else {
            unreachable!("postorder entry")
        };
        let source = SharedBorrow::from_arc(&retained.owner);
        // The retained owner pins the same allocation and immutable catalog
        // admitted during discovery. Its writer and references remain live inputs.
        emission.begin_definition(index, retained.class)?;
        let limits = emission.budget.paths();
        let mut dependencies = Dependencies {
            start: limits,
            references: References::Check(&body.references),
        };
        let view = source.query_ref::<IPersistableAbi>()?;
        let paths = emission.within_envelope(1, |save| save.body(view, 3, limits, &mut dependencies))?;
        dependencies.finish()?;
        if paths != body.paths {
            return Err(NC_E_INVALID_ARG);
        }
    }
    emission.budget.leave_write_envelope(1);
    match (root, plan) {
        (SaveRoot::Arc(source), RootPlan::Arc(index)) => {
            if graph.completed_index(source.allocation_key())? != index {
                return Err(NC_E_INVALID_ARG);
            }
            emission.relay(|codec| codec.write_variant(0, text("ArcRef"), true).into_result())?;
            emission.emit_guid(index.id())?;
        }
        (SaveRoot::Box(source), RootPlan::Box(body)) => {
            let limits = emission.budget.paths();
            let mut dependencies = Dependencies {
                start: limits,
                references: References::Check(&body.references),
            };
            let measured = emission.boxed(source, 3, limits, &mut dependencies)?;
            dependencies.finish()?;
            if body.paths != measured {
                return Err(NC_E_INVALID_ARG);
            }
        }
        _ => unreachable!("the declared root policy remains fixed"),
    }
    Ok(())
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
    fn emission_consumes_the_exact_ordered_reference_list() {
        let start = OwningPaths { objects: 3, release: 5 };
        let references = [Reference::Weak(Index(0)), Reference::Weak(Index(1))];
        let check = || Dependencies {
            start,
            references: References::Check(&references),
        };
        assert_eq!(check().push(Reference::Weak(Index(1))), Err(NC_E_INVALID_ARG));
        let mut omitted = check();
        omitted.push(references[0]).unwrap();
        assert_eq!(omitted.finish(), Err(NC_E_INVALID_ARG));
        let mut complete = check();
        for reference in references {
            complete.push(reference).unwrap();
        }
        assert_eq!(complete.push(references[0]), Err(NC_E_INVALID_ARG));
    }
}
