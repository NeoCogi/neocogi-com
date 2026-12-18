// Generated from core/schemas/neocogi/com/persistence/objects.ncidl.
// Regenerate: NC_UPDATE_PERSISTENCE_BINDINGS=1 cargo test -p neocogi-idl persistence_bindings_match_idl

const _: () = ::core::assert!(
    ::core::matches!(crate ::ComResult:: < (), crate ::NcStatus > ::__NC_IDL_TEMPLATE,
    b"enum ComResult < T, E > { Ok (T), Err (E), }"),
    "IDL binding mismatch for supplied template ComResult",
);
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
    158u8, 121u8, 72u8, 199u8, 182u8, 175u8, 225u8, 92u8, 252u8, 151u8, 117u8, 51u8,
    93u8, 13u8, 140u8, 246u8, 51u8, 32u8, 74u8, 170u8, 215u8, 152u8, 165u8, 226u8, 55u8,
    48u8, 99u8, 212u8, 85u8, 169u8, 225u8, 169u8,
];
/// Exact dotted module name derived from the normalized IDL path.
pub const MODULE_NAME: &::core::primitive::str = "neocogi.com.persistence";
/// IDL source: `neocogi/lang.ncidl:1:6` (module `neocogi.lang`).
/// Closed IDL type: `neocogi::lang::ComOption<ComArc<IUnknown>>`. Rust name `ComOptionInstance2bb307c883f75d859a4aee695ae73155` appends `Instance` and the closed type's nominal UUID as hexadecimal digits. The UUID derives from the template and argument identities; it is not reversibly mangled source text. Use this closed spelling to interpret the generated name; decoding the UUID cannot recover the type arguments.
pub type ComOptionInstance2bb307c883f75d859a4aee695ae73155 = crate::ComOption<
    crate::ComArc<crate::IUnknown>,
