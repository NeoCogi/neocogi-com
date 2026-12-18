//! Shared and boxed lifetime algorithms over distinct C allocation headers.
//!
//! Development ABI: these headers and callbacks are provisional, not frozen.
//! See [`crate::NC_COM_ABI_VERSION`] for the current native ABI version.
//!
//! Shared strong counts contain only counts. A boxed prefix carries only implementation
//! metadata. Construction and each ABI ownership contract establish the matching
//! state. No allocation metadata or mutable counter carries a kind tag.
//! Concrete implementation storage and allocator callbacks stay in their owning binary.
//!
//! `proof/ComProof/Shared.lean` describes the count and destruction transitions.
//! Its proof describes each transition after the corresponding atomic operation
//! takes effect. The Rust code supplies the ordering and storage guarantees.
use core::{
    ffi::c_void,
    ptr::NonNull,
    sync::atomic::{AtomicUsize, Ordering, fence},
};
pub use crate::object::IUNKNOWN_VTABLE;
use crate::{ComInterface, IUnknown, IUnknownVTable, NcInterfaceId, NcObjectUnknownVTable, NcStatus, arc::NonNullComRaw};

/// Immutable cleanup callbacks and interface tables for one implementation.
///
/// Both typed lifetime states refer to this record. Their ownership policy is
/// established by construction or the ABI argument/result contract, never by a
/// runtime tag. The implementation pairs these callbacks with its exact concrete storage.
/// Metadata and code remain valid through storage deallocation. Cleanup receives
/// the allocation address, must not unwind and must free in its allocating binary.
/// Every advertised projection fulfills its own signed permissions. The source
/// supplies permission for selection and the selected signature governs access.
/// The immutable lookup remains live through all shared weak operations.
/// A transferable shared owner can trigger value destruction on another thread.
/// A transferable weak owner can trigger deallocation there after destruction.
#[repr(C)]
pub struct NcObjectTypeInfo {
    /// Destroys the initialized value once, before storage is deallocated.
    pub destroy_value: unsafe extern "C" fn(*mut c_void),
    /// Frees storage in its allocating module after value destruction has returned.
    pub deallocate: unsafe extern "C" fn(*mut c_void),
    /// Pointer to the implementation's array of vtable pointers, one per implemented
    /// interface IID. Entry zero points to the whole [`NcObjectUnknownVTable`] through
    /// its `IUnknown` prefix. Every entry stays readable until the allocation is freed.
    pub interfaces: *const *const IUnknownVTable,
    /// Number of vtable pointers in `interfaces`.
    pub interface_count: usize,
}
impl NcObjectTypeInfo {
    /// Reads the owned class metadata behind the standalone `IUnknown` table.
    ///
    /// # Safety
    /// The producer supplies a nonempty, readable catalog. Its first pointer
    /// addresses the whole immutable class table for the returned borrow.
    pub unsafe fn class_table(&self) -> &NcObjectUnknownVTable {
        // SAFETY: the catalog's first pointer was derived from the whole table.
        unsafe { &*(*self.interfaces).cast::<NcObjectUnknownVTable>() }
    }

    /// Returns the allocating module's `IUnknown` vtable at `interfaces[0]`.
    ///
    /// # Safety
    /// The nonempty, immutable array begins with the implementation's live `IUnknown` vtable.
    unsafe fn iunknown_vtable(&self) -> NonNull<IUnknownVTable> {
        unsafe { NonNull::new_unchecked((*self.interfaces).cast_mut()) }
    }
}
// SAFETY: immutable type information grants no mutable application-value access.
unsafe impl Sync for NcObjectTypeInfo {}

/// C allocation header for shared ownership, at offset zero of its storage.
///
/// The strong count is purely numeric: zero is terminal and cannot be promoted.
/// Weak owners keep this header and its metadata alive after value destruction.
/// One implicit weak reference remains until the value destructor has returned.
#[repr(C)]
pub struct NcSharedLifetimeState {
    /// Immutable implementation metadata for this statically selected lifetime state.
    type_info: *const NcObjectTypeInfo,
    /// Number of shared owners; no ownership-kind or reader/writer flag bits.
    strong_count: AtomicUsize,
    /// Explicit weak owners plus the implicit reference through value destruction.
    weak_count: AtomicUsize,
}
impl NcSharedLifetimeState {
    /// Borrows the type metadata kept live by a matching owned allocation.
    ///
    /// # Safety
    /// The caller retains the initialized allocation and its immutable type info.
    pub(crate) unsafe fn type_info(&self) -> &NcObjectTypeInfo {
        // SAFETY: the caller retains this allocation and its type information.
        unsafe { &*self.type_info }
    }

