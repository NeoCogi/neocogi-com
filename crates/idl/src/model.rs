//! Owned syntax model shared by generation, build integration, and tools.

use neocogi_com::{NcAbiThreadingMode, NcGuid};

use crate::SourceSpan;

/// One explicit dependency on another logical IDL module.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExternalModule {
    /// Complete `extern` declaration used for dependency diagnostics.
    pub span: SourceSpan,
    /// Canonical dotted name of the required module.
    pub module: String,
}

/// One imported declaration and its exact authored source origin.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Import {
    /// Imported identifier used for diagnostics and generated re-export provenance.
    pub span: SourceSpan,
    /// Dotted name of the module that owns the imported declarations.
    pub module: String,
    /// Exact declaration name imported from the module.
    pub name: String,
}

/// One source declaration together with its stable identity inputs.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Declaration {
    /// Declared identifier used for duplicate and identity diagnostics.
    pub span: SourceSpan,
    /// Documentation lines without Rust comment markers.
    pub docs: Vec<String>,
    /// Identifier exactly as declared in source.
    pub name: String,
    /// Authored UUID override; absence derives identity from the qualified name.
    /// Closed specializations store their template/argument-derived UUID here.
    pub explicit_id: Option<NcGuid>,
    /// Ordered parameters of a struct, enum, or interface template; empty after specialization.
    pub parameters: Vec<String>,
    /// Canonical origin of an instantiated declaration template, when applicable.
    pub specialization: Option<Specialization>,
    /// Declaration-specific ABI contents.
    pub kind: DeclarationKind,
}

/// Supported top-level declaration categories.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DeclarationKind {
    /// A copied record with named fields.
    Struct(Struct),
    /// A tagged or integer enumeration.
    Enum(Enum),
    /// A transparent integer set of named bit flags.
    BitEnum(BitEnum),
    /// A reusable COM interface contract.
    Interface(Interface),
}

/// An ABI bit set whose declared constants describe every accepted bit.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BitEnum {
    /// Fixed unsigned integer representation selected after the declaration name.
    pub repr: EnumRepr,
    /// Named flags and aliases in normative declaration order.
    pub flags: Vec<BitFlag>,
}

/// One named constant in a bit-enum declaration.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BitFlag {
    /// Declared flag identifier used for duplicate-value diagnostics.
    pub span: SourceSpan,
    /// Documentation lines without comment markers.
    pub docs: Vec<String>,
    /// SCREAMING_SNAKE_CASE flag identifier exactly as declared.
    pub name: String,
    /// Explicit nonnegative raw bit pattern.
    pub value: u64,
}

/// Persistent record shape; ordinary values acquire both codecs automatically.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PersistencePolicy {
    /// Named fields are all required; codec availability follows the complete value graph.
    #[default]
    Automatic,
    /// Named-record decoding starts from a host-authored Default implementation.
    Default,
}
impl PersistencePolicy {
    /// Explicit trailing defaults require codecs for every reachable field.
    pub fn required(self) -> bool {
        !matches!(self, Self::Automatic)
    }
}

/// An ABI record declaration.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Struct {
    /// Named fields in normative ABI order.
    pub fields: Vec<Field>,
    /// Symmetric persistent format policy, separate from live COM transport.
    pub persistence: PersistencePolicy,
}

/// One named field in a struct or named enum payload.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Field {
    /// Declared field identifier and type used for layout diagnostics.
    pub span: SourceSpan,
    /// Documentation lines without comment markers.
    pub docs: Vec<String>,
    /// Field identifier exactly as declared.
    pub name: String,
    /// Parsed ABI type expression.
    pub ty: IdlType,
}

/// Fixed integer representation selected by an enum's optional type suffix.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EnumRepr {
    /// Unsigned eight-bit discriminant.
    U8,
    /// Unsigned sixteen-bit discriminant.
    U16,
    /// Unsigned thirty-two-bit discriminant and default when no suffix appears.
    U32,
    /// Signed eight-bit discriminant.
    I8,
    /// Signed sixteen-bit discriminant.
    I16,
    /// Signed thirty-two-bit discriminant.
    I32,
}

/// An ABI enum declaration.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Enum {
    /// Fixed discriminant representation selected by the suffix or default.
    pub repr: EnumRepr,
    /// Whether unit variants form the exact zero-based contiguous range.
    pub dense: bool,
    /// Optional canonical text generated for each dense unit variant.
    pub names: Option<EnumNames>,
    /// Variants in normative ABI order.
    pub variants: Vec<EnumVariant>,
}

impl Enum {
    /// Classifies authored shape before specialization or native Rust layout.
    /// Even an empty tuple/record payload is a tagged-sum case, never an integer constant.
    pub fn has_payload(&self) -> bool {
        self.variants.iter().any(|variant| !matches!(variant.fields, VariantFields::Unit))
    }
}

