//! COM sessions for bounded JSON syntax. Only this module knows the private
//! syntax tree; application construction stays in the caller's typed value traits.
mod grammar;
mod members;
mod syntax;

use neocogi_com_sdk::ComResult;
use alloc::{borrow::Cow, collections::VecDeque, string::String, vec::Vec};
use core::fmt::{self, Write as _};
use neocogi_com_sdk::{ComArc, ComBox, NcStatus, NcCopyFromBufferOffset, NcOutputWriter, NC_E_INVALID_ARG, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE};
use neocogi_com_sdk::serialization::*;
use grammar::{Node, Number, SyntaxBudget};
use members::{Members, PendingMembers};
use crate::diagnostics::{Text, copy_text};

/// First-failure details keep their status and coordinates without allocation.
struct Failure {
    /// The original operation result, independent of diagnostic allocation.
    status: NcStatus,
    /// Describes the failure, with static text available when copying fails.
    message: Cow<'static, str>,
    /// Typed field and index path, or a static root path.
    path: Cow<'static, str>,
    /// Source byte position for syntax errors.
    byte_offset: Option<u64>,
    /// One-based line for a source position.
    line: Option<u32>,
    /// One-based Unicode column for a source position.
    column: Option<u32>,
}

impl Failure {
    /// Establishes a complete static diagnostic before any optional enrichment.
    fn new(status: NcStatus, message: &'static str) -> Self {
        Self {
            status,
            message: Cow::Borrowed(message),
            path: Cow::Borrowed("$"),
            byte_offset: None,
            line: None,
            column: None,
        }
    }

    /// Copies optional application text while retaining the original failure on refusal.
    fn application(status: NcStatus, message: &str) -> Self {
        let mut failure = Self::new(status, "invalid persistent value");
        if let Ok(message) = copy_text(message) {
            failure.message = Cow::Owned(message);
        }
        failure
    }
}

/// Adds a value only after reserving the storage for it.
fn try_push<T>(values: &mut Vec<T>, value: T) -> Result<(), NcStatus> {
    values.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
    values.push(value);
    Ok(())
}

/// A session has one root and no recovery after its first failed operation.
enum Phase {
    /// A document may still be traversed.
    Active,
    /// Preserve the first diagnostic and its status across further calls.
    Failed(Failure),
    /// Output is immutable or the source was completely consumed.
    Finished,
}
impl Phase {
    /// Admits only active format operations; output access is checked separately.
    fn admit(&self) -> Result<(), NcStatus> {
        match self {
            Self::Active => Ok(()),
            Self::Failed(error) => Err(error.status),
            Self::Finished => Err(NC_E_INVALID_ARG),
        }
    }
}
/// Logical value accounting is independent from text syntax/framing nodes.
struct Budget {
    /// Full caller policy, including exact document bytes.
    limits: Limits,
    /// Remaining scalar/container values across the complete traversal.
    remaining: usize,
}
impl Budget {
    /// Initializes the immutable policy and cumulative construction counter.
    fn new(limits: Limits) -> Self {
        Self { limits, remaining: limits.values }
    }
    /// Checks whether a logical value can occupy the given level.
    fn check_depth(&self, depth: usize) -> Result<(), NcStatus> {
        if depth > self.limits.depth || depth > 128 {
            return Err(NC_E_OUT_OF_RANGE);
        }
        Ok(())
    }
    /// Opens one scalar or container before accepting its representation.
    fn enter(&mut self, depth: usize) -> Result<(), NcStatus> {
        self.check_depth(depth)?;
        if self.remaining == 0 {
            return Err(NC_E_OUT_OF_RANGE);
        }
        self.remaining -= 1;
        Ok(())
    }
    /// Bounds a container and its minimum required child count before allocation.
    fn collection(&self, count: usize, per_entry: usize) -> Result<(), NcStatus> {
        if count > self.limits.elements || count.checked_mul(per_entry).is_none_or(|n| n > self.remaining) {
            return Err(NC_E_OUT_OF_RANGE);
        }
        Ok(())
    }
}
/// Ordered sequences and key/value maps have distinct JSON representations.
#[derive(Clone, Copy, PartialEq)]
enum Ordered {
    Sequence,
    Map,
}
/// One open writer container owns only implementation-local syntax children.
enum WriteFrame {
    /// Each unique field must be selected before its value is accepted.
    Record {
        expected: usize,
        fields: PendingMembers,
        selected: Option<String>,
    },
    /// Maps contain exactly twice their pair count in alternating key/value order.
    Ordered {
        kind: Ordered,
        expected: usize,
        values: Vec<Node>,
        /// A graph document captures its class table last and writes it first.
        last_first: bool,
    },
    /// The codec owns complete values while the host determines their final order.
    Assembly { values: Vec<Node>, trailing_first: bool },
    /// A present option waits for one complete child.
    Option { child: Option<Node> },
    /// A payload case waits for its one complete child.
    Variant { name: String, child: Option<Node> },
}

impl WriteFrame {
    /// Counts complete children. Assembly commits through its explicit permutation.
    fn is_complete(&self) -> bool {
        match self {
            Self::Record { expected, fields, selected } => fields.len() == *expected && selected.is_none(),
            Self::Ordered { expected, values, .. } => values.len() == *expected,
            Self::Option { child } | Self::Variant { child, .. } => child.is_some(),
            Self::Assembly { .. } => false,
        }
    }

