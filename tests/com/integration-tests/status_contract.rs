#[allow(unused_imports, unused_macros)]
mod test_contracts {
    include!(concat!(env!("OUT_DIR"), "/test_contracts.rs"));
}
use neocogi_com_sdk::{ComResult, ComArc, IUnknown, NC_E_INVALID_ARG, NC_OK, NcStatus, com_object};

extern crate self as fixture_status_contract;
test_contracts::status_contract!();

#[com_object(interfaces(IInvalidStatus))]
pub struct InvalidStatusObject;

impl IInvalidStatus for InvalidStatusObject {
    fn plain(&self, status: NcStatus) -> ComResult<u32, NcStatus> {
        ComResult::Err(status)
    }

    fn object(&self, status: NcStatus) -> ComResult<ComArc<IUnknown>, NcStatus> {
        ComResult::Err(status)
    }

    fn void(&self, status: NcStatus) -> ComResult<(), NcStatus> {
        ComResult::Err(status)
    }
}

/// Unknown negative statuses remain failures with their original code across the ABI.
fn error_status_cases() -> [(NcStatus, NcStatus); 5] {
    [
        (NC_OK, NC_E_INVALID_ARG),
        (NcStatus::from_code(1), NC_E_INVALID_ARG),
        (NcStatus::from_code(-12), NcStatus::from_code(-12)),
        (NcStatus::from_code(-77), NcStatus::from_code(-77)),
        (NcStatus::from_code(i32::MIN), NcStatus::from_code(i32::MIN)),
    ]
}

#[test]
fn delivered_errors_preserve_the_exact_payload_for_every_return_shape() {
    use neocogi_com_sdk::NcMethodResult;

    let invalid = ComArc::<IInvalidStatusAbi>::new(InvalidStatusObject);
    let raw = invalid.as_raw();
    for (payload, _) in error_status_cases() {
        let mut plain = NcMethodResult::ok(17);
        let mut object = NcMethodResult::err(NC_OK);
        let mut unit = NcMethodResult::ok(0);
        // SAFETY: this pair is live and each tagged slot is distinct and writable.
        // Native success initializes precisely the selected arm of each record.
        unsafe {
            assert_eq!(((*raw.vtable).plain)(raw.object, payload, &mut plain), NC_OK);
            assert_eq!(((*raw.vtable).object)(raw.object, payload, &mut object), NC_OK);
            assert_eq!(((*raw.vtable).void)(raw.object, payload, &mut unit), NC_OK);
            assert_eq!(plain.take(), Err(payload));
            assert!(matches!(object.take(), Err(status) if status == payload));
            assert_eq!(unit.take(), Err(payload));
        }
        assert_eq!(invalid.plain(payload), ComResult::Err(payload));
        assert!(matches!(invalid.object(payload), ComResult::Err(status) if status == payload));
        assert_eq!(invalid.void(payload), ComResult::Err(payload));
    }
}

#[test]
fn generated_thunks_normalize_receiver_borrow_errors() {
    use core::ffi::c_void;
    use neocogi_com_sdk::{ComObject, ComRaw, ComRef, IUnknownVTable};

    struct ReceiverWithBorrowError {
        status: NcStatus,
    }

    // SAFETY: test-only object whose borrow hook intentionally returns a configured
    // status before method entry; its table is never used for Retain/Release.
    unsafe impl ComObject for ReceiverWithBorrowError {
        const UNKNOWN_VTABLE: &'static neocogi_com_sdk::NcObjectUnknownVTable =
            &neocogi_com_sdk::NcObjectUnknownVTable::ordinary(concat!(module_path!(), "::ReceiverWithBorrowError"));
        const VTABLES: &'static [*const IUnknownVTable] = &[Self::UNKNOWN_VTABLE.as_unknown_ptr()];

        unsafe fn borrow_abi_ref<'a>(object: core::ptr::NonNull<c_void>) -> Result<&'a Self, NcStatus> {
            // SAFETY: the caller passes the address of the live receiver below.
            let state = unsafe { object.cast::<Self>().as_ref() };
            Err(state.status)
        }
    }

    impl IInvalidStatus for ReceiverWithBorrowError {
        fn plain(&self, _status: NcStatus) -> ComResult<u32, NcStatus> {
            panic!("borrowing the receiver must fail before entering plain");
        }

        fn object(&self, _status: NcStatus) -> ComResult<ComArc<IUnknown>, NcStatus> {
            panic!("borrowing the receiver must fail before entering object");
        }

        fn void(&self, _status: NcStatus) -> ComResult<(), NcStatus> {
            panic!("borrowing the receiver must fail before entering void");
        }
    }

    for (raw_error, expected) in error_status_cases() {
        let mut target = ReceiverWithBorrowError { status: raw_error };
        let raw = ComRaw::<IInvalidStatusAbi> {
            object: core::ptr::from_mut(&mut target).cast(),
            vtable: &IInvalidStatusVtblFor::<ReceiverWithBorrowError>::VTABLE,
        };
        // SAFETY: target and static VTABLE stay live across the synchronous calls.
        let view = unsafe { ComRef::<IInvalidStatusAbi>::from_raw(raw) };

        let mut plain = neocogi_com_sdk::NcMethodResult::ok(0xfeed_beef);
        let mut object = neocogi_com_sdk::NcMethodResult::err(NC_OK);
        let mut unit = neocogi_com_sdk::NcMethodResult::ok(0);
        // SAFETY: the slots contain known sentinels, preserved on borrow refusal.
        unsafe {
            assert_eq!(((*raw.vtable).plain)(raw.object, NC_OK, &mut plain), expected);
            assert_eq!(((*raw.vtable).object)(raw.object, NC_OK, &mut object), expected);
            assert_eq!(((*raw.vtable).void)(raw.object, NC_OK, &mut unit), expected);
            assert_eq!(plain.take(), Ok(0xfeed_beef));
            assert!(matches!(object.take(), Err(NC_OK)));
            assert_eq!(unit.take(), Ok(0));
        }
        assert_eq!(view.plain(NC_OK), ComResult::Err(expected));
        assert!(matches!(view.object(NC_OK), ComResult::Err(status) if status == expected));
        assert_eq!(view.void(NC_OK), ComResult::Err(expected));
    }
}

#[test]
fn keyword_shaped_payload_variants_round_trip_without_identifier_collisions() {
    for value in [
        KeywordPayload::Move(7),
        KeywordPayload::Type(8),
        KeywordPayload::Crate(9),
        KeywordPayload::Empty(10),
    ] {
        let wire = neocogi_com_sdk::encode_inline(&value).unwrap();
        // SAFETY: checked inline encoding supplies valid self-contained storage.
        assert_eq!(unsafe { neocogi_com_sdk::decode_inline::<KeywordPayload>(&wire) }, Ok(value));
    }
}
