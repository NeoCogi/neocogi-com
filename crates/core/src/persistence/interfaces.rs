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
    183u8, 212u8, 194u8, 18u8, 70u8, 205u8, 89u8, 184u8, 94u8, 14u8, 251u8, 123u8, 163u8,
    69u8, 48u8, 185u8, 42u8, 197u8, 9u8, 250u8, 100u8, 169u8, 53u8, 10u8, 129u8, 93u8,
    20u8, 122u8, 169u8, 106u8, 37u8, 127u8,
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
    /// Directional cases may also contain ordinary self-contained data.
    #[doc(hidden)]
    pub const __NC_INLINE: ::core::primitive::bool = true;
    /// Every copied field can deliver all valid values without failure.
    #[doc(hidden)]
    pub const __NC_INFALLIBLE: ::core::primitive::bool = true;
    /// Writes the active tag and its fields.
    #[doc(hidden)]
    pub fn __nc_encode(
        __nc_value: self::ComOptionInstance2bb307c883f75d859a4aee695ae73155,
    ) -> ::core::result::Result<Self, crate::NcStatus> {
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
    }
}
const _: () = {
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        self::__nc_idl_type_definition_0_2bb307c883f75d859a4aee695ae73155_wire::__NC_INLINE,
        "matched enum requires inline fields"
    );
};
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
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `crate :: NcRawSharedOwner < crate :: IUnknown >` for `crate :: ComArc < crate :: IUnknown >`. The caller receives one shared owner and releases it when finished.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub read_arc: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            crate::NcRawSharedOwner<crate::IUnknown>,
            crate::NcStatus,
        >,
    ),
    /// Constructs and returns an inline exclusive owner.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:26:8` (module `neocogi.com.persistence`).
    ///Raw COM ABI vtable slot for [`IObjectReader::read_box`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `crate :: ComBox < crate :: IUnknown >` for `crate :: ComBox < crate :: IUnknown >`. The caller receives the sole exclusive owner; interface queries cannot duplicate it.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub read_box: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            crate::ComBox<crate::IUnknown>,
            crate::NcStatus,
        >,
    ),
    /// Binds a weak field once all of the shared definitions are available.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:28:8` (module `neocogi.com.persistence`).
    ///Raw COM ABI vtable slot for [`IObjectReader::read_weak_into`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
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
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Provides an optional caller-supplied construction capability.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:30:8` (module `neocogi.com.persistence`).
    ///Raw COM ABI vtable slot for [`IObjectReader::construction_context`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
    ///
    ///The success payload is `self :: __nc_idl_type_definition_0_2bb307c883f75d859a4aee695ae73155_wire`. The signed ordinal tag selects the active enum case. An owning case transfers one strong reference to the caller.
    #[allow(
        clippy::type_complexity,
        reason = "Raw vtable slots retain the exact flattened IDL ABI."
    )]
    pub construction_context: unsafe extern "C" fn(
        __nc_this: *mut ::core::ffi::c_void,
        __nc_out: *mut crate::ValueResult<
            self::__nc_idl_type_definition_0_2bb307c883f75d859a4aee695ae73155_wire,
            crate::NcStatus,
        >,
    ),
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
            b"P\xC3x(|\xD7\x19!\x7F\x1Co\xCE\x1B1\xA4\xBC\xB9\x82\x0B\xA3*\xDE=o\xEA&.\xE4\xC2\x1C\xA7\xEB",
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
    fn __nc_wrapper_ref(
        __nc_pointer: &crate::ComInterfacePointer<Self>,
    ) -> &Self::Wrapper {
        unsafe { &*(::core::ptr::from_ref(__nc_pointer) as *const IObjectReaderWrapper) }
    }
    fn __nc_wrapper_mut(
        __nc_pointer: &mut crate::ComInterfacePointer<Self>,
    ) -> &mut Self::Wrapper {
        unsafe {
            &mut *(::core::ptr::from_mut(__nc_pointer) as *mut IObjectReaderWrapper)
        }
    }
}
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_arg_0, identity as __nc_this_0, identity as __nc_result_0,
        identity as __nc_out_0, identity as __nc_ok, identity as __nc_error,
        identity as __nc_ok_0, identity as __nc_error_0, identity as __nc_this_1,
        identity as __nc_out_1, identity as __nc_ok_1, identity as __nc_error_1,
        identity as __nc_this_2, identity as __nc_result_2, identity as __nc_out_2,
        identity as __nc_ok_2, identity as __nc_error_2, identity as __nc_ok_3,
        identity as __nc_error_3, identity as __nc_this_3, identity as __nc_result_3,
        identity as __nc_out_3, identity as __nc_ok_4, identity as __nc_error_4,
        identity as __nc_ok_5, identity as __nc_error_5,
    };
    impl IObjectReaderWrapper {
        /// Retrieves an owner of an earlier shared definition.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:24:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IObjectReader::read_arc`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `crate :: ComArc < crate :: IUnknown >`. The caller receives one shared owner and releases it when finished.
        pub fn read_arc(
            &mut self,
        ) -> crate::ComResult<crate::ComArc<crate::IUnknown>, crate::NcStatus> {
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                crate::ValueResult<
                    crate::NcRawSharedOwner<crate::IUnknown>,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_0.vtable)
                    .read_arc)(__nc_this_0.object, __nc_out_0.as_mut_ptr())
            };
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
                        return crate::ComResult::Err(__nc_error_0.normalize_error());
                    }
                }
            })
        }
        /// Constructs and returns an inline exclusive owner.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:26:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IObjectReader::read_box`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///
        ///On success, returns `crate :: ComBox < crate :: IUnknown >`. The caller receives the sole exclusive owner; interface queries cannot duplicate it.
        pub fn read_box(
            &mut self,
        ) -> crate::ComResult<crate::ComBox<crate::IUnknown>, crate::NcStatus> {
            let mut __nc_out_1 = ::core::mem::MaybeUninit::<
                crate::ValueResult<crate::ComBox<crate::IUnknown>, crate::NcStatus>,
            >::uninit();
            let __nc_this_1 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_1.vtable)
                    .read_box)(__nc_this_1.object, __nc_out_1.as_mut_ptr())
            };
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `assignment` supplies a call-scoped `SharedBorrow` while the original credit remains with its owner.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn read_weak_into(
            &mut self,
            __nc_arg_0: crate::SharedBorrow<'_, self::IWeakAssignmentAbi>,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let mut __nc_out_2 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_2 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_2.vtable)
                    .read_weak_into)(
                    __nc_this_2.object,
                    __nc_arg_0.as_raw(),
                    __nc_out_2.as_mut_ptr(),
                )
            };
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
                            return crate::ComResult::Err(__nc_error_3.normalize_error());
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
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
                crate::ValueResult<
                    self::__nc_idl_type_definition_0_2bb307c883f75d859a4aee695ae73155_wire,
                    crate::NcStatus,
                >,
            >::uninit();
            let __nc_this_3 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_3.vtable)
                    .construction_context)(__nc_this_3.object, __nc_out_3.as_mut_ptr())
            };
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
                        return crate::ComResult::Err(__nc_error_5.normalize_error());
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
        250u8, 78u8, 159u8, 14u8, 34u8, 235u8, 134u8, 251u8, 56u8, 141u8, 110u8, 146u8,
        60u8, 225u8, 101u8, 182u8, 158u8, 38u8, 185u8, 57u8, 77u8, 80u8, 65u8, 84u8,
        193u8, 96u8, 167u8, 173u8, 21u8, 195u8, 108u8, 98u8,
    ];
}
const _: () = {
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
const _: () = {
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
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
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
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
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Writes a weak reference to an Arc definition.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:16:8` (module `neocogi.com.persistence`).
    ///Raw COM ABI vtable slot for [`IObjectWriter::write_weak`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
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
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
    /// Writes an inline exclusive object.
    /// IDL source: `neocogi/com/persistence/objects.ncidl:18:8` (module `neocogi.com.persistence`).
    ///Raw COM ABI vtable slot for [`IObjectWriter::write_box`].
    ///
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have exclusive target access across all projections for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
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
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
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
            b"\x84l\xBCA\xEC\x03\xD8\xE8\tf\xB5\xBE\xACv\xA3h3\tw\xFF\x84ra\xF1C\xF6'b\x19\xA6\xE0\xE7",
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
    fn __nc_wrapper_ref(
        __nc_pointer: &crate::ComInterfacePointer<Self>,
    ) -> &Self::Wrapper {
        unsafe { &*(::core::ptr::from_ref(__nc_pointer) as *const IObjectWriterWrapper) }
    }
    fn __nc_wrapper_mut(
        __nc_pointer: &mut crate::ComInterfacePointer<Self>,
    ) -> &mut Self::Wrapper {
        unsafe {
            &mut *(::core::ptr::from_mut(__nc_pointer) as *mut IObjectWriterWrapper)
        }
    }
}
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_arg_0, identity as __nc_arg_0_0, identity as __nc_arg_0_1,
        identity as __nc_this_0, identity as __nc_result_0, identity as __nc_out_0,
        identity as __nc_ok, identity as __nc_error, identity as __nc_ok_0,
        identity as __nc_error_0, identity as __nc_this_1, identity as __nc_result_1,
        identity as __nc_out_1, identity as __nc_ok_1, identity as __nc_error_1,
        identity as __nc_ok_2, identity as __nc_error_2, identity as __nc_this_2,
        identity as __nc_result_2, identity as __nc_out_2, identity as __nc_ok_3,
        identity as __nc_error_3, identity as __nc_ok_4, identity as __nc_error_4,
    };
    impl IObjectWriterWrapper {
        /// Writes an owning reference to an Arc definition.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:14:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IObjectWriter::write_arc`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `source` supplies a call-scoped `SharedBorrow` while the original credit remains with its owner.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn write_arc(
            &mut self,
            __nc_arg_0: crate::SharedBorrow<'_, crate::IUnknown>,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_0.vtable)
                    .write_arc)(
                    __nc_this_0.object,
                    __nc_arg_0.as_raw(),
                    __nc_out_0.as_mut_ptr(),
                )
            };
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
                            return crate::ComResult::Err(__nc_error_0.normalize_error());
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `source` supplies a call-scoped `WeakBorrow` while the original credit remains with its owner.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn write_weak(
            &mut self,
            __nc_arg_0_0: crate::WeakBorrow<'_, crate::IUnknown>,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let mut __nc_out_1 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_1 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_1.vtable)
                    .write_weak)(
                    __nc_this_1.object,
                    __nc_arg_0_0.as_raw(),
                    __nc_out_1.as_mut_ptr(),
                )
            };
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
                            return crate::ComResult::Err(__nc_error_2.normalize_error());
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
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `source` supplies a call-scoped `BoxBorrow` while the original credit remains with its owner.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn write_box(
            &mut self,
            __nc_arg_0_1: crate::BoxBorrow<'_, self::IPersistableAbi>,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let mut __nc_out_2 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_2 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_2.vtable)
                    .write_box)(
                    __nc_this_2.object,
                    __nc_arg_0_1.as_raw(),
                    __nc_out_2.as_mut_ptr(),
                )
            };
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
                            return crate::ComResult::Err(__nc_error_4.normalize_error());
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
        173u8, 45u8, 81u8, 251u8, 6u8, 43u8, 131u8, 63u8, 36u8, 133u8, 253u8, 2u8, 112u8,
        178u8, 34u8, 75u8, 172u8, 142u8, 108u8, 192u8, 141u8, 113u8, 172u8, 216u8, 155u8,
        228u8, 241u8, 15u8, 17u8, 44u8, 77u8, 99u8,
    ];
}
const _: () = {
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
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
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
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
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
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
            b"\xD3\x04z*5\0&d\x9F\xFDQ\xF9U\x91sEt\x85\x02\x8C\xF8M\x11\xD3YF\xBA\x9B&\xD1\x87\xDC",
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
    fn __nc_wrapper_ref(
        __nc_pointer: &crate::ComInterfacePointer<Self>,
    ) -> &Self::Wrapper {
        unsafe { &*(::core::ptr::from_ref(__nc_pointer) as *const IPersistableWrapper) }
    }
    fn __nc_wrapper_mut(
        __nc_pointer: &mut crate::ComInterfacePointer<Self>,
    ) -> &mut Self::Wrapper {
        unsafe {
            &mut *(::core::ptr::from_mut(__nc_pointer) as *mut IPersistableWrapper)
        }
    }
}
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_arg_0, identity as __nc_this_0, identity as __nc_result_0,
        identity as __nc_out_0, identity as __nc_ok, identity as __nc_error,
        identity as __nc_ok_0, identity as __nc_error_0,
    };
    impl IPersistableWrapper {
        /// Writes the current concrete object's typed fields.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:8:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IPersistable::write`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `writer` is a required mutable borrow of the `self :: IObjectWriterAbi` interface for the call.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn write(
            &self,
            __nc_arg_0: crate::ComMut<'_, self::IObjectWriterAbi>,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_0.vtable)
                    .write)(
                    __nc_this_0.object,
                    __nc_arg_0.as_raw(),
                    __nc_out_0.as_mut_ptr(),
                )
            };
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
                            return crate::ComResult::Err(__nc_error_0.normalize_error());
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
        58u8, 169u8, 104u8, 88u8, 88u8, 102u8, 24u8, 152u8, 45u8, 88u8, 199u8, 62u8,
        93u8, 115u8, 232u8, 17u8, 200u8, 163u8, 246u8, 106u8, 155u8, 39u8, 187u8, 119u8,
        100u8, 187u8, 0u8, 150u8, 107u8, 53u8, 5u8, 194u8,
    ];
}
const _: () = {
    ::core::assert!(
        < () as crate ::ComValue > ::INLINE, "matched ABI requires an inline codec"
    );
};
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
    ///Returns void. Every normal return initializes the active representation in the caller’s `out` slot.
    ///Delivery initializes the declared tagged result. Only `Ok` transfers the following value and publishes buffer counts. `Err` carries the exact status payload.
    ///
    ///# Safety
    ///
    ///`this` must be the live allocation address paired with this table.
    ///The caller must have shared target access for the call.
    ///The receiver and its arguments must jointly obey their borrowing and threading rules, including any outstanding borrows of those targets.
    ///`out` must be aligned, exclusively writable storage disjoint from all inputs and other outputs. Old contents may be uninitialized.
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
        __nc_out: *mut crate::ValueResult<
            <() as crate::ComValue>::AbiRepr,
            crate::NcStatus,
        >,
    ),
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
            b"\xDC\xADRj\xE8Q\x84\xD5\xC9x2\xAB\xE1\x81\xBA\xA6\x1F}L\xDC6\xE7\x9D0\xC7Q\x89\xBAU\xF5\x98E",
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
    fn __nc_wrapper_ref(
        __nc_pointer: &crate::ComInterfacePointer<Self>,
    ) -> &Self::Wrapper {
        unsafe {
            &*(::core::ptr::from_ref(__nc_pointer) as *const IWeakAssignmentWrapper)
        }
    }
    fn __nc_wrapper_mut(
        __nc_pointer: &mut crate::ComInterfacePointer<Self>,
    ) -> &mut Self::Wrapper {
        unsafe {
            &mut *(::core::ptr::from_mut(__nc_pointer) as *mut IWeakAssignmentWrapper)
        }
    }
}
const _: () = {
    #[allow(unused_imports)]
    use ::core::convert::{
        identity as __nc_arg_0, identity as __nc_this_0, identity as __nc_result_0,
        identity as __nc_out_0, identity as __nc_ok, identity as __nc_error,
        identity as __nc_ok_0, identity as __nc_error_0,
    };
    impl IWeakAssignmentWrapper {
        /// Initializes the field with a weak credit of this completed target.
        /// IDL source: `neocogi/com/persistence/objects.ncidl:36:8` (module `neocogi.com.persistence`).
        ///
        ///Calls [`IWeakAssignment::assign`] through the generated COM ABI vtable.
        ///
        ///This safe wrapper creates an uninitialized ABI out slot, invokes the raw vtable function, and reads the selected value on normal return.
        ///A delivered error or a failure preparing, dispatching or completing the call returns `ComResult::Err`. Neither publishes output buffers.
        ///- `target` supplies a call-scoped `SharedBorrow` while the original credit remains with its owner.
        ///
        ///On success, returns `()` from the ABI out slot.
        pub fn assign(
            &self,
            __nc_arg_0: crate::SharedBorrow<'_, crate::IUnknown>,
        ) -> crate::ComResult<(), crate::NcStatus> {
            let mut __nc_out_0 = ::core::mem::MaybeUninit::<
                crate::ValueResult<<() as crate::ComValue>::AbiRepr, crate::NcStatus>,
            >::uninit();
            let __nc_this_0 = self.__nc_pointer.as_raw();
            unsafe {
                ((*__nc_this_0.vtable)
                    .assign)(
                    __nc_this_0.object,
                    __nc_arg_0.as_raw(),
                    __nc_out_0.as_mut_ptr(),
                )
            };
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
                            return crate::ComResult::Err(__nc_error_0.normalize_error());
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
        194u8, 45u8, 182u8, 18u8, 207u8, 247u8, 61u8, 23u8, 32u8, 30u8, 140u8, 93u8,
        160u8, 155u8, 131u8, 151u8, 178u8, 88u8, 130u8, 99u8, 152u8, 29u8, 106u8, 253u8,
        205u8, 19u8, 116u8, 55u8, 19u8, 108u8, 214u8, 142u8,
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
        ::NcAbiDigest::from_static(b"\xC4\x85\xD7\xFB\xFFhvz_\r \xEF\x05\x97\"`\xB6?f\xD7\x0B\xBB%\\\xA2\x8Cx\xFD\xACM(\xED")),
        "IDL binding mismatch: neocogi.com.serialization.IDeserializer at crate::serialization::IDeserializerAbi"
    );
    ::core::assert!(
        ::core::matches!(crate ::serialization::IDeserializerAbi::__NC_RUST_BINDING,
        [158u8, 203u8, 239u8, 37u8, 183u8, 101u8, 50u8, 242u8, 152u8, 78u8, 186u8, 116u8,
        137u8, 90u8, 131u8, 39u8, 42u8, 169u8, 210u8, 8u8, 43u8, 34u8, 173u8, 121u8,
        97u8, 131u8, 191u8, 75u8, 63u8, 59u8, 220u8, 120u8]),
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
        ::NcAbiDigest::from_static(b"J\xFB\xB0\x03%\xF5C\x9A\x98CJ\x89\x05\x91\x0F>{\x93\xF7v\x14\xC7A/\x81\xAC\xF2\x0B\xEB\xC7\xADa")),
        "IDL binding mismatch: neocogi.com.serialization.ISerializer at crate::serialization::ISerializerAbi"
    );
    ::core::assert!(
        ::core::matches!(crate ::serialization::ISerializerAbi::__NC_RUST_BINDING,
        [238u8, 171u8, 153u8, 239u8, 196u8, 227u8, 171u8, 37u8, 158u8, 50u8, 214u8,
        100u8, 203u8, 53u8, 160u8, 111u8, 137u8, 238u8, 242u8, 48u8, 104u8, 27u8, 184u8,
        103u8, 229u8, 64u8, 14u8, 110u8, 68u8, 192u8, 246u8, 196u8]),
        "IDL binding mismatch: neocogi.com.serialization.ISerializer at crate::serialization::ISerializerAbi"
    );
};