    /// Materializes a counted frame after its last child, or immediately when empty.
    fn into_node(self) -> Result<Node, NcStatus> {
        match self {
            Self::Record { fields, .. } => Ok(Node::Object(fields.finish())),
            Self::Ordered {
                kind: Ordered::Sequence,
                mut values,
                last_first,
                ..
            } => {
                if last_first {
                    values.rotate_right(1);
                }
                Ok(Node::Array(values))
            }
            Self::Ordered { kind: Ordered::Map, expected, values, .. } => {
                let mut values = values.into_iter();
                let mut pairs = Vec::new();
                pairs.try_reserve_exact(expected / 2).map_err(|_| NC_E_OUT_OF_MEMORY)?;
                while let Some(key) = values.next() {
                    let value = values.next().ok_or(NC_E_INVALID_ARG)?;
                    let mut pair = Vec::new();
                    pair.try_reserve_exact(2).map_err(|_| NC_E_OUT_OF_MEMORY)?;
                    pair.push(key);
                    pair.push(value);
                    pairs.push(Node::Array(pair));
                }
                object("$map", Node::Array(pairs))
            }
            Self::Option { child } => object("$some", child.expect("completed option has a child")),
            Self::Variant { name, child } => variant(name, child),
            Self::Assembly { .. } => unreachable!("assembly completes with its permutation"),
        }
    }
}
/// Mutable text encoder state; committed bytes are inaccessible until finish.
struct Writer {
    /// Legal document transitions and retained first error.
    phase: Phase,
    /// Exact logical value and per-container limits.
    budget: Budget,
    /// Open containers, each consuming one logical depth level.
    frames: Vec<WriteFrame>,
    /// The sole complete root, before encoding at finish.
    root: Option<Node>,
    /// Immutable bytes after a successful finish.
    output: Vec<u8>,
    /// Bytes required by the staged syntax, before precise escaping and formatting.
    staged_bytes: usize,
    /// The first assembled value can stand beside the sequence in the document.
    writing_trailing_sibling: bool,
}
impl Writer {
    /// Starts a fresh independent document with no shared cursor state.
    fn new(limits: Limits) -> Self {
        Self {
            phase: Phase::Active,
            budget: Budget::new(limits),
            frames: Vec::new(),
            root: None,
            output: Vec::new(),
            staged_bytes: 0,
            writing_trailing_sibling: false,
        }
    }
    /// Implementation-entry failures permanently close the document; ABI rejections
    /// happen before this function and therefore cannot mutate its state.
    fn run<T>(&mut self, operation: &'static str, call: impl FnOnce(&mut Self) -> Result<T, NcStatus>) -> Result<T, NcStatus> {
        self.phase.admit()?;
        call(self).inspect_err(|&status| {
            if matches!(self.phase, Phase::Active) {
                self.phase = Phase::Failed(Failure::new(status, operation));
            }
        })
    }
    /// Accounts for compulsory bytes before allocating their syntax.
    fn charge(&mut self, parts: &[usize]) -> Result<(), NcStatus> {
        self.staged_bytes = parts
            .iter()
            .try_fold(self.staged_bytes, |total, part| total.checked_add(*part))
            .filter(|&total| total <= self.budget.limits.bytes)
            .ok_or(NC_E_OUT_OF_RANGE)?;
        Ok(())
    }
    /// The staged trailing sibling is at the same wire depth as the sequence.
    fn next_depth(&self) -> usize {
        self.frames.len() + 1 - usize::from(self.writing_trailing_sibling)
    }

    /// Admits a value at its destination before spending budget. Payload
    /// punctuation is charged when admitting the child.
    fn begin_value(&mut self) -> Result<usize, NcStatus> {
        let attachment = match self.frames.last() {
            Some(WriteFrame::Record { expected, fields, selected: Some(_) }) if fields.len() < *expected => 0,
            Some(WriteFrame::Ordered { expected, values, .. }) if values.len() < *expected => 0,
            Some(WriteFrame::Assembly { values, trailing_first }) => {
                let count = values.len().saturating_sub(usize::from(*trailing_first));
                if count >= self.budget.limits.elements && !(*trailing_first && values.is_empty()) {
                    return Err(NC_E_OUT_OF_RANGE);
                }
                usize::from(count > 0) // sequence separator; the parent owns sibling separators
            }
            Some(WriteFrame::Option { child: None }) => 0,
            Some(WriteFrame::Variant { child: None, .. }) => br#","$value":"#.len(),
            None if self.root.is_none() => 0,
            _ => return Err(NC_E_INVALID_ARG),
        };
        self.budget.enter(self.next_depth())?;
        Ok(attachment)
    }
    /// Attaches one complete value and closes each now-complete ancestor.
    fn store(&mut self, mut node: Node) -> Result<(), NcStatus> {
        loop {
            let Some(frame) = self.frames.last_mut() else {
                if self.root.is_some() {
                    return Err(NC_E_INVALID_ARG);
                }
                self.root = Some(node);
                return Ok(());
            };
            match frame {
                WriteFrame::Record { expected, fields, selected } if fields.len() < *expected => {
                    let name = selected.take().ok_or(NC_E_INVALID_ARG)?;
                    fields.insert_unique(name, node)?;
                }
                WriteFrame::Ordered { expected, values, .. } if values.len() < *expected => try_push(values, node)?,
                WriteFrame::Assembly { values, .. } => {
                    try_push(values, node)?;
                    self.writing_trailing_sibling = false;
                }
                WriteFrame::Option { child } | WriteFrame::Variant { child, .. } if child.is_none() => *child = Some(node),
                _ => return Err(NC_E_INVALID_ARG),
            }
            if !frame.is_complete() {
                return Ok(());
            }
            node = self.frames.pop().expect("completed writer frame").into_node()?;
        }
    }
    /// Opens an admitted frame only when it has work left.
    fn open(&mut self, frame: WriteFrame) -> Result<(), NcStatus> {
        if frame.is_complete() {
            self.store(frame.into_node()?)
        } else {
            try_push(&mut self.frames, frame)
        }
    }
    /// Scalar operations consume exactly one logical value and no persistent scope.
    fn scalar(&mut self, node: Node) -> Result<(), NcStatus> {
        let attachment = self.begin_value()?;
        let bytes = match &node {
            Node::Null => b"null".len(),
            Node::Bool(true) => b"true".len(),
            Node::Bool(false) => b"false".len(),
            Node::Number(_) | Node::DeferredU32(_) => 1,
            _ => unreachable!("each caller supplied a fixed scalar"),
        };
        self.charge(&[attachment, bytes])?;
        self.store(node)
    }
    /// Opens an ordered collection after admitting its declared cardinality.
    fn ordered(&mut self, kind: Ordered, count: u32) -> Result<(), NcStatus> {
        let attachment = self.begin_value()?;
        if kind == Ordered::Sequence && count != 0 {
            self.budget.check_depth(self.next_depth() + 1)?;
        }
        let count = count as usize;
        let per_entry = if kind == Ordered::Map { 2 } else { 1 };
        self.budget.collection(count, per_entry)?;
        let expected = count * per_entry; // The collection check validated this multiplication.
        // A map has a bracket pair and comma inside every key/value pair. The
        // surrounding sequence adds its own separators between pairs.
        let (framing, per_pair) = match kind {
            Ordered::Sequence => (b"[]".len(), 0),
            Ordered::Map => (br#"{"$map":[]}"#.len(), b"[,]".len()),
        };
        let pairs = count.checked_mul(per_pair).ok_or(NC_E_OUT_OF_RANGE)?;
        self.charge(&[attachment, framing, count.saturating_sub(1), pairs])?;
        self.open(WriteFrame::Ordered {
            kind,
            expected,
            values: Vec::new(),
            last_first: false,
        })
    }
}
/// Constructs fixed framing without admitting an application field implicitly.
fn object(name: &str, value: Node) -> Result<Node, NcStatus> {
    let mut fields = PendingMembers::default();
    fields.insert_unique(copy_text(name)?, value)?;
    Ok(Node::Object(fields.finish()))
}
/// Writes a case name and its optional payload without changing the JSON shape.
fn variant(name: String, child: Option<Node>) -> Result<Node, NcStatus> {
    let mut fields = PendingMembers::default();
    fields.insert_unique(copy_text("$case")?, Node::String(name))?;
    if let Some(child) = child {
        fields.insert_unique(copy_text("$value")?, child)?;
    }
    Ok(Node::Object(fields.finish()))
}
/// Validates whole UTF-8 buffer semantics before any implementation copies it.
fn text(value: NcCopyFromBufferOffset<'_, u8>) -> Result<&str, NcStatus> {
    if value.offset() != 0 {
        return Err(NC_E_INVALID_ARG);
    }
    core::str::from_utf8(value.as_slice()).map_err(|_| NC_E_INVALID_ARG)
}

/// One source value owns its current representation and any unconsumed children.
enum ReadValue {
    /// Typed operations have not yet selected this syntax value.
    Unread(Node),
    /// A scalar has been consumed, or the admitted string has been copied.
    Done,
    /// A validated string waits for one fresh-output copy.
    String(String),
    /// Fields may be selected in any schema order; leftovers remain detectable.
    Record {
        fields: Members,
        selected: Option<usize>,
        missing: Option<String>,
    },
    /// Sequence entries or flattened map keys/values remain in order.
    Ordered { kind: Ordered, values: VecDeque<Node>, index: usize },
    /// Presence has been selected; a present child must still be acquired.
    Option(Option<Node>),
    /// A case is probed by name before its optional payload is acquired.
    Variant { name: String, child: Option<Node>, matched: bool },
}
/// Failure context distinguishes an existing value from a requested next child.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PathSite {
    /// Implementation framing/conversion failed on the currently entered value.
    Current,
    /// Schema failure may name a selected/missing field, never an unentered index.
    SelectedField,
    /// Entering the next child failed before its path was pushed.
    NextChild,
}
/// Implementation-owned input syntax and exclusive typed-construction cursor.
struct Reader {
    /// Legal transitions, including the first failure diagnostic.
    phase: Phase,
    /// Exact logical construction limits.
    budget: Budget,
    /// Root syntax is acquired exactly once.
    root: Option<Node>,
    /// Each entered typed value has one owned representation state.
    values: Vec<ReadValue>,
    /// Distinguishes an unstarted document from a completed empty stack.
    opened: bool,
    /// Logical components retained without formatting on successful traversal.
    paths: Vec<Part>,
}
impl Reader {
    /// Takes ownership of a completely parsed document; no caller borrow survives.
    fn new(node: Result<Node, Failure>, limits: Limits) -> Self {
        let (phase, root) = match node {
            Ok(node) => (Phase::Active, Some(node)),
            Err(error) => (Phase::Failed(error), None),
        };
        Self {
            phase,
            budget: Budget::new(limits),
            root,
            values: Vec::new(),
            opened: false,
            paths: Vec::new(),
        }
    }

