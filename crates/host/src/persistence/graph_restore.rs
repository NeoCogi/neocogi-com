//! Postorder construction through the caller's selected format.

use std::collections::{HashMap, HashSet};
use neocogi_com_sdk::{
    BoxBorrow, ComArc, ComBox, ComRef, ComMut, ComRaw, IUnknown, NC_E_INVALID_ARG, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE, NcCopyFromBufferOffset, NcGuid,
    NcOutputWriter, NcRawSharedOwner, NcStatus, SharedBorrow, TypeId,
};
use neocogi_com_sdk::persistence::{IObjectReader, IObjectReaderAbi, IWeakAssignmentAbi, ScopedObjectReader};
use neocogi_com_sdk::serialization::{Deserializer, Format, IDeserializer, IDeserializerAbi, ISerializationFormatAbi, scope::ScopedComObject};
use super::ObjectId;
use super::constructor_registry::{ConstructorRegistry, RegisteredFactory, RegisteredObjectType};
use super::graph_paths::{MAX_ACTIVE_DEPTH, OwningFrame, OwningPaths};

/// All reference forms use the same tag and name in both codecs.
const REFERENCE_NAMES: &[&str] = &["ArcRef", "WeakRef", "InlineBox"];
use super::graph_limits::GraphBudget;

/// Constructed owner held privately until the entire document is accepted.
pub(crate) enum RestoredRoot {
    Arc(ComArc<IUnknown>),
    Box(ComBox<IUnknown>),
}

/// One completed shared object and its ownership information.
struct LoadedArc {
    owner: ComArc<IUnknown>,
    paths: OwningPaths,
    used: bool,
}

/// An admitted reader and its use at this particular file type-table index.
struct AdmittedType {
    reader: RegisteredObjectType,
    used: bool,
}

/// A weak field's retained assignment, deferred until all constructors finish.
struct PendingWeak {
    target: ObjectId,
    assignment: ComArc<IWeakAssignmentAbi>,
}

/// State owned by one private restoration call.
struct Restore<'a, 'context> {
    codec: ComMut<'a, IDeserializerAbi>,
    admitted: Vec<AdmittedType>,
    arcs: HashMap<ObjectId, LoadedArc>,
    allocations: HashSet<core::ptr::NonNull<core::ffi::c_void>>,
    pending: Vec<PendingWeak>,
    context: Option<SharedBorrow<'context, IUnknown>>,
    budget: GraphBudget,
}

impl Restore<'_, '_> {
    /// Records use of a file row and selects its reader for the declared ownership.
    fn constructor(&mut self, index: u32, boxed: bool) -> Result<RegisteredObjectType, NcStatus> {
        let row = self.admitted.get_mut(index as usize).ok_or(NC_E_INVALID_ARG)?;
        if matches!(row.reader.constructor, RegisteredFactory::Box(_)) != boxed {
            return Err(NC_E_INVALID_ARG);
        }
        row.used = true;
        Ok(row.reader)
    }

    /// Reads a counted UUID without leaving the host's value and depth accounting.
    fn guid(&mut self) -> Result<NcGuid, NcStatus> {
        self.budget.container(16, 1, 1)?;
        if self.codec.begin_sequence()? != 16 {
            return Err(NC_E_INVALID_ARG);
        }
        let mut bytes = [0; 16];
        for byte in &mut bytes {
            *byte = self.read(|reader| reader.codec.deserialize_u8())?;
        }
        self.codec.end_sequence()?;
        Ok(NcGuid::from_uuid_bytes(bytes))
    }

    /// Reads one fixed-arity envelope record under the host's codec limits.
    fn record(&mut self, fields: u32) -> Result<(), NcStatus> {
        self.budget.container(fields as usize, 1, 1)?;
        if self.codec.begin_record(fields)? != fields {
            return Err(NC_E_INVALID_ARG);
        }
        Ok(())
    }

    /// Enters and closes exactly one format value for a private part of the document.
    fn read<R>(&mut self, run: impl FnOnce(&mut Self) -> Result<R, NcStatus>) -> Result<R, NcStatus> {
        self.budget.enter_value()?;
        self.codec.enter_value()?;
        let result = run(self)?;
        self.codec.leave_value()?;
        self.budget.leave_value();
        Ok(result)
    }

    /// Selects one required named value in the active record.
    fn field<R>(&mut self, name: &str, run: impl FnOnce(&mut Self) -> Result<R, NcStatus>) -> Result<R, NcStatus> {
        if !self.codec.field(text(name))? {
            return Err(NC_E_INVALID_ARG);
        }
        self.read(run)
    }

