//! Canonical saved class identity compiled from its field and value definitions.

use crate::idl_metadata::{FieldMetadata, RustNamed, ScalarType, TypeMetadata, TypeShape, ValueType, VariantPayload};
use crate::{NC_COM_GUID_NAMESPACE, NcGuid, TypeId};
use neocogi_com::{__nc_abi_digest, guid_from_name};

#[cfg(feature = "alloc")]
mod suppliers;
#[cfg(feature = "alloc")]
mod validation;
#[cfg(feature = "alloc")]
#[doc(hidden)]
pub use suppliers::{check_suppliers, has_rust_values};
#[cfg(feature = "alloc")]
pub use validation::{RegisteredSchema, SchemaCase, SchemaField, SchemaIndex, SchemaRef, SchemaType};

#[cfg(all(test, feature = "std", feature = "macros"))]
std::thread_local! {
    /// Count schema traversals independently of the number of live elements.
    pub(super) static SUPPLIER_CHECKS: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// Maximum number of named declarations visited for one persisted class.
pub const MAX_SCHEMA_DEFINITIONS: usize = 256;
/// Maximum number of bytes in one registered class description.
pub const MAX_SCHEMA_BYTES: usize = 1024 * 1024;
/// Maximum inline type nesting in compiled and registered descriptions.
pub const MAX_SCHEMA_TYPE_DEPTH: usize = 64;

// Count distinct origins separately even when canonical definitions merge.
const MAX_SCHEMA_SUPPLIERS: usize = 4096;

const DOMAIN: &[u8] = b"neocogi.persisted-stream.v1\0";
const CLASS_DOMAIN: &[u8] = b"neocogi.persisted-class.v1\0";
const RUST_CLASS_NAMESPACE: NcGuid = guid_from_name(NC_COM_GUID_NAMESPACE, b"neocogi.persisted-rust-class.v1");

/// Field declaration of a concrete persisted Rust or native class.
#[derive(Clone, Copy)]
pub struct ClassSchema {
    /// Stable class identity before fields are fingerprinted.
    pub nominal: NcGuid,
    /// Actual saved fields in source declaration order.
    pub fields: &'static [FieldMetadata],
}

impl ClassSchema {
    /// Builds the root description from the application's stable qualified name.
    pub const fn record(name: &str, fields: &'static [FieldMetadata]) -> Self {
        Self { nominal: nominal_guid(name), fields }
    }

    /// Builds the root description from the exact UTF-8 Rust module and type path.
    ///
    /// The domain keeps generated Rust names distinct from portable explicit names.
    /// Moving or renaming the declaration changes the saved class identity.
    pub const fn rust_record(path: &str, fields: &'static [FieldMetadata]) -> Self {
        Self {
            nominal: guid_from_name(RUST_CLASS_NAMESPACE, path.as_bytes()),
            fields,
        }
    }
}

/// Resolves a stable application-qualified class name to its nominal GUID.
pub const fn nominal_guid(name: &str) -> NcGuid {
    let bytes = name.as_bytes();
    let mut input = [0u8; CLASS_DOMAIN.len() + crate::NC_DESCRIPTOR_QUALIFIED_NAME_MAX_LEN];
    assert!(bytes.len() <= crate::NC_DESCRIPTOR_QUALIFIED_NAME_MAX_LEN, "persistent class name too long");

    let mut offset = 0;
    while offset < CLASS_DOMAIN.len() {
        input[offset] = CLASS_DOMAIN[offset];
        offset += 1;
    }
    let mut index = 0;
    let mut start = true;
    let mut qualified = false;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'.' {
            assert!(!start, "empty persistent class name component");
            start = true;
            qualified = true;
        } else {
            let initial = byte.is_ascii_alphabetic() || byte == b'_';
            assert!(initial || (!start && byte.is_ascii_digit()), "invalid persistent class name");
            start = false;
        }
        input[offset] = byte;
        index += 1;
        offset += 1;
    }
    assert!(!start && qualified, "persistent class name must be qualified");
    guid_from_name(NC_COM_GUID_NAMESPACE, input.split_at(offset).0)
}