/// Canonical text policy requested for a dense unit enum.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EnumNames {
    /// Converts declared variant identifiers to lowercase snake case.
    SnakeCase,
}

/// One enum variant and its optional payload.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnumVariant {
    /// Declared variant identifier used for discriminant diagnostics.
    pub span: SourceSpan,
    /// Documentation lines without comment markers.
    pub docs: Vec<String>,
    /// Variant identifier exactly as declared.
    pub name: String,
    /// Optional explicit integer discriminant.
    pub discriminant: Option<i64>,
    /// Unit, tuple, or named variant payload.
    pub fields: VariantFields,
}

/// Payload shape for one enum variant.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum VariantFields {
    /// A variant with no payload.
    Unit,
    /// A positional payload in normative element order.
    Tuple(
        /// ABI types stored in the tuple payload.
        Vec<IdlType>,
    ),
    /// A payload with named fields.
    Named(
        /// Named ABI fields in normative layout order.
        Vec<Field>,
    ),
}

/// One callable contract, including factory roots.
/// The first required interface is the physical vtable base; later entries
/// are sibling projections guaranteed by QueryInterface on the same object.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Interface {
    /// Base followed by required sibling interfaces, in declared query order.
    pub bases: Vec<NamedType>,
    /// Ordinary methods in normative vtable order.
    pub methods: Vec<Method>,
    /// Minimum threading capability promised by every implementation.
    pub threading: Threading,
}

impl Interface {
    /// Reports whether a method declared here needs a whole-value writer.
    pub(crate) fn declares_mutable_receiver(&self) -> bool {
        self.methods.iter().any(|method| method.receiver == Receiver::Mutable)
    }
}

/// Threading capability promised by an interface.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Threading {
    /// The interface grants neither cross-thread transfer nor shared access.
    Local,
    /// The interface grants both cross-thread transfer and shared access.
    Shared,
    /// The interface grants cross-thread transfer of exclusive access.
    Send,
    /// The interface grants cross-thread use of shared access.
    Sync,
}

impl Threading {
    /// An interface must preserve each independent guarantee of a base.
    pub(crate) const fn supports(self, required: Self) -> bool {
        self.native_mode().supports(required.native_mode())
    }

    /// Selects the corresponding native capability for admission comparisons.
    const fn native_mode(self) -> NcAbiThreadingMode {
        match self {
            Self::Local => NcAbiThreadingMode::LocalOnly,
            Self::Shared => NcAbiThreadingMode::Shared,
            Self::Send => NcAbiThreadingMode::SendOnly,
            Self::Sync => NcAbiThreadingMode::SyncOnly,
        }
    }
}

/// One COM method declaration.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Method {
    /// Declared method signature used for callable diagnostics.
    pub span: SourceSpan,
    /// Documentation lines without comment markers.
    pub docs: Vec<String>,
    /// Method identifier exactly as declared.
    pub name: String,
    /// Shared or exclusive receiver contract.
    pub receiver: Receiver,
    /// Explicit parameters after the receiver.
    pub parameters: Vec<Parameter>,
    /// Successful value carried by the method's return.
    pub output: IdlType,
    /// An explicitly scoped callback result.
    pub(crate) scoped: bool,
    /// Native passing selected once for an admitted closed method result.
    pub(crate) return_passing: Option<ReturnPassing>,
}

/// Receiver capability for one COM method.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Receiver {
    /// A non-exclusive `&self` call.
    Shared,
    /// An exclusive `&mut self` call.
    Mutable,
}

/// One named method parameter.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Parameter {
    /// Declared parameter and type used for ownership diagnostics.
    pub span: SourceSpan,
    /// Parameter identifier exactly as declared.
    pub name: String,
    /// Parsed ABI type expression.
    pub ty: IdlType,
    /// Native passing selected once for this admitted closed input position.
    pub(crate) passing: Option<ParameterPassing>,
}

impl Parameter {
    /// Returns the resolved passing rule for a closed input.
    ///
    /// Parsed declarations and retained open templates have no passing rule.
    pub const fn passing(&self) -> Option<ParameterPassing> {
        self.passing
    }

    /// The source type selected for the native argument, including its ownership
    /// constructor. The optional pair admits the single payload type.
    pub(crate) fn call_type(&self) -> &IdlType {
        if self.uses_optional_pair() { self.ty.single_type_argument() } else { &self.ty }
    }

    /// Updates the selected type's bound references during specialization.
    pub(crate) fn call_type_mut(&mut self) -> &mut IdlType {
        if self.uses_optional_pair() { self.ty.single_type_argument_mut() } else { &mut self.ty }
    }

    fn uses_optional_pair(&self) -> bool {
        matches!(
            self.passing(),
            Some(ParameterPassing::SharedBorrow { optional: true } | ParameterPassing::MutableBorrow { optional: true })
        )
    }

