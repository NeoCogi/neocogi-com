//! Typed provider views for the fields of one scoped persistence object.

use crate::{
    BoxBorrow, ComArc, ComBox, ComDeserialize, ComInterface, ComMut, ComSerialize, ComWeak, IUnknown, NC_E_INVALID_ARG, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE,
    NC_E_POINTER, NC_OK, NcCopyFromBufferOffset, NcRawSharedOwner, NcStatus, SharedBorrow, WeakBorrow, __NcBoxConstructor, __NcSharedConstructor,
    __NcSupportedBy,
    serialization::{Deserializer, Serializer},
};
use super::{IObjectReaderAbi, IObjectWriterAbi, IPersistableAbi, PersistField, WeakSlot};
use crate::ComRaw;

/// Static construction of a class from the object's current fields.
///
/// Keep the decoded owning fields in the returned value. Keep the restored
/// objects and their weak assignments private until the host returns a
/// successful root. Strong links between restored objects come from the
/// declared stream fields.
pub trait ReadObject: Sized {
    /// Decodes the declared fields and runs the class's ordinary constructor.
    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus>;
}

/// Opens and writes the field record of one live persistence object.
///
/// The first observed error ends this Rust writer. Later operations return it
/// before entering another callback or calling the native writer. The native
/// scope retains its first failure across separate borrows.
pub struct ObjectWriter<'call> {
    /// Exclusive borrow of the current native writer scope.
    interface: ComMut<'call, IObjectWriterAbi>,
    /// Unwritten children admitted by the current typed scope.
    remaining: usize,
    /// Terminal status once this facade observes a failure.
    failure: Option<NcStatus>,
}

impl<'call> ObjectWriter<'call> {
    /// Wraps an exact live writer scope supplied by the current call.
    pub fn new(interface: ComMut<'call, IObjectWriterAbi>) -> Self {
        Self { interface, remaining: 1, failure: None }
    }

    /// Writes the provider's object body. The host owns its class and object identifiers.
    pub fn object(&mut self, fields: usize, write: impl FnOnce(&mut Self) -> Result<(), NcStatus>) -> Result<(), NcStatus> {
        self.record(fields, write)
    }

    /// Claims one slot of this scope before issuing a value operation.
    fn claim(&mut self) -> Result<(), NcStatus> {
        self.remaining = self.remaining.checked_sub(1).ok_or(NC_E_INVALID_ARG)?;
        Ok(())
    }

    /// Preserves the enclosing allowance even when the child body fails.
    fn children(&mut self, count: usize, write: impl FnOnce(&mut Self) -> Result<(), NcStatus>) -> Result<(), NcStatus> {
        let parent = core::mem::replace(&mut self.remaining, count);
        let result = write(self);
        let remaining = core::mem::replace(&mut self.remaining, parent);
        result?;
        if remaining == 0 { Ok(()) } else { Err(NC_E_INVALID_ARG) }
    }

    /// Writes a nested value's record inside the current object body.
    pub fn record(&mut self, fields: usize, write: impl FnOnce(&mut Self) -> Result<(), NcStatus>) -> Result<(), NcStatus> {
        self.attempt(|this| {
            let abi_fields = u32::try_from(fields).map_err(|_| NC_E_OUT_OF_RANGE)?;
            this.claim()?;
            this.interface.write_record(abi_fields)?;
            this.children(fields, write)
        })
    }

    /// Writes one field name and exactly one value within the record.
    pub fn field(&mut self, name: &str, write: impl FnOnce(&mut Self) -> Result<(), NcStatus>) -> Result<(), NcStatus> {
        self.attempt(|this| {
            this.claim()?;
            this.interface.field(text(name))?;
            this.children(1, write)
        })
    }

    /// Writes exactly one element from a typed persistence provider.
    #[doc(hidden)]
    pub fn element(&mut self, write: impl FnOnce(&mut Self) -> Result<(), NcStatus>) -> Result<(), NcStatus> {
        self.attempt(|this| {
            this.claim()?;
            this.children(1, write)
        })
    }

    /// Writes a value using the field encoding of the object graph.
    pub fn write_value<T: PersistField>(&mut self, value: &T) -> Result<(), NcStatus> {
        self.element(|writer| value.write_field(writer))
    }

    /// Sends a primitive field to the selected format.
    pub(super) fn write_primitive<T: ComSerialize>(&mut self, value: &T) -> Result<(), NcStatus> {
        self.attempt(|this| {
            this.claim()?;
            Serializer::for_object(this.interface.as_com_mut()).write(value)
        })
    }

    /// Writes an ordered collection and its exact number of elements.
    pub fn sequence(&mut self, count: usize, write: impl FnOnce(&mut Self) -> Result<(), NcStatus>) -> Result<(), NcStatus> {
        self.attempt(|this| {
            let abi_count = u32::try_from(count).map_err(|_| NC_E_OUT_OF_RANGE)?;
            this.claim()?;
            this.interface.write_sequence(abi_count)?;
            this.children(count, write)
        })
    }

