//! One binding phase owns generic/nongeneric lookup and supplying Rust projections.
use neocogi_idl::{DeclarationKind, Module, ResolvedModules, parse_module, resolve_modules};
use std::{fs, path::Path, process::Command};

/// Parses source with the actual logical module location used during binding.
fn module(path: &str, source: &str) -> Module {
    parse_module(Path::new(path), source).unwrap()
}

/// Own-module qualification has one meaning in fields, methods and bases.
#[test]
fn qualified_local_references_do_not_depend_on_unused_templates() {
    let source = r#"

        struct Local { value: u32 }
        struct Holder { value: proof::binding::Local }
        interface IBase { fn read(&self) -> Result<proof::binding::Local>; }
        interface Fact { fn value(&self) -> Result<proof::binding::Local>; }
        interface Receiver: proof::binding::IBase {
            fn echo(&self, value: &proof::binding::Holder) -> Result<proof::binding::Local>;
        }
    "#;
    for unused in ["", "struct Unused<T> { value: T }"] {
        let graph = resolve_modules(vec![module("proof/binding.ncidl", &format!("{source}\n{unused}"))]).unwrap();
        neocogi_idl::generate_rust(&graph, "proof.binding").unwrap();
    }
    let error = resolve_modules(vec![module("proof/binding.ncidl", "extern proof.binding; struct Local { value:u32 }")]).unwrap_err();
    assert!(error.to_string().contains("cannot depend on itself"));
}

/// Independent diagnostics keep their classification, source and count across generic use.
#[test]
fn independent_name_and_storage_errors_have_one_source_aware_policy() {
    let source = "struct Broken { first: Missing, second: Other }\nstruct Borrowed { text: &str }\n";
    let mut previous = None;
    for unused in ["", "struct Unused<T> { value: T }"] {
        let error = resolve_modules(vec![module("proof/errors.ncidl", &format!("{source}{unused}"))]).unwrap_err();
        let neocogi_idl::ModuleGraphError::Resolution(error) = error else {
            panic!("expected semantic diagnostics")
        };
        assert_eq!(error.diagnostics.len(), 3);
        let rendered = error.to_string();
        assert!(rendered.contains("unknown IDL type \"Missing\""));
        assert!(rendered.contains("unknown IDL type \"Other\""));
        assert!(rendered.contains("requires an owned field"));
        let mut observed = error
            .diagnostics
            .iter()
            .map(|diagnostic| {
                assert!(!diagnostic.labels.is_empty());
                assert_eq!(diagnostic.labels[0].span.path(), "proof/errors.ncidl");
                (diagnostic.code.clone(), diagnostic.message.clone())
            })
            .collect::<Vec<_>>();
        observed.sort();
        if let Some(previous) = &previous {
            assert_eq!(previous, &observed);
        }
        previous = Some(observed);
    }
    for (reference, expected) in [("missing::module::Local", "EIDL071"), ("proof::other::Local", "EIDL072")] {
        for unused in ["", "struct Unused<T> { value:T }"] {
            let source = format!("struct Holder {{ value: {reference} }} {unused}");
            let error = resolve_modules(vec![
                module("proof/errors.ncidl", &source),
                module("proof/other.ncidl", "struct Local { value:u32 }"),
            ])
            .unwrap_err();
            let neocogi_idl::ModuleGraphError::Resolution(error) = error else {
                panic!("expected semantic diagnostics")
            };
            assert_eq!(error.diagnostics[0].code, expected);
        }
    }
}

/// Callable IDs have the same admission rule for concrete and unused templates.
#[test]
fn nil_callable_ids_are_rejected_before_specialization_or_generation() {
    for parameters in ["", "<T>"] {
        let source = format!("#[id(\"00000000-0000-0000-0000-000000000000\")] interface Invalid{parameters} {{}}");
        let error = resolve_modules(vec![module("proof/nil.ncidl", &source)]).unwrap_err();
        let neocogi_idl::ModuleGraphError::Resolution(error) = error else {
            panic!("expected semantic diagnostics")
        };
        assert_eq!(error.diagnostics[0].code, "EIDL074");
        assert!(error.to_string().contains("a callable interface ID must not be nil"));
        assert!(error.to_string().contains("proof/nil.ncidl"));
    }
    // A nominal value GUID may be nil.
    resolve_modules(vec![module(
        "proof/nil_value.ncidl",
        "#[id(\"00000000-0000-0000-0000-000000000000\")] struct Value { number:u32 }",
    )])
    .unwrap();
}