    /// Makes every implementation or schema error terminal while retaining its status.
    fn run<T>(&mut self, operation: &'static str, call: impl FnOnce(&mut Self) -> Result<T, NcStatus>) -> Result<T, NcStatus> {
        self.phase.admit()?;
        let actual = self.actual();
        call(self).inspect_err(|&status| {
            if matches!(self.phase, Phase::Active) {
                let mut error = Failure::new(status, expectation(operation));
                let mut message = Text::default();
                if write!(message, "{}; found {actual}", error.message).is_ok() {
                    error.message = Cow::Owned(message.0);
                }
                let site = match operation {
                    "enter_value" => PathSite::NextChild,
                    "fail" => PathSite::SelectedField,
                    _ => PathSite::Current,
                };
                error.path = self.path(site);
                self.phase = Phase::Failed(error);
            }
        })
    }
    /// Replaces the current state only inside a gate-admitted mutable call.
    fn take(&mut self) -> Result<ReadValue, NcStatus> {
        Ok(core::mem::replace(self.values.last_mut().ok_or(NC_E_INVALID_ARG)?, ReadValue::Done))
    }
    /// Selects one syntax node exactly once for its requested representation.
    fn unread(&mut self) -> Result<Node, NcStatus> {
        match self.take()? {
            ReadValue::Unread(node) => Ok(node),
            _ => Err(NC_E_INVALID_ARG),
        }
    }
    /// Acquires a child only from its selected parent or the unconsumed root.
    fn enter(&mut self) -> Result<(), NcStatus> {
        self.budget.enter(self.values.len() + 1)?;
        let part = match self.values.last() {
            None if !self.opened && self.root.is_some() => Part::Root,
            Some(ReadValue::Record { selected: Some(index), .. }) => Part::Field(*index),
            Some(ReadValue::Option(Some(_))) => Part::Some,
            Some(ReadValue::Ordered { kind, values, index }) if !values.is_empty() => {
                if *kind == Ordered::Map {
                    Part::Map(*index)
                } else {
                    Part::Index(*index)
                }
            }
            Some(ReadValue::Variant { child: Some(_), matched: true, .. }) => Part::Payload,
            _ => return Err(NC_E_INVALID_ARG),
        };
        // Leave selection and indices intact until both cursor slots fit so a
        // failed reservation can still identify the attempted child.
        self.paths.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        self.values.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        let node = match self.values.last_mut() {
            None => {
                self.opened = true;
                self.root.take()
            }
            Some(ReadValue::Record { fields, selected, .. }) => selected.take().and_then(|index| fields.take(index)),
            Some(ReadValue::Option(selected)) => selected.take(),
            Some(ReadValue::Ordered { values, index, .. }) => {
                *index += 1;
                values.pop_front()
            }
            Some(ReadValue::Variant { child, .. }) => child.take(),
            _ => unreachable!("the parent and selection were just checked"),
        }
        .expect("the selected child was just checked");
        self.paths.push(part);
        self.values.push(ReadValue::Unread(node));
        Ok(())
    }
    /// Validates complete consumption before retiring the typed scope.
    fn leave(&mut self) -> Result<(), NcStatus> {
        let complete = match self.values.last() {
            Some(ReadValue::Done | ReadValue::Option(None) | ReadValue::Variant { child: None, matched: true, .. }) => true,
            Some(ReadValue::Record { fields, selected: None, .. }) => fields.is_empty(),
            Some(ReadValue::Ordered { values, .. }) => values.is_empty(),
            _ => false,
        };
        if !complete {
            return Err(NC_E_INVALID_ARG);
        }
        self.values.pop();
        self.paths.pop();
        Ok(())
    }
    /// Checks the scalar's syntax category before converting its declared width.
    fn number(&mut self) -> Result<Number, NcStatus> {
        match self.unread()? {
            Node::Number(number) => Ok(number),
            _ => Err(NC_E_INVALID_ARG),
        }
    }
    /// Opens a counted collection and preflights its required logical children.
    fn ordered(&mut self, kind: Ordered) -> Result<u32, NcStatus> {
        let mut node = self.unread()?;
        if kind == Ordered::Map {
            let Node::Object(ref mut fields) = node else {
                return Err(NC_E_INVALID_ARG);
            };
            if fields.len() != 1 {
                return Err(NC_E_INVALID_ARG);
            }
            node = fields.remove("$map").ok_or(NC_E_INVALID_ARG)?;
        }
        let Node::Array(nodes) = node else {
            return Err(NC_E_INVALID_ARG);
        };
        let count = nodes.len();
        self.budget.collection(count, if kind == Ordered::Map { 2 } else { 1 })?;
        let values = match kind {
            Ordered::Sequence => VecDeque::from(nodes),
            Ordered::Map => {
                if nodes.iter().any(|pair| !matches!(pair, Node::Array(pair) if pair.len() == 2)) {
                    return Err(NC_E_INVALID_ARG);
                }
                let mut values = VecDeque::new();
                let slots = count.checked_mul(2).ok_or(NC_E_OUT_OF_RANGE)?;
                values.try_reserve_exact(slots).map_err(|_| NC_E_OUT_OF_MEMORY)?;
                for pair in nodes {
                    let Node::Array(pair) = pair else {
                        unreachable!("map pairs were just checked");
                    };
                    for node in pair {
                        values.push_back(node);
                    }
                }
                values
            }
        };
        *self.values.last_mut().ok_or(NC_E_INVALID_ARG)? = ReadValue::Ordered { kind, values, index: 0 };
        u32::try_from(count).map_err(|_| NC_E_OUT_OF_RANGE)
    }
}