    /// Writes one named variant with the declared payload arity.
    pub fn variant(&mut self, index: u32, name: &str, has_payload: bool, write: impl FnOnce(&mut Self) -> Result<(), NcStatus>) -> Result<(), NcStatus> {
        self.attempt(|this| {
            this.claim()?;
            this.interface.write_variant(index, text(name), has_payload)?;
            this.children(usize::from(has_payload), write)
        })
    }

    /// Writes a shared reference while retaining the caller's original credit.
    pub fn write_arc<I: ComInterface>(&mut self, owner: &ComArc<I>) -> Result<(), NcStatus> {
        self.attempt(|this| {
            this.claim()?;
            let source = SharedBorrow::from_arc(owner);
            this.interface.write_arc(source.project::<IUnknown>()?)
        })
    }

    /// Writes a weak reference without promoting its target.
    pub fn write_weak<I: ComInterface>(&mut self, owner: &ComWeak<I>) -> Result<(), NcStatus> {
        self.attempt(|this| {
            this.claim()?;
            let source = WeakBorrow::from_weak(owner);
            this.interface.write_weak(source.project::<IUnknown>()?)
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
            this.claim()?;
            let source = BoxBorrow::from_box(owner);
            this.interface.write_box(source.project::<IPersistableAbi>()?)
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
        result.map_err(|status| {
            let status = status.normalize_error();
            // A prior borrow can have recorded an earlier native failure.
            let first = self
                .interface
                .fail(status, text("invalid persisted field"))
                .err()
                .map_or(status, NcStatus::normalize_error);
            self.failure = Some(first);
            first
        })
    }
}

/// Reads exactly one provider's fields under a live scoped object reader.
pub struct ObjectReader<'call> {
    interface: ComMut<'call, IObjectReaderAbi>,
    /// A nested typed record disagreed with the codec's admitted count.
    unread_fields: bool,
}

impl<'call> ObjectReader<'call> {
    /// Wraps the exact native scope supplied by the constructor caller.
    pub fn new(interface: ComMut<'call, IObjectReaderAbi>) -> Self {
        Self { interface, unread_fields: false }
    }

    /// Reads the exact number of fields declared by a concrete class.
    pub fn record<T>(&mut self, fields: usize, read: impl FnOnce(&mut Self) -> Result<T, NcStatus>) -> Result<T, NcStatus> {
        let result = (|| {
            let fields = u32::try_from(fields).map_err(|_| NC_E_OUT_OF_RANGE)?;
            if self.interface.read_record(fields)? != fields {
                return Err(NC_E_INVALID_ARG);
            }
            let value = read(self)?;
            Ok(value)
        })();
        self.finish_operation(result)
    }

    /// Reads a required field and enters its one typed format value.
    pub fn required<T>(&mut self, name: &str, read: impl FnOnce(&mut Self) -> Result<T, NcStatus>) -> Result<T, NcStatus> {
        let result = (|| {
            if !self.interface.field(text(name))? {
                return Err(NC_E_INVALID_ARG);
            }
            self.with_value(read)
        })();
        self.finish_operation(result)
    }

    /// Reads a value using the field encoding of the object graph.
    pub fn read_value<T: PersistField>(&mut self) -> Result<T, NcStatus> {
        let result = T::read_field(self);
        self.finish_operation(result)
    }

    /// Reads a primitive field within the format's current value scope.
    pub(super) fn read_primitive<T: ComDeserialize>(&mut self) -> Result<T, NcStatus> {
        let mut codec = Deserializer::for_object(self.interface.as_com_mut());
        let result = T::com_deserialize(&mut codec);
        self.unread_fields |= codec.has_unread_fields();
        self.finish_operation(result)
    }

    /// Reads a counted collection with fallible storage and exact element scope.
    pub fn read_vec<T>(&mut self, mut read: impl FnMut(&mut Self) -> Result<T, NcStatus>) -> Result<crate::__alloc::vec::Vec<T>, NcStatus> {
        let result = (|| {
            let count = self.interface.read_sequence()? as usize;
            let values = crate::serialization::collect_sequence(count, || self.with_value(&mut read), || NC_E_OUT_OF_MEMORY)?;
            Ok(values)
        })();
        self.finish_operation(result)
    }

    /// Reads a counted sequence with a declared exact arity.
    pub fn fixed_sequence<T>(&mut self, expected: usize, read: impl FnOnce(&mut Self) -> Result<T, NcStatus>) -> Result<T, NcStatus> {
        let result = (|| {
            if self.interface.read_sequence()? as usize != expected {
                return Err(NC_E_INVALID_ARG);
            }
            let value = read(self)?;
            Ok(value)
        })();
        self.finish_operation(result)
    }

