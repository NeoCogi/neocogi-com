//! Compile the actual public guide blocks, including their bootstrap and COM calls.

use std::{fs, path::Path, process::Command};

/// Extracts one explicitly marked Markdown example, rejecting missing or duplicate blocks.
/// Labels keep prose movement independent of tests without duplicating authored code.
fn example<'a>(document: &'a str, label: &str) -> &'a str {
    let marker = format!("<!-- checked-example: {label} -->");
    assert_eq!(document.matches(&marker).count(), 1, "one {label} example must remain documented");
    let after = document.split_once(&marker).unwrap().1.trim_start();
    assert!(after.starts_with("```"), "{label} marker must immediately precede its code block");
    let (_, body) = after.split_once('\n').unwrap();
    body.split_once("\n```").expect("example has a closing fence").0
}

/// Documentation and the compiler use the same native ABI authority.
#[test]
fn current_abi_specification_matches_the_runtime_version() {
    let document = include_str!("../../../docs/abi.md");
    let version = neocogi_com::NC_COM_ABI_VERSION;
    assert!(document.starts_with(&format!("# COM ABI v{version} (WIP)\n")));
    let row = format!("| Native ABI | NC_COM_ABI_VERSION == {version},");
    assert_eq!(document.lines().filter(|line| line.starts_with("| Native ABI | ")).count(), 1);
    assert!(document.lines().any(|line| line.starts_with(&row)));
    let marker = format!(
        "| Native header marker | `NCBA` (`{:#010x}`), fixed from ABI v4 onward |",
        neocogi_com::NC_COM_ABI_MAGIC
    );
    assert!(document.lines().any(|line| line == marker));
    let getter = format!("| Native getter | `{}`,", neocogi_com::NC_GET_PLUGIN_DESCRIPTOR_SYMBOL);
    assert!(document.lines().any(|line| line.starts_with(&getter)));

    let migration = include_str!("../../../docs/guides/ABI_MIGRATION.md");
    let native_abi = format!("| Native ABI | v3 | v{version} |");
    assert!(migration.lines().any(|line| line == native_abi));
}

/// The authoring guide matches the Cargo name policy and active keywords.
#[test]
fn authoring_guide_matches_cargo_module_mangling_and_keywords() {
    let setup = include_str!("../README.md");
    let links = setup.lines().find_map(|line| line.strip_prefix("links = ")).unwrap().trim_matches('"');
    assert_eq!(links, neocogi_idl::cargo::contract_links_name("example.widgets"));
    for keyword in ["class", "factory"] {
        let invalid = format!("{keyword} Removed {{}}");
        assert!(neocogi_idl::parse_module(Path::new("example/removed.ncidl"), &invalid).is_err());
    }
}

/// Fallible commands and numeric results both keep their success shape.
#[test]
fn output_guide_declares_writer_failures_in_the_schema() {
    let document = include_str!("../../../docs/contracts/COM_OUTPUT_COMPLETION.md");
    let source = neocogi_idl::parse_module(Path::new("example/outputs.ncidl"), example(document, "output-results")).unwrap();
    let graph = neocogi_idl::resolve_modules(vec![source]).unwrap();
    let container = graph.module("example.outputs").unwrap().declaration_model("IContainer").unwrap();
    let neocogi_idl::DeclarationKind::Interface(container) = &container.kind else {
        panic!("expected interface")
    };
    let [accept, words] = container.methods.as_slice() else {
        panic!("two output methods")
    };
    assert!(accept.is_fallible() && words.is_fallible());
    assert_eq!(accept.return_passing(), Some(neocogi_idl::ReturnPassing::Unit));
    assert!(matches!(words.output, neocogi_idl::IdlType::Scalar(neocogi_idl::ScalarType::U32)));
}

