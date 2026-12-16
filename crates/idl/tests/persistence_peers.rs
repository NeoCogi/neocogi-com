//! Fresh IDL peers must negotiate the checked-in allocation-free persistence contracts.
use std::{fs, path::Path, process::Command};

/// Exercises the persistence slot in both directions and observes generated record shapes.
#[test]
fn current_generated_persistence_peers_call_builtin_implementations() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let module = neocogi_idl::parse_module(Path::new("proof/peer.ncidl"), "extern neocogi.com.persistence; interface Peer {}").unwrap();
    let graph = neocogi_idl::resolve_modules(vec![module]).unwrap();
    let generated = neocogi_idl::generate_rust(&graph, "neocogi.com.persistence").unwrap();
    let project = tempfile::tempdir().unwrap();
    fs::create_dir(project.path().join("src")).unwrap();
    fs::write(
        project.path().join("Cargo.toml"),
        format!(
            "[package]\nname='persistence-peers-proof'\nversion='0.0.0'\nedition='2024'\n[workspace]\n[dependencies]\nneocogi-com-sdk={{path={:?}}}\n",
            root.join("crates/com"),
        ),
    )
    .unwrap();
    fs::write(project.path().join("src/peer.rs"), generated).unwrap();
    fs::write(project.path().join("src/lib.rs"), include_str!("fixtures/persistence_peers.rs")).unwrap();
    let output = Command::new("cargo")
        .args(["test", "--offline", "--manifest-path"])
        .arg(project.path().join("Cargo.toml"))
        .env(
            "CARGO_TARGET_DIR",
            std::env::var_os("CARGO_TARGET_DIR").unwrap_or_else(|| root.join("target").into_os_string()),
        )
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    for case in [
        "persistable_has_one_native_write_slot",
        "fresh_wrappers_call_builtin_implementations",
        "builtin_wrappers_call_fresh_implementations",
        "generated_unit_and_tuple_writers_keep_their_record_shape",
    ] {
        assert!(stdout.contains(&format!("test {case} ... ok")), "{stdout}");
    }
}
