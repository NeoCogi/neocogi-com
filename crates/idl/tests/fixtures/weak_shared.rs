#[allow(dead_code, non_upper_case_globals)]
const __nc_persist_writer: usize = 97;
#[allow(dead_code, non_upper_case_globals)]
const __nc_persist_reader: usize = 98;
#[allow(dead_code, non_upper_case_globals)]
const __nc_persist_value_0: usize = 99;

#[cfg(test)]
mod tests {
    use super::*;
    use neocogi_com_sdk::*;
    use std::{
        cell::Cell,
        sync::{Arc, atomic::{AtomicUsize, Ordering}},
    };

    #[com_object(Counter)]
    /// Owns the state exposed through its Local interface.
    struct CounterObject {
        /// Independently mutable state exposed through the shared receiver.
        value: Cell<u32>,
        /// Independent observation of exactly-once final value destruction.
        #[com_persist(skip)]
        drops: Arc<AtomicUsize>,
    }
    impl Counter for CounterObject {
        fn value(&self) -> u32 { self.value.get() }
        fn set_value(&self, value: u32) { self.value.set(value); }
    }
    impl Drop for CounterObject {
        fn drop(&mut self) { self.drops.fetch_add(1, Ordering::SeqCst); }
    }
    #[com_object(Shared)]
    /// Shared interface demonstrates that generated weak results retain thread permission.
    struct SharedObject;
    impl Shared for SharedObject {
        fn value(&self) -> u32 { 73 }
    }
    #[com_object(Store, ownership = exclusive, persist = false)]
    /// Copies weak facts without owning their producers.
    struct StoreObject {
        /// The entire recursive value remains weak after acquisition.
        values: References,
        /// Shared producer's thread permission must survive lowering and transport.
        shared: ComWeak<SharedAbi>,
        /// A separate token transferred once by the output completion fixture.
        pending: Option<ComWeak<CounterAbi>>,
    }
    impl Store for StoreObject {
        fn get(&self) -> ComResult<ComWeak<CounterAbi>, NcStatus> { ComResult::Ok(self.values.one.clone()) }
        /// Returns the pending owner after emitting one boolean.
        fn take_with_flags(&mut self, mut flags: NcOutputWriter<'_, bool>) -> ComResult<ComWeak<CounterAbi>, NcStatus> {
            ComResult::from_fn(|| {
                flags.push(true)?;
                self.pending.take().ok_or(NC_E_INVALID_ARG)
            })
        }
        fn capture(&mut self, values: NcValueRef<'_, References>) -> ComResult<(), NcStatus> {
            ComResult::from_fn(|| {
                self.values = values.to_owned()?;
                Ok(())
            })
        }
        fn shared(&self) -> ComWeak<SharedAbi> { self.shared.clone() }
        fn optional_shared(&self) -> ComResult<ComOption<ComArc<SharedAbi>>, NcStatus> { self.shared.upgrade().map(Into::into).into() }
        fn text_len(&self, value: NcCopyFromBufferOffset<'_, u8>) -> ComResult<u32, NcStatus> {
            ComResult::from_fn(|| {
                let text = std::str::from_utf8(value.as_slice()).map_err(|_| NC_E_INVALID_ARG)?;
                Ok(text.len() as u32)
            })
        }
        fn check_shared(&self, values: NcValueRef<'_, SharedReferences>) -> ComResult<u32, NcStatus> {
            ComResult::from_fn(|| {
                let values = values.to_owned()?;
                assert!(values.observer.upgrade()?.is_none());
                Ok(std::thread::spawn(move || values.owner.value()).join().unwrap())
            })
        }
        /// Enum acquisition preserves the same weak ownership as record fields.
        fn event(&mut self, value: NcValueRef<'_, WeakEvent>) -> ComResult<(), NcStatus> {
            ComResult::from_fn(|| {
                match value.to_owned()? {
                    WeakEvent::Observed(observer) => self.values.one = observer,
                    WeakEvent::Empty => {}
                }
                Ok(())
            })
        }
    }
    /// All nested handles name the same allocation with no strong reference.
    fn references(one: &ComWeak<CounterAbi>) -> References {
        References { one: one.clone(), many: vec![one.clone()], fixed: [one.clone(), one.clone()], valid: true,
        }
    }
    /// Creates an IDL implementation whose interface can be observed across strong owners.
    fn counter() -> (ComArc<CounterAbi>, ComWeak<CounterAbi>, Arc<AtomicUsize>) {
        let drops = Arc::new(AtomicUsize::new(0));
        let local = ::neocogi_com_sdk::ComArc::<CounterAbi>::new(CounterObject { value: Cell::new(42), drops: drops.clone() });
        let weak = local.downgrade();
        (local, weak, drops)
    }
    /// Owns only the store; both referenced producers may expire independently.
    fn store(weak: &ComWeak<CounterAbi>) -> ComBox<StoreAbi> {
        store_with_pending(weak, None)
    }

