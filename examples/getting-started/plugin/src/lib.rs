//! A calculator implementation with no dependency on the host implementation.

extern crate self as getting_started_plugin;

use neocogi_com_sdk::{ComResult, ComArc, ComOption, INcStringAbi, NcStatus, NcString, NC_E_INVALID_ARG, NC_E_OUT_OF_RANGE};
use std::cell::Cell;

/// Implementation-local bindings generated independently from the common source.
pub mod contracts {
    include!(env!("CALCULATOR_BINDINGS"));
}

/// Private application state implementing the public contract.
#[neocogi_com_sdk::com_object(contracts::Calculator)]
struct Calculator {
    /// Whether the label is still available.
    labeled: Cell<bool>,
}

impl contracts::Calculator for Calculator {
    fn add(&self, left: i32, right: i32) -> ComResult<i32, NcStatus> {
        left.checked_add(right).ok_or(NC_E_OUT_OF_RANGE).into()
    }

    fn find_label(&self, found: bool) -> ComOption<ComArc<INcStringAbi>> {
        (found && self.labeled.get()).then(|| NcString::from_utf8_str("calculator")).into()
    }

    fn load_label(&self, key: i32) -> ComResult<ComOption<ComArc<INcStringAbi>>, NcStatus> {
        if key < 0 {
            return ComResult::Err(NC_E_INVALID_ARG);
        }
        ComResult::Ok(self.find_label(key == 0))
    }

    fn invalidate(&self) {
        self.labeled.set(false);
    }
}

/// Supplies one owned calculator through the fixed plugin bootstrap contract.
#[neocogi_com_sdk::plugin(name = "nc.tutorial.calculator")]
fn acquire(_runtime: neocogi_com_sdk::RuntimeHandle) -> Result<neocogi_com_sdk::ComArc<contracts::CalculatorAbi>, neocogi_com_sdk::NcStatus> {
    Ok(ComArc::new(Calculator { labeled: Cell::new(true) }))
}