    /// Decodes the sorted allowed class table before running any constructor.
    fn read_types(&mut self, registry: &ConstructorRegistry) -> Result<(), NcStatus> {
        let count = self.codec.begin_sequence()? as usize;
        self.budget.container(count, 17, 2)?;
        if count == 0 || count > self.budget.limits.types {
            return Err(NC_E_OUT_OF_RANGE);
        }
        self.admitted.try_reserve_exact(count).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        let mut previous = None;
        for _ in 0..count {
            let guid = self.read(Self::guid)?;
            let bytes = guid.to_uuid_bytes();
            if guid == NcGuid::nil() || previous.is_some_and(|previous| previous >= bytes) {
                return Err(NC_E_INVALID_ARG);
            }
            self.admitted.push(AdmittedType { reader: registry.lookup(TypeId { guid })?, used: false });
            previous = Some(bytes);
        }
        self.codec.end_sequence()
    }

    /// Constructs every shared object in order, while its decoded children are private.
    fn definitions(&mut self, root_boxed: bool) -> Result<Option<ObjectId>, NcStatus> {
        let count = self.codec.begin_sequence()? as usize;
        self.budget.container(count, 20, 3)?;
        let known = count.checked_add(usize::from(root_boxed)).ok_or(NC_E_OUT_OF_RANGE)?;
        self.budget.reserve_objects(known)?;
        if !root_boxed && count == 0 {
            return Err(NC_E_INVALID_ARG);
        }
        let mut last = None;
        for _ in 0..count {
            last = Some(self.read(Self::definition)?);
        }
        self.codec.end_sequence()?;
        Ok(last)
    }

    fn definition(&mut self) -> Result<ObjectId, NcStatus> {
        self.record(3)?;
        let id = ObjectId(self.field("id", Self::guid)?);
        if id.0 == NcGuid::nil() || self.arcs.contains_key(&id) {
            return Err(NC_E_INVALID_ARG);
        }
        let index = self.field("type_index", |reader| reader.codec.deserialize_u32())?;
        let entry = self.constructor(index, false)?;
        self.arcs.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        self.allocations.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        let limits = self.budget.paths();
        let (root, paths) = self.field("fields", |reader| reader.construct(entry, limits))?;
        let RestoredRoot::Arc(owner) = root else {
            unreachable!("checked constructor policy")
        };
        if !self.allocations.insert(SharedBorrow::from_arc(&owner).allocation_key()) {
            return Err(NC_E_INVALID_ARG);
        }
        self.codec.end_record()?;
        self.arcs.insert(id, LoadedArc { owner, paths, used: false });
        Ok(id)
    }

    /// Constructs a box at its field location and charges it against the same document.
    fn inline_box(&mut self, limits: OwningPaths, charge: bool) -> Result<(ComBox<IUnknown>, OwningPaths), NcStatus> {
        if charge {
            self.budget.object()?;
        }
        self.record(2)?;
        let index = self.field("type_index", |reader| reader.codec.deserialize_u32())?;
        let entry = self.constructor(index, true)?;
        let (root, paths) = self.field("fields", |reader| reader.construct(entry, limits))?;
        let RestoredRoot::Box(owner) = root else {
            unreachable!("checked constructor policy")
        };
        self.codec.end_record()?;
        Ok((owner, paths))
    }

    /// Dispatches the selected receiver-free function without exposing a partially built value.
    fn construct(&mut self, entry: RegisteredObjectType, limits: OwningPaths) -> Result<(RestoredRoot, OwningPaths), NcStatus> {
        let paths = OwningFrame::new(limits)?;
        self.budget.enter_provider()?;
        let mut scoped = ScopedComObject::new(Reader {
            restore: self,
            paths,
            aggregate_depth: 0,
            value_depth: 0,
            variants: [false; MAX_ACTIVE_DEPTH],
            body: Body::Start,
            failure: None,
        });
        let root = {
            let reader = ScopedObjectReader::borrow_mut(&mut scoped);
            // SAFETY: This temporary exact scope and its writable result are owned by this call.
            unsafe { call(entry, reader.as_raw()) }
        };
        let Reader { restore, body, paths, failure, .. } = scoped.into_inner();
        restore.budget.leave_provider();
        if let Some(status) = failure {
            return Err(status);
        }
        let root = root?;
        if body != Body::Ended {
            return Err(NC_E_INVALID_ARG);
        }
        Ok((root, paths.finish()))
    }

