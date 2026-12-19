//! An ordinary method always delivers through caller-owned slots. The two
//! peers use distinct values so accidental local dispatch cannot pass.

use super::*;
use core::{
    ffi::c_void,
    mem::{align_of, offset_of, size_of},
};
use neocogi_com_sdk::{ComOption, ComResult, ComValue, NcOutputBuffer, ValueResult, NC_E_BUSY, NC_E_CLOSED, NC_OK};

/// Physical representations selected by the generated signatures.
type Fixed = <[u32; 3] as ComValue>::AbiRepr;
/// A numeric tag followed by one active case.
type Optional = <ComOption<u32> as ComValue>::AbiRepr;
/// An inner result used as the successful payload of an explicit method.
type Inner = <ComResult<u32, NcStatus> as ComValue>::AbiRepr;
/// The outer tag governs publication of the entire call.
type Nested = ValueResult<Inner, NcStatus>;

unsafe extern "C" {
    fn nc_c_test_return_slots(
        object: *mut c_void,
        table: *const INativeReturnsVTable,
        size: usize,
        alignment: usize,
        payload: usize,
        nested_payload: usize,
    ) -> i32;
    fn nc_c_mark(object: *mut c_void, offset: u64, capacity: u64, output: *mut u8, written: *mut u64);
    fn nc_c_negative(object: *mut c_void, out: *mut NcStatus);
    fn nc_c_fixed(object: *mut c_void, out: *mut Fixed);
    fn nc_c_optional(object: *mut c_void, mode: u32, out: *mut Optional);
    fn nc_c_nested(object: *mut c_void, mode: u32, out: *mut Nested);
    fn nc_c_command(object: *mut c_void, mode: u32, out: *mut ValueResult<u8, NcStatus>);
}

/// Stateless receiver whose Rust and C implementations share one lifetime.
#[com_object(INativeReturns)]
struct Returns;

impl INativeReturns for Returns {
    fn mark(&self, mut output: NcOutputWriter<'_, u8>) {
        if output.capacity() != 0 {
            output.push(41).unwrap();
        }
    }

    fn negative(&self) -> NcStatus {
        NC_E_BUSY
    }

    fn fixed(&self) -> [u32; 3] {
        [11, 12, 13]
    }

    fn optional(&self, mode: u32) -> ComOption<u32> {
        (mode != 0).then_some(52).into()
    }

    fn nested(&self, mode: u32) -> ComResult<ComResult<u32, NcStatus>, NcStatus> {
        match mode {
            1 => ComResult::Ok(ComResult::Err(NC_E_BUSY)),
            2 => ComResult::Err(NC_E_CLOSED),
            _ => ComResult::Ok(ComResult::Ok(63)),
        }
    }

    fn command(&self, mode: u32) -> ComResult<(), NcStatus> {
        if mode == 0 { ComResult::Ok(()) } else { ComResult::Err(NC_OK) }
    }
}

/// The generated table type also checks each independently linked C function.
static FOREIGN: INativeReturnsVTable = INativeReturnsVTable {
    mark: nc_c_mark,
    negative: nc_c_negative,
    fixed: nc_c_fixed,
    optional: nc_c_optional,
    nested: nc_c_nested,
    command: nc_c_command,
    ..INativeReturnsVtblFor::<Returns>::VTABLE
};

/// Both peers agree on every slot and the geometry of nested result storage.
#[test]
fn ordinary_return_slots_work_in_both_directions() {
    let owner = ComArc::<INativeReturnsAbi>::new(Returns);
    let raw = owner.as_raw();
    // SAFETY: the live owner supplies this exact vtable. The C peer uses its
    // own aligned result records and consumes only active initialized arms.
    let result = unsafe {
        nc_c_test_return_slots(
            raw.object,
            raw.vtable,
            size_of::<Nested>(),
            align_of::<Nested>(),
            offset_of!(Nested, payload),
            offset_of!(Nested, payload) + offset_of!(Inner, payload),
        )
    };
    assert_eq!(result, 0);

    let mut credit = owner.into_raw();
    credit.view.vtable = &FOREIGN;
    // SAFETY: the alternate table preserves the exact identity, allocation
    // and lifetime callbacks. This transfers the same sole strong reference.
    let peer = unsafe { ComArc::<INativeReturnsAbi>::from_raw(credit) };
    let mut buffer = NcOutputBuffer::new();
    peer.mark(buffer.output(0, 2).prepare().unwrap());
    assert_eq!(buffer.as_slice(), &[42]);
    assert_eq!(peer.negative(), NC_E_CLOSED);
    assert_eq!(peer.fixed(), [21, 22, 23]);
    assert_eq!(peer.optional(0), ComOption::None);
    assert_eq!(peer.optional(1), ComOption::Some(53));
    assert_eq!(peer.nested(0), ComResult::Ok(ComResult::Ok(64)));
    assert_eq!(peer.nested(1), ComResult::Ok(ComResult::Err(NC_E_CLOSED)));
    assert_eq!(peer.nested(2), ComResult::Err(NC_E_BUSY));
    assert_eq!(peer.command(0), ComResult::Ok(()));
    assert_eq!(peer.command(1), ComResult::Err(NC_OK));
}
