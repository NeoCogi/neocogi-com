//! Static descriptions of generated IDL interfaces and value types.
//!
//! The compiler attaches `IDL_INTERFACE` to an interface's generated ABI marker
//! and `IDL_TYPE` to a generated record or enum. These constants describe method
//! names, receiver access, argument/result ownership and reachable value fields.
//! Tools can read that information without depending on the IDL compiler.
//!
//! Records and their references stay inside the binary that defines them. A
//! domain may copy their contents into its own transport format; these Rust
//! structs are not a cross-library ABI. Physical descriptors and signatures
//! remain responsible for COM call compatibility. This module stores no global
//! runtime registry. Each generated module supplies its own names and callable
//! identities, and application policy belongs to the consumer.
//!
//! Local names and complete signatures use Rust static borrows, rather than raw
//! physical descriptor pointers. Safe record construction therefore establishes
//! readable backing storage; consumers still validate domain semantics. Both
//! local facts and physical ABI descriptions come from the same resolved IDL.

use crate::{NcAbiReceiver, NcGuid};
pub use neocogi_com::ScalarType;

/// Structural field expression; named edges refer to the finite definition table.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ValueType {
    /// Empty value.
    Unit,
    /// Built-in scalar, including its exact integer or float width.
    Scalar(ScalarType),
    /// Owned UTF-8 text.
    Text,
    /// Canonical identity of another value definition.
    Named(NcGuid),
    /// Canonical identity of an explicitly retained COM capability.
    Object(NcGuid),
    /// Canonical interface identity of shared weak bookkeeping, without a value owner.
    WeakObject(NcGuid),
    /// Exclusive ownership of an object implementing this interface.
    BoxedObject(NcGuid),
    /// Explicitly indirect owned sequence.
    Sequence(&'static ValueType),
    /// Inline fixed-size array.
    Array(&'static ValueType, u32),
}

/// One declared field paired with its resolved structural type.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FieldMetadata {
    /// Field identifier, or the zero-based tuple position as decimal text.
    pub name: &'static str,
    /// Structural type expression; named edges use resolved declaration GUIDs.
    pub ty: ValueType,
}

/// One case of a tagged IDL enum.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VariantMetadata {
    /// Declared case identifier.
    pub name: &'static str,
    /// Exact declared integer discriminant used to select the payload.
    pub tag: i64,
    /// Ordered tuple or named case fields; an empty slice denotes a unit case.
    pub fields: &'static [FieldMetadata],
}

/// One declared bit flag or alias with its exact integer value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FlagMetadata {
    /// Source-level flag identifier.
    pub name: &'static str,
    /// Explicit nonnegative raw bit pattern.
    pub value: u64,
}

/// Authored aggregate shape, separate from physical ABI layout.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TypeShape {
    /// A named record with fields in declaration order.
    Struct(&'static [FieldMetadata]),
    /// A tagged sum with cases in declaration order.
    Enum(&'static [VariantMetadata]),
    /// A transparent set of named integer flags and aliases.
    BitEnum(&'static [FlagMetadata]),
}

/// A generated IDL aggregate and its public Rust payload location.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TypeMetadata {
    /// Resolved nominal identity of the declaration or closed specialization.
    pub id: NcGuid,
    /// Exact declaration signature used by the generated value.
    pub abi_signature: &'static [u8; 32],
    /// Exact logical module and declaration name.
    pub qualified_name: &'static str,
    /// Public Rust path for tools that generate typed consumers.
    /// Readers apply [`crate::validate_rust_path`]; this spelling does not enter
    /// logical identity or establish that the reader can resolve the type.
    pub rust_type: &'static str,
    /// Complete source-level struct, enum, or bit-enum shape.
    pub shape: TypeShape,
}

/// Source-level ownership and borrowing of one method argument or success result.
/// Value graphs describe repeatable data; call-only transfers remain explicit here.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MethodType {
    /// Repeatable by-value data or a retained shared/weak capability.
    Value(ValueType),
    /// One exclusive interface owner transferred through the call.
    ExclusiveObject(NcGuid),
    /// Call-scoped borrow from a strong shared owner.
    SharedOwnerBorrow(NcGuid),
    /// Call-scoped borrow from a weak owner, including an expired value.
    WeakOwnerBorrow(NcGuid),
    /// Call-scoped read-only borrow from the sole boxed owner.
    BoxedOwnerBorrow(NcGuid),
    /// Call-scoped view of a named value, identified by its declaration GUID.
    BorrowedValue(NcGuid),
    /// Call-scoped UTF-8 text.
    BorrowedText,
    /// Required read-only interface borrow in an input slot.
    BorrowedInterface(NcGuid),
    /// Optional read-only interface borrow in an input slot.
    OptionalBorrowedInterface(NcGuid),
    /// Live interface borrow permitting mutable dispatch in an input slot.
    MutableBorrowedInterface(NcGuid),
    /// Optional mutable interface borrow in an input slot.
    OptionalMutableBorrowedInterface(NcGuid),
    /// Shared target borrow tied to the receiver borrow.
    BorrowedInterfaceResult(NcGuid),
    /// Optional shared target borrow tied to the receiver borrow.
    OptionalBorrowedInterfaceResult(NcGuid),
    /// Exclusive target borrow tied to the receiver borrow.
    MutableBorrowedInterfaceResult(NcGuid),
    /// Optional exclusive target borrow tied to the receiver borrow.
    OptionalMutableBorrowedInterfaceResult(NcGuid),
    /// Optional transfer of one shared owner with two-null absence.
    OptionalOwnedInterface(NcGuid),
    /// Optional read-only interface borrow delivered through a synchronous callback.
    ScopedBorrowedInterface(NcGuid),
    /// Optional exclusive target borrow delivered through a synchronous callback.
    ScopedMutableBorrowedInterface(NcGuid),
    /// Read-only caller-provided element sequence.
    InputBuffer(ValueType),
    /// Caller-provided storage initialized through checked output completion.
    OutputBuffer(ValueType),
}

