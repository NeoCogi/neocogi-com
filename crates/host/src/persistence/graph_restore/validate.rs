//! Decode the graph according to the schema selected by each file GUID.
//! No application callbacks run here, including for inline boxes.
use super::*;
use neocogi_com::{ComOptionTag, ComResultTag};

/// Current source session. The document stays open between reading the
/// type table and decoding the values with their indexed schemas.
pub(super) struct Input<'codec> {
    codec: ComMut<'codec, IDeserializerAbi>,
    budget: GraphBudget,
}

impl<'codec> Input<'codec> {
    /// Borrows one source with the same limits used to open it.
    pub(super) fn new(codec: ComMut<'codec, IDeserializerAbi>, budget: GraphBudget) -> Self {
        Self { codec, budget }
    }

    /// Charge the host budget even for a provider accepting looser limits.
    fn enter(&mut self) -> Result<(), NcStatus> {
        self.budget.enter_value()?;
        self.codec.enter_value().into_result()
    }

    /// Require complete consumption before returning to the parent value.
    fn leave(&mut self) -> Result<(), NcStatus> {
        self.codec.leave_value().into_result()?;
        self.budget.leave_value();
        Ok(())
    }

    /// Reads a counted UUID without leaving the host's value and depth accounting.
    fn guid(&mut self) -> Result<NcGuid, NcStatus> {
        self.budget.container(16, 1, 1)?;
        if self.codec.read_sequence().into_result()? != 16 {
            return Err(NC_E_INVALID_ARG);
        }
        let mut bytes = [0; 16];
        for byte in &mut bytes {
            *byte = self.read(|reader| reader.codec.deserialize_u8().into_result())?;
        }
        Ok(NcGuid::from_uuid_bytes(bytes))
    }

    /// Graph references have a required payload in every declared case.
    fn select_reference(&mut self, index: u32) -> Result<(), NcStatus> {
        let name = REFERENCE_NAMES[index as usize];
        if !self.codec.variant_is(index, text(name), true).into_result()? {
            return Err(NC_E_INVALID_ARG);
        }
        Ok(())
    }

    /// Reads one fixed-arity envelope record under the host's codec limits.
    fn record(&mut self, fields: u32) -> Result<(), NcStatus> {
        self.budget.container(fields as usize, 1, 1)?;
        if self.codec.read_record(fields).into_result()? != fields {
            return Err(NC_E_INVALID_ARG);
        }
        Ok(())
    }

    /// Enters and closes exactly one format value for a private part of the document.
    fn read<R>(&mut self, run: impl FnOnce(&mut Self) -> Result<R, NcStatus>) -> Result<R, NcStatus> {
        self.enter()?;
        let result = run(self)?;
        self.leave()?;
        Ok(result)
    }

    /// Selects one required named value in the active record.
    fn field<R>(&mut self, name: &str, run: impl FnOnce(&mut Self) -> Result<R, NcStatus>) -> Result<R, NcStatus> {
        if !self.codec.field(text(name)).into_result()? {
            return Err(NC_E_INVALID_ARG);
        }
        self.read(run)
    }

    /// Resolve every file row before reserving or decoding any object bodies.
    pub(super) fn header(&mut self, registry: &ConstructorRegistry) -> Result<Vec<RegisteredObjectType>, NcStatus> {
        self.enter()?;
        self.budget.container(3, 1, 1)?;
        if self.codec.read_sequence().into_result()? != 3 {
            return Err(NC_E_INVALID_ARG);
        }
        self.enter()?;
        let count = self.codec.read_sequence().into_result()? as usize;
        self.budget.container(count, 17, 2)?;
        if count == 0 || count > self.budget.limits.types {
            return Err(NC_E_OUT_OF_RANGE);
        }
        let mut classes = Vec::new();
        classes.try_reserve_exact(count).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        let mut previous = None;
        for _ in 0..count {
            let guid = self.read(Self::guid)?;
            let bytes = guid.to_uuid_bytes();
            if guid == NcGuid::nil() || previous.is_some_and(|previous| previous >= bytes) {
                return Err(NC_E_INVALID_ARG);
            }
            classes.push(registry.lookup(TypeId { guid })?);
            previous = Some(bytes);
        }
        self.leave()?;
        Ok(classes)
    }