/// Computes the exact canonical schema length at compile time.
#[doc(hidden)]
pub const fn schema_len(schema: ClassSchema) -> usize {
    encode::<0>(schema).len
}

/// Emits the exact canonical schema bytes once for a concrete class.
#[doc(hidden)]
pub const fn encode_schema<const N: usize>(schema: ClassSchema) -> [u8; N] {
    let output = encode::<N>(schema);
    assert!(N == output.len && N != 0, "incorrect persisted schema storage size");
    output.bytes
}

/// Derives the class+schema GUID from canonical bytes using the shared hash helpers.
#[doc(hidden)]
pub const fn saved_type_id(nominal: NcGuid, bytes: &[u8]) -> TypeId {
    TypeId {
        guid: guid_from_name(nominal, &__nc_abi_digest(bytes)),
    }
}

/// One sink serves measurement and emission. With zero capacity it only counts.
struct Bytes<const N: usize> {
    bytes: [u8; N],
    len: usize,
}

impl<const N: usize> Bytes<N> {
    const fn append(&mut self, bytes: &[u8]) {
        assert!(bytes.len() <= MAX_SCHEMA_BYTES - self.len, "saved schema exceeds byte limit");
        let mut index = 0;
        while index < bytes.len() {
            if N != 0 {
                self.bytes[self.len] = bytes[index];
            }
            self.len += 1;
            index += 1;
        }
    }

    const fn tag(&mut self, value: u8) {
        self.append(&[value]);
    }

    const fn count(&mut self, value: usize) {
        assert!(value <= u32::MAX as usize, "saved schema count exceeds u32");
        self.append(&(value as u32).to_be_bytes());
    }

    const fn name(&mut self, value: &str) {
        self.count(value.len());
        self.append(value.as_bytes());
    }

    const fn representation(&mut self, repr: ScalarType) {
        let (width, signed) = match repr {
            ScalarType::I8 => (8, 1),
            ScalarType::I16 => (16, 1),
            ScalarType::I32 => (32, 1),
            ScalarType::I64 => (64, 1),
            ScalarType::U8 => (8, 0),
            ScalarType::U16 => (16, 0),
            ScalarType::U32 => (32, 0),
            ScalarType::U64 => (64, 0),
            _ => panic!("numeric enum requires a fixed integer representation"),
        };
        self.append(&[width, signed]);
    }
}

/// Derives a nominal ID for a Rust value from either its stable application
/// name or its source path. Neither namespace overlaps the class namespaces.
#[doc(hidden)]
pub const fn rust_value_id(name: &str, explicit: bool) -> NcGuid {
    let domain = if explicit {
        b"neocogi.rust-value.v1".as_slice()
    } else {
        b"neocogi.rust-path.v1".as_slice()
    };
    guid_from_name(guid_from_name(NC_COM_GUID_NAMESPACE, domain), name.as_bytes())
}

/// A supplying declaration. Only NCIDL signs its dependency closure.
#[derive(Clone, Copy)]
enum Source {
    /// An NCIDL value with the compiler's exact declaration signature.
    Idl(&'static TypeMetadata),
    /// A local static Rust value definition.
    Rust(RustNamed),
}

impl Source {
    /// Nominal references of both origins have the same wire representation.
    const fn id(self) -> NcGuid {
        match self {
            Self::Idl(value) => value.id,
            Self::Rust(value) => value.id(),
        }
    }

    /// Follows a fully initialized static declaration.
    const fn shape(self) -> TypeShape {
        match self {
            Self::Idl(value) => value.shape,
            Self::Rust(value) => value.definition().shape,
        }
    }

