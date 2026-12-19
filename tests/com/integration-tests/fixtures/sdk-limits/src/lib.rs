//! Independently compiled provider. Only explicit Packet acquisition is bounded.
extern crate self as fixture_sdk_limits;
/// Independently generated binding for the shared probe contract.
pub mod contracts {
    include!(env!("SDK_LIMIT_BINDINGS"));
}

use contracts::{Choice, IRead, IReadAbi, Packet};
use neocogi_com_sdk::{ComArc, ComOption, ComResult, NcCopyFromBufferOffset, NcOutputWriter, NcStatus, NcValueRef, RuntimeHandle, com_object};
use std::cell::Cell;

/// The shared receiver records which method bodies actually ran on this root.
#[com_object(crate::contracts::IRead, persist = false)]
struct Reader {
    /// All methods use a shared receiver on this single-threaded fixture.
    calls: Cell<u32>,
}

impl Reader {
    /// Count entry before any application-level acquisition can fail.
    fn entered(&self) {
        self.calls.set(self.calls.get() + 1);
    }
}

impl IRead for Reader {
    fn calls(&self) -> u32 {
        self.calls.get()
    }

    fn scalar(&self) -> u32 {
        self.entered();
        42
    }

    fn get(&self) -> [u32; 64] {
        self.entered();
        [42; 64]
    }

    fn checked(&self) -> ComResult<[u32; 64], NcStatus> {
        self.entered();
        ComResult::Ok([43; 64])
    }

    fn echo(&self, input: Choice) -> Choice {
        self.entered();
        input
    }

    fn flags(&self, input: NcCopyFromBufferOffset<'_, bool>, mut output: NcOutputWriter<'_, bool>) {
        self.entered();
        let count = input.len().min(output.capacity());
        output.extend_from_slice(&input.as_slice()[..count]).unwrap();
    }

    fn converted(&self, input: NcCopyFromBufferOffset<'_, ComOption<()>>, mut output: NcOutputWriter<'_, ComOption<()>>) -> ComResult<(), NcStatus> {
        self.entered();
        output.extend_from_slice(input.as_slice()).into()
    }

    fn acquire(&self, input: NcValueRef<'_, Packet>) -> ComResult<u32, NcStatus> {
        self.entered();
        input.to_owned().map(|copy| copy.values.len() as u32).into()
    }
}

/// The host checks the exact generated identity before this transfer.
#[neocogi_com_sdk::plugin(name = "nc.tests.sdk-limits")]
fn acquire(_runtime: RuntimeHandle) -> Result<ComArc<IReadAbi>, NcStatus> {
    ComArc::try_new(Reader { calls: Cell::new(0) })
}
