//! Typed provider views for the fields of one scoped persistence object.

use crate::{
    BoxBorrow, ComArc, ComBox, ComDeserialize, ComInterface, ComMut, ComSerialize, ComWeak, IUnknown, NC_E_INVALID_ARG, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE,
    NC_E_POINTER, NC_OK, NcCopyFromBufferOffset, NcRawSharedOwner, NcStatus, SharedBorrow, WeakBorrow, __NcBoxConstructor, __NcSharedConstructor,
    __NcSupportedBy,
    serialization::{Deserializer, Serializer},
};
use super::{IObjectReaderAbi, IObjectWriterAbi, IPersistableAbi, Persisted, WeakSlot};
use crate::{
    ComRaw,
    idl_metadata::{TypeShape, ValueType},
};

/// Writes the fields of one live persistence object.
///
/// Each `Persisted::write` implementation supplies one complete value.
/// The host checks aggregate counts across the stream. It cannot tell
/// which Rust call wrote each element of a sequence.
///
/// The first observed error ends this Rust writer. Later operations return it
/// before invoking another field implementation or the native writer.
/// The native scope retains its first failure across separate borrows.
pub struct ObjectWriter<'call> {
    /// Exclusive borrow of the current native writer scope.
    interface: ComMut<'call, IObjectWriterAbi>,
    /// Terminal status once this facade observes a failure.
    failure: Option<NcStatus>,
}

impl<'call> ObjectWriter<'call> {
    /// Wraps an exact live writer scope supplied by the current call.
    pub fn new(interface: ComMut<'call, IObjectWriterAbi>) -> Self {
        Self { interface, failure: None }
    }

    /// Declares the number of fields in the object body or a nested record.
    pub fn write_record(&mut self, fields: usize) -> Result<(), NcStatus> {
        self.attempt(|writer| {
            writer
                .interface
                .write_record(u32::try_from(fields).map_err(|_| NC_E_OUT_OF_RANGE)?)
                .into_result()
        })
    }

    /// Writes the field name and delegates its value to the declared Rust type.
    pub fn write_field<T: Persisted>(&mut self, name: &str, value: &T) -> Result<(), NcStatus> {
        self.attempt(|writer| {
            writer.interface.field(text(name)).into_result()?;
            value.write(writer)
        })
    }

    /// Writes a sequence element or variant payload in the current stream.
    pub fn write_value<T: Persisted>(&mut self, value: &T) -> Result<(), NcStatus> {
        self.attempt(|writer| value.write(writer))
    }

    /// Sends a primitive field to the selected format.
    pub(super) fn write_primitive<T: ComSerialize>(&mut self, value: &T) -> Result<(), NcStatus> {
        self.attempt(|writer| Serializer::for_object(writer.interface.as_com_mut()).write(value))
    }

    /// Declares a sequence followed by exactly `count` elements.
    pub fn write_sequence(&mut self, count: usize) -> Result<(), NcStatus> {
        self.attempt(|writer| {
            writer
                .interface
                .write_sequence(u32::try_from(count).map_err(|_| NC_E_OUT_OF_RANGE)?)
                .into_result()
        })
    }

    /// Writes the discriminant. A variant with a payload requires one subsequent value.
    pub fn write_variant(&mut self, index: u32, name: &str, has_payload: bool) -> Result<(), NcStatus> {
        self.attempt(|writer| writer.interface.write_variant(index, text(name), has_payload).into_result())
    }

    /// Writes a shared reference while retaining the caller's original credit.
    pub fn write_arc<I: ComInterface>(&mut self, owner: &ComArc<I>) -> Result<(), NcStatus> {
        self.attempt(|this| {
            let source = SharedBorrow::from_arc(owner);
            this.interface.write_arc(source.project::<IUnknown>()?).into_result()
        })
    }

