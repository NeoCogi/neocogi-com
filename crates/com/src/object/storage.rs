//! Generated class allocation with typed backing and allocator-local cleanup.

use core::{alloc::Layout, ffi::c_void, mem::MaybeUninit, ptr::NonNull};

use crate::__alloc::{alloc::alloc, boxed::Box};
use crate::lifetime::{NcBoxedLifetimeState, NcObjectTypeInfo, NcSharedLifetimeState};
use crate::{ComBox, ComExclusiveObject, ComInterface, ComObject, ComArc, NcStatus, NC_E_OUT_OF_MEMORY, __NcSupportedBy};

/// Live value stored immediately after its matching policy header, with T's
/// alignment. The value is initialized before publication and dropped before
/// storage is freed.
#[doc(hidden)]
#[repr(C)]
pub struct ComObjectInner<T, Lifetime> {
    /// Concrete shared or boxed prefix at offset zero.
    control: Lifetime,
    /// Uninitialized during final deallocation after the value destructor runs.
    value: MaybeUninit<T>,
}

/// Allocation layout for a shared implementation.
#[doc(hidden)]
pub type __ComSharedInner<T> = ComObjectInner<T, NcSharedLifetimeState>;

/// Allocation layout for a unique boxed implementation.
#[doc(hidden)]
pub type __ComBoxedInner<T> = ComObjectInner<T, NcBoxedLifetimeState>;

impl<T: ComObject, Lifetime: 'static> ComObjectInner<T, Lifetime> {
    /// Exact callbacks and tables for this particular storage instantiation.
    const CLASS: NcObjectTypeInfo = NcObjectTypeInfo {
        destroy_value: Self::destroy_value,
        deallocate: Self::deallocate,
        interfaces: T::VTABLES.as_ptr(),
        interface_count: T::VTABLES.len(),
    };

    /// The immutable native type information installed by this constructor.
    #[doc(hidden)]
    pub const fn type_info() -> &'static NcObjectTypeInfo {
        &Self::CLASS
    }

    /// Selects the implementation's vtable for interface `I`.
    /// The caller instantiates this in a const block before publishing a value.
    const fn select_table<I: ComInterface>() -> (&'static NcObjectTypeInfo, NonNull<I::VTable>) {
        let class = Self::type_info();
        // SAFETY: CLASS was assembled from the constructor's permanent interface tables.
        let tables = unsafe { core::slice::from_raw_parts(class.interfaces, class.interface_count) };
        // All owned allocations expose the implementation's IUnknown in slot zero.
        assert!(
            unsafe { crate::__nc_find_interface(core::slice::from_ref(&tables[0]), &crate::IUnknown::INTERFACE_ID) }.is_ok(),
            "interfaces[0] must point to the implementation's IUnknown vtable"
        );
        match unsafe { crate::__nc_find_interface(tables, &I::INTERFACE_ID) } {
            // SAFETY: The matching IID and digest identify a permanent vtable for I.
            Ok(table) => (class, unsafe { NonNull::new_unchecked(table.cast::<I::VTable>().cast_mut()) }),
            Err(_) => panic!("the implementation has no vtable for the requested interface"),
        }
    }

    /// Allocates the initialized object before publishing an owner.
    fn allocate(value: T, control: Lifetime) -> NonNull<c_void> {
        let object = Box::into_raw(Box::new(Self { control, value: MaybeUninit::new(value) }));
        // SAFETY: Box::into_raw returns a non-null pointer with Box's allocation provenance.
        unsafe { NonNull::new_unchecked(object) }.cast()
    }

    /// Allocates and initializes storage using the cleanup callback's layout.
    /// Allocation refusal consumes and drops the still-private value.
    fn try_allocate(value: T, control: Lifetime) -> Result<NonNull<c_void>, NcStatus> {
        // SAFETY: each concrete owner layout contains a nonzero lifetime header.
        let allocation = unsafe { alloc(Layout::new::<Self>()) };
        let object = NonNull::new(allocation.cast::<Self>()).ok_or(NC_E_OUT_OF_MEMORY)?;
        // SAFETY: only this function can see the uninitialized storage.
        unsafe { object.as_ptr().write(Self { control, value: MaybeUninit::new(value) }) };
        Ok(object.cast())
    }

    /// Destroys T while the allocation remains available to implementation cleanup.
    unsafe extern "C" fn destroy_value(control: *mut c_void) {
        let storage = control.cast::<Self>();
        // SAFETY: the class descriptor selects this exact storage and all T
        // borrows have ended before the final owner invokes the destructor.
        unsafe { (*storage).value.assume_init_drop() };
    }

    /// Frees the complete allocation using the implementation's exact layout.
    unsafe extern "C" fn deallocate(control: *mut c_void) {
        // SAFETY: the allocation is returned once. MaybeUninit suppresses a
        // second T destructor after the value was destroyed.
        unsafe { drop(Box::from_raw(control.cast::<Self>())) };
    }

    /// Projects an existing shared borrow onto the initialized Rust value.
    /// Only the implementation's admission hook can refuse the borrow.
    ///
    /// # Safety
    /// A nonnull object identifies this exact live storage. The caller retains
    /// its borrow source and supplies shared target access for the returned lifetime.
    pub unsafe fn borrow_ref<'a>(object: NonNull<c_void>) -> &'a T {
        let storage = object.cast::<Self>();
        // SAFETY: the caller's live shared borrow covers the initialized value.
        // Project the field before constructing a reference.
        unsafe { (*storage.as_ptr()).value.assume_init_ref() }
    }
}

