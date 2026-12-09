//! Admission of immutable class schemas supplied by a native constructor.

use super::{DOMAIN, MAX_SCHEMA_BYTES, MAX_SCHEMA_DEFINITIONS, MAX_SCHEMA_TYPE_DEPTH, saved_type_id};
use crate::__alloc::vec::Vec;
use crate::{NC_E_INVALID_ARG, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE, NC_GUID_NIL, NcGuid, NcStatus, TypeId};

/// A borrowed canonical schema whose types were verified before registration.
#[derive(Clone, Copy)]
pub struct RegisteredSchema<'a> {
    bytes: &'a [u8],
    nominal: NcGuid,
}

/// An exact interface named by a shared or boxed field descriptor.
#[derive(Clone, Copy)]
pub struct OwningField<'a> {
    /// Required interface IID.
    pub iid: NcGuid,
    /// Full signature of the declared interface, borrowed from the schema.
    pub signature: &'a [u8; 32],
    /// The field owns a boxed object when true and a shared object otherwise.
    pub boxed: bool,
}

/// A named value used by schema validation, or an owner used by the host type walk.
enum Reference<'a> {
    Named(NcGuid),
    Owner(OwningField<'a>),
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
            cursor.shape(true, |_| Ok(()))?;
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

    /// Returns the exact admitted bytes retained by the provider.
    pub fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    /// Returns the first definition's stable nominal class GUID.
    pub fn nominal(&self) -> NcGuid {
        self.nominal
    }

    /// Visits the owning field types in every checked definition, including the root.
    /// Weak references name an interface but do not add objects to the type closure.
    pub fn owning_fields(&self, mut visit: impl FnMut(OwningField<'a>) -> Result<(), NcStatus>) -> Result<(), NcStatus> {
        let mut cursor = Cursor { next: self.bytes };
        cursor.take(DOMAIN.len())?;
        let definitions = cursor.count()?;
        for _ in 0..definitions {
            cursor.guid()?;
            cursor.shape(false, |reference| match reference {
                Reference::Named(_) => Ok(()),
                Reference::Owner(field) => visit(field),
            })?;
        }
        Ok(())
    }
}

/// One table entry and the independently bounded slice of its encoded shape.
#[derive(Clone, Copy)]
struct Definition<'a> {
    id: NcGuid,
    shape: &'a [u8],
}

/// Replays reachable descriptions once from the root with bounded storage.
fn check_reachability(definitions: &[Definition<'_>]) -> Result<(), NcStatus> {
    let mut pending = [0usize; MAX_SCHEMA_DEFINITIONS + 1];
    let mut found = [false; MAX_SCHEMA_DEFINITIONS + 1];
    found[0] = true;
    let mut tail = 1;
    let mut head = 0;
    while head < tail {
        let mut cursor = Cursor { next: definitions[pending[head]].shape };
        cursor.shape(false, |reference| {
            let Reference::Named(id) = reference else {
                return Ok(());
            };
            let target = definitions[1..]
                .binary_search_by_key(&id.to_uuid_bytes(), |definition| definition.id.to_uuid_bytes())
                .map_err(|_| NC_E_INVALID_ARG)?
                + 1;
            if !found[target] {
                found[target] = true;
                pending[tail] = target;
                tail += 1;
            }
            Ok(())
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

    /// Validates one aggregate and invokes the visitor for each nominal field.
    fn shape(&mut self, check_names: bool, mut visit: impl FnMut(Reference<'a>) -> Result<(), NcStatus>) -> Result<(), NcStatus> {
        let mut names = Names::new(check_names);
        match self.tag()? {
            0x01 => self.fields(true, check_names, &mut visit)?,
            variant @ (0x02 | 0x04) => {
                let width = self.tag()?;
                let signed = self.tag()?;
                if !matches!(width, 8 | 16 | 32 | 64) || signed > 1 || (variant == 0x04 && signed != 0) {
                    return Err(NC_E_INVALID_ARG);
                }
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
            }
            0x03 => {
                let count = self.count()?;
                for index in 0..count {
                    if self.count()? != index {
                        return Err(NC_E_INVALID_ARG);
                    }
                    names.add(self.name()?)?;
                    match self.tag()? {
                        0 => {}
                        1 => self.fields(false, check_names, &mut visit)?,
                        2 => self.fields(true, check_names, &mut visit)?,
                        _ => return Err(NC_E_INVALID_ARG),
                    }
                }
            }
            _ => return Err(NC_E_INVALID_ARG),
        }
        names.finish()
    }

    /// Checks all declared field positions of a record or tuple payload.
    fn fields(&mut self, has_names: bool, check_names: bool, visit: &mut impl FnMut(Reference<'a>) -> Result<(), NcStatus>) -> Result<(), NcStatus> {
        let mut names = Names::new(check_names);
        let count = self.count()?;
        for _ in 0..count {
            if has_names {
                names.add(self.name()?)?;
            }
            self.field_type(visit)?;
        }
        names.finish()
    }

    /// Peels inline wrappers without recursion. Nominal references end the
    /// descriptor and are later checked against the complete sorted table.
    fn field_type(&mut self, visit: &mut impl FnMut(Reference<'a>) -> Result<(), NcStatus>) -> Result<(), NcStatus> {
        for _ in 0..MAX_SCHEMA_TYPE_DEPTH {
            match self.tag()? {
                0x10 | 0x12 => return Ok(()),
                0x11 if self.tag()? <= 0x0c => return Ok(()),
                0x13 => return visit(Reference::Named(self.guid()?)),
                0x14 | 0x19 => {}
                0x15 => {
                    self.count()?;
                }
                tag @ 0x16..=0x18 => {
                    let iid = self.guid()?;
                    if iid == NC_GUID_NIL {
                        return Err(NC_E_INVALID_ARG);
                    }
                    let signature = self.take(32)?.try_into().expect("checked width");
                    return if tag == 0x17 {
                        Ok(())
                    } else {
                        visit(Reference::Owner(OwningField { iid, signature, boxed: tag == 0x18 }))
                    };
                }
                _ => return Err(NC_E_INVALID_ARG),
            }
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
        standard_option: false,
    };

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
            standard_option: false,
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
            standard_option: false,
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