    /// Reconstitutes a root reference or box and binds weak fields after codec acceptance.
    fn finish(mut self, boxed: bool, last: Option<ObjectId>) -> Result<RestoredRoot, NcStatus> {
        let root = self.read(|reader| {
            let case = Deserializer::with_limits(reader.codec.as_com_mut(), reader.budget.codec).variant(REFERENCE_NAMES)?;
            match (case, boxed) {
                (0, false) => reader.read(|reader| {
                    let id = ObjectId(reader.guid()?);
                    if last != Some(id) {
                        return Err(NC_E_INVALID_ARG);
                    }
                    reader.budget.reference()?;
                    let entry = reader.arcs.get_mut(&id).ok_or(NC_E_INVALID_ARG)?;
                    let owner = entry.owner.try_clone()?;
                    entry.used = true;
                    Ok(RestoredRoot::Arc(owner))
                }),
                (2, true) => reader.read(|reader| reader.inline_box(reader.budget.paths(), false).map(|(owner, _)| RestoredRoot::Box(owner))),
                _ => Err(NC_E_INVALID_ARG),
            }
        })?;
        self.codec.end_sequence()?;
        self.codec.leave_value()?;
        self.budget.leave_value();
        self.codec.finish()?;
        if self.admitted.iter().any(|entry| !entry.used)
            || self.arcs.values().any(|entry| !entry.used)
            || self.pending.iter().any(|pending| !self.arcs.contains_key(&pending.target))
        {
            return Err(NC_E_INVALID_ARG);
        }
        for pending in self.pending {
            let entry = &self.arcs[&pending.target];
            pending.assignment.assign(SharedBorrow::from_arc(&entry.owner))?;
        }
        Ok(root)
    }
}

/// Calls a process-lived, admitted constructor and verifies the completed owner.
///
/// # Safety
/// The raw reader is an exact, live mutable call-scoped view for the duration.
unsafe fn call(entry: RegisteredObjectType, reader: ComRaw<IObjectReaderAbi>) -> Result<RestoredRoot, NcStatus> {
    match entry.constructor {
        RegisteredFactory::Arc(construct) => {
            let mut output = NcRawSharedOwner::null();
            let status = unsafe { construct(reader, &mut output) };
            if status.is_err() {
                return Err(status);
            }
            let owner = unsafe { ComArc::<IUnknown>::try_from_raw(output) }?;
            // SAFETY: The adopted shared credit keeps its complete class catalog live.
            unsafe { entry.verify_class(SharedBorrow::from_arc(&owner).type_info()) }?;
            Ok(RestoredRoot::Arc(owner))
        }
        RegisteredFactory::Box(construct) => {
            let mut output = ComRaw::null();
            let status = unsafe { construct(reader, &mut output) };
            if status.is_err() {
                return Err(status);
            }
            let owner = unsafe { ComBox::<IUnknown>::try_from_raw(output) }?;
            // SAFETY: The adopted unique owner keeps its complete class catalog live.
            unsafe { entry.verify_class(BoxBorrow::from_box(&owner).type_info()) }?;
            Ok(RestoredRoot::Box(owner))
        }
    }
}

/// Opens the codec only after checking document and root admission limits.
pub(crate) fn restore(
    registry: &ConstructorRegistry,
    format: ComRef<'_, ISerializationFormatAbi>,
    bytes: &[u8],
    context: Option<SharedBorrow<'_, IUnknown>>,
    budget: GraphBudget,
    boxed: bool,
) -> Result<RestoredRoot, NcStatus> {
    budget.check_root()?;
    let mut codec = Format::open_deserializer(format, bytes, budget.codec)?;
    let mut restore = Restore {
        codec: codec.as_com_mut(),
        admitted: Vec::new(),
        arcs: HashMap::new(),
        allocations: HashSet::new(),
        pending: Vec::new(),
        context,
        budget,
    };
    restore.budget.enter_value()?;
    restore.codec.enter_value()?;
    restore.budget.container(3, 1, 1)?;
    if restore.codec.begin_sequence()? != 3 {
        return Err(NC_E_INVALID_ARG);
    }
    restore.read(|reader| reader.read_types(registry))?;
    let last = restore.read(|reader| reader.definitions(boxed))?;
    restore.finish(boxed, last)
}

/// Progress of the required object body record.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Body {
    Start,
    Active,
    Ended,
}

/// Native provider view over one private object and its currently admitted paths.
struct Reader<'r, 'codec, 'context> {
    restore: &'r mut Restore<'codec, 'context>,
    paths: OwningFrame,
    aggregate_depth: usize,
    value_depth: usize,
    variants: [bool; MAX_ACTIVE_DEPTH],
    body: Body,
    failure: Option<NcStatus>,
}