    /// Writes a weak reference without promoting its target.
    pub fn write_weak<I: ComInterface>(&mut self, owner: &ComWeak<I>) -> Result<(), NcStatus> {
        self.attempt(|this| {
            let source = WeakBorrow::from_weak(owner);
            this.interface.write_weak(source.project::<IUnknown>()?).into_result()
        })
    }

    /// Writes an initialized persistable weak field.
    pub fn write_weak_slot<I: ComInterface + __NcSupportedBy<IUnknown> + 'static>(&mut self, slot: &WeakSlot<I>) -> Result<(), NcStatus> {
        self.attempt(|this| this.write_weak(slot.get().ok_or(NC_E_INVALID_ARG)?))
    }

    /// Writes a persistable box inside its containing object field.
    pub fn write_box<I: ComInterface>(&mut self, owner: &ComBox<I>) -> Result<(), NcStatus>
    where
        IPersistableAbi: __NcSupportedBy<I>,
    {
        self.attempt(|this| {
            let source = BoxBorrow::from_box(owner);
            this.interface.write_box(source.project::<IPersistableAbi>()?).into_result()
        })
    }

    /// Runs an operation only while active and retains the first failure from this scope.
    fn attempt(&mut self, write: impl FnOnce(&mut Self) -> Result<(), NcStatus>) -> Result<(), NcStatus> {
        if let Some(status) = self.failure {
            return Err(status);
        }
        let result = write(self);
        // A callback can catch a nested error and return success or a different error.
        if let Some(status) = self.failure {
            return Err(status);
        }
        result.map_err(|status| self.fail(status))
    }

    /// Keep native error reporting out of each monomorphized callback.
    /// A previous borrow may already have failed in this native scope.
    #[cold]
    fn fail(&mut self, status: NcStatus) -> NcStatus {
        let status = status.normalize_error();
        let first = self
            .interface
            .fail(status, text("invalid persisted field"))
            .into_result()
            .err()
            .map_or(status, NcStatus::normalize_error);
        self.failure = Some(first);
        first
    }
}

/// Reads exactly one provider's fields under a live scoped object reader.
pub struct ObjectReader<'call> {
    /// Exclusive borrow of the native reader supplied to the constructor.
    interface: ComMut<'call, IObjectReaderAbi>,
    /// First failure, including a Rust hook error a caller may have caught.
    failure: Option<NcStatus>,
}

impl<'call> ObjectReader<'call> {
    /// Wraps the exact native scope supplied by the constructor caller.
    pub fn new(interface: ComMut<'call, IObjectReaderAbi>) -> Self {
        Self { interface, failure: None }
    }

    /// Checks the declared field count before reading the body or nested record.
    pub fn read_record(&mut self, fields: usize) -> Result<(), NcStatus> {
        self.attempt(|reader| {
            let fields = u32::try_from(fields).map_err(|_| NC_E_OUT_OF_RANGE)?;
            if reader.interface.read_record(fields).into_result()? != fields {
                return Err(NC_E_INVALID_ARG);
            }
            Ok(())
        })
    }

    /// Selects a required field and consumes its complete typed value.
    pub fn read_field<T: Persisted>(&mut self, name: &str) -> Result<T, NcStatus> {
        self.attempt(|reader| {
            if !reader.interface.field(text(name)).into_result()? {
                return Err(NC_E_INVALID_ARG);
            }
            reader.read_element()
        })
    }

    /// Reads the current value, checking the class definitions at constructor entry.
    /// Use `read_field` or `read_element` to descend into a nested value.
    pub fn read_value<T: Persisted>(&mut self) -> Result<T, NcStatus> {
        self.attempt(|reader| {
            // Check the whole class once. Generated nested fields call the
            // typed implementation directly, including elements of Vec<T>.
            let fields = const {
                match T::TYPE {
                    ValueType::RustNamed(name) => match name.definition().shape {
                        TypeShape::Struct(fields) if super::schema::has_rust_values(fields) => Some(fields),
                        _ => None,
                    },
                    _ => None,
                }
            };
            if let Some(fields) = fields {
                super::schema::check_suppliers(fields)?;
            }
            <T as Persisted>::read(reader)
        })
    }