/// One exclusive serializer; its ordinary COM gate protects all writer state.
#[neocogi_com_sdk::com_object(interfaces(ISerializer, ISerializationOutput, ISerializationDiagnostics, ISerializationSequenceAssembly), ownership = exclusive, persist = false)]
struct JsonSerializer {
    /// Implementation-owned syntax construction, budgets and committed output.
    writer: Writer,
    /// Selection is explicit so applications can still use counted JSON.
    sequence_assembly: bool,
}
/// One exclusive deserializer owns its complete parsed input.
#[neocogi_com_sdk::com_object(interfaces(IDeserializer, ISerializationDiagnostics), ownership = exclusive, persist = false)]
struct JsonDeserializer {
    /// Parsed input, typed scopes and the immutable first failure.
    reader: Reader,
}
/// Shared immutable format selection used by direct construction and plugin selection.
#[neocogi_com_sdk::com_object(ISerializationFormat)]
pub(super) struct JsonFormat {
    /// Whether a new writer may assemble sequences with deferred order and values.
    sequence_assembly: bool,
}

impl JsonFormat {
    /// Ordinary JSON writers accept counted containers.
    pub(super) const COUNTED: Self = Self { sequence_assembly: false };
    /// Direct serializer clients may additionally request sequence assembly.
    pub(super) const GRAPH: Self = Self { sequence_assembly: true };
}

/// Creates the counted JSON format with Rust's infallible allocation policy.
pub fn factory() -> ComArc<ISerializationFormatAbi> {
    ComArc::new(JsonFormat::COUNTED)
}

/// Creates the assembly-capable format with Rust's infallible allocation policy.
pub fn graph_factory() -> ComArc<ISerializationFormatAbi> {
    ComArc::new(JsonFormat::GRAPH)
}
/// Converts the fixed-width ABI policy before constructing local state.
fn limits(bytes: u64, elements: u32, depth: u32, values: u64) -> Result<Limits, NcStatus> {
    Ok(Limits {
        bytes: usize::try_from(bytes).map_err(|_| NC_E_OUT_OF_RANGE)?,
        elements: elements as usize,
        depth: depth as usize,
        values: usize::try_from(values).map_err(|_| NC_E_OUT_OF_RANGE)?,
    })
}
impl ISerializationFormat for JsonFormat {
    fn create_serializer(&self, bytes: u64, elements: u32, depth: u32, values: u64) -> ComResult<ComBox<ISerializerAbi>, NcStatus> {
        ComResult::from_fn(|| {
            let writer = Writer::new(limits(bytes, elements, depth, values)?);
            ComBox::try_new(JsonSerializer {
                writer,
                sequence_assembly: self.sequence_assembly,
            })
        })
    }
    fn create_deserializer(
        &self,
        input: NcCopyFromBufferOffset<'_, u8>,
        bytes: u64,
        elements: u32,
        depth: u32,
        values: u64,
    ) -> ComResult<ComBox<IDeserializerAbi>, NcStatus> {
        ComResult::from_fn(|| {
            if input.offset() != 0 {
                return Err(NC_E_INVALID_ARG);
            }
            let limits = limits(bytes, elements, depth, values)?;
            let node = syntax::decode(input.as_slice(), limits);
            if matches!(&node, Err(failure) if failure.status == NC_E_OUT_OF_MEMORY) {
                return Err(NC_E_OUT_OF_MEMORY);
            }
            ComBox::try_new(JsonDeserializer { reader: Reader::new(node, limits) })
        })
    }
}
impl ISerializationSequenceAssembly for JsonSerializer {
    fn begin_sequence_assembly(&mut self, trailing_first: bool, last_first: bool) -> ComResult<bool, NcStatus> {
        ComResult::from_fn(|| {
            self.writer.phase.admit()?;
            if !self.sequence_assembly {
                return Ok(false);
            }
            self.writer.run("begin_sequence_assembly", |writer| {
                // A trailing sibling is meaningful only as another value in the parent sequence.
                if trailing_first
                    && !matches!(writer.frames.last(), Some(WriteFrame::Ordered { kind: Ordered::Sequence, expected, values, .. }) if expected - values.len() >= 2)
                {
                    return Err(NC_E_INVALID_ARG);
                }
                if writer.frames.iter().any(|frame| matches!(frame, WriteFrame::Assembly { .. })) {
                    return Err(NC_E_INVALID_ARG);
                }
                if last_first
                    && !matches!(writer.frames.as_slice(), [WriteFrame::Ordered {
                        kind: Ordered::Sequence, expected: 3, values, last_first: false
                    }] if values.is_empty())
                {
                    return Err(NC_E_INVALID_ARG);
                }
                let attachment = writer.begin_value()?;
                writer.charge(&[attachment, b"[]".len()])?;
                writer.frames.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
                if last_first {
                    // The opted-in document must remember this order before the
                    // last successful child completes its counted parent.
                    let [WriteFrame::Ordered { last_first, .. }] = writer.frames.as_mut_slice() else {
                        unreachable!("last-first document parent was admitted");
                    };
                    *last_first = true;
                }
                writer.frames.push(WriteFrame::Assembly { values: Vec::new(), trailing_first });
                writer.writing_trailing_sibling = trailing_first;
                Ok(true)
            })
        })
    }

    fn serialize_deferred_u32(&mut self, index: u32) -> ComResult<(), NcStatus> {
        self.writer
            .run("serialize_deferred_u32", |writer| {
                if !writer.frames.iter().any(|frame| matches!(frame, WriteFrame::Assembly { .. })) {
                    return Err(NC_E_INVALID_ARG);
                }
                writer.scalar(Node::DeferredU32(index))
            })
            .into()
    }

    fn end_sequence_assembly(&mut self, order: NcCopyFromBufferOffset<'_, u32>, resolved: NcCopyFromBufferOffset<'_, u32>) -> ComResult<(), NcStatus> {
        self.writer
            .run("end_sequence_assembly", |writer| {
                let Some(WriteFrame::Assembly { mut values, trailing_first }) = writer.frames.pop() else {
                    return Err(NC_E_INVALID_ARG);
                };
                if order.offset() != 0 || resolved.offset() != 0 || order.len().checked_add(usize::from(trailing_first)) != Some(values.len()) {
                    return Err(NC_E_INVALID_ARG);
                }
                if resolved.len() > writer.budget.limits.elements {
                    return Err(NC_E_OUT_OF_RANGE);
                }
                for value in &mut values {
                    resolve_deferred_u32(value, resolved.as_slice(), 1)?;
                }
                let trailing = trailing_first.then(|| values.remove(0));
                permute(&mut values, order.as_slice())?;
                writer.store(Node::Array(values))?;
                if let Some(node) = trailing {
                    writer.store(node)?;
                }
                Ok(())
            })
            .into()
    }
}