    /// Decode a complete graph, then relinquish the source and all temporary
    /// reference bookkeeping before handing values to the registered readers.
    pub(super) fn validate<'s>(self, classes: &[RegisteredObjectType], schemas: &'s [SchemaIndex<'static>], boxed: bool) -> Result<Validated<'s>, NcStatus> {
        let mut used = Vec::new();
        used.try_reserve_exact(classes.len()).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        used.resize(classes.len(), false);
        let mut graph = Graph {
            input: self,
            classes,
            schemas,
            used,
            ids: HashMap::new(),
            definitions: Vec::new(),
            owners: Vec::new(),
            pending: Vec::new(),
            nodes: Vec::new(),
            text: Vec::new(),
        };
        graph.definitions(boxed)?;
        let root = graph.root(boxed)?;
        graph.input.leave()?;
        graph.input.codec.finish().into_result()?;
        if graph.used.contains(&false) || graph.owners.iter().any(|owner| !owner.used) {
            return Err(NC_E_INVALID_ARG);
        }
        for weak in graph.pending {
            let index = *graph.ids.get(&weak.target).ok_or(NC_E_INVALID_ARG)?;
            graph.classes[graph.definitions[index].class].require_interface(weak.iid, weak.digest)?;
            graph.nodes[weak.node].value = Value::Weak(index);
        }
        Ok(Validated {
            definitions: graph.definitions,
            nodes: graph.nodes,
            text: graph.text,
            root,
        })
    }
}

/// Validation-only data for one earlier shared definition.
struct Owner {
    /// Each alias must admit the entire remaining ownership and release path.
    paths: OwningPaths,
    /// A strong incoming reference from a later definition or the root.
    used: bool,
}

/// Deferred document reference. The target can be the enclosing definition.
struct ForwardWeak {
    /// Node reserved for the checked index. The caller cannot observe it yet.
    node: usize,
    target: ObjectId,
    iid: NcGuid,
    digest: &'static [u8; 32],
}

/// Per-operation schema, reference and resource checks. The host never
/// materializes an application object until the source has finished.
struct Graph<'codec, 'classes, 's> {
    input: Input<'codec>,
    classes: &'classes [RegisteredObjectType],
    schemas: &'s [SchemaIndex<'static>],
    /// Membership is per file row, even when two aliases have the same reader.
    used: Vec<bool>,
    /// Only complete definitions are available for an owning reference.
    ids: HashMap<ObjectId, usize>,
    definitions: Vec<Definition>,
    owners: Vec<Owner>,
    pending: Vec<ForwardWeak>,
    /// Values are stored flat so dropping a failed document is iterative.
    nodes: Vec<Node<'s>>,
    text: Vec<u8>,
}

impl<'s> Graph<'_, '_, 's> {
    /// Select the exact ownership policy for a file row and mark it used.
    fn class(&mut self, boxed: bool) -> Result<usize, NcStatus> {
        let class = self.input.field("type_index", |input| input.codec.deserialize_u32().into_result())? as usize;
        let row = self.classes.get(class).ok_or(NC_E_INVALID_ARG)?;
        if matches!(row.constructor, RegisteredFactory::Box(_)) != boxed {
            return Err(NC_E_INVALID_ARG);
        }
        self.used[class] = true;
        Ok(class)
    }

    /// Backward-only strong references make the incoming-use check sufficient
    /// for reachability. Any disconnected component has an unused last owner.
    fn definitions(&mut self, boxed: bool) -> Result<(), NcStatus> {
        self.input.enter()?;
        let count = self.input.codec.read_sequence().into_result()? as usize;
        self.input.budget.container(count, 20, 3)?;
        let known = count.checked_add(usize::from(boxed)).ok_or(NC_E_OUT_OF_RANGE)?;
        self.input.budget.reserve_objects(known)?;
        if !boxed && count == 0 {
            return Err(NC_E_INVALID_ARG);
        }
        for _ in 0..count {
            self.input.enter()?;
            self.input.record(3)?;
            let id = ObjectId(self.input.field("id", Input::guid)?);
            if id.0 == NcGuid::nil() || self.ids.contains_key(&id) {
                return Err(NC_E_INVALID_ARG);
            }
            let class = self.class(false)?;
            let fields = self.nodes.len();
            let paths = self.body(class, self.input.budget.paths())?;
            self.input.leave()?;
            self.ids.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
            self.definitions.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
            self.owners.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
            self.ids.insert(id, self.definitions.len());
            self.definitions.push(Definition { class, fields });
            self.owners.push(Owner { paths, used: false });
        }
        self.input.leave()
    }