    /// Simulate checked retain exhaustion on one private test allocation.
    /// Restore its actual credit before the fixture drops its sole owner.
    ///
    /// # Safety
    /// The caller holds the unique strong owner with no other users of the
    /// allocation. The callback can borrow it for checked retains only. It
    /// must keep that owner alive throughout and never release or clone it.
    #[cfg(feature = "test-support")]
    #[doc(hidden)]
    pub unsafe fn with_exhausted_strong_count<R>(&self, exercise: impl FnOnce() -> R) -> R {
        /// Restores the original count even if a fixture assertion unwinds.
        struct Restore<'a>(&'a AtomicUsize);
        impl Drop for Restore<'_> {
            fn drop(&mut self) {
                let previous = self.0.swap(1, Ordering::Relaxed);
                assert_eq!(previous, isize::MAX as usize);
            }
        }
        self.strong_count
            .compare_exchange(1, isize::MAX as usize, Ordering::Relaxed, Ordering::Relaxed)
            .expect("test needs exactly one owner");
        let _restore = Restore(&self.strong_count);
        exercise()
    }

    /// Starts one shared owner and one implicit weak reference before publication.
    pub const fn new(type_info: &'static NcObjectTypeInfo) -> Self {
        Self {
            type_info,
            strong_count: AtomicUsize::new(1),
            weak_count: AtomicUsize::new(1),
        }
    }
}

/// C allocation prefix for a boxed owner, at offset zero of its storage.
///
/// Immutable metadata locates the interface table array and implementation cleanup.
/// The sole owner and its live borrows carry value-access and destruction authority.
#[repr(C)]
pub struct NcBoxedLifetimeState {
    /// Exact implementation metadata, retained through synchronous cleanup.
    type_info: *const NcObjectTypeInfo,
}

impl NcBoxedLifetimeState {
    /// Borrows the type metadata kept live by a matching owned allocation.
    ///
    /// # Safety
    /// The caller retains the initialized allocation and its immutable type info.
    pub(crate) unsafe fn type_info(&self) -> &NcObjectTypeInfo {
        // SAFETY: the caller retains this allocation and its type information.
        unsafe { &*self.type_info }
    }

    /// Initializes the metadata prefix for an allocation with one boxed owner.
    pub const fn new(type_info: &'static NcObjectTypeInfo) -> Self {
        Self { type_info }
    }

    /// Consumes the unique owner, destroys its value and frees its storage.
    /// `destroyed_is_terminal` in `proof/ComProof/Boxed.lean` describes the
    /// allocation identity after these implementation callbacks complete.
    ///
    /// # Safety
    /// A nonnull pointer transfers the sole owner of this exact boxed allocation.
    /// All borrows have ended, and the allocating module remains loaded through
    /// both callbacks. The raw pointer avoids protecting a reference across free.
    pub(crate) unsafe fn release(control: NonNull<Self>) {
        let control = control.as_ptr();
        // SAFETY: ownership proves initialized storage and matching static metadata.
        // Copy both callbacks before destruction and deallocation touch the allocation.
        let type_info = unsafe { &*(*control).type_info };
        let destroy = type_info.destroy_value;
        let deallocate = type_info.deallocate;
        unsafe {
            destroy(control.cast());
            deallocate(control.cast());
        }
    }
}

/// Increments an owned numeric counter without wrapping or reviving zero.
///
/// Zero and exhaustion return None before mutation. Infallible owning operations
/// fail-stop. Checked owning operations return a status without gaining a credit.
fn retain(counter: &AtomicUsize) -> Option<usize> {
    let mut current = counter.load(Ordering::Relaxed);
    loop {
        if current == 0 || current >= isize::MAX as usize {
            return None;
        }
        match counter.compare_exchange_weak(current, current + 1, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return Some(current + 1),
            Err(observed) => current = observed,
        }
    }
}

/// Counter exhaustion must terminate through a non-unwinding boundary even for
/// ordinary Rust weak-handle clones. This cold local function is not a C API.
#[cold]
extern "C" fn counter_exhausted() -> ! {
    panic!("COM lifetime counter exhausted or unowned")
}

impl NcSharedLifetimeState {
    /// Adds one shared credit and returns the count at that atomic step.
    ///
    /// # Safety
    /// The caller retains a live shared owner throughout this operation.
    #[inline(never)]
    pub(crate) unsafe fn retain(&self) -> usize {
        retain(&self.strong_count).unwrap_or_else(|| counter_exhausted())
    }