    /// Resolves a borrowed or owned argument to the type carried by the slot.
    pub(crate) fn payload(&self) -> &IdlType {
        match self.passing() {
            Some(ParameterPassing::OwnerBorrow(_)) => self.call_type().call_payload().call_payload(),
            _ => self.call_type().call_payload(),
        }
    }
}

impl Method {
    /// Reports whether the source declares callback delivery with `#[scoped]`.
    pub const fn is_scoped(&self) -> bool {
        self.scoped
    }

    /// Returns the resolved success-passing rule independently of status projection.
    ///
    /// Parsed declarations and retained open templates have no passing rule.
    pub const fn return_passing(&self) -> Option<ReturnPassing> {
        self.return_passing
    }

    /// The source type selected for the native result. The optional pair
    /// admits the single payload type within the declared enum.
    pub(crate) fn call_result_type(&self) -> &IdlType {
        if self.uses_optional_pair() { self.output.single_type_argument() } else { &self.output }
    }

    /// Updates the selected result type's bound references during specialization.
    pub(crate) fn call_result_type_mut(&mut self) -> &mut IdlType {
        if self.uses_optional_pair() { self.output.single_type_argument_mut() } else { &mut self.output }
    }

    fn uses_optional_pair(&self) -> bool {
        matches!(
            self.return_passing(),
            Some(ReturnPassing::SharedOwner { optional: true }
                | ReturnPassing::BorrowedResult { optional: true, .. }
                | ReturnPassing::ScopedBorrow { .. })
        )
    }

    /// Resolves a borrowed or owned result to the type carried by the slot.
    pub(crate) fn return_payload(&self) -> &IdlType {
        self.call_result_type().call_payload()
    }
}

/// Bound direction and access of a single method input.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParameterPassing {
    /// A self-contained value supplied by copy.
    Copied,
    /// A checked, borrowed aggregate wire.
    BorrowedValue,
    /// A borrowed UTF-8 view with readable byte storage.
    BorrowedText,
    /// A readable element buffer.
    InputBuffer,
    /// A fresh writable element buffer.
    OutputBuffer,
    /// A shared interface borrow.
    SharedBorrow {
        /// Whether two null pointer words denote absence.
        optional: bool,
    },
    /// An exclusive borrow of the whole target for the call.
    MutableBorrow {
        /// Whether two null pointer words denote absence.
        optional: bool,
    },
    /// A required call-scoped borrow of an owning handle.
    OwnerBorrow(OwnerBorrowKind),
    /// An exclusive owner moved through a by-value raw interface pair.
    ConsumingBox,
}

/// Declared source authority for the lifetime of a required owning-handle borrow.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OwnerBorrowKind {
    /// A live Arc credit can provide shared access or retain another owner.
    Shared,
    /// A live weak credit retains the storage without promoting the value.
    Weak,
    /// A live box lends shared access to its sole-owned initialized value.
    Boxed,
}

impl OwnerBorrowKind {
    /// Names the lifetime-bound Rust capability emitted in provider traits.
    pub(crate) fn wrapper(self) -> &'static str {
        match self {
            Self::Shared => "SharedBorrow",
            Self::Weak => "WeakBorrow",
            Self::Boxed => "BoxBorrow",
        }
    }

    /// Names the corresponding type and signed native passing contract.
    pub(crate) fn descriptor(self) -> &'static str {
        match self {
            Self::Shared => "SharedOwnerBorrow",
            Self::Weak => "WeakOwnerBorrow",
            Self::Boxed => "BoxedOwnerBorrow",
        }
    }
}

/// Successful native method completion, independent of Rust status projection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReturnPassing {
    /// Native completion is status-only.
    Unit,
    /// A self-contained copied value out slot.
    Copied,
    /// One shared owner transferred as a two-word record.
    SharedOwner {
        /// Whether success can write a two-null owner record for absence.
        optional: bool,
    },
    /// One exclusive owner transferred in an ordinary out-pair.
    BoxOwner,
    /// One retained shared weak control token.
    SharedObserver,
    /// A borrowed out-pair lasting for the source receiver's borrow.
    BorrowedResult {
        /// The result grants whole-value exclusive access.
        mutable: bool,
        /// Whether two null pointer words denote absence.
        optional: bool,
    },
    /// An optional interface borrow delivered by a synchronous callback.
    ScopedBorrow {
        /// The callback receives exclusive access to the whole target.
        mutable: bool,
    },
}

