//! IDL ownership contracts compile into real factory and container ABI transfers.
use std::path::Path;
use neocogi_idl::{parse_module, resolve_modules};

/// Resolves one module so independent ownership spellings share logical names.
fn graph(source: &str) -> Result<neocogi_idl::ResolvedModules, neocogi_idl::ModuleGraphError> {
    resolve_modules(vec![parse_module(Path::new("proof/ownership.ncidl"), source).unwrap()])
}

/// Ownership is part of the canonical signature, not the nominal declaration identity.
#[test]
fn ownership_modes_have_distinct_revision_signatures() {
    let make = |owner: &str| {
        graph(&format!(
            "interface IValue {{}} interface Factory {{ fn create(&self) -> Result<{owner}<IValue>>; }}"
        ))
        .unwrap()
    };
    let shared = make("ComArc");
    let exclusive = make("ComBox");
    let borrowed = graph("interface IValue {} interface Factory { fn create(&self) -> Result<&IValue>; }").unwrap();
    let signature = |g: &neocogi_idl::ResolvedModules| g.module("proof.ownership").unwrap().abi_fingerprint;
    assert_ne!(signature(&shared), signature(&exclusive));
    assert_ne!(signature(&exclusive), signature(&borrowed));
    assert_ne!(signature(&shared), signature(&borrowed));
}

/// An aggregate that owns a box cannot be copied, transported as a repeatable borrow, or used as a buffer element.
#[test]
fn invalid_exclusive_positions_fail_in_the_resolver() {
    for body in [
        "struct Value { owner: ComBox<IValue> } interface Bad { fn take(&self, value: Value) -> Result<()>; }",
        "struct Value { owner: Vec<ComBox<IValue>> } interface Bad { fn take(&self, value: &Value) -> Result<()>; }",
        "enum Value { Owner(ComBox<IValue>) } interface Bad { fn get(&self) -> Result<Value>; }",
        "struct Inner { owner: ComBox<IValue> } struct Value { owners: Vec<Inner> } interface Bad { fn take(&self, values: &[Value]) -> Result<()>; }",
        "struct Holder<T> { inner: T } struct Value { holder: Holder<ComBox<IValue>> } interface Bad { fn take(&mut self, values: &mut [Value]) -> Result<()>; }",
        "interface Bad { fn take(&self, owner: ComBox<u32>) -> Result<()>; }",
        "interface Bad { fn get(&self) -> Result<ComBox<ComBox<IValue>>>; }",
        "interface Bad { fn get(&self) -> Result<Option<ComBox<IValue>>>; }",
        "interface Bad { fn get(&self) -> Result<WeakComBox<IValue>>; }",
        "struct Bad { observer: WeakComBox<IValue> }",
    ] {
        let error = graph(&format!("interface IValue {{}} {body}")).unwrap_err();
        if body.contains("struct Value") || body.contains("enum Value") {
            assert!(error.to_string().contains("value containing an exclusive owner"), "{body}: {error}");
            assert!(error.to_string().contains("use a direct boxed transfer"), "{body}: {error}");
        }
    }
}

/// Generated factories and containers exercise ownership moves, receiver-bound outputs,
/// concrete destruction, and the shared inspector's ownership descriptions.
#[test]
fn generated_factories_transfer_one_owner_through_real_abi_calls() {
    let graph = graph(
        r#"
        interface IValue {
            fn value(&self) -> Result<u32>;
            fn set(&mut self, value: u32) -> Result<()>;
        }
        interface IContainer {
            fn insert(&mut self, child: ComBox<IValue>) -> Result<()>;
            fn child(&self) -> Option<&IValue>;
            fn child_mut(&mut self) -> Option<&mut IValue>;
            fn edit(&self, child: Option<&mut IValue>) -> Result<()>;
            fn remove(&mut self) -> Result<()>;
        }
        interface Factory { fn create(&self) -> Result<ComBox<IValue>>; }
        struct Layout { part: ComBox<IValue> }
        enum Part { None, Owned(ComBox<IValue>) }
        struct Bundle { parts: Vec<Part>, layouts: [Layout; 1] }
        struct OwnerList<T> { items: Vec<T> }
        struct GenericBundle { boxes: OwnerList<ComBox<IValue>> }
    "#,
    )
    .unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let project = tempfile::tempdir().unwrap();
    std::fs::create_dir(project.path().join("src")).unwrap();
    std::fs::write(
        project.path().join("Cargo.toml"),
        format!(
            "[package]\nname='exclusive-proof'\nversion='0.0.0'\nedition='2024'\n[workspace]\n[dependencies]\nneocogi-com-sdk={{path={:?}}}\n",
            root.join("crates/com")
        ),
    )
    .unwrap();
    std::fs::write(
        project.path().join("src/lib.rs"),
        neocogi_idl::generate_rust(&graph, "proof.ownership").unwrap() + include_str!("fixtures/exclusive_ownership.rs"),
    )
    .unwrap();
    let result = std::process::Command::new("cargo")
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
    for expected in [
        "test exclusive_tests::factory_container_and_inspection_agree_on_ownership ... ok",
        "test exclusive_tests::boxed_fields_move_through_generated_values ... ok",
    ] {
        assert!(
            execution.lines().any(|line| line == expected),
            "generated ownership regression must execute: {expected}\n{execution}"
        );
    }
}