    /// Reads a primitive field within the format's current value scope.
    pub(super) fn read_primitive<T: ComDeserialize>(&mut self) -> Result<T, NcStatus> {
        self.attempt(|reader| {
            let mut codec = Deserializer::for_object(reader.interface.as_com_mut());
            let value = T::com_deserialize(&mut codec)?;
            if codec.has_unread_fields() {
                return Err(NC_E_INVALID_ARG);
            }
            Ok(value)
        })
    }

    /// Reads a counted collection with fallible storage and complete elements.
    pub fn read_vec<T: Persisted>(&mut self) -> Result<crate::__alloc::vec::Vec<T>, NcStatus> {
        self.attempt(|reader| {
            let count = reader.interface.read_sequence().into_result()? as usize;
            crate::serialization::collect_sequence(count, || reader.read_element(), || NC_E_OUT_OF_MEMORY)
        })
    }

    /// Checks the arity of a fixed sequence before reading its elements.
    pub fn read_sequence(&mut self, expected: usize) -> Result<(), NcStatus> {
        self.attempt(|reader| {
            if reader.interface.read_sequence().into_result()? as usize != expected {
                return Err(NC_E_INVALID_ARG);
            }
            Ok(())
        })
    }

    /// Checks the array length first and drops the initialized prefix on failure.
    pub fn read_array<T: Persisted, const N: usize>(&mut self) -> Result<[T; N], NcStatus> {
        self.read_sequence(N)?;
        neocogi_com::__nc_try_array_from_fn(|_| self.read_element())
    }

    /// Selects the variant by ordinal, name and payload arity.
    pub fn read_variant(&mut self, cases: &[(&str, bool)]) -> Result<u32, NcStatus> {
        self.attempt(|reader| Deserializer::for_object(reader.interface.as_com_mut()).variant(cases))
    }

    /// Consumes one nested value, including a sequence element or a single payload.
    /// The constructor owns the schema check for the entire object.
    pub fn read_element<T: Persisted>(&mut self) -> Result<T, NcStatus> {
        self.enter_value()?;
        let value = self.attempt(T::read)?;
        self.leave_value()?;
        Ok(value)
    }

    /// Enters a compound variant payload whose fields have no separate Rust type.
    /// Generated code leaves it only on success. A failed read is terminal.
    #[doc(hidden)]
    pub fn enter_value(&mut self) -> Result<(), NcStatus> {
        self.attempt(|reader| reader.interface.enter_value().into_result())
    }

    /// Checks complete consumption before resuming the enclosing variant.
    #[doc(hidden)]
    pub fn leave_value(&mut self) -> Result<(), NcStatus> {
        self.attempt(|reader| reader.interface.leave_value().into_result())
    }

    /// Moves the one shared credit returned by the reader to the exact field interface.
    pub fn read_arc<I: ComInterface + __NcSupportedBy<IUnknown>>(&mut self) -> Result<ComArc<I>, NcStatus> {
        self.attempt(|reader| reader.interface.read_arc().into_result().and_then(ComArc::into_interface))
    }

    /// Moves the unique reader result to the exact declared boxed interface.
    pub fn read_box<I: ComInterface + __NcSupportedBy<IUnknown>>(&mut self) -> Result<ComBox<I>, NcStatus> {
        self.attempt(|reader| {
            reader
                .interface
                .read_box()
                .into_result()
                .and_then(|owner| owner.query().map_err(|(status, _owner)| status))
        })
    }