/// One path naming an IDL declaration or built-in type.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NamedType {
    /// Exact path expression used for name-resolution diagnostics.
    pub span: SourceSpan,
    /// Path segments in source order without rewriting.
    pub segments: Vec<String>,
    /// Arguments to a declaration template, resolved before ordinary ABI validation.
    pub arguments: Vec<IdlType>,
    /// Semantic owner assigned once before specialization; source paths are not
    /// reinterpreted by hashing, ABI validation, metadata or Rust generation.
    pub(crate) binding: crate::binding::Binding,
}

impl NamedType {
    /// Moves a type without cloning its argument tree. The vacancy cannot escape
    /// a successful visitor or specialization operation.
    pub(crate) fn take(&mut self) -> Self {
        std::mem::replace(
            self,
            Self {
                span: SourceSpan::placeholder(),
                segments: Vec::new(),
                arguments: Vec::new(),
                binding: crate::binding::Binding::Unbound,
            },
        )
    }

    /// Whether binding selected the language's borrowed UTF-8 view intrinsic.
    pub(crate) fn is_str(&self) -> bool {
        matches!(self.binding, crate::binding::Binding::Intrinsic(crate::binding::Intrinsic::Str))
    }
    /// Returns the source-like `::`-separated spelling of this path.
    pub fn rust_path(&self) -> String {
        crate::type_display::authored_name(self)
    }
}

/// Source-level IDL type before physical C ABI lowering.
///
/// Named paths, owned containers and borrowed buffer forms remain logical source
/// constructs here. The core `AbiType` trait describes a separate emitted value
/// ABI contract and retains its name. Renaming this enum changes no IDL spelling,
/// canonical encoding, interface identity or generated C representation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum IdlType {
    /// The zero-sized successful result written as `()`.
    Unit,
    /// A built-in scalar such as `u32`, `Guid`, or `Status`.
    Scalar(crate::ScalarType),
    /// Owned UTF-8 text data; an owned COM string is explicitly `ComArc<INcStringAbi>`.
    String,
    /// A declaration referenced by a local, imported, or qualified path.
    Named(NamedType),
    /// An owned COM reference to a closed interface contract.
    /// Ownership is explicit; the referenced implementation is never stored inline.
    ComArc(Box<IdlType>),
    /// A shared weak reference, stored in a value or transferred as a method result.
    /// It retains control metadata only and must be promoted before interface calls.
    ComWeak(Box<IdlType>),
    /// One exclusive owner transferred by a factory or into a container.
    /// It cannot be copied into an ordinary struct or enum field.
    ComBox(Box<IdlType>),
    /// A shared borrow resolved according to its callable position.
    Borrowed(
        /// Borrowed referent type.
        Box<IdlType>,
    ),
    /// An authored mutable borrow that must close over an interface or output slice.
    BorrowedMut(
        /// Borrowed referent type.
        Box<IdlType>,
    ),
    /// An explicitly owned variable-length sequence; generated Rust stores a Vec.
    Vector(
        /// Recursively owned element type, never an implicit borrowed field.
        Box<IdlType>,
    ),
    /// An unsized sequence referent, valid through a call-scoped borrow only.
    UnsizedSlice(
        /// Element type before a borrow selects readable or writable passing.
        Box<IdlType>,
    ),
    /// A borrowed contiguous sequence.
    Slice(
        /// ABI-safe sequence element type.
        Box<IdlType>,
    ),
    /// A borrowed writable sequence filled synchronously by the callee.
    OutputSlice(
        /// ABI-safe sequence element type.
        Box<IdlType>,
    ),
    /// A fixed-size inline array.
    Array {
        /// ABI-safe array element type.
        element: Box<IdlType>,
        /// Compile-time array element count.
        len: u32,
    },
}

/// Origin of a closed declaration; generated Rust names never determine its COM identity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Specialization {
    /// Bound source template declaration with no arguments; spelling is diagnostic.
    pub template: NamedType,
    /// Bound, substituted argument types in template parameter order.
    pub arguments: Vec<IdlType>,
}

impl IdlType {
    /// The payload argument of a verified optional interface slot.
    fn single_type_argument(&self) -> &Self {
        let Self::Named(name) = self else { unreachable!("optional slot is a named application") };
        &name.arguments[0]
    }

    /// Mutable access to the same argument while selecting its closed declaration.
    fn single_type_argument_mut(&mut self) -> &mut Self {
        let Self::Named(name) = self else { unreachable!("optional slot is a named application") };
        &mut name.arguments[0]
    }

    /// Peels the unary constructors that carry an operand in callable positions.
    fn call_payload(&self) -> &Self {
        match self {
            Self::ComArc(child)
            | Self::ComWeak(child)
            | Self::ComBox(child)
            | Self::Borrowed(child)
            | Self::BorrowedMut(child)
            | Self::Slice(child)
            | Self::OutputSlice(child) => child,
            _ => self,
        }
    }

    /// Renders the complete authored structural spelling.
    pub fn source_name(&self) -> String {
        crate::type_display::authored_type(self)
    }
}
