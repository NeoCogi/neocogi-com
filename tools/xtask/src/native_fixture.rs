//! Execution evidence shared by the workspace and standalone native-C gates.

/// Required independent C checks for the host, callable slots, arrays and shared lifetimes.
pub const NATIVE_C_CASES: &[&str] = &[
    "c_output_getter_uses_fresh_wire_storage_and_separate_prefix_count",
    "callable_slots::native_c_consumes_owned_optional_and_scoped_slots",
    "callable_slots::native_c_checks_each_access_mode_and_releases_the_owned_case",
    "callable_slots::generated_callers_validate_native_c_result_protocols",
    "fixed_arrays::native_c_calls_portable_fixed_array_wires",
    "return_slots::ordinary_return_slots_work_in_both_directions",
    "fixed_arrays::native_c_borrows_copied_options_without_conversion",
    "tests::native_c_validates_copied_enum_tags_and_boolean_payloads",
    "owner_borrows::native_c_calls_all_three_owner_borrow_slots",
    "host_abi::plain_c_forwards_host_access_to_the_typed_bootstrap",
    "host_abi::plain_c_inspects_and_enumerates_the_linked_catalog",
    "host_abi::plain_c_uses_the_issued_registration",
    "host_abi::rust_completes_native_c_factory_results",
    "lifetime_abi::tests::borrowed_downgrade_at_strong_limit",
    "lifetime_abi::tests::borrowed_live_upgrade_at_weak_limit",
    "lifetime_abi::tests::borrowed_expired_upgrade_at_weak_limit",
    "persistence_abi::plain_c_saves_and_restores_through_the_linked_host",
    "persistence_abi::c_checks_canonical_class_schema_and_guid",
    "persistence_abi::c_imports_historical_schema_and_restores_the_current_class",
    "tests::native_c_can_consume_generated_com_abi",
    "tests::native_c_checks_signature_contents_and_absence",
    "tests::native_c_can_consume_weak_lifetimes",
    "tests::native_c_uses_distinct_shared_and_boxed_lifetime_states",
];

/// Checks a named success after the caller has verified the child exited successfully.
pub fn require_named_execution(output: &str, required: &str) -> Result<(), String> {
    let passed = format!("test {required} ... ok");
    if output.lines().any(|line| line.trim() == passed) {
        Ok(())
    } else {
        Err(format!("required test did not execute successfully: {required}"))
    }
}

/// Requires the native cases in a single complete fixture run.
pub fn require_native_c_execution(output: &str) -> Result<(), String> {
    for case in NATIVE_C_CASES {
        require_named_execution(output, case)?;
    }
    Ok(())
}