    /// Creates and registers a weak field that the host will assign after construction.
    pub fn read_weak<I: ComInterface + __NcSupportedBy<IUnknown> + 'static>(&mut self) -> Result<WeakSlot<I>, NcStatus> {
        self.attempt(|reader| {
            let slot = WeakSlot::try_new(None)?;
            reader.interface.read_weak_into(slot.assignment()).into_result()?;
            Ok(slot)
        })
    }

    /// Acquires the caller-supplied local construction capability.
    pub fn construction_context<I: ComInterface + __NcSupportedBy<IUnknown>>(&mut self) -> Result<Option<ComArc<I>>, NcStatus> {
        self.attempt(|reader| {
            let value = Option::<ComArc<IUnknown>>::from(reader.interface.construction_context().into_result()?);
            value.map(ComArc::into_interface).transpose()
        })
    }

    /// Reject later reads before invoking any Rust code. A nested failure
    /// remains terminal even when the surrounding callback returns success.
    fn attempt<T>(&mut self, read: impl FnOnce(&mut Self) -> Result<T, NcStatus>) -> Result<T, NcStatus> {
        if let Some(status) = self.failure {
            return Err(status);
        }
        let result = read(self);
        if let Some(status) = self.failure {
            return Err(status);
        }
        result.map_err(|status| self.fail(status))
    }

    /// Keep native error reporting out of each monomorphized callback.
    /// A previous borrow may already have failed in this native scope.
    #[cold]
    fn fail(&mut self, status: NcStatus) -> NcStatus {
        let status = status.normalize_error();
        let first = self
            .interface
            .fail(status, text("invalid persisted field"))
            .into_result()
            .err()
            .map_or(status, NcStatus::normalize_error);
        self.failure = Some(first);
        first
    }
}

/// Calls a shared class's static reader and publishes its fully initialized owner.
///
/// # Safety
/// The input provides a live, mutably borrowed reader of the exact type. A non-null output is aligned,
/// exclusive, and writable for one raw owner pair.
#[doc(hidden)]
pub unsafe extern "C" fn read_arc_for<T: Persisted + __NcSharedConstructor>(
    source: ComRaw<IObjectReaderAbi>,
    out: *mut NcRawSharedOwner<IUnknown>,
) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    match unsafe { read_from_source::<T>(source) }.and_then(ComArc::<IUnknown>::try_new) {
        Ok(owner) => {
            unsafe { out.write(owner.into_raw()) };
            NC_OK
        }
        Err(status) => status.normalize_error(),
    }
}

/// Calls a boxed class's static reader and publishes its sole initialized owner.
///
/// # Safety
/// The input provides a live, mutably borrowed reader of the exact type. A non-null output is aligned,
/// exclusive, and writable for one raw pair.
#[doc(hidden)]
pub unsafe extern "C" fn read_box_for<T: Persisted + __NcBoxConstructor>(source: ComRaw<IObjectReaderAbi>, out: *mut ComRaw<IUnknown>) -> NcStatus {
    if out.is_null() {
        return NC_E_POINTER;
    }
    match unsafe { read_from_source::<T>(source) }.and_then(ComBox::<IUnknown>::try_new) {
        Ok(owner) => {
            unsafe { out.write(owner.into_raw()) };
            NC_OK
        }
        Err(status) => status.normalize_error(),
    }
}

/// Reads a private Rust value before either owner exists.
///
/// # Safety
/// The raw source meets the native reader borrow contract for the call.
unsafe fn read_from_source<T: Persisted>(source: ComRaw<IObjectReaderAbi>) -> Result<T, NcStatus> {
    let interface = unsafe { ComMut::try_from_raw(source) }?;
    ObjectReader::new(interface).read_value::<T>()
}

fn text(value: &str) -> NcCopyFromBufferOffset<'_, u8> {
    NcCopyFromBufferOffset::new(0, value.as_bytes())
}

#[cfg(all(test, feature = "macros"))]
mod tests {
    use super::*;
    use crate::{
        NcOutputWriter,
        serialization::{IDeserializer, scope::ScopedComObject},
    };
    use crate::persistence::{IObjectReader, ScopedObjectReader};

