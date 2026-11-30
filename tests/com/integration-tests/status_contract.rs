#[allow(unused_imports, unused_macros)]
mod test_contracts {
    include!(concat!(env!("OUT_DIR"), "/test_contracts.rs"));
}
use neocogi_com_sdk::{ComArc, IUnknown, NC_E_INVALID_ARG, NC_OK, NcStatus, com_object};

extern crate self as fixture_status_contract;
test_contracts::status_contract!();

#[com_object(interfaces(IInvalidStatus))]
pub struct InvalidStatusObject;

impl IInvalidStatus for InvalidStatusObject {
    fn plain(&self, status: NcStatus) -> Result<u32, NcStatus> {
        Err(status)
    }

    fn object(&self, status: NcStatus) -> Result<ComArc<IUnknown>, NcStatus> {
        Err(status)
    }

    fn void(&self, status: NcStatus) -> Result<(), NcStatus> {
        Err(status)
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
fn generated_thunks_normalize_only_non_negative_errors_for_every_return_shape() {
    let invalid = ComArc::<IInvalidStatusAbi>::new(InvalidStatusObject);
    let raw = invalid.as_raw();

    for (invalid_error, expected) in error_status_cases() {
        let mut plain_out = 0xfeed_beef;
        // SAFETY: the queried pair is live and plain_out is writable u32 storage.
        let status = unsafe { ((*raw.vtable).plain)(raw.object, invalid_error, &mut plain_out) };
        assert_eq!(status, expected);
        assert_eq!(plain_out, 0xfeed_beef);
        assert_eq!(invalid.plain(invalid_error), Err(expected));

        let sentinel = neocogi_com_sdk::NcRawSharedLender::<IUnknown> {
            view: neocogi_com_sdk::ComRaw {
                object: core::ptr::dangling_mut(),
                vtable: core::ptr::null(),
            },
            ownership: core::ptr::dangling(),
        };
        let mut object_out = neocogi_com_sdk::NcRawSharedOwner {
            view: sentinel.view,
            ownership: sentinel.ownership,
        };
        // SAFETY: object_out is writable pair storage. Its sentinel is old output,
        // never an owned input or a capability the failing thunk may dereference.
        let status = unsafe { ((*raw.vtable).object)(raw.object, invalid_error, &mut object_out) };
        assert_eq!(status, expected);
        assert_eq!(object_out.view, sentinel.view);
        assert_eq!(object_out.ownership, sentinel.ownership);
        match invalid.object(invalid_error) {
            Ok(_) => panic!("Result::Err unexpectedly produced an object"),
            Err(status) => assert_eq!(status, expected),
        }

        // SAFETY: raw remains the live queried pair; this call has no output slots.
        let status = unsafe { ((*raw.vtable).void)(raw.object, invalid_error) };
        assert_eq!(status, expected);
        assert_eq!(invalid.void(invalid_error), Err(expected));
    }
}

#[test]
fn generated_thunks_normalize_early_receiver_admission_errors() {
    use core::ffi::c_void;
    use neocogi_com_sdk::{ComObject, ComRaw, ComRef, IUnknownVTable, lifetime::IUNKNOWN_VTABLE};

    struct FailingAdmissionObject {
        status: NcStatus,
    }

    // SAFETY: test-only object whose borrow hook intentionally returns a configured
    // status before method entry; its table is never used for Retain/Release.
    unsafe impl ComObject for FailingAdmissionObject {
        const UNKNOWN_VTABLE: &'static IUnknownVTable = &IUNKNOWN_VTABLE;
        const VTABLES: &'static [*const IUnknownVTable] = &[Self::UNKNOWN_VTABLE];

        unsafe fn borrow_abi_ref<'a>(object: *mut c_void) -> Result<&'a Self, NcStatus> {
            // SAFETY: caller passes a live stack-pinned FailingAdmissionObject pointer.
            let state = unsafe { &*object.cast::<Self>() };
            Err(state.status)
        }
    }

    impl IInvalidStatus for FailingAdmissionObject {
        fn plain(&self, _status: NcStatus) -> Result<u32, NcStatus> {
            panic!("receiver admission must fail before entering plain");
        }

        fn object(&self, _status: NcStatus) -> Result<ComArc<IUnknown>, NcStatus> {
            panic!("receiver admission must fail before entering object");
        }

        fn void(&self, _status: NcStatus) -> Result<(), NcStatus> {
            panic!("receiver admission must fail before entering void");
        }
    }

    for (raw_error, expected) in error_status_cases() {
        let mut target = FailingAdmissionObject { status: raw_error };
        let raw = ComRaw::<IInvalidStatusAbi> {
            object: core::ptr::from_mut(&mut target).cast(),
            vtable: &IInvalidStatusVtblFor::<FailingAdmissionObject>::VTABLE,
        };
        // SAFETY: target and static VTABLE stay live across the synchronous calls.
        let view = unsafe { ComRef::<IInvalidStatusAbi>::from_raw_borrowed(raw) }.unwrap();

        let mut plain_out = 0xfeed_beef;
        // SAFETY: raw points to live FailingAdmissionObject and plain_out is writable.
        let status = unsafe { ((*raw.vtable).plain)(raw.object, NC_OK, &mut plain_out) };
        assert_eq!(status, expected);
        assert_eq!(plain_out, 0xfeed_beef);
        assert_eq!(view.plain(NC_OK), Err(expected));

        let sentinel = neocogi_com_sdk::NcRawSharedLender::<IUnknown> {
            view: neocogi_com_sdk::ComRaw {
                object: core::ptr::dangling_mut(),
                vtable: core::ptr::null(),
            },
            ownership: core::ptr::dangling(),
        };
        let mut object_out = neocogi_com_sdk::NcRawSharedOwner {
            view: sentinel.view,
            ownership: sentinel.ownership,
        };
        // SAFETY: object_out is writable; failing admission never initializes or reads it.
        let status = unsafe { ((*raw.vtable).object)(raw.object, NC_OK, &mut object_out) };
        assert_eq!(status, expected);
        assert_eq!(object_out.view, sentinel.view);
        assert_eq!(object_out.ownership, sentinel.ownership);
        match view.object(NC_OK) {
            Ok(_) => panic!("failing receiver admission unexpectedly produced an object"),
            Err(status) => assert_eq!(status, expected),
        }

        // SAFETY: void has no output slot; admission still normalizes its status.
        let status = unsafe { ((*raw.vtable).void)(raw.object, NC_OK) };
        assert_eq!(status, expected);
        assert_eq!(view.void(NC_OK), Err(expected));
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
