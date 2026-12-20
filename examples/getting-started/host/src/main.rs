//! Loads the tutorial plugin and calls its independently generated interface.

extern crate self as getting_started_host;

use neocogi_com_sdk::ComStringExt;

/// Bindings generated from the same source used by the implementation.
pub mod contracts {
    include!(env!("CALCULATOR_BINDINGS"));
}

/// The executable selects and owns the one host implementation.
#[neocogi_com_sdk::com_main]
fn main(runtime: neocogi_com_sdk::RuntimeHandle) {
    let path = std::env::args_os().nth(1).expect("pass the built calculator plugin path");
    // SAFETY: The caller supplies this tutorial's trusted build artifact. Native
    // initializers can execute on open; the host pins the library for its lifetime.
    let plugin = unsafe { runtime.load_plugin_library(std::path::PathBuf::from(path)) };
    let calculator = plugin.acquire_root::<contracts::CalculatorAbi>().expect("compatible calculator factory");
    println!("2 + 3 = {}", calculator.add(2, 3).into_result().expect("checked addition"));
    assert_eq!(calculator.add(i32::MAX, 1), neocogi_com_sdk::ComResult::Err(neocogi_com_sdk::NC_E_OUT_OF_RANGE));

    let label = Option::<neocogi_com_sdk::ComArc<neocogi_com_sdk::INcStringAbi>>::from(calculator.find_label(true)).expect("available label");
    assert!(matches!(calculator.find_label(false), neocogi_com_sdk::ComOption::None));
    assert!(matches!(
        calculator.load_label(1),
        neocogi_com_sdk::ComResult::Ok(neocogi_com_sdk::ComOption::None)
    ));
    assert_eq!(calculator.load_label(-1).into_result().unwrap_err(), neocogi_com_sdk::NC_E_INVALID_ARG);
    let loaded =
        Option::<neocogi_com_sdk::ComArc<neocogi_com_sdk::INcStringAbi>>::from(calculator.load_label(0).into_result().unwrap()).expect("available label");
    calculator.invalidate();
    assert!(matches!(calculator.find_label(true), neocogi_com_sdk::ComOption::None));
    drop(calculator);
    // Both calls transferred a reference with a lifetime independent of the source.
    assert_eq!(label.to_string().unwrap(), "calculator");
    assert_eq!(loaded.to_string().unwrap(), "calculator");
}
