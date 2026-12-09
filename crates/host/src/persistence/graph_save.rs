//! Postorder discovery followed by emission into a counted codec.

use std::collections::HashMap;
use core::{ffi::c_void, ptr::NonNull};
use neocogi_com_sdk::{
    BoxBorrow, ComArc, ComMut, ComRef, ComSerialize, ComWeak, IUnknown, NC_E_INVALID_ARG, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE, NcCopyFromBufferOffset,
    NcGuid, NcStatus, SharedBorrow, TypeId, WeakBorrow,
};
use neocogi_com_sdk::persistence::{GraphLimits, IObjectWriter, IPersistableAbi, ScopedObjectWriter};
use neocogi_com_sdk::serialization::{Format, ISerializationFormatAbi, ISerializer, ISerializerAbi, Serializer, scope::ScopedComObject};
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

/// Assigned file identity and optional lifetime pin until a strong owner is found.
struct Identity {
    id: ObjectId,
    pin: Option<ComWeak<IUnknown>>,
}

/// Completed strong definition, kept live throughout emission.
struct GraphObject {
    owner: ComArc<IUnknown>,
    class: TypeId,
    paths: OwningPaths,
    dependencies: Vec<ObjectId>,
}

/// Private ownership graph from the first object pass.
#[derive(Default)]
struct Graph {
    identities: HashMap<NonNull<c_void>, Identity>,
    objects: HashMap<ObjectId, GraphObject>,
    active: Vec<ObjectId>,
    order: Vec<ObjectId>,
}

impl Graph {
    /// Looks up a file ID by physical allocation. Weak pins keep reserved addresses stable.
    fn identity(&mut self, key: NonNull<c_void>, pin: impl FnOnce() -> Result<Option<ComWeak<IUnknown>>, NcStatus>) -> Result<ObjectId, NcStatus> {
        if let Some(identity) = self.identities.get(&key) {
            return Ok(identity.id);
        }
        let next = self.identities.len().checked_add(1).ok_or(NC_E_OUT_OF_RANGE)?;
        let id = ObjectId(NcGuid::from_uuid_bytes((next as u128).to_be_bytes()));
        self.identities.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        self.identities.insert(key, Identity { id, pin: pin()? });
        Ok(id)
    }
}

/// The walk consumes recorded owning references in exactly their emitted order.
enum Dependencies<'a> {
    Record(&'a mut Vec<ObjectId>),
    Check(&'a [ObjectId]),
}

impl Dependencies<'_> {
    fn push(&mut self, id: ObjectId) -> Result<(), NcStatus> {
        match self {
            Self::Record(record) => {
                record.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
                record.push(id);
                Ok(())
            }
            Self::Check(remaining) => {
                let (expected, tail) = remaining.split_first().ok_or(NC_E_INVALID_ARG)?;
                if *expected != id {
                    return Err(NC_E_INVALID_ARG);
                }
                *remaining = tail;
                Ok(())
            }
        }
    }
    fn finish(self) -> Result<(), NcStatus> {
        if matches!(self, Self::Check(remaining) if !remaining.is_empty()) {
            Err(NC_E_INVALID_ARG)
        } else {
            Ok(())
        }
    }
}

/// Discovery runs typed providers without a codec. Emission forwards checked operations.
enum Phase<'a, 'codec> {
    Discover(&'a mut Graph),
    Emit { graph: &'a Graph, codec: ComMut<'codec, ISerializerAbi> },
}

struct Save<'a, 'codec> {
    registry: &'a ConstructorRegistry,
    classes: &'a [TypeId],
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

    /// Looks up a current admitted class and its canonical type-table index.
    fn class(&self, info: &neocogi_com_sdk::lifetime::NcObjectTypeInfo, boxed: bool) -> Result<(TypeId, u32), NcStatus> {
        // SAFETY: the borrowed live owner retains its extended slot-zero class table.
        let id = TypeId {
            guid: unsafe { info.class_table() }.type_id,
        };
        self.registry.current(id, boxed)?;
        let index = self
            .classes
            .binary_search_by_key(&id.guid.to_uuid_bytes(), |id| id.guid.to_uuid_bytes())
            .map_err(|_| NC_E_INVALID_ARG)?;
        Ok((id, index as u32))
    }