    /// Installs the separate result token without cloning it.
    fn store_with_pending(
        weak: &ComWeak<CounterAbi>,
        pending: Option<ComWeak<CounterAbi>>,
    ) -> ComBox<StoreAbi> {
        let shared = ::neocogi_com_sdk::ComArc::<SharedAbi>::new(SharedObject);
        ComBox::new(StoreObject {
            values: references(weak),
            shared: shared.downgrade(),
            pending,
        })
    }

    /// Verifies all admitted out-slot types and their signed passing modes.
    #[test]
    fn owned_result_slots_match_local_metadata() {
        use std::ffi::c_void;

        fn check_slot_types(table: &OwnersVTable) {
            let _: unsafe extern "C" fn(*mut c_void, *mut ComArc<SharedAbi>) -> NcStatus = table.shared;
            let _: unsafe extern "C" fn(*mut c_void, *mut _) -> NcStatus = table.optional;
            let _: unsafe extern "C" fn(*mut c_void, *mut ComBox<SharedAbi>) -> NcStatus = table.boxed;
            let _: unsafe extern "C" fn(*mut c_void, *mut ComWeak<SharedAbi>) -> NcStatus = table.weak;
        }
        let _ = check_slot_types as fn(&OwnersVTable);
        use neocogi_com_sdk::idl_metadata::{MethodType, ValueType};
        let [shared, optional, boxed, weak] = OwnersAbi::IDL_INTERFACE.methods else { panic!("four result slots") };
        let target = SharedAbi::IDL_INTERFACE.identity;
        assert_eq!(shared.returns, MethodType::Value(ValueType::Object(target)));
        let MethodType::Value(ValueType::Named(option)) = optional.returns else { panic!("closed option expected") };
        assert!(matches!(OwnersAbi::IDL_INTERFACE.value(option.id).unwrap().inline_schema,
            Some(ValueType::Option(inner)) if *inner == ValueType::Object(target)));
        assert_eq!(boxed.returns, MethodType::ExclusiveObject(target.iid));
        assert_eq!(weak.returns, MethodType::Value(ValueType::WeakObject(target)));
    }

    /// Weak results and recursively borrowed fields work before and after final release.
    #[test]
    fn live_and_expired_tokens_round_trip_without_retaining_the_producer() {
        let (local, weak, drops) = counter();
        let local_weak = local.downgrade();
        let mut store = store(&weak);
        let returned = store.get().into_result().unwrap();
        assert!(weak.same_object(&returned));
        returned.upgrade().unwrap().unwrap().set_value(43);
        assert_eq!(local_weak.upgrade().unwrap().unwrap().value(), 43);
        let facts = references(&weak);
        store.capture(NcValueRef::new(&facts).unwrap()).into_result().unwrap();
        drop(local);
        assert_eq!(drops.load(Ordering::SeqCst), 1);
        assert!(local_weak.upgrade().unwrap().is_none());
        assert!(store.get().into_result().unwrap().upgrade().unwrap().is_none());
        store.capture(NcValueRef::new(&facts).unwrap()).into_result().unwrap();
        assert!(weak.same_object(&store.get().into_result().unwrap()));
        store.event(NcValueRef::new(&WeakEvent::Observed(weak.clone())).unwrap()).into_result().unwrap();
        store.event(NcValueRef::new(&WeakEvent::Empty).unwrap()).into_result().unwrap();
        assert!(store.get().into_result().unwrap().upgrade().unwrap().is_none());
        let copied = NcValueRef::new(&facts).unwrap().to_owned().unwrap();
        assert!(copied.many[0].upgrade().unwrap().is_none());
        assert!(copied.fixed[1].same_object(&weak));
        let neocogi_com_sdk::idl_metadata::TypeShape::Struct(fields) = References::IDL_TYPE.shape else { panic!("record metadata") };
        use neocogi_com_sdk::idl_metadata::{MethodType, ScalarType, ValueType};
        assert_eq!(fields[0].ty, ValueType::WeakObject(CounterAbi::IDL_INTERFACE.identity));
        assert_eq!(IDL_NAMES.interface(CounterAbi::INTERFACE_ID.iid), Some((CounterAbi::IDL_INTERFACE.identity, "proof.weak.Counter")));
        let metadata = StoreAbi::IDL_INTERFACE;
        assert_eq!(metadata.value(References::IDL_TYPE.id), Some(&References::IDL_TYPE));
        let method = |name| metadata.methods.iter().find(|method| method.name == name).unwrap();
        assert_eq!(method("get").returns, MethodType::Value(ValueType::WeakObject(CounterAbi::IDL_INTERFACE.identity)));
        assert_eq!(method("take_with_flags").parameters[0].ty, MethodType::OutputBuffer(ValueType::Scalar(ScalarType::Bool)));
        assert_eq!(method("capture").parameters[0].ty, MethodType::BorrowedValue(References::IDL_TYPE.id));
        assert!(matches!(method("optional_shared").returns, MethodType::Value(neocogi_com_sdk::idl_metadata::ValueType::Named(_))));
        assert_eq!(method("text_len").parameters[0].ty, MethodType::BorrowedText);
        assert_eq!(store.text_len(NcCopyFromBufferOffset::new(0, "café".as_bytes())), ComResult::Ok(5));
    }