    struct FieldSource(u16, Option<NcStatus>);

    macro_rules! unsupported {
        ($(fn $method:ident($(_: $ty:ty),*) -> $out:ty;)*) => {
            $(fn $method(&mut self $(, _: $ty)*) -> crate::ComResult<$out, NcStatus> {
                crate::ComResult::Err(NC_E_INVALID_ARG)
            })*
        };
    }

    impl IDeserializer for FieldSource {
        fn enter_value(&mut self) -> crate::ComResult<(), NcStatus> {
            crate::ComResult::Ok(())
        }
        fn leave_value(&mut self) -> crate::ComResult<(), NcStatus> {
            crate::ComResult::Ok(())
        }
        fn read_record(&mut self, max: u32) -> crate::ComResult<u32, NcStatus> {
            crate::ComResult::Ok(max)
        }
        fn field(&mut self, name: NcCopyFromBufferOffset<'_, u8>) -> crate::ComResult<bool, NcStatus> {
            crate::ComResult::Ok(name.as_slice() == b"gain")
        }
        fn deserialize_u16(&mut self) -> crate::ComResult<u16, NcStatus> {
            crate::ComResult::Ok(self.0)
        }
        fn read_sequence(&mut self) -> crate::ComResult<u32, NcStatus> {
            crate::ComResult::Ok(3)
        }
        fn variant_is(&mut self, index: u32, name: NcCopyFromBufferOffset<'_, u8>, has_payload: bool) -> crate::ComResult<bool, NcStatus> {
            match (index, name.as_slice(), has_payload) {
                (0, b"None", false) => crate::ComResult::Ok(self.0 == 0),
                (1, b"Some", true) => crate::ComResult::Ok(self.0 != 0),
                _ => crate::ComResult::Err(NC_E_INVALID_ARG),
            }
        }
        fn fail(&mut self, status: NcStatus, _: NcCopyFromBufferOffset<'_, u8>) -> crate::ComResult<(), NcStatus> {
            crate::ComResult::Err(*self.1.get_or_insert(status))
        }
        unsupported! {
            fn deserialize_unit() -> ();
            fn deserialize_bool() -> bool;
            fn deserialize_u8() -> u8;
            fn deserialize_u32() -> u32;
            fn deserialize_u64() -> u64;
            fn deserialize_i8() -> i8;
            fn deserialize_i16() -> i16;
            fn deserialize_i32() -> i32;
            fn deserialize_i64() -> i64;
            fn deserialize_f32() -> f32;
            fn deserialize_f64() -> f64;
            fn string_len() -> u32;
            fn copy_string(_: NcOutputWriter<'_, u8>) -> u32;
            fn read_option() -> bool;
            fn read_map() -> u32;
            fn finish() -> ();
        }
    }

    impl IObjectReader for FieldSource {
        fn construction_context(&mut self) -> crate::ComResult<crate::ComOption<ComArc<IUnknown>>, NcStatus> {
            crate::ComResult::Ok(crate::ComOption::None)
        }
        unsupported! {
            fn read_arc() -> ComArc<IUnknown>;
            fn read_box() -> ComBox<IUnknown>;
            fn read_weak_into(_: SharedBorrow<'_, crate::persistence::IWeakAssignmentAbi>) -> ();
        }
    }

    #[crate::com_object(interfaces(), neocogi_com = crate, after_deserialize = Self::check)]
    struct Shared {
        gain: u16,
    }
    #[crate::com_object(interfaces(), ownership = exclusive, neocogi_com = crate, after_deserialize = Self::check)]
    struct Boxed {
        gain: u16,
    }

    #[crate::com_object(interfaces(), persist = "example.Gain", neocogi_com = crate)]
    struct PersistedGain {
        #[cfg_attr(all(), doc = "A documented saved field")]
        gain: <Self as Gain>::Scalar,
        #[cfg(any())]
        #[com_persist(skip)]
        conditional_cache: u64,
        #[com_persist(skip)]
        cache: core::cell::Cell<Option<u16>>,
    }