    /// Runs one checked write operation in the emission codec.
    fn relay(&mut self, write: impl FnOnce(&mut ComMut<'_, ISerializerAbi>) -> Result<(), NcStatus>) -> Result<(), NcStatus> {
        match &mut self.phase {
            Phase::Discover(_) => Ok(()),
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

    /// Handles a strong reference, visiting its provider immediately only during discovery.
    fn arc(&mut self, source: SharedBorrow<'_, IUnknown>) -> Result<(ObjectId, OwningPaths), NcStatus> {
        let key = source.allocation_key();
        match &self.phase {
            Phase::Discover(graph) => {
                if let Some(identity) = graph.identities.get(&key) {
                    let id = identity.id;
                    if graph.active.contains(&id) {
                        return Err(NC_E_INVALID_ARG);
                    }
                    if let Some(object) = graph.objects.get(&id) {
                        return Ok((id, object.paths));
                    }
                }
                let count = graph.objects.len().checked_add(graph.active.len()).and_then(|count| count.checked_add(1)).ok_or(NC_E_OUT_OF_RANGE)?;
                self.budget.container(count, 0, 1)?;
            }
            Phase::Emit { graph, .. } => {
                let id = graph.identities.get(&key).ok_or(NC_E_INVALID_ARG)?.id;
                let object = graph.objects.get(&id).ok_or(NC_E_INVALID_ARG)?;
                return Ok((id, object.paths));
            }
        }
        self.budget.object()?;
        self.budget.value()?; // Arc definition record
        self.budget.container(3, 1, 1)?;
        self.charge_guid(4, 1)?;
        self.budget.value()?; // type index
        let (class, _) = self.class(source.type_info(), false)?;
        let owner = source.try_retain()?;
        let view = source.query_ref::<IPersistableAbi>()?;
        let Phase::Discover(graph) = &mut self.phase else { unreachable!() };
        let id = graph.identity(key, || Ok(None))?;
        graph.identities.get_mut(&key).expect("shared identity").pin.take();
        graph.active.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        graph.active.push(id);
        let mut dependencies = Vec::new();
        let paths = self.within_envelope(1, |save| save.body(view, 3, save.budget.paths(), &mut Dependencies::Record(&mut dependencies)))?;
        let Phase::Discover(graph) = &mut self.phase else { unreachable!() };
        graph.active.pop();
        graph.objects.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        graph.order.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        graph.objects.insert(id, GraphObject { owner, class, paths, dependencies });
        graph.order.push(id);
        Ok((id, paths))
    }

    /// Reserves a weak target's identity without writing a definition for it.
    /// A temporary weak credit keeps a weak-first allocation address stable.
    fn weak(&mut self, source: WeakBorrow<'_, IUnknown>) -> Result<ObjectId, NcStatus> {
        let key = source.allocation_key();
        match &mut self.phase {
            Phase::Discover(graph) => graph.identity(key, || source.try_query::<IUnknown>().map(Some)),
            Phase::Emit { graph, .. } => {
                let id = graph.identities.get(&key).ok_or(NC_E_INVALID_ARG)?.id;
                if graph.objects.contains_key(&id) { Ok(id) } else { Err(NC_E_INVALID_ARG) }
            }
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
        let (_, index) = self.class(source.type_info(), true)?;
        self.relay(|codec| {
            codec.begin_record(2)?;
            codec.field(text("type_index"))?;
            codec.serialize_u32(index)?;
            codec.field(text("fields"))
        })?;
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

    fn checked_text(&self, value: NcCopyFromBufferOffset<'_, u8>) -> Result<(), NcStatus> {
        if value.offset() != 0 {
            return Err(NC_E_INVALID_ARG);
        }
        if value.as_slice().len() > self.save.budget.codec.bytes {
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
            this.checked_text(value)?;
            this.value()?;
            this.save.relay(|codec| codec.serialize_string(value))
        })
    }
    fn field(&mut self, name: NcCopyFromBufferOffset<'_, u8>) -> Result<(), NcStatus> {
        self.attempt(|this| {
            this.checked_text(name)?;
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
            this.checked_text(name)?;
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
            let (id, paths) = this.save.arc(source)?;
            this.dependencies.push(id)?;
            this.enclosing.include_child(this.shape.depth - 1, paths)?;
            this.reference(0, "ArcRef", id)
        })
    }
    fn write_weak(&mut self, source: WeakBorrow<'_, IUnknown>) -> Result<(), NcStatus> {
        self.attempt(|this| {
            this.value()?;
            this.save.budget.reference()?;
            this.save.budget.weak()?;
            this.save.charge_guid(this.base + this.shape.depth + 2, 1)?;
            let id = this.save.weak(source)?;
            this.reference(1, "WeakRef", id)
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
    Arc(ObjectId),
    Box { paths: OwningPaths, dependencies: Vec<ObjectId> },
}

/// Writes the checked type list, discovers object order and emits one completed document.
pub(crate) fn save(
    registry: &ConstructorRegistry,
    format: ComRef<'_, ISerializationFormatAbi>,
    root: SaveRoot<'_>,
    codec_limits: neocogi_com_sdk::serialization::Limits,
    limits: GraphLimits,
) -> Result<Vec<u8>, NcStatus> {
    let mut discovery_budget = GraphBudget::new(codec_limits, limits);
    discovery_budget.check_root()?;
    let (info, boxed) = match &root {
        SaveRoot::Arc(owner) => (owner.type_info(), false),
        SaveRoot::Box(owner) => (owner.type_info(), true),
    };
    // SAFETY: the input keeps its genuine extended class table live.
    let id = TypeId {
        guid: unsafe { info.class_table() }.type_id,
    };
    let classes = registry.type_table(id, boxed, limits.types)?;
    charge_envelope(&mut discovery_budget, classes.len())?;
    discovery_budget.enter_write_envelope(if boxed { 1 } else { 2 })?;
    let mut codec = Format::open_serializer(format, discovery_budget.codec)?;
    {
        let mut writer = codec.as_com_mut();
        writer.begin_sequence(3)?;
        writer.begin_sequence(classes.len() as u32)?;
        for class in &classes {
            class.guid.com_serialize(&mut Serializer::new(writer.as_com_mut()))?;
        }
        writer.end_sequence()?;
    }
    let mut graph = Graph::default();
    let plan = {
        let mut discovery = Save {
            registry,
            classes: &classes,
            phase: Phase::Discover(&mut graph),
            budget: discovery_budget,
        };
        match &root {
            SaveRoot::Arc(root) => {
                discovery.budget.reference()?;
                discovery.budget.value()?; // root variant
                discovery.charge_guid(3, 1)?;
                let (id, _) = discovery.arc(root.project()?)?;
                RootPlan::Arc(id)
            }
            SaveRoot::Box(root) => {
                discovery.budget.object()?;
                discovery.budget.value()?; // root variant
                discovery.charge_box(3)?;
                let mut dependencies = Vec::new();
                let limits = discovery.budget.paths();
                let paths = discovery.boxed(root.project()?, 3, limits, &mut Dependencies::Record(&mut dependencies))?;
                RootPlan::Box { paths, dependencies }
            }
        }
    };
    if graph.identities.values().any(|identity| !graph.objects.contains_key(&identity.id)) {
        return Err(NC_E_INVALID_ARG);
    }

    let mut budget = GraphBudget::new(codec_limits, limits);
    charge_envelope(&mut budget, classes.len())?;
    let known_objects = graph.order.len().checked_add(usize::from(boxed)).ok_or(NC_E_OUT_OF_RANGE)?;
    budget.reserve_objects(known_objects)?;
    budget.enter_write_envelope(2)?;
    let mut emission = Save {
        registry,
        classes: &classes,
        phase: Phase::Emit { graph: &graph, codec: codec.as_com_mut() },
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
        emission.budget.value()?; // definition record
        emission.budget.container(3, 1, 1)?;
        emission.charge_guid(4, 1)?;
        emission.budget.value()?; // type index
    }
    emission.relay(|codec| codec.begin_sequence(graph.order.len() as u32))?;
    for id in graph.order.iter().copied() {
        let object = &graph.objects[&id];
        let source = SharedBorrow::from_arc(&object.owner);
        let (class, type_index) = emission.class(source.type_info(), false)?;
        if class != object.class {
            return Err(NC_E_INVALID_ARG);
        }
        emission.relay(|codec| {
            codec.begin_record(3)?;
            codec.field(text("id"))
        })?;
        emission.emit_guid(id)?;
        emission.relay(|codec| {
            codec.field(text("type_index"))?;
            codec.serialize_u32(type_index)?;
            codec.field(text("fields"))
        })?;
        let mut dependencies = Dependencies::Check(&object.dependencies);
        let limits = emission.budget.paths();
        let view = source.query_ref::<IPersistableAbi>()?;
        let paths = emission.within_envelope(1, |save| save.body(view, 3, limits, &mut dependencies))?;
        dependencies.finish()?;
        if paths != object.paths {
            return Err(NC_E_INVALID_ARG);
        }
        emission.relay(|codec| codec.end_record())?;
    }
    emission.relay(|codec| codec.end_sequence())?;
    emission.budget.leave_write_envelope(1);
    match (root, plan) {
        (SaveRoot::Arc(_), RootPlan::Arc(id)) => {
            emission.relay(|codec| codec.begin_variant(0, text("ArcRef")))?;
            emission.emit_guid(id)?;
        }
        (SaveRoot::Box(source), RootPlan::Box { paths, dependencies }) => {
            emission.relay(|codec| codec.begin_variant(2, text("InlineBox")))?;
            let limits = emission.budget.paths();
            let mut dependencies = Dependencies::Check(&dependencies);
            let measured = emission.boxed(source, 3, limits, &mut dependencies)?;
            dependencies.finish()?;
            if paths != measured {
                return Err(NC_E_INVALID_ARG);
            }
        }
        _ => unreachable!("the declared root policy remains fixed"),
    }
    emission.relay(|codec| {
        codec.end_variant()?;
        codec.end_sequence()?;
        codec.finish()
    })?;
    drop(emission);
    Format::copy_finished_output(&codec, codec_limits.bytes)
}

/// Charges framing written by the host around provider-owned bodies.
fn charge_envelope(budget: &mut GraphBudget, classes: usize) -> Result<(), NcStatus> {
    // Document array, type array, GUID array, then the first UUID byte.
    if budget.codec.depth < 4 {
        return Err(NC_E_OUT_OF_RANGE);
    }
    budget.container(3, 1, 1)?;
    budget.container(classes, 17, 2)?;
    budget.container(16, 1, 1)?;
    for _ in 0..3 {
        budget.value()?;
    } // document array, types array, definitions array
    for _ in 0..classes {
        for _ in 0..17 {
            budget.value()?;
        } // canonical GUID array and its bytes
    }
    Ok(())
}
