//! Admission of immutable class schemas supplied by a native constructor.

use super::{DOMAIN, MAX_SCHEMA_BYTES, MAX_SCHEMA_DEFINITIONS, MAX_SCHEMA_TYPE_DEPTH, saved_type_id};
use crate::__alloc::vec::Vec;
use crate::idl_metadata::{ScalarType, VariantPayload};
use crate::{NC_E_INVALID_ARG, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE, NC_GUID_NIL, NcGuid, NcStatus, TypeId};

/// A borrowed canonical schema whose types were verified before registration.
#[derive(Clone, Copy)]
pub struct RegisteredSchema<'a> {
    bytes: &'a [u8],
    nominal: NcGuid,
}

impl<'a> RegisteredSchema<'a> {
    /// Verifies bounds, shape, exact definition closure and the expected saved GUID.
    pub fn validate(bytes: &'a [u8], expected: TypeId) -> Result<Self, NcStatus> {
        if expected.guid == NC_GUID_NIL {
            return Err(NC_E_INVALID_ARG);
        }
        if bytes.len() > MAX_SCHEMA_BYTES {
            return Err(NC_E_OUT_OF_RANGE);
        }
        let mut cursor = Cursor { next: bytes };
        if cursor.take(DOMAIN.len())? != DOMAIN {
            return Err(NC_E_INVALID_ARG);
        }
        let count = cursor.count()?;
        if count == 0 || count > MAX_SCHEMA_DEFINITIONS + 1 {
            return Err(NC_E_OUT_OF_RANGE);
        }
        let mut definitions = [Definition { id: NC_GUID_NIL, shape: &[] }; MAX_SCHEMA_DEFINITIONS + 1];
        let definitions = &mut definitions[..count];
        let mut nominal = NC_GUID_NIL;
        let mut previous = None;
        for (index, definition) in definitions.iter_mut().enumerate() {
            let id = cursor.guid()?;
            if (index == 0 && id == NC_GUID_NIL) || (index != 0 && id == nominal) || previous.is_some_and(|previous| previous >= id.to_uuid_bytes()) {
                return Err(NC_E_INVALID_ARG);
            }
            if index == 0 {
                nominal = id;
            } else {
                previous = Some(id.to_uuid_bytes());
            }
            let start = cursor.next;
            if index == 0 && !start.starts_with(&[0x01]) {
                return Err(NC_E_INVALID_ARG);
            }
            cursor.shape(&mut Scan::Admission)?;
            *definition = Definition {
                id,
                shape: &start[..start.len() - cursor.next.len()],
            };
        }
        if !cursor.next.is_empty() || saved_type_id(nominal, bytes) != expected {
            return Err(NC_E_INVALID_ARG);
        }
        check_reachability(definitions)?;
        Ok(Self { bytes, nominal })
    }

    /// Builds the decoding index once for all values using this admitted schema.
    ///
    /// Only this immutable, previously validated byte slice can reach the
    /// indexing pass. Counts used to reserve field and case storage have
    /// already been checked against the complete encoded declarations.
    pub fn index(&self) -> Result<SchemaIndex<'a>, NcStatus> {
        let mut cursor = Cursor { next: self.bytes };
        cursor.take(DOMAIN.len())?;
        let count = cursor.count()?;
        let mut definitions = Vec::new();
        definitions.try_reserve_exact(count - 1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        let mut jumps = Vec::new();
        let mut scan = Scan::Index(&mut jumps);
        cursor.guid()?;
        let Shape::Record(root) = cursor.shape(&mut scan)? else {
            return Err(NC_E_INVALID_ARG);
        };
        for _ in 1..count {
            definitions.push((cursor.guid()?, cursor.shape(&mut scan)?));
        }
        // Result arms can be nested. The innermost arm ends first.
        jumps.sort_unstable_by_key(|(start, _)| start.0);
        Ok(SchemaIndex {
            bytes: self.bytes,
            root,
            definitions,
            jumps,
        })
    }

    /// Returns the exact admitted bytes retained by the provider.
    pub fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    /// Returns the first definition's stable nominal class GUID.
    pub fn nominal(&self) -> NcGuid {
        self.nominal
    }
}

/// A field type position relative to the end of its own schema.
/// Only pass it to the index from which it was obtained.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SchemaRef(u32);

/// One member of a record or case payload in declaration order.
#[derive(Clone, Copy, Debug)]
pub struct SchemaField<'a> {
    /// Authored UTF-8 name, or the empty string for a tuple payload.
    pub name: &'a str,
    /// Type of the complete member, including any wrappers.
    pub ty: SchemaRef,
}

/// A tagged case whose ordinal is its position in the case slice.
#[derive(Debug)]
pub struct SchemaCase<'a> {
    /// Authored case name used by named formats.
    pub name: &'a str,
    /// Distinguishes unit, tuple and named payloads even when empty.
    pub payload: VariantPayload,
    /// Members of this case in declaration order.
    pub fields: Vec<SchemaField<'a>>,
}