    trait Gain {
        type Scalar;
    }

    impl Gain for PersistedGain {
        type Scalar = u16;
    }

    impl PersistedGain {
        #[allow(non_upper_case_globals)]
        const __nc_persist_root: u16 = 19;
    }

    #[crate::com_object(interfaces(), persist = "example.Buffer", neocogi_com = crate)]
    struct PersistedBuffer {
        data: [u16; Self::__NC_PERSISTED_ROOT],
    }

    trait BufferLength {
        const __NC_PERSISTED_ROOT: usize;
    }

    impl BufferLength for PersistedBuffer {
        const __NC_PERSISTED_ROOT: usize = 3;
    }

    impl Shared {
        fn check(&mut self) -> Result<(), NcStatus> {
            (self.gain == 7).then_some(()).ok_or(NC_E_INVALID_ARG)
        }
    }

    impl Boxed {
        fn check(&mut self) -> Result<(), NcStatus> {
            (self.gain == 7).then_some(()).ok_or(NC_E_INVALID_ARG)
        }
    }

    /// Each middle record contains a named Rust type. Rechecking from
    /// each nested reader would traverse its schema three additional times.
    #[cfg(feature = "std")]
    #[test]
    fn a_collection_checks_all_rust_definitions_once_per_object() {
        use crate::persistence::schema::SUPPLIER_CHECKS;

        #[crate::com_object(neocogi_com = crate)]
        struct Element {
            gain: PersistedGain,
        }
        #[crate::com_object(neocogi_com = crate)]
        struct Collection {
            gain: Vec<Element>,
        }

        let mut scope = ScopedComObject::new(FieldSource(7, None));
        let mut reader = ObjectReader::new(ScopedObjectReader::borrow_mut(&mut scope));
        SUPPLIER_CHECKS.set(0);
        let collection = reader.read_value::<Collection>().unwrap();
        assert_eq!(collection.gain.len(), 3);
        assert!(collection.gain.iter().all(|element| element.gain.gain == 7));
        assert_eq!(SUPPLIER_CHECKS.get(), 1);
    }

    /// Panics if a rejected operation still calls an element implementation.
    struct NeverRead;

    impl Persisted for NeverRead {
        const TYPE: ValueType = ValueType::Unit;

        fn write(&self, _: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
            unreachable!()
        }

        fn read(_: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
            panic!("rejected operation reached the element constructor")
        }
    }

    #[test]
    fn caught_field_failure_stops_later_constructors_and_the_outer_read() {
        struct IgnoreFailure;

        impl Persisted for IgnoreFailure {
            const TYPE: ValueType = ValueType::Unit;

            fn write(&self, _: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
                unreachable!()
            }

            fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
                reader.read_record(1)?;
                // The hook on Shared rejects gain = 0 after consuming the field.
                let _ = reader.read_field::<Shared>("gain");
                assert_eq!(reader.read_field::<NeverRead>("gain").err(), Some(NC_E_INVALID_ARG));
                assert_eq!(reader.read_value::<NeverRead>().err(), Some(NC_E_INVALID_ARG));
                Ok(Self)
            }
        }

        let mut scope = ScopedComObject::new(FieldSource(0, None));
        let mut reader = ObjectReader::new(ScopedObjectReader::borrow_mut(&mut scope));
        assert!(reader.construction_context::<IUnknown>().unwrap().is_none());
        assert_eq!(reader.read_value::<IgnoreFailure>().err(), Some(NC_E_INVALID_ARG));
        assert_eq!(reader.read_value::<u16>(), Err(NC_E_INVALID_ARG));
    }

