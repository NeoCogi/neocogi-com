//! Independent object writers for graph tests that need custom native behavior.

use core::{ffi::c_void, ptr::NonNull};
use crate::{
    ComArc, ComBox, ComExclusiveObject, ComInterface, ComMut, ComObject, IUnknownVTable, NcObjectUnknownVTable, NcStatus, __ComBoxedInner, __ComSharedInner,
    __NcBoxConstructor, __NcSharedConstructor, __NcSupportedBy,
};
use super::{IObjectWriterAbi, IPersistable, IPersistableVTable, IPersistableVtblFor, ObjectReader, ReadObject};

/// Supplies an independent IPersistable implementation for a test class.
pub trait WriteFixture: ComObject {
    /// Writes through the same ABI scope passed to a generated provider.
    fn write_fixture(&self, writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus>;
}

/// Uses the fixture value's generated schema and an independent writer.
/// The class must declare only IUnknown and IPersistable. BOXED chooses the
/// lifetime backing before allocation.
#[repr(transparent)]
pub struct ManualWriter<T: WriteFixture, const BOXED: bool>(
    /// The value whose saved state the fixture describes.
    pub T,
);

impl<T: WriteFixture, const BOXED: bool> ManualWriter<T, BOXED> {
    /// Recovers the fixture value for assertions about restored state.
    ///
    /// # Safety
    /// A live owner must keep this exact fixture allocation borrowed.
    pub unsafe fn borrow_value<'a>(object: NonNull<c_void>) -> Result<&'a T, NcStatus> {
        // SAFETY: the caller guarantees the same live fixture allocation.
        unsafe { Self::borrow_abi_ref(object) }.map(|fixture| &fixture.0)
    }
}

impl<T: WriteFixture, const BOXED: bool> IPersistable for ManualWriter<T, BOXED> {
    fn write(&self, writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus> {
        self.0.write_fixture(writer)
    }
}

// SAFETY: both backing policies use their own allocator and shared ABI borrow.
// The class table describes the same saved type; slot one uses this exact writer.
unsafe impl<T: WriteFixture, const BOXED: bool> ComObject for ManualWriter<T, BOXED> {
    const UNKNOWN_VTABLE: &'static NcObjectUnknownVTable = T::UNKNOWN_VTABLE;
    const VTABLES: &'static [*const IUnknownVTable] = {
        assert!(T::VTABLES.len() == 2);
        &[
            Self::UNKNOWN_VTABLE.as_unknown_ptr(),
            (&IPersistableVtblFor::<Self>::VTABLE as *const IPersistableVTable).cast(),
        ]
    };

    unsafe fn borrow_abi_ref<'a>(object: NonNull<c_void>) -> Result<&'a Self, NcStatus> {
        // SAFETY: each constructor below supplies the indicated storage.
        unsafe {
            if BOXED {
                __ComBoxedInner::<Self>::borrow_ref(object)
            } else {
                __ComSharedInner::<Self>::borrow_ref(object)
            }
        }
    }
}

impl<T: ReadObject + WriteFixture, const BOXED: bool> ReadObject for ManualWriter<T, BOXED> {
    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        T::read(reader).map(Self)
    }
}

// SAFETY: this specialization uses boxed backing for every constructed owner.
unsafe impl<T: WriteFixture> ComExclusiveObject for ManualWriter<T, true> {
    unsafe fn borrow_abi_mut<'a>(object: NonNull<c_void>) -> Result<&'a mut Self, NcStatus> {
        // SAFETY: the caller grants exclusive access to the live boxed fixture.
        unsafe { __ComBoxedInner::<Self>::borrow_mut(object) }
    }
}

impl<T: WriteFixture> __NcSharedConstructor for ManualWriter<T, false> {
    fn __nc_construct_shared<I: ComInterface + __NcSupportedBy<Self>>(self) -> ComArc<I> {
        // SAFETY: this fixture's shared borrow recovers the same storage.
        unsafe { __ComSharedInner::into_shared(self) }
    }

    fn __nc_try_construct_shared<I: ComInterface + __NcSupportedBy<Self>>(self) -> Result<ComArc<I>, NcStatus> {
        // SAFETY: this fixture's shared borrow recovers the same storage.
        unsafe { __ComSharedInner::try_into_shared(self) }
    }
}

impl<T: WriteFixture> __NcBoxConstructor for ManualWriter<T, true> {
    fn __nc_construct_box<I: ComInterface + __NcSupportedBy<Self>>(self) -> ComBox<I> {
        // SAFETY: this fixture's shared borrow recovers the same boxed storage.
        unsafe { __ComBoxedInner::into_exclusive(self) }
    }

    fn __nc_try_construct_box<I: ComInterface + __NcSupportedBy<Self>>(self) -> Result<ComBox<I>, NcStatus> {
        // SAFETY: this fixture's shared borrow recovers the same boxed storage.
        unsafe { __ComBoxedInner::try_into_exclusive(self) }
    }
}