    /// Checks array length before constructing elements, then owns the initialized prefix until success.
    pub fn read_array<T, const N: usize>(&mut self, mut read: impl FnMut(&mut Self) -> Result<T, NcStatus>) -> Result<[T; N], NcStatus> {
        self.fixed_sequence(N, |reader| neocogi_com::__nc_try_array_from_fn(|_| reader.with_value(&mut read)))
    }

    /// Selects a variant by its declared wire ordinal and corresponding name.
    pub fn variant(&mut self, cases: &[(&str, bool)]) -> Result<u32, NcStatus> {
        let result = Deserializer::for_object(self.interface.as_com_mut()).variant(cases);
        self.finish_operation(result)
    }

    /// Opens a nested value, keeping its cleanup private until it is complete.
    pub fn with_value<T>(&mut self, read: impl FnOnce(&mut Self) -> Result<T, NcStatus>) -> Result<T, NcStatus> {
        let result = (|| {
            self.interface.enter_value()?;
            let parent = core::mem::take(&mut self.unread_fields);
            let value = read(self);
            let unread = core::mem::replace(&mut self.unread_fields, parent);
            let value = value?;
            self.interface.leave_value()?;
            if unread { return Err(NC_E_INVALID_ARG); }
            Ok(value)
        })();
        self.finish_operation(result)
    }

    /// Moves the one shared credit returned by the reader to the exact field interface.
    pub fn read_arc<I: ComInterface + __NcSupportedBy<IUnknown>>(&mut self) -> Result<ComArc<I>, NcStatus> {
        let result = self.interface.read_arc().and_then(ComArc::into_interface);
        self.finish_operation(result)
    }

    /// Moves the unique reader result to the exact declared boxed interface.
    pub fn read_box<I: ComInterface + __NcSupportedBy<IUnknown>>(&mut self) -> Result<ComBox<I>, NcStatus> {
        let result = self.interface.read_box().and_then(|owner| owner.query().map_err(|(status, _owner)| status));
        self.finish_operation(result)
    }

    /// Creates and registers a weak field that the host will assign after construction.
    pub fn read_weak<I: ComInterface + __NcSupportedBy<IUnknown> + 'static>(&mut self) -> Result<WeakSlot<I>, NcStatus> {
        let result = (|| {
            let slot = WeakSlot::try_new(None)?;
            self.interface.read_weak_into(slot.assignment())?;
            Ok(slot)
        })();
        self.finish_operation(result)
    }

    /// Acquires the caller-supplied local construction capability.
    pub fn construction_context<I: ComInterface + __NcSupportedBy<IUnknown>>(&mut self) -> Result<Option<ComArc<I>>, NcStatus> {
        let result = self
            .interface
            .construction_context()
            .map(Option::<ComArc<IUnknown>>::from)
            .and_then(|value| value.map(ComArc::into_interface).transpose());
        self.finish_operation(result)
    }

    /// Latches projection or field failures even if the provider catches a Result.
    fn finish_operation<T>(&mut self, result: Result<T, NcStatus>) -> Result<T, NcStatus> {
        result.map_err(|status| {
            let status = status.normalize_error();
            self.interface
                .fail(status, text("invalid persisted field"))
                .err()
                .map_or(status, NcStatus::normalize_error)
        })
    }
}