    #[test]
    fn saved_weak_fields_preserve_the_bound_idl_value() {
        use neocogi_com_sdk::{idl_metadata::ValueType, persistence::{Persisted, WeakSlot, __NcWeakField}};

        type Node = <SavedNode as __NcWeakField>::Field;
        type Event = <SavedWeak as __NcWeakField>::Field;
        fn ordinary_members_keep_their_type(mut stream: Node, ordinary: SavedNode) {
            stream.count = ordinary.count;
        }
        let _ = ordinary_members_keep_their_type as fn(Node, SavedNode);
        let (owner, weak, _) = counter();
        let slot = WeakSlot::try_new(Some(weak)).unwrap();
        let event = Event::Fields { owner: ComOption::Some(slot) };
        let Event::Fields { owner: ComOption::Some(slot) } = event else { panic!("structured weak payload") };
        assert!(slot.get().unwrap().upgrade().unwrap().is_some());
        drop(owner);
        assert!(slot.get().unwrap().upgrade().unwrap().is_none());
        let ValueType::Named(reference) = Node::TYPE else { panic!("referenced NCIDL record") };
        assert_eq!(reference.id, SavedNode::IDL_TYPE.id);
        assert_eq!(reference.definition(), Some(&SavedNode::IDL_TYPE));
    }

    /// A generated result preserves a shared interface's cross-thread permission.
    #[test]
    fn shared_threading_survives_idl_lowering() {
        let (local, weak, _) = counter();
        let shared = ::neocogi_com_sdk::ComArc::<SharedAbi>::new(SharedObject);
        let store = ComBox::<StoreAbi>::new(StoreObject {
            values: references(&weak),
            shared: shared.downgrade(),
            pending: None,
        });
        let result = store.shared();
        std::thread::spawn(move || assert_eq!(result.upgrade().unwrap().unwrap().value(), 73)).join().unwrap();
        use neocogi_com_sdk::idl_metadata::{MethodType, ValueType};
        let method = StoreAbi::IDL_INTERFACE.methods.iter().find(|method| method.name == "shared").unwrap();
        assert_eq!(method.returns, MethodType::Value(ValueType::WeakObject(SharedAbi::IDL_INTERFACE.identity)));
        let projected = Option::<ComArc<SharedAbi>>::from(store.optional_shared().into_result().unwrap()).unwrap();
        assert!(projected.as_com_ref().same_object(shared.as_com_ref()));
        std::thread::spawn(move || assert_eq!(projected.value(), 73)).join().unwrap();
        drop(shared);
        assert!(matches!(store.optional_shared(), ComResult::Ok(ComOption::None)));
        assert!(store.shared().upgrade().unwrap().is_none());
        let payload = SharedReferences { owner: ::neocogi_com_sdk::ComArc::new(SharedObject), observer: store.shared() };
        assert_eq!(store.check_shared(NcValueRef::new(&payload).unwrap()), ComResult::Ok(73));
        drop(local);
    }