impl<T: ComObject> __ComSharedInner<T> {
    /// Creates and transfers the first strong owner of initialized shared storage.
    ///
    /// # Safety
    /// T's tables and borrow adapters must match this exact shared storage and
    /// honor the selected interface's call and lifecycle permissions.
    pub unsafe fn into_shared<I>(value: T) -> ComArc<I>
    where
        I: ComInterface + __NcSupportedBy<T>,
    {
        let (class, table) = const { Self::select_table::<I>() };
        let object = Self::allocate(value, NcSharedLifetimeState::new(class));
        // SAFETY: The initialized allocation transfers its first strong credit
        // with the exact table from the installed interface table array.
        unsafe { ComArc::__nc_from_non_null_parts(object, table) }
    }

    /// Fallibly creates the first shared owner using this storage's exact layout.
    ///
    /// Allocation refusal returns `NC_E_OUT_OF_MEMORY` and drops `value`
    /// without publishing an owner. Success uses the ordinary shared cleanup.
    ///
    /// # Safety
    /// T's tables and borrow adapters must match this exact shared storage and
    /// honor the selected interface's call and lifecycle permissions.
    pub unsafe fn try_into_shared<I>(value: T) -> Result<ComArc<I>, NcStatus>
    where
        I: ComInterface + __NcSupportedBy<T>,
    {
        let (class, table) = const { Self::select_table::<I>() };
        let object = Self::try_allocate(value, NcSharedLifetimeState::new(class))?;
        // SAFETY: the initialized allocation transfers the first strong credit.
        Ok(unsafe { ComArc::__nc_from_non_null_parts(object, table) })
    }
}

impl<T: ComObject> __ComBoxedInner<T> {
    /// Creates and transfers the sole owner of initialized boxed storage.
    ///
    /// # Safety
    /// T's static table array must match this exact boxed storage, including its
    /// table, threading and cleanup obligations for the selected interface.
    pub unsafe fn into_exclusive<I>(value: T) -> ComBox<I>
    where
        T: ComExclusiveObject,
        I: ComInterface + __NcSupportedBy<T>,
    {
        let (class, table) = const { Self::select_table::<I>() };
        let object = Self::allocate(value, NcBoxedLifetimeState::new(class));
        // SAFETY: The initialized allocation transfers its sole owner with
        // the exact table from the installed interface table array.
        unsafe { ComBox::__nc_from_non_null_parts(object, table) }
    }