/// Guide blocks must agree on ownership, enum wire types and executable bootstrap.
#[test]
fn readme_factory_contract_and_bootstrap_execute_as_documented() {
    let document = include_str!("../../../docs/COM.md");
    let source = neocogi_idl::parse_module(Path::new("example/contracts.ncidl"), example(document, "idl")).unwrap();
    let graph = neocogi_idl::resolve_modules(vec![source]).unwrap();
    let generated = neocogi_idl::generate_rust(&graph, "example.contracts").unwrap();
    let macros = include_str!("../../macros/README.md");
    let json_feature = example(macros, "format-json-feature");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let project = tempfile::tempdir().unwrap();
    fs::create_dir(project.path().join("src")).unwrap();
    fs::write(project.path().join("Cargo.toml"), format!(
        "[package]\nname='documented-com-bootstrap'\nversion='0.0.0'\nedition='2024'\n[workspace]\n[features]\ndynamic-plugin=[]\n{json_feature}\n[dependencies]\nneocogi-com-sdk={{path={:?},features=['runtime']}}\nneocogi-com-host={{path={:?}}}\nneocogi-com-serialization={{path={:?}}}\n",
        root.join("crates/com"), root.join("crates/host"), root.join("crates/serialization"),
    )).unwrap();
    // The consumer's locally generated bindings are included as a module here;
    // every authored line below comes directly from its marked public block.
    let mut implementation = format!("mod example_contracts {{\n{generated}\n}}\n");
    let language = include_str!("../../../docs/contracts/IDL_MODULES.md");
    for (label, module) in [("generic-stream", "stream"), ("generic-values", "values"), ("enum-representation", "enums")] {
        let source = neocogi_idl::parse_module(Path::new(&format!("example/{module}.ncidl")), example(language, label)).unwrap();
        let graph = neocogi_idl::resolve_modules(vec![source]).unwrap();
        let generated = neocogi_idl::generate_rust(&graph, &format!("example.{module}")).unwrap();
        implementation.push_str(&format!("mod {module} {{\n{generated}\n}}\n"));
    }
    let generic_values = include_str!("../../../docs/contracts/IDL_GENERIC_VALUES.md");
    let source = neocogi_idl::parse_module(Path::new("example/optional.ncidl"), example(generic_values, "optional-interface-results")).unwrap();
    let graph = neocogi_idl::resolve_modules(vec![source]).unwrap();
    let catalog = graph.module("example.optional").unwrap().declaration_model("ICatalog").unwrap();
    let neocogi_idl::DeclarationKind::Interface(catalog) = &catalog.kind else {
        panic!("expected catalog interface")
    };
    use neocogi_idl::ReturnPassing::TaggedBorrow;
    assert_eq!(
        catalog
            .methods
            .iter()
            .map(|method| (method.name.as_str(), method.return_passing().unwrap()))
            .collect::<Vec<_>>(),
        [
            ("item", TaggedBorrow { mutable: false, scoped: false }),
            ("item_mut", TaggedBorrow { mutable: true, scoped: false }),
            ("visit_item", TaggedBorrow { mutable: false, scoped: true }),
        ]
    );
    let generated = neocogi_idl::generate_rust(&graph, "example.optional").unwrap();
    implementation.push_str(&format!("mod optional {{\n{generated}\n}}\n"));
    // Exercise the declared result, provider continuation and caller helper together.
    let scoped = neocogi_idl::parse_module(Path::new("example/scoped.ncidl"), example(document, "scoped-contract")).unwrap();
    let graph = neocogi_idl::resolve_modules(vec![scoped]).unwrap();
    let bindings = neocogi_idl::generate_rust(&graph, "example.scoped").unwrap();
    implementation.push_str(&format!(
        "mod scoped {{\n{bindings}\n{}\n{}\n}}\n",
        example(document, "scoped-provider"),
        example(document, "scoped-caller")
    ));
    // The cross-module language example uses explicit Rust locations, just as
    // a Cargo build does. No generated paths or declarations are rewritten.
    let sources = [("language-render", "render"), ("language-widgets", "widgets")]
        .into_iter()
        .map(|(label, module)| neocogi_idl::parse_module(Path::new(&format!("example/{module}.ncidl")), example(language, label)).unwrap())
        .collect();
    let graph = neocogi_idl::resolve_modules(sources).unwrap();
    let mut paths = neocogi_idl::generate::RustModulePaths::default();
    paths.insert("example.render", "documentation_samples::render").unwrap();
    implementation.push_str("extern crate self as documentation_samples;\n");
    for module in ["render", "widgets"] {
        let generated = neocogi_idl::generate::generate_rust_with_paths(&graph, &format!("example.{module}"), &paths).unwrap();
        implementation.push_str(&format!("mod {module} {{\n{generated}\n}}\n"));
    }
    for label in ["implementation", "plugin", "static-host"] {
        implementation.push_str(example(document, label));
        implementation.push('\n');
    }
    // Compile the guide's actual wire checks against the generated enum module.
    implementation.push_str(example(language, "enum-wire-check"));
    implementation.push('\n');
    implementation.push_str("#[test] fn documented_bootstrap() { static_example(neocogi_com_host::initialize_runtime()).unwrap(); }\n");
    let serialization = include_str!("../../serialization/README.md");
    let migration = include_str!("../../../docs/guides/ABI_MIGRATION.md");
    implementation.push_str(&format!(
        "mod persistence_defaults {{\n{}\n#[test] fn documented_format_defaults() {{ verify_defaults(); }}\n}}\n",
        example(macros, "format-defaults"),
    ));
    implementation.push_str(&format!(
        "#[test] fn documented_scoped_storage() {{\n{}\n}}\n",
        example(migration, "scoped-storage")
    ));
    implementation.push_str("mod format_registration {\n");
    implementation.push_str(example(serialization, "serialization-registration"));
    implementation.push_str(
        r#"
        #[test]
        fn documented_format_registration() {
            use neocogi_com_sdk::serialization::{Format, Limits};
            let runtime = neocogi_com_host::initialize_runtime();
            let descriptor = neocogi_com_serialization::plugin_descriptor();
            assert!(runtime.find_plugin(descriptor.plugin_id).is_none());
            let formats = register_formats(runtime).unwrap();
            assert!(runtime.find_plugin(descriptor.plugin_id).is_some());
            let default = Format::new(formats.default_format().into_result().unwrap(), Limits::default());
            assert_eq!(default.serialize(&42u32).unwrap(), b"NCB\x01\x2a\0\0\0");
            let json = select_json(&formats);
            if cfg!(feature = "json") {
                let json = Format::new(json.unwrap(), Limits::default());
                assert_eq!(json.serialize(&42u32).unwrap(), b"42");
            } else {
                assert_eq!(json.unwrap_err(), neocogi_com_sdk::NC_E_NOINTERFACE);
            }
        }
    }
    "#,
    );
    fs::write(project.path().join("src/lib.rs"), implementation).unwrap();
    for features in ["dynamic-plugin", "dynamic-plugin,json"] {
        let output = Command::new("cargo")
            .args(["test", "--offline", "--features", features, "--manifest-path"])
            .arg(project.path().join("Cargo.toml"))
            .env(
                "CARGO_TARGET_DIR",
                std::env::var_os("CARGO_TARGET_DIR").unwrap_or_else(|| root.join("target").into_os_string()),
            )
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{features}\n{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let execution = String::from_utf8(output.stdout).unwrap();
        for name in [
            "documented_bootstrap",
            "documented_enum_wire_contract",
            "documented_scoped_storage",
            "scoped::check_shelf",
            "persistence_defaults::documented_format_defaults",
            "format_registration::documented_format_registration",
        ] {
            let expected = format!("test {name} ... ok");
            assert!(
                execution.lines().any(|line| line == expected),
                "documented example must execute: {expected}\n{execution}"
            );
        }
    }
}

