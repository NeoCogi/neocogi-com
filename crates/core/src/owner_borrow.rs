//! Call-scoped capabilities borrowed from the three owning COM handle types.

use core::{ffi::c_void, marker::PhantomData, ptr::NonNull};

use crate::{
    ComArc, ComBox, ComInterface, ComRaw, ComRef, ComWeak, IUnknown, NC_E_POINTER, NcRawSharedBorrow, NcSharedWeakRaw, NcStatus, __NcSupportedBy,
    arc::{NonNullComRaw, raw::validate_present_table},
    lifetime::{NcBoxedLifetimeState, NcObjectTypeInfo, NcSharedLifetimeState, try_box_cast},
};

/// A read-only borrow of a live shared owner, permitting a checked retain.
///
/// ```compile_fail
/// use neocogi_com::{ComArc, IUnknown, SharedBorrow};
/// fn escape(owner: ComArc<IUnknown>) -> SharedBorrow<'static, IUnknown> {
///     SharedBorrow::from_arc(&owner)
/// }
/// ```
pub struct SharedBorrow<'call, I: ComInterface + ?Sized> {
    raw: NonNullComRaw<I>,
    lifetime: PhantomData<&'call ComArc<I>>,
}

// SAFETY: both moving and sharing this borrow may manufacture an owner. The
// signed interface must authorize the same cross-thread operations as ComArc.
unsafe impl<I: ComInterface + Send + Sync + ?Sized> Send for SharedBorrow<'_, I> {}
unsafe impl<I: ComInterface + Send + Sync + ?Sized> Sync for SharedBorrow<'_, I> {}

impl<'call, I: ComInterface + ?Sized> SharedBorrow<'call, I> {
    /// Borrows the owner and its existing exact callable view.
    pub fn from_arc(owner: &'call ComArc<I>) -> Self {
        Self {
            raw: owner.as_shared_borrow().raw,
            lifetime: PhantomData,
        }
    }

    /// Checks the required shared-owner call slot while preserving an exact alternate table.
    ///
    /// # Safety
    /// A present pair has genuine shared backing and a live strong credit retained
    /// for the call. Its readable table describes the granted shared access and
    /// worker permissions. The selected callable table, identity metadata and
    /// implementation code must remain live for every owner retained from this
    /// borrow, including when the incoming table is an alternate exact view.
    #[doc(hidden)]
    pub unsafe fn try_from_raw(raw: NcRawSharedBorrow<I>) -> Result<Self, NcStatus> {
        let raw = NonNullComRaw::new(raw.view).ok_or(NC_E_POINTER)?;
        unsafe { validate_present_table(raw.vtable.cast(), &I::INTERFACE_ID) }?;
        Ok(Self { raw, lifetime: PhantomData })
    }

    /// Supplies a shared raw call slot valid through this borrow.
    pub fn as_raw(&self) -> NcRawSharedBorrow<I> {
        NcRawSharedBorrow { view: self.raw.as_raw() }
    }

    /// The original shared allocation address, for identity comparisons.
    pub fn allocation_key(&self) -> NonNull<c_void> {
        self.raw.object
    }

    /// Borrows immutable class metadata while the shared owner keeps it live.
    pub fn type_info(&self) -> &NcObjectTypeInfo {
        // SAFETY: the owning borrow retains the genuine shared header.
        unsafe { self.header().type_info() }
    }