    /// The caller specifies the exact root slot before any reader runs.
    fn root(&mut self, boxed: bool) -> Result<Root, NcStatus> {
        self.input.enter()?;
        let root = if boxed {
            let node = self.nodes.len();
            self.inline(self.input.budget.paths(), None)?;
            Root::Box(node)
        } else {
            let id = self.reference(0)?;
            let index = *self.ids.get(&id).ok_or(NC_E_INVALID_ARG)?;
            if index + 1 != self.definitions.len() {
                return Err(NC_E_INVALID_ARG);
            }
            self.owners[index].used = true;
            Root::Arc(index)
        };
        self.input.leave()?;
        Ok(root)
    }

    /// Reserve a single value after its enclosing scope was charged. The
    /// returned index stays valid as the vector grows beneath an aggregate.
    fn push(&mut self, value: Value<'s>) -> Result<usize, NcStatus> {
        self.nodes.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        let index = self.nodes.len();
        self.nodes.push(Node { value, end: index + 1 });
        Ok(index)
    }

    /// Record a complete subtree as a half-open interval in the flat buffer.
    fn complete(&mut self, index: usize) {
        self.nodes[index].end = self.nodes.len();
    }

    /// Decode the application record at the same depth its constructor will
    /// occupy, including the extra native call level for each object.
    fn body(&mut self, class: usize, limits: OwningPaths) -> Result<OwningPaths, NcStatus> {
        if !self.input.codec.field(text("fields")).into_result()? {
            return Err(NC_E_INVALID_ARG);
        }
        self.input.enter()?;
        self.input.budget.enter_provider()?;
        let mut paths = OwningFrame::new(limits)?;
        let schema = &self.schemas[class];
        self.record(schema, schema.root(), &mut paths, 0)?;
        self.input.budget.leave_provider();
        self.input.leave()?;
        Ok(paths.finish())
    }