/// Substitutes only explicitly deferred integers in private, uncommitted codec values.
/// The final syntax check also bounds nesting, but this walk runs before finish.
fn resolve_deferred_u32(node: &mut Node, values: &[u32], depth: usize) -> Result<(), NcStatus> {
    if depth > 128 {
        return Err(NC_E_OUT_OF_RANGE);
    }
    match node {
        Node::DeferredU32(index) => {
            let value = *values.get(*index as usize).ok_or(NC_E_INVALID_ARG)?;
            *node = Node::Number(Number::Unsigned(u64::from(value)));
        }
        Node::Array(children) => {
            for child in children {
                resolve_deferred_u32(child, values, depth + 1)?;
            }
        }
        Node::Object(fields) => {
            for child in fields.values_mut() {
                resolve_deferred_u32(child, values, depth + 1)?;
            }
        }
        Node::Null | Node::Bool(_) | Node::Number(_) | Node::String(_) => {}
    }
    Ok(())
}

/// Validates the entire requested permutation before moving any syntax nodes.
/// The private inverse indices allow linear-time reordering with exactly one Node vector.
fn permute(values: &mut [Node], order: &[u32]) -> Result<(), NcStatus> {
    let mut destination = Vec::new();
    destination.try_reserve_exact(order.len()).map_err(|_| NC_E_OUT_OF_MEMORY)?;
    destination.resize(order.len(), u32::MAX);
    for (out_index, &source_index) in order.iter().enumerate() {
        let entry = destination.get_mut(source_index as usize).ok_or(NC_E_INVALID_ARG)?;
        if *entry != u32::MAX {
            return Err(NC_E_INVALID_ARG);
        }
        *entry = u32::try_from(out_index).map_err(|_| NC_E_OUT_OF_RANGE)?;
    }
    for index in 0..values.len() {
        while destination[index] as usize != index {
            let target = destination[index] as usize;
            values.swap(index, target);
            destination.swap(index, target);
        }
    }
    Ok(())
}

impl ISerializationOutput for JsonSerializer {
    fn byte_len(&self) -> ComResult<u64, NcStatus> {
        ComResult::from_fn(|| {
            if !matches!(self.writer.phase, Phase::Finished) {
                return Err(NC_E_INVALID_ARG);
            }
            Ok(self.writer.output.len() as u64)
        })
    }
    fn copy_to(&self, mut output: NcOutputWriter<'_, u8>) -> ComResult<u64, NcStatus> {
        ComResult::from_fn(|| {
            self.byte_len().into_result()?;
            if output.offset() != 0 {
                return Err(NC_E_INVALID_ARG);
            }
            output.extend_from_slice(&self.writer.output)?;
            Ok(self.writer.output.len() as u64)
        })
    }
}