impl Reader<'_, '_, '_> {
    /// Latches the provider's first failure even when its implementation catches it.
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

    /// Charges nested aggregate depth and checks the modeled release path.
    fn open(&mut self) -> Result<(), NcStatus> {
        self.aggregate_depth = self.aggregate_depth.checked_add(1).ok_or(NC_E_OUT_OF_RANGE)?;
        self.paths.aggregates(self.aggregate_depth)
    }

    /// Closes a nested aggregate. The selected codec checks its structural kind.
    fn close(&mut self) -> Result<(), NcStatus> {
        self.aggregate_depth = self.aggregate_depth.checked_sub(1).ok_or(NC_E_INVALID_ARG)?;
        Ok(())
    }

    /// Verifies a scalar or owning value is on an entered field or element.
    fn require_value(&self) -> Result<(), NcStatus> {
        if self.body == Body::Active && self.value_depth != 0 {
            Ok(())
        } else {
            Err(NC_E_INVALID_ARG)
        }
    }

    /// A selected variant keeps its aggregate level until its value scope closes.
    fn enter_variant(&mut self) -> Result<(), NcStatus> {
        let slot = &mut self.variants[self.value_depth - 1];
        if *slot {
            return Err(NC_E_INVALID_ARG);
        }
        *slot = true;
        self.open()
    }

    /// Reads the format variant used for an owning or weak reference.
    fn reference(&mut self, expected: u32) -> Result<ObjectId, NcStatus> {
        let tag = Deserializer::with_limits(self.restore.codec.as_com_mut(), self.restore.budget.codec).variant(REFERENCE_NAMES)?;
        if tag != expected {
            return Err(NC_E_INVALID_ARG);
        }
        let id = ObjectId(self.restore.read(Restore::guid)?);
        if id.0 == NcGuid::nil() {
            return Err(NC_E_INVALID_ARG);
        }
        Ok(id)
    }
}

macro_rules! scalar_reader {
    ($($method:ident -> $ty:ty),* $(,)?) => {$(
        fn $method(&mut self) -> Result<$ty, NcStatus> {
            self.attempt(|this| {
                this.require_value()?;
                this.restore.codec.$method()
            })
        }
    )*};
}

impl IDeserializer for Reader<'_, '_, '_> {
    scalar_reader!(deserialize_unit -> (), deserialize_bool -> bool, deserialize_u8 -> u8, deserialize_u16 -> u16,
        deserialize_u32 -> u32, deserialize_u64 -> u64, deserialize_i8 -> i8, deserialize_i16 -> i16, deserialize_i32 -> i32,
        deserialize_i64 -> i64, deserialize_f32 -> f32, deserialize_f64 -> f64);

    fn enter_value(&mut self) -> Result<(), NcStatus> {
        self.attempt(|this| {
            if this.body != Body::Active {
                return Err(NC_E_INVALID_ARG);
            }
            this.restore.budget.enter_value()?;
            this.restore.codec.enter_value()?;
            this.value_depth += 1;
            Ok(())
        })
    }
    fn leave_value(&mut self) -> Result<(), NcStatus> {
        self.attempt(|this| {
            this.require_value()?;
            this.restore.codec.leave_value()?;
            this.value_depth -= 1;
            if core::mem::take(&mut this.variants[this.value_depth]) {
                this.close()?;
            }
            this.restore.budget.leave_value();
            Ok(())
        })
    }
    fn string_len(&mut self) -> Result<u32, NcStatus> {
        self.attempt(|this| {
            this.require_value()?;
            let len = this.restore.codec.string_len()?;
            if len as usize > this.restore.budget.codec.bytes {
                return Err(NC_E_OUT_OF_RANGE);
            }
            Ok(len)
        })
    }
    fn copy_string(&mut self, output: NcOutputWriter<'_, u8>) -> Result<u32, NcStatus> {
        self.attempt(|this| {
            this.require_value()?;
            // The caller already owns the admitted output region. The codec
            // checks how much of it the string needs and publishes that prefix.
            this.restore.codec.copy_string(output.forward()?)
        })
    }
    fn begin_record(&mut self, maximum: u32) -> Result<u32, NcStatus> {
        self.attempt(|this| {
            let root = this.body == Body::Start;
            if root {
                this.body = Body::Active;
            } else {
                this.require_value()?;
                this.open()?;
            }
            let count = this.restore.codec.begin_record(maximum)?;
            this.restore.budget.container(count as usize, 1, 1)?;
            if count > maximum {
                return Err(NC_E_INVALID_ARG);
            }
            Ok(count)
        })
    }
    fn field(&mut self, name: NcCopyFromBufferOffset<'_, u8>) -> Result<bool, NcStatus> {
        self.attempt(|this| {
            if this.body != Body::Active {
                return Err(NC_E_INVALID_ARG);
            }
            this.restore.codec.field(name)
        })
    }
    fn end_record(&mut self) -> Result<(), NcStatus> {
        self.attempt(|this| {
            if this.body != Body::Active {
                return Err(NC_E_INVALID_ARG);
            }
            this.restore.codec.end_record()?;
            if this.aggregate_depth == 0 {
                if this.value_depth != 0 {
                    return Err(NC_E_INVALID_ARG);
                }
                this.body = Body::Ended;
            } else {
                this.close()?;
            }
            Ok(())
        })
    }
    fn begin_sequence(&mut self) -> Result<u32, NcStatus> {
        self.attempt(|this| {
            this.require_value()?;
            this.open()?;
            let count = this.restore.codec.begin_sequence()?;
            this.restore.budget.container(count as usize, 1, 1)?;
            Ok(count)
        })
    }
    fn end_sequence(&mut self) -> Result<(), NcStatus> {
        self.attempt(|this| {
            this.restore.codec.end_sequence()?;
            this.close()
        })
    }
    fn begin_map(&mut self) -> Result<u32, NcStatus> {
        self.attempt(|this| {
            this.require_value()?;
            this.open()?;
            let count = this.restore.codec.begin_map()?;
            this.restore.budget.container(count as usize, 2, 1)?;
            Ok(count)
        })
    }
    fn end_map(&mut self) -> Result<(), NcStatus> {
        self.attempt(|this| {
            this.restore.codec.end_map()?;
            this.close()
        })
    }
    fn variant_is(&mut self, ordinal: u32, name: NcCopyFromBufferOffset<'_, u8>) -> Result<bool, NcStatus> {
        self.attempt(|this| {
            this.require_value()?;
            let matched = this.restore.codec.variant_is(ordinal, name)?;
            if matched {
                this.enter_variant()?;
            }
            Ok(matched)
        })
    }
    fn option_present(&mut self) -> Result<bool, NcStatus> {
        self.attempt(|this| {
            this.require_value()?;
            let present = this.restore.codec.option_present()?;
            if present {
                this.enter_variant()?;
            }
            Ok(present)
        })
    }
    fn fail(&mut self, status: NcStatus, _: NcCopyFromBufferOffset<'_, u8>) -> Result<(), NcStatus> {
        self.attempt(|_| Err(status))
    }
    fn finish(&mut self) -> Result<(), NcStatus> {
        self.attempt(|_| Err(NC_E_INVALID_ARG))
    }
}

