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
        drops: Arc<AtomicUsize>,
    }
    impl Counter for CounterObject {
        fn value(&self) -> Result<u32, NcStatus> { Ok(self.value.get()) }
        fn set_value(&self, value: u32) -> Result<(), NcStatus> { self.value.set(value); Ok(()) }
    }
    impl Drop for CounterObject {
        fn drop(&mut self) { self.drops.fetch_add(1, Ordering::SeqCst); }
    }
    #[com_object(Shared)]
    /// Shared interface demonstrates that generated weak results retain thread permission.
    struct SharedObject;
    impl Shared for SharedObject {
        fn value(&self) -> Result<u32, NcStatus> { Ok(73) }
    }
    #[com_object(Store, ownership = exclusive)]
    /// Copies weak facts without owning their producers.
    struct StoreObject {
        /// The entire recursive value remains weak after acquisition.
        values: References,
        /// Shared producer's thread permission must survive lowering and transport.
        shared: WeakComPtr<SharedAbi>,
        /// A separate token transferred once by the output completion fixture.
        pending: Option<WeakComPtr<CounterAbi>>,
    }
    impl Store for StoreObject {
        fn get(&self) -> Result<WeakComPtr<CounterAbi>, NcStatus> { Ok(self.values.one.clone()) }
        /// Returns the pending owner after emitting one boolean.
        fn take_with_flags(&mut self, mut flags: NcOutputWriter<'_, bool>) -> Result<WeakComPtr<CounterAbi>, NcStatus> {
            flags.push(true)?;
            self.pending.take().ok_or(NC_E_INVALID_ARG)
        }
        fn capture(&mut self, values: NcValueRef<'_, References>) -> Result<(), NcStatus> {
            self.values = values.to_owned()?;
            Ok(())
        }
        fn shared(&self) -> Result<WeakComPtr<SharedAbi>, NcStatus> { Ok(self.shared.clone()) }
        fn optional_shared(&self) -> Option<ComPtr<SharedAbi>> { self.shared.upgrade().unwrap() }
        fn check_shared(&self, values: NcValueRef<'_, SharedReferences>) -> Result<u32, NcStatus> {
            let values = values.to_owned()?;
            assert!(values.observer.upgrade()?.is_none());
            std::thread::spawn(move || values.owner.value()).join().unwrap()
        }
        /// Enum acquisition preserves the same weak ownership as record fields.
        fn event(&mut self, value: NcValueRef<'_, WeakEvent>) -> Result<(), NcStatus> {
            match value.to_owned()? {
                WeakEvent::Observed(observer) => self.values.one = observer,
                WeakEvent::Empty => {}
            }
            Ok(())
        }
    }
    /// All nested handles name the same allocation with no strong reference.
    fn references(one: &WeakComPtr<CounterAbi>) -> References {
        References { one: one.clone(), many: vec![one.clone()], fixed: [one.clone(), one.clone()] ,
        }
    }
    /// Creates an IDL implementation whose interface can be observed across strong owners.
    fn counter() -> (ComPtr<CounterAbi>, WeakComPtr<CounterAbi>, Arc<AtomicUsize>) {
        let drops = Arc::new(AtomicUsize::new(0));
        let local = ::neocogi_com_sdk::ComPtr::<CounterAbi>::new(CounterObject { value: Cell::new(42), drops: drops.clone() });
        let weak = local.downgrade().unwrap();
        (local, weak, drops)
    }
    /// Owns only the store; both referenced producers may expire independently.
    fn store(weak: &WeakComPtr<CounterAbi>) -> ComBox<StoreAbi> {
        store_with_pending(weak, None)
    }

    /// Installs the separate result token without cloning it.
    fn store_with_pending(
        weak: &WeakComPtr<CounterAbi>,
        pending: Option<WeakComPtr<CounterAbi>>,
    ) -> ComBox<StoreAbi> {
        let shared = ::neocogi_com_sdk::ComPtr::<SharedAbi>::new(SharedObject);
        ComBox::new(StoreObject {
            values: references(weak),
            shared: shared.downgrade().unwrap(),
            pending,
        })
    }

    /// Weak results and recursively borrowed fields work before and after final release.
    #[test]
    fn live_and_expired_tokens_round_trip_without_retaining_the_producer() {
        let (local, weak, drops) = counter();
        let local_weak = local.downgrade().unwrap();
        let mut store = store(&weak);
        let returned = store.get().unwrap();
        assert!(weak.same_object(&returned));
        returned.upgrade().unwrap().unwrap().set_value(43).unwrap();
        assert_eq!(local_weak.upgrade().unwrap().unwrap().value(), Ok(43));
        let facts = references(&weak);
        store.capture(NcValueRef::new(&facts).unwrap()).unwrap();
        drop(local);
        assert_eq!(drops.load(Ordering::SeqCst), 1);
        assert!(local_weak.upgrade().unwrap().is_none());
        assert!(store.get().unwrap().upgrade().unwrap().is_none());
        store.capture(NcValueRef::new(&facts).unwrap()).unwrap();
        assert!(weak.same_object(&store.get().unwrap()));
        store.event(NcValueRef::new(&WeakEvent::Observed(weak.clone())).unwrap()).unwrap();
        store.event(NcValueRef::new(&WeakEvent::Empty).unwrap()).unwrap();
        assert!(store.get().unwrap().upgrade().unwrap().is_none());
        let copied = NcValueRef::new(&facts).unwrap().to_owned().unwrap();
        assert!(copied.many[0].upgrade().unwrap().is_none());
        assert!(copied.fixed[1].same_object(&weak));
        let neocogi_com_sdk::idl_metadata::TypeShape::Struct(fields) = References::IDL_TYPE.shape else { panic!("record metadata") };
        assert_eq!(fields[0].ty, neocogi_com_sdk::idl_metadata::ValueType::WeakObject("proof.weak.Counter"));
        // SAFETY: these are immutable generated descriptor graphs.
        let signature = unsafe { format_method_signature(&StoreAbi::METHOD_DESCRIPTORS[0]) }.unwrap();
        assert!(signature.contains("weak_com_ptr_out<"), "{signature}");
    }

    /// A generated result preserves a shared interface's cross-thread permission.
    #[test]
    fn shared_threading_survives_idl_lowering() {
        let (local, weak, _) = counter();
        let shared = ::neocogi_com_sdk::ComPtr::<SharedAbi>::new(SharedObject);
        let store = ComBox::<StoreAbi>::new(StoreObject {
            values: references(&weak),
            shared: shared.downgrade().unwrap(),
            pending: None,
        });
        let result = store.shared().unwrap();
        std::thread::spawn(move || assert_eq!(result.upgrade().unwrap().unwrap().value(), Ok(73))).join().unwrap();
        // SAFETY: generated descriptors and their names are immutable.
        for name in ["shared", "optional_shared"] {
            let method = StoreAbi::METHOD_DESCRIPTORS.iter().find(|method| unsafe { method.name.as_str().unwrap() } == name).unwrap();
            assert_eq!(method.returns.passing.threading, NC_ABI_THREADING_THREAD_SAFE);
        }
        let projected = store.optional_shared().unwrap();
        assert!(projected.as_com_ref().same_object(shared.as_com_ref()));
        std::thread::spawn(move || assert_eq!(projected.value(), Ok(73))).join().unwrap();
        drop(shared);
        assert!(store.optional_shared().is_none());
        assert!(store.shared().unwrap().upgrade().unwrap().is_none());
        let payload = SharedReferences { owner: ::neocogi_com_sdk::ComPtr::new(SharedObject), observer: store.shared().unwrap() };
        assert_eq!(store.check_shared(NcValueRef::new(&payload).unwrap()), Ok(73));
        drop(local);
    }

    /// Malformed weak fields are valid raw storage with a null or wrong-type token.
    #[test]
    fn malformed_borrowed_tokens_fail_before_store_mutation() {
        let (_local, weak, _) = counter();
        let mut store = store(&weak);
        let facts = references(&weak);
        let encoded = NcValueRef::new(&facts).unwrap();
        // SAFETY: copy initialized C wire storage while its backing remains alive.
        let mut raw = unsafe { encoded.as_ptr().read() };
        raw.one = NcSharedWeakRaw::null();
        // SAFETY: the record and every other field retain valid backing storage.
        assert_eq!(store.capture(unsafe { NcValueRef::from_raw(&raw) }.unwrap()), Err(NC_E_POINTER));
        let unrelated = ::neocogi_com_sdk::ComPtr::<SharedAbi>::new(SharedObject);
        let wrong = unrelated.downgrade().unwrap();
        raw.one = wrong.as_raw();
        assert_eq!(store.capture(unsafe { NcValueRef::from_raw(&raw) }.unwrap()), Err(NC_E_NOINTERFACE));
        assert!(store.get().unwrap().same_object(&weak));
    }

    thread_local! {
        // These fixtures release their watched allocation on the current thread.
        static WATCH_FREE: Cell<*mut u8> = const { Cell::new(core::ptr::null_mut()) };
        // Transfers the final wrong-type weak to the raw result callback.
        static WEAK_RESULT: Cell<NcSharedWeakRaw> = const { Cell::new(NcSharedWeakRaw::null()) };
    }

    /// Observes allocator-local frees of genuine generated provider storage.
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

    /// An earlier exact field is acquired before a later array leaf fails.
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
        let unrelated = ::neocogi_com_sdk::ComPtr::<SharedAbi>::new(SharedObject);
        let wrong = unrelated.downgrade().unwrap();
        raw.fixed.elements[1] = wrong.as_raw();
        // SAFETY: each present field borrows a genuine shared weak token.
        // The last fixed field deliberately fails exact interface lookup.
        let code = store.capture(unsafe { NcValueRef::from_raw(&raw) }.unwrap());
        assert_eq!(code, Err(NC_E_NOINTERFACE));
        assert!(store.get().unwrap().same_object(&stored));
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
        unsafe extern "C" fn wrong_result(_: *mut core::ffi::c_void, out: *mut NcSharedWeakRaw) -> NcStatus {
            // SAFETY: the generated caller provides a required writable slot.
            unsafe { out.write(WEAK_RESULT.replace(NcSharedWeakRaw::null())); }
            NC_OK
        }

        let (_local, weak, _) = counter();
        let owner = store(&weak);
        let wrong = ::neocogi_com_sdk::ComPtr::<SharedAbi>::new(SharedObject);
        let weak = wrong.downgrade().unwrap();
        drop(wrong);
        assert!(weak.upgrade().unwrap().is_none());
        let mut table = StoreVtblFor::<StoreObject>::VTABLE;
        table.get = wrong_result;
        let raw = owner.into_raw();
        // SAFETY: genuine Store backing with a readable equivalent table.
        // The test callback transfers the wrong expired shared interface token.
        let malformed = unsafe { ComBox::<StoreAbi>::from_raw_owned(ComRaw { object: raw.object, vtable: &table }) }.unwrap();
        let token = weak.into_raw();
        WEAK_RESULT.set(token);
        WATCH_FREE.set(token.control.cast());
        let rejected = malformed.get().unwrap_err();
        let freed = WATCH_FREE.replace(core::ptr::null_mut()).is_null();
        assert_eq!(rejected, NC_E_NOINTERFACE);
        assert!(freed);
    }

    /// A valid returned token passes adoption before companion output fails.
    /// The transferred weak is the only explicit weak owner of its allocation.
    #[test]
    fn adopted_weak_result_drops_on_late_output_error() {
        /// Preserves the genuine thunk's weak transfer and changes one wire byte.
        unsafe extern "C" fn invalid_flags(
            this: *mut core::ffi::c_void,
            offset: u64,
            capacity: u64,
            flags: *mut u8,
            written: *mut u64,
            out: *mut NcSharedWeakRaw,
        ) -> NcStatus {
            // SAFETY: the active Store loan and separate prepared slots are unchanged.
            let status = unsafe { (StoreVtblFor::<StoreObject>::VTABLE.take_with_flags)(this, offset, capacity, flags, written, out) };
            assert_eq!(status, NC_OK);
            // SAFETY: success initialized one byte and the reported count.
            unsafe {
                assert_eq!((capacity, *written), (1, 1));
                flags.write(7);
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
                take_with_flags: invalid_flags,
                ..StoreVtblFor::<StoreObject>::VTABLE
            };
            let mut raw = store.as_com_mut().as_raw();
            raw.vtable = &table;
            // SAFETY: store and the local exact table stay live during this exclusive call.
            let mut caller = unsafe { ComMut::<StoreAbi>::__nc_from_raw_borrowed_checked(raw) }.unwrap();
            let mut flags = NcOutputBuffer::new();
            WATCH_FREE.set(address);
            assert_eq!(caller.take_with_flags(flags.output(0, 1)).unwrap_err(), NC_E_INVALID_ARG);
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

    /// An ABI success with a null weak result is rejected by the generated wrapper.
    #[test]
    fn malformed_successful_weak_result_is_checked() {
        // SAFETY: this fixture supplies the required writable output record.
        unsafe extern "C" fn null_result(_: *mut core::ffi::c_void, out: *mut NcSharedWeakRaw) -> NcStatus {
            unsafe { *out = NcSharedWeakRaw::null(); }
            NC_OK
        }
        let (_local, weak, _) = counter();
        let owner = store(&weak);
        let mut table = StoreVtblFor::<StoreObject>::VTABLE;
        table.get = null_result;
        let raw = owner.into_raw();
        // SAFETY: the table preserves Store's identity and lifecycle, changes only
        // the test output, and remains alive until the adopted sole owner drops.
        let malformed = unsafe { ComBox::<StoreAbi>::from_raw_owned(ComRaw { object: raw.object, vtable: &table }) }.unwrap();
        assert_eq!(malformed.get().unwrap_err(), NC_E_POINTER);
        drop(malformed);
    }
}