    /// The format selects each required field. Store its value in declaration
    /// order even when the physical encoding was ordered differently.
    fn record(&mut self, schema: &'s SchemaIndex<'static>, fields: &'s [SchemaField<'static>], paths: &mut OwningFrame, depth: usize) -> Result<(), NcStatus> {
        self.input.record(fields.len() as u32)?;
        let start = self.push(Value::Record(fields))?;
        for field in fields {
            if !self.input.codec.field(text(field.name)).into_result()? {
                return Err(NC_E_INVALID_ARG);
            }
            self.field(schema, field.ty, paths, depth)?;
        }
        self.complete(start);
        Ok(())
    }

    /// Variants distinguish shared and weak references independently of the
    /// object ID. A weak target may be resolved later, but its ID cannot be nil.
    fn reference(&mut self, kind: u32) -> Result<ObjectId, NcStatus> {
        self.input.budget.reference()?;
        self.input.select_reference(kind)?;
        let id = self.input.read(Input::guid)?;
        if id == NcGuid::nil() {
            return Err(NC_E_INVALID_ARG);
        }
        Ok(ObjectId(id))
    }

    /// Inline boxes have an independent reader and no entry in the shared ID
    /// map. The boxed root was included in the initial object reservation.
    fn inline(&mut self, limits: OwningPaths, required: Option<(NcGuid, &[u8; 32])>) -> Result<OwningPaths, NcStatus> {
        if required.is_some() {
            self.input.budget.object()?;
        }
        self.input.select_reference(2)?;
        self.input.enter()?;
        self.input.record(2)?;
        let class = self.class(true)?;
        if let Some((iid, digest)) = required {
            self.classes[class].require_interface(iid, digest)?;
        }
        let start = self.push(Value::Box(class))?;
        let paths = self.body(class, limits)?;
        self.complete(start);
        self.input.leave()?;
        Ok(paths)
    }

    /// Decode one required member or element from its exact type. The codec
    /// depth bound applies to all recursive calls, including empty payloads.
    fn field(&mut self, schema: &'s SchemaIndex<'static>, ty: SchemaRef, paths: &mut OwningFrame, depth: usize) -> Result<(), NcStatus> {
        self.input.enter()?;
        let ty = schema.resolve(ty)?;
        match ty {
            SchemaType::Unit => {
                self.input.codec.deserialize_unit().into_result()?;
                self.push(Value::Unit)?;
            }
            SchemaType::Scalar(scalar) => self.scalar(scalar, paths, depth)?,
            SchemaType::Text => self.string()?,
            SchemaType::Arc(iid, digest) => {
                let id = self.reference(0)?;
                let index = *self.ids.get(&id).ok_or(NC_E_INVALID_ARG)?;
                self.classes[self.definitions[index].class].require_interface(iid, digest)?;
                paths.include_child(depth, self.owners[index].paths)?;
                self.owners[index].used = true;
                self.push(Value::Arc(index))?;
            }
            SchemaType::Weak(iid, digest) => {
                self.input.budget.weak()?;
                let target = self.reference(1)?;
                self.pending.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
                // This private slot becomes a Weak value only after the whole
                // document establishes the target and its signed interfaces.
                let node = self.push(Value::Unit)?;
                self.pending.push(ForwardWeak { node, target, iid, digest });
            }
            SchemaType::Box(iid, digest) => {
                let child = self.inline(paths.for_child(depth)?, Some((iid, digest)))?;
                paths.include_child(depth, child)?;
            }
            aggregate @ (SchemaType::Record(_)
            | SchemaType::Sequence(_)
            | SchemaType::Array(_, _)
            | SchemaType::Option(_)
            | SchemaType::Result(_, _)
            | SchemaType::Enum(_)) => {
                let depth = depth + 1;
                paths.aggregates(depth)?;
                self.aggregate(schema, aggregate, paths, depth)?;
            }
        }
        self.input.leave()
    }

    /// Check the count before accessing any elements. Arrays and tuples
    /// use the format's sequence encoding with their declared arity.
    fn sequence(&mut self, required: Option<u32>) -> Result<(usize, u32), NcStatus> {
        let count = self.input.codec.read_sequence().into_result()?;
        self.input.budget.container(count as usize, 1, 1)?;
        if required.is_some_and(|expected| expected != count) {
            return Err(NC_E_INVALID_ARG);
        }
        Ok((self.push(Value::Sequence(count))?, count))
    }

    /// Decode the active payload only. The schema index already checked every
    /// inactive type and reference in the declaration.
    fn aggregate(&mut self, schema: &'s SchemaIndex<'static>, ty: SchemaType<'s, 'static>, paths: &mut OwningFrame, depth: usize) -> Result<(), NcStatus> {
        match ty {
            SchemaType::Record(fields) => self.record(schema, fields, paths, depth),
            SchemaType::Sequence(child) | SchemaType::Array(child, _) => {
                let exact = if let SchemaType::Array(_, len) = ty { Some(len) } else { None };
                let (start, count) = self.sequence(exact)?;
                for _ in 0..count {
                    self.field(schema, child, paths, depth)?;
                }
                self.complete(start);
                Ok(())
            }
            SchemaType::Option(child) => {
                let (start, ordinal) = self.variant(ComOption::<()>::__NC_CASES.iter().copied())?;
                if ordinal == ComOptionTag::Some as usize {
                    self.field(schema, child, paths, depth)?;
                }
                self.complete(start);
                Ok(())
            }
            SchemaType::Result(ok, err) => {
                let (start, ordinal) = self.variant(ComResult::<(), ()>::__NC_CASES.iter().copied())?;
                self.field(schema, if ordinal == ComResultTag::Ok as usize { ok } else { err }, paths, depth)?;
                self.complete(start);
                Ok(())
            }
            SchemaType::Enum(cases) => self.enumeration(schema, cases, paths, depth),
            _ => unreachable!("only aggregate values enter this scope"),
        }
    }

    /// Probe in declared order. A failed probe leaves the value untouched.
    fn variant(&mut self, cases: impl Iterator<Item = (&'static str, bool)>) -> Result<(usize, usize), NcStatus> {
        for (index, (name, payload)) in cases.enumerate() {
            let ordinal = index as u32;
            if self.input.codec.variant_is(ordinal, text(name), payload).into_result()? {
                let start = self.push(Value::Variant { ordinal, name, payload })?;
                return Ok((start, index));
            }
        }
        Err(NC_E_INVALID_ARG)
    }

    /// A tuple with one saved member uses that member directly. Empty
    /// tuple and record payloads both have a value, unlike a unit case.
    fn enumeration(
        &mut self,
        schema: &'s SchemaIndex<'static>,
        cases: &'s [SchemaCase<'static>],
        paths: &mut OwningFrame,
        depth: usize,
    ) -> Result<(), NcStatus> {
        let (start, index) = self.variant(cases.iter().map(|case| (case.name, case.payload != VariantPayload::Unit)))?;
        let case = &cases[index];
        match case.payload {
            VariantPayload::Unit => {}
            VariantPayload::Tuple if case.fields.len() == 1 => self.field(schema, case.fields[0].ty, paths, depth)?,
            VariantPayload::Tuple | VariantPayload::Named => {
                self.input.enter()?;
                paths.aggregates(depth + 1)?;
                if case.payload == VariantPayload::Named {
                    self.record(schema, &case.fields, paths, depth + 1)?;
                } else {
                    let (tuple, _) = self.sequence(Some(case.fields.len() as u32))?;
                    for field in &case.fields {
                        self.field(schema, field.ty, paths, depth + 1)?;
                    }
                    self.complete(tuple);
                }
                self.input.leave()?;
            }
        }
        self.complete(start);
        Ok(())
    }

    /// Numeric enums and flags use the declared storage scalar. Keep GUIDs
    /// in the exact byte sequence form expected by the SDK's field reader.
    fn scalar(&mut self, ty: ScalarType, paths: &mut OwningFrame, depth: usize) -> Result<(), NcStatus> {
        let codec = &mut self.input.codec;
        let value = match ty {
            ScalarType::Bool => Value::Bool(codec.deserialize_bool().into_result()?),
            ScalarType::U8 => Value::U8(codec.deserialize_u8().into_result()?),
            ScalarType::U16 => Value::U16(codec.deserialize_u16().into_result()?),
            ScalarType::U32 => Value::U32(codec.deserialize_u32().into_result()?),
            ScalarType::U64 => Value::U64(codec.deserialize_u64().into_result()?),
            ScalarType::I8 => Value::I8(codec.deserialize_i8().into_result()?),
            ScalarType::I16 => Value::I16(codec.deserialize_i16().into_result()?),
            ScalarType::I32 | ScalarType::Status => Value::I32(codec.deserialize_i32().into_result()?),
            ScalarType::I64 => Value::I64(codec.deserialize_i64().into_result()?),
            ScalarType::F32 => Value::F32(codec.deserialize_f32().into_result()?),
            ScalarType::F64 => Value::F64(codec.deserialize_f64().into_result()?),
            ScalarType::Guid => {
                paths.aggregates(depth + 1)?;
                let id = self.input.guid()?;
                let start = self.push(Value::Sequence(16))?;
                for byte in id.to_uuid_bytes() {
                    self.push(Value::U8(byte))?;
                }
                self.complete(start);
                return Ok(());
            }
        };
        self.push(value)?;
        Ok(())
    }

    /// Copy straight into the pooled spare capacity. Both reported lengths
    /// must match the admitted length before publishing even a private slice.
    fn string(&mut self) -> Result<(), NcStatus> {
        let len = self.input.codec.string_len().into_result()? as usize;
        self.input.budget.text(len)?;
        let start = self.text.len();
        self.text.try_reserve(len).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        let mut published = 0;
        let output = NcOutput::from_slots(0, &mut self.text.spare_capacity_mut()[..len], &mut published)?;
        let copied = self.input.codec.copy_string(output).into_result()? as usize;
        if copied != len || published != len {
            return Err(NC_E_INVALID_ARG);
        }
        // SAFETY: The checked direct output published exactly len initialized
        // u8 slots. try_reserve admitted start + len and no reallocation occurred.
        unsafe { self.text.set_len(start + len) };
        core::str::from_utf8(&self.text[start..]).map_err(|_| NC_E_INVALID_ARG)?;
        self.push(Value::Text { start, len })?;
        Ok(())
    }
}