impl IObjectReader for Reader<'_, '_, '_> {
    fn read_arc(&mut self) -> Result<ComArc<IUnknown>, NcStatus> {
        self.attempt(|this| {
            this.require_value()?;
            this.restore.budget.reference()?;
            let id = this.reference(0)?;
            let entry = this.restore.arcs.get_mut(&id).ok_or(NC_E_INVALID_ARG)?;
            this.paths.include_child(this.aggregate_depth, entry.paths)?;
            let result = entry.owner.try_clone()?;
            entry.used = true;
            Ok(result)
        })
    }
    fn read_box(&mut self) -> Result<ComBox<IUnknown>, NcStatus> {
        self.attempt(|this| {
            this.require_value()?;
            let limits = this.paths.for_child(this.aggregate_depth)?;
            let tag = Deserializer::with_limits(this.restore.codec.as_com_mut(), this.restore.budget.codec).variant(REFERENCE_NAMES)?;
            if tag != 2 {
                return Err(NC_E_INVALID_ARG);
            }
            let (owner, paths) = this.restore.read(|restore| restore.inline_box(limits, true))?;
            this.paths.include_child(this.aggregate_depth, paths)?;
            Ok(owner)
        })
    }
    fn read_weak_into(&mut self, assignment: SharedBorrow<'_, IWeakAssignmentAbi>) -> Result<(), NcStatus> {
        self.attempt(|this| {
            this.require_value()?;
            this.restore.budget.reference()?;
            this.restore.budget.weak()?;
            let target = this.reference(1)?;
            this.restore.pending.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
            this.restore.pending.push(PendingWeak {
                target,
                assignment: assignment.try_retain()?,
            });
            Ok(())
        })
    }
    fn construction_context(&mut self) -> Result<Option<ComArc<IUnknown>>, NcStatus> {
        self.attempt(|this| this.restore.context.as_ref().map(SharedBorrow::try_retain).transpose())
    }
}

fn text(value: &str) -> NcCopyFromBufferOffset<'_, u8> {
    NcCopyFromBufferOffset::new(0, value.as_bytes())
}

#[cfg(all(test, not(miri)))]
mod tests;