/// Scan every active normative guide, rather than only the page edited for a migration.
/// Dated review/evidence trees retain their recorded source scope.
#[test]
fn active_guides_do_not_reintroduce_retired_protocol_prescriptions() {
    fn markdown(root: &Path, files: &mut Vec<std::path::PathBuf>) {
        for entry in fs::read_dir(root).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                markdown(&path, files);
            } else if path.extension().is_some_and(|extension| extension == "md") {
                files.push(path);
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for relative in ["docs/contracts", "docs/guides", "docs/architecture"] {
        markdown(&root.join(relative), &mut files);
    }
    for relative in ["docs/COM.md", "crates/com/README.md", "crates/macros/README.md", "crates/idl/README.md"] {
        files.push(root.join(relative));
    }
    files.sort();
    let retired = [
        "`neocogi-com-codegen`",
        "Writable buffers are initialized in/out storage",
        "A bare struct or enum parameter is copied by value",
        "`String` is an owned immutable COM string",
        "`#[com_struct(packed)]`",
        "The generator\nuses the common `com_interface` macro internally",
        "Record labels emitted by `ComSerialize`",
        "`Message::IDL_MESSAGE`",
        "common receiver and cached weak origin",
        "QueryInterface's canonical IUnknown projection identifies a live COM object",
    ];
    for path in files {
        let source = fs::read_to_string(&path).unwrap();
        for prescription in retired {
            assert!(!source.contains(prescription), "{} retains retired guidance: {prescription}", path.display());
        }
    }
}

/// The public guide composes method identity and shared authority; private/retired helpers cannot
/// be imported by an independent consumer merely because callbacks use the C ABI.
#[test]
fn implementation_lifetime_prefix_guide_executes_with_private_helpers() {
    let guide = include_str!("../../../docs/guides/ABI_MIGRATION.md");
    let contract = neocogi_idl::parse_module(Path::new("proof/lifetime.ncidl"), "interface Probe { fn value(&self) -> u32; }").unwrap();
    let graph = neocogi_idl::resolve_modules(vec![contract]).unwrap();
    let bindings = neocogi_idl::generate_rust(&graph, "proof.lifetime").unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let project = tempfile::tempdir().unwrap();
    fs::create_dir(project.path().join("src")).unwrap();
    fs::write(project.path().join("Cargo.toml"), format!(
        "[package]\nname='documented-lifetime-prefix'\nversion='0.0.0'\nedition='2024'\n[workspace]\n[dependencies]\nneocogi-com-sdk={{path={:?}}}\n[[bin]]\nname='private-support'\npath='src/private.rs'\n",
        root.join("crates/com"),
    )).unwrap();
    let implementation = r#"
        static DROPS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        #[neocogi_com_sdk::com_object(Probe)] struct Shared;
        #[neocogi_com_sdk::com_object(Probe, ownership = exclusive)] struct Exclusive;
        impl Probe for Shared { fn value(&self) -> u32 { 1 } }
        impl Probe for Exclusive { fn value(&self) -> u32 { 2 } }
        impl Drop for Shared { fn drop(&mut self) { DROPS.fetch_add(1, std::sync::atomic::Ordering::SeqCst); } }
        impl Drop for Exclusive { fn drop(&mut self) { DROPS.fetch_add(1, std::sync::atomic::Ordering::SeqCst); } }
        #[test] fn dispatch_and_shared_authority_are_independent() {
            use neocogi_com_sdk::IUnknown;
            let shared = ::neocogi_com_sdk::ComArc::<IUnknown>::new(Shared);
            let exclusive = neocogi_com_sdk::ComBox::<IUnknown>::new(Exclusive);
            let selected = shared.query::<ProbeAbi>().unwrap();
            assert_eq!(selected.value(), 1);
            assert_eq!(exclusive.query_ref::<ProbeAbi>().unwrap().value(), 2);
            let prefix = interface_prefix(&<ProbeAbi as neocogi_com_sdk::ComInterface>::INTERFACE_ID);
            let view = selected.as_raw().cast::<IUnknown>();
            let retained = selected.clone();
            unsafe {
                assert_eq!(*(*view.vtable).interface_id, *prefix.interface_id);
                let raw = exclusive.into_raw();
                drop(neocogi_com_sdk::ComBox::<IUnknown>::from_raw(raw));
            }
            drop(selected);
            drop(shared);
            assert_eq!(retained.value(), 1);
            assert_eq!(DROPS.load(std::sync::atomic::Ordering::SeqCst), 1);
            drop(retained);
            assert_eq!(DROPS.load(std::sync::atomic::Ordering::SeqCst), 2);
        }
    "#;
    fs::write(
        project.path().join("src/lib.rs"),
        format!("#![allow(dead_code)]\n{bindings}\n{}\n{implementation}", example(guide, "lifetime-prefix")),
    )
    .unwrap();
    // Each deliberately named import must fail for its own expected visibility
    // reason; an unrelated compile error cannot stand in for a missing rejection.
    let rejected = [
        ("lifetime::weak_retain", "E0432"),
        ("lifetime::weak_release", "E0432"),
        ("lifetime::weak_upgrade", "E0432"),
        ("lifetime::admit_interface", "E0432"),
        ("lifetime::release_rejected_weak", "E0432"),
        ("lifetime::nc_shared_release", "E0432"),
        ("lifetime::nc_exclusive_release", "E0432"),
        ("lifetime::nc_strong_release", "E0432"),
        ("lifetime::CANONICAL_UNKNOWN_VTABLE", "E0432"),
        ("raw", "E0432"),
        ("testing", "E0432"),
    ];
    let private = rejected.iter().map(|(name, _)| format!("use neocogi_com_sdk::{name};\n")).collect::<String>() + "fn main() {}\n";
    fs::write(project.path().join("src/private.rs"), private).unwrap();
    let target = std::env::var_os("CARGO_TARGET_DIR").unwrap_or_else(|| root.join("target").into_os_string());
    let output = Command::new("cargo")
        .current_dir(project.path())
        .args(["test", "--lib", "--offline"])
        .env("CARGO_TARGET_DIR", &target)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("test dispatch_and_shared_authority_are_independent ... ok"));
    let output = Command::new("cargo")
        .current_dir(project.path())
        .args(["check", "--bin", "private-support", "--offline", "--message-format=json"])
        .env("CARGO_TARGET_DIR", &target)
        .output()
        .unwrap();
    assert!(!output.status.success(), "private lifetime support unexpectedly became public");
    let errors = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|record| record["reason"] == "compiler-message" && record["message"]["level"] == "error")
        .map(|record| record["message"].clone())
        .collect::<Vec<_>>();
    assert_eq!(
        errors.len(),
        rejected.len(),
        "unexpected diagnostics: {errors:?}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for (name, code) in rejected {
        assert!(
            errors
                .iter()
                .any(|error| error["code"]["code"] == code && error["message"].as_str().unwrap().contains(name)),
            "missing {code} for {name}: {errors:?}"
        );
    }
}