    /// Const evaluation cannot compare static addresses. It groups Rust
    /// suppliers by nominal ID and verifies immediate shapes. The local
    /// runtime check below follows every distinct Rust supplier's descendants.
    const fn same_supplier(self, other: Self) -> bool {
        match (self, other) {
            (Self::Idl(a), Self::Idl(b)) => bytes_eq(a.abi_signature, b.abi_signature),
            (Self::Rust(_), Self::Rust(_)) => true,
            _ => false,
        }
    }
}

/// One finite queue of supplying definitions, even for recursive value types.
struct Definitions {
    sources: [Option<Source>; MAX_SCHEMA_SUPPLIERS],
    output: [Option<Source>; MAX_SCHEMA_DEFINITIONS],
    sources_len: usize,
    output_len: usize,
    /// Remaining visits to structural Result types and expanded descendants.
    type_visits: usize,
    /// Remaining Result type comparisons when checking repeated metadata suppliers.
    type_comparisons: usize,
}

impl Definitions {
    const fn new() -> Self {
        Self {
            sources: [None; MAX_SCHEMA_SUPPLIERS],
            output: [None; MAX_SCHEMA_DEFINITIONS],
            sources_len: 0,
            output_len: 0,
            type_visits: MAX_SCHEMA_BYTES,
            type_comparisons: MAX_SCHEMA_BYTES,
        }
    }

    const fn include(&mut self, value: Source) {
        // The compiler signs the complete supplying module and its dependency
        // closure. A differing supplier signature can hide a conflict below
        // an otherwise identical local definition.
        let mut next = 0;
        while next < self.sources_len {
            let previous = self.sources[next].unwrap();
            if guid_cmp(previous.id(), value.id()) == 0 && previous.same_supplier(value) {
                assert!(
                    same_shape(previous.shape(), value.shape(), &mut self.type_comparisons),
                    "conflicting saved value definitions for one nominal GUID"
                );
                return;
            }
            next += 1;
        }
        assert!(self.sources_len < MAX_SCHEMA_SUPPLIERS, "too many supplying saved type definitions");
        self.sources[self.sources_len] = Some(value);
        self.sources_len += 1;
        let mut output = 0;
        while output < self.output_len {
            let previous = self.output[output].unwrap();
            match guid_cmp(previous.id(), value.id()) {
                -1 => output += 1,
                0 => {
                    assert!(
                        same_shape(previous.shape(), value.shape(), &mut self.type_comparisons),
                        "conflicting saved value definitions for one nominal GUID"
                    );
                    return;
                }
                _ => break,
            }
        }
        assert!(self.output_len < MAX_SCHEMA_DEFINITIONS, "too many saved type definitions");
        let mut shift = self.output_len;
        while shift > output {
            self.output[shift] = self.output[shift - 1];
            shift -= 1;
        }
        self.output[output] = Some(value);
        self.output_len += 1;
    }

    const fn visit_fields(&mut self, fields: &[FieldMetadata]) {
        let mut index = 0;
        while index < fields.len() {
            self.visit_type(fields[index].ty, 1, false);
            index += 1;
        }
    }

