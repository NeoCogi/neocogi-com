// Generated from core/schemas/neocogi/com/persistence/objects.ncidl.
// Regenerate: NC_UPDATE_PERSISTENCE_BINDINGS=1 cargo test -p neocogi-idl persistence_bindings_match_idl

/// IDL source: `neocogi/com/persistence/objects.ncidl:2:46` (module `neocogi.com.persistence`).
pub use crate::serialization::{
    IDeserializer, IDeserializerAbi, IDeserializerVTable, IDeserializerWrapper,
};
/// IDL source: `neocogi/com/persistence/objects.ncidl:2:33` (module `neocogi.com.persistence`).
pub use crate::serialization::{
    ISerializer, ISerializerAbi, ISerializerVTable, ISerializerWrapper,
};
/// Stable logical identity of this generated contract module.
pub const MODULE_ID: crate::NcGuid = crate::NcGuid::from_fields(
    3545662286u32,
    20204u16,
    22946u16,
    [140u8, 82u8, 62u8, 53u8, 229u8, 28u8, 242u8, 16u8],
);
/// Transitive canonical ABI fingerprint of this generated module.
pub const ABI_FINGERPRINT: [::core::primitive::u8; 32] = [
    214u8, 133u8, 50u8, 60u8, 251u8, 162u8, 4u8, 5u8, 82u8, 176u8, 8u8, 12u8, 34u8,
    109u8, 46u8, 29u8, 38u8, 163u8, 27u8, 24u8, 74u8, 170u8, 65u8, 231u8, 78u8, 77u8,
    160u8, 84u8, 64u8, 63u8, 106u8, 186u8,
];
/// Exact dotted module name derived from the normalized IDL path.
pub const MODULE_NAME: &::core::primitive::str = "neocogi.com.persistence";
/// Constructs fields from the current object body in a bounded restore session.
/// IDL source: `neocogi/com/persistence/objects.ncidl:26:11` (module `neocogi.com.persistence`).
pub trait IObjectReader: crate::serialization::IDeserializer {
    /// Retrieves an owner of an earlier shared definition.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:28:8` (module `neocogi.com.persistence`).
    fn read_arc(
        &mut self,
    ) -> ::core::result::Result<crate::ComArc<crate::IUnknown>, crate::NcStatus>;
    /// Constructs and returns an inline exclusive owner.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:30:8` (module `neocogi.com.persistence`).
    fn read_box(
        &mut self,
    ) -> ::core::result::Result<crate::ComBox<crate::IUnknown>, crate::NcStatus>;
    /// Binds a weak field once all of the shared definitions are available.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:32:8` (module `neocogi.com.persistence`).
    fn read_weak_into(
        &mut self,
        assignment: crate::SharedBorrow<'_, self::IWeakAssignmentAbi>,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Provides an optional caller-supplied construction capability.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:34:8` (module `neocogi.com.persistence`).
    fn construction_context(
        &mut self,
    ) -> ::core::result::Result<
        ::core::option::Option<crate::ComArc<crate::IUnknown>>,
        crate::NcStatus,
    >;
}
///Interface marker for [`IObjectReader`]; handles carry its object/table pair.
pub struct IObjectReaderAbi {
    _never: ::core::convert::Infallible,
    _worker_traits: ::core::marker::PhantomData<*mut ()>,
}
unsafe impl<__NcSource: ?Sized> crate::__NcSupportedBy<__NcSource> for IObjectReaderAbi {}
#[repr(C)]
///C-compatible vtable for [`IObjectReader`].
pub struct IObjectReaderVTable {
    /// Complete inherited table selected by the checked base marker.
    /// The implementation constructor must produce this exact associated type.
    pub base: <crate::serialization::IDeserializerAbi as crate::ComInterface>::VTable,
    /// Retrieves an owner of an earlier shared definition.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:28:8` (module `neocogi.com.persistence`).
    ///Raw COM ABI vtable slot for [`IObjectReader::read_arc`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///On success, `out` receives `crate :: ComArc < crate :: IUnknown >` for `crate :: ComArc < crate :: IUnknown >`. The caller receives one shared owner and releases it when finished.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub read_arc: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ComArc<crate::IUnknown>,
    ) -> crate::NcStatus,
    /// Constructs and returns an inline exclusive owner.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:30:8` (module `neocogi.com.persistence`).
    ///Raw COM ABI vtable slot for [`IObjectReader::read_box`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///On success, `out` receives `crate :: ComBox < crate :: IUnknown >` for `crate :: ComBox < crate :: IUnknown >`. The caller receives the sole exclusive owner; interface queries cannot duplicate it.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub read_box: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ComBox<crate::IUnknown>,
    ) -> crate::NcStatus,
    /// Binds a weak field once all of the shared definitions are available.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:32:8` (module `neocogi.com.persistence`).
    ///Raw COM ABI vtable slot for [`IObjectReader::read_weak_into`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `assignment` uses ABI storage `crate :: NcRawSharedBorrow < self :: IWeakAssignmentAbi >` for `crate :: SharedBorrow < '_ , self :: IWeakAssignmentAbi >`. Supply a complete exact shared owner pair. Keep the original strong reference live during the call and its selected table, metadata and code live for all owners retained from this borrow.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub read_weak_into: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0: crate::NcRawSharedBorrow<self::IWeakAssignmentAbi>,
    ) -> crate::NcStatus,
    /// Provides an optional caller-supplied construction capability.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:34:8` (module `neocogi.com.persistence`).
    ///Raw COM ABI vtable slot for [`IObjectReader::construction_context`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///On success, `out` receives `crate :: NcRawSharedOwner < crate :: IUnknown >` for `:: core :: option :: Option < crate :: ComArc < crate :: IUnknown > >`. Two non-null pointers transfer one shared owner of the exact interface. Two null pointers denote absence and still complete companion outputs.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub construction_context: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcRawSharedOwner<crate::IUnknown>,
    ) -> crate::NcStatus,
}
unsafe impl crate::ComInterface for IObjectReaderAbi {
    const IID: crate::NcGuid = crate::NcGuid {
        data1: 3947801162u32,
        data2: 61580u16,
        data3: 22474u16,
        data4: [159u8, 125u8, 96u8, 180u8, 134u8, 130u8, 252u8, 88u8],
    };
    const INTERFACE_ID: crate::NcInterfaceId = crate::NcInterfaceId::new(
        crate::NcGuid {
            data1: 3947801162u32,
            data2: 61580u16,
            data3: 22474u16,
            data4: [159u8, 125u8, 96u8, 180u8, 134u8, 130u8, 252u8, 88u8],
        },
        IObjectReaderAbi::ABI_SIGNATURE,
    );
    type VTable = IObjectReaderVTable;
    const THREADING: crate::NcAbiThreadingMode = crate::NcAbiThreadingMode::LocalOnly;
}
#[repr(transparent)]
///Borrowed Rust method wrapper for [`IObjectReader`].
pub struct IObjectReaderWrapper {
    /// Object and method-table pointers borrowed from the caller's live handle.
    __nc_pointer: crate::ComInterfacePointer<IObjectReaderAbi>,
}
unsafe impl crate::ComRustInterface for IObjectReaderAbi {
    type Wrapper = IObjectReaderWrapper;
    const __NC_INTERFACE_CHAIN: &'static [&'static crate::NcInterfaceDescriptor] = &Self::INTERFACE_CHAIN;
    fn __nc_wrapper_ref(pointer: &crate::ComInterfacePointer<Self>) -> &Self::Wrapper {
        unsafe { &*(::core::ptr::from_ref(pointer) as *const IObjectReaderWrapper) }
    }
    fn __nc_wrapper_mut(
        pointer: &mut crate::ComInterfacePointer<Self>,
    ) -> &mut Self::Wrapper {
        unsafe { &mut *(::core::ptr::from_mut(pointer) as *mut IObjectReaderWrapper) }
    }
}
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_arg_0, identity as __nc_this_0, identity as __nc_status_0,
        identity as __nc_result_0, identity as __nc_out_0, identity as __nc_this_1,
        identity as __nc_status_1, identity as __nc_result_1, identity as __nc_out_1,
        identity as __nc_this_2, identity as __nc_status_2, identity as __nc_result_2,
        identity as __nc_this_3, identity as __nc_status_3, identity as __nc_result_3,
        identity as __nc_out_3,
    };
    impl IObjectReaderWrapper {
        /// Retrieves an owner of an earlier shared definition.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:28:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IObjectReader::read_arc`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `crate :: ComArc < crate :: IUnknown >`. The caller receives one shared owner and releases it when finished.
        pub fn read_arc(
            &mut self,
        ) -> ::core::result::Result<crate::ComArc<crate::IUnknown>, crate::NcStatus> {
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                crate::ComArc<crate::IUnknown>,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            let __nc_status_0 = unsafe {
                ((*__nc_this_0.vtable)
                    .read_arc)(__nc_this_0.object, __nc_out_0.as_mut_ptr())
            };
            if __nc_status_0.is_err() {
                return ::core::result::Result::Err(__nc_status_0);
            }
            let __nc_result_0 = unsafe { __nc_out_0.assume_init() };
            ::core::result::Result::Ok(__nc_result_0)
        }
        /// Constructs and returns an inline exclusive owner.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:30:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IObjectReader::read_box`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `crate :: ComBox < crate :: IUnknown >`. The caller receives the sole exclusive owner; interface queries cannot duplicate it.
        pub fn read_box(
            &mut self,
        ) -> ::core::result::Result<crate::ComBox<crate::IUnknown>, crate::NcStatus> {
            let mut __nc_out_1 = ::core::mem::MaybeUninit::<
                crate::ComBox<crate::IUnknown>,
            >::uninit();
            let __nc_this_1 = self.__nc_pointer.as_raw();
            let __nc_status_1 = unsafe {
                ((*__nc_this_1.vtable)
                    .read_box)(__nc_this_1.object, __nc_out_1.as_mut_ptr())
            };
            if __nc_status_1.is_err() {
                return ::core::result::Result::Err(__nc_status_1);
            }
            let __nc_result_1 = unsafe { __nc_out_1.assume_init() };
            ::core::result::Result::Ok(__nc_result_1)
        }
        /// Binds a weak field once all of the shared definitions are available.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:32:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IObjectReader::read_weak_into`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `assignment` supplies a call-scoped `SharedBorrow` while the original credit remains with its owner.
        ///
        ///On success, returns `()`.
        pub fn read_weak_into(
            &mut self,
            __nc_arg_0: crate::SharedBorrow<'_, self::IWeakAssignmentAbi>,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_this_2 = self.__nc_pointer.as_raw();
            let __nc_status_2 = unsafe {
                ((*__nc_this_2.vtable)
                    .read_weak_into)(__nc_this_2.object, __nc_arg_0.as_raw())
            };
            if __nc_status_2.is_err() {
                return ::core::result::Result::Err(__nc_status_2);
            }
            let __nc_result_2 = ();
            ::core::result::Result::Ok(__nc_result_2)
        }
        /// Provides an optional caller-supplied construction capability.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:34:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IObjectReader::construction_context`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `:: core :: option :: Option < crate :: ComArc < crate :: IUnknown > >`. A present result carries one shared owner.
        pub fn construction_context(
            &mut self,
        ) -> ::core::result::Result<
            ::core::option::Option<crate::ComArc<crate::IUnknown>>,
            crate::NcStatus,
        > {
            let mut __nc_out_3 = ::core::mem::MaybeUninit::<
                crate::NcRawSharedOwner<crate::IUnknown>,
            >::uninit();
            let __nc_this_3 = self.__nc_pointer.as_raw();
            let __nc_status_3 = unsafe {
                ((*__nc_this_3.vtable)
                    .construction_context)(__nc_this_3.object, __nc_out_3.as_mut_ptr())
            };
            if __nc_status_3.is_err() {
                return ::core::result::Result::Err(__nc_status_3);
            }
            let __nc_result_3 = unsafe {
                crate::ComArc::from_optional_raw(__nc_out_3.assume_init())
            };
            ::core::result::Result::Ok(__nc_result_3)
        }
    }
    impl ::core::ops::Deref for IObjectReaderWrapper {
        type Target = <crate::serialization::IDeserializerAbi as crate::ComRustInterface>::Wrapper;
        fn deref(&self) -> &Self::Target {
            <crate::serialization::IDeserializerAbi as crate::ComRustInterface>::__nc_wrapper_ref(unsafe {
                self.__nc_pointer.prefix::<crate::serialization::IDeserializerAbi>()
            })
        }
    }
    impl ::core::ops::DerefMut for IObjectReaderWrapper {
        fn deref_mut(&mut self) -> &mut Self::Target {
            <crate::serialization::IDeserializerAbi as crate::ComRustInterface>::__nc_wrapper_mut(unsafe {
                self.__nc_pointer.prefix_mut::<crate::serialization::IDeserializerAbi>()
            })
        }
    }
};
impl IObjectReaderAbi {
    ///Canonical validation form of this interface's typed ABI contract.
    pub const ABI_SIGNATURE: crate::NcAbiDigest = crate::NcAbiDigest::from_static(
        b"N\xEC\xE1\t\xD8_8\xD9[:6\xAD\x0E\x17<s\xBB6@\xD3\x03\x92\x13\xD0\x986?\xAEj\x86\x04T",
    );
    ///Static descriptors for this interface's ABI methods.
    pub const METHOD_DESCRIPTORS: [crate::NcMethodDescriptor; 4usize] = [
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("read_arc"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(crate::NcAbiPassing::ComArcOut {
                    mode: <crate::IUnknown as crate::ComInterface>::THREADING,
                }),
                ty: crate::NcAbiTypeDescriptor::from_interface(
                    <crate::IUnknown as crate::ComInterface>::INTERFACE_ID,
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("read_box"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(crate::NcAbiPassing::ComBoxOut {
                    mode: <crate::IUnknown as crate::ComInterface>::THREADING,
                }),
                ty: crate::NcAbiTypeDescriptor::from_interface(
                    <crate::IUnknown as crate::ComInterface>::INTERFACE_ID,
                ),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("read_weak_into"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("assignment"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(crate::NcAbiPassing::SharedOwnerBorrow {
                        mode: <self::IWeakAssignmentAbi as crate::ComInterface>::THREADING,
                    }),
                    ty: crate::NcAbiTypeDescriptor::from_interface(
                        <self::IWeakAssignmentAbi as crate::ComInterface>::INTERFACE_ID,
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("construction_context"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(crate::NcAbiPassing::OptionalComArcOut {
                    mode: <crate::IUnknown as crate::ComInterface>::THREADING,
                }),
                ty: crate::NcAbiTypeDescriptor::from_interface(
                    <crate::IUnknown as crate::ComInterface>::INTERFACE_ID,
                ),
            },
        },
    ];
    ///Static ABI descriptor for this interface.
    pub const INTERFACE_DESCRIPTOR: crate::NcInterfaceDescriptor = crate::NcInterfaceDescriptor {
        interface_id: <Self as crate::ComInterface>::IID,
        qualified_name: crate::NcStaticUtf8::from_static(
            "neocogi.com.persistence.IObjectReader",
        ),
        abi_signature: Self::ABI_SIGNATURE,
        base: <crate::serialization::IDeserializerAbi as crate::ComInterface>::INTERFACE_ID,
        method_count: 4u32,
        methods: Self::METHOD_DESCRIPTORS.as_ptr(),
    };
    /// Distinct projections in derived-first, declared-parent order.
    /// Shared ancestors occur once; repeated identities must have the same ABI.
    pub const INTERFACE_CHAIN: [&'static crate::NcInterfaceDescriptor; 2usize] = [
        &Self::INTERFACE_DESCRIPTOR,
        crate::serialization::IDeserializerAbi::INTERFACE_CHAIN[0usize],
    ];
}
impl IObjectReaderAbi {
    #[doc(hidden)]
    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [
        82u8, 234u8, 11u8, 185u8, 56u8, 137u8, 57u8, 42u8, 190u8, 224u8, 194u8, 193u8,
        218u8, 3u8, 191u8, 49u8, 200u8, 134u8, 252u8, 115u8, 217u8, 16u8, 159u8, 229u8,
        106u8, 214u8, 152u8, 201u8, 110u8, 57u8, 240u8, 224u8,
    ];
}
/// One call-scoped object body. Inherited value slots use the same exclusive gate.
/// IDL source: `neocogi/com/persistence/objects.ncidl:12:11` (module `neocogi.com.persistence`).
pub trait IObjectWriter: crate::serialization::ISerializer {
    /// Opens the current concrete object's field record.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:14:8` (module `neocogi.com.persistence`).
    fn begin_object(
        &mut self,
        fields: ::core::primitive::u32,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Completes the current object's field record.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:16:8` (module `neocogi.com.persistence`).
    fn end_object(&mut self) -> ::core::result::Result<(), crate::NcStatus>;
    /// Writes an owning reference to an Arc definition.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:18:8` (module `neocogi.com.persistence`).
    fn write_arc(
        &mut self,
        source: crate::SharedBorrow<'_, crate::IUnknown>,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Writes a weak reference to an Arc definition.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:20:8` (module `neocogi.com.persistence`).
    fn write_weak(
        &mut self,
        source: crate::WeakBorrow<'_, crate::IUnknown>,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Writes an inline exclusive object.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:22:8` (module `neocogi.com.persistence`).
    fn write_box(
        &mut self,
        source: crate::BoxBorrow<'_, self::IPersistableAbi>,
    ) -> ::core::result::Result<(), crate::NcStatus>;
}
///Interface marker for [`IObjectWriter`]; handles carry its object/table pair.
pub struct IObjectWriterAbi {
    _never: ::core::convert::Infallible,
    _worker_traits: ::core::marker::PhantomData<*mut ()>,
}
unsafe impl<__NcSource: ?Sized> crate::__NcSupportedBy<__NcSource> for IObjectWriterAbi {}
#[repr(C)]
///C-compatible vtable for [`IObjectWriter`].
pub struct IObjectWriterVTable {
    /// Complete inherited table selected by the checked base marker.
    /// The implementation constructor must produce this exact associated type.
    pub base: <crate::serialization::ISerializerAbi as crate::ComInterface>::VTable,
    /// Opens the current concrete object's field record.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:14:8` (module `neocogi.com.persistence`).
    ///Raw COM ABI vtable slot for [`IObjectWriter::begin_object`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `fields` uses ABI storage `< :: core :: primitive :: u32 as crate :: ComValue > :: AbiRepr` for `:: core :: primitive :: u32`. Passed by value.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub begin_object: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0: <::core::primitive::u32 as crate::ComValue>::AbiRepr,
    ) -> crate::NcStatus,
    /// Completes the current object's field record.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:16:8` (module `neocogi.com.persistence`).
    ///Raw COM ABI vtable slot for [`IObjectWriter::end_object`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub end_object: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
    ) -> crate::NcStatus,
    /// Writes an owning reference to an Arc definition.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:18:8` (module `neocogi.com.persistence`).
    ///Raw COM ABI vtable slot for [`IObjectWriter::write_arc`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `source` uses ABI storage `crate :: NcRawSharedBorrow < crate :: IUnknown >` for `crate :: SharedBorrow < '_ , crate :: IUnknown >`. Supply a complete exact shared owner pair. Keep the original strong reference live during the call and its selected table, metadata and code live for all owners retained from this borrow.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub write_arc: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_0: crate::NcRawSharedBorrow<crate::IUnknown>,
    ) -> crate::NcStatus,
    /// Writes a weak reference to an Arc definition.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:20:8` (module `neocogi.com.persistence`).
    ///Raw COM ABI vtable slot for [`IObjectWriter::write_weak`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `source` uses ABI storage `crate :: NcSharedWeakRaw` for `crate :: WeakBorrow < '_ , crate :: IUnknown >`. Supply a non-null weak control pointer and retain its weak reference for the call, including if the value has expired.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub write_weak: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_1: crate::NcSharedWeakRaw,
    ) -> crate::NcStatus,
    /// Writes an inline exclusive object.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:22:8` (module `neocogi.com.persistence`).
    ///Raw COM ABI vtable slot for [`IObjectWriter::write_box`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `source` uses ABI storage `crate :: NcRawBoxedBorrow < self :: IPersistableAbi >` for `crate :: BoxBorrow < '_ , self :: IPersistableAbi >`. Supply a complete exact read-only pair backed by a live boxed owner retained for the call.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub write_box: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_2: crate::NcRawBoxedBorrow<self::IPersistableAbi>,
    ) -> crate::NcStatus,
}
unsafe impl crate::ComInterface for IObjectWriterAbi {
    const IID: crate::NcGuid = crate::NcGuid {
        data1: 77297659u32,
        data2: 51965u16,
        data3: 24261u16,
        data4: [176u8, 100u8, 239u8, 41u8, 246u8, 213u8, 239u8, 76u8],
    };
    const INTERFACE_ID: crate::NcInterfaceId = crate::NcInterfaceId::new(
        crate::NcGuid {
            data1: 77297659u32,
            data2: 51965u16,
            data3: 24261u16,
            data4: [176u8, 100u8, 239u8, 41u8, 246u8, 213u8, 239u8, 76u8],
        },
        IObjectWriterAbi::ABI_SIGNATURE,
    );
    type VTable = IObjectWriterVTable;
    const THREADING: crate::NcAbiThreadingMode = crate::NcAbiThreadingMode::LocalOnly;
}
#[repr(transparent)]
///Borrowed Rust method wrapper for [`IObjectWriter`].
pub struct IObjectWriterWrapper {
    /// Object and method-table pointers borrowed from the caller's live handle.
    __nc_pointer: crate::ComInterfacePointer<IObjectWriterAbi>,
}
unsafe impl crate::ComRustInterface for IObjectWriterAbi {
    type Wrapper = IObjectWriterWrapper;
    const __NC_INTERFACE_CHAIN: &'static [&'static crate::NcInterfaceDescriptor] = &Self::INTERFACE_CHAIN;
    fn __nc_wrapper_ref(pointer: &crate::ComInterfacePointer<Self>) -> &Self::Wrapper {
        unsafe { &*(::core::ptr::from_ref(pointer) as *const IObjectWriterWrapper) }
    }
    fn __nc_wrapper_mut(
        pointer: &mut crate::ComInterfacePointer<Self>,
    ) -> &mut Self::Wrapper {
        unsafe { &mut *(::core::ptr::from_mut(pointer) as *mut IObjectWriterWrapper) }
    }
}
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_arg_0, identity as __nc_arg_0_0, identity as __nc_arg_0_1,
        identity as __nc_arg_0_2, identity as __nc_this_0, identity as __nc_status_0,
        identity as __nc_result_0, identity as __nc_this_1, identity as __nc_status_1,
        identity as __nc_result_1, identity as __nc_this_2, identity as __nc_status_2,
        identity as __nc_result_2, identity as __nc_this_3, identity as __nc_status_3,
        identity as __nc_result_3, identity as __nc_this_4, identity as __nc_status_4,
        identity as __nc_result_4,
    };
    impl IObjectWriterWrapper {
        /// Opens the current concrete object's field record.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:14:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IObjectWriter::begin_object`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `fields` is passed by value as `:: core :: primitive :: u32`.
        ///
        ///On success, returns `()`.
        pub fn begin_object(
            &mut self,
            __nc_arg_0: ::core::primitive::u32,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_arg_0 = crate::encode_inline(&__nc_arg_0)?;
            let __nc_this_0 = self.__nc_pointer.as_raw();
            let __nc_status_0 = unsafe {
                ((*__nc_this_0.vtable).begin_object)(__nc_this_0.object, __nc_arg_0)
            };
            if __nc_status_0.is_err() {
                return ::core::result::Result::Err(__nc_status_0);
            }
            let __nc_result_0 = ();
            ::core::result::Result::Ok(__nc_result_0)
        }
        /// Completes the current object's field record.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:16:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IObjectWriter::end_object`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///
        ///On success, returns `()`.
        pub fn end_object(&mut self) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_this_1 = self.__nc_pointer.as_raw();
            let __nc_status_1 = unsafe {
                ((*__nc_this_1.vtable).end_object)(__nc_this_1.object)
            };
            if __nc_status_1.is_err() {
                return ::core::result::Result::Err(__nc_status_1);
            }
            let __nc_result_1 = ();
            ::core::result::Result::Ok(__nc_result_1)
        }
        /// Writes an owning reference to an Arc definition.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:18:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IObjectWriter::write_arc`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `source` supplies a call-scoped `SharedBorrow` while the original credit remains with its owner.
        ///
        ///On success, returns `()`.
        pub fn write_arc(
            &mut self,
            __nc_arg_0_0: crate::SharedBorrow<'_, crate::IUnknown>,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_this_2 = self.__nc_pointer.as_raw();
            let __nc_status_2 = unsafe {
                ((*__nc_this_2.vtable)
                    .write_arc)(__nc_this_2.object, __nc_arg_0_0.as_raw())
            };
            if __nc_status_2.is_err() {
                return ::core::result::Result::Err(__nc_status_2);
            }
            let __nc_result_2 = ();
            ::core::result::Result::Ok(__nc_result_2)
        }
        /// Writes a weak reference to an Arc definition.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:20:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IObjectWriter::write_weak`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `source` supplies a call-scoped `WeakBorrow` while the original credit remains with its owner.
        ///
        ///On success, returns `()`.
        pub fn write_weak(
            &mut self,
            __nc_arg_0_1: crate::WeakBorrow<'_, crate::IUnknown>,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_this_3 = self.__nc_pointer.as_raw();
            let __nc_status_3 = unsafe {
                ((*__nc_this_3.vtable)
                    .write_weak)(__nc_this_3.object, __nc_arg_0_1.as_raw())
            };
            if __nc_status_3.is_err() {
                return ::core::result::Result::Err(__nc_status_3);
            }
            let __nc_result_3 = ();
            ::core::result::Result::Ok(__nc_result_3)
        }
        /// Writes an inline exclusive object.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:22:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IObjectWriter::write_box`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `source` supplies a call-scoped `BoxBorrow` while the original credit remains with its owner.
        ///
        ///On success, returns `()`.
        pub fn write_box(
            &mut self,
            __nc_arg_0_2: crate::BoxBorrow<'_, self::IPersistableAbi>,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_this_4 = self.__nc_pointer.as_raw();
            let __nc_status_4 = unsafe {
                ((*__nc_this_4.vtable)
                    .write_box)(__nc_this_4.object, __nc_arg_0_2.as_raw())
            };
            if __nc_status_4.is_err() {
                return ::core::result::Result::Err(__nc_status_4);
            }
            let __nc_result_4 = ();
            ::core::result::Result::Ok(__nc_result_4)
        }
    }
    impl ::core::ops::Deref for IObjectWriterWrapper {
        type Target = <crate::serialization::ISerializerAbi as crate::ComRustInterface>::Wrapper;
        fn deref(&self) -> &Self::Target {
            <crate::serialization::ISerializerAbi as crate::ComRustInterface>::__nc_wrapper_ref(unsafe {
                self.__nc_pointer.prefix::<crate::serialization::ISerializerAbi>()
            })
        }
    }
    impl ::core::ops::DerefMut for IObjectWriterWrapper {
        fn deref_mut(&mut self) -> &mut Self::Target {
            <crate::serialization::ISerializerAbi as crate::ComRustInterface>::__nc_wrapper_mut(unsafe {
                self.__nc_pointer.prefix_mut::<crate::serialization::ISerializerAbi>()
            })
        }
    }
};
impl IObjectWriterAbi {
    ///Canonical validation form of this interface's typed ABI contract.
    pub const ABI_SIGNATURE: crate::NcAbiDigest = crate::NcAbiDigest::from_static(
        b"\x1D\x9E\x1Bd\x8D\xE0n\xEAQ\xB2N\xA8\x87F/\x1B\x0E\x05\xDD\xC5\x98\x0FRK\x05K'f\xD3\x86/`",
    );
    ///Static descriptors for this interface's ABI methods.
    pub const METHOD_DESCRIPTORS: [crate::NcMethodDescriptor; 5usize] = [
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("begin_object"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("fields"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                        crate::NcAbiPassing::Value,
                    ),
                    ty: crate::NcAbiTypeDescriptor::from_abi_type(
                        crate::__nc_abi_type::<::core::primitive::u32>(),
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("end_object"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 0u32,
            params: (&[] as &'static [crate::NcMethodParamDescriptor]).as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("write_arc"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("source"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(crate::NcAbiPassing::SharedOwnerBorrow {
                        mode: <crate::IUnknown as crate::ComInterface>::THREADING,
                    }),
                    ty: crate::NcAbiTypeDescriptor::from_interface(
                        <crate::IUnknown as crate::ComInterface>::INTERFACE_ID,
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("write_weak"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("source"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(crate::NcAbiPassing::WeakOwnerBorrow {
                        mode: <crate::IUnknown as crate::ComInterface>::THREADING,
                    }),
                    ty: crate::NcAbiTypeDescriptor::from_interface(
                        <crate::IUnknown as crate::ComInterface>::INTERFACE_ID,
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("write_box"),
            receiver: crate::NC_ABI_RECEIVER_MUTABLE,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("source"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(crate::NcAbiPassing::BoxedOwnerBorrow {
                        mode: <self::IPersistableAbi as crate::ComInterface>::THREADING,
                    }),
                    ty: crate::NcAbiTypeDescriptor::from_interface(
                        <self::IPersistableAbi as crate::ComInterface>::INTERFACE_ID,
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
    ];
    ///Static ABI descriptor for this interface.
    pub const INTERFACE_DESCRIPTOR: crate::NcInterfaceDescriptor = crate::NcInterfaceDescriptor {
        interface_id: <Self as crate::ComInterface>::IID,
        qualified_name: crate::NcStaticUtf8::from_static(
            "neocogi.com.persistence.IObjectWriter",
        ),
        abi_signature: Self::ABI_SIGNATURE,
        base: <crate::serialization::ISerializerAbi as crate::ComInterface>::INTERFACE_ID,
        method_count: 5u32,
        methods: Self::METHOD_DESCRIPTORS.as_ptr(),
    };
    /// Distinct projections in derived-first, declared-parent order.
    /// Shared ancestors occur once; repeated identities must have the same ABI.
    pub const INTERFACE_CHAIN: [&'static crate::NcInterfaceDescriptor; 2usize] = [
        &Self::INTERFACE_DESCRIPTOR,
        crate::serialization::ISerializerAbi::INTERFACE_CHAIN[0usize],
    ];
}
impl IObjectWriterAbi {
    #[doc(hidden)]
    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [
        112u8, 34u8, 226u8, 147u8, 160u8, 127u8, 183u8, 46u8, 173u8, 250u8, 222u8, 200u8,
        55u8, 254u8, 196u8, 205u8, 128u8, 0u8, 56u8, 181u8, 105u8, 12u8, 42u8, 212u8,
        229u8, 147u8, 225u8, 40u8, 11u8, 181u8, 127u8, 34u8,
    ];
}
/// Writes a persistable object's fields through a call-scoped object writer.
/// Saved values stay stable for the complete save, including provider reentry.
/// IDL source: `neocogi/com/persistence/objects.ncidl:6:11` (module `neocogi.com.persistence`).
pub trait IPersistable {
    /// Writes the current concrete object's typed fields.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:8:8` (module `neocogi.com.persistence`).
    fn write(
        &self,
        writer: crate::ComMut<'_, self::IObjectWriterAbi>,
    ) -> ::core::result::Result<(), crate::NcStatus>;
    /// Reads the concrete owned class's GUID without adding a native method.
    fn com_typeid() -> crate::TypeId
    where
        Self: crate::ComObject,
    {
        crate::TypeId {
            guid: Self::UNKNOWN_VTABLE.type_id,
        }
    }
}
///Interface marker for [`IPersistable`]; handles carry its object/table pair.
pub struct IPersistableAbi {
    _never: ::core::convert::Infallible,
    _worker_traits: ::core::marker::PhantomData<*mut ()>,
}
unsafe impl<__NcSource: ?Sized> crate::__NcSupportedBy<__NcSource> for IPersistableAbi {}
#[repr(C)]
///C-compatible vtable for [`IPersistable`].
pub struct IPersistableVTable {
    /// Common exact interface identity.
    pub unknown: crate::IUnknownVTable,
    /// Writes the current concrete object's typed fields.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:8:8` (module `neocogi.com.persistence`).
    ///Raw COM ABI vtable slot for [`IPersistable::write`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `writer` uses ABI storage `crate :: ComRaw < self :: IObjectWriterAbi >` for `crate :: ComMut < '_ , self :: IObjectWriterAbi >`. Supply two non-null pointers to the exact interface with exclusive target access through the call.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub write: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0: crate::ComRaw<self::IObjectWriterAbi>,
    ) -> crate::NcStatus,
}
unsafe impl crate::ComInterface for IPersistableAbi {
    const IID: crate::NcGuid = crate::NcGuid {
        data1: 1888826366u32,
        data2: 2270u16,
        data3: 21695u16,
        data4: [141u8, 234u8, 184u8, 83u8, 224u8, 13u8, 180u8, 88u8],
    };
    const INTERFACE_ID: crate::NcInterfaceId = crate::NcInterfaceId::new(
        crate::NcGuid {
            data1: 1888826366u32,
            data2: 2270u16,
            data3: 21695u16,
            data4: [141u8, 234u8, 184u8, 83u8, 224u8, 13u8, 180u8, 88u8],
        },
        IPersistableAbi::ABI_SIGNATURE,
    );
    type VTable = IPersistableVTable;
    const THREADING: crate::NcAbiThreadingMode = crate::NcAbiThreadingMode::LocalOnly;
}
#[repr(transparent)]
///Borrowed Rust method wrapper for [`IPersistable`].
pub struct IPersistableWrapper {
    /// Object and method-table pointers borrowed from the caller's live handle.
    __nc_pointer: crate::ComInterfacePointer<IPersistableAbi>,
}
unsafe impl crate::ComRustInterface for IPersistableAbi {
    type Wrapper = IPersistableWrapper;
    const __NC_INTERFACE_CHAIN: &'static [&'static crate::NcInterfaceDescriptor] = &Self::INTERFACE_CHAIN;
    fn __nc_wrapper_ref(pointer: &crate::ComInterfacePointer<Self>) -> &Self::Wrapper {
        unsafe { &*(::core::ptr::from_ref(pointer) as *const IPersistableWrapper) }
    }
    fn __nc_wrapper_mut(
        pointer: &mut crate::ComInterfacePointer<Self>,
    ) -> &mut Self::Wrapper {
        unsafe { &mut *(::core::ptr::from_mut(pointer) as *mut IPersistableWrapper) }
    }
}
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_arg_0, identity as __nc_this_0, identity as __nc_status_0,
        identity as __nc_result_0,
    };
    impl IPersistableWrapper {
        /// Writes the current concrete object's typed fields.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:8:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IPersistable::write`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `writer` is a required mutable borrow of the `self :: IObjectWriterAbi` interface for the call.
        ///
        ///On success, returns `()`.
        pub fn write(
            &self,
            __nc_arg_0: crate::ComMut<'_, self::IObjectWriterAbi>,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_this_0 = self.__nc_pointer.as_raw();
            let __nc_status_0 = unsafe {
                ((*__nc_this_0.vtable).write)(__nc_this_0.object, __nc_arg_0.as_raw())
            };
            if __nc_status_0.is_err() {
                return ::core::result::Result::Err(__nc_status_0);
            }
            let __nc_result_0 = ();
            ::core::result::Result::Ok(__nc_result_0)
        }
    }
};
impl IPersistableAbi {
    ///Canonical validation form of this interface's typed ABI contract.
    pub const ABI_SIGNATURE: crate::NcAbiDigest = crate::NcAbiDigest::from_static(
        b"\xD2\xB2\x81\0pL\xE0xYh+\xF1\xFD\xF3K\xD4\x88\x91)!\xBA\t!\xB1\x88\xA9f\xA4\x8BNx\0",
    );
    ///Static descriptors for this interface's ABI methods.
    pub const METHOD_DESCRIPTORS: [crate::NcMethodDescriptor; 1usize] = [
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("write"),
            receiver: crate::NC_ABI_RECEIVER_SHARED,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("writer"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(crate::NcAbiPassing::ComMut {
                        mode: <self::IObjectWriterAbi as crate::ComInterface>::THREADING,
                    }),
                    ty: crate::NcAbiTypeDescriptor::from_interface(
                        <self::IObjectWriterAbi as crate::ComInterface>::INTERFACE_ID,
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
    ];
    ///Static ABI descriptor for this interface.
    pub const INTERFACE_DESCRIPTOR: crate::NcInterfaceDescriptor = crate::NcInterfaceDescriptor {
        interface_id: <Self as crate::ComInterface>::IID,
        qualified_name: crate::NcStaticUtf8::from_static(
            "neocogi.com.persistence.IPersistable",
        ),
        abi_signature: Self::ABI_SIGNATURE,
        base: crate::NcInterfaceId::NONE,
        method_count: 1u32,
        methods: Self::METHOD_DESCRIPTORS.as_ptr(),
    };
    /// Distinct projections in derived-first, declared-parent order.
    /// Shared ancestors occur once; repeated identities must have the same ABI.
    pub const INTERFACE_CHAIN: [&'static crate::NcInterfaceDescriptor; 1usize] = [
        &Self::INTERFACE_DESCRIPTOR,
    ];
}
impl IPersistableAbi {
    #[doc(hidden)]
    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [
        211u8, 71u8, 134u8, 106u8, 110u8, 68u8, 248u8, 248u8, 193u8, 12u8, 38u8, 92u8,
        32u8, 122u8, 76u8, 210u8, 248u8, 49u8, 93u8, 247u8, 172u8, 56u8, 65u8, 93u8,
        246u8, 47u8, 114u8, 174u8, 186u8, 13u8, 154u8, 229u8,
    ];
}
/// Deferred assignment to an independently retained weak field.
/// IDL source: `neocogi/com/persistence/objects.ncidl:38:11` (module `neocogi.com.persistence`).
pub trait IWeakAssignment {
    /// Initializes the field with a weak credit of this completed target.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:40:8` (module `neocogi.com.persistence`).
    fn assign(
        &self,
        target: crate::SharedBorrow<'_, crate::IUnknown>,
    ) -> ::core::result::Result<(), crate::NcStatus>;
}
///Interface marker for [`IWeakAssignment`]; handles carry its object/table pair.
pub struct IWeakAssignmentAbi {
    _never: ::core::convert::Infallible,
    _worker_traits: ::core::marker::PhantomData<*mut ()>,
}
unsafe impl<__NcSource: ?Sized> crate::__NcSupportedBy<__NcSource>
for IWeakAssignmentAbi {}
#[repr(C)]
///C-compatible vtable for [`IWeakAssignment`].
pub struct IWeakAssignmentVTable {
    /// Common exact interface identity.
    pub unknown: crate::IUnknownVTable,
    /// Initializes the field with a weak credit of this completed target.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:40:8` (module `neocogi.com.persistence`).
    ///Raw COM ABI vtable slot for [`IWeakAssignment::assign`].
    ///
    ///Returns `NcStatus`; success is represented by the returned status and there is no `out` pointer.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///- `target` uses ABI storage `crate :: NcRawSharedBorrow < crate :: IUnknown >` for `crate :: SharedBorrow < '_ , crate :: IUnknown >`. Supply a complete exact shared owner pair. Keep the original strong reference live during the call and its selected table, metadata and code live for all owners retained from this borrow.
    ///
    ///On success, no output value is written.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub assign: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0: crate::NcRawSharedBorrow<crate::IUnknown>,
    ) -> crate::NcStatus,
}
unsafe impl crate::ComInterface for IWeakAssignmentAbi {
    const IID: crate::NcGuid = crate::NcGuid {
        data1: 3597319761u32,
        data2: 56214u16,
        data3: 23455u16,
        data4: [185u8, 98u8, 61u8, 156u8, 30u8, 241u8, 221u8, 133u8],
    };
    const INTERFACE_ID: crate::NcInterfaceId = crate::NcInterfaceId::new(
        crate::NcGuid {
            data1: 3597319761u32,
            data2: 56214u16,
            data3: 23455u16,
            data4: [185u8, 98u8, 61u8, 156u8, 30u8, 241u8, 221u8, 133u8],
        },
        IWeakAssignmentAbi::ABI_SIGNATURE,
    );
    type VTable = IWeakAssignmentVTable;
    const THREADING: crate::NcAbiThreadingMode = crate::NcAbiThreadingMode::LocalOnly;
}
#[repr(transparent)]
///Borrowed Rust method wrapper for [`IWeakAssignment`].
pub struct IWeakAssignmentWrapper {
    /// Object and method-table pointers borrowed from the caller's live handle.
    __nc_pointer: crate::ComInterfacePointer<IWeakAssignmentAbi>,
}
unsafe impl crate::ComRustInterface for IWeakAssignmentAbi {
    type Wrapper = IWeakAssignmentWrapper;
    const __NC_INTERFACE_CHAIN: &'static [&'static crate::NcInterfaceDescriptor] = &Self::INTERFACE_CHAIN;
    fn __nc_wrapper_ref(pointer: &crate::ComInterfacePointer<Self>) -> &Self::Wrapper {
        unsafe { &*(::core::ptr::from_ref(pointer) as *const IWeakAssignmentWrapper) }
    }
    fn __nc_wrapper_mut(
        pointer: &mut crate::ComInterfacePointer<Self>,
    ) -> &mut Self::Wrapper {
        unsafe { &mut *(::core::ptr::from_mut(pointer) as *mut IWeakAssignmentWrapper) }
    }
}
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_arg_0, identity as __nc_this_0, identity as __nc_status_0,
        identity as __nc_result_0,
    };
    impl IWeakAssignmentWrapper {
        /// Initializes the field with a weak credit of this completed target.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:40:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IWeakAssignment::assign`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper invokes the status-only raw vtable function.
        ///Errors in call preparation, dispatch or output completion remain visible. Generated Rust thunks normalize non-negative `Result::Err` values to `NC_E_INVALID_ARG`.
        ///- `target` supplies a call-scoped `SharedBorrow` while the original credit remains with its owner.
        ///
        ///On success, returns `()`.
        pub fn assign(
            &self,
            __nc_arg_0: crate::SharedBorrow<'_, crate::IUnknown>,
        ) -> ::core::result::Result<(), crate::NcStatus> {
            let __nc_this_0 = self.__nc_pointer.as_raw();
            let __nc_status_0 = unsafe {
                ((*__nc_this_0.vtable).assign)(__nc_this_0.object, __nc_arg_0.as_raw())
            };
            if __nc_status_0.is_err() {
                return ::core::result::Result::Err(__nc_status_0);
            }
            let __nc_result_0 = ();
            ::core::result::Result::Ok(__nc_result_0)
        }
    }
};
impl IWeakAssignmentAbi {
    ///Canonical validation form of this interface's typed ABI contract.
    pub const ABI_SIGNATURE: crate::NcAbiDigest = crate::NcAbiDigest::from_static(
        b"a\xF4\x1Dh\x8B\x03\x88\x15o?rj\xD0\x1C\x89(\xAF\x17*\x1Elh\x1E\xB9y\x07!\xE8\x17D\x7F:",
    );
    ///Static descriptors for this interface's ABI methods.
    pub const METHOD_DESCRIPTORS: [crate::NcMethodDescriptor; 1usize] = [
        crate::NcMethodDescriptor {
            name: crate::NcStaticUtf8::from_static("assign"),
            receiver: crate::NC_ABI_RECEIVER_SHARED,
            param_count: 1u32,
            params: (&[
                crate::NcMethodParamDescriptor {
                    name: crate::NcStaticUtf8::from_static("target"),
                    passing: crate::NcAbiPassingDescriptor::from_abi_passing(crate::NcAbiPassing::SharedOwnerBorrow {
                        mode: <crate::IUnknown as crate::ComInterface>::THREADING,
                    }),
                    ty: crate::NcAbiTypeDescriptor::from_interface(
                        <crate::IUnknown as crate::ComInterface>::INTERFACE_ID,
                    ),
                },
            ] as &'static [crate::NcMethodParamDescriptor])
                .as_ptr(),
            returns: crate::NcMethodReturnDescriptor {
                passing: crate::NcAbiPassingDescriptor::from_abi_passing(
                    crate::NcAbiPassing::Void,
                ),
                ty: crate::NcAbiTypeDescriptor::from_abi_type(crate::NcAbiType::Void),
            },
        },
    ];
    ///Static ABI descriptor for this interface.
    pub const INTERFACE_DESCRIPTOR: crate::NcInterfaceDescriptor = crate::NcInterfaceDescriptor {
        interface_id: <Self as crate::ComInterface>::IID,
        qualified_name: crate::NcStaticUtf8::from_static(
            "neocogi.com.persistence.IWeakAssignment",
        ),
        abi_signature: Self::ABI_SIGNATURE,
        base: crate::NcInterfaceId::NONE,
        method_count: 1u32,
        methods: Self::METHOD_DESCRIPTORS.as_ptr(),
    };
    /// Distinct projections in derived-first, declared-parent order.
    /// Shared ancestors occur once; repeated identities must have the same ABI.
    pub const INTERFACE_CHAIN: [&'static crate::NcInterfaceDescriptor; 1usize] = [
        &Self::INTERFACE_DESCRIPTOR,
    ];
}
impl IWeakAssignmentAbi {
    #[doc(hidden)]
    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [
        2u8, 207u8, 52u8, 130u8, 156u8, 59u8, 144u8, 215u8, 202u8, 202u8, 208u8, 110u8,
        133u8, 97u8, 245u8, 94u8, 219u8, 120u8, 57u8, 41u8, 21u8, 21u8, 182u8, 20u8,
        116u8, 71u8, 111u8, 131u8, 46u8, 247u8, 73u8, 232u8,
    ];
}
const _: () = {
    ::core::assert!(
        ::core::matches!(< crate ::serialization::IDeserializerAbi as crate
        ::ComInterface > ::INTERFACE_ID.iid.to_uuid_bytes(), [58u8, 18u8, 221u8, 51u8,
        114u8, 45u8, 86u8, 72u8, 191u8, 77u8, 115u8, 178u8, 221u8, 193u8, 18u8, 230u8]),
        "IDL binding mismatch: neocogi.com.serialization.IDeserializer at crate::serialization::IDeserializerAbi"
    );
    ::core::assert!(
        < crate ::serialization::IDeserializerAbi as crate ::ComInterface > ::THREADING
        .as_raw() == crate ::NcAbiThreadingMode::LocalOnly.as_raw(),
        "IDL binding mismatch: neocogi.com.serialization.IDeserializer at crate::serialization::IDeserializerAbi has the wrong signed threading capability"
    );
    struct __NcIdlHasSend;
    trait __NcIdlRejectsSend<A> {
        const CHECK: ();
    }
    impl<T: ?::core::marker::Sized> __NcIdlRejectsSend<()> for T {
        const CHECK: () = ();
    }
    impl<
        T: ?::core::marker::Sized + ::core::marker::Send,
    > __NcIdlRejectsSend<__NcIdlHasSend> for T {
        const CHECK: () = ();
    }
    let () = <crate::serialization::IDeserializerAbi as __NcIdlRejectsSend<_>>::CHECK;
    struct __NcIdlHasSync;
    trait __NcIdlRejectsSync<A> {
        const CHECK: ();
    }
    impl<T: ?::core::marker::Sized> __NcIdlRejectsSync<()> for T {
        const CHECK: () = ();
    }
    impl<
        T: ?::core::marker::Sized + ::core::marker::Sync,
    > __NcIdlRejectsSync<__NcIdlHasSync> for T {
        const CHECK: () = ();
    }
    let () = <crate::serialization::IDeserializerAbi as __NcIdlRejectsSync<_>>::CHECK;
    ::core::assert!(
        < crate ::serialization::IDeserializerAbi as crate ::ComInterface >
        ::INTERFACE_ID.abi_signature.__const_eq(crate
        ::NcAbiDigest::from_static(b"\x14\x14\x94\t\xCAh\x10\x82*\x873\x99\x17\xADm\xB3\xAB4\xA8\x01\x92\r\xF5\x1D5r\xC1\x84\x01\xD3\xDF*")),
        "IDL binding mismatch: neocogi.com.serialization.IDeserializer at crate::serialization::IDeserializerAbi"
    );
    ::core::assert!(
        ::core::matches!(crate ::serialization::IDeserializerAbi::__NC_RUST_BINDING,
        [2u8, 169u8, 52u8, 222u8, 249u8, 23u8, 91u8, 24u8, 171u8, 118u8, 168u8, 110u8,
        235u8, 83u8, 97u8, 32u8, 223u8, 28u8, 182u8, 109u8, 228u8, 252u8, 28u8, 241u8,
        159u8, 186u8, 233u8, 200u8, 85u8, 49u8, 46u8, 239u8]),
        "IDL binding mismatch: neocogi.com.serialization.IDeserializer at crate::serialization::IDeserializerAbi"
    );
};
const _: () = {
    ::core::assert!(
        ::core::matches!(< crate ::serialization::ISerializerAbi as crate ::ComInterface
        > ::INTERFACE_ID.iid.to_uuid_bytes(), [76u8, 81u8, 139u8, 111u8, 108u8, 0u8,
        86u8, 36u8, 170u8, 83u8, 45u8, 140u8, 69u8, 140u8, 91u8, 193u8]),
        "IDL binding mismatch: neocogi.com.serialization.ISerializer at crate::serialization::ISerializerAbi"
    );
    ::core::assert!(
        < crate ::serialization::ISerializerAbi as crate ::ComInterface > ::THREADING
        .as_raw() == crate ::NcAbiThreadingMode::LocalOnly.as_raw(),
        "IDL binding mismatch: neocogi.com.serialization.ISerializer at crate::serialization::ISerializerAbi has the wrong signed threading capability"
    );
    struct __NcIdlHasSend;
    trait __NcIdlRejectsSend<A> {
        const CHECK: ();
    }
    impl<T: ?::core::marker::Sized> __NcIdlRejectsSend<()> for T {
        const CHECK: () = ();
    }
    impl<
        T: ?::core::marker::Sized + ::core::marker::Send,
    > __NcIdlRejectsSend<__NcIdlHasSend> for T {
        const CHECK: () = ();
    }
    let () = <crate::serialization::ISerializerAbi as __NcIdlRejectsSend<_>>::CHECK;
    struct __NcIdlHasSync;
    trait __NcIdlRejectsSync<A> {
        const CHECK: ();
    }
    impl<T: ?::core::marker::Sized> __NcIdlRejectsSync<()> for T {
        const CHECK: () = ();
    }
    impl<
        T: ?::core::marker::Sized + ::core::marker::Sync,
    > __NcIdlRejectsSync<__NcIdlHasSync> for T {
        const CHECK: () = ();
    }
    let () = <crate::serialization::ISerializerAbi as __NcIdlRejectsSync<_>>::CHECK;
    ::core::assert!(
        < crate ::serialization::ISerializerAbi as crate ::ComInterface > ::INTERFACE_ID
        .abi_signature.__const_eq(crate
        ::NcAbiDigest::from_static(b"\xD7\xCA?\x95\xED\xF9\xEF\xF1\xDE\x18\xA3o\xA39*\x92\x0Ep\xA1\"\t\xF8\x90\x0E\xC5\x1E\xB6\xDEEKp\xFB")),
        "IDL binding mismatch: neocogi.com.serialization.ISerializer at crate::serialization::ISerializerAbi"
    );
    ::core::assert!(
        ::core::matches!(crate ::serialization::ISerializerAbi::__NC_RUST_BINDING, [44u8,
        245u8, 80u8, 50u8, 213u8, 139u8, 83u8, 246u8, 10u8, 226u8, 234u8, 157u8, 92u8,
        241u8, 217u8, 245u8, 253u8, 117u8, 46u8, 145u8, 81u8, 46u8, 201u8, 128u8, 107u8,
        123u8, 110u8, 142u8, 139u8, 207u8, 77u8, 224u8]),
        "IDL binding mismatch: neocogi.com.serialization.ISerializer at crate::serialization::ISerializerAbi"
    );
};