    /// Fallibly creates and transfers the sole owner of initialized boxed storage.
    ///
    /// # Safety
    /// The value's tables and borrow adapters match this exact exclusive storage.
    pub unsafe fn try_into_exclusive<I>(value: T) -> Result<ComBox<I>, NcStatus>
    where
        T: ComExclusiveObject,
        I: ComInterface + __NcSupportedBy<T>,
    {
        let (class, table) = const { Self::select_table::<I>() };
        let object = Self::try_allocate(value, NcBoxedLifetimeState::new(class))?;
        // SAFETY: the initialized allocation transfers the sole owner.
        Ok(unsafe { ComBox::__nc_from_non_null_parts(object, table) })
    }

    /// Projects an existing exclusive borrow onto the initialized boxed value.
    /// Only the implementation's admission hook can refuse the borrow.
    ///
    /// # Safety
    /// A nonnull object identifies this exact live boxed storage. The caller
    /// supplies exclusive target access and retains the borrow source for the lifetime.
    pub unsafe fn borrow_mut<'a>(object: NonNull<c_void>) -> &'a mut T {
        let storage = object.cast::<Self>();
        // SAFETY: the exclusive borrow authorizes a reference to this value slot.
        // The metadata prefix is independent of the value borrow.
        unsafe { (*storage.as_ptr()).value.assume_init_mut() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};

    /// Both typed policies put metadata first and preserve implementation alignment.
    #[test]
    fn layouts_preserve_policy_prefix_and_value_alignment() {
        #[repr(align(64))]
        struct Aligned;

        assert_eq!(offset_of!(__ComSharedInner<Aligned>, control), 0);
        assert_eq!(offset_of!(__ComBoxedInner<Aligned>, control), 0);
        assert_eq!(size_of::<NcSharedLifetimeState>(), 3 * size_of::<usize>());
        assert_eq!(size_of::<NcBoxedLifetimeState>(), size_of::<usize>());
        assert_eq!(offset_of!(__ComSharedInner<Aligned>, value), 64);
        assert_eq!(offset_of!(__ComBoxedInner<Aligned>, value), 64);
    }

    /// Generated admission must expose the very same aligned slot as direct storage access.
    #[cfg(feature = "macros")]
    #[test]
    fn generated_hooks_reborrow_the_initialized_owner_value() {
        use crate::IUnknown;

        #[crate::com_object(interfaces(), neocogi_com = crate, persist = false)]
        #[repr(align(64))]
        struct Shared(u32);

        #[crate::com_object(interfaces(), ownership = exclusive, neocogi_com = crate, persist = false)]
        #[repr(align(64))]
        struct Exclusive(u32);

        let shared = ComArc::<IUnknown>::new(Shared(17));
        let object = NonNull::new(shared.as_raw().object).unwrap();
        // SAFETY: the owner retains this exact shared allocation for both reads.
        let value: &Shared = unsafe { __ComSharedInner::borrow_ref(object) };
        assert_eq!(value.0, 17);
        // SAFETY: the generated hook accesses the same live allocation immutably.
        assert!(core::ptr::eq(value, unsafe { Shared::borrow_abi_ref(object) }.unwrap()));

        let mut owner = ComBox::<IUnknown>::new(Exclusive(23));
        let object = NonNull::new(owner.as_com_mut().as_raw().object).unwrap();
        // SAFETY: each exclusive reborrow ends before the next access to the sole owner's value.
        unsafe {
            let value: &mut Exclusive = __ComBoxedInner::borrow_mut(object);
            value.0 += 1;
            Exclusive::borrow_abi_mut(object).unwrap().0 += 2;
            let read: &Exclusive = __ComBoxedInner::borrow_ref(object);
            assert_eq!(read.0, 26);
            assert!(core::ptr::eq(read, Exclusive::borrow_abi_ref(object).unwrap()));
        }
    }

    /// Projected borrows use the same live value slot through implementation cleanup.
    #[cfg(feature = "std")]
    #[test]
    fn boxed_target_reborrows_and_cleanup_share_one_allocation() {
        use crate::{IUnknownVTable, NcAbiDigest, NcInterfaceId, guid_from_qualified_name};
        use core::{
            cell::Cell,
            sync::atomic::{AtomicUsize, Ordering},
        };
        use std::sync::Arc;

        struct SendAbi(core::convert::Infallible, core::marker::PhantomData<dyn Send>);

        // SAFETY: the static test table advertises this exact identity and
        // dispatches only the common boxed lifecycle on the Send-only Value.
        unsafe impl<S: ?Sized + Send> crate::__NcSupportedBy<S> for SendAbi {}
        unsafe impl ComInterface for SendAbi {
            const INTERFACE_ID: NcInterfaceId = NcInterfaceId::new(guid_from_qualified_name("nc.tests.storage.SendAbi"), NcAbiDigest::from_static(&[0xa3; 32]));
            const THREADING: crate::NcAbiThreadingMode = crate::NcAbiThreadingMode::SendOnly;
            type VTable = IUnknownVTable;
        }

        static SEND_TABLE: IUnknownVTable = IUnknownVTable { interface_id: &SendAbi::INTERFACE_ID };

        struct Value {
            count: Cell<u32>,
            drops: Arc<AtomicUsize>,
        }

        impl Drop for Value {
            fn drop(&mut self) {
                self.drops.fetch_add(1, Ordering::Relaxed);
            }
        }

        // SAFETY: both tables use this exact layout. Cell is Send, and every
        // projected borrow comes from the sole owner.
        unsafe impl ComObject for Value {
            const UNKNOWN_VTABLE: &'static crate::NcObjectUnknownVTable = &crate::NcObjectUnknownVTable::ordinary(concat!(module_path!(), "::Value"));
            const VTABLES: &'static [*const IUnknownVTable] = &[Self::UNKNOWN_VTABLE.as_unknown_ptr(), &SEND_TABLE];

            unsafe fn borrow_abi_ref<'a>(object: NonNull<c_void>) -> Result<&'a Self, NcStatus> {
                // SAFETY: the shared borrow retains this fixture's boxed allocation.
                Ok(unsafe { __ComBoxedInner::<Self>::borrow_ref(object) })
            }
        }

        // SAFETY: the fixture uses the matching boxed layout and one unique owner.
        unsafe impl ComExclusiveObject for Value {
            unsafe fn borrow_abi_mut<'a>(object: NonNull<c_void>) -> Result<&'a mut Self, NcStatus> {
                // SAFETY: the unique owner grants exclusive access for this reborrow.
                Ok(unsafe { __ComBoxedInner::<Self>::borrow_mut(object) })
            }
        }

        let drops = Arc::new(AtomicUsize::new(0));
        let value = Value {
            count: Cell::new(2),
            drops: drops.clone(),
        };
        // SAFETY: these are the exact layout and typed owner implemented above.
        let mut owner = unsafe { __ComBoxedInner::into_exclusive::<SendAbi>(value) };
        let mut projection = owner.query_mut::<SendAbi>().unwrap();
        std::thread::scope(|scope| {
            let mut reborrow = projection.as_com_mut();
            scope.spawn(move || {
                // SAFETY: the scoped reborrow uniquely provides this exact boxed value.
                let value = unsafe { Value::borrow_abi_mut(NonNull::new(reborrow.as_com_mut().as_raw().object).unwrap()) }.unwrap();
                *value.count.get_mut() += 1;
            });
        });
        let read = owner.as_com_ref();
        // SAFETY: the owner's read borrow keeps the same exact value live.
        assert_eq!(
            unsafe { Value::borrow_abi_ref(NonNull::new(read.as_raw().object).unwrap()) }
                .unwrap()
                .count
                .get(),
            3
        );
        assert_eq!(drops.load(Ordering::Relaxed), 0);
        std::thread::spawn(move || drop(owner)).join().unwrap();
        assert_eq!(drops.load(Ordering::Relaxed), 1);
    }
}
