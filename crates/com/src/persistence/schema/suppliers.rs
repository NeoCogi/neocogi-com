//! Cross-checks the unsigned portion of a generated Rust class before dispatch.
//! A second declaration of the same name can agree on all direct fields yet
//! disagree about a nested declaration. Only NCIDL signs the entire closure.

use super::{MAX_SCHEMA_BYTES, MAX_SCHEMA_SUPPLIERS, MAX_SCHEMA_TYPE_DEPTH, Source, TypeShape, ValueType, normalize, same_shape};
use crate::{NC_E_INVALID_ARG, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE, NcStatus, __alloc::vec::Vec, idl_metadata::FieldMetadata};

/// A compile-time guard avoids allocation for classes using only SDK and NCIDL
/// values. NCIDL declarations never depend on application Rust declarations.
#[doc(hidden)]
pub const fn has_rust_values(fields: &[FieldMetadata]) -> bool {
    /// Only follow inline wrappers. Nominal links break all recursive cycles.
    const fn contains(ty: ValueType) -> bool {
        match ty {
            ValueType::RustNamed(_) => true,
            ValueType::Array(t, _) | ValueType::Sequence(t) | ValueType::Option(t) => contains(*t),
            ValueType::Result(ok, err) => contains(*ok) || contains(*err),
            _ => false,
        }
    }
    let mut index = 0;
    while index < fields.len() {
        if contains(fields[index].ty) {
            return true;
        }
        index += 1;
    }
    false
}

/// Walks all distinct supplier statics once, including those merged during
/// constant evaluation. Checking each against the first declaration with that
/// ID establishes agreement with the canonical declaration chosen at compile time.
#[doc(hidden)]
pub fn check_suppliers(fields: &[FieldMetadata]) -> Result<(), NcStatus> {
    #[cfg(all(test, feature = "std", feature = "macros"))]
    super::SUPPLIER_CHECKS.set(super::SUPPLIER_CHECKS.get() + 1);
    let mut queue = Suppliers {
        sources: Vec::new(),
        work: MAX_SCHEMA_BYTES,
    };
    queue.fields(fields)?;
    let mut next = 0;
    while next < queue.sources.len() {
        let shape = queue.sources[next].shape();
        next += 1;
        match shape {
            TypeShape::Struct(fields) => queue.fields(fields)?,
            TypeShape::Enum(variants) => {
                for variant in variants {
                    queue.fields(variant.fields)?;
                }
            }
            TypeShape::NumericEnum { .. } | TypeShape::BitEnum { .. } => {}
        }
    }
    Ok(())
}

/// A bounded queue shared by all field types in one generated class call.
struct Suppliers {
    /// Each entry represents a distinct static (Rust) or signed closure (IDL).
    sources: Vec<Source>,
    /// Remaining budget for inline type expansion and branching comparisons.
    work: usize,
}

impl Suppliers {
    /// Queue each named dependency from this record or variant.
    fn fields(&mut self, fields: &[FieldMetadata]) -> Result<(), NcStatus> {
        for field in fields {
            self.visit(field.ty, 1)?;
        }
        Ok(())
    }

    /// Bound expanded inline types even for an alternate supplying declaration.
    fn visit(&mut self, mut ty: ValueType, mut depth: usize) -> Result<(), NcStatus> {
        while depth <= MAX_SCHEMA_TYPE_DEPTH {
            self.work = self.work.checked_sub(1).ok_or(NC_E_OUT_OF_RANGE)?;
            match normalize(ty) {
                ValueType::RustNamed(link) => return self.include(Source::Rust(link)),
                ValueType::Named(link) => return self.include(Source::Idl(link.definition().ok_or(NC_E_INVALID_ARG)?)),
                ValueType::Array(t, _) | ValueType::Sequence(t) | ValueType::Option(t) => ty = *t,
                ValueType::Result(ok, err) => {
                    self.visit(*ok, depth + 1)?;
                    ty = *err;
                }
                _ => return Ok(()),
            }
            depth += 1;
        }
        Err(NC_E_OUT_OF_RANGE)
    }

    /// Pointer equality is used only for repeated visits to one Rust static.
    /// It does not contribute to identity or cross the binary boundary.
    fn include(&mut self, source: Source) -> Result<(), NcStatus> {
        let mut canonical = None;
        for &previous in &self.sources {
            if previous.id() != source.id() {
                continue;
            }
            let seen = match (previous, source) {
                (Source::Rust(a), Source::Rust(b)) => core::ptr::eq(a.definition(), b.definition()),
                _ => previous.same_supplier(source),
            };
            if seen {
                return Ok(());
            }
            canonical.get_or_insert(previous);
        }
        if let Some(previous) = canonical {
            if !same_shape(previous.shape(), source.shape(), &mut self.work) {
                return Err(NC_E_INVALID_ARG);
            }
        }
        if self.sources.len() == MAX_SCHEMA_SUPPLIERS {
            return Err(NC_E_OUT_OF_RANGE);
        }
        self.sources.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        self.sources.push(source);
        Ok(())
    }
}
