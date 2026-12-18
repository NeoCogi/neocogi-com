//! Validate an entire graph through one format session before any constructor runs.
//! The selected reader then consumes typed values from this private document.

use std::collections::{HashMap, HashSet};
use neocogi_com_sdk::{
    BoxBorrow, ComArc, ComBox, ComMut, ComOption, ComRaw, ComRef, ComResult, IUnknown, NC_E_INVALID_ARG, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE,
    NcCopyFromBufferOffset, NcGuid, NcOutput, NcOutputWriter, NcRawSharedOwner, NcStatus, SharedBorrow, TypeId,
};
use neocogi_com_sdk::idl_metadata::{ScalarType, VariantPayload};
use neocogi_com_sdk::persistence::{IObjectReader, IObjectReaderAbi, IWeakAssignmentAbi, ScopedObjectReader};
use neocogi_com_sdk::persistence::schema::{SchemaCase, SchemaField, SchemaIndex, SchemaRef, SchemaType};
use neocogi_com_sdk::serialization::{Format, IDeserializer, IDeserializerAbi, ISerializationFormatAbi, scope::ScopedComObject};
use super::ObjectId;
use super::graph_limits::GraphBudget;
use super::constructor_registry::{ConstructorRegistry, RegisteredFactory, RegisteredObjectType};
use super::graph_paths::{MAX_ACTIVE_DEPTH, OwningFrame, OwningPaths};

/// All reference forms use the same tag and name in both codecs.
const REFERENCE_NAMES: &[&str] = &["ArcRef", "WeakRef", "InlineBox"];
mod rebuild;
mod validate;

/// Constructed owner held privately until the entire document is accepted.
pub(crate) enum RestoredRoot {
    /// The final shared definition after weak assignment.
    Arc(ComArc<IUnknown>),
    /// The separately constructed unique root after weak assignment.
    Box(ComBox<IUnknown>),
}

/// Owners are addressed by definition number. Inline boxes stay at their field.
#[derive(Clone, Copy)]
enum Root {
    /// Validation proved the final shared definition is the root.
    Arc,
    /// Node containing the inline root and its record.
    Box(usize),
}

/// Location and construction policy for a shared owner in file order.
struct Definition {
    /// File class row, which may select a historical reader.
    class: usize,
    /// First node of the object body.
    fields: usize,
}

/// A field or aggregate followed by all of its children in preorder.
#[derive(Clone, Copy)]
struct Node<'schema> {
    /// First index beyond this value. An empty aggregate has no children.
    end: usize,
    /// Decoded data. Field and case names borrow immutable schema storage.
    value: Value<'schema>,
}

/// Typed values exposed by the existing reader. A GUID uses a sequence of
/// sixteen byte values. A status uses its signed 32-bit representation.
#[derive(Clone, Copy)]
enum Value<'schema> {
    /// No payload.
    Unit,
    /// Validated native Boolean.
    Bool(bool),
    /// Unsigned integers preserve their exact width.
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    /// Signed integers preserve their exact width.
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    /// Floating-point values retain the codec's representation.
    F32(f32),
    F64(f64),
    /// Checked UTF-8 slice in the document's byte buffer.
    Text {
        start: usize,
        len: usize,
    },
    /// Children follow the declaration's field order.
    Record(&'schema [SchemaField<'static>]),
    /// Dynamic sequence, fixed array or multi-element tuple.
    Sequence(u32),
    /// One selected case, with at most one nested payload.
    Variant {
        ordinal: u32,
        name: &'static str,
        payload: bool,
    },
    /// Earlier shared definition.
    Arc(usize),
    /// Any strongly reachable definition, including the current one.
    Weak(usize),
    /// Inline file class index. Its record immediately follows.
    Box(usize),
}

/// Only a fully checked document may reach the constructor callbacks.
struct Validated<'schema> {
    /// Strongly reachable shared owners, with dependencies first.
    definitions: Vec<Definition>,
    /// Private typed values in the order their readers will consume them.
    nodes: Vec<Node<'schema>>,
    /// Validated UTF-8 storage for all text nodes.
    text: Vec<u8>,
    /// The final shared definition or the node containing an inline boxed root.
    root: Root,
}

/// Read the selected format exactly once. Close its session and drop the
/// temporary ID map before entering application code.
pub(crate) fn restore(
    registry: &ConstructorRegistry,
    format: ComRef<'_, ISerializationFormatAbi>,
    bytes: &[u8],
    context: Option<SharedBorrow<'_, IUnknown>>,
    budget: GraphBudget,
    boxed: bool,
) -> Result<RestoredRoot, NcStatus> {
    budget.check_root()?;
    if bytes.len() > budget.codec.bytes {
        return Err(NC_E_OUT_OF_RANGE);
    }
    let mut codec = Format::open_deserializer(format, bytes, budget.codec)?;
    let mut input = validate::Input::new(codec.as_com_mut(), budget);
    let classes = input.header(registry)?;
    let mut schemas = Vec::new();
    schemas.try_reserve_exact(classes.len()).map_err(|_| NC_E_OUT_OF_MEMORY)?;
    for class in &classes {
        schemas.push(class.input_schema.index()?);
    }
    let doc = input.validate(&classes, &schemas, boxed)?;
    drop(codec);
    rebuild::rebuild(&doc, &classes, context)
}

/// Borrow a schema name for one format call.
fn text(value: &str) -> NcCopyFromBufferOffset<'_, u8> {
    NcCopyFromBufferOffset::new(0, value.as_bytes())
}

#[cfg(all(test, not(miri)))]
mod tests;