    #[test]
    fn typed_option_and_array_use_the_scoped_decoder() {
        use crate::persistence::Persisted;

        let mut some_scope = ScopedComObject::new(FieldSource(7, None));
        let some = ScopedObjectReader::borrow_mut(&mut some_scope);
        let mut reader = ObjectReader::new(some);
        assert_eq!(Option::<u16>::read(&mut reader), Ok(Some(7)));
        assert_eq!(<[u16; 3]>::read(&mut reader), Ok([7, 7, 7]));
        assert_eq!(core::cell::Cell::<u16>::read(&mut reader).unwrap().get(), 7);

        let mut none_scope = ScopedComObject::new(FieldSource(0, None));
        let none = ScopedObjectReader::borrow_mut(&mut none_scope);
        let mut reader = ObjectReader::new(none);
        assert_eq!(Option::<u16>::read(&mut reader), Ok(None));
        assert_eq!(reader.read_array::<NeverRead, 2>().err(), Some(NC_E_INVALID_ARG));
    }

    #[test]
    fn failed_array_read_drops_the_initialized_prefix() {
        use core::sync::atomic::{AtomicUsize, Ordering};
        static READS: AtomicUsize = AtomicUsize::new(0);
        static DROPS: AtomicUsize = AtomicUsize::new(0);

        struct Item;

        impl Drop for Item {
            fn drop(&mut self) {
                DROPS.fetch_add(1, Ordering::Relaxed);
            }
        }

        impl Persisted for Item {
            const TYPE: ValueType = u16::TYPE;

            fn write(&self, _: &mut ObjectWriter<'_>) -> Result<(), NcStatus> {
                unreachable!()
            }

            fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
                u16::read(reader)?;
                if READS.fetch_add(1, Ordering::Relaxed) == 2 {
                    return Err(NC_E_OUT_OF_MEMORY);
                }
                Ok(Item)
            }
        }

        let mut scope = ScopedComObject::new(FieldSource(7, None));
        let mut reader = ObjectReader::new(ScopedObjectReader::borrow_mut(&mut scope));
        assert_eq!(reader.read_array::<Item, 3>().err(), Some(NC_E_OUT_OF_MEMORY));
        assert_eq!(DROPS.load(Ordering::Relaxed), 2);
        assert_eq!(reader.read_field::<NeverRead>("missing").err(), Some(NC_E_OUT_OF_MEMORY));
    }

    #[test]
    fn static_readers_publish_exact_owners_and_leave_failed_output_untouched() {
        let mut valid = ScopedComObject::new(FieldSource(7, None));
        let mut reader = ScopedObjectReader::borrow_mut(&mut valid);
        let mut shared = NcRawSharedOwner::null();
        let mut boxed = ComRaw::null();
        // SAFETY: the scoped source and result slots are both valid for these calls.
        assert_eq!(unsafe { read_arc_for::<Shared>(reader.as_com_mut().as_raw(), &mut shared) }, NC_OK);
        let shared = unsafe { ComArc::<IUnknown>::try_from_raw(shared) }.unwrap();
        assert_eq!(
            shared.com_typeid(),
            crate::TypeId {
                guid: <Shared as crate::ComObject>::UNKNOWN_VTABLE.type_id
            }
        );
        assert_eq!(unsafe { read_box_for::<Boxed>(reader.as_com_mut().as_raw(), &mut boxed) }, NC_OK);
        let boxed = unsafe { ComBox::<IUnknown>::try_from_raw(boxed) }.unwrap();
        assert_eq!(
            boxed.com_typeid(),
            crate::TypeId {
                guid: <Boxed as crate::ComObject>::UNKNOWN_VTABLE.type_id
            }
        );

        let mut invalid = ScopedComObject::new(FieldSource(9, None));
        let mut reader = ScopedObjectReader::borrow_mut(&mut invalid);
        let sentinel = ComRaw {
            object: core::ptr::dangling_mut(),
            vtable: core::ptr::dangling(),
        };
        let mut arc_out = NcRawSharedOwner { view: sentinel };
        let mut box_out = sentinel;
        assert_eq!(unsafe { read_arc_for::<Shared>(reader.as_com_mut().as_raw(), &mut arc_out) }, NC_E_INVALID_ARG);
        assert_eq!(arc_out.view, sentinel);
        assert_eq!(unsafe { read_box_for::<Boxed>(reader.as_com_mut().as_raw(), &mut box_out) }, NC_E_INVALID_ARG);
        assert_eq!(box_out, sentinel);
    }