    /// Walks structural fields, with one stack frame per pending Result arm.
    const fn visit_type(&mut self, mut ty: ValueType, mut depth: usize, mut result: bool) {
        loop {
            assert!(depth <= MAX_SCHEMA_TYPE_DEPTH, "saved field type exceeds inline nesting limit");
            let shape = normalize(ty);
            result |= matches!(shape, ValueType::Result(..));
            if result {
                // Count an occurrence even when two arms share the same metadata.
                assert!(self.type_visits > 0, "saved schema exceeds type work limit");
                self.type_visits -= 1;
            }
            match shape {
                ValueType::Sequence(element) | ValueType::Array(element, _) | ValueType::Option(element) => ty = *element,
                ValueType::Result(ok, err) => {
                    self.visit_type(*ok, depth + 1, true);
                    ty = *err;
                }
                ValueType::Named(named) => {
                    let definition = named.definition().expect("saved named field requires its resolved declaration");
                    self.include(Source::Idl(definition));
                    return;
                }
                ValueType::RustNamed(named) => {
                    self.include(Source::Rust(named));
                    return;
                }
                _ => return,
            }
            depth += 1;
        }
    }
}

/// Emits the class first and visits every supplying declaration before sorting.
const fn encode<const N: usize>(root: ClassSchema) -> Bytes<N> {
    let mut definitions = Definitions::new();
    definitions.visit_fields(root.fields);
    let mut next = 0;
    while next < definitions.sources_len {
        let definition = definitions.sources[next].unwrap();
        assert!(
            guid_cmp(root.nominal, definition.id()) != 0,
            "persisted class and value share the same nominal GUID"
        );
        next += 1;
        match definition.shape() {
            TypeShape::Struct(fields) => definitions.visit_fields(fields),
            TypeShape::Enum(variants) => {
                let mut index = 0;
                while index < variants.len() {
                    definitions.visit_fields(variants[index].fields);
                    index += 1;
                }
            }
            TypeShape::NumericEnum { .. } | TypeShape::BitEnum { .. } => {}
        }
    }
    let mut output = Bytes { bytes: [0; N], len: 0 };
    output.append(DOMAIN);
    output.count(definitions.output_len + 1);
    output.append(&root.nominal.to_uuid_bytes());
    write_shape(&mut output, TypeShape::Struct(root.fields));
    let mut index = 0;
    while index < definitions.output_len {
        let definition = definitions.output[index].unwrap();
        output.append(&definition.id().to_uuid_bytes());
        write_shape(&mut output, definition.shape());
        index += 1;
    }
    output
}

const fn write_shape<const N: usize>(out: &mut Bytes<N>, shape: TypeShape) {
    match shape {
        TypeShape::Struct(fields) => {
            out.tag(0x01);
            write_fields(out, fields, true);
        }
        TypeShape::NumericEnum { repr, variants } => {
            out.tag(0x02);
            out.representation(repr);
            out.count(variants.len());
            let mut index = 0;
            while index < variants.len() {
                out.name(variants[index].name);
                out.append(&variants[index].tag.to_be_bytes());
                index += 1;
            }
        }
        TypeShape::Enum(variants) => {
            out.tag(0x03);
            out.count(variants.len());
            let mut index = 0;
            while index < variants.len() {
                let variant = variants[index];
                assert!(variant.tag == index as i64, "saved tagged variant must use its declared ordinal");
                out.count(index);
                out.name(variant.name);
                match variant.payload {
                    VariantPayload::Unit => out.tag(0),
                    VariantPayload::Tuple => {
                        out.tag(1);
                        write_fields(out, variant.fields, false);
                    }
                    VariantPayload::Named => {
                        out.tag(2);
                        write_fields(out, variant.fields, true);
                    }
                }
                index += 1;
            }
        }
        TypeShape::BitEnum { repr, flags } => {
            out.tag(0x04);
            out.representation(repr);
            out.count(flags.len());
            let mut index = 0;
            while index < flags.len() {
                out.name(flags[index].name);
                out.append(&flags[index].value.to_be_bytes());
                index += 1;
            }
        }
    }
}

const fn write_fields<const N: usize>(out: &mut Bytes<N>, fields: &[FieldMetadata], named: bool) {
    out.count(fields.len());
    let mut index = 0;
    while index < fields.len() {
        let field = fields[index];
        if named {
            out.name(field.name);
        }
        write_type(out, field.ty);
        index += 1;
    }
}

/// Rust-backed generic enum fields use the corresponding Rust field codec schema.
const fn normalize(ty: ValueType) -> ValueType {
    if let ValueType::Named(reference) = ty {
        if let Some(definition) = reference.definition() {
            assert!(
                guid_cmp(reference.id, definition.id) == 0,
                "saved value definition identity differs from its reference"
            );
            assert!(
                bytes_eq(reference.abi_signature, definition.abi_signature),
                "saved value definition signature differs from its reference"
            );
            if let Some(schema) = definition.inline_schema {
                return schema;
            }
        }
    }
    ty
}

const fn write_type<const N: usize>(out: &mut Bytes<N>, mut ty: ValueType) {
    loop {
        match normalize(ty) {
            ValueType::Unit => out.tag(0x10),
            ValueType::Scalar(scalar) => {
                out.tag(0x11);
                out.tag(scalar_tag(scalar));
            }
            ValueType::Text => out.tag(0x12),
            ValueType::Named(reference) => {
                out.tag(0x13);
                out.append(&reference.id.to_uuid_bytes());
            }
            ValueType::RustNamed(reference) => {
                out.tag(0x13);
                out.append(&reference.id().to_uuid_bytes());
            }
            ValueType::Sequence(element) => {
                out.tag(0x14);
                ty = *element;
                continue;
            }
            ValueType::Array(element, len) => {
                out.tag(0x15);
                out.append(&len.to_be_bytes());
                ty = *element;
                continue;
            }
            ValueType::Object(interface) | ValueType::WeakObject(interface) | ValueType::BoxedObject(interface) => {
                let tag = match ty {
                    ValueType::Object(_) => 0x16,
                    ValueType::WeakObject(_) => 0x17,
                    _ => 0x18,
                };
                out.tag(tag);
                out.append(&interface.iid.to_uuid_bytes());
                out.append(interface.abi_signature);
            }
            ValueType::BorrowedObject { .. } => panic!("an interface borrow cannot occur in a saved value"),
            ValueType::Option(element) => {
                out.tag(0x19);
                ty = *element;
                continue;
            }
            ValueType::Result(ok, err) => {
                out.tag(0x1a);
                write_type(out, *ok);
                ty = *err;
                continue;
            }
        }
        break;
    }
}

/// Keep both directions of the saved scalar code independent of Rust layout.
macro_rules! scalar_codes {
    ($($name:ident = $code:literal),+ $(,)?) => {
        /// An added scalar must have an explicit saved code.
        const fn scalar_tag(scalar: ScalarType) -> u8 {
            match scalar { $(ScalarType::$name => $code,)+ }
        }

        /// Reject reserved codes when admitting or decoding native schemas.
        #[cfg(feature = "alloc")]
        fn decode_scalar(code: u8) -> Option<ScalarType> {
            match code { $($code => Some(ScalarType::$name),)+ _ => None }
        }
    };
}

scalar_codes!(
    Bool = 0,
    I8 = 1,
    I16 = 2,
    I32 = 3,
    I64 = 4,
    U8 = 5,
    U16 = 6,
    U32 = 7,
    U64 = 8,
    F32 = 9,
    F64 = 10,
    Guid = 11,
    Status = 12,
);

const fn guid_cmp(left: NcGuid, right: NcGuid) -> i8 {
    let left = left.to_uuid_bytes();
    let right = right.to_uuid_bytes();
    let mut index = 0;
    while index < left.len() {
        if left[index] < right[index] {
            return -1;
        }
        if left[index] > right[index] {
            return 1;
        }
        index += 1;
    }
    0
}

const fn bytes_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut index = 0;
    while index < left.len() {
        if left[index] != right[index] {
            return false;
        }
        index += 1;
    }
    true
}

