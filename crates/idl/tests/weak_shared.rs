//! Shared weak ownership stays explicit through resolution, generation and real ABI calls.
use neocogi_idl::{generate_rust, parse_module, resolve_modules};
use std::{fs, path::Path, process::Command};

/// Resolves independently authored variants at the same nominal module identity.
fn graph(source: &str) -> Result<neocogi_idl::ResolvedModules, neocogi_idl::ModuleGraphError> {
    resolve_modules(vec![parse_module(Path::new("proof/weak.ncidl"), source).unwrap()])
}

/// Every ownership mode has a distinct signature, including through generic arguments.
#[test]
fn weak_shared_identity_and_capabilities_are_distinct() {
    let mut fingerprints = std::collections::BTreeSet::new();
    for wrapper in ["ComArc", "ComWeak", "ComBox"] {
        let g = graph(&format!(
            "interface IValue {{}} interface Source {{ fn get(&self) -> Result<{wrapper}<IValue>>; }}"
        ))
        .unwrap();
        assert!(fingerprints.insert(g.module("proof.weak").unwrap().abi_fingerprint));
    }
    let g = graph(
        r#"
        interface IValue {}
        struct Handle<T> { value: T }
        struct References {
            strong: Handle<ComArc<IValue>>,
            weak: Handle<ComWeak<IValue>>,
            nested: Option<Vec<ComWeak<INcString>>>,
        }
    "#,
    )
    .unwrap();
    let fields = &g.values().definitions["proof.weak.References"].fields;
    assert_ne!(fields[0], fields[1], "specialization identity retains ownership");
    let value = &g.values().definitions["proof.weak.References"];
    assert!(!value.copied);
    assert_eq!(value.persistence, neocogi_idl::Persistence::Unsupported);
    let source = generate_rust(&g, "proof.weak").unwrap();
    assert!(source.contains("ValueType::WeakObject"));
    assert!(source.contains("ComWeak<::neocogi_com_sdk::INcStringAbi>"));
}

/// Weak handles require an interface target and borrowed aggregate input ownership.
#[test]
fn invalid_weak_positions_and_targets_are_rejected() {
    for body in [
        "struct Bad { value: ComWeak<u32> }",
        "struct Bad { value: ComWeak<ComArc<IValue>> }",
        "struct Bad { value: ComWeak<Unknown> }",
        "interface Bad { fn take(&self, value: ComWeak<IValue>) -> Result<()>; }",
        "interface Bad { fn take(&self, value: &[ComWeak<IValue>]) -> Result<()>; }",
        "interface Bad { fn get(&self) -> Result<Vec<ComWeak<IValue>>>; }",
        "interface Bad { fn get(&self) -> Result<Option<ComWeak<IValue>>>; }",
        "struct ComWeak { value: u32 }",
        "#[persistence(default)] struct Bad { value: ComWeak<IValue> }",
        "struct Record { value: ComWeak<IValue> } interface Bad { fn take(&self, value: Record) -> Result<()>; }",
    ] {
        assert!(graph(&format!("interface IValue {{}} {body}")).is_err(), "accepted {body}");
    }
    for ty in ["ComWeak<>", "ComWeak<IValue, IValue>"] {
        assert!(parse_module(Path::new("proof/weak.ncidl"), &format!("struct Bad {{ value: {ty} }}")).is_err());
    }
}

/// Both shared threading modes and expired tokens execute through generated code.
#[test]
fn generated_weak_values_and_results_preserve_lifetime_and_validation() {
    let g = graph(
        r#"
        interface Counter {
            fn value(&self) -> Result<u32>;
            fn set_value(&self, value: u32) -> Result<()>;
        }
        #[threading(shared)] interface Shared { fn value(&self) -> Result<u32>; }
        struct References {
            one: ComWeak<Counter>,
            many: Vec<ComWeak<Counter>>,
            fixed: [ComWeak<Counter>; 2],
            valid: bool,
        }
        enum WeakEvent { Observed(ComWeak<Counter>), Empty }
        enum SavedWeak { One(ComWeak<Counter>), Many(ComWeak<Counter>, u32), Fields { owner: Option<ComWeak<Counter>> }, Empty }
        struct SavedNode { event: SavedWeak, children: Vec<SavedNode>, count: Option<u32> }
        struct SharedReferences { owner: ComArc<Shared>, observer: ComWeak<Shared> }
        struct SharedTree { leaves: Vec<SharedReferences> }
        interface Owners {
            fn shared(&self) -> Result<ComArc<Shared>>;
            fn optional(&self) -> Result<Option<ComArc<Shared>>>;
            fn boxed(&self) -> Result<ComBox<Shared>>;
            fn weak(&self) -> Result<ComWeak<Shared>>;
        }
        interface Store {
            fn get(&self) -> Result<ComWeak<Counter>>;
            fn take_with_flags(&mut self, flags: &mut [bool]) -> Result<ComWeak<Counter>>;
            fn capture(&mut self, values: &References) -> Result<()>;
            fn shared(&self) -> Result<ComWeak<Shared>>;
            fn optional_shared(&self) -> Option<ComArc<Shared>>;
            fn text_len(&self, value: &str) -> Result<u32>;
            fn check_shared(&self, values: &SharedReferences) -> Result<u32>;
            fn event(&mut self, value: &WeakEvent) -> Result<()>;
        }
    "#,
    )
    .unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let project = tempfile::tempdir().unwrap();
    fs::create_dir(project.path().join("src")).unwrap();
    fs::write(
        project.path().join("Cargo.toml"),
        format!(
            "[package]\nname='weak-shared-proof'\nversion='0.0.0'\nedition='2024'\n[workspace]\n[dependencies]\nneocogi-com-sdk={{path={:?},features=['test-support']}}\n",
            root.join("crates/com"),
        ),
    )
    .unwrap();
    let rust = generate_rust(&g, "proof.weak").unwrap();
    assert!(rust.contains("__NcWeakField for SavedNode"));
    assert!(!rust.contains("PersistField for SharedReferences"));
    assert!(!rust.contains("__NcWeakField for SharedReferences"));
    assert!(!rust.contains("PersistField for SharedTree"));
    assert!(!rust.contains("__NcWeakField for SharedTree"));
    fs::write(
        project.path().join("src/lib.rs"),
        rust + include_str!("fixtures/weak_shared.rs"),
    )
    .unwrap();
    let result = Command::new("cargo")
        .args(["test", "--offline", "--manifest-path"])
        .arg(project.path().join("Cargo.toml"))
        .env(
            "CARGO_TARGET_DIR",
            std::env::var_os("CARGO_TARGET_DIR").unwrap_or_else(|| root.join("target").into_os_string()),
        )
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let execution = String::from_utf8(result.stdout).unwrap();
    for test in [
        "owned_result_slots_match_their_signed_descriptors",
        "live_and_expired_tokens_round_trip_without_retaining_the_producer",
        "saved_weak_fields_preserve_the_bound_idl_value",
        "shared_threading_survives_idl_lowering",
        "malformed_borrowed_tokens_fail_before_store_mutation",
        "raw_null_weak_result_is_rejected_before_publication",
        "later_weak_field_rejection_releases_earlier_counts",
        "wrong_expired_weak_result_releases_its_final_count",
        "returned_weak_owner_drops_on_late_output_error",
    ] {
        let expected = format!("test tests::{test} ... ok");
        assert!(execution.lines().any(|line| line == expected), "{test} must execute\n{execution}");
    }
}