    /// Selects an exact owner borrow without acquiring a strong credit.
    pub fn project<U: ComInterface + __NcSupportedBy<I>>(&self) -> Result<SharedBorrow<'_, U>, NcStatus> {
        // SAFETY: this borrow retains the shared allocation and exact source view.
        let raw = unsafe { crate::arc::select_shared::<I, U>(self.raw) }?;
        Ok(SharedBorrow { raw, lifetime: PhantomData })
    }

    /// Selects an exact read-only method borrow without acquiring a strong credit.
    pub fn query_ref<U: ComInterface + __NcSupportedBy<I>>(&self) -> Result<ComRef<'_, U>, NcStatus> {
        // SAFETY: this borrow retains the shared allocation and exact source view.
        let raw = unsafe { crate::arc::select_shared::<I, U>(self.raw) }?;
        // SAFETY: the source keeps its owner live and the selected table is exact.
        Ok(unsafe { ComRef::from_present_borrowed(raw) })
    }

    /// Retains exactly one strong credit or returns its exhaustion error.
    pub fn try_retain(&self) -> Result<ComArc<I>, NcStatus> {
        // SAFETY: this borrow keeps the genuine shared header and existing credit live.
        unsafe { self.header().try_retain() }?;
        Ok(unsafe { ComArc::__nc_from_non_null_parts(self.raw.object, self.raw.vtable) })
    }

    /// Selects an exact weak marker and tries to retain one weak credit.
    pub fn try_downgrade<U: ComInterface + __NcSupportedBy<I>>(&self) -> Result<ComWeak<U>, NcStatus> {
        // SAFETY: this borrow retains the shared allocation and exact source view.
        unsafe { crate::arc::select_shared::<I, U>(self.raw) }?;
        // SAFETY: selection and the original strong credit establish the weak token.
        unsafe { self.header().try_weak_retain() }?;
        Ok(unsafe { ComWeak::from_present_owned(self.raw.object.cast()) })
    }

    /// The call's strong credit keeps the shared header readable.
    fn header(&self) -> &NcSharedLifetimeState {
        unsafe { self.raw.object.cast::<NcSharedLifetimeState>().as_ref() }
    }
}

/// A borrow of a weak credit, including a token whose value has expired.
///
/// ```compile_fail
/// use neocogi_com::{ComWeak, IUnknown, WeakBorrow};
/// fn escape(owner: ComWeak<IUnknown>) -> WeakBorrow<'static, IUnknown> {
///     WeakBorrow::from_weak(&owner)
/// }
/// ```
pub struct WeakBorrow<'call, I: ComInterface + ?Sized> {
    control: NonNull<NcSharedLifetimeState>,
    lifetime: PhantomData<&'call ComWeak<I>>,
}

// SAFETY: retaining from this borrow yields an owned weak token with the same
// signed permissions. Send and Sync therefore match ComWeak.
unsafe impl<I: ComInterface + Send + Sync + ?Sized> Send for WeakBorrow<'_, I> {}
unsafe impl<I: ComInterface + Send + Sync + ?Sized> Sync for WeakBorrow<'_, I> {}

impl<'call, I: ComInterface + ?Sized> WeakBorrow<'call, I> {
    /// Borrows the original control pointer without accessing the value.
    pub fn from_weak(owner: &'call ComWeak<I>) -> Self {
        Self {
            control: owner.as_weak_borrow().control,
            lifetime: PhantomData,
        }
    }

    /// Checks a required weak slot and confirms its exact marker through the catalog.
    ///
    /// # Safety
    /// A nonnull pointer is genuine shared backing and a live weak credit retains
    /// its storage and metadata for the call. Successful imports may acquire
    /// a weak credit and use the signed lifecycle permissions of the declared slot.
    #[doc(hidden)]
    pub unsafe fn try_from_raw(raw: NcSharedWeakRaw) -> Result<Self, NcStatus> {
        let control = NonNull::new(raw.control).ok_or(NC_E_POINTER)?;
        if !const { I::INTERFACE_ID.const_eq(IUnknown::INTERFACE_ID) } {
            unsafe { control.as_ref().try_cast(&I::INTERFACE_ID) }?;
        }
        Ok(Self { control, lifetime: PhantomData })
    }

    /// Supplies the weak raw slot while the source credit stays live.
    pub fn as_raw(&self) -> NcSharedWeakRaw {
        NcSharedWeakRaw { control: self.control.as_ptr() }
    }

    /// The same allocation address used by a shared owner of this value.
    pub fn allocation_key(&self) -> NonNull<c_void> {
        self.control.cast()
    }