/// Calls a shared class's static reader and publishes its fully initialized owner.
///
/// # Safety
/// The input lends a live exact exclusive reader. A non-null output is aligned,
/// exclusive, and writable for one raw owner pair.
#[doc(hidden)]
pub unsafe extern "C" fn read_arc_for<T: ReadObject + __NcSharedConstructor>(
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
/// The input lends a live exact exclusive reader. A non-null output is aligned,
/// exclusive, and writable for one raw pair.
#[doc(hidden)]
pub unsafe extern "C" fn read_box_for<T: ReadObject + __NcBoxConstructor>(source: ComRaw<IObjectReaderAbi>, out: *mut ComRaw<IUnknown>) -> NcStatus {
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
unsafe fn read_from_source<T: ReadObject>(source: ComRaw<IObjectReaderAbi>) -> Result<T, NcStatus> {
    let interface = unsafe { ComMut::try_from_raw(source) }?;
    T::read(&mut ObjectReader::new(interface))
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
            $(fn $method(&mut self $(, _: $ty)*) -> Result<$out, NcStatus> {
                Err(NC_E_INVALID_ARG)
            })*
        };
    }

    impl IDeserializer for FieldSource {
        fn enter_value(&mut self) -> Result<(), NcStatus> {
            Ok(())
        }
        fn leave_value(&mut self) -> Result<(), NcStatus> {
            Ok(())
        }
        fn read_record(&mut self, max: u32) -> Result<u32, NcStatus> {
            Ok(max)
        }
        fn field(&mut self, name: NcCopyFromBufferOffset<'_, u8>) -> Result<bool, NcStatus> {
            Ok(name.as_slice() == b"gain")
        }
        fn deserialize_u16(&mut self) -> Result<u16, NcStatus> {
            Ok(self.0)
        }
        fn read_sequence(&mut self) -> Result<u32, NcStatus> {
            Ok(3)
        }
        fn variant_is(&mut self, index: u32, name: NcCopyFromBufferOffset<'_, u8>, has_payload: bool) -> Result<bool, NcStatus> {
            match (index, name.as_slice(), has_payload) {
                (0, b"None", false) => Ok(self.0 == 0),
                (1, b"Some", true) => Ok(self.0 != 0),
                _ => Err(NC_E_INVALID_ARG),
            }
        }
        fn fail(&mut self, status: NcStatus, _: NcCopyFromBufferOffset<'_, u8>) -> Result<(), NcStatus> {
            Err(*self.1.get_or_insert(status))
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
        fn construction_context(&mut self) -> Result<crate::ComOption<ComArc<IUnknown>>, NcStatus> {
            Ok(crate::ComOption::None)
        }
        unsupported! {
            fn read_arc() -> ComArc<IUnknown>;
            fn read_box() -> ComBox<IUnknown>;
            fn read_weak_into(_: SharedBorrow<'_, crate::persistence::IWeakAssignmentAbi>) -> ();
        }
    }

    #[crate::com_object(interfaces(), neocogi_com = crate)]
    struct Shared {
        gain: u16,
    }
    #[crate::com_object(interfaces(), ownership = exclusive, neocogi_com = crate)]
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

    impl ReadObject for PersistedGain {
        fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
            let (gain,) = Self::read_fields(reader)?;
            Ok(Self { gain, cache: core::cell::Cell::new(None) })
        }
    }

    fn validate_gain(reader: &mut ObjectReader<'_>, gain: u16) -> Result<(), NcStatus> {
        if gain != 7 || reader.construction_context::<IUnknown>()?.is_some() {
            return Err(NC_E_INVALID_ARG);
        }
        Ok(())
    }

    impl ReadObject for Shared {
        fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
            let (gain,) = Self::read_fields(reader)?;
            validate_gain(reader, gain)?;
            Ok(Self { gain })
        }
    }
    impl ReadObject for Boxed {
        fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
            let (gain,) = Self::read_fields(reader)?;
            validate_gain(reader, gain)?;
            Ok(Self { gain })
        }
    }

    #[test]
    fn typed_option_and_array_use_the_scoped_decoder() {
        use crate::persistence::PersistField;

        let mut some_scope = ScopedComObject::new(FieldSource(7, None));
        let some = ScopedObjectReader::borrow_mut(&mut some_scope);
        let mut reader = ObjectReader::new(some);
        assert_eq!(Option::<u16>::read_field(&mut reader), Ok(Some(7)));
        assert_eq!(<[u16; 3]>::read_field(&mut reader), Ok([7, 7, 7]));
        assert_eq!(core::cell::Cell::<u16>::read_field(&mut reader).unwrap().get(), 7);

        let mut none_scope = ScopedComObject::new(FieldSource(0, None));
        let none = ScopedObjectReader::borrow_mut(&mut none_scope);
        let mut reader = ObjectReader::new(none);
        assert_eq!(Option::<u16>::read_field(&mut reader), Ok(None));
        assert_eq!(
            reader.read_array::<u16, 2>(|_| panic!("array length must be checked before reading")),
            Err(NC_E_INVALID_ARG)
        );
    }

    #[test]
    fn failed_array_read_drops_the_initialized_prefix() {
        struct Item<'a>(&'a core::cell::Cell<usize>);
        impl Drop for Item<'_> {
            fn drop(&mut self) {
                self.0.set(self.0.get() + 1);
            }
        }

        let mut scope = ScopedComObject::new(FieldSource(7, None));
        let mut reader = ObjectReader::new(ScopedObjectReader::borrow_mut(&mut scope));
        let dropped = core::cell::Cell::new(0);
        let mut reads = 0;
        let result = reader.read_array::<_, 3>(|_| {
            reads += 1;
            if reads == 3 { Err(NC_E_OUT_OF_MEMORY) } else { Ok(Item(&dropped)) }
        });
        assert!(matches!(result, Err(NC_E_OUT_OF_MEMORY)));
        assert_eq!(dropped.get(), 2);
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
        assert_eq!(reader.required("missing", |reader| reader.read_value::<u16>()), Err(NC_E_INVALID_ARG));
        if usize::BITS > 32 {
            assert_eq!(reader.record(usize::MAX, |_| Ok(())), Err(NC_E_INVALID_ARG));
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