impl ISerializer for JsonSerializer {
    /// Accepts one declared bool through the common logical budget.
    fn serialize_bool(&mut self, value: bool) -> ComResult<(), NcStatus> {
        self.writer.run("serialize_bool", |w| w.scalar(Node::Bool(value))).into()
    }
    /// Accepts one declared u8 through the common logical budget.
    fn serialize_u8(&mut self, value: u8) -> ComResult<(), NcStatus> {
        self.writer
            .run("serialize_u8", |w| w.scalar(Node::Number(Number::Unsigned(value as u64))))
            .into()
    }
    /// Accepts one declared u16 through the common logical budget.
    fn serialize_u16(&mut self, value: u16) -> ComResult<(), NcStatus> {
        self.writer
            .run("serialize_u16", |w| w.scalar(Node::Number(Number::Unsigned(value as u64))))
            .into()
    }
    /// Accepts one declared u32 through the common logical budget.
    fn serialize_u32(&mut self, value: u32) -> ComResult<(), NcStatus> {
        self.writer
            .run("serialize_u32", |w| w.scalar(Node::Number(Number::Unsigned(value as u64))))
            .into()
    }
    /// Accepts one declared u64 through the common logical budget.
    fn serialize_u64(&mut self, value: u64) -> ComResult<(), NcStatus> {
        self.writer.run("serialize_u64", |w| w.scalar(Node::Number(Number::Unsigned(value)))).into()
    }
    /// Accepts one declared i8 through the common logical budget.
    fn serialize_i8(&mut self, value: i8) -> ComResult<(), NcStatus> {
        self.writer.run("serialize_i8", |w| w.scalar(Node::Number(Number::Signed(value as i64)))).into()
    }
    /// Accepts one declared i16 through the common logical budget.
    fn serialize_i16(&mut self, value: i16) -> ComResult<(), NcStatus> {
        self.writer
            .run("serialize_i16", |w| w.scalar(Node::Number(Number::Signed(value as i64))))
            .into()
    }
    /// Accepts one declared i32 through the common logical budget.
    fn serialize_i32(&mut self, value: i32) -> ComResult<(), NcStatus> {
        self.writer
            .run("serialize_i32", |w| w.scalar(Node::Number(Number::Signed(value as i64))))
            .into()
    }
    /// Accepts one declared i64 through the common logical budget.
    fn serialize_i64(&mut self, value: i64) -> ComResult<(), NcStatus> {
        self.writer.run("serialize_i64", |w| w.scalar(Node::Number(Number::Signed(value)))).into()
    }
    /// Accepts one declared f32 through the common logical budget.
    fn serialize_f32(&mut self, value: f32) -> ComResult<(), NcStatus> {
        self.writer
            .run("serialize_f32", |w| {
                if !value.is_finite() {
                    return Err(NC_E_INVALID_ARG);
                }
                w.scalar(Node::Number(Number::from_float(value as f64)))
            })
            .into()
    }
    /// Accepts one declared f64 through the common logical budget.
    fn serialize_f64(&mut self, value: f64) -> ComResult<(), NcStatus> {
        self.writer
            .run("serialize_f64", |w| {
                if !value.is_finite() {
                    return Err(NC_E_INVALID_ARG);
                }
                w.scalar(Node::Number(Number::from_float(value)))
            })
            .into()
    }
    fn serialize_unit(&mut self) -> ComResult<(), NcStatus> {
        self.writer.run("serialize_unit", |w| w.scalar(Node::Null)).into()
    }
    fn serialize_string(&mut self, value: NcCopyFromBufferOffset<'_, u8>) -> ComResult<(), NcStatus> {
        self.writer
            .run("serialize_string", |w| {
                let value = text(value)?;
                let attachment = w.begin_value()?;
                w.charge(&[attachment, b"\"\"".len(), value.len()])?;
                w.store(Node::String(copy_text(value)?))
            })
            .into()
    }
    fn write_record(&mut self, count: u32) -> ComResult<(), NcStatus> {
        self.writer
            .run("write_record", |w| {
                let attachment = w.begin_value()?;
                let count = count as usize;
                w.budget.collection(count, 1)?;
                w.charge(&[attachment, b"{}".len(), count.saturating_sub(1)])?;
                w.open(WriteFrame::Record {
                    expected: count,
                    fields: PendingMembers::default(),
                    selected: None,
                })
            })
            .into()
    }
    fn field(&mut self, name: NcCopyFromBufferOffset<'_, u8>) -> ComResult<(), NcStatus> {
        self.writer
            .run("field", |w| {
                let name = text(name)?;
                let Some(WriteFrame::Record { expected, fields, selected }) = w.frames.last() else {
                    return Err(NC_E_INVALID_ARG);
                };
                if selected.is_some() || fields.len() >= *expected || fields.contains(name) {
                    return Err(NC_E_INVALID_ARG);
                }
                w.charge(&[b"\"\":".len(), name.len()])?;
                let Some(WriteFrame::Record { selected, .. }) = w.frames.last_mut() else {
                    unreachable!("charging bytes leaves the record open");
                };
                *selected = Some(copy_text(name)?);
                Ok(())
            })
            .into()
    }
    fn write_sequence(&mut self, count: u32) -> ComResult<(), NcStatus> {
        self.writer.run("write_sequence", |w| w.ordered(Ordered::Sequence, count)).into()
    }
    fn write_map(&mut self, count: u32) -> ComResult<(), NcStatus> {
        self.writer.run("write_map", |w| w.ordered(Ordered::Map, count)).into()
    }
    fn write_option(&mut self, present: bool) -> ComResult<(), NcStatus> {
        self.writer
            .run("write_option", |w| {
                let attachment = w.begin_value()?;
                let framing = if present { br#"{"$some":}"#.len() } else { b"null".len() };
                w.charge(&[attachment, framing])?;
                if present {
                    w.open(WriteFrame::Option { child: None })
                } else {
                    w.store(Node::Null)
                }
            })
            .into()
    }
    fn write_variant(&mut self, _index: u32, name: NcCopyFromBufferOffset<'_, u8>, has_payload: bool) -> ComResult<(), NcStatus> {
        self.writer
            .run("write_variant", |w| {
                let name = text(name)?;
                let attachment = w.begin_value()?;
                w.charge(&[attachment, br#"{"$case":""}"#.len(), name.len()])?;
                let name = copy_text(name)?;
                if has_payload {
                    w.open(WriteFrame::Variant { name, child: None })
                } else {
                    w.store(variant(name, None)?)
                }
            })
            .into()
    }
    fn fail(&mut self, status: NcStatus, message: NcCopyFromBufferOffset<'_, u8>) -> ComResult<(), NcStatus> {
        self.writer
            .run("fail", |w| {
                let status = status.normalize_error();
                w.phase = Phase::Failed(Failure::application(status, text(message)?));
                Err(status)
            })
            .into()
    }
    fn finish(&mut self) -> ComResult<(), NcStatus> {
        self.writer
            .run("finish", |w| {
                if !w.frames.is_empty() {
                    return Err(NC_E_INVALID_ARG);
                }
                let node = w.root.take().ok_or(NC_E_INVALID_ARG)?;
                SyntaxBudget::new(w.budget.limits).validate(&node, 1)?;
                w.output = syntax::encode(&node, w.budget.limits.bytes)?;
                w.phase = Phase::Finished;
                Ok(())
            })
            .into()
    }
}
impl IDeserializer for JsonDeserializer {
    fn enter_value(&mut self) -> ComResult<(), NcStatus> {
        self.reader.run("enter_value", Reader::enter).into()
    }
    fn leave_value(&mut self) -> ComResult<(), NcStatus> {
        ComResult::from_fn(|| {
            let operation = if matches!(self.reader.values.last(), Some(ReadValue::Record { .. })) {
                "leave_record"
            } else {
                "leave_value"
            };
            self.reader.run(operation, Reader::leave)
        })
    }
    fn deserialize_unit(&mut self) -> ComResult<(), NcStatus> {
        self.reader
            .run("deserialize_unit", |r| match r.unread()? {
                Node::Null => Ok(()),
                _ => Err(NC_E_INVALID_ARG),
            })
            .into()
    }
    fn deserialize_bool(&mut self) -> ComResult<bool, NcStatus> {
        self.reader
            .run("deserialize_bool", |r| match r.unread()? {
                Node::Bool(value) => Ok(value),
                _ => Err(NC_E_INVALID_ARG),
            })
            .into()
    }
    /// Checks exact integer syntax and the requested u8 range.
    fn deserialize_u8(&mut self) -> ComResult<u8, NcStatus> {
        self.reader
            .run("deserialize_u8", |r| match r.number()? {
                Number::Signed(value) => value.try_into().map_err(|_| NC_E_OUT_OF_RANGE),
                Number::Unsigned(value) => value.try_into().map_err(|_| NC_E_OUT_OF_RANGE),
                Number::Float { .. } => Err(NC_E_INVALID_ARG),
            })
            .into()
    }
    /// Checks exact integer syntax and the requested u16 range.
    fn deserialize_u16(&mut self) -> ComResult<u16, NcStatus> {
        self.reader
            .run("deserialize_u16", |r| match r.number()? {
                Number::Signed(value) => value.try_into().map_err(|_| NC_E_OUT_OF_RANGE),
                Number::Unsigned(value) => value.try_into().map_err(|_| NC_E_OUT_OF_RANGE),
                Number::Float { .. } => Err(NC_E_INVALID_ARG),
            })
            .into()
    }
    /// Checks exact integer syntax and the requested u32 range.
    fn deserialize_u32(&mut self) -> ComResult<u32, NcStatus> {
        self.reader
            .run("deserialize_u32", |r| match r.number()? {
                Number::Signed(value) => value.try_into().map_err(|_| NC_E_OUT_OF_RANGE),
                Number::Unsigned(value) => value.try_into().map_err(|_| NC_E_OUT_OF_RANGE),
                Number::Float { .. } => Err(NC_E_INVALID_ARG),
            })
            .into()
    }
    /// Checks exact integer syntax and the requested u64 range.
    fn deserialize_u64(&mut self) -> ComResult<u64, NcStatus> {
        self.reader
            .run("deserialize_u64", |r| match r.number()? {
                Number::Signed(value) => value.try_into().map_err(|_| NC_E_OUT_OF_RANGE),
                Number::Unsigned(value) => Ok(value),
                Number::Float { .. } => Err(NC_E_INVALID_ARG),
            })
            .into()
    }
    /// Checks exact integer syntax and the requested i8 range.
    fn deserialize_i8(&mut self) -> ComResult<i8, NcStatus> {
        self.reader
            .run("deserialize_i8", |r| match r.number()? {
                Number::Signed(value) => value.try_into().map_err(|_| NC_E_OUT_OF_RANGE),
                Number::Unsigned(value) => value.try_into().map_err(|_| NC_E_OUT_OF_RANGE),
                Number::Float { .. } => Err(NC_E_INVALID_ARG),
            })
            .into()
    }
    /// Checks exact integer syntax and the requested i16 range.
    fn deserialize_i16(&mut self) -> ComResult<i16, NcStatus> {
        self.reader
            .run("deserialize_i16", |r| match r.number()? {
                Number::Signed(value) => value.try_into().map_err(|_| NC_E_OUT_OF_RANGE),
                Number::Unsigned(value) => value.try_into().map_err(|_| NC_E_OUT_OF_RANGE),
                Number::Float { .. } => Err(NC_E_INVALID_ARG),
            })
            .into()
    }
    /// Checks exact integer syntax and the requested i32 range.
    fn deserialize_i32(&mut self) -> ComResult<i32, NcStatus> {
        self.reader
            .run("deserialize_i32", |r| match r.number()? {
                Number::Signed(value) => value.try_into().map_err(|_| NC_E_OUT_OF_RANGE),
                Number::Unsigned(value) => value.try_into().map_err(|_| NC_E_OUT_OF_RANGE),
                Number::Float { .. } => Err(NC_E_INVALID_ARG),
            })
            .into()
    }
    /// Checks exact integer syntax and the requested i64 range.
    fn deserialize_i64(&mut self) -> ComResult<i64, NcStatus> {
        self.reader
            .run("deserialize_i64", |r| match r.number()? {
                Number::Signed(value) => Ok(value),
                Number::Unsigned(value) => value.try_into().map_err(|_| NC_E_OUT_OF_RANGE),
                Number::Float { .. } => Err(NC_E_INVALID_ARG),
            })
            .into()
    }
    /// Acquire the requested width directly. Only parsed negative integer syntax
    /// produces Signed(0), so its otherwise-lost lexical sign remains available.
    fn deserialize_f64(&mut self) -> ComResult<f64, NcStatus> {
        self.reader
            .run("deserialize_f64", |r| {
                Ok(match r.number()? {
                    Number::Signed(0) => -0.0,
                    Number::Signed(value) => value as f64,
                    Number::Unsigned(value) => value as f64,
                    Number::Float { wide, .. } => wide,
                })
            })
            .into()
    }
    /// Integer casts and the parser's cached decimal conversion both round once.
    /// An overflowing narrow result fails here, preserving finite-f64 admission.
    fn deserialize_f32(&mut self) -> ComResult<f32, NcStatus> {
        self.reader
            .run("deserialize_f32", |r| match r.number()? {
                Number::Signed(0) => Ok(-0.0),
                Number::Signed(value) => Ok(value as f32),
                Number::Unsigned(value) => Ok(value as f32),
                Number::Float { narrow, .. } => narrow.ok_or(NC_E_OUT_OF_RANGE),
            })
            .into()
    }
    fn string_len(&mut self) -> ComResult<u32, NcStatus> {
        self.reader
            .run("string_len", |r| {
                let Node::String(value) = r.unread()? else {
                    return Err(NC_E_INVALID_ARG);
                };
                let len = u32::try_from(value.len()).map_err(|_| NC_E_OUT_OF_RANGE)?;
                *r.values.last_mut().ok_or(NC_E_INVALID_ARG)? = ReadValue::String(value);
                Ok(len)
            })
            .into()
    }
    fn copy_string(&mut self, mut output: NcOutputWriter<'_, u8>) -> ComResult<u32, NcStatus> {
        self.reader
            .run("copy_string", |r| {
                if output.offset() != 0 {
                    return Err(NC_E_INVALID_ARG);
                }
                let ReadValue::String(value) = r.take()? else {
                    return Err(NC_E_INVALID_ARG);
                };
                output.extend_from_slice(value.as_bytes())?;
                Ok(value.len() as u32)
            })
            .into()
    }
    fn read_option(&mut self) -> ComResult<bool, NcStatus> {
        self.reader
            .run("read_option", |r| {
                let child = match r.unread()? {
                    Node::Null => None,
                    Node::Object(mut fields) if fields.len() == 1 => Some(fields.remove("$some").ok_or(NC_E_INVALID_ARG)?),
                    _ => return Err(NC_E_INVALID_ARG),
                };
                let present = child.is_some();
                *r.values.last_mut().ok_or(NC_E_INVALID_ARG)? = ReadValue::Option(child);
                Ok(present)
            })
            .into()
    }
    fn read_record(&mut self, maximum: u32) -> ComResult<u32, NcStatus> {
        self.reader
            .run("read_record", |r| {
                let Node::Object(fields) = r.unread()? else {
                    return Err(NC_E_INVALID_ARG);
                };
                let len = fields.len();
                if len > maximum as usize {
                    return Err(NC_E_INVALID_ARG);
                }
                r.budget.collection(len, 1)?;
                *r.values.last_mut().ok_or(NC_E_INVALID_ARG)? = ReadValue::Record { fields, selected: None, missing: None };
                u32::try_from(len).map_err(|_| NC_E_OUT_OF_RANGE)
            })
            .into()
    }
    fn field(&mut self, name: NcCopyFromBufferOffset<'_, u8>) -> ComResult<bool, NcStatus> {
        self.reader
            .run("field", |r| {
                let name = text(name)?;
                match r.values.last_mut() {
                    Some(ReadValue::Record { fields, selected, missing }) if selected.is_none() => {
                        *selected = fields.available(name);
                        // A missing name is useful for a later schema diagnostic.
                        // Optional detail must not change the missing-field result.
                        *missing = if selected.is_none() { copy_text(name).ok() } else { None };
                        Ok(selected.is_some())
                    }
                    _ => Err(NC_E_INVALID_ARG),
                }
            })
            .into()
    }
    fn read_sequence(&mut self) -> ComResult<u32, NcStatus> {
        self.reader.run("read_sequence", |r| r.ordered(Ordered::Sequence)).into()
    }
    fn read_map(&mut self) -> ComResult<u32, NcStatus> {
        self.reader.run("read_map", |r| r.ordered(Ordered::Map)).into()
    }
    fn variant_is(&mut self, _index: u32, name: NcCopyFromBufferOffset<'_, u8>, has_payload: bool) -> ComResult<bool, NcStatus> {
        self.reader
            .run("variant_is", |r| {
                let name = text(name)?;
                if matches!(r.values.last(), Some(ReadValue::Unread(_))) {
                    let Node::Object(mut fields) = r.unread()? else {
                        return Err(NC_E_INVALID_ARG);
                    };
                    let Some(Node::String(case)) = fields.remove("$case") else {
                        return Err(NC_E_INVALID_ARG);
                    };
                    let child = fields.remove("$value");
                    if !fields.is_empty() {
                        return Err(NC_E_INVALID_ARG);
                    }
                    *r.values.last_mut().ok_or(NC_E_INVALID_ARG)? = ReadValue::Variant { name: case, child, matched: false };
                }
                match r.values.last_mut() {
                    Some(ReadValue::Variant { name: case, child, matched }) if !*matched => {
                        if case != name {
                            return Ok(false);
                        }
                        if child.is_some() != has_payload {
                            return Err(NC_E_INVALID_ARG);
                        }
                        *matched = true;
                        Ok(true)
                    }
                    _ => Err(NC_E_INVALID_ARG),
                }
            })
            .into()
    }
    fn fail(&mut self, status: NcStatus, message: NcCopyFromBufferOffset<'_, u8>) -> ComResult<(), NcStatus> {
        self.reader
            .run("fail", |r| {
                let status = status.normalize_error();
                let mut error = Failure::application(status, text(message)?);
                error.path = r.path(PathSite::SelectedField);
                r.phase = Phase::Failed(error);
                Err(status)
            })
            .into()
    }
    fn finish(&mut self) -> ComResult<(), NcStatus> {
        self.reader
            .run("finish", |r| {
                if !r.opened || r.root.is_some() || !r.values.is_empty() {
                    return Err(NC_E_INVALID_ARG);
                }
                r.phase = Phase::Finished;
                Ok(())
            })
            .into()
    }
}

/// Path components use stable indices. The enclosing record owns its names
/// until every nested scope closes, so selecting a present field needs no copy.
#[derive(Clone, Copy)]
enum Part {
    /// Root document marker.
    Root,
    /// Position of a named field in the immediately enclosing record.
    Field(usize),
    /// Sequence element ordinal.
    Index(usize),
    /// Alternating key/value ordinal in an arbitrary-key map.
    Map(usize),
    /// Present optional payload.
    Some,
    /// Selected enum payload.
    Payload,
}
impl Part {
    /// Formats a component only while constructing the first failure diagnostic.
    fn append(self, parent: Option<&ReadValue>, path: &mut impl fmt::Write) -> fmt::Result {
        match self {
            Self::Root => Ok(()),
            Self::Field(index) => {
                let Some(ReadValue::Record { fields, .. }) = parent else {
                    unreachable!("a field scope keeps its parent record live");
                };
                append_field(path, fields.name(index))
            }
            Self::Index(index) => write!(path, "[{index}]"),
            Self::Map(index) => write!(path, "[$map][{}].{}", index / 2, if index % 2 == 0 { "key" } else { "value" }),
            Self::Some => path.write_str(".$some"),
            Self::Payload => path.write_str(".$value"),
        }
    }
}
/// Uses dot notation for identifiers and a JSON string literal for any other key.
fn append_field(path: &mut impl fmt::Write, name: &str) -> fmt::Result {
    if name
        .as_bytes()
        .split_first()
        .is_some_and(|(&first, rest)| (first.is_ascii_alphabetic() || first == b'_') && rest.iter().all(|byte| byte.is_ascii_alphanumeric() || *byte == b'_'))
    {
        path.write_char('.')?;
        path.write_str(name)
    } else {
        path.write_char('[')?;
        syntax::quoted(name, path)?;
        path.write_char(']')
    }
}

impl Reader {
    /// Reports the current representation without inspecting application values.
    fn actual(&self) -> &'static str {
        match self.values.last() {
            Some(ReadValue::Unread(Node::Null)) => "null",
            Some(ReadValue::Unread(Node::Bool(_))) => "boolean",
            Some(ReadValue::Unread(Node::Number(_))) => "number",
            Some(ReadValue::Unread(Node::String(_))) => "string",
            Some(ReadValue::Unread(Node::Array(_))) => "array",
            Some(ReadValue::Unread(Node::Object(_))) => "object",
            _ => "incomplete or consumed value",
        }
    }
    /// Builds a logical path only on failure; successful scalar calls do no formatting.
    fn path(&self, site: PathSite) -> Cow<'static, str> {
        let mut path = Text::default();
        if self.write_path(site, &mut path).is_ok() {
            Cow::Owned(path.0)
        } else {
            Cow::Borrowed("$")
        }
    }

    /// Formats paths from retained record names, keeping generic format errors private.
    fn write_path(&self, site: PathSite, path: &mut impl fmt::Write) -> fmt::Result {
        path.write_str("$")?;
        for (level, &part) in self.paths.iter().enumerate() {
            let parent = level.checked_sub(1).and_then(|index| self.values.get(index));
            part.append(parent, path)?;
        }
        if site != PathSite::Current {
            match self.values.last() {
                Some(parent @ ReadValue::Record { selected: Some(index), .. }) => Part::Field(*index).append(Some(parent), path)?,
                Some(ReadValue::Record { missing: Some(name), .. }) => append_field(path, name)?,
                Some(ReadValue::Ordered { kind, index, .. }) if site == PathSite::NextChild => {
                    if *kind == Ordered::Map {
                        Part::Map(*index).append(None, path)?;
                    } else {
                        Part::Index(*index).append(None, path)?;
                    }
                }
                Some(ReadValue::Option(_)) if site == PathSite::NextChild => Part::Some.append(None, path)?,
                Some(ReadValue::Variant { matched: true, .. }) if site == PathSite::NextChild => Part::Payload.append(None, path)?,
                _ => {}
            }
        }
        Ok(())
    }
}
/// Borrows caller-visible diagnostic data from one failed owning text session.
fn details(phase: &Phase) -> Result<crate::diagnostics::Details<'_>, NcStatus> {
    let Phase::Failed(error) = phase else {
        return Err(NC_E_INVALID_ARG);
    };
    Ok(crate::diagnostics::Details {
        status: error.status,
        message: &error.message,
        path: &error.path,
        offset: error.byte_offset.unwrap_or(u64::MAX),
        line: error.line.unwrap_or(0),
        column: error.column.unwrap_or(0),
    })
}
impl JsonSerializer {
    /// Successful/active sessions expose no fabricated failure.
    fn details(&self) -> Result<crate::diagnostics::Details<'_>, NcStatus> {
        details(&self.writer.phase)
    }
}
impl JsonDeserializer {
    /// Syntax errors and later schema errors share the same immutable projection.
    fn details(&self) -> Result<crate::diagnostics::Details<'_>, NcStatus> {
        details(&self.reader.phase)
    }
}
diagnostic_projection!(JsonSerializer);
diagnostic_projection!(JsonDeserializer);

/// Human-readable expectations are constructed only on the error path.
fn expectation(operation: &str) -> &str {
    match operation {
        "deserialize_bool" => "expected boolean",
        "deserialize_unit" => "expected unit/null",
        "deserialize_u8" => "expected u8 integer in range",
        "deserialize_u16" => "expected u16 integer in range",
        "deserialize_u32" => "expected u32 integer in range",
        "deserialize_u64" => "expected u64 integer in range",
        "deserialize_i8" => "expected i8 integer in range",
        "deserialize_i16" => "expected i16 integer in range",
        "deserialize_i32" => "expected i32 integer in range",
        "deserialize_i64" => "expected i64 integer in range",
        "deserialize_f32" => "expected finite f32",
        "deserialize_f64" => "expected finite f64",
        "string_len" => "expected UTF-8 string",
        "read_record" => "expected record with declared fields",
        "leave_record" => "unknown or unconsumed record fields",
        "read_sequence" => "expected sequence",
        "read_map" => "expected map entries",
        "leave_value" => "incomplete value",
        "finish" => "incomplete document",
        _ => operation,
    }
}
