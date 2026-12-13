//! Type-directed encoding and construction of individual persisted fields.

use super::{IPersistableAbi, ObjectReader, ObjectWriter, WeakSlot};
use crate::__alloc::{string::String, vec::Vec};
use crate::idl_metadata::{InterfaceIdentity, ScalarType, ValueType};
use crate::{ComArc, ComBox, ComInterface, IUnknown, NcGuid, NcStatus, __NcSupportedBy};
use core::cell::Cell;

/// Describes a typed field and its exact stream operations.
///
/// Generated classes and bound IDL values use this same implementation for
/// their schema fingerprint, serialization and decoding.
#[doc(hidden)]
pub trait PersistField: Sized {
    /// Resolved type of this field.
    const TYPE: ValueType;
    /// Writes exactly one value inside its caller's field or sequence element.
    fn write_field(&self, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus>;
    /// Reads exactly one value inside its caller's field or sequence element.
    fn read_field(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus>;
}

/// Selects the generated alternate representation for a value containing weak fields.
#[doc(hidden)]
pub trait __NcWeakField {
    /// Same NCIDL value with deferred-assignment slots in place of weak tokens.
    type Field: PersistField;
}

/// Uses the format's existing typed codec for primitive values.
macro_rules! primitive_fields {
    ($($ty:ty => $descriptor:expr),* $(,)?) => { $(
        impl PersistField for $ty {
            const TYPE: ValueType = $descriptor;

            fn write_field(&self, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
                writer.write_primitive(self)
            }

            fn read_field(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
                reader.read_primitive()
            }
        }
    )* };
}

primitive_fields!(
    () => ValueType::Unit,
    bool => ValueType::Scalar(ScalarType::Bool),
    i8 => ValueType::Scalar(ScalarType::I8),
    i16 => ValueType::Scalar(ScalarType::I16),
    i32 => ValueType::Scalar(ScalarType::I32),
    i64 => ValueType::Scalar(ScalarType::I64),
    u8 => ValueType::Scalar(ScalarType::U8),
    u16 => ValueType::Scalar(ScalarType::U16),
    u32 => ValueType::Scalar(ScalarType::U32),
    u64 => ValueType::Scalar(ScalarType::U64),
    f32 => ValueType::Scalar(ScalarType::F32),
    f64 => ValueType::Scalar(ScalarType::F64),
    NcGuid => ValueType::Scalar(ScalarType::Guid),
    NcStatus => ValueType::Scalar(ScalarType::Status),
    String => ValueType::Text,
);

impl<T: PersistField> PersistField for Option<T> {
    const TYPE: ValueType = ValueType::Option(&T::TYPE);

    fn write_field(&self, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
        match self {
            None => writer.variant(0, "None", false, |_| Ok(())),
            Some(value) => writer.variant(1, "Some", true, |writer| value.write_field(writer)),
        }
    }

    fn read_field(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        if reader.variant(&[("None", false), ("Some", true)])? == 0 {
            Ok(None)
        } else {
            reader.with_value(T::read_field).map(Some)
        }
    }
}

impl<T: PersistField, E: PersistField> PersistField for Result<T, E> {
    const TYPE: ValueType = ValueType::Result(&T::TYPE, &E::TYPE);

    fn write_field(&self, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
        match self {
            Ok(value) => writer.variant(0, "Ok", true, |writer| value.write_field(writer)),
            Err(error) => writer.variant(1, "Err", true, |writer| error.write_field(writer)),
        }
    }

    fn read_field(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        match reader.variant(&[("Ok", true), ("Err", true)])? {
            0 => reader.with_value(T::read_field).map(Ok),
            1 => reader.with_value(E::read_field).map(Err),
            _ => Err(crate::NC_E_INVALID_TAG),
        }
    }
}

impl<T: PersistField> PersistField for Vec<T> {
    const TYPE: ValueType = ValueType::Sequence(&T::TYPE);

    fn write_field(&self, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
        write_sequence(self, writer)
    }

    fn read_field(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        reader.read_vec(T::read_field)
    }
}

impl<T: PersistField, const N: usize> PersistField for [T; N] {
    const TYPE: ValueType = {
        assert!(N <= u32::MAX as usize, "persisted array length exceeds u32");
        ValueType::Array(&T::TYPE, N as u32)
    };

    fn write_field(&self, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
        write_sequence(self, writer)
    }

    fn read_field(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        reader.read_array(T::read_field)
    }
}

impl<T: Copy + PersistField> PersistField for Cell<T> {
    const TYPE: ValueType = T::TYPE;

    fn write_field(&self, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
        self.get().write_field(writer)
    }

    fn read_field(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        T::read_field(reader).map(Self::new)
    }
}

/// Writes each element once using the exact sequence count.
fn write_sequence<T: PersistField>(values: &[T], writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
    writer.sequence(values.len(), |writer| {
        for value in values {
            writer.element(|writer| value.write_field(writer))?;
        }
        Ok(())
    })
}

/// Recovers the same statically signed interface identity used by COM calls.
const fn interface<I: ComInterface>() -> InterfaceIdentity {
    let identity = I::INTERFACE_ID;
    // SAFETY: a ComInterface's signed identity carries a complete static digest.
    let Some(abi_signature) = (unsafe { identity.abi_signature.as_digest() }) else {
        panic!("persisted interface requires a signed identity");
    };
    InterfaceIdentity { iid: identity.iid, abi_signature }
}

impl<I: ComInterface + __NcSupportedBy<IUnknown>> PersistField for ComArc<I> {
    const TYPE: ValueType = ValueType::Object(interface::<I>());

    fn write_field(&self, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
        writer.write_arc(self)
    }

    fn read_field(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        reader.read_arc()
    }
}

impl<I> PersistField for ComBox<I>
where
    I: ComInterface + __NcSupportedBy<IUnknown>,
    IPersistableAbi: __NcSupportedBy<I>,
{
    const TYPE: ValueType = ValueType::BoxedObject(interface::<I>());

    fn write_field(&self, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
        writer.write_box(self)
    }

    fn read_field(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        reader.read_box()
    }
}

impl<I: ComInterface + __NcSupportedBy<IUnknown> + 'static> PersistField for WeakSlot<I> {
    const TYPE: ValueType = ValueType::WeakObject(interface::<I>());

    fn write_field(&self, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
        writer.write_weak_slot(self)
    }

    fn read_field(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        reader.read_weak()
    }
}