    /// Malformed weak fields are valid raw storage with a null or wrong-type token.
    #[test]
    fn malformed_borrowed_tokens_fail_before_store_mutation() {
        let (_local, weak, _) = counter();
        let mut store = store(&weak);
        assert_eq!(
            unsafe { testing::weak_borrow_from_raw::<CounterAbi>(NcSharedWeakRaw::null()) }.err().unwrap(),
            NC_E_POINTER,
        );
        let unrelated = ::neocogi_com_sdk::ComArc::<SharedAbi>::new(SharedObject);
        let wrong = unrelated.downgrade();
        assert_eq!(
            unsafe { testing::weak_borrow_from_raw::<CounterAbi>(wrong.as_raw()) }.err().unwrap(),
            NC_E_NOINTERFACE,
        );
        assert!(store.get().into_result().unwrap().same_object(&weak));
    }

    thread_local! {
        // These fixtures release their watched allocation on the current thread.
        static WATCH_FREE: Cell<*mut u8> = const { Cell::new(core::ptr::null_mut()) };
        // Transfers the final wrong-type weak to the raw result callback.
        static WEAK_RESULT: Cell<NcSharedWeakRaw> = const { Cell::new(NcSharedWeakRaw::null()) };
    }

    /// Observes allocator-local frees of genuine generated implementation storage.
    struct ObserveFree;
    #[global_allocator]
    static ALLOCATOR: ObserveFree = ObserveFree;

    // SAFETY: allocation and deallocation stay with System's matching layout.
    unsafe impl std::alloc::GlobalAlloc for ObserveFree {
        unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
            unsafe { std::alloc::System.alloc(layout) }
        }