    /// Acquires another strong credit without changing the counter on exhaustion.
    ///
    /// # Safety
    /// A live shared owner keeps this initialized allocation retained.
    pub(crate) unsafe fn try_retain(&self) -> Result<(), NcStatus> {
        retain(&self.strong_count).map(|_| ()).ok_or(crate::NC_E_OUT_OF_RANGE)
    }
}

impl NcSharedLifetimeState {
    /// Consumes one shared credit and returns the count at that atomic step.
    /// Final release destroys the value.
    /// `final_strong_release_starts_destruction` and `destructor_retains_storage`
    /// in `proof/ComProof/Shared.lean` describe the count reaching zero while the
    /// implicit weak reference still retains storage.
    ///
    /// # Safety
    /// A nonnull address transfers one valid owner in the current COM ABI.
    /// The caller must not use that owner after this call. The raw typed pointer
    /// avoids a protected &self argument across final deallocation.
    #[inline(never)]
    pub(crate) unsafe fn release(control: NonNull<Self>) -> usize {
        let object = control.as_ptr().cast::<c_void>();
        let header = unsafe { control.as_ref() };
        let previous = header.strong_count.fetch_sub(1, Ordering::Release);
        assert!(previous > 0, "COM strong release without an owner");
        match previous {
            1 => {
                acquire_final(&header.strong_count);
                // The implicit weak protects storage during reentrant weak-field Drop.
                unsafe { ((*header.type_info).destroy_value)(object) };
                unsafe { Self::weak_release(control) };
                0
            }
            _ => previous - 1,
        }
    }
}

/// Synchronize with prior releases only on the transition to zero. Like
/// Rust's Arc, use an acquire load under ThreadSanitizer because it cannot
/// observe a standalone fence. The zero is terminal, so the load observes
/// the final decrement on this same counter before cleanup begins.
#[inline]
fn acquire_final(counter: &AtomicUsize) {
    if cfg!(neocogi_com_tsan) {
        counter.load(Ordering::Acquire);
    } else {
        fence(Ordering::Acquire);
    }
}

/// Decrements numeric weak ownership and synchronizes final implementation cleanup.
/// A nonfinal releaser uses only the local count after the decrement. Another
/// thread may then release the last weak and free the allocation before this returns.
fn release_weak_count(count: &AtomicUsize) -> bool {
    let previous = count.fetch_sub(1, Ordering::Release);
    assert!(previous > 0, "COM weak release without an owner");
    if previous == 1 {
        acquire_final(count);
        true
    } else {
        false
    }
}

/// Selects an exact interface table from the allocation's immutable metadata.
///
/// # Safety
/// Metadata and every table remain valid through this lookup.
unsafe fn try_cast(info: &NcObjectTypeInfo, requested: &NcInterfaceId) -> Result<NonNull<IUnknownVTable>, NcStatus> {
    let tables = unsafe { core::slice::from_raw_parts(info.interfaces, info.interface_count) };
    let table = unsafe { crate::__nc_find_interface(tables, requested) }?;
    // SAFETY: every pointer in `info.interfaces` is non-null and remains live.
    Ok(unsafe { NonNull::new_unchecked(table.cast_mut()) })
}

impl NcSharedLifetimeState {
    /// Reads the allocating module's `IUnknown` vtable from `interfaces[0]`.
    ///
    /// # Safety
    /// A strong or weak reference keeps the type information and its vtables live.
    pub(crate) unsafe fn iunknown_vtable(&self) -> NonNull<IUnknownVTable> {
        unsafe { (*self.type_info).iunknown_vtable() }
    }

    /// Looks up an exact interface under an established shared storage proof.
    /// The caller supplies shared backing. Lookup reads the implementation’s interface table entries.
    ///
    /// # Safety
    /// The matching shared allocation retains valid metadata/tables through lookup.
    #[inline(never)]
    pub(crate) unsafe fn try_cast(&self, requested: &NcInterfaceId) -> Result<NonNull<IUnknownVTable>, NcStatus> {
        unsafe { try_cast(&*self.type_info, requested) }
    }
}