    /// Selects an exact weak borrow, without promotion or another weak credit.
    pub fn project<U: ComInterface + __NcSupportedBy<I>>(&self) -> Result<WeakBorrow<'_, U>, NcStatus> {
        if !const { I::INTERFACE_ID.const_eq(U::INTERFACE_ID) || U::INTERFACE_ID.const_eq(IUnknown::INTERFACE_ID) } {
            // SAFETY: the caller's existing weak token keeps the catalog live.
            unsafe { self.control.as_ref().try_cast(&U::INTERFACE_ID) }?;
        }
        Ok(WeakBorrow {
            control: self.control,
            lifetime: PhantomData,
        })
    }

    /// Selects an exact interface and retains one weak credit without promotion.
    pub fn try_query<U: ComInterface + __NcSupportedBy<I>>(&self) -> Result<ComWeak<U>, NcStatus> {
        let source = self.project::<U>()?;
        // SAFETY: the existing credit keeps the control and selected table live.
        unsafe { source.control.as_ref().try_weak_retain() }?;
        Ok(unsafe { ComWeak::from_present_owned(source.control) })
    }
}

/// Native input pair borrowed specifically from an exclusive owner.
#[repr(transparent)]
pub struct NcRawBoxedBorrow<I: ComInterface + ?Sized> {
    /// Exact read-only method view live under the borrowed exclusive owner.
    pub view: ComRaw<I>,
}

/// A read-only call borrow of an exclusive owner.
///
/// ```compile_fail
/// use neocogi_com::{BoxBorrow, ComArc, IUnknown};
/// fn wrong_owner(owner: &ComArc<IUnknown>) -> BoxBorrow<'_, IUnknown> {
///     BoxBorrow::from_box(owner)
/// }
/// ```
pub struct BoxBorrow<'call, I: ComInterface + ?Sized> {
    raw: NonNullComRaw<I>,
    lifetime: PhantomData<&'call ComBox<I>>,
}

// SAFETY: this borrow only provides shared method access. The interface's
// signed Sync permission permits that access on a worker.
unsafe impl<I: ComInterface + Sync + ?Sized> Send for BoxBorrow<'_, I> {}
unsafe impl<I: ComInterface + Sync + ?Sized> Sync for BoxBorrow<'_, I> {}

impl<'call, I: ComInterface + ?Sized> BoxBorrow<'call, I> {
    /// Borrows the live box without moving its sole ownership credit.
    pub fn from_box(owner: &'call ComBox<I>) -> Self {
        Self {
            raw: owner.non_null_pair(),
            lifetime: PhantomData,
        }
    }

    /// Checks an exact read-only call slot whose source is a boxed owner.
    ///
    /// # Safety
    /// A present pair grants shared access to genuine initialized boxed storage
    /// retained for the call. The supplied table and identity are readable and
    /// the producer supplies its signed worker and borrow permissions.
    #[doc(hidden)]
    pub unsafe fn try_from_raw(source: NcRawBoxedBorrow<I>) -> Result<Self, NcStatus> {
        let raw = NonNullComRaw::new(source.view).ok_or(NC_E_POINTER)?;
        unsafe { validate_present_table(raw.vtable.cast(), &I::INTERFACE_ID) }?;
        Ok(Self { raw, lifetime: PhantomData })
    }

    /// Supplies the raw pair while the immutable owning borrow stays live.
    pub fn as_raw(&self) -> NcRawBoxedBorrow<I> {
        NcRawBoxedBorrow { view: self.raw.as_raw() }
    }

    /// Borrows immutable class metadata while the boxed owner remains live.
    pub fn type_info(&self) -> &NcObjectTypeInfo {
        // SAFETY: a genuine borrowed box keeps its header and type info live.
        unsafe { self.raw.object.cast::<NcBoxedLifetimeState>().as_ref().type_info() }
    }

    /// Selects an exact boxed borrow without changing the box's ownership.
    pub fn project<U: ComInterface + __NcSupportedBy<I>>(&self) -> Result<BoxBorrow<'_, U>, NcStatus> {
        let vtable = if const { I::INTERFACE_ID.const_eq(U::INTERFACE_ID) } {
            self.raw.vtable.cast()
        } else {
            // SAFETY: the source keeps the boxed header and its table catalog live.
            unsafe { try_box_cast::<U>(self.raw.object.cast()) }?.cast()
        };
        Ok(BoxBorrow {
            raw: NonNullComRaw { object: self.raw.object, vtable },
            lifetime: PhantomData,
        })
    }

    /// Provides ordinary shared method access for this call borrow.
    pub fn as_com_ref(&self) -> ComRef<'_, I> {
        // SAFETY: the owning borrow keeps the supplied exact view live.
        unsafe { ComRef::from_present_borrowed(self.raw) }
    }
}
