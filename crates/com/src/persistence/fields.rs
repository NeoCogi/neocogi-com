//! Typed persistence of Rust values and COM object bodies.

use super::{IPersistableAbi, ObjectReader, ObjectWriter, WeakSlot};
use crate::__alloc::{string::String, vec::Vec};
use crate::idl_metadata::{InterfaceIdentity, ScalarType, ValueType};
use crate::{ComArc, ComBox, ComInterface, ComOption, ComResult, IUnknown, NcGuid, NcStatus, __NcSupportedBy};
use core::cell::Cell;
use neocogi_com::{ComOptionTag, ComResultTag};

/// Describes one saved value and its paired stream operations.
///
/// Generated classes and bound IDL values use this same implementation for
/// their schema fingerprint, serialization and decoding. Derive this trait on
/// ordinary owned Rust structs and enums. An explicit implementation must
/// describe exactly the value it writes and reads, consume a single value,
/// use the object writer's typed reference operations for every COM link and
/// preserve all owning links and deferred weak assignments on reconstruction.
/// Keep saved fields stable through both save passes, including reentry.
/// During construction keep all returned owners private until the complete
/// graph succeeds. The host assigns weak fields after all owners exist.
pub trait Persisted: Sized {
    /// Declared type when this value occurs inline. COM owners carry their own class identity.
    const TYPE: ValueType;
    /// Writes exactly one value in the current object, field or element scope.
    /// Implementations must uphold this even where a second value would
    /// fit in the enclosing sequence. Only aggregate counts reach the host.
    fn write(&self, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus>;
    /// Reads exactly one value in the current object, field or element scope.
    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus>;
}

/// Selects the generated alternate representation for a value containing weak fields.
#[doc(hidden)]
pub trait __NcWeakField {
    /// Same NCIDL value with deferred-assignment slots in place of weak tokens.
    type Field: Persisted;
}

/// Uses the format's existing typed codec for primitive values.
macro_rules! primitive_fields {
    ($($ty:ty => $descriptor:expr),* $(,)?) => { $(
        impl Persisted for $ty {
            const TYPE: ValueType = $descriptor;

            fn write(&self, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
                writer.write_primitive(self)
            }

            fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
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

impl<T: Persisted> Persisted for Option<T> {
    const TYPE: ValueType = ValueType::Option(&T::TYPE);

    fn write(&self, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
        write_option(self.as_ref(), writer)
    }

    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        if reader.variant(ComOption::<T>::__NC_CASES)? == ComOptionTag::None as u32 {
            Ok(None)
        } else {
            reader.with_value(<T as Persisted>::read).map(Some)
        }
    }
}

impl<T: Persisted, E: Persisted> Persisted for Result<T, E> {
    const TYPE: ValueType = ValueType::Result(&T::TYPE, &E::TYPE);

    fn write(&self, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
        write_result(self.as_ref(), writer)
    }

    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        const OK: u32 = ComResultTag::Ok as u32;
        const ERR: u32 = ComResultTag::Err as u32;
        match reader.variant(ComResult::<T, E>::__NC_CASES)? {
            OK => reader.with_value(<T as Persisted>::read).map(Ok),
            ERR => reader.with_value(<E as Persisted>::read).map(Err),
            _ => Err(crate::NC_E_INVALID_TAG),
        }
    }
}

/// The core COM enum and Rust `Option` share the same saved field shape.
impl<T: Persisted> Persisted for ComOption<T> {
    const TYPE: ValueType = Option::<T>::TYPE;

    fn write(&self, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
        write_option(self.as_ref().into(), writer)
    }

    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        Option::<T>::read(reader).map(Into::into)
    }
}

/// The core COM enum and Rust `Result` share the same saved field shape.
impl<T: Persisted, E: Persisted> Persisted for ComResult<T, E> {
    const TYPE: ValueType = Result::<T, E>::TYPE;

    fn write(&self, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
        write_result(self.as_ref().into(), writer)
    }

    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        Result::<T, E>::read(reader).map(Into::into)
    }
}

/// Writes the selected optional case without cloning or retaining its field.
fn write_option<T: Persisted>(value: Option<&T>, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
    let cases = ComOption::<T>::__NC_CASES;
    match value {
        None => {
            let ordinal = ComOptionTag::None as u32;
            let (name, has_payload) = cases[ordinal as usize];
            writer.write_variant(ordinal, name, has_payload)
        }
        Some(value) => {
            let ordinal = ComOptionTag::Some as u32;
            let (name, has_payload) = cases[ordinal as usize];
            writer.write_variant(ordinal, name, has_payload)?;
            writer.write_value(value)
        }
    }
}

/// Writes the selected result case without cloning or retaining its field.
fn write_result<T: Persisted, E: Persisted>(value: Result<&T, &E>, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
    let cases = ComResult::<T, E>::__NC_CASES;
    match value {
        Ok(value) => {
            let ordinal = ComResultTag::Ok as u32;
            let (name, has_payload) = cases[ordinal as usize];
            writer.write_variant(ordinal, name, has_payload)?;
            writer.write_value(value)
        }
        Err(error) => {
            let ordinal = ComResultTag::Err as u32;
            let (name, has_payload) = cases[ordinal as usize];
            writer.write_variant(ordinal, name, has_payload)?;
            writer.write_value(error)
        }
    }
}

impl<T: Persisted> Persisted for Vec<T> {
    const TYPE: ValueType = ValueType::Sequence(&T::TYPE);

    fn write(&self, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
        write_sequence(self, writer)
    }

    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        reader.read_vec(<T as Persisted>::read)
    }
}

impl<T: Persisted, const N: usize> Persisted for [T; N] {
    const TYPE: ValueType = {
        assert!(N <= u32::MAX as usize, "persisted array length exceeds u32");
        ValueType::Array(&T::TYPE, N as u32)
    };

    fn write(&self, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
        write_sequence(self, writer)
    }

    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        reader.read_array(<T as Persisted>::read)
    }
}

impl<T: Copy + Persisted> Persisted for Cell<T> {
    const TYPE: ValueType = T::TYPE;

    fn write(&self, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
        <T as Persisted>::write(&self.get(), writer)
    }

    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        <T as Persisted>::read(reader).map(Self::new)
    }
}

/// Writes each element once using the exact sequence count.
fn write_sequence<T: Persisted>(values: &[T], writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
    writer.write_sequence(values.len())?;
    for value in values {
        writer.write_value(value)?;
    }
    Ok(())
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

impl<I: ComInterface + __NcSupportedBy<IUnknown>> Persisted for ComArc<I> {
    const TYPE: ValueType = ValueType::Object(interface::<I>());

    fn write(&self, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
        writer.write_arc(self)
    }

    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        reader.read_arc()
    }
}

impl<I> Persisted for ComBox<I>
where
    I: ComInterface + __NcSupportedBy<IUnknown>,
    IPersistableAbi: __NcSupportedBy<I>,
{
    const TYPE: ValueType = ValueType::BoxedObject(interface::<I>());

    fn write(&self, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
        writer.write_box(self)
    }

    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        reader.read_box()
    }
}

impl<I: ComInterface + __NcSupportedBy<IUnknown> + 'static> Persisted for WeakSlot<I> {
    const TYPE: ValueType = ValueType::WeakObject(interface::<I>());

    fn write(&self, writer: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
        writer.write_weak_slot(self)
    }

    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        reader.read_weak()
    }
}