/// One named method parameter with its source-level call ownership.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ParameterMetadata {
    /// Authored parameter identifier, excluding the receiver.
    pub name: &'static str,
    /// Semantic argument shape independent of its physical pointer/count slots.
    pub ty: MethodType,
}

/// Whether a generated Rust return exposes the native call status.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReturnProjection {
    /// The Rust method returns its success value or the checked error.
    Fallible,
    /// The Rust method projects directly to the declared unit or optional value.
    Direct,
}

/// Ordinary method introspection, including inherited methods once per interface identity.
/// This describes callable contracts without assigning application event semantics.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MethodMetadata {
    /// Authored method identifier.
    pub name: &'static str,
    /// Shared or exclusive access required to call the implementation.
    pub receiver: NcAbiReceiver,
    /// Ordered logical parameters, excluding the receiver.
    pub parameters: &'static [ParameterMetadata],
    /// Successful return shape; failures use the ordinary COM status protocol.
    pub returns: MethodType,
    /// Authored Rust return shape, independent of native passing.
    pub return_projection: ReturnProjection,
}

/// Exact local interface identity with required, immutable static signature bytes.
///
/// Equality compares the IID and all digest bytes by value, independently of
/// backing addresses. This Rust record is not a physical ABI descriptor or proof
/// that handwritten metadata agrees with an implementation. Physical call negotiation
/// continues to use the generated COM contract.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InterfaceIdentity {
    /// Canonical interface identifier from the resolved declaration.
    pub iid: NcGuid,
    /// Complete SHA-256 contract digest; absence cannot be represented here.
    pub abi_signature: &'static [u8; 32],
}

/// Names and exact interface identities reachable in one generated module.
///
/// Value GUIDs and IIDs have separate namespaces. Each slice contains one
/// entry per GUID and is sorted by its canonical UUID bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MetadataNames {
    /// Named value declarations and their canonical display names.
    pub values: &'static [(NcGuid, &'static str)],
    /// Referenced callable contracts and their canonical display names.
    pub interfaces: &'static [(InterfaceIdentity, &'static str)],
}

impl MetadataNames {
    /// Finds the name for a value declaration GUID in this module's metadata.
    pub fn value_name(&self, id: NcGuid) -> Option<&'static str> {
        let index = self.values.binary_search_by_key(&id.to_uuid_bytes(), |(id, _)| id.to_uuid_bytes()).ok()?;
        Some(self.values[index].1)
    }

    /// Finds the exact interface identity and name for an IID in this module's metadata.
    pub fn interface(&self, iid: NcGuid) -> Option<(InterfaceIdentity, &'static str)> {
        let index = self
            .interfaces
            .binary_search_by_key(&iid.to_uuid_bytes(), |(identity, _)| identity.iid.to_uuid_bytes())
            .ok()?;
        Some(self.interfaces[index])
    }
}

/// One callable interface, inherited methods and reachable value definitions.
///
/// Static Rust references retain their backing lifetime through safe construction.
/// Public records may still describe semantically inconsistent interfaces; domain
/// readers validate those relationships without following raw ABI pointers.
#[derive(Clone, Copy)]
pub struct InterfaceMetadata {
    /// Exact dotted IDL name, borrowed directly from static Rust text.
    pub qualified_name: &'static str,
    /// Required interface IID and complete signature from the resolved declaration.
    pub identity: InterfaceIdentity,
    /// This projection first, then distinct required bases/siblings in query order.
    /// Shared ancestors appear once; the implicit IUnknown object projection is
    /// separate from interface ancestry and is not added here.
    pub chain: &'static [InterfaceIdentity],
    /// Public Rust path of the generated concrete projection.
    /// Uses the same [`crate::validate_rust_path`] contract as value bindings.
    pub rust_abi: &'static str,
    /// Base-first method descriptions, with shared ancestors included once.
    pub methods: &'static [MethodMetadata],
    /// Finite definitions reachable from this interface chain and method types.
    pub values: &'static [TypeMetadata],
    /// Names of declarations referenced by metadata in this output module.
    pub names: &'static MetadataNames,
}

impl InterfaceMetadata {
    /// Finds the bound value definition selected for this interface's methods.
    pub fn value(&self, id: NcGuid) -> Option<&'static TypeMetadata> {
        self.values.iter().find(|value| value.id == id)
    }
}