/// Decoding shape for one logical value. Aggregate slices borrow the index.
/// Names and interface digests borrow the original admitted schema.
#[derive(Clone, Copy, Debug)]
pub enum SchemaType<'i, 'a> {
    /// Unit with no contents.
    Unit,
    /// Primitive or the underlying integer of a numeric enum or flags.
    Scalar(ScalarType),
    /// UTF-8 string.
    Text,
    /// Named record, including an empty record.
    Record(&'i [SchemaField<'a>]),
    /// Tagged sum in ordinal order.
    Enum(&'i [SchemaCase<'a>]),
    /// Counted sequence of the given element type.
    Sequence(SchemaRef),
    /// Sequence with an exact declared length.
    Array(SchemaRef, u32),
    /// Graph None or Some with the given payload.
    Option(SchemaRef),
    /// Graph Ok and Err payloads in declaration order.
    Result(SchemaRef, SchemaRef),
    /// Owning shared reference with its required IID and digest.
    Arc(NcGuid, &'a [u8; 32]),
    /// Non-owning shared reference with its required IID and digest.
    Weak(NcGuid, &'a [u8; 32]),
    /// Inline exclusive object with its required IID and digest.
    Box(NcGuid, &'a [u8; 32]),
}

/// A finite index over one immutable schema. No wrapper or recursive
/// reference expands a named definition. Storage is bounded by the schema.
pub struct SchemaIndex<'a> {
    /// Pinned backing for the type descriptors.
    bytes: &'a [u8],
    /// Saved fields of the class itself.
    root: Vec<SchemaField<'a>>,
    /// Each named type appears once, sorted by canonical UUID bytes.
    definitions: Vec<(NcGuid, Shape<'a>)>,
    /// Only Result needs a jump past a variable-width first argument.
    jumps: Vec<(SchemaRef, SchemaRef)>,
}

impl<'a> SchemaIndex<'a> {
    /// Returns all required saved fields in declaration order.
    pub fn root(&self) -> &[SchemaField<'a>] {
        &self.root
    }

    /// Resolves one descriptor without expanding its children.
    pub fn resolve(&self, ty: SchemaRef) -> Result<SchemaType<'_, 'a>, NcStatus> {
        let offset = self.bytes.len().checked_sub(ty.0 as usize).ok_or(NC_E_INVALID_ARG)?;
        let mut cursor = Cursor { next: &self.bytes[offset..] };
        Ok(match cursor.head()? {
            Head::Unit => SchemaType::Unit,
            Head::Text => SchemaType::Text,
            Head::Scalar(code) => SchemaType::Scalar(code),
            Head::Named(id) => {
                let pos = self
                    .definitions
                    .binary_search_by_key(&id.to_uuid_bytes(), |(guid, _)| guid.to_uuid_bytes())
                    .map_err(|_| NC_E_INVALID_ARG)?;
                match &self.definitions[pos].1 {
                    Shape::Record(fields) => SchemaType::Record(fields),
                    Shape::Enum(cases) => SchemaType::Enum(cases),
                    Shape::Numeric(ty) => SchemaType::Scalar(*ty),
                }
            }
            Head::Sequence => SchemaType::Sequence(cursor.position()),
            Head::Array(len) => SchemaType::Array(cursor.position(), len),
            Head::Option => SchemaType::Option(cursor.position()),
            Head::Result => {
                let pos = self.jumps.binary_search_by_key(&ty.0, |(start, _)| start.0).map_err(|_| NC_E_INVALID_ARG)?;
                SchemaType::Result(cursor.position(), self.jumps[pos].1)
            }
            Head::Arc(iid, digest) => SchemaType::Arc(iid, digest),
            Head::Weak(iid, digest) => SchemaType::Weak(iid, digest),
            Head::Box(iid, digest) => SchemaType::Box(iid, digest),
        })
    }
}

/// Indexed members of one nominal definition.
enum Shape<'a> {
    /// The class record or an inline struct.
    Record(Vec<SchemaField<'a>>),
    /// Tagged cases with their own payloads.
    Enum(Vec<SchemaCase<'a>>),
    /// Integer storage of a numeric enum or flags.
    Numeric(ScalarType),
}

/// A pass of the shared parser. Only the last pass retains field information.
enum Scan<'s> {
    /// Validate syntax and uniqueness before trusting any counts.
    Admission,
    /// Visit a named reference and whether its layout is inline.
    References(&'s mut dyn FnMut(NcGuid, bool) -> Result<(), NcStatus>),
    /// Collect the index and jumps to the second argument of each Result.
    Index(&'s mut Vec<(SchemaRef, SchemaRef)>),
}

/// One table entry and the independently bounded slice of its encoded shape.
#[derive(Clone, Copy)]
struct Definition<'a> {
    /// Class or named value identity.
    id: NcGuid,
    /// Complete shape bytes without the nominal GUID.
    shape: &'a [u8],
}

/// Visits immediate references, resolving each to a declaration in this schema.
fn references(definitions: &[Definition<'_>], source: usize, mut visit: impl FnMut(usize, bool)) -> Result<(), NcStatus> {
    let mut cursor = Cursor { next: definitions[source].shape };
    cursor.shape(&mut Scan::References(&mut |id, inline| {
        let target = definitions[1..]
            .binary_search_by_key(&id.to_uuid_bytes(), |definition| definition.id.to_uuid_bytes())
            .map_err(|_| NC_E_INVALID_ARG)?
            + 1;
        visit(target, inline);
        Ok(())
    }))?;
    Ok(())
}

/// Reachability includes sequences, while layout dependencies stop at them.
/// Two linear walks reuse the same bounded queue, avoiding recursive expansion.
fn check_reachability(definitions: &[Definition<'_>]) -> Result<(), NcStatus> {
    let mut pending = [0usize; MAX_SCHEMA_DEFINITIONS + 1];
    let mut found = [false; MAX_SCHEMA_DEFINITIONS + 1];
    let mut incoming = [0usize; MAX_SCHEMA_DEFINITIONS + 1];
    found[0] = true;
    let mut tail = 1;
    let mut head = 0;
    while head < tail {
        references(definitions, pending[head], |target, inline| {
            if !found[target] {
                found[target] = true;
                pending[tail] = target;
                tail += 1;
            }
            // The number of inline references cannot exceed the admitted schema byte count.
            if inline {
                incoming[target] += 1;
            }
        })?;
        head += 1;
    }
    if tail != definitions.len() {
        return Err(NC_E_INVALID_ARG);
    }

    // Remove declarations with no remaining inline predecessor. A cycle
    // leaves at least one declaration ineligible, even behind a sequence.
    tail = 0;
    for (index, &count) in incoming[..definitions.len()].iter().enumerate() {
        if count == 0 {
            pending[tail] = index;
            tail += 1;
        }
    }
    head = 0;
    while head < tail {
        references(definitions, pending[head], |target, inline| {
            if inline {
                incoming[target] -= 1;
                if incoming[target] == 0 {
                    pending[tail] = target;
                    tail += 1;
                }
            }
        })?;
        head += 1;
    }
    if tail != definitions.len() {
        return Err(NC_E_INVALID_ARG);
    }
    Ok(())
}

/// Collects names in each declared scope during its first scan.
struct Names<'a>(Option<Vec<&'a str>>);

impl<'a> Names<'a> {
    /// The later reachability walk can reuse the checked syntax.
    fn new(check: bool) -> Self {
        Self(check.then(Vec::new))
    }

    /// Stores a borrowed name only after admitting its readable length and UTF-8.
    fn add(&mut self, name: &'a str) -> Result<(), NcStatus> {
        if let Some(names) = &mut self.0 {
            names.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
            names.push(name);
        }
        Ok(())
    }

    /// Tests uniqueness without replaying the scope for each name.
    fn finish(self) -> Result<(), NcStatus> {
        if let Some(mut names) = self.0 {
            names.sort_unstable();
            if names.windows(2).any(|pair| pair[0] == pair[1]) {
                return Err(NC_E_INVALID_ARG);
            }
        }
        Ok(())
    }
}

/// One type descriptor before resolving nominal links or parsing child types.
enum Head<'a> {
    /// Unit without a payload.
    Unit,
    /// UTF-8 string.
    Text,
    /// Built-in scalar.
    Scalar(ScalarType),
    /// Nominal reference resolved against the current schema.
    Named(NcGuid),
    /// Indirect element type follows.
    Sequence,
    /// Inline element type follows this length.
    Array(u32),
    /// Inline optional payload follows.
    Option,
    /// Two inline payload types follow.
    Result,
    /// Exact signed interface on a shared field.
    Arc(NcGuid, &'a [u8; 32]),
    /// Exact signed interface on a weak field.
    Weak(NcGuid, &'a [u8; 32]),
    /// Exact signed interface on an exclusive field.
    Box(NcGuid, &'a [u8; 32]),
}

/// Checked cursor over a canonical byte slice, never an unvalidated pointer.
struct Cursor<'a> {
    next: &'a [u8],
}

impl<'a> Cursor<'a> {
    /// Consumes one readable prefix without overflowing on an authored length.
    fn take(&mut self, len: usize) -> Result<&'a [u8], NcStatus> {
        let (bytes, remaining) = self.next.split_at_checked(len).ok_or(NC_E_INVALID_ARG)?;
        self.next = remaining;
        Ok(bytes)
    }

    /// Reads a value with a fixed big-endian width.
    fn fixed<const N: usize>(&mut self) -> Result<[u8; N], NcStatus> {
        Ok(self.take(N)?.try_into().expect("checked width"))
    }

    /// Reads a tag without interpreting it in another namespace.
    fn tag(&mut self) -> Result<u8, NcStatus> {
        Ok(self.take(1)?[0])
    }

    /// Reads a structural count or UTF-8 byte length.
    fn count(&mut self) -> Result<usize, NcStatus> {
        usize::try_from(u32::from_be_bytes(self.fixed()?)).map_err(|_| NC_E_OUT_OF_RANGE)
    }

    /// Reads a GUID in canonical UUID byte order.
    fn guid(&mut self) -> Result<NcGuid, NcStatus> {
        self.fixed().map(NcGuid::from_uuid_bytes)
    }

    /// Verifies the length-delimited UTF-8 member spelling.
    fn name(&mut self) -> Result<&'a str, NcStatus> {
        let count = self.count()?;
        if count == 0 {
            return Err(NC_E_INVALID_ARG);
        }
        core::str::from_utf8(self.take(count)?).map_err(|_| NC_E_INVALID_ARG)
    }

    /// A type offset is bounded by MAX_SCHEMA_BYTES, even on 64-bit hosts.
    fn position(&self) -> SchemaRef {
        SchemaRef(self.next.len() as u32)
    }

    /// Validates an aggregate and collects its members only during indexing.
    fn shape(&mut self, scan: &mut Scan<'_>) -> Result<Shape<'a>, NcStatus> {
        let mut names = Names::new(matches!(scan, Scan::Admission));
        let shape = match self.tag()? {
            0x01 => Shape::Record(self.fields(true, scan)?),
            variant @ (0x02 | 0x04) => {
                let width = self.tag()?;
                let signed = self.tag()?;
                if variant == 0x04 && signed != 0 {
                    return Err(NC_E_INVALID_ARG);
                }
                let storage = match (width, signed) {
                    (8, 0) => ScalarType::U8,
                    (16, 0) => ScalarType::U16,
                    (32, 0) => ScalarType::U32,
                    (64, 0) => ScalarType::U64,
                    (8, 1) => ScalarType::I8,
                    (16, 1) => ScalarType::I16,
                    (32, 1) => ScalarType::I32,
                    (64, 1) => ScalarType::I64,
                    _ => return Err(NC_E_INVALID_ARG),
                };
                let count = self.count()?;
                for _ in 0..count {
                    names.add(self.name()?)?;
                    let value = u64::from_be_bytes(self.fixed()?);
                    let shift = 64 - width;
                    let fits = if signed == 1 {
                        let signed = value as i64;
                        (signed << shift) >> shift == signed
                    } else {
                        (value << shift) >> shift == value
                    };
                    if !fits {
                        return Err(NC_E_INVALID_ARG);
                    }
                }
                Shape::Numeric(storage)
            }
            0x03 => {
                let count = self.count()?;
                let mut cases = Vec::new();
                if matches!(scan, Scan::Index(_)) {
                    cases.try_reserve_exact(count).map_err(|_| NC_E_OUT_OF_MEMORY)?;
                }
                for index in 0..count {
                    if self.count()? != index {
                        return Err(NC_E_INVALID_ARG);
                    }
                    let name = self.name()?;
                    names.add(name)?;
                    let (payload, fields) = match self.tag()? {
                        0 => (VariantPayload::Unit, Vec::new()),
                        1 => (VariantPayload::Tuple, self.fields(false, scan)?),
                        2 => (VariantPayload::Named, self.fields(true, scan)?),
                        _ => return Err(NC_E_INVALID_ARG),
                    };
                    if matches!(scan, Scan::Index(_)) {
                        cases.push(SchemaCase { name, payload, fields });
                    }
                }
                Shape::Enum(cases)
            }
            _ => return Err(NC_E_INVALID_ARG),
        };
        names.finish()?;
        Ok(shape)
    }

    /// Reads a record or tuple, preserving its declaration order.
    fn fields(&mut self, has_names: bool, scan: &mut Scan<'_>) -> Result<Vec<SchemaField<'a>>, NcStatus> {
        let mut names = Names::new(matches!(scan, Scan::Admission));
        let count = self.count()?;
        let mut fields = Vec::new();
        if matches!(scan, Scan::Index(_)) {
            fields.try_reserve_exact(count).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        }
        for _ in 0..count {
            let name = if has_names {
                let name = self.name()?;
                names.add(name)?;
                name
            } else {
                ""
            };
            if matches!(scan, Scan::Index(_)) {
                fields.push(SchemaField { name, ty: self.position() });
            }
            self.field_type(1, true, scan)?;
        }
        names.finish()?;
        Ok(fields)
    }

    /// Decodes exactly one type tag and its fixed-width arguments. Both
    /// admission and indexed queries use this mapping.
    fn head(&mut self) -> Result<Head<'a>, NcStatus> {
        Ok(match self.tag()? {
            0x10 => Head::Unit,
            0x11 => Head::Scalar(super::decode_scalar(self.tag()?).ok_or(NC_E_INVALID_ARG)?),
            0x12 => Head::Text,
            0x13 => Head::Named(self.guid()?),
            0x14 => Head::Sequence,
            0x15 => Head::Array(u32::from_be_bytes(self.fixed()?)),
            tag @ 0x16..=0x18 => {
                let iid = self.guid()?;
                if iid == NC_GUID_NIL {
                    return Err(NC_E_INVALID_ARG);
                }
                let digest = self.take(32)?.try_into().expect("checked digest width");
                match tag {
                    0x16 => Head::Arc(iid, digest),
                    0x17 => Head::Weak(iid, digest),
                    _ => Head::Box(iid, digest),
                }
            }
            0x19 => Head::Option,
            0x1a => Head::Result,
            _ => return Err(NC_E_INVALID_ARG),
        })
    }

    /// Reads one structural field. Only a Result's pending error arm needs
    /// another stack frame. Sequence indirection applies only to its subtree.
    fn field_type(&mut self, mut depth: usize, mut inline: bool, scan: &mut Scan<'_>) -> Result<(), NcStatus> {
        while depth <= MAX_SCHEMA_TYPE_DEPTH {
            let start = self.position();
            match self.head()? {
                Head::Named(id) => {
                    if let Scan::References(visit) = scan {
                        visit(id, inline)?;
                    }
                    return Ok(());
                }
                Head::Sequence => inline = false,
                Head::Option | Head::Array(_) => {}
                Head::Result => {
                    self.field_type(depth + 1, inline, scan)?;
                    if let Scan::Index(jumps) = scan {
                        jumps.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
                        jumps.push((start, self.position()));
                    }
                }
                Head::Unit | Head::Text | Head::Scalar(_) | Head::Arc(..) | Head::Weak(..) | Head::Box(..) => return Ok(()),
            }
            depth += 1;
        }
        Err(NC_E_OUT_OF_RANGE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::idl_metadata::{FieldMetadata, NamedValue, ScalarType, TypeMetadata, TypeShape, ValueType, VariantMetadata, VariantPayload};
    use crate::persistence::schema::{ClassSchema, encode_schema, nominal_guid, schema_len};

    // Independent native provider bytes for the example documented by the format.
    const GOLDEN: &[u8] =
        b"neocogi.persisted-stream.v1\0\0\0\0\x01\x08\x63\x3b\xb3\x43\x8a\x55\x1f\x88\xe6\x1c\x12\x25\x34\xb1\x2c\x01\0\0\0\x01\0\0\0\x04gain\x11\x06";

    #[test]
    fn independent_provider_schema_has_the_documented_identity() {
        let expected = TypeId {
            guid: "a349b056-6571-58ba-bdb2-4e156142b33e".parse().unwrap(),
        };
        let schema = RegisteredSchema::validate(GOLDEN, expected).unwrap();
        assert_eq!(schema.nominal(), "08633bb3-438a-551f-88e6-1c122534b12c".parse().unwrap());
        assert_eq!(schema.bytes(), GOLDEN);
        assert_eq!(RegisteredSchema::validate(GOLDEN, TypeId { guid: NC_GUID_NIL }).err(), Some(NC_E_INVALID_ARG));
        for len in 0..GOLDEN.len() {
            assert!(RegisteredSchema::validate(&GOLDEN[..len], expected).is_err());
        }
    }

    const NODE_ID: NcGuid = nominal_guid("example.Node");
    const SIGNATURE: [u8; 32] = [42; 32];
    // SAFETY: the supplied fixture identity and signature stay the same throughout the recursive graph.
    const LINK: NamedValue = unsafe { NamedValue::__generated(NODE_ID, &SIGNATURE, &NODE) };
    static NODE: TypeMetadata = TypeMetadata {
        id: NODE_ID,
        abi_signature: &SIGNATURE,
        qualified_name: "example.Node",
        rust_type: "example::Node",
        shape: TypeShape::Struct(&[FieldMetadata {
            name: "children",
            // SAFETY: This links the declared recursive node directly by its exact signature.
            ty: ValueType::Sequence(&ValueType::Named(unsafe { NamedValue::__generated(NODE_ID, &SIGNATURE, &NODE) })),
        }]),
        inline_schema: None,
    };

    #[test]
    fn result_schema_visits_both_payload_definitions() {
        const ROOT: ClassSchema = ClassSchema::record(
            "example.Outcome",
            &[FieldMetadata {
                name: "outcome",
                ty: ValueType::Result(&ValueType::Scalar(ScalarType::U32), &ValueType::Named(LINK)),
            }],
        );
        const BYTES: [u8; schema_len(ROOT)] = encode_schema(ROOT);
        const REVERSED: ClassSchema = ClassSchema::record(
            "example.Outcome",
            &[FieldMetadata {
                name: "outcome",
                ty: ValueType::Result(&ValueType::Named(LINK), &ValueType::Scalar(ScalarType::U32)),
            }],
        );
        const REVERSED_BYTES: [u8; schema_len(REVERSED)] = encode_schema(REVERSED);

        let field = DOMAIN.len() + 4 + 16 + 1 + 4 + 4 + "outcome".len();
        assert_eq!(&BYTES[field..field + 4], &[0x1a, 0x11, 7, 0x13]);
        assert_eq!(&REVERSED_BYTES[field..field + 2], &[0x1a, 0x13]);
        assert_ne!(saved_type_id(ROOT.nominal, &BYTES), saved_type_id(REVERSED.nominal, &REVERSED_BYTES));
        for (mut bytes, reference) in [(BYTES, field + 4), (REVERSED_BYTES, field + 2)] {
            assert!(RegisteredSchema::validate(&bytes, saved_type_id(ROOT.nominal, &bytes)).is_ok());
            bytes[reference] ^= 1;
            assert!(RegisteredSchema::validate(&bytes, saved_type_id(ROOT.nominal, &bytes)).is_err());
        }
    }

    #[test]
    fn reachability_accepts_recursion_and_rejects_missing_or_unused_definitions() {
        const ROOT: ClassSchema = ClassSchema::record("example.Tree", &[FieldMetadata { name: "root", ty: ValueType::Named(LINK) }]);
        const BYTES: [u8; schema_len(ROOT)] = encode_schema(ROOT);
        let validate = |bytes: &[u8]| RegisteredSchema::validate(bytes, saved_type_id(ROOT.nominal, bytes)).is_ok();
        assert!(validate(&BYTES));

        let root_field_type = DOMAIN.len() + 4 + 16 + 1 + 4 + 4 + 4;
        let mut dangling = BYTES;
        dangling[root_field_type + 1] ^= 1;
        assert!(!validate(&dangling));

        let mut trailing = [0; BYTES.len() + 1];
        trailing[..BYTES.len()].copy_from_slice(&BYTES);
        assert!(!validate(&trailing));

        // Replace the root's named reference with a semantic leaf of equal byte
        // width. Fifteen option tags followed by a two-byte scalar reach no types.
        let mut unused = BYTES;
        unused[root_field_type..root_field_type + 15].fill(0x19);
        unused[root_field_type + 15..root_field_type + 17].copy_from_slice(&[0x11, 0x06]);
        assert!(!validate(&unused));

        let named_definition = root_field_type + 17;
        let mut root_duplicated = BYTES;
        root_duplicated[named_definition..named_definition + 16].copy_from_slice(&ROOT.nominal.to_uuid_bytes());
        assert!(!validate(&root_duplicated));
    }

    /// Admit test bytes using their actual fingerprint so shape errors are observable.
    fn index(bytes: &[u8], nominal: NcGuid) -> SchemaIndex<'_> {
        RegisteredSchema::validate(bytes, saved_type_id(nominal, bytes)).unwrap().index().unwrap()
    }

    #[test]
    fn index_borrows_schema_text_and_signed_references() {
        use crate::idl_metadata::InterfaceIdentity;
        const INTERFACE: InterfaceIdentity = InterfaceIdentity { iid: NODE_ID, abi_signature: &SIGNATURE };
        const ROOT: ClassSchema = ClassSchema::record(
            "example.Links",
            &[
                FieldMetadata {
                    name: "owner",
                    ty: ValueType::Object(INTERFACE),
                },
                FieldMetadata {
                    name: "observer",
                    ty: ValueType::WeakObject(INTERFACE),
                },
                FieldMetadata {
                    name: "child",
                    ty: ValueType::BoxedObject(INTERFACE),
                },
            ],
        );
        let bytes = encode_schema::<{ schema_len(ROOT) }>(ROOT);
        let schema = index(&bytes, ROOT.nominal);
        let fields = schema.root();
        assert_eq!(fields.len(), 3);
        assert_eq!(fields[0].name, "owner");
        assert!(bytes.as_ptr_range().contains(&fields[0].name.as_ptr()));
        let SchemaType::Arc(id, signature) = schema.resolve(fields[0].ty).unwrap() else {
            panic!()
        };
        assert_eq!((id, signature), (NODE_ID, &SIGNATURE));
        assert!(bytes.as_ptr_range().contains(&signature.as_ptr()));
        assert!(matches!(schema.resolve(fields[1].ty), Ok(SchemaType::Weak(iid, digest)) if iid == id && digest == signature));
        assert!(matches!(schema.resolve(fields[2].ty), Ok(SchemaType::Box(iid, digest)) if iid == id && digest == signature));
    }

    #[test]
    fn nested_results_jump_to_their_own_error_arms_and_reuse_recursive_definitions() {
        const ROOT: ClassSchema = ClassSchema::record(
            "example.Nested",
            &[FieldMetadata {
                name: "nested",
                ty: ValueType::Result(
                    &ValueType::Result(&ValueType::Array(&ValueType::Unit, 0), &ValueType::Text),
                    &ValueType::Option(&ValueType::Named(LINK)),
                ),
            }],
        );
        const BYTES: [u8; schema_len(ROOT)] = encode_schema(ROOT);
        let schema = index(&BYTES, ROOT.nominal);
        let SchemaType::Result(first, second) = schema.resolve(schema.root()[0].ty).unwrap() else {
            panic!()
        };
        let SchemaType::Result(ok, err) = schema.resolve(first).unwrap() else {
            panic!()
        };
        let SchemaType::Array(element, 0) = schema.resolve(ok).unwrap() else {
            panic!()
        };
        assert!(matches!(schema.resolve(element), Ok(SchemaType::Unit)));
        assert!(matches!(schema.resolve(err), Ok(SchemaType::Text)));
        let SchemaType::Option(some) = schema.resolve(second).unwrap() else {
            panic!()
        };
        let SchemaType::Record(fields) = schema.resolve(some).unwrap() else {
            panic!()
        };
        assert_eq!(fields[0].name, "children");
        let SchemaType::Sequence(child) = schema.resolve(fields[0].ty).unwrap() else {
            panic!()
        };
        let SchemaType::Record(recursive) = schema.resolve(child).unwrap() else {
            panic!()
        };
        assert!(core::ptr::eq(fields, recursive));
    }

    #[test]
    fn inline_cycle_in_result_error_arm_is_rejected_even_when_reached_through_a_sequence() {
        const ROOT: ClassSchema = ClassSchema::record(
            "example.Cycle",
            &[FieldMetadata {
                name: "nodes",
                ty: ValueType::Sequence(&ValueType::Named(LINK)),
            }],
        );
        const BYTES: [u8; schema_len(ROOT)] = encode_schema(ROOT);
        // The last field is Vec<Node>. Change it to Result<Vec<Node>, Node>
        // so that the first arm's indirection does not mask the second edge.
        let (prefix, children) = BYTES.split_at(BYTES.len() - 18);
        let mut bytes = prefix.to_vec();
        bytes.push(0x1a);
        bytes.extend_from_slice(children);
        bytes.extend_from_slice(&children[1..]);
        let validate = |bytes: &[u8]| RegisteredSchema::validate(bytes, saved_type_id(ROOT.nominal, bytes)).err();
        assert_eq!(validate(&bytes), Some(NC_E_INVALID_ARG));
        bytes.insert(bytes.len() - 17, 0x14);
        assert_eq!(validate(&bytes), None);
        bytes[BYTES.len() + 1] = 0x19;
        assert_eq!(validate(&bytes), Some(NC_E_INVALID_ARG));
    }

    #[test]
    fn case_index_preserves_payload_kinds_and_declaration_order() {
        const MEMBER: FieldMetadata = FieldMetadata {
            name: "count",
            ty: ValueType::Scalar(ScalarType::U32),
        };
        static EVENT: TypeMetadata = TypeMetadata {
            id: NODE_ID,
            abi_signature: &SIGNATURE,
            qualified_name: "example.Event",
            rust_type: "example::Event",
            shape: TypeShape::Enum(&[
                VariantMetadata {
                    name: "First",
                    tag: 0,
                    payload: VariantPayload::Unit,
                    fields: &[],
                },
                VariantMetadata {
                    name: "Second",
                    tag: 1,
                    payload: VariantPayload::Tuple,
                    fields: &[],
                },
                VariantMetadata {
                    name: "Third",
                    tag: 2,
                    payload: VariantPayload::Named,
                    fields: &[],
                },
                VariantMetadata {
                    name: "Fourth",
                    tag: 3,
                    payload: VariantPayload::Tuple,
                    fields: &[MEMBER],
                },
                VariantMetadata {
                    name: "Fifth",
                    tag: 4,
                    payload: VariantPayload::Named,
                    fields: &[MEMBER],
                },
            ]),
            inline_schema: None,
        };
        static FIELDS: [FieldMetadata; 1] = [FieldMetadata {
            name: "event",
            // SAFETY: The fixture supplies one matching definition and digest.
            ty: ValueType::Named(unsafe { NamedValue::__generated(NODE_ID, &SIGNATURE, &EVENT) }),
        }];
        const ROOT: ClassSchema = ClassSchema::record("example.EventHolder", &FIELDS);
        const BYTES: [u8; schema_len(ROOT)] = encode_schema(ROOT);
        let schema = index(&BYTES, ROOT.nominal);
        let SchemaType::Enum(cases) = schema.resolve(schema.root()[0].ty).unwrap() else {
            panic!()
        };
        assert_eq!(cases.len(), 5);
        assert_eq!(cases[0].payload, VariantPayload::Unit);
        assert_eq!(cases[1].payload, VariantPayload::Tuple);
        assert_eq!(cases[2].payload, VariantPayload::Named);
        assert!(cases[..3].iter().all(|case| case.fields.is_empty()));
        assert_eq!(cases[3].fields[0].name, "");
        assert_eq!(cases[4].name, "Fifth");
        assert_eq!(cases[4].fields[0].name, "count");
        assert!(matches!(schema.resolve(cases[4].fields[0].ty), Ok(SchemaType::Scalar(ScalarType::U32))));
    }

    #[test]
    fn numeric_and_flag_definitions_use_the_declared_integer_width() {
        const ROOT: ClassSchema = ClassSchema::record(
            "example.Numbers",
            &[FieldMetadata {
                name: "number",
                ty: ValueType::Named(LINK),
            }],
        );
        const BYTES: [u8; schema_len(ROOT)] = encode_schema(ROOT);
        // Keep the nominal reference and replace its record with a numeric definition.
        let mut bytes = BYTES[..BYTES.len() - (1 + 4 + 4 + "children".len() + 18)].to_vec();
        let shape = bytes.len();
        bytes.extend_from_slice(&[0x02, 16, 1, 0, 0, 0, 0]);
        let signed = index(&bytes, ROOT.nominal);
        assert!(matches!(signed.resolve(signed.root()[0].ty), Ok(SchemaType::Scalar(ScalarType::I16))));
        bytes[shape..shape + 3].copy_from_slice(&[0x04, 64, 0]);
        let flags = index(&bytes, ROOT.nominal);
        assert!(matches!(flags.resolve(flags.root()[0].ty), Ok(SchemaType::Scalar(ScalarType::U64))));
        bytes[shape + 2] = 1;
        assert_eq!(
            RegisteredSchema::validate(&bytes, saved_type_id(ROOT.nominal, &bytes)).err(),
            Some(NC_E_INVALID_ARG)
        );
    }

    #[test]
    fn malformed_tags_and_excess_inline_depth_are_rejected_before_registration() {
        let suffix = GOLDEN.len() - 2;
        let mut unknown = [0; GOLDEN.len()];
        unknown.copy_from_slice(GOLDEN);
        unknown[suffix] = 0x05;
        let nominal = "08633bb3-438a-551f-88e6-1c122534b12c".parse().unwrap();
        let validate = |bytes: &[u8]| RegisteredSchema::validate(bytes, saved_type_id(nominal, bytes)).err();
        assert_eq!(validate(&unknown), Some(NC_E_INVALID_ARG));

        let mut deep = [0x19; GOLDEN.len() + MAX_SCHEMA_TYPE_DEPTH];
        deep[..suffix].copy_from_slice(&GOLDEN[..suffix]);
        deep[suffix + MAX_SCHEMA_TYPE_DEPTH..].copy_from_slice(&GOLDEN[suffix..]);
        assert_eq!(validate(&deep), Some(NC_E_OUT_OF_RANGE));
    }

    #[test]
    fn a_named_value_may_use_the_nil_guid() {
        static VALUE: TypeMetadata = TypeMetadata {
            id: NC_GUID_NIL,
            abi_signature: &[24; 32],
            qualified_name: "example.Value",
            rust_type: "example::Value",
            shape: TypeShape::Struct(&[]),
            inline_schema: None,
        };
        static FIELDS: [FieldMetadata; 1] = [FieldMetadata {
            name: "value",
            // SAFETY: The fixture uses one exact signed value definition.
            ty: ValueType::Named(unsafe { NamedValue::__generated(NC_GUID_NIL, &[24; 32], &VALUE) }),
        }];
        const ROOT: ClassSchema = ClassSchema::record("example.Holder", &FIELDS);
        static BYTES: [u8; schema_len(ROOT)] = encode_schema(ROOT);
        let saved = saved_type_id(ROOT.nominal, &BYTES);
        assert!(RegisteredSchema::validate(&BYTES, saved).is_ok());
    }

    #[test]
    fn duplicate_record_and_tagged_variant_names_fail_admission() {
        const GAIN: FieldMetadata = FieldMetadata {
            name: "gain",
            ty: ValueType::Scalar(ScalarType::U16),
        };
        const RECORD: ClassSchema = ClassSchema::record("example.DuplicateFields", &[GAIN, GAIN]);
        static RECORD_BYTES: [u8; schema_len(RECORD)] = encode_schema(RECORD);
        assert_eq!(
            RegisteredSchema::validate(&RECORD_BYTES, saved_type_id(RECORD.nominal, &RECORD_BYTES)).err(),
            Some(NC_E_INVALID_ARG)
        );

        static ENUM: TypeMetadata = TypeMetadata {
            id: NODE_ID,
            abi_signature: &SIGNATURE,
            qualified_name: "example.DuplicateCases",
            rust_type: "example::DuplicateCases",
            shape: TypeShape::Enum(&[
                VariantMetadata {
                    name: "Changed",
                    tag: 0,
                    payload: VariantPayload::Unit,
                    fields: &[],
                },
                VariantMetadata {
                    name: "Changed",
                    tag: 1,
                    payload: VariantPayload::Named,
                    fields: &[GAIN],
                },
            ]),
            inline_schema: None,
        };
        static FIELDS: [FieldMetadata; 1] = [FieldMetadata {
            name: "event",
            // SAFETY: This fixture uses its single trusted definition to emit malformed native bytes.
            ty: ValueType::Named(unsafe { NamedValue::__generated(NODE_ID, &SIGNATURE, &ENUM) }),
        }];
        const EVENT: ClassSchema = ClassSchema::record("example.Event", &FIELDS);
        static EVENT_BYTES: [u8; schema_len(EVENT)] = encode_schema(EVENT);
        assert_eq!(
            RegisteredSchema::validate(&EVENT_BYTES, saved_type_id(EVENT.nominal, &EVENT_BYTES)).err(),
            Some(NC_E_INVALID_ARG)
        );
    }
}