/// An authored value and an authored interface cannot reuse one nominal UUID.
#[test]
fn authored_ids_must_be_unique_across_kinds_and_modules() {
    let id = "9be73186-f123-47bc-8140-4a57825eeb21";
    let value = format!(r#"#[id("{id}")] struct Value {{ number: u32 }}"#);
    let callable = format!(r#"#[id("{id}")] interface Callable<T> {{}}"#);
    for (sources, paths) in [
        (
            vec![module("proof/value.ncidl", &format!("{value}\n{callable}"))],
            ["proof/value.ncidl", "proof/value.ncidl"],
        ),
        (
            vec![module("proof/callable.ncidl", &callable), module("proof/value.ncidl", &value)],
            ["proof/value.ncidl", "proof/callable.ncidl"],
        ),
    ] {
        let neocogi_idl::ModuleGraphError::Resolution(error) = resolve_modules(sources).unwrap_err() else {
            panic!("expected semantic diagnostics")
        };
        assert_eq!(error.diagnostics.len(), 1);
        let diagnostic = &error.diagnostics[0];
        assert_eq!(diagnostic.code, "EIDL012");
        assert_eq!(diagnostic.labels.iter().map(|label| label.span.path()).collect::<Vec<_>>(), paths);
    }
}

/// Intrinsics outside the declaration map own their callable IIDs.
#[test]
fn intrinsic_iids_are_reserved_in_the_callable_namespace() {
    for (name, id) in [
        ("IUnknown", neocogi_com::IID_IUNKNOWN),
        ("INcBytes", neocogi_com::IID_INC_BYTES),
        ("INcString", neocogi_com::IID_INC_STRING),
    ] {
        for parameters in ["", "<T>"] {
            let source = format!(r#"#[id("{id}")] interface Alias{parameters} {{}}"#);
            let error = resolve_modules(vec![module("proof/reserved.ncidl", &source)]).unwrap_err();
            let neocogi_idl::ModuleGraphError::Resolution(error) = error else {
                panic!("expected semantic diagnostics")
            };
            assert_eq!(error.diagnostics[0].code, "EIDL075");
            assert_eq!(error.diagnostics[0].labels[0].span.path(), "proof/reserved.ncidl");
            assert!(error.to_string().contains(&format!("reserved for {name}")));
        }
        let source = format!(
            r#"
            #[id("{id}")]
            struct Value {{ number: u32 }}
            interface Ordinary {{ fn borrow(&self, value: &{name}) -> Result<Value>; }}
            "#
        );
        let graph = resolve_modules(vec![module("proof/reserved.ncidl", &source)]).unwrap();
        neocogi_idl::generate_rust(&graph, "proof.reserved").unwrap();
    }
}

/// Report directly named intrinsics and substitutions at the source that supplied them.
#[test]
fn intrinsic_explicit_bases_report_the_authored_type() {
    for name in ["IUnknown", "INcBytes", "INcString", "str"] {
        for source in [
            format!("interface Invalid: {name} {{}}"),
            format!("interface Invalid<T>: {name} {{}}"),
            format!("interface Generic<T>: T {{}}\ninterface Invalid: Generic<{name}> {{}}"),
        ] {
            let path = "proof/intrinsic_base.ncidl";
            let neocogi_idl::ModuleGraphError::Resolution(error) = resolve_modules(vec![module(path, &source)]).unwrap_err() else {
                panic!("expected semantic diagnostics")
            };
            assert_eq!(error.diagnostics.len(), 1, "{error}");
            let diagnostic = &error.diagnostics[0];
            assert_eq!(diagnostic.code, "EIDL050");
            assert_eq!(diagnostic.message, format!("intrinsic type {name} cannot be an explicit interface base"));
            let span = &diagnostic.labels[0].span;
            let line = source.lines().last().unwrap();
            assert_eq!(span.path(), path);
            assert_eq!(span.start().line, source.lines().count());
            assert_eq!(span.start().column, line.find(name).unwrap() + 1);
            assert_eq!(span.end().column, span.start().column + name.len());
        }
    }

    let graph = resolve_modules(vec![module(
        "proof/closed_base.ncidl",
        "interface Parent {} interface Generic<T>: T {} interface Child: Generic<Parent> {}",
    )])
    .unwrap();
    neocogi_idl::generate_rust(&graph, "proof.closed_base").unwrap();
}

/// Builds genuine peers with an unrelated bystander and optional requesting-local
/// materialization. IChild itself has no local type roots: preference must select
/// that projection even though all inherited method types still come from mid.
fn projection_graph(bystander: bool, local: bool) -> ResolvedModules {
    let mut modules = vec![
        module(
            "demo/ext.ncidl",
            "struct Inner<T> { value:T } struct Boxed<T> { nested:Inner<T> }
             interface IGeneric<T> { fn identify(&self) -> Result<T>; }",
        ),
        module(
            "demo/mid.ncidl",
            r#"
            extern demo.ext;
            interface IBase { fn get(&self) -> Result<demo::ext::Boxed<u32>>; }
            interface Fact { fn value(&self) -> Result<demo::ext::Boxed<u32>>; }
            interface IGenericRoot: demo::ext::IGeneric<u32> {}
        "#,
        ),
        module(
            "demo/mirror.ncidl",
            "extern demo.ext;
             interface IMirrorBase { fn get(&self) -> Result<demo::ext::Boxed<u32>>; }
             interface IGenericRoot: demo::ext::IGeneric<u32> {}
             struct OnlyPeer { value: u32 }
             interface IPeer { fn outside(&self) -> Result<OnlyPeer>; }",
        ),
        module(
            "demo/leaf.ncidl",
            if local {
                "extern demo.mid; extern demo.mirror; extern demo.ext;
                 interface IChild: demo::mid::IBase + demo::mid::Fact {}
                 interface IMirror: demo::mirror::IMirrorBase {}
                 interface IGenericMid: demo::mid::IGenericRoot {}
                 interface IGenericMirror: demo::mirror::IGenericRoot {}
                 struct Holder { target: ComArc<demo::mirror::IPeer> }
                 interface Materializer { fn keep(&self) -> Result<demo::ext::Boxed<u32>>; }"
            } else {
                "extern demo.mid; extern demo.mirror;
                 interface IChild: demo::mid::IBase + demo::mid::Fact {}
                 interface IMirror: demo::mirror::IMirrorBase {}
                 interface IGenericMid: demo::mid::IGenericRoot {}
                 interface IGenericMirror: demo::mirror::IGenericRoot {}
                 struct Holder { target: ComArc<demo::mirror::IPeer> }"
            },
        ),
    ];
    if bystander {
        modules.push(module(
            "aaa/other.ncidl",
            "extern demo.ext; interface Other { fn get(&self) -> Result<demo::ext::Boxed<u32>>; }",
        ));
    }
    resolve_modules(modules).unwrap()
}

/// Metadata provenance and inherited calls work with only the genuine dependencies.
#[test]
fn inherited_value_metadata_keeps_the_supplying_projection_without_bystander_dependencies() {
    for local in [false, true] {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
        let graph = projection_graph(true, local);
        let without = projection_graph(false, local);
        assert_eq!(
            graph.module("demo.leaf").unwrap().abi_fingerprint,
            without.module("demo.leaf").unwrap().abi_fingerprint
        );
        let mut paths = neocogi_idl::generate::RustModulePaths::default();
        for name in ["demo.ext", "demo.mid", "demo.mirror", "demo.leaf"] {
            paths.insert(name, &format!("binding_peers::{}", name.split('.').next_back().unwrap())).unwrap();
        }
        let project = tempfile::tempdir().unwrap();
        fs::create_dir(project.path().join("src")).unwrap();
        fs::write(
            project.path().join("Cargo.toml"),
            format!(
                "[package]\nname='binding-peers'\nversion='0.0.0'\nedition='2024'\n[workspace]\n[dependencies]\nneocogi-com-sdk={{path={:?}}}\n",
                root.join("crates/com")
            ),
        )
        .unwrap();
        for module in ["ext", "mid", "mirror", "leaf"] {
            let generated = neocogi_idl::generate::generate_rust_with_paths(&graph, &format!("demo.{module}"), &paths).unwrap();
            assert!(!generated.contains("aaa_other_contracts"));
            if module == "leaf" {
                let unlinked = generated.lines().filter(|line| line.starts_with("static __nc_idl_type_definition_") && line.contains("_unlinked:")).count();
                assert_eq!(unlinked, if local { 2 } else { 4 });
            }
            fs::write(project.path().join(format!("src/{module}.rs")), generated).unwrap();
        }
        let name = |template: &str| {
            graph
                .module("demo.mid")
                .unwrap()
                .source
                .declarations()
                .iter()
                .find(|declaration| {
                    declaration
                        .specialization
                        .as_ref()
                        .is_some_and(|origin| origin.template.segments.last().is_some_and(|name| name == template))
                })
                .unwrap()
                .name
                .clone()
        };
        let boxed = name("Boxed");
        let inner = name("Inner");
        let metadata_owner = if local { "leaf" } else { "mid" };
        let mirror_owner = if local { "leaf" } else { "mirror" };
        fs::write(
            project.path().join("src/lib.rs"),
            format!(
                r#"
        extern crate self as binding_peers;
        pub mod ext; pub mod mid; pub mod mirror; pub mod leaf;
        #[neocogi_com_sdk::com_object(leaf::IChild)] struct Implementation;
        impl leaf::IChild for Implementation {{}}
        impl mid::Fact for Implementation {{
            fn value(&self) -> Result<mid::{boxed},neocogi_com_sdk::NcStatus> {{ Ok(mid::{boxed} {{ nested:mid::{inner} {{ value:91 }} }}) }}
        }}
        impl mid::IBase for Implementation {{
            fn get(&self) -> Result<mid::{boxed}, neocogi_com_sdk::NcStatus> {{ Ok(mid::{boxed} {{ nested:mid::{inner} {{ value:73 }} }}) }}
        }}
        #[neocogi_com_sdk::com_object(interfaces(mid::Fact), ownership=exclusive)] struct Snapshot;
        impl mid::Fact for Snapshot {{
            fn value(&self) -> Result<mid::{boxed},neocogi_com_sdk::NcStatus> {{ Ok(mid::{boxed} {{ nested:mid::{inner} {{ value:91 }} }}) }}
        }}
        #[test] fn supplying_metadata_and_real_calls() {{
            let child = leaf::IChildAbi::IDL_INTERFACE;
            let mirror = leaf::IMirrorAbi::IDL_INTERFACE;
            assert!(std::ptr::eq(child.names, mirror.names));
            let mid_method = leaf::IGenericMidAbi::IDL_INTERFACE.methods[0];
            let mirror_method = leaf::IGenericMirrorAbi::IDL_INTERFACE.methods[0];
            assert_eq!(mid_method, mirror_method);
            assert!(!std::ptr::eq(mid_method, mirror_method));
            let peer = mirror::IPeerAbi::IDL_INTERFACE.identity;
            assert_eq!(child.names.interface(peer.iid), Some((peer, "demo.mirror.IPeer")));
            assert_eq!(child.names.value_name(mirror::OnlyPeer::IDL_TYPE.id), None);
            let neocogi_com_sdk::idl_metadata::TypeShape::Struct(fields) = leaf::Holder::IDL_TYPE.shape else {{ panic!("record fields") }};
            assert_eq!(fields[0].ty, neocogi_com_sdk::idl_metadata::ValueType::Object(peer));
            assert_eq!(child.values.len(), 2);
            assert_eq!(mirror.values.len(), 2);
            for &value in child.values {{
                assert!(value.rust_type.starts_with("binding_peers::{metadata_owner}::"), "{{}}", value.rust_type);
                let other = mirror.value(value.id).unwrap();
                assert!(other.rust_type.starts_with("binding_peers::{mirror_owner}::"), "{{}}", other.rust_type);
                assert_eq!(value.abi_signature, other.abi_signature);
                assert_eq!(std::ptr::eq(value, other), {local});
                assert_eq!(child.names.value_name(value.id), Some(value.qualified_name));
            }}
            assert_eq!(::neocogi_com_sdk::ComArc::<leaf::IChildAbi>::new(Implementation).get().unwrap().nested.value,73);
            assert_eq!(::neocogi_com_sdk::ComBox::<mid::FactAbi>::new(Snapshot).value().unwrap().nested.value,91);
            assert_eq!(leaf::IChildAbi::IDL_INTERFACE.methods.len(),2);
        }}
    "#
            ),
        )
        .unwrap();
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
        assert!(String::from_utf8_lossy(&output.stdout).contains("supplying_metadata_and_real_calls ... ok"));
        assert!(matches!(
            graph.module("demo.leaf").unwrap().source.declaration("IChild").unwrap().kind,
            DeclarationKind::Interface(_)
        ));
    }
}
