//! Admitted ownership and generated Rust are exercised by ordinary SDK consumers.
use std::{fs, path::Path, process::Command};
use super::test_consumer::Consumer;

/// A detached model remains useful, but no public operation can reinstall it in
/// an admitted source or resolved graph. Diagnose actual privacy/type errors.
#[test]
fn recursive_model_installation_is_private_to_the_compiler() {
    let consumer = Consumer::new("admitted-model-owner");
    let root = consumer.directory.path();
    let manifest = root.join("Cargo.toml");
    let mut text = fs::read_to_string(&manifest).unwrap();
    text.push_str(&format!("neocogi-idl={{path={:?}}}\n", Path::new(env!("CARGO_MANIFEST_DIR"))));
    fs::write(&manifest, text).unwrap();
    let prefix = "use neocogi_idl::*; fn source() -> Module { parse_module(std::path::Path::new(\"proof/owner.ncidl\"), \"struct Item { value: u8 } struct Template<T> { value: T }\").unwrap() }";
    let run = |body: &str| {
        fs::write(root.join("src/lib.rs"), format!("{prefix}\n{body}")).unwrap();
        Command::new("cargo")
            .args(["check", "--offline", "--message-format=json", "--manifest-path"])
            .arg(&manifest)
            .output()
            .unwrap()
    };
    let positive = run(
        "pub fn inspect() { let module = source(); let _detached = module.declarations().to_vec(); let graph = resolve_modules(vec![module.clone()]).unwrap(); let _values = graph.values().clone(); let resolved = graph.module(\"proof.owner\").unwrap(); let _templates = resolved.templates().to_vec(); assert!(resolved.declaration_model(\"Item\").is_some()); }",
    );
    assert!(positive.status.success(), "{}", String::from_utf8_lossy(&positive.stderr));
    for (body, code) in [
        ("pub fn bad() { source().declarations.clear(); }", "E0616"),
        ("pub fn bad() { source().templates.clear(); }", "E0616"),
        ("pub fn bad() { let mut m = source(); m.declarations = m.declarations().to_vec(); }", "E0616"),
        (
            "pub fn bad() { let m = source(); let _ = Module { name: m.name, sources: m.sources, warnings: m.warnings, externals: m.externals, imports: m.imports, declarations: vec![], templates: vec![] }; }",
            "E0451",
        ),
        ("pub fn bad() { let m = source(); let _ = Module { name: m.name.clone(), ..m }; }", "E0451"),
        (
            "pub fn bad() { let graph = resolve_modules(vec![source()]).unwrap(); let module = graph.module(\"proof.owner\").unwrap(); let _ = resolve_modules(vec![module.clone()]); }",
            "E0308",
        ),
        ("pub fn bad() { resolve_modules(vec![source()]).unwrap().values.definitions.clear(); }", "E0616"),
        ("pub fn bad() { let mut m = source(); m.declarations()[0].name.clear(); }", "E0596"),
        (
            "pub fn bad() { let mut g = resolve_modules(vec![source()]).unwrap(); g.values().definitions.clear(); }",
            "E0596",
        ),
    ] {
        let output = run(body);
        assert!(!output.status.success(), "unchecked installation compiled: {body}");
        let codes = String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .filter_map(|v| v.get("message")?.get("code")?.get("code")?.as_str().map(str::to_owned))
            .collect::<Vec<_>>();
        assert!(
            codes.iter().any(|actual| actual == code),
            "{body}: {codes:?}\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

/// Reparse original inputs and call across independent graphs with different module indexes.
#[test]
fn reparsed_optional_owner_contract_negotiates_and_calls() {
    let path = Path::new("proof/store.ncidl");
    let text = "struct Slot<T> { item: T } struct Record { item: Slot<u32> }\n\
        interface Item {} interface Store { fn get(&self) -> ComOption<ComArc<Item>>; }";
    let first = crate::resolve_modules(vec![crate::parse_module(path, text).unwrap()]).unwrap();
    let part = &first.module("proof.store").unwrap().sources()[0];
    let second = crate::resolve_modules(vec![
        crate::parse_module(Path::new(part.path()), part.text()).unwrap(),
        crate::parse_module(Path::new("proof/alpha.ncidl"), "interface Alpha {}").unwrap(),
    ])
    .unwrap();
    let consumer = Consumer::new("reparsed-owner");
    let root = consumer.directory.path();
    for (name, graph) in [("provider", first), ("caller", second)] {
        fs::write(root.join(format!("src/{name}.rs")), crate::generate_rust(&graph, "proof.store").unwrap()).unwrap();
    }
    fs::write(
        root.join("src/lib.rs"),
        r#"
        mod provider;
        mod caller;
        use neocogi_com_sdk::{ComArc, ComInterface, ComOption, IUnknown, NcStatus};

        #[neocogi_com_sdk::com_object(provider::Store)]
        struct Object;

        impl provider::Store for Object {
            fn get(&self) -> ComOption<ComArc<provider::ItemAbi>> {
                ComOption::None
            }
        }

        #[test]
        fn optional_call() {
            assert_eq!(provider::StoreAbi::INTERFACE_ID, caller::StoreAbi::INTERFACE_ID);
            let owner = ComArc::<IUnknown>::new(Object);
            let caller = owner.query::<caller::StoreAbi>().unwrap();
            assert!(matches!(caller.get(), ComOption::None));
        }
    "#,
    )
    .unwrap();
    let output = Command::new("cargo")
        .args(["test", "--offline", "--manifest-path"])
        .arg(root.join("Cargo.toml"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("test optional_call ... ok"));
}

/// The inner data tag and the declared outer error tag select independent cases.
#[test]
fn nested_data_and_declared_errors_round_trip_independently() {
    let source = "enum Result<T, E> { Ok(T), Err(E) } interface Store { fn lookup(&self, fail: bool) -> ComResult<Result<u32, Status>, Status>; }";
    let parsed = crate::parse_module(Path::new("proof/result_wire.ncidl"), source).unwrap();
    let graph = crate::resolve_modules(vec![parsed]).unwrap();
    let module = graph.module("proof.result_wire").unwrap();
    let result = module
        .declarations()
        .iter()
        .find(|declaration| declaration.name.starts_with("ResultInstance"))
        .unwrap();
    let consumer = Consumer::new("result-value-status");
    let root = consumer.directory.path();
    fs::write(root.join("src/bindings.rs"), crate::generate_rust(&graph, "proof.result_wire").unwrap()).unwrap();
    let fixture = r#"
        mod bindings;
        use neocogi_com_sdk::{ComArc, NcStatus, NC_E_CLOSED, NC_OK};
        use bindings::RESULT_VALUE as Value;

        #[neocogi_com_sdk::com_object(bindings::Store)]
        struct Object;

        impl bindings::Store for Object {
            fn lookup(&self, fail: bool) -> neocogi_com_sdk::ComResult<Value, NcStatus> {
                if fail { neocogi_com_sdk::ComResult::Err(NC_E_CLOSED) } else { neocogi_com_sdk::ComResult::Ok(Value::Err(NC_OK)) }
            }
        }

        #[test]
        fn call() {
            let store = ComArc::<bindings::StoreAbi>::new(Object);
            assert_eq!(store.lookup(false), neocogi_com_sdk::ComResult::Ok(Value::Err(NC_OK)));
            assert_eq!(store.lookup(true), neocogi_com_sdk::ComResult::Err(NC_E_CLOSED));
        }
    "#;
    fs::write(root.join("src/lib.rs"), fixture.replace("RESULT_VALUE", &result.name)).unwrap();
    let output = Command::new("cargo")
        .args(["test", "--offline", "--manifest-path"])
        .arg(root.join("Cargo.toml"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Flat fields must stay flat in both borrowed-layout and callable enum
/// proofs. Two independently generated bindings execute both kinds of slot.
#[test]
fn broad_copied_values_generate_shallow_proofs_and_call_across_bindings() {
    let fields = (0..512).map(|index| format!("field_{index}: u8,")).collect::<String>();
    let source = format!(
        "struct Wide {{ {fields} }}
         enum WideReply {{ View(&Echo), Data {{ {fields} }} }}
         interface Echo {{ fn echo(&self, value: Wide) -> Wide; fn reply(&self) -> WideReply; }}"
    );
    let emit = || {
        let graph = crate::resolve_modules(vec![crate::parse_module(Path::new("proof/wide.ncidl"), &source).unwrap()]).unwrap();
        let generated = crate::generate_rust_with_source_map(&graph, "proof.wide").unwrap().source;
        // Printed proofs cannot rely on macro hygiene to distinguish local
        // bindings from a downstream constant with the same spelling.
        generated + "\n#[allow(dead_code, non_upper_case_globals)] const __nc_proof: ::core::primitive::bool = false;\n"
    };
    let consumer = Consumer::new("wide-layout-proof");
    let root = consumer.directory.path();
    let generated = emit();
    // Inspect expression shape, independently of the concrete accumulator spelling.
    // A flat source must not manufacture a linear-depth binary-expression AST.
    #[derive(Default)]
    struct BinaryDepth {
        active: usize,
        maximum: usize,
    }
    impl<'ast> syn::visit::Visit<'ast> for BinaryDepth {
        fn visit_expr_binary(&mut self, expression: &'ast syn::ExprBinary) {
            self.active += 1;
            self.maximum = self.maximum.max(self.active);
            syn::visit::visit_expr_binary(self, expression);
            self.active -= 1;
        }
    }
    let mut depth = BinaryDepth::default();
    syn::visit::Visit::visit_file(&mut depth, &syn::parse_file(&generated).unwrap());
    assert!(depth.maximum < 16, "flat fields produced {} nested binary expressions", depth.maximum);
    fs::write(root.join("src/producer.rs"), generated).unwrap();
    fs::write(root.join("src/consumer.rs"), emit()).unwrap();
    let initializers = (0..512).map(|index| format!("field_{index}: {}u8,", index % 251)).collect::<String>();
    fs::write(
        root.join("src/lib.rs"),
        format!(
            r#"
        mod producer; mod consumer;
        #[neocogi_com_sdk::com_object(producer::Echo)] struct Probe;
        impl producer::Echo for Probe {{
            fn echo(&self, value: producer::Wide) -> producer::Wide {{ value }}
            fn reply(&self) -> producer::WideReply<'_> {{ producer::WideReply::Data {{ {initializers} }} }}
        }}
        #[test] fn real_call() {{
            use neocogi_com_sdk::ComValue;
            assert!(producer::Wide::BORROW_ABI_REPR);
            assert!(consumer::Wide::BORROW_ABI_REPR);
            assert_eq!(producer::ABI_FINGERPRINT, consumer::ABI_FINGERPRINT);
            let echo = ::neocogi_com_sdk::ComArc::<consumer::EchoAbi>::new(Probe);
            let result = echo.echo(consumer::Wide {{ {initializers} }});
            assert_eq!((result.field_0, result.field_511), (0, 9));
            let consumer::WideReply::Data {{ field_0, field_511, .. }} = echo.reply() else {{ panic!("expected copied case") }};
            assert_eq!((field_0, field_511), (0, 9));
        }}
    "#
        ),
    )
    .unwrap();
    for profile in [vec!["test", "--offline"], vec!["test", "--offline", "--release"]] {
        let output = Command::new("cargo")
            .args(profile)
            .arg("--manifest-path")
            .arg(root.join("Cargo.toml"))
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stdout).contains("test real_call ... ok"));
    }
}

/// The maximum admitted inline shapes include emitted schema call/reference
/// amplification, formatted mappings, supported bootstrap and caller-side drops.
#[cfg(not(miri))]
#[test]
fn maximum_inline_height_generates_and_drops_on_small_callers() {
    const CHILD: &str = "NC_IDL_MAX_GENERATION_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args([
                "--exact",
                "backend_tests::nesting_admission_tests::maximum_inline_height_generates_and_drops_on_small_callers",
                "--nocapture",
            ])
            .env(CHILD, "1");
        let output = crate::bounded_child::run(command);
        assert!(
            output.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        return;
    }
    #[cfg(target_os = "linux")]
    crate::bounded_child::cap();
    std::thread::Builder::new()
        .stack_size(1024 * 1024)
        .spawn(|| {
            let element = format!("{}u8{}", "[".repeat(94), "; 1]".repeat(94));
            for text in [
                format!("struct Deep {{ value: [{element}; 1] }}"),
                format!("interface Deep {{ fn read(&self, output: &mut [{element}]); }}"),
            ] {
                let graph = crate::resolve_modules(vec![crate::parse_module(Path::new("proof/max.ncidl"), &text).unwrap()]).unwrap();
                let normal = crate::generate_rust_with_source_map(&graph, "proof.max").unwrap();
                let paths = crate::generate::RustModulePaths::default();
                let scoped = crate::generate::generate_rust_with_paths(&graph, "proof.max", &paths).unwrap();
                if text.starts_with("interface") {
                    let bootstrap = crate::generate::generate_bootstrap(&graph, "proof.max").unwrap();
                    drop(bootstrap);
                }
                drop((normal, scoped, graph));
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

/// Exercise every integer width, including a fully occupied tag domain where
/// matching directly on u8 would make the checked fallback unreachable.
#[test]
fn copied_payload_widths_survive_rust_emission_and_specialization() {
    let cases = (0..255).map(|ordinal| format!("Case{ordinal},")).collect::<String>();
    let source = format!(
        "extern proof.generic;
         enum Full: u8 {{ {cases} Last(bool) }}
         enum Short: u16 {{ A(u8) }}
         enum Word: u32 {{ A(u8) }}
         enum Byte: i8 {{ A(u8) }}
         enum Signed: i32 {{ A(u8) }}
         enum DefaultWidth {{ A(u8) }}
         struct Both {{ copied: proof::generic::Pick<bool>, owned: proof::generic::Pick<String> }}"
    );
    let graph = crate::resolve_modules(vec![
        crate::parse_module(Path::new("proof/generic.ncidl"), "enum Pick<T>: i16 { Absent, Present(T) }").unwrap(),
        crate::parse_module(Path::new("proof/widths.ncidl"), &source).unwrap(),
    ])
    .unwrap();
    let mut paths = crate::generate::RustModulePaths::default();
    paths.insert("proof.generic", "fixture::generic").unwrap();
    let generic = crate::generate_rust(&graph, "proof.generic").unwrap();
    let widths = crate::generate::generate_rust_with_paths(&graph, "proof.widths", &paths).unwrap();
    let fixture = format!(
        r#"
        #![deny(warnings)]
        #![allow(dead_code)]
        extern crate self as fixture;
        pub mod generic {{ {generic} }}
        mod widths {{ {widths} }}
        use neocogi_com_sdk::ComValue;
        use widths::*;
        fn widths(
            a: <Short as ComValue>::AbiRepr, b: <Word as ComValue>::AbiRepr,
            c: <Byte as ComValue>::AbiRepr, d: <Signed as ComValue>::AbiRepr,
            e: <DefaultWidth as ComValue>::AbiRepr, both: <Both as ComValue>::AbiRepr,
        ) {{
            let _: (u16, u32, i8, i32, u32) = (a.tag, b.tag, c.tag, d.tag, e.tag);
            let _: (i16, i64) = (both.copied.tag, both.owned.tag);
        }}
        #[test]
        fn full_domain() {{
            let last = Full::Last(true);
            let wire = neocogi_com_sdk::encode_inline(&last).unwrap();
            let tag: u8 = wire.tag;
            assert_eq!(tag, 255);
            // SAFETY: the matching encoder supplied all active fields.
            assert_eq!(unsafe {{ neocogi_com_sdk::decode_inline::<Full>(&wire) }}.unwrap(), last);
        }}
    "#
    );
    super::name_ownership_tests::run_consumers("enum-widths", [("copied widths".into(), fixture)]);
}
