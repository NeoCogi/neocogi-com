//! Uses only the relocated plugin and this executable's own local SDK.
extern crate self as fixture_sdk_limits;
/// Independently generated binding for the shared probe contract.
pub mod contracts {
    include!(env!("SDK_LIMIT_BINDINGS"));
}

use contracts::{Choice, IReadAbi, Packet};
use neocogi_com_sdk::{ComOption, ComResult, ComValue, NC_E_OUT_OF_RANGE, NcOutputBuffer, NcValueRef, RuntimeHandle, ValueBudget};
use std::{mem::MaybeUninit, path::PathBuf};

/// The two independent builds deliberately have opposite outcomes on a local
/// bounded copy. A prepared view can still cross either way before acquisition.
#[neocogi_com_sdk::com_main]
fn main(runtime: RuntimeHandle) {
    let plugin = PathBuf::from(std::env::args_os().nth(1).unwrap());
    // SAFETY: the compatibility runner supplies its own verified relocated DLL.
    let peer = unsafe { runtime.load_plugin_library(plugin) };
    let reader = peer.acquire_root::<IReadAbi>().unwrap();
    assert_eq!(reader.calls(), 0);
    assert_eq!(reader.scalar(), 42);

    // Independently pin the native void result and the complete array write.
    let raw = reader.as_raw();
    let mut slot = MaybeUninit::<<[u32; 64] as ComValue>::AbiRepr>::uninit();
    // SAFETY: this live receiver supplies the exact table. Storage is unique
    // and the provider initializes the array on every normal return.
    unsafe {
        let call: unsafe extern "C" fn(_, *mut <[u32; 64] as ComValue>::AbiRepr) = (*raw.vtable).get;
        call(raw.object, slot.as_mut_ptr());
        assert_eq!(slot.assume_init_ref().elements, [42; 64]);
    }
    assert_eq!(reader.get(), [42; 64]);
    assert_eq!(reader.checked(), ComResult::Ok([43; 64]));
    let choice = Choice::Data([44; 64]);
    assert_eq!(reader.echo(choice), choice);

    let flags = [true; 65];
    let mut direct = NcOutputBuffer::new();
    reader.flags(flags.as_slice().into(), direct.output(0, 65).prepare().unwrap());
    assert_eq!(direct.as_slice(), flags);
    let units = [ComOption::Some(()); 65];
    let mut converted = NcOutputBuffer::new();
    assert_eq!(reader.converted(units.as_slice().into(), converted.output(0, 65)), ComResult::Ok(()));
    assert_eq!(converted.as_slice(), units);
    assert_eq!(reader.calls(), 7);

    let value = Packet { values: vec![5; 64] };
    let caller = match NcValueRef::new(&value) {
        Ok(_) => "default",
        Err(NC_E_OUT_OF_RANGE) => "limited",
        Err(error) => panic!("unexpected local failure {error:?}"),
    };
    let prepared = NcValueRef::new_with_budget(&value, &mut ValueBudget::new(1024, 66, 3)).unwrap();
    let provider = match reader.acquire(prepared) {
        ComResult::Ok(64) => "default",
        ComResult::Err(NC_E_OUT_OF_RANGE) => "limited",
        other => panic!("unexpected dynamic acquisition {other:?}"),
    };
    assert_eq!(reader.calls(), 8);
    println!("caller={caller} provider={provider} calls=8");
}