    #[test]
    fn generated_class_uses_its_saved_fields_for_identity_and_construction() {
        let mut scope = ScopedComObject::new(FieldSource(37, None));
        let mut source = ScopedObjectReader::borrow_mut(&mut scope);
        let mut out = NcRawSharedOwner::null();
        // SAFETY: the exact mutable reader borrow lasts for the call; out is a live slot.
        assert_eq!(unsafe { read_arc_for::<PersistedGain>(source.as_com_mut().as_raw(), &mut out) }, NC_OK);
        // SAFETY: a successful typed read returned exactly one owner.
        let owner = unsafe { ComArc::<IUnknown>::try_from_raw(out) }.unwrap();
        let registered = crate::__ComSharedInner::<PersistedGain>::type_info();
        // SAFETY: generated registration and the live owner supply their exact class table.
        let table = unsafe { registered.class_table() };
        assert_eq!(owner.com_typeid().guid, table.type_id);
        assert_eq!(table.type_id, "a349b056-6571-58ba-bdb2-4e156142b33e".parse().unwrap());
        let allocation = core::ptr::NonNull::new(owner.as_raw().object).unwrap();
        // SAFETY: this is the live allocation of our concrete PersistedGain from read_arc_for.
        let gain = unsafe { <PersistedGain as crate::ComObject>::borrow_abi_ref(allocation) }.unwrap();
        assert_eq!(gain.gain, 37);
        assert_eq!(PersistedGain::__nc_persist_root, 19);
        assert!(gain.cache.get().is_none());
        assert!(owner.query::<IPersistableAbi>().is_ok());
        assert!(<PersistedBuffer as crate::ComObject>::UNKNOWN_VTABLE.schema_len > 0);
        assert_eq!(PersistedBuffer { data: [1, 2, 3] }.data, [1, 2, 3]);
    }

    #[test]
    fn object_reader_uses_graph_variants_for_options() {
        for (value, expected) in [(7, Some(7)), (0, None)] {
            // The mock only implements named variants. Standalone read_option
            // would fail before any payload could be read.
            let mut scope = ScopedComObject::new(FieldSource(value, None));
            let mut reader = ObjectReader::new(ScopedObjectReader::borrow_mut(&mut scope));
            assert_eq!(reader.read_value::<Option<u16>>(), Ok(expected));
        }
    }

    #[test]
    fn local_field_errors_preserve_the_first_scope_failure() {
        let mut scope = ScopedComObject::new(FieldSource(7, None));
        let view = ScopedObjectReader::borrow_mut(&mut scope);
        let mut reader = ObjectReader::new(view);
        assert_eq!(reader.read_field::<u16>("missing"), Err(NC_E_INVALID_ARG));
        if usize::BITS > 32 {
            assert_eq!(reader.read_record(usize::MAX), Err(NC_E_INVALID_ARG));
        }
    }

    #[test]
    fn inherited_value_codecs_observe_the_current_scope_failure() {
        struct Observe;
        impl ComDeserialize for Observe {
            fn com_deserialize(reader: &mut Deserializer<'_>) -> Result<Self, NcStatus> {
                assert_eq!(reader.error("later error"), NC_E_OUT_OF_RANGE);
                Ok(Self)
            }
        }

        let mut scope = ScopedComObject::new(FieldSource(7, Some(NC_E_OUT_OF_RANGE)));
        let view = ScopedObjectReader::borrow_mut(&mut scope);
        ObjectReader::new(view).read_primitive::<Observe>().unwrap();
    }
}