const fn same_shape(left: TypeShape, right: TypeShape, work: &mut usize) -> bool {
    match (left, right) {
        (TypeShape::Struct(a), TypeShape::Struct(b)) => same_fields(a, b, true, work),
        (TypeShape::Enum(a), TypeShape::Enum(b)) => same_variants(a, b, work),
        (TypeShape::NumericEnum { repr: ra, variants: a }, TypeShape::NumericEnum { repr: rb, variants: b }) => {
            scalar_tag(ra) == scalar_tag(rb) && same_variants(a, b, work)
        }
        (TypeShape::BitEnum { repr: ra, flags: a }, TypeShape::BitEnum { repr: rb, flags: b }) => {
            if scalar_tag(ra) != scalar_tag(rb) || a.len() != b.len() {
                return false;
            }
            let mut index = 0;
            while index < a.len() {
                if !bytes_eq(a[index].name.as_bytes(), b[index].name.as_bytes()) || a[index].value != b[index].value {
                    return false;
                }
                index += 1;
            }
            true
        }
        _ => false,
    }
}

const fn same_variants(left: &[crate::idl_metadata::VariantMetadata], right: &[crate::idl_metadata::VariantMetadata], work: &mut usize) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut index = 0;
    while index < left.len() {
        let a = left[index];
        let b = right[index];
        if a.tag != b.tag || !bytes_eq(a.name.as_bytes(), b.name.as_bytes()) {
            return false;
        }
        match (a.payload, b.payload) {
            (VariantPayload::Unit, VariantPayload::Unit) => {}
            (VariantPayload::Tuple, VariantPayload::Tuple) if same_fields(a.fields, b.fields, false, work) => {}
            (VariantPayload::Named, VariantPayload::Named) if same_fields(a.fields, b.fields, true, work) => {}
            _ => return false,
        }
        index += 1;
    }
    true
}