>;
const _: () = {
    ::core::assert!(
        ::core::matches!(< ComOptionInstance2bb307c883f75d859a4aee695ae73155 >
        ::__NC_IDL_TEMPLATE, b"enum ComOption < T > { None, Some (T), }"),
        "IDL binding mismatch for supplied template ComOption"
    );
    #[allow(dead_code)]
    fn assert_variants() {
        let _: ComOptionInstance2bb307c883f75d859a4aee695ae73155 = ComOptionInstance2bb307c883f75d859a4aee695ae73155::None;
        let _: fn(
            crate::ComArc<crate::IUnknown>,
        ) -> ComOptionInstance2bb307c883f75d859a4aee695ae73155 = ComOptionInstance2bb307c883f75d859a4aee695ae73155::Some;
    }
};
#[doc(hidden)]
#[allow(non_camel_case_types)]
#[repr(C)]
/// Raw fields in this alternative of a COM enum.
pub struct __nc_idl_type_definition_0_2bb307c883f75d859a4aee695ae73155_wire_case_0 {
    pub empty: ::core::primitive::u8,
}
#[doc(hidden)]
#[allow(non_camel_case_types)]
#[repr(C)]
/// Raw fields in this alternative of a COM enum.
pub struct __nc_idl_type_definition_0_2bb307c883f75d859a4aee695ae73155_wire_case_1 {
    pub field_0: crate::NcRawSharedOwner<crate::IUnknown>,
}
#[doc(hidden)]
#[allow(non_camel_case_types)]
#[repr(C)]
/// Active fields selected by the signed enum tag.
pub union __nc_idl_type_definition_0_2bb307c883f75d859a4aee695ae73155_wire_union {
    pub case_0: ::core::mem::ManuallyDrop<
        __nc_idl_type_definition_0_2bb307c883f75d859a4aee695ae73155_wire_case_0,
    >,
    pub case_1: ::core::mem::ManuallyDrop<
        __nc_idl_type_definition_0_2bb307c883f75d859a4aee695ae73155_wire_case_1,
    >,
}
#[doc(hidden)]
#[allow(non_camel_case_types)]
#[repr(C)]
/// C representation of a callable enum with interface references.
pub struct __nc_idl_type_definition_0_2bb307c883f75d859a4aee695ae73155_wire {
    pub tag: ::core::primitive::i64,
    pub payload: __nc_idl_type_definition_0_2bb307c883f75d859a4aee695ae73155_wire_union,
}
impl __nc_idl_type_definition_0_2bb307c883f75d859a4aee695ae73155_wire {
    /// Writes the active tag and its fields.
    #[doc(hidden)]
    pub fn __nc_encode(
        __nc_value: self::ComOptionInstance2bb307c883f75d859a4aee695ae73155,
    ) -> ::core::result::Result<Self, crate::NcStatus> {
        crate::ValueBudget::default()
            .value(|__nc_budget| {
                match __nc_value {
                    self::ComOptionInstance2bb307c883f75d859a4aee695ae73155::None => {
                        ::core::result::Result::Ok(Self {
                            tag: 0,
                            payload: __nc_idl_type_definition_0_2bb307c883f75d859a4aee695ae73155_wire_union {
                                case_0: ::core::mem::ManuallyDrop::new(__nc_idl_type_definition_0_2bb307c883f75d859a4aee695ae73155_wire_case_0 {
                                    empty: 0,
                                }),
                            },
                        })
                    }
                    self::ComOptionInstance2bb307c883f75d859a4aee695ae73155::Some(
                        __nc_value_0,
                    ) => {
                        ::core::result::Result::Ok(Self {
                            tag: 1,
                            payload: __nc_idl_type_definition_0_2bb307c883f75d859a4aee695ae73155_wire_union {
                                case_1: ::core::mem::ManuallyDrop::new(__nc_idl_type_definition_0_2bb307c883f75d859a4aee695ae73155_wire_case_1 {
                                    field_0: __nc_value_0.into_raw(),
                                }),
                            },
                        })
                    }
                }
            })
    }
    /// Converts the active fields. An unknown tag reads no payload.
    ///
    /// # Safety
    /// The producer initialized the selected arm according to the method
    /// contract. It provides any selected borrow for the requested lifetime
    /// or transfers the single shared credit selected by the tag.
    #[doc(hidden)]
    pub unsafe fn __nc_decode(
        self,
    ) -> ::core::result::Result<
        self::ComOptionInstance2bb307c883f75d859a4aee695ae73155,
        crate::NcStatus,
    > {
        crate::ValueBudget::default()
            .value(|__nc_budget| {
                match self.tag {
                    0 => {
                        ::core::result::Result::Ok(
                            self::ComOptionInstance2bb307c883f75d859a4aee695ae73155::None,
                        )
                    }
                    1 => {
                        let __nc_payload = unsafe {
                            ::core::mem::ManuallyDrop::into_inner(self.payload.case_1)
                        };
                        ::core::result::Result::Ok(
                            self::ComOptionInstance2bb307c883f75d859a4aee695ae73155::Some(
                                unsafe {
                                    crate::ComArc::<
                                        crate::IUnknown,
                                    >::try_from_raw(__nc_payload.field_0)
                                }?,
                            ),
                        )
                    }
                    _ => ::core::result::Result::Err(crate::NC_E_INVALID_TAG),
                }
            })
    }
}
/// Constructs fields from the current object body in a bounded restore session.
/// IDL source: `neocogi/com/persistence/objects.ncidl:22:11` (module `neocogi.com.persistence`).
pub trait IObjectReader: crate::serialization::IDeserializer {
    /// Retrieves an owner of an earlier shared definition.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:24:8` (module `neocogi.com.persistence`).
    fn read_arc(
        &mut self,
    ) -> crate::ComResult<crate::ComArc<crate::IUnknown>, crate::NcStatus>;
    /// Constructs and returns an inline exclusive owner.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:26:8` (module `neocogi.com.persistence`).
    fn read_box(
        &mut self,
    ) -> crate::ComResult<crate::ComBox<crate::IUnknown>, crate::NcStatus>;
    /// Binds a weak field once all of the shared definitions are available.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:28:8` (module `neocogi.com.persistence`).
    fn read_weak_into(
        &mut self,
        assignment: crate::SharedBorrow<'_, self::IWeakAssignmentAbi>,
    ) -> crate::ComResult<(), crate::NcStatus>;
    /// Provides an optional caller-supplied construction capability.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:30:8` (module `neocogi.com.persistence`).
    fn construction_context(
        &mut self,
    ) -> crate::ComResult<
        self::ComOptionInstance2bb307c883f75d859a4aee695ae73155,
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
    /// IDL source: `neocogi/com/persistence/objects.ncidl:24:8` (module `neocogi.com.persistence`).
    ///Raw COM ABI vtable slot for [`IObjectReader::read_arc`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `crate :: NcRawSharedOwner < crate :: IUnknown >` for `crate :: ComArc < crate :: IUnknown >`. The caller receives one shared owner and releases it when finished.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub read_arc: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<crate::NcRawSharedOwner<crate::IUnknown>>,
    ) -> crate::NcStatus,
    /// Constructs and returns an inline exclusive owner.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:26:8` (module `neocogi.com.persistence`).
    ///Raw COM ABI vtable slot for [`IObjectReader::read_box`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `crate :: ComBox < crate :: IUnknown >` for `crate :: ComBox < crate :: IUnknown >`. The caller receives the sole exclusive owner; interface queries cannot duplicate it.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub read_box: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<crate::ComBox<crate::IUnknown>>,
    ) -> crate::NcStatus,
    /// Binds a weak field once all of the shared definitions are available.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:28:8` (module `neocogi.com.persistence`).
    ///Raw COM ABI vtable slot for [`IObjectReader::read_weak_into`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///- `assignment` uses ABI storage `crate :: NcRawSharedBorrow < self :: IWeakAssignmentAbi >` for `crate :: SharedBorrow < '_ , self :: IWeakAssignmentAbi >`. Supply a complete exact shared owner pair. Keep the original strong reference live during the call and its selected table, metadata and code live for all owners retained from this borrow.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub read_weak_into: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0: crate::NcRawSharedBorrow<self::IWeakAssignmentAbi>,
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Provides an optional caller-supplied construction capability.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:30:8` (module `neocogi.com.persistence`).
    ///Raw COM ABI vtable slot for [`IObjectReader::construction_context`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///
    ///The success payload is `self :: __nc_idl_type_definition_0_2bb307c883f75d859a4aee695ae73155_wire`. The signed ordinal tag selects the active enum case. An owning case transfers one strong reference to the caller.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub construction_context: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::NcMethodResult<
            self::__nc_idl_type_definition_0_2bb307c883f75d859a4aee695ae73155_wire,
        >,
    ) -> crate::NcStatus,
}
unsafe impl crate::ComInterface for IObjectReaderAbi {
    const INTERFACE_ID: crate::NcInterfaceId = crate::NcInterfaceId::new(
        crate::NcGuid {
            data1: 3947801162u32,
            data2: 61580u16,
            data3: 22474u16,
            data4: [159u8, 125u8, 96u8, 180u8, 134u8, 130u8, 252u8, 88u8],
        },
        crate::NcAbiDigest::from_static(
            b"v\x11$R\xB6\x0BrU!,\xB5\x81\xE8\xD0~\xC0\xA8D\xD2\xB0\xCA\xA5\xC9\xCDl\x89\xAAv\xD5\x0B\xB3\x8F",
        ),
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
    const __NC_INTERFACE_CHAIN: &'static [crate::NcInterfaceId] = &Self::INTERFACE_CHAIN;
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
        identity as __nc_result_0, identity as __nc_out_0, identity as __nc_ok,
        identity as __nc_error, identity as __nc_ok_0, identity as __nc_error_0,
        identity as __nc_this_1, identity as __nc_status_1, identity as __nc_out_1,
        identity as __nc_ok_1, identity as __nc_error_1, identity as __nc_this_2,
        identity as __nc_status_2, identity as __nc_result_2, identity as __nc_out_2,
        identity as __nc_ok_2, identity as __nc_error_2, identity as __nc_ok_3,
        identity as __nc_error_3, identity as __nc_this_3, identity as __nc_status_3,
        identity as __nc_result_3, identity as __nc_out_3, identity as __nc_ok_4,
        identity as __nc_error_4, identity as __nc_ok_5, identity as __nc_error_5,
    };
    impl IObjectReaderWrapper {
        /// Retrieves an owner of an earlier shared definition.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:24:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IObjectReader::read_arc`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `crate :: ComArc < crate :: IUnknown >`. The caller receives one shared owner and releases it when finished.
        pub fn read_arc(
            &mut self,
        ) -> crate::ComResult<crate::ComArc<crate::IUnknown>, crate::NcStatus> {
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<crate::NcRawSharedOwner<crate::IUnknown>>,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            let __nc_status_0 = unsafe {
                ((*__nc_this_0.vtable)
                    .read_arc)(__nc_this_0.object, __nc_out_0.as_mut_ptr())
            };
            if __nc_status_0.is_err() {
                return crate::ComResult::Err(__nc_status_0);
            }
            crate::ComResult::Ok({
                let __nc_result_0 = match unsafe { __nc_out_0.assume_init().take() } {
                    ::core::result::Result::Ok(__nc_ok) => __nc_ok,
                    ::core::result::Result::Err(__nc_error) => {
                        return crate::ComResult::Err(__nc_error);
                    }
                };
                match unsafe { crate::ComArc::try_from_raw(__nc_result_0) } {
                    ::core::result::Result::Ok(__nc_ok_0) => __nc_ok_0,
                    ::core::result::Result::Err(__nc_error_0) => {
                        return crate::ComResult::Err(__nc_error_0);
                    }
                }
            })
        }
        /// Constructs and returns an inline exclusive owner.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:26:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IObjectReader::read_box`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `crate :: ComBox < crate :: IUnknown >`. The caller receives the sole exclusive owner; interface queries cannot duplicate it.
        pub fn read_box(
            &mut self,
        ) -> crate::ComResult<crate::ComBox<crate::IUnknown>, crate::NcStatus> {
            let mut __nc_out_1 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<crate::ComBox<crate::IUnknown>>,
            >::uninit();
            let __nc_this_1 = self.__nc_pointer.as_raw();
            let __nc_status_1 = unsafe {
                ((*__nc_this_1.vtable)
                    .read_box)(__nc_this_1.object, __nc_out_1.as_mut_ptr())
            };
            if __nc_status_1.is_err() {
                return crate::ComResult::Err(__nc_status_1);
            }
            crate::ComResult::Ok(
                match unsafe { __nc_out_1.assume_init().take() } {
                    ::core::result::Result::Ok(__nc_ok_1) => __nc_ok_1,
                    ::core::result::Result::Err(__nc_error_1) => {
                        return crate::ComResult::Err(__nc_error_1);
                    }
                },
            )
        }
        /// Binds a weak field once all of the shared definitions are available.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:28:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IObjectReader::read_weak_into`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `assignment` supplies a call-scoped `SharedBorrow` while the original credit remains with its owner.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn read_weak_into(
            &mut self,
            __nc_arg_0: crate::SharedBorrow<'_, self::IWeakAssignmentAbi>,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let mut __nc_out_2 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_2 = self.__nc_pointer.as_raw();
            let __nc_status_2 = unsafe {
                ((*__nc_this_2.vtable)
                    .read_weak_into)(
                    __nc_this_2.object,
                    __nc_arg_0.as_raw(),
                    __nc_out_2.as_mut_ptr(),
                )
            };
            if __nc_status_2.is_err() {
                return crate::ComResult::Err(__nc_status_2);
            }
            {
                let () = {
                    let __nc_result_2 = match unsafe {
                        __nc_out_2.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_2) => __nc_ok_2,
                        ::core::result::Result::Err(__nc_error_2) => {
                            return crate::ComResult::Err(__nc_error_2);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_2) } {
                        ::core::result::Result::Ok(__nc_ok_3) => __nc_ok_3,
                        ::core::result::Result::Err(__nc_error_3) => {
                            return crate::ComResult::Err(__nc_error_3);
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Provides an optional caller-supplied construction capability.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:30:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IObjectReader::construction_context`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///The signed ordinal tag selects the active enum case. An owning case transfers one strong reference to the caller.
        pub fn construction_context(
            &mut self,
        ) -> crate::ComResult<
            self::ComOptionInstance2bb307c883f75d859a4aee695ae73155,
            crate::NcStatus,
        > {
            let mut __nc_out_3 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<
                    self::__nc_idl_type_definition_0_2bb307c883f75d859a4aee695ae73155_wire,
                >,
            >::uninit();
            let __nc_this_3 = self.__nc_pointer.as_raw();
            let __nc_status_3 = unsafe {
                ((*__nc_this_3.vtable)
                    .construction_context)(__nc_this_3.object, __nc_out_3.as_mut_ptr())
            };
            if __nc_status_3.is_err() {
                return crate::ComResult::Err(__nc_status_3);
            }
            crate::ComResult::Ok({
                let __nc_result_3 = match unsafe { __nc_out_3.assume_init().take() } {
                    ::core::result::Result::Ok(__nc_ok_4) => __nc_ok_4,
                    ::core::result::Result::Err(__nc_error_4) => {
                        return crate::ComResult::Err(__nc_error_4);
                    }
                };
                match unsafe { __nc_result_3.__nc_decode() } {
                    ::core::result::Result::Ok(__nc_ok_5) => __nc_ok_5,
                    ::core::result::Result::Err(__nc_error_5) => {
                        return crate::ComResult::Err(__nc_error_5);
                    }
                }
            })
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
    /// Distinct projections in derived-first, declared-parent order.
    /// Shared ancestors occur once; repeated identities must have the same ABI.
    pub const INTERFACE_CHAIN: [crate::NcInterfaceId; 2usize] = [
        <Self as crate::ComInterface>::INTERFACE_ID,
        crate::serialization::IDeserializerAbi::INTERFACE_CHAIN[0usize],
    ];
}
impl IObjectReaderAbi {
    #[doc(hidden)]
    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [
        238u8, 82u8, 197u8, 18u8, 222u8, 194u8, 251u8, 126u8, 71u8, 222u8, 108u8, 187u8,
        208u8, 187u8, 96u8, 206u8, 151u8, 29u8, 115u8, 157u8, 164u8, 203u8, 161u8, 220u8,
        249u8, 244u8, 183u8, 190u8, 24u8, 105u8, 72u8, 77u8,
    ];
}
/// One call-scoped object body. Inherited value slots use the same exclusive gate.
/// IDL source: `neocogi/com/persistence/objects.ncidl:12:11` (module `neocogi.com.persistence`).
pub trait IObjectWriter: crate::serialization::ISerializer {
    /// Writes an owning reference to an Arc definition.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:14:8` (module `neocogi.com.persistence`).
    fn write_arc(
        &mut self,
        source: crate::SharedBorrow<'_, crate::IUnknown>,
    ) -> crate::ComResult<(), crate::NcStatus>;
    /// Writes a weak reference to an Arc definition.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:16:8` (module `neocogi.com.persistence`).
    fn write_weak(
        &mut self,
        source: crate::WeakBorrow<'_, crate::IUnknown>,
    ) -> crate::ComResult<(), crate::NcStatus>;
    /// Writes an inline exclusive object.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:18:8` (module `neocogi.com.persistence`).
    fn write_box(
        &mut self,
        source: crate::BoxBorrow<'_, self::IPersistableAbi>,
    ) -> crate::ComResult<(), crate::NcStatus>;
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
    /// Writes an owning reference to an Arc definition.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:14:8` (module `neocogi.com.persistence`).
    ///Raw COM ABI vtable slot for [`IObjectWriter::write_arc`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///- `source` uses ABI storage `crate :: NcRawSharedBorrow < crate :: IUnknown >` for `crate :: SharedBorrow < '_ , crate :: IUnknown >`. Supply a complete exact shared owner pair. Keep the original strong reference live during the call and its selected table, metadata and code live for all owners retained from this borrow.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub write_arc: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0: crate::NcRawSharedBorrow<crate::IUnknown>,
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Writes a weak reference to an Arc definition.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:16:8` (module `neocogi.com.persistence`).
    ///Raw COM ABI vtable slot for [`IObjectWriter::write_weak`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///- `source` uses ABI storage `crate :: NcSharedWeakRaw` for `crate :: WeakBorrow < '_ , crate :: IUnknown >`. Supply a non-null weak control pointer and retain its weak reference for the call, including if the value has expired.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub write_weak: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_0: crate::NcSharedWeakRaw,
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
    /// Writes an inline exclusive object.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:18:8` (module `neocogi.com.persistence`).
    ///Raw COM ABI vtable slot for [`IObjectWriter::write_box`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///- `source` uses ABI storage `crate :: NcRawBoxedBorrow < self :: IPersistableAbi >` for `crate :: BoxBorrow < '_ , self :: IPersistableAbi >`. Supply a complete exact read-only pair backed by a live boxed owner retained for the call.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub write_box: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0_1: crate::NcRawBoxedBorrow<self::IPersistableAbi>,
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
}
unsafe impl crate::ComInterface for IObjectWriterAbi {
    const INTERFACE_ID: crate::NcInterfaceId = crate::NcInterfaceId::new(
        crate::NcGuid {
            data1: 77297659u32,
            data2: 51965u16,
            data3: 24261u16,
            data4: [176u8, 100u8, 239u8, 41u8, 246u8, 213u8, 239u8, 76u8],
        },
        crate::NcAbiDigest::from_static(
            b"1}2\xB3\x82E\xDD\xBE.\xF1\xBF[Q\xE5\xC2\xB0\xAAK\xD6\tz\xCD\xC7\x04\xC0\xBCy\xFE\xEDl\xC7\xAA",
        ),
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
    const __NC_INTERFACE_CHAIN: &'static [crate::NcInterfaceId] = &Self::INTERFACE_CHAIN;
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
        identity as __nc_this_0, identity as __nc_status_0, identity as __nc_result_0,
        identity as __nc_out_0, identity as __nc_ok, identity as __nc_error,
        identity as __nc_ok_0, identity as __nc_error_0, identity as __nc_this_1,
        identity as __nc_status_1, identity as __nc_result_1, identity as __nc_out_1,
        identity as __nc_ok_1, identity as __nc_error_1, identity as __nc_ok_2,
        identity as __nc_error_2, identity as __nc_this_2, identity as __nc_status_2,
        identity as __nc_result_2, identity as __nc_out_2, identity as __nc_ok_3,
        identity as __nc_error_3, identity as __nc_ok_4, identity as __nc_error_4,
    };
    impl IObjectWriterWrapper {
        /// Writes an owning reference to an Arc definition.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:14:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IObjectWriter::write_arc`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `source` supplies a call-scoped `SharedBorrow` while the original credit remains with its owner.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn write_arc(
            &mut self,
            __nc_arg_0: crate::SharedBorrow<'_, crate::IUnknown>,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            let __nc_status_0 = unsafe {
                ((*__nc_this_0.vtable)
                    .write_arc)(
                    __nc_this_0.object,
                    __nc_arg_0.as_raw(),
                    __nc_out_0.as_mut_ptr(),
                )
            };
            if __nc_status_0.is_err() {
                return crate::ComResult::Err(__nc_status_0);
            }
            {
                let () = {
                    let __nc_result_0 = match unsafe {
                        __nc_out_0.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok) => __nc_ok,
                        ::core::result::Result::Err(__nc_error) => {
                            return crate::ComResult::Err(__nc_error);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_0) } {
                        ::core::result::Result::Ok(__nc_ok_0) => __nc_ok_0,
                        ::core::result::Result::Err(__nc_error_0) => {
                            return crate::ComResult::Err(__nc_error_0);
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Writes a weak reference to an Arc definition.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:16:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IObjectWriter::write_weak`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `source` supplies a call-scoped `WeakBorrow` while the original credit remains with its owner.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn write_weak(
            &mut self,
            __nc_arg_0_0: crate::WeakBorrow<'_, crate::IUnknown>,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let mut __nc_out_1 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_1 = self.__nc_pointer.as_raw();
            let __nc_status_1 = unsafe {
                ((*__nc_this_1.vtable)
                    .write_weak)(
                    __nc_this_1.object,
                    __nc_arg_0_0.as_raw(),
                    __nc_out_1.as_mut_ptr(),
                )
            };
            if __nc_status_1.is_err() {
                return crate::ComResult::Err(__nc_status_1);
            }
            {
                let () = {
                    let __nc_result_1 = match unsafe {
                        __nc_out_1.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_1) => __nc_ok_1,
                        ::core::result::Result::Err(__nc_error_1) => {
                            return crate::ComResult::Err(__nc_error_1);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_1) } {
                        ::core::result::Result::Ok(__nc_ok_2) => __nc_ok_2,
                        ::core::result::Result::Err(__nc_error_2) => {
                            return crate::ComResult::Err(__nc_error_2);
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
        /// Writes an inline exclusive object.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:18:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IObjectWriter::write_box`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `source` supplies a call-scoped `BoxBorrow` while the original credit remains with its owner.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn write_box(
            &mut self,
            __nc_arg_0_1: crate::BoxBorrow<'_, self::IPersistableAbi>,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let mut __nc_out_2 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_2 = self.__nc_pointer.as_raw();
            let __nc_status_2 = unsafe {
                ((*__nc_this_2.vtable)
                    .write_box)(
                    __nc_this_2.object,
                    __nc_arg_0_1.as_raw(),
                    __nc_out_2.as_mut_ptr(),
                )
            };
            if __nc_status_2.is_err() {
                return crate::ComResult::Err(__nc_status_2);
            }
            {
                let () = {
                    let __nc_result_2 = match unsafe {
                        __nc_out_2.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok_3) => __nc_ok_3,
                        ::core::result::Result::Err(__nc_error_3) => {
                            return crate::ComResult::Err(__nc_error_3);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_2) } {
                        ::core::result::Result::Ok(__nc_ok_4) => __nc_ok_4,
                        ::core::result::Result::Err(__nc_error_4) => {
                            return crate::ComResult::Err(__nc_error_4);
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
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
    /// Distinct projections in derived-first, declared-parent order.
    /// Shared ancestors occur once; repeated identities must have the same ABI.
    pub const INTERFACE_CHAIN: [crate::NcInterfaceId; 2usize] = [
        <Self as crate::ComInterface>::INTERFACE_ID,
        crate::serialization::ISerializerAbi::INTERFACE_CHAIN[0usize],
    ];
}
impl IObjectWriterAbi {
    #[doc(hidden)]
    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [
        154u8, 113u8, 60u8, 26u8, 174u8, 217u8, 186u8, 252u8, 181u8, 5u8, 88u8, 242u8,
        152u8, 21u8, 22u8, 183u8, 26u8, 232u8, 129u8, 245u8, 185u8, 14u8, 213u8, 116u8,
        5u8, 230u8, 41u8, 134u8, 133u8, 51u8, 171u8, 117u8,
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
    ) -> crate::ComResult<(), crate::NcStatus>;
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
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///- `writer` uses ABI storage `crate :: ComRaw < self :: IObjectWriterAbi >` for `crate :: ComMut < '_ , self :: IObjectWriterAbi >`. Supply two non-null pointers to the exact interface with exclusive target access through the call.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub write: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0: crate::ComRaw<self::IObjectWriterAbi>,
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
}
unsafe impl crate::ComInterface for IPersistableAbi {
    const INTERFACE_ID: crate::NcInterfaceId = crate::NcInterfaceId::new(
        crate::NcGuid {
            data1: 1888826366u32,
            data2: 2270u16,
            data3: 21695u16,
            data4: [141u8, 234u8, 184u8, 83u8, 224u8, 13u8, 180u8, 88u8],
        },
        crate::NcAbiDigest::from_static(
            b"\xDD\xD1\r\xF9\x87J\x07\xCF\xE8^c\x8DI\xA1a98\x13\n\0-\xD4@\xCCl\x972\\-{\x03C",
        ),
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
    const __NC_INTERFACE_CHAIN: &'static [crate::NcInterfaceId] = &Self::INTERFACE_CHAIN;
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
        identity as __nc_result_0, identity as __nc_out_0, identity as __nc_ok,
        identity as __nc_error, identity as __nc_ok_0, identity as __nc_error_0,
    };
    impl IPersistableWrapper {
        /// Writes the current concrete object's typed fields.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:8:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IPersistable::write`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `writer` is a required mutable borrow of the `self :: IObjectWriterAbi` interface for the call.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn write(
            &self,
            __nc_arg_0: crate::ComMut<'_, self::IObjectWriterAbi>,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            let __nc_status_0 = unsafe {
                ((*__nc_this_0.vtable)
                    .write)(
                    __nc_this_0.object,
                    __nc_arg_0.as_raw(),
                    __nc_out_0.as_mut_ptr(),
                )
            };
            if __nc_status_0.is_err() {
                return crate::ComResult::Err(__nc_status_0);
            }
            {
                let () = {
                    let __nc_result_0 = match unsafe {
                        __nc_out_0.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok) => __nc_ok,
                        ::core::result::Result::Err(__nc_error) => {
                            return crate::ComResult::Err(__nc_error);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_0) } {
                        ::core::result::Result::Ok(__nc_ok_0) => __nc_ok_0,
                        ::core::result::Result::Err(__nc_error_0) => {
                            return crate::ComResult::Err(__nc_error_0);
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
    }
};
impl IPersistableAbi {
    /// Distinct projections in derived-first, declared-parent order.
    /// Shared ancestors occur once; repeated identities must have the same ABI.
    pub const INTERFACE_CHAIN: [crate::NcInterfaceId; 1usize] = [
        <Self as crate::ComInterface>::INTERFACE_ID,
    ];
}
impl IPersistableAbi {
    #[doc(hidden)]
    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [
        140u8, 0u8, 61u8, 32u8, 20u8, 214u8, 120u8, 179u8, 201u8, 134u8, 213u8, 14u8,
        231u8, 149u8, 217u8, 142u8, 83u8, 195u8, 88u8, 223u8, 213u8, 64u8, 38u8, 75u8,
        243u8, 206u8, 197u8, 126u8, 37u8, 129u8, 23u8, 73u8,
    ];
}
/// Deferred assignment to an independently retained weak field.
/// IDL source: `neocogi/com/persistence/objects.ncidl:34:11` (module `neocogi.com.persistence`).
pub trait IWeakAssignment {
    /// Initializes the field with a weak credit of this completed target.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:36:8` (module `neocogi.com.persistence`).
    fn assign(
        &self,
        target: crate::SharedBorrow<'_, crate::IUnknown>,
    ) -> crate::ComResult<(), crate::NcStatus>;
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
    /// IDL source: `neocogi/com/persistence/objects.ncidl:36:8` (module `neocogi.com.persistence`).
    ///Raw COM ABI vtable slot for [`IWeakAssignment::assign`].
    ///
    ///Returns `NcStatus`; the `out` pointer is initialized only when the returned status is successful.
    ///Native success delivers a tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be valid writable storage that satisfies the call's aliasing rules.
    ///- `target` uses ABI storage `crate :: NcRawSharedBorrow < crate :: IUnknown >` for `crate :: SharedBorrow < '_ , crate :: IUnknown >`. Supply a complete exact shared owner pair. Keep the original strong reference live during the call and its selected table, metadata and code live for all owners retained from this borrow.
    ///
    ///The success payload is `< () as crate :: ComValue > :: AbiRepr`.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub assign: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_arg_0: crate::NcRawSharedBorrow<crate::IUnknown>,
        __nc_out: *mut crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
    ) -> crate::NcStatus,
}
unsafe impl crate::ComInterface for IWeakAssignmentAbi {
    const INTERFACE_ID: crate::NcInterfaceId = crate::NcInterfaceId::new(
        crate::NcGuid {
            data1: 3597319761u32,
            data2: 56214u16,
            data3: 23455u16,
            data4: [185u8, 98u8, 61u8, 156u8, 30u8, 241u8, 221u8, 133u8],
        },
        crate::NcAbiDigest::from_static(
            b"\xD8f!8\xF9\xAC\x84\xA1T\xF5\xDC\xC6\xB8Z\x8F\x0E.\xE1\x03!/\xFB\xF8\xD1\x99-\xA0\xC1\x86\xFD\xDD\xC3",
        ),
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
    const __NC_INTERFACE_CHAIN: &'static [crate::NcInterfaceId] = &Self::INTERFACE_CHAIN;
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
        identity as __nc_result_0, identity as __nc_out_0, identity as __nc_ok,
        identity as __nc_error, identity as __nc_ok_0, identity as __nc_error_0,
    };
    impl IWeakAssignmentWrapper {
        /// Initializes the field with a weak credit of this completed target.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:36:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IWeakAssignment::assign`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the out value only when the returned status is successful.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `target` supplies a call-scoped `SharedBorrow` while the original credit remains with its owner.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn assign(
            &self,
            __nc_arg_0: crate::SharedBorrow<'_, crate::IUnknown>,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                crate::NcMethodResult<<() as crate::ComValue>::AbiRepr>,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            let __nc_status_0 = unsafe {
                ((*__nc_this_0.vtable)
                    .assign)(
                    __nc_this_0.object,
                    __nc_arg_0.as_raw(),
                    __nc_out_0.as_mut_ptr(),
                )
            };
            if __nc_status_0.is_err() {
                return crate::ComResult::Err(__nc_status_0);
            }
            {
                let () = {
                    let __nc_result_0 = match unsafe {
                        __nc_out_0.assume_init_ref().ok_ref()
                    } {
                        ::core::result::Result::Ok(__nc_ok) => __nc_ok,
                        ::core::result::Result::Err(__nc_error) => {
                            return crate::ComResult::Err(__nc_error);
                        }
                    };
                    match unsafe { crate::decode_inline::<()>(__nc_result_0) } {
                        ::core::result::Result::Ok(__nc_ok_0) => __nc_ok_0,
                        ::core::result::Result::Err(__nc_error_0) => {
                            return crate::ComResult::Err(__nc_error_0);
                        }
                    }
                };
                crate::ComResult::Ok(())
            }
        }
    }
};
impl IWeakAssignmentAbi {
    /// Distinct projections in derived-first, declared-parent order.
    /// Shared ancestors occur once; repeated identities must have the same ABI.
    pub const INTERFACE_CHAIN: [crate::NcInterfaceId; 1usize] = [
        <Self as crate::ComInterface>::INTERFACE_ID,
    ];
}
impl IWeakAssignmentAbi {
    #[doc(hidden)]
    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [
        31u8, 126u8, 149u8, 233u8, 251u8, 137u8, 150u8, 104u8, 27u8, 65u8, 99u8, 32u8,
        163u8, 207u8, 116u8, 164u8, 188u8, 144u8, 77u8, 226u8, 185u8, 86u8, 1u8, 54u8,
        238u8, 71u8, 249u8, 93u8, 145u8, 110u8, 228u8, 105u8,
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
        ::core::matches!(< crate ::serialization::IDeserializerAbi as crate
        ::ComInterface > ::THREADING, crate ::NcAbiThreadingMode::LocalOnly),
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
        ::NcAbiDigest::from_static(b"\xD9\x0B`%\x82\xBF\xD7\xFC\x08@\x15;0\xC5\x95\x0E0j\x0B\x88~H\xBB^1\xC4\xF6?\xE1Cj\x8B")),
        "IDL binding mismatch: neocogi.com.serialization.IDeserializer at crate::serialization::IDeserializerAbi"
    );
    ::core::assert!(
        ::core::matches!(crate ::serialization::IDeserializerAbi::__NC_RUST_BINDING,
        [0u8, 132u8, 61u8, 73u8, 184u8, 14u8, 197u8, 28u8, 2u8, 69u8, 148u8, 134u8,
        113u8, 83u8, 59u8, 75u8, 182u8, 131u8, 249u8, 129u8, 232u8, 63u8, 226u8, 4u8,
        34u8, 22u8, 47u8, 116u8, 214u8, 55u8, 232u8, 203u8]),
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
        ::core::matches!(< crate ::serialization::ISerializerAbi as crate ::ComInterface
        > ::THREADING, crate ::NcAbiThreadingMode::LocalOnly),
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
        ::NcAbiDigest::from_static(b"$\xE5\xF7\xAA\xAE\xEB\xF3\xD3j5\x9F\x10\xFB\xDB\xB2\xEB\x99\xE4#\xB2\xFCf\x18|\xF4v\x90\xF0\xEF\xA7~J")),
        "IDL binding mismatch: neocogi.com.serialization.ISerializer at crate::serialization::ISerializerAbi"
    );
    ::core::assert!(
        ::core::matches!(crate ::serialization::ISerializerAbi::__NC_RUST_BINDING, [59u8,
        21u8, 114u8, 211u8, 40u8, 50u8, 63u8, 105u8, 23u8, 188u8, 40u8, 86u8, 206u8,
        178u8, 101u8, 213u8, 167u8, 200u8, 211u8, 191u8, 116u8, 66u8, 203u8, 254u8,
        149u8, 135u8, 79u8, 52u8, 219u8, 60u8, 225u8, 82u8]),
        "IDL binding mismatch: neocogi.com.serialization.ISerializer at crate::serialization::ISerializerAbi"
    );
};