        unsafe fn dealloc(&self, pointer: *mut u8, layout: std::alloc::Layout) {
            let _ = WATCH_FREE.try_with(|watched| {
                if watched.get() == pointer {
                    watched.set(core::ptr::null_mut());
                }
            });
            unsafe { std::alloc::System.dealloc(pointer, layout) }
        }
    }

    /// An earlier exact field is acquired before a later bool fails.
    /// Its temporary weak count must be gone when the last real observer drops.
    #[test]
    fn later_weak_field_rejection_releases_earlier_counts() {
        let (original, stored, _) = counter();
        let mut store = store(&stored);
        let (local, read, dropped) = counter();
        let facts = references(&read);
        let encoded = NcValueRef::new(&facts).unwrap();
        // SAFETY: the encoded record and its referenced storage remain live.
        let mut raw = unsafe { encoded.as_ptr().read() };
        raw.valid = 7;
        // SAFETY: the encoded record keeps each weak handle's control alive.
        // Decoding checks the trailing raw bool.
        let code = store.capture(unsafe { NcValueRef::from_raw(&raw) }.unwrap());
        assert_eq!(code, ComResult::Err(NC_E_INVALID_ARG));
        assert!(store.get().into_result().unwrap().same_object(&stored));
        drop(encoded);
        drop(facts);
        drop(local);
        assert_eq!(dropped.load(Ordering::SeqCst), 1);
        WATCH_FREE.set(read.as_raw().control.cast());
        drop(read);
        assert!(WATCH_FREE.replace(core::ptr::null_mut()).is_null());
        drop(original);
    }

    /// Checked acquisition releases a present expired result rejected by identity.
    #[test]
    fn wrong_expired_weak_result_releases_its_final_count() {
        unsafe extern "C" fn wrong_result(_: *mut core::ffi::c_void, out: *mut NcMethodResult<ComWeak<CounterAbi>>) -> NcStatus {
            let proposal = WEAK_RESULT.replace(NcSharedWeakRaw::null());
            match unsafe { testing::try_weak_from_raw(proposal) } {
                Ok(owner) => {
                    unsafe { out.write(NcMethodResult::ok(owner)) };
                    NC_OK
                }
                Err(status) => status,
            }
        }

        let (_local, weak, _) = counter();
        let owner = store(&weak);
        let wrong = ::neocogi_com_sdk::ComArc::<SharedAbi>::new(SharedObject);
        let weak = wrong.downgrade();
        drop(wrong);
        assert!(weak.upgrade().unwrap().is_none());
        let mut table = StoreVtblFor::<StoreObject>::VTABLE;
        table.get = wrong_result;
        let raw = owner.into_raw();
        // SAFETY: genuine Store backing with a readable equivalent table.
        // The test callback transfers the wrong expired shared interface token.
        let malformed = unsafe { ComBox::<StoreAbi>::from_raw(ComRaw { object: raw.object, vtable: &table }) };
        let token = weak.into_raw();
        WEAK_RESULT.set(token);
        WATCH_FREE.set(token.control.cast());
        let rejected = malformed.get().into_result().unwrap_err();
        let freed = WATCH_FREE.replace(core::ptr::null_mut()).is_null();
        assert_eq!(rejected, NC_E_NOINTERFACE);
        assert!(freed);
    }

    /// A caller takes ownership of the last explicit weak handle, then drops it
    /// when a companion count exceeds capacity.
    #[test]
    fn returned_weak_owner_drops_on_late_output_error() {
        /// Preserves the genuine thunk's weak transfer and overstates the output count.
        unsafe extern "C" fn excessive_count(
            this: *mut core::ffi::c_void,
            offset: u64,
            capacity: u64,
            flags: *mut u8,
            written: *mut u64,
            out: *mut NcMethodResult<ComWeak<CounterAbi>>,
        ) -> NcStatus {
            // SAFETY: the active Store borrow and separate prepared slots are unchanged.
            let status = unsafe { (StoreVtblFor::<StoreObject>::VTABLE.take_with_flags)(this, offset, capacity, flags, written, out) };
            assert_eq!(status, NC_OK);
            // SAFETY: success initialized one byte and the reported count.
            unsafe {
                assert_eq!((capacity, *written), (1, 1));
                written.write(capacity + 1);
            }
            status
        }

        let (_other_owner, other, _) = counter();
        for expired in [false, true] {
            let (owner, weak, drops) = counter();
            let live = (!expired).then_some(owner);
            let address = weak.as_raw().control.cast();
            let mut store = store_with_pending(&other, Some(weak));
            let table = StoreVTable {
                take_with_flags: excessive_count,
                ..StoreVtblFor::<StoreObject>::VTABLE
            };
            let mut raw = store.as_com_mut().as_raw();
            raw.vtable = &table;
            // SAFETY: store and the local exact table stay live during this exclusive call.
            let mut caller = unsafe { ComMut::<StoreAbi>::try_from_raw(raw) }.unwrap();
            let mut flags = NcOutputBuffer::new();
            WATCH_FREE.set(address);
            assert_eq!(caller.take_with_flags(flags.output(0, 1)).into_result().unwrap_err(), NC_E_OUT_OF_RANGE);
            assert!(flags.is_empty());
            if let Some(owner) = live {
                assert_eq!(drops.load(Ordering::SeqCst), 0);
                assert_eq!(WATCH_FREE.get(), address);
                drop(owner);
            }
            assert_eq!(drops.load(Ordering::SeqCst), 1);
            assert!(WATCH_FREE.replace(core::ptr::null_mut()).is_null());
        }
    }

    /// The raw adapter rejects a null weak proposal before native publication.
    #[test]
    fn raw_null_weak_result_is_rejected_before_publication() {
        // SAFETY: this fixture supplies the required writable output record.
        unsafe extern "C" fn null_result(_: *mut core::ffi::c_void, out: *mut NcMethodResult<ComWeak<CounterAbi>>) -> NcStatus {
            match unsafe { testing::try_weak_from_raw(NcSharedWeakRaw::null()) } {
                Ok(owner) => {
                    unsafe { out.write(NcMethodResult::ok(owner)) };
                    NC_OK
                }
                Err(status) => status,
            }
        }
        let (_local, weak, _) = counter();
        let owner = store(&weak);
        let mut table = StoreVtblFor::<StoreObject>::VTABLE;
        table.get = null_result;
        let raw = owner.into_raw();
        // SAFETY: the table preserves Store's identity and lifecycle, changes only
        // the test output, and remains alive until the reconstructed ComBox drops.
        let malformed = unsafe { ComBox::<StoreAbi>::from_raw(ComRaw { object: raw.object, vtable: &table }) };
        assert_eq!(malformed.get().into_result().unwrap_err(), NC_E_POINTER);
        drop(malformed);
    }
}