impl NcSharedLifetimeState {
    /// Acquires a strong credit if the value is still live.
    ///
    /// # Safety
    /// The nonnull pointer is genuine shared storage retained by a weak token
    /// throughout this operation. Metadata/code and threading proofs remain valid.
    #[inline(never)]
    unsafe fn try_retain_live(control: NonNull<Self>) -> bool {
        let header = unsafe { control.as_ref() };
        let mut count = header.strong_count.load(Ordering::Relaxed);
        loop {
            if count == 0 {
                return false;
            }
            if count >= isize::MAX as usize {
                counter_exhausted();
            }
            match header
                .strong_count
                .compare_exchange_weak(count, count + 1, Ordering::Acquire, Ordering::Relaxed)
            {
                Ok(_) => break,
                Err(observed) => count = observed,
            }
        }
        // Test-only scheduling models another owner's release after the acquire
        // and before negotiation. It adds no callback or state to production.
        #[cfg(test)]
        tests::RELEASE_OWNER_AFTER_PROMOTION.with(|release| {
            if release.replace(false) {
                unsafe { Self::release(control) };
            }
        });
        true
    }

    /// Selects a table after acquiring a strong credit. An expired weak owner
    /// skips selection. A lookup error releases that provisional credit.
    ///
    /// # Safety
    /// A live weak token retains the shared control, immutable tables and code.
    /// The selector returns the exact requested table or a lookup error and
    /// must complete without unwinding while the provisional credit is held.
    pub(crate) unsafe fn upgrade(
        control: NonNull<Self>,
        select_table: impl FnOnce(&Self) -> Result<NonNull<IUnknownVTable>, NcStatus>,
    ) -> Result<Option<NonNullComRaw<IUnknown>>, NcStatus> {
        if !unsafe { Self::try_retain_live(control) } {
            return Ok(None);
        }
        match select_table(unsafe { control.as_ref() }) {
            Ok(vtable) => Ok(Some(NonNullComRaw { object: control.cast(), vtable })),
            Err(status) => {
                // This acquired owner may now be final. Consume a raw pointer,
                // preserving the implicit weak through the entire destructor.
                unsafe { Self::release(control) };
                Err(status)
            }
        }
    }
}

/// Tries an exclusive interface cast, returning its table without retaining ownership.
///
/// # Safety
/// A nonnull pointer identifies genuine, initialized boxed storage with matching
/// metadata and tables retained by an owner or live borrow through the call.
/// Construction or the declared ABI slot supplies boxed backing.
pub(crate) unsafe fn try_box_cast<T: ComInterface + ?Sized>(control: NonNull<NcBoxedLifetimeState>) -> Result<NonNull<IUnknownVTable>, NcStatus> {
    // SAFETY: the caller supplies the live boxed prefix.
    let header = unsafe { control.as_ref() };
    // SAFETY: retained boxed storage keeps its metadata and interface tables live.
    let info = unsafe { &*header.type_info };
    if const { T::INTERFACE_ID.const_eq(IUnknown::INTERFACE_ID) } {
        return Ok(unsafe { info.iunknown_vtable() });
    }
    unsafe { try_cast(info, &T::INTERFACE_ID) }
}

impl NcSharedLifetimeState {
    /// Adds one weak storage reference without accessing or retaining the value.
    ///
    /// # Safety
    /// The matching allocation, metadata and code are retained by a live owner
    /// or weak token throughout this call. Policy was established before entry.
    #[inline(never)]
    pub(crate) unsafe fn weak_retain(&self) {
        retain(&self.weak_count).unwrap_or_else(|| counter_exhausted());
    }

    /// Acquires another weak credit without changing the counter on exhaustion.
    ///
    /// # Safety
    /// A live shared or weak owner keeps the shared header retained.
    pub(crate) unsafe fn try_weak_retain(&self) -> Result<(), NcStatus> {
        retain(&self.weak_count).map(|_| ()).ok_or(crate::NC_E_OUT_OF_RANGE)
    }

    /// Consumes one matching weak reference, freeing storage on the final release.
    /// `reclaimed_has_no_successful_step` in `proof/ComProof/Shared.lean`
    /// describes the state where this last storage anchor has been released.
    ///
    /// # Safety
    /// A nonnull pointer transfers one valid weak token of this policy. Final
    /// release requires that value destruction has returned. Metadata/code remain
    /// valid through implementation-local deallocation; do not access storage afterwards.
    /// The pointer argument avoids protecting a reference across its deallocation.
    #[inline(never)]
    pub(crate) unsafe fn weak_release(control: NonNull<Self>) {
        let control = control.as_ptr();
        // The final releaser ends its own counter access before calling deallocate.
        if release_weak_count(unsafe { &(*control).weak_count }) {
            let deallocate = unsafe { (*(*control).type_info).deallocate };
            unsafe { deallocate(control.cast()) };
        }
    }
}

#[cfg(test)]
mod tests;