const fn same_fields(left: &[FieldMetadata], right: &[FieldMetadata], named: bool, work: &mut usize) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut index = 0;
    while index < left.len() {
        let a = left[index];
        let b = right[index];
        if (named && !bytes_eq(a.name.as_bytes(), b.name.as_bytes())) || !same_type(a.ty, b.ty, 1, false, work) {
            return false;
        }
        index += 1;
    }
    true
}

const fn same_type(mut a: ValueType, mut b: ValueType, mut depth: usize, mut result: bool, work: &mut usize) -> bool {
    loop {
        if depth > MAX_SCHEMA_TYPE_DEPTH {
            return false;
        }
        let a_shape = normalize(a);
        let b_shape = normalize(b);
        result |= matches!((a_shape, b_shape), (ValueType::Result(..), ValueType::Result(..)));
        if result {
            if *work == 0 {
                return false;
            }
            *work -= 1;
        }
        match (a_shape, b_shape) {
            (ValueType::Unit, ValueType::Unit) | (ValueType::Text, ValueType::Text) => return true,
            (ValueType::Scalar(a), ValueType::Scalar(b)) => return scalar_tag(a) == scalar_tag(b),
            (ValueType::RustNamed(a), ValueType::RustNamed(b)) => return guid_cmp(a.id(), b.id()) == 0,
            (ValueType::Named(a), ValueType::Named(b)) => return guid_cmp(a.id, b.id) == 0,
            (ValueType::Object(a), ValueType::Object(b))
            | (ValueType::WeakObject(a), ValueType::WeakObject(b))
            | (ValueType::BoxedObject(a), ValueType::BoxedObject(b)) => return guid_cmp(a.iid, b.iid) == 0 && bytes_eq(a.abi_signature, b.abi_signature),
            (ValueType::Sequence(x), ValueType::Sequence(y)) | (ValueType::Option(x), ValueType::Option(y)) => {
                a = *x;
                b = *y;
            }
            (ValueType::Result(a_ok, a_err), ValueType::Result(b_ok, b_err)) => {
                if !same_type(*a_ok, *b_ok, depth + 1, true, work) {
                    return false;
                }
                a = *a_err;
                b = *b_err;
            }
            (ValueType::Array(x, na), ValueType::Array(y, nb)) if na == nb => {
                a = *x;
                b = *y;
            }
            _ => return false,
        }
        depth += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::idl_metadata::NamedValue;

    #[test]
    #[should_panic(expected = "saved schema exceeds type work limit")]
    fn structural_result_charges_repeated_payload_occurrences() {
        static PAYLOAD: ValueType = ValueType::Unit;
        let mut definitions = Definitions::new();
        definitions.type_visits = 2;
        definitions.visit_type(ValueType::Result(&PAYLOAD, &PAYLOAD), 1, false);
    }

    #[test]
    fn unary_types_do_not_spend_the_branching_work_allowance() {
        static PAYLOAD: ValueType = ValueType::Scalar(ScalarType::U32);
        let mut definitions = Definitions::new();
        definitions.type_visits = 0;
        definitions.visit_type(ValueType::Option(&PAYLOAD), 1, false);
        let mut work = 0;
        assert!(same_type(ValueType::Option(&PAYLOAD), ValueType::Option(&PAYLOAD), 1, false, &mut work));
    }

    const PARENT: NcGuid = nominal_guid("test.Parent");
    const CHILD: NcGuid = nominal_guid("test.Child");

    const fn declaration(id: NcGuid, signature: &'static [u8; 32], fields: &'static [FieldMetadata]) -> TypeMetadata {
        TypeMetadata {
            id,
            abi_signature: signature,
            qualified_name: "",
            rust_type: "",
            shape: TypeShape::Struct(fields),
            inline_schema: None,
        }
    }

    const fn named(descriptor: &'static TypeMetadata) -> ValueType {
        // SAFETY: these fixtures model each generated supplier with an
        // independent signature for its complete definition graph.
        ValueType::Named(unsafe { NamedValue::__generated(descriptor.id, descriptor.abi_signature, descriptor) })
    }

    #[test]
    fn saved_schema_matches_independent_guid_vector() {
        const ROOT: ClassSchema = ClassSchema::record(
            "example.Gain",
            &[FieldMetadata {
                name: "gain",
                ty: ValueType::Scalar(ScalarType::U16),
            }],
        );
        static SCHEMA: [u8; schema_len(ROOT)] = encode_schema(ROOT);
        const ID: TypeId = saved_type_id(ROOT.nominal, &SCHEMA);
        assert_eq!(ROOT.nominal, "08633bb3-438a-551f-88e6-1c122534b12c".parse().unwrap());
        assert_eq!(
            __nc_abi_digest(&SCHEMA),
            [
                0x84, 0x0a, 0x28, 0xdd, 0x7f, 0x03, 0xb2, 0x31, 0x2a, 0xc5, 0x56, 0xac, 0x91, 0x03, 0xce, 0x96, 0x4a, 0xee, 0xff, 0xbc, 0x54, 0x2b, 0xc4, 0xf2,
                0x31, 0xde, 0x6d, 0xb1, 0x6a, 0x47, 0xfb, 0x29
            ],
        );
        assert_eq!(ID.guid, "a349b056-6571-58ba-bdb2-4e156142b33e".parse().unwrap());
    }

    #[test]
    #[should_panic(expected = "conflicting saved value definitions for one nominal GUID")]
    fn equal_parent_fields_still_require_agreement_on_their_child() {
        static FIRST_CHILD: TypeMetadata = declaration(
            CHILD,
            &[1; 32],
            &[FieldMetadata {
                name: "value",
                ty: ValueType::Scalar(ScalarType::U16),
            }],
        );
        static SECOND_CHILD: TypeMetadata = declaration(
            CHILD,
            &[2; 32],
            &[FieldMetadata {
                name: "value",
                ty: ValueType::Scalar(ScalarType::U32),
            }],
        );
        static FIRST_PARENT: TypeMetadata = declaration(PARENT, &[3; 32], &[FieldMetadata { name: "child", ty: named(&FIRST_CHILD) }]);
        static SECOND_PARENT: TypeMetadata = declaration(PARENT, &[4; 32], &[FieldMetadata { name: "child", ty: named(&SECOND_CHILD) }]);
        static FIELDS: [FieldMetadata; 2] = [
            FieldMetadata { name: "first", ty: named(&FIRST_PARENT) },
            FieldMetadata {
                name: "second",
                ty: named(&SECOND_PARENT),
            },
        ];
        let _ = schema_len(ClassSchema::record("test.Root", &FIELDS));
    }

    #[test]
    fn agreeing_suppliers_share_the_canonical_definition_budget() {
        const fn supplier(signature: &'static [u8; 32]) -> [TypeMetadata; 129] {
            let mut result = [declaration(NcGuid::nil(), signature, &[]); 129];
            let mut index = 0;
            while index < result.len() {
                result[index].id = NcGuid::from_fields(index as u32 + 1, 0, 0, [0; 8]);
                index += 1;
            }
            result
        }

        static FIRST: [TypeMetadata; 129] = supplier(&[1; 32]);
        static SECOND: [TypeMetadata; 129] = supplier(&[2; 32]);
        let mut definitions = Definitions::new();
        for definition in FIRST.iter().chain(&SECOND) {
            definitions.include(Source::Idl(definition));
        }
        assert_eq!(definitions.sources_len, 258);
        assert_eq!(definitions.output_len, 129);
    }
}
