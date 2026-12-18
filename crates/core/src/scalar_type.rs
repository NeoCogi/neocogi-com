//! Built-in scalar types in NCIDL source and local metadata.

/// A built-in value type classified as a scalar by NCIDL.
///
/// The canonical spelling contributes to IDL signatures and specialization IDs.
/// The Rust discriminant has no native ABI or file-format meaning.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScalarType {
    /// Boolean.
    Bool,
    /// Signed 8-bit integer.
    I8,
    /// Signed 16-bit integer.
    I16,
    /// Signed 32-bit integer.
    I32,
    /// Signed 64-bit integer.
    I64,
    /// Unsigned 8-bit integer.
    U8,
    /// Unsigned 16-bit integer.
    U16,
    /// Unsigned 32-bit integer.
    U32,
    /// Unsigned 64-bit integer.
    U64,
    /// IEEE-754 binary32.
    F32,
    /// IEEE-754 binary64.
    F64,
    /// A GUID with the SDK's built-in representation.
    Guid,
    /// A COM status with the SDK's built-in representation.
    Status,
}

impl ScalarType {
    /// Recognizes an exact, case-sensitive built-in NCIDL scalar name.
    pub fn from_name(name: &str) -> Option<Self> {
        [
            Self::Bool,
            Self::I8,
            Self::I16,
            Self::I32,
            Self::I64,
            Self::U8,
            Self::U16,
            Self::U32,
            Self::U64,
            Self::F32,
            Self::F64,
            Self::Guid,
            Self::Status,
        ]
        .into_iter()
        .find(|scalar| scalar.as_str() == name)
    }

    /// Returns the canonical NCIDL source spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Bool => "bool",
            Self::I8 => "i8",
            Self::I16 => "i16",
            Self::I32 => "i32",
            Self::I64 => "i64",
            Self::U8 => "u8",
            Self::U16 => "u16",
            Self::U32 => "u32",
            Self::U64 => "u64",
            Self::F32 => "f32",
            Self::F64 => "f64",
            Self::Guid => "Guid",
            Self::Status => "Status",
        }
    }
}
