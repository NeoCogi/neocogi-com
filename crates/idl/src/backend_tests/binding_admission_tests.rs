//! Imported Rust declarations must prove the exact resolved IDL contract.
//!
//! The real generator supplies the codecs, tables and callers. Facade reexports
//! select stale, mismatched or current bindings. Compile rejection and
//! independently generated COM calls test the boundary.

use std::{
    fs,
    path::Path,
    process::{Command, Output},
};
use super::test_consumer::Consumer;
use super::fixture_target::FixtureTarget;
use crate::{
    ResolvedModules,
    generate::{generate_rust_with_paths, RustModulePaths},
};

/// Physically equal records with exchanged meaning reproduce the original bug.
const OLD_VALUES: &str = "struct Value { width: u32, height: u32 }";
/// A second same-layout name makes nominal admission independent of layout.
const CURRENT_VALUES: &str = "struct Value { height: u32, width: u32 } struct Other { height: u32, width: u32 }";
/// Independent implementation and host must agree on the actual copied codec.
const SERVICE: &str = "extern proof.value; use proof.value::Value; interface Service { fn increment(&self, value: Value) -> Value; }";

/// Both bases have the same physical slot types but opposite method meanings.
const OLD_BASE: &str = "interface Base { fn width(&self) -> u32; fn height(&self) -> u32; }";
/// The actual checked marker must determine this height/width ordering.
const CURRENT_BASE: &str = "interface Base { fn height(&self) -> u32; fn width(&self) -> u32; }";

/// Owns one real helper/implementation/host consumer graph for successive facade cases.
struct Fixture {
    /// Cargo-resolved SDK locations and temporary consumer lifetime.
    consumer: Consumer,
    /// Preserve one private cache across all the facade selections in this graph.
    target: FixtureTarget,
}

impl Fixture {
    /// Writes ordinary package dependencies without inventing SDK source paths.
    fn new(name: &str, old: &str, current: &str) -> Self {
        let consumer = Consumer::new(name);
        let root = consumer.directory.path();
        for package in ["helper", "implementation"] {
            fs::create_dir_all(root.join(package).join("src")).unwrap();
            let extra = if package == "implementation" {
                "binding-helper={path='../helper'}\n"
            } else {
                ""
            };
            fs::write(
                root.join(package).join("Cargo.toml"),
                format!(
                    "[package]\nname='binding-{package}'\nversion='0.0.0'\nedition='2024'\n[dependencies]\nneocogi-com-sdk={{path={:?}}}\n{extra}",
                    consumer.facade
                ),
            )
            .unwrap();
        }
        let manifest = root.join("Cargo.toml");
        let mut source = fs::read_to_string(&manifest).unwrap();
        source.push_str("binding-implementation={path='implementation'}\n");
        fs::write(manifest, source).unwrap();
        for (file, source) in [("old", old), ("current", current)] {
            let graph = graph(source, None);
            let mut paths = RustModulePaths::default();
            paths.insert("proof.value", &format!("binding_helper::{file}")).unwrap();
            fs::write(
                root.join(format!("helper/src/{file}.rs")),
                generate_rust_with_paths(&graph, "proof.value", &paths).unwrap(),
            )
            .unwrap();
        }
        let target = FixtureTarget::new(root);
        Self { consumer, target }
    }

    /// Gives the same real helper/implementation graph to either Cargo source API.
    /// The helper publishes graph ownership; its actual supplied Rust definitions
    /// remain the independent coherent (or deliberately overridden) fixture.
    fn source_packages(&self, values: &str, service: &str) {
        let root = self.consumer.directory.path();
        fs::create_dir_all(root.join("schemas/proof")).unwrap();
        self.write("schemas/proof/value.ncidl", values);
        self.write("schemas/proof/service.ncidl", service);
        let idl = Path::new(env!("CARGO_MANIFEST_DIR"));
        for (package, module) in [("helper", "proof.value"), ("implementation", "proof.service")] {
            let extra = if package == "implementation" {
                "binding-helper={path='../helper'}\n"
            } else {
                ""
            };
            self.write(&format!("{package}/Cargo.toml"), &format!(
            "[package]\nname='binding-{package}'\nversion='0.0.0'\nedition='2024'\nlinks={:?}\n[dependencies]\nneocogi-com-sdk={{path={:?}}}\n{extra}[build-dependencies]\nneocogi-idl={{path={idl:?}}}\n",
            crate::cargo::contract_links_name(module), self.consumer.facade
        ));
        }
        self.write(
            "helper/build.rs",
            r#"
        fn main() {
            neocogi_idl::cargo::Module::new("../schemas", "proof/value.ncidl")
                .rust_path("binding_helper::selected").build().unwrap();
        }
    "#,
        );
    }

    /// Changes only safe facade exports. Current module constants may coexist
    /// with an older explicit declaration, exactly as in an ordinary library.
    fn select(&self, export: &str) {
        self.write(
            "helper/src/lib.rs",
            &format!(
                r#"
            #![allow(dead_code)]
            pub mod old; pub mod current;
            pub mod selected {{ pub use super::current::*; {export} }}
            pub mod r#mod {{ pub mod r#type {{ pub use crate::selected::*; }} }}
        "#
            ),
        );
    }

    /// Emits the implementation's real source selection, optionally through raw nested
    /// identifiers. The same emitter is used by both Cargo source integrations.
    fn implementation(&self, values: &str, service: &str, path: &str, implementation: &str) {
        let graph = graph(values, Some(service));
        let mut paths = RustModulePaths::default();
        paths.insert("proof.value", path).unwrap();
        paths.insert("proof.service", "binding_implementation::service").unwrap();
        let generated = generate_rust_with_paths(&graph, "proof.service", &paths).unwrap();
        self.write("implementation/src/service.rs", &generated);
        self.write(
            "implementation/src/lib.rs",
            &format!("extern crate self as binding_implementation; pub mod service; {implementation}"),
        );
    }

    /// Installs independent current host bindings, so success proves the ABI
    /// call rather than merely comparing signatures or compiling one type.
    fn host(&self, values: &str) {
        let graph = graph(values, Some(SERVICE));
        let mut paths = RustModulePaths::default();
        paths.insert("proof.value", "binding_admission_host::value").unwrap();
        self.write("src/value.rs", &generate_rust_with_paths(&graph, "proof.value", &paths).unwrap());
        self.write("src/service.rs", &generate_rust_with_paths(&graph, "proof.service", &paths).unwrap());
        self.write(
            "src/lib.rs",
            r#"
            extern crate self as binding_admission_host;
            pub mod value; pub mod service;
            #[test] fn real_call() {
                let service = binding_implementation::root().query::<service::ServiceAbi>().unwrap();
                let output = service.increment(value::Value { height: 3, width: 4 });
                assert_eq!((output.height, output.width), (3, 5));
            }
        "#,
        );
    }

    /// Writes only fixture-owned sources; production SDK files are never edited.
    fn write(&self, file: &str, source: &str) {
        fs::write(self.consumer.directory.path().join(file), source).unwrap();
    }

    /// Each fixture owns its build artifacts: these graphs deliberately reuse
    /// helper/implementation package names while changing their generated contracts.
    /// Sharing a target between parallel fixtures can reuse another graph's
    /// metadata or executable and invalidate both acceptance and rejection tests.
    fn cargo(&self, verb: &str) -> Output {
        Command::new("cargo")
            .args([verb, "--offline", "--lib", "--manifest-path"])
            .arg(self.consumer.directory.path().join("Cargo.toml"))
            .env("CARGO_TARGET_DIR", self.target.path())
            .output()
            .unwrap()
    }

    /// A semantic type mismatch must fail in the generated identity obligation,
    /// not merely because an unrelated fixture name or trait failed to compile.
    /// Returns those diagnostics for cases that also constrain the supplying path.
    fn rejected(&self, label: &str, declaration: &str) -> Output {
        let output = self.cargo("check");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{label}: stale binding compiled");
        assert!(
            stderr.contains("E0080") && stderr.contains("IDL binding mismatch") && stderr.contains(declaration),
            "{label}: {stderr}"
        );
        output
    }
}

/// Resolves exact source revisions once; generation must consume their completed
/// declaration signatures rather than recalculate identities from Rust syntax.
fn graph(values: &str, service: Option<&str>) -> ResolvedModules {
    let mut modules = vec![crate::parse_module(Path::new("proof/value.ncidl"), values).unwrap()];
    if let Some(service) = service {
        modules.push(crate::parse_module(Path::new("proof/service.ncidl"), service).unwrap());
    }
    crate::resolve_modules(modules).unwrap()
}

/// Matching module constants do not establish the identity of an explicit type
/// reexport. Run the rejected revision alongside a valid graph with identical
/// package names, so a shared target cannot supply the other fixture's metadata.
#[test]
fn imported_declaration_identity_rejects_stale_and_nominal_facades() {
    let fixture = Fixture::new("binding-admission-host", OLD_VALUES, CURRENT_VALUES);
    let stale = Fixture::new("binding-admission-host", OLD_VALUES, CURRENT_VALUES);
    let stale_target = stale.target.path().to_owned();
    assert_ne!(fixture.target.path(), stale_target);
    if let Some(root) = std::env::var_os("CARGO_TARGET_DIR") {
        let root = std::path::absolute(root).unwrap();
        assert_eq!(fixture.target.path().parent(), Some(root.as_path()));
        assert_eq!(stale_target.parent(), Some(root.as_path()));
    } else {
        assert_eq!(stale_target, stale.consumer.directory.path().join("target"));
    }
    stale.implementation(CURRENT_VALUES, SERVICE, "binding_helper::selected", "");
    stale.select("pub use super::old::Value;");
    fixture.implementation(CURRENT_VALUES, SERVICE, "binding_helper::selected", "");
    fixture.select("pub use super::current::Other as Value;");
    fixture.rejected("current module, wrong nominal Value", "proof.value.Value");
    fixture.select("");
    fixture.implementation(
        CURRENT_VALUES,
        SERVICE,
        "binding_helper::selected",
        r#"
        #[neocogi_com_sdk::com_object(service::Service)] struct Counter;
        impl service::Service for Counter {
            fn increment(&self, value: binding_helper::selected::Value)
                -> binding_helper::selected::Value {
                binding_helper::selected::Value { height: value.height, width: value.width + 1 }
            }
        }
        pub fn root() -> neocogi_com_sdk::ComArc<neocogi_com_sdk::IUnknown> { ::neocogi_com_sdk::ComArc::<::neocogi_com_sdk::IUnknown>::new(Counter) }
    "#,
    );
    fixture.host(CURRENT_VALUES);
    std::thread::scope(|scope| {
        scope.spawn(|| stale.rejected("current module, old Value", "proof.value.Value"));
        for export in ["", "pub use super::old::{MODULE_ID, ABI_FINGERPRINT};"] {
            fixture.select(export);
            let output = fixture.cargo("test");
            assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
            assert!(String::from_utf8_lossy(&output.stdout).contains("test real_call ... ok"));
        }
    });
    assert!(stale_target.is_dir());
    drop(stale);
    assert!(!stale_target.exists());
    assert!(fixture.target.path().is_dir());
}

/// Specialization preserves the imported Option declaration's two wire uses.
#[test]
fn imported_generic_options_keep_value_and_borrow_slots_distinct() {
    let value = r#"
        extern neocogi.lang;
        use neocogi.lang::ComOption;
        interface Item { fn value(&self) -> u32; }
        interface Probe<T, L> {
            fn inspect(&self, value: ComOption<T>, item: ComOption<L>) -> u32;
        }
    "#;
    let service = r#"
        extern proof.value;
        enum ComOption<T> { Shadow(T) }
        interface Service: proof::value::Probe<u32, &proof::value::Item> {}
    "#;
    let graph = graph(value, Some(service));
    let module = graph.module("proof.service").unwrap();
    let closed = |name| {
        &module
            .declarations()
            .iter()
            .find(|definition| {
                definition
                    .specialization
                    .as_ref()
                    .is_some_and(|instance| instance.template.segments.last().is_some_and(|segment| segment == name))
            })
            .unwrap()
            .name
    };
    let probe = closed("Probe");
    let crate::DeclarationKind::Interface(contract) = &module.declaration_model(probe).unwrap().kind else {
        panic!("probe interface")
    };
    let crate::IdlType::Named(option) = &contract.methods[0].parameters[0].ty else {
        panic!("copied enum")
    };
    let option = &option.segments[0];
    let fixture = Fixture::new("binding-generic-option", value, value);
    fixture.select("");
    fixture.implementation(
        value,
        service,
        "binding_helper::selected",
        &format!(
            r#"
        use neocogi_com_sdk::{{ComArc, ComOption, ComRef, IUnknown, NcStatus}};
        use binding_helper::selected::ItemAbi;
        #[neocogi_com_sdk::com_object(service::Service)] struct Receiver;
        impl service::Service for Receiver {{}}
        impl service::{probe} for Receiver {{
            fn inspect(&self, value: service::{option}, item: ComOption<ComRef<'_, ItemAbi>>) -> u32 {{
                let value = match value {{ service::{option}::Some(v) => v, service::{option}::None => 0 }};
                value + Option::<ComRef<'_, ItemAbi>>::from(item).map(|item| item.value()).unwrap_or(0)
            }}
        }}
        pub fn root() -> ComArc<IUnknown> {{ ComArc::new(Receiver) }}
    "#
        ),
    );

    // The caller uses another generated interface family with the same declaration identity.
    let mut paths = RustModulePaths::default();
    paths.insert("proof.value", "binding_admission_host::value").unwrap();
    fixture.write("src/value.rs", &generate_rust_with_paths(&graph, "proof.value", &paths).unwrap());
    fixture.write("src/service.rs", &generate_rust_with_paths(&graph, "proof.service", &paths).unwrap());
    fixture.write(
        "src/lib.rs",
        &format!(
            r#"
        extern crate self as binding_admission_host;
        pub mod value; pub mod service;
        #[test] fn real_call() {{
            use neocogi_com_sdk::{{ComInterface, ComArc, ComOption, NcStatus}};
            #[neocogi_com_sdk::com_object(value::Item)] struct Item;
            impl value::Item for Item {{
                fn value(&self) -> u32 {{ 37 }}
            }}
            let service = binding_implementation::root().query::<service::ServiceAbi>().unwrap();
            let item = ComArc::<value::ItemAbi>::new(Item);
            assert_eq!(service.inspect(ComOption::Some(5), ComOption::Some(item.as_com_ref())), 42);
            assert_eq!(service.inspect(ComOption::None, ComOption::None), 0);
            let service_type = service::{probe}Abi::IDL_INTERFACE;
            let parameters = service_type.methods[0].parameters;
            assert_eq!(parameters.len(), 2);
            assert!(matches!(parameters[0].ty, neocogi_com_sdk::idl_metadata::MethodType::Value(_)));
            let neocogi_com_sdk::idl_metadata::MethodType::TaggedBorrow(neocogi_com_sdk::idl_metadata::ValueType::Named(reference)) =
                parameters[1].ty else {{ panic!("tagged borrow enum metadata") }};
            let ty = service_type.value(reference.id).unwrap();
            assert_eq!(ty.abi_signature, reference.abi_signature);
            let neocogi_com_sdk::idl_metadata::TypeShape::Enum(variants) = ty.shape else {{ panic!("enum") }};
            let [field] = variants[1].fields else {{ panic!("borrow case") }};
            let neocogi_com_sdk::idl_metadata::ValueType::BorrowedObject {{ interface, mutable: false }} = field.ty else {{ panic!("shared borrow") }};
            assert_eq!(interface.iid, value::ItemAbi::INTERFACE_ID.iid);
        }}
    "#
        ),
    );
    let result = fixture.cargo("test");
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    assert!(String::from_utf8_lossy(&result.stdout).contains("test real_call ... ok"));
}

/// Whole and partial substitutions preserve borrowed results through imported
/// bases. The mixed enum's specialization is reached only through a handle.
#[test]
fn complete_method_results_keep_borrowed_aliases_and_real_calls() {
    let value = r#"
        interface Item { fn number(&self) -> u32; }
        enum Choice { Read(&Item), Own(ComArc<Item>) }
        interface Source<T> {
            fn get(&self, mode: u32) -> T;
            #[scoped] fn visit(&self, mode: u32) -> T;
        }
        interface Parent<T>: Source<T> {}
        interface Partial<T> {
            fn get(&self, mode: u32) -> ComResult<T, Status>;
            #[scoped] fn visit(&self, mode: u32) -> ComResult<T, Status>;
        }
        interface Mixed<T> { fn pick(&self, own: bool) -> T; }
    "#;
    let common = r#"
        extern proof.value;
        use proof.value::Item;
        use proof.value::Choice;
        interface Direct {
            fn get(&self, mode: u32) -> ComResult<ComOption<&Item>, Status>;
            #[scoped] fn visit(&self, mode: u32) -> ComResult<ComOption<&Item>, Status>;
        }
        struct Handle { source: ComArc<proof::value::Mixed<ComResult<Choice, Status>>> }
    "#;
    let partial = "interface Half: proof::value::Partial<ComOption<&Item>> {}";
    let whole = "interface Closed: proof::value::Parent<ComResult<ComOption<&Item>, Status>> {}";
    let resolved = graph(value, Some(&format!("{common} {partial} {whole}")));
    let reversed = graph(value, Some(&format!("{common} {whole} {partial}")));
    let module = resolved.module("proof.service").unwrap();
    assert_eq!(
        module.declaration_identities(),
        reversed.module("proof.service").unwrap().declaration_identities()
    );
    let mut paths = RustModulePaths::default();
    paths.insert("proof.value", "result_consumer::value").unwrap();
    paths.insert("proof.service", "result_consumer::service").unwrap();
    let mut calls = r#"
        extern crate self as result_consumer;
        pub mod value;
        pub mod service;
        use neocogi_com_sdk::{com_object, ComArc, ComOption, ComRef, ComResult, NcStatus, NC_E_BUSY};

        #[com_object(value::Item)] struct Number;
        impl value::Item for Number { fn number(&self) -> u32 { 37 } }
        type Reply<'a> = ComResult<ComOption<ComRef<'a, value::ItemAbi>>, NcStatus>;
        #[com_object(interfaces(service::Closed, service::Direct, service::Half, service::$Mixed), persist = false)]
        struct Provider(ComArc<value::ItemAbi>);
        impl Provider {
            fn reply(&self, mode: u32) -> Reply<'_> {
                match mode {
                    0 => ComResult::Ok(ComOption::None),
                    1 => ComResult::Ok(ComOption::Some(self.0.as_com_ref())),
                    _ => ComResult::Err(NC_E_BUSY),
                }
            }
        }
        impl service::Half for Provider {}
        impl service::Closed for Provider {}
        impl service::$Parent for Provider {}
        macro_rules! provide {
            ($contract:path) => {
                impl $contract for Provider {
                    fn get(&self, mode: u32) -> Reply<'_> { self.reply(mode) }
                    fn visit<R>(&self, mode: u32, callback: impl for<'a> FnOnce(Reply<'a>) -> R) -> R {
                        callback(self.reply(mode))
                    }
                }
            }
        }
        provide!(service::Direct);
        provide!(service::$Partial);
        provide!(service::$Source);
        impl service::$Mixed for Provider {
            fn pick(&self, own: bool) -> ComResult<value::Choice<'_>, NcStatus> {
                ComResult::Ok(if own { value::Choice::Own(self.0.clone()) } else { value::Choice::Read(self.0.as_com_ref()) })
            }
        }
        #[test] fn real_calls() {
            use neocogi_com_sdk::idl_metadata::{MethodType, TypeShape, ValueType};
            let root = ComArc::<service::ClosedAbi>::new(Provider(ComArc::new(Number)));
            macro_rules! call {
                ($marker:ident) => {{
                    let view = root.query::<service::$marker>().unwrap();
                    assert!(matches!(view.get(0), ComResult::Ok(ComOption::None)));
                    assert!(matches!(view.get(1), ComResult::Ok(ComOption::Some(item)) if item.number() == 37));
                    assert!(matches!(view.get(2), ComResult::Err(NC_E_BUSY)));
                    for (mode, expected) in [(0, ComResult::Ok(0)), (1, ComResult::Ok(37)), (2, ComResult::Err(NC_E_BUSY))] {
                        let actual = service::$marker::with_visit(view.as_com_ref(), mode, |result| {
                            assert_ne!(mode, 2);
                            match result { ComOption::Some(item) => item.number(), ComOption::None => 0 }
                        });
                        assert_eq!(actual, expected);
                    }
                }};
            }
            call!(DirectAbi);
            call!($PartialAbi);
            call!($SourceAbi);
            let handle = service::Handle { source: root.query().unwrap() };
            assert!(matches!(handle.source.pick(false), ComResult::Ok(value::Choice::Read(item)) if item.number() == 37));
            assert!(matches!(handle.source.pick(true), ComResult::Ok(value::Choice::Own(item)) if item.number() == 37));
            let interface = service::ClosedAbi::IDL_INTERFACE;
            let [get, visit] = interface.methods else { panic!("two inherited methods") };
            assert!(get.fallible && visit.fallible);
            let MethodType::TaggedBorrowResult(ValueType::Named(payload)) = get.returns else { panic!("option") };
            assert!(matches!(visit.returns, MethodType::ScopedTaggedBorrow(ValueType::Named(v)) if v.id == payload.id));
            let outer = interface.values.iter().find(|v| v.qualified_name.contains("ComResultInstance")).unwrap();
            assert!(outer.inline_schema.is_none());
            assert!(interface.value(payload.id).unwrap().inline_schema.is_none());
            let TypeShape::Enum(cases) = outer.shape else { panic!("result") };
            assert!(matches!(cases[0].fields[0].ty, ValueType::Named(v) if v.id == payload.id && v.abi_signature == payload.abi_signature));
        }
    "#
    .to_owned();
    for name in ["Partial", "Parent", "Source", "Mixed"] {
        let closed = module
            .declarations()
            .iter()
            .find(|decl| {
                decl.specialization
                    .as_ref()
                    .is_some_and(|instance| instance.template.segments.last().unwrap() == name)
            })
            .unwrap();
        calls = calls.replace(&format!("${name}"), &closed.name);
    }
    let bindings = |name| generate_rust_with_paths(&resolved, name, &paths).unwrap();
    super::name_ownership_tests::run_consumers_with_files(
        Consumer::new("result-consumer"),
        [("closed method results".into(), calls)],
        &[("src/value.rs", &bindings("proof.value")), ("src/service.rs", &bindings("proof.service"))],
        &["real_calls"],
    );
}

/// A selected generated type must prove its Rust projection even when its
/// native value identity independently matches the resolved module.
#[test]
fn imported_declaration_checks_rust_proof_separately_from_native_signature() {
    let fixture = Fixture::new("binding-rust-proof", CURRENT_VALUES, CURRENT_VALUES);
    let helper = fixture.consumer.directory.path().join("helper/src/old.rs");
    let old = fs::read_to_string(helper).unwrap();
    // Leave the real value, codec, native identity, and module constants intact.
    // Change only Value's hidden Rust proof in the selected fixture module.
    let proof = "impl Value {\n    #[doc(hidden)]\n    pub const __NC_RUST_BINDING: [::core::primitive::u8; 32] = [";
    let (before, generated_digest) = old.split_once(proof).unwrap();
    let (_, after) = generated_digest.split_once("];").unwrap();
    fixture.write("helper/src/old.rs", &format!("{before}{proof}0; 32];{after}"));
    fixture.implementation(CURRENT_VALUES, SERVICE, "binding_helper::selected", "");
    fixture.select("pub use super::old::Value;");
    fixture.rejected("same native signature, stale Rust projection", "proof.value.Value");
    fixture.select("");
    let result = fixture.cargo("check");
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
}

/// An exact signed IID and digest cannot authorize an inconsistent Rust mode.
#[test]
fn imported_declaration_requires_the_signed_threading_mode() {
    let base = "interface Base: builtins::Send + builtins::Sync { fn ready(&self); }";
    let service = "extern proof.value; use proof.value::Base; interface Service: Base + builtins::Send + builtins::Sync {}";
    let fixture = Fixture::new("binding-threading-proof", base, base);
    let old = fs::read_to_string(fixture.consumer.directory.path().join("helper/src/old.rs")).unwrap();
    // Change only the marker's threading mode. It keeps the generated IID,
    // signature and Rust binding witness for the Shared declaration.
    let shared_mode = "const THREADING: ::neocogi_com_sdk::NcAbiThreadingMode = ::neocogi_com_sdk::NcAbiThreadingMode::Shared;";
    assert_eq!(old.matches(shared_mode).count(), 1);
    fixture.write(
        "helper/src/old.rs",
        &old.replace(
            shared_mode,
            "const THREADING: ::neocogi_com_sdk::NcAbiThreadingMode = ::neocogi_com_sdk::NcAbiThreadingMode::SendOnly;",
        ),
    );
    fixture.implementation(base, service, "binding_helper::selected", "");
    fixture.select("pub use super::old::BaseAbi;");
    let output = fixture.rejected("same identity, mismatched signed threading capability", "proof.value.Base");
    let diagnostic = String::from_utf8_lossy(&output.stderr);
    assert!(diagnostic.contains("wrong signed threading capability"), "{diagnostic}");

    fixture.select("");
    let result = fixture.cargo("check");
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
}

/// Imported borrow slots check the marker's actual Rust traits against the declaration.
#[test]
fn imported_declaration_requires_exact_rust_auto_traits() {
    let base = r#"
        interface Local {}
        interface Transfer: builtins::Send + !builtins::Sync {}
        interface Read: !builtins::Send + builtins::Sync {}
        interface Shared: builtins::Send + builtins::Sync {}
    "#;
    let service = r#"
        extern proof.value;
        use proof.value::{Local, Transfer, Read, Shared};
        interface Service {
            fn inspect(&self, local_view: &Local, send_view: &Transfer, sync_view: &Read, shared_view: &Shared);
        }
    "#;
    let fixture = Fixture::new("binding-auto-trait-proof", base, base);
    let path = "helper/src/old.rs";
    let original = fs::read_to_string(fixture.consumer.directory.path().join(path)).unwrap();
    fixture.implementation(base, service, "binding_helper::selected", "");
    fixture.select("");
    let accepted = fixture.cargo("check");
    assert!(accepted.status.success(), "{}", String::from_utf8_lossy(&accepted.stderr));

    let bounds = |send, sync| {
        let send = if send { " + ::core::marker::Send" } else { "" };
        let sync = if sync { " + ::core::marker::Sync" } else { "" };
        format!("?Sized{send}{sync}")
    };
    let phantom = |send, sync| match (send, sync) {
        (false, false) => "*mut ()",
        (true, false) => "dyn ::core::marker::Send",
        (false, true) => "dyn ::core::marker::Sync",
        (true, true) => "dyn ::core::marker::Send + ::core::marker::Sync",
    };
    for (interface, send, sync) in [
        ("Local", false, false),
        ("Transfer", true, false),
        ("Read", false, true),
        ("Shared", true, true),
    ] {
        let marker = format!("pub struct {interface}Abi {{");
        let table = format!("pub struct {interface}VTable {{");
        let (before, remainder) = original.split_once(&marker).unwrap();
        let (definition, after) = remainder.split_once(&table).unwrap();
        let (before_phantom, phantom_definition) = definition.split_once("::core::marker::PhantomData<").unwrap();
        let (actual_traits, after_phantom) = phantom_definition.split_once('>').unwrap();
        assert_eq!(actual_traits.trim().trim_end_matches(','), phantom(send, sync));
        let old_support = bounds(send, sync);
        assert_eq!(after_phantom.matches(&old_support).count(), 1, "{definition}");
        fixture.select(&format!("pub use super::old::{interface}Abi;"));
        for (trait_name, required, actual_send, actual_sync) in [("Send", send, !send, sync), ("Sync", sync, send, !sync)] {
            // Keep the signed threading mode and both digests intact. The source
            // bound must still admit the substituted marker reflexively.
            let changed_traits = phantom(actual_send, actual_sync);
            let rest = after_phantom.replace(&old_support, &bounds(actual_send, actual_sync));
            let changed = format!("{before_phantom}::core::marker::PhantomData<{changed_traits}>{rest}");
            fixture.write(path, &format!("{before}{marker}{changed}{table}{after}"));
            let rejected = fixture.cargo("check");
            let diagnostic = String::from_utf8_lossy(&rejected.stderr);
            let (code, assertion) = if required {
                ("E0277", format!("__nc_idl_requires_{}", trait_name.to_ascii_lowercase()))
            } else {
                ("E0283", format!("__NcIdlRejects{trait_name}"))
            };
            assert!(
                !rejected.status.success() && diagnostic.contains(code) && diagnostic.contains(&assertion) && diagnostic.contains(&format!("{interface}Abi")),
                "{interface} {trait_name}: {diagnostic}"
            );
        }
    }
}

/// A leaf contract change invalidates transitive Rust declarations
/// exposed through a copied method boundary and a closed generic aggregate.
#[test]
fn leaf_contract_changes_reach_transitive_rust_imports() {
    let old = "interface Base { fn ready(&self, value: u32); }";
    let direct = "interface Base { fn ready(&self); }";
    let fixture = Fixture::new("binding-transitive-return-projection", old, direct);
    let carrier = "
        extern proof.value;
        use proof.value::Base;
        struct Bundle<T> { item: T }
        struct Ticket { item: Bundle<ComArc<Base>> }
        interface Bridge {
            fn forward(&self, source: &Base) -> ComArc<Base>;
            fn receive(&self, ticket: &Ticket);
        }
    ";
    let service = "
        extern proof.carrier;
        struct Parcel { ticket: proof::carrier::Ticket }
        interface Service {
            fn relay(&self, bridge: &proof::carrier::Bridge, parcel: &Parcel);
        }
    ";
    for (version, leaf) in [("old", old), ("current", direct)] {
        let modules = [("proof/value.ncidl", leaf), ("proof/carrier.ncidl", carrier), ("proof/service.ncidl", service)]
            .map(|(path, input)| crate::parse_module(Path::new(path), input).unwrap())
            .to_vec();
        let graph = crate::resolve_modules(modules).unwrap();
        let mut paths = RustModulePaths::default();
        paths.insert("proof.value", &format!("binding_helper::{version}")).unwrap();
        paths.insert("proof.carrier", "binding_helper::selected").unwrap();
        fixture.write(
            &format!("helper/src/{version}_carrier.rs"),
            &generate_rust_with_paths(&graph, "proof.carrier", &paths).unwrap(),
        );
        if version == "current" {
            fixture.write("implementation/src/lib.rs", &generate_rust_with_paths(&graph, "proof.service", &paths).unwrap());
        }
    }
    for (override_export, expected) in [
        ("pub use super::old_carrier::Ticket;", "proof.carrier.Ticket"),
        ("pub use super::old_carrier::BridgeAbi;", "proof.carrier.Bridge"),
        ("", ""),
    ] {
        fixture.write(
            "helper/src/lib.rs",
            &format!(
                "extern crate self as binding_helper;
                 pub mod old; pub mod current;
                 pub mod old_carrier; pub mod current_carrier;
                 pub mod selected {{ pub use super::current_carrier::*; {override_export} }}"
            ),
        );
        if expected.is_empty() {
            let result = fixture.cargo("check");
            assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
        } else {
            fixture.rejected("stale contract reached through a dependency", expected);
        }
    }
}

/// Independent bindings exercise scoped dispatch through live first-base borrows.
/// Unrelated or secondary projections, unborrowed sources and escaping borrows fail.
#[test]
fn scoped_marker_requires_a_live_first_base_borrow_and_a_callback() {
    let contract = "
        interface Borrow { fn value(&self) -> u32; fn get(&self) -> ComResult<&Borrow, Status>; }
        interface Base {
            #[scoped] fn tooltip(&self, visible: bool) -> ComResult<ComOption<&Borrow>, Status>;
            #[scoped] fn checked(&self, state: u32) -> ComResult<ComOption<&Borrow>, Status>;
            fn update(&self) -> ComResult<(), Status>;
        }
        interface Derived: Base { fn with_tooltip(&self) -> u32; }
        interface Unrelated {}
        interface Middle: Unrelated + Base {}
        interface Secondary: Middle {}
    ";
    let fixture = Fixture::new("binding-scoped-live-source", contract, contract);
    fixture.select("");
    fixture.implementation(
        contract,
        "interface Service {}",
        "binding_helper::selected",
        r#"
        use binding_helper::selected::*;
        pub use binding_helper::selected::{DerivedAbi, BorrowAbi};
        use neocogi_com_sdk::{com_object, ComArc, ComOption, ComRef, NcStatus, NC_E_BUSY, NC_E_CLOSED};
        use std::cell::RefCell;

        #[com_object(Borrow)] struct Tip(std::cell::Cell<u32>);
        impl Borrow for Tip {
            fn value(&self) -> u32 { self.0.get() }
            fn get(&self) -> neocogi_com_sdk::ComResult<ComRef<'_, BorrowAbi>, NcStatus> {
                // Each attempted borrow increments the counter before reporting contention.
                self.0.set(self.0.get() + 1);
                neocogi_com_sdk::ComResult::Err(NC_E_BUSY)
            }
        }
        #[com_object(Derived, persist = false)] pub struct Probe(std::rc::Rc<RefCell<ComArc<BorrowAbi>>>);
        impl Base for Probe {
            fn tooltip<R>(&self, visible: bool, callback: impl for<'a> FnOnce(neocogi_com_sdk::ComResult<ComOption<ComRef<'a, BorrowAbi>>, NcStatus>) -> R) -> R {
                match self.0.try_borrow() {
                    Ok(tip) => callback(neocogi_com_sdk::ComResult::Ok(visible.then(|| tip.as_com_ref()).into())),
                    Err(_) => callback(neocogi_com_sdk::ComResult::Err(NC_E_BUSY)),
                }
            }
            fn checked<R>(&self, state: u32, callback: impl for<'a> FnOnce(neocogi_com_sdk::ComResult<ComOption<ComRef<'a, BorrowAbi>>, NcStatus>) -> R) -> R {
                if state == 2 { return callback(neocogi_com_sdk::ComResult::Err(NC_E_CLOSED)); }
                match self.0.try_borrow() {
                    Ok(tip) => callback(neocogi_com_sdk::ComResult::Ok((state == 1).then(|| tip.as_com_ref()).into())),
                    Err(_) => callback(neocogi_com_sdk::ComResult::Err(NC_E_BUSY)),
                }
            }
            fn update(&self) -> neocogi_com_sdk::ComResult<(), NcStatus> {
                neocogi_com_sdk::ComResult::from_fn(|| {
                    let _tip = self.0.try_borrow_mut().map_err(|_| NC_E_BUSY)?;
                    Ok(())
                })
            }
        }
        impl Derived for Probe {
            fn with_tooltip(&self) -> u32 { 47 }
        }
        pub fn local() -> (ComArc<DerivedAbi>, std::rc::Rc<RefCell<ComArc<BorrowAbi>>>) {
            let tip = std::rc::Rc::new(RefCell::new(::neocogi_com_sdk::ComArc::new(Tip(23.into()))));
            (::neocogi_com_sdk::ComArc::new(Probe(tip.clone())), tip)
        }
        pub fn with_writer<R>(tip: &RefCell<ComArc<BorrowAbi>>, run: impl FnOnce() -> R) -> R {
            let _tip = tip.borrow_mut();
            run()
        }
        "#,
    );
    fixture.write("src/value.rs", &crate::generate_rust(&graph(contract, None), "proof.value").unwrap());
    fixture.write(
        "src/lib.rs",
        r#"
        mod value;
        use value::{BaseAbi, DerivedAbi};
        use neocogi_com_sdk::{NC_E_BUSY, NC_E_CLOSED};

        #[test] fn scoped_calls() {
            let (implementation, tip) = binding_implementation::local();
            let derived = implementation.query::<DerivedAbi>().unwrap();
            let base = derived.query::<BaseAbi>().unwrap();
            let writer = derived.clone();
            assert_eq!(BaseAbi::with_tooltip(base.as_com_ref(), true, |tip| Option::<neocogi_com_sdk::ComRef<'_, value::BorrowAbi>>::from(tip).unwrap().value()), neocogi_com_sdk::ComResult::Ok(23));

            let source = derived.as_com_ref();

            assert_eq!(BaseAbi::with_tooltip(source, true, |tip| {
                assert_eq!(source.with_tooltip(), 47);
                assert_eq!(writer.update(), neocogi_com_sdk::ComResult::Err(NC_E_BUSY));
                Option::<neocogi_com_sdk::ComRef<'_, value::BorrowAbi>>::from(tip).unwrap().value()
            }), neocogi_com_sdk::ComResult::Ok(23));
            assert_eq!(writer.update(), neocogi_com_sdk::ComResult::Ok(()));
            assert_eq!(BaseAbi::with_tooltip(source, false, |tip| assert!(matches!(tip, neocogi_com_sdk::ComOption::None))), neocogi_com_sdk::ComResult::Ok(()));
            assert_eq!(BaseAbi::with_checked(source, 0, |tip| assert!(matches!(tip, neocogi_com_sdk::ComOption::None))), neocogi_com_sdk::ComResult::Ok(()));
            assert_eq!(BaseAbi::with_checked(source, 1, |tip| Option::<neocogi_com_sdk::ComRef<'_, value::BorrowAbi>>::from(tip).unwrap().value()), neocogi_com_sdk::ComResult::Ok(23));
            assert_eq!(BaseAbi::with_checked(source, 2, |_| panic!("unexpected failed delivery")), neocogi_com_sdk::ComResult::Err::<(), _>(NC_E_CLOSED));

            binding_implementation::with_writer(&tip, || {
                assert_eq!(BaseAbi::with_tooltip(source, true, |_| panic!("busy delivery")), neocogi_com_sdk::ComResult::Err::<(), _>(NC_E_BUSY));
                assert_eq!(BaseAbi::with_checked(source, 1, |_| panic!("busy checked delivery")), neocogi_com_sdk::ComResult::Err::<(), _>(NC_E_BUSY));
            });
        }

        #[test] fn independent_getters_return_the_same_checked_status() {
            // Both Rust bindings call get through the exact pair borrowed from the implementation.
            use neocogi_com_sdk::ComInterface;
            assert_eq!(value::BorrowAbi::INTERFACE_ID, binding_implementation::BorrowAbi::INTERFACE_ID);
            let (implementation, tip) = binding_implementation::local();
            let source = implementation.query::<BaseAbi>().unwrap();
            let receipt = BaseAbi::with_tooltip(source.as_com_ref(), true, |direct| {
                let direct = Option::<neocogi_com_sdk::ComRef<'_, value::BorrowAbi>>::from(direct).unwrap();
                let checked = tip.borrow();
                assert_eq!(direct.as_raw(), checked.as_raw().cast::<value::BorrowAbi>());
                assert!(matches!(checked.get(), neocogi_com_sdk::ComResult::Err(NC_E_BUSY)));
                assert!(matches!(direct.get(), neocogi_com_sdk::ComResult::Err(NC_E_BUSY)));
                assert_eq!(direct.value(), 25);
                73
            });
            assert_eq!(receipt, neocogi_com_sdk::ComResult::Ok(73));
        }
        "#,
    );
    let result = fixture.cargo("test");
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    let executed = String::from_utf8_lossy(&result.stdout);
    assert!(
        executed.contains("scoped_calls ... ok") && executed.contains("independent_getters_return_the_same_checked_status ... ok"),
        "{executed}"
    );
    let imports = "
        mod value;
        use value::{BaseAbi, BorrowAbi, UnrelatedAbi, SecondaryAbi};
        use neocogi_com_sdk::{ComRef, ComArc};
    ";
    for (declaration, error) in [
        (
            "pub fn reject(source: ComRef<'_, SecondaryAbi>) { BaseAbi::with_tooltip(source, true, |_| ()); }",
            "__NcScopedPrefix",
        ),
        (
            "pub fn reject(source: ComRef<'_, UnrelatedAbi>) { BaseAbi::with_tooltip(source, true, |_| ()); }",
            "__NcScopedPrefix",
        ),
        (
            "pub fn reject(source: ComRef<'_, binding_implementation::DerivedAbi>) { BaseAbi::with_tooltip(source, true, |_| ()); }",
            "E0271",
        ),
        (
            "pub fn reject(source: ComArc<BaseAbi>) { BaseAbi::with_tooltip(source, true, |_| ()); }",
            "E0308",
        ),
        (
            "pub fn escape(source: ComRef<'_, BaseAbi>) -> neocogi_com_sdk::ComResult<neocogi_com_sdk::ComOption<ComRef<'static, BorrowAbi>>, neocogi_com_sdk::NcStatus> {
             BaseAbi::with_tooltip(source, true, |borrow| borrow)
         }",
            "lifetime may not live long enough",
        ),
    ] {
        fixture.write("src/lib.rs", &format!("{imports}{declaration}"));
        let result = fixture.cargo("check");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(!result.status.success() && stderr.contains(error), "{stderr}");
    }
}

/// Obligations follow actual emission for imports even without calls, qualified
/// references without use, nested fields, borrowed values and both buffer directions.
#[test]
fn imported_declaration_checks_cover_each_lowering_route() {
    let fixture = Fixture::new("binding-route-proof", OLD_VALUES, CURRENT_VALUES);
    fixture.select("pub use super::old::Value;");
    for (label, service) in [
        ("unused emitted import", "use proof.value::Value; interface Service {}"),
        (
            "fully qualified",
            "interface Service { fn value(&self, value: proof::value::Value) -> proof::value::Value; }",
        ),
        ("nested array field", "use proof.value::Value; struct Nested { values: [Value; 2] }"),
        (
            "borrowed value",
            "use proof.value::Value; interface Service { fn value(&self, value: &Value); }",
        ),
        ("read buffer", "use proof.value::Value; interface Service { fn value(&self, value: &[Value]); }"),
        (
            "output buffer",
            "use proof.value::Value; interface Service { fn value(&self, value: &mut [Value]); }",
        ),
    ] {
        fixture.implementation(CURRENT_VALUES, &format!("extern proof.value; {service}"), "binding_helper::r#mod::r#type", "");
        fixture.rejected(label, "proof.value.Value");
    }
}

/// Interface root arguments, results and physical inheritance all certify the
/// selected Abi marker. Forwarding the full imported family must not replace
/// that proof with the identity of an independently named sibling alias.
#[test]
fn imported_interface_identity_rejects_stale_markers() {
    let fixture = Fixture::new("binding-interface-proof", OLD_BASE, CURRENT_BASE);
    fixture.select("pub use super::old::{Base, BaseAbi, BaseVTable, BaseVtblFor, BaseWrapper};");
    for (label, source) in [
        ("base", "use proof.value::Base; interface Service: Base {}"),
        ("borrowed", "interface Service { fn value(&self, value: &proof::value::Base); }"),
        ("strong result", "interface Service { fn value(&self) -> ComArc<proof::value::Base>; }"),
        ("weak result", "interface Service { fn value(&self) -> ComWeak<proof::value::Base>; }"),
        (
            "exclusive transfer",
            "interface Service { fn value(&self, value: ComBox<proof::value::Base>) -> ComBox<proof::value::Base>; }",
        ),
        ("receiver-bound result", "interface Service { fn value(&self) -> &proof::value::Base; }"),
    ] {
        fixture.implementation(CURRENT_BASE, &format!("extern proof.value; {source}"), "binding_helper::selected", "");
        fixture.rejected(label, "proof.value.Base");
    }
}

/// Scalar, owning and payload codecs all use the selected type's identity, not
/// only copied record layout. These are separate generated consumers so one
/// rejected scalar cannot conceal a missing obligation for another value family.
#[test]
fn imported_value_families_all_require_their_own_identity() {
    for (label, old, current) in [
        ("scalar", "enum Value: u8 { Ready = 1 }", "enum Value: u8 { Ready = 2 }"),
        ("flags", "bitenum Value: u8 { READY = 1 }", "bitenum Value: u8 { READY = 2 }"),
        (
            "owned",
            "struct Value { width: String, height: String }",
            "struct Value { height: String, width: String }",
        ),
        (
            "payload",
            "enum Value: u8 { Pair { width: u32, height: u32 }, Empty }",
            "enum Value: u8 { Pair { height: u32, width: u32 }, Empty }",
        ),
    ] {
        let fixture = Fixture::new(&format!("binding-{label}-proof"), old, current);
        fixture.select("pub use super::old::Value;");
        fixture.implementation(
            current,
            "extern proof.value; use proof.value::Value; interface Service { fn value(&self, value: &Value); }",
            "binding_helper::selected",
            "",
        );
        fixture.rejected(label, "proof.value.Value");
    }
}

/// Imported open templates are semantic inputs, not phantom Rust declarations.
/// Their local closed projections still select/check actual external free types.
#[test]
fn closed_specializations_check_free_types_without_requiring_open_rust_types() {
    let template = " struct Envelope<T> { supplied: T, free: Value }";
    let old = format!("{OLD_VALUES}{template}");
    let current = format!("{CURRENT_VALUES}{template}");
    let service = "extern proof.value; use proof.value::Envelope; interface Service { fn value(&self, value: Envelope<u32>) -> Envelope<u32>; }";
    let fixture = Fixture::new("binding-specialization-proof", &old, &current);
    fixture.implementation(&current, service, "binding_helper::selected", "");
    fixture.select("pub use super::old::Value;");
    fixture.rejected("closed template free type", "proof.value.Value");
    fixture.select("");
    let output = fixture.cargo("check");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

/// Checking BaseAbi alone is insufficient if a facade's unrelated BaseWrapper or
/// BaseVTable name still controls inherited unsafe casts/physical prefixes.
/// Both normal and printed object expansion must use the checked associations.
#[test]
fn inherited_calls_use_checked_marker_associations_instead_of_stale_names() {
    let old = OLD_BASE.replace("fn width", "fn set(&mut self, value: u32); fn width");
    let current = CURRENT_BASE.replace("fn width", "fn set(&mut self, value: u32); fn width");
    let fixture = Fixture::new("binding-wrapper-proof", &old, &current);
    let manifest = fixture.consumer.directory.path().join("Cargo.toml");
    let mut source = fs::read_to_string(&manifest).unwrap();
    source.push_str("binding-helper={path='helper'}\n");
    fs::write(manifest, source).unwrap();
    let service = "extern proof.value; use proof.value::Base; interface Service: Base {}";
    let graph = graph(&current, Some(service));
    let mut paths = RustModulePaths::default();
    paths.insert("proof.value", "binding_helper::selected").unwrap();
    fixture.write("src/service.rs", &generate_rust_with_paths(&graph, "proof.service", &paths).unwrap());
    fixture.write(
        "src/lib.rs",
        r#"
        pub mod service;
        #[test] fn inherited_and_queried_calls_agree() {
            use binding_helper::selected::BaseAbi;
            use neocogi_com_sdk::{ComBox, IUnknown};
            use service::ServiceAbi;

            let mut root = binding_implementation::root();
            let dimensions = |root: &ComBox<IUnknown>| {
                let derived = root.query_ref::<ServiceAbi>().unwrap();
                let base = root.query_ref::<BaseAbi>().unwrap();
                ((derived.height(), derived.width()), (base.height(), base.width()))
            };
            assert_eq!(dimensions(&root), ((3, 4), (3, 4)));
            root.query_mut::<ServiceAbi>().unwrap().set(19);
            assert_eq!(dimensions(&root), ((19, 4), (19, 4)));
            root.query_mut::<BaseAbi>().unwrap().set(23);
            assert_eq!(dimensions(&root), ((23, 4), (23, 4)));
            let base_pair = root.query_ref::<BaseAbi>().unwrap().as_raw();
            let base: ComBox<BaseAbi> = root.query::<ServiceAbi>().unwrap().upcast();
            assert_eq!(base.as_raw(), base_pair);
            assert_eq!((base.height(), base.width()), (23, 4));
        }
    "#,
    );
    for printed in [false, true] {
        let object = if printed {
            let expanded = crate::codegen::expand_com_object(
                syn::parse_quote!(service::Service, ownership = exclusive),
                syn::parse_quote!(
                    struct Counter {
                        height: u32,
                    }
                ),
            );
            prettyplease::unparse(&syn::parse2(expanded).unwrap())
        } else {
            "#[neocogi_com_sdk::com_object(service::Service, ownership = exclusive)] struct Counter { height: u32 }".to_owned()
        };
        fixture.implementation(
            &current,
            service,
            "binding_helper::selected",
            &format!(
                r#"
            {object}
            impl binding_helper::selected::Base for Counter {{
                fn height(&self) -> u32 {{ self.height }}
                fn set(&mut self, value: u32) {{ self.height = value; }}
                fn width(&self) -> u32 {{ 4 }}
            }}
            impl service::Service for Counter {{}}
            pub fn root() -> neocogi_com_sdk::ComBox<neocogi_com_sdk::IUnknown> {{ neocogi_com_sdk::ComBox::new(Counter {{ height: 3 }}) }}
        "#
            ),
        );
        for export in [
            "pub use super::old::BaseWrapper;",
            "pub use super::old::BaseVTable;",
            "pub use super::old::{BaseWrapper, BaseVTable};",
        ] {
            fixture.select(export);
            let output = fixture.cargo("test");
            assert!(
                output.status.success(),
                "printed={printed}, {export}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(String::from_utf8_lossy(&output.stdout).contains("test inherited_and_queried_calls_agree ... ok"));
        }
    }
    // A stale constructor cannot supply the current marker's physical table.
    // The generic implementation body must reject its incompatible type/trait bounds.
    fixture.select("pub use super::old::{BaseVTable, BaseVtblFor};");
    let output = fixture.cargo("check");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(stderr.contains("E0308") || stderr.contains("E0599") || stderr.contains("E0277"), "{stderr}");

    // Keep the selected native contract and simulate a stale generated Rust
    // wrapper missing its ancestry proof.
    fixture.select("");
    let generated = fs::read_to_string(fixture.consumer.directory.path().join("helper/src/current.rs")).unwrap();
    let mut generated = syn::parse_file(&generated).unwrap();
    let mut removed = 0;
    for item in &mut generated.items {
        if let syn::Item::Impl(implementation) = item {
            implementation.items.retain(|item| {
                let stale = matches!(item, syn::ImplItem::Const(member) if member.ident == "__NC_INTERFACE_CHAIN");
                removed += usize::from(stale);
                !stale
            });
        }
    }
    assert_eq!(removed, 1);
    fixture.write("helper/src/current.rs", &prettyplease::unparse(&generated));
    let output = fixture.cargo("check");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success() && stderr.contains("E0046") && stderr.contains("__NC_INTERFACE_CHAIN"),
        "{stderr}"
    );
}

/// Both source integrations must reject the same compiled facade mismatch.
/// The helper is an ordinary Rust library that optionally publishes its source
/// graph; no standalone production contract package is introduced by the test.
#[test]
fn shared_and_packaged_sources_certify_actual_imports_before_real_calls() {
    let fixture = Fixture::new("binding-admission-host", OLD_VALUES, CURRENT_VALUES);
    fixture.source_packages(CURRENT_VALUES, SERVICE);
    fixture.write(
        "implementation/src/lib.rs",
        r#"
        extern crate self as binding_implementation;
        pub mod service { include!(env!("SERVICE_BINDINGS")); }
        #[neocogi_com_sdk::com_object(service::Service)] struct Counter;
        impl service::Service for Counter {
            fn increment(&self, value: binding_helper::selected::Value)
                -> binding_helper::selected::Value {
                binding_helper::selected::Value { height: value.height, width: value.width + 1 }
            }
        }
        pub fn root() -> neocogi_com_sdk::ComArc<neocogi_com_sdk::IUnknown> { ::neocogi_com_sdk::ComArc::<::neocogi_com_sdk::IUnknown>::new(Counter) }
    "#,
    );
    fixture.host(CURRENT_VALUES);
    for (label, selection) in [
        (
            "shared",
            r#"neocogi_idl::cargo::SharedSources::new("../schemas")
            .module("proof.service", "binding_implementation::service")
            .import("proof.value", "binding_helper::selected").build().unwrap().remove(0)"#,
        ),
        (
            "packaged",
            r#"neocogi_idl::cargo::Module::new("../schemas", "proof/service.ncidl")
            .rust_path("binding_implementation::service").build().unwrap()"#,
        ),
    ] {
        fixture.write(
            "implementation/build.rs",
            &format!(
                r#"
            fn main() {{
                let output = {selection};
                println!("cargo::rustc-env=SERVICE_BINDINGS={{}}", output.include.display());
            }}
        "#
            ),
        );
        fixture.select("pub use super::old::Value;");
        fixture.rejected(label, "proof.value.Value");
        fixture.select("");
        let output = fixture.cargo("test");
        assert!(output.status.success(), "{label}: {}", String::from_utf8_lossy(&output.stderr));
        assert!(String::from_utf8_lossy(&output.stdout).contains("test real_call ... ok"));
    }
}

/// A closed template must check its free value through the actual immediate
/// implementation's UUID route, even when the consumer cannot name the leaf crate.
/// The host generates its own coherent types and executes the inherited call.
#[test]
fn transitive_template_free_types_require_the_selected_leaf_identity() {
    let fixture = Fixture::new("binding-transitive-host", OLD_VALUES, CURRENT_VALUES);
    let root = fixture.consumer.directory.path();
    fs::create_dir_all(root.join("schemas/proof")).unwrap();
    fs::create_dir_all(root.join("bridge/src")).unwrap();
    let bridge = "extern proof.value; interface Forward<T> { fn increment(&self, value: proof::value::Value, amount: T) -> proof::value::Value; }";
    let service = "extern proof.bridge; interface Service: proof::bridge::Forward<u32> {}";
    let graph = crate::resolve_modules(vec![
        crate::parse_module(Path::new("proof/value.ncidl"), CURRENT_VALUES).unwrap(),
        crate::parse_module(Path::new("proof/bridge.ncidl"), bridge).unwrap(),
        crate::parse_module(Path::new("proof/service.ncidl"), service).unwrap(),
    ])
    .unwrap();
    let forward = &graph
        .module("proof.service")
        .unwrap()
        .declarations()
        .iter()
        .find(|value| value.specialization.is_some())
        .unwrap()
        .name;
    let idl = Path::new(env!("CARGO_MANIFEST_DIR"));
    for (package, module, source, dependency) in [
        ("helper", "proof.value", CURRENT_VALUES, ""),
        ("bridge", "proof.bridge", bridge, "binding-helper={path='../helper'}\n"),
        ("implementation", "proof.service", service, "binding-bridge={path='../bridge'}\n"),
    ] {
        fixture.write(&format!("schemas/{}.ncidl", module.replace('.', "/")), source);
        fixture.write(&format!("{package}/Cargo.toml"), &format!(
            "[package]\nname='binding-{package}'\nversion='0.0.0'\nedition='2024'\nlinks={:?}\n[dependencies]\nneocogi-com-sdk={{path={:?}}}\n{dependency}[build-dependencies]\nneocogi-idl={{path={idl:?}}}\n",
            crate::cargo::contract_links_name(module), fixture.consumer.facade
        ));
        let rust_path = match package {
            "helper" => "binding_helper::selected",
            "bridge" => "binding_bridge::bindings",
            _ => "binding_implementation::service",
        };
        fixture.write(
            &format!("{package}/build.rs"),
            &format!(
                r#"fn main() {{
                    let output = neocogi_idl::cargo::Module::new("../schemas", {:?})
                        .rust_path({rust_path:?}).build().unwrap();
                    println!("cargo::rustc-env=BINDINGS={{}}", output.include.display());
                }}"#,
                format!("{}.ncidl", module.replace('.', "/"))
            ),
        );
    }
    fixture.write(
        "bridge/src/lib.rs",
        r#"
        extern crate self as binding_bridge;
        pub mod bindings { include!(env!("BINDINGS")); }
        pub use binding_helper::selected::Value;
    "#,
    );
    fixture.write(
        "implementation/src/lib.rs",
        &format!(
            r#"
        extern crate self as binding_implementation;
        pub mod service {{ include!(env!("BINDINGS")); }}
        #[neocogi_com_sdk::com_object(service::Service)] struct Counter;
        impl service::{forward} for Counter {{
            fn increment(&self, value: binding_bridge::Value, amount: u32)
                -> binding_bridge::Value {{
                binding_bridge::Value {{ height: value.height, width: value.width + amount }}
            }}
        }}
        impl service::Service for Counter {{}}
        pub fn root() -> neocogi_com_sdk::ComArc<neocogi_com_sdk::IUnknown> {{ ::neocogi_com_sdk::ComArc::<::neocogi_com_sdk::IUnknown>::new(Counter) }}
        "#
        ),
    );
    let mut paths = RustModulePaths::default();
    paths.insert("proof.value", "binding_transitive_host::value").unwrap();
    fixture.write("src/value.rs", &generate_rust_with_paths(&graph, "proof.value", &paths).unwrap());
    fixture.write("src/service.rs", &generate_rust_with_paths(&graph, "proof.service", &paths).unwrap());
    fixture.write(
        "src/lib.rs",
        r#"
        extern crate self as binding_transitive_host;
        pub mod value; pub mod service;
        #[test] fn transitive_real_call() {
            let service = binding_implementation::root().query::<service::ServiceAbi>().unwrap();
            let output = service.increment(value::Value { height: 3, width: 4 }, 1);
            assert_eq!((output.height, output.width), (3, 5));
        }
    "#,
    );
    fixture.select("pub use super::old::Value;");
    let rejected = fixture.rejected("transitive template free value", "proof.value.Value");
    assert!(
        String::from_utf8_lossy(&rejected.stderr).contains("binding_bridge::bindings::__nc_dependencies::module_"),
        "{}",
        String::from_utf8_lossy(&rejected.stderr)
    );
    fixture.select("");
    let output = fixture.cargo("test");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("test transitive_real_call ... ok"));
}

/// A mapped module is not itself a selected compiled declaration. Neither an
/// unrelated mapping nor an open template needs a phantom Rust owner crate.
#[test]
fn semantic_templates_and_unused_mappings_do_not_require_rust_owners() {
    let fixture = Fixture::new("binding-unused-proof", OLD_VALUES, CURRENT_VALUES);
    fixture.select("");
    let graph = crate::resolve_modules(vec![
        crate::parse_module(Path::new("proof/open.ncidl"), "struct Envelope<T> { item: T }").unwrap(),
        crate::parse_module(Path::new("proof/unused.ncidl"), "struct NeverSelected { item: u32 }").unwrap(),
        crate::parse_module(
            Path::new("proof/service.ncidl"),
            "extern proof.open; use proof.open::Envelope; interface Service { fn value(&self, value: Envelope<u32>) -> Envelope<u32>; }",
        )
        .unwrap(),
    ])
    .unwrap();
    let mut paths = RustModulePaths::default();
    paths.insert("proof.service", "binding_implementation::service").unwrap();
    paths.insert("proof.open", "absent_open_owner::bindings").unwrap();
    paths.insert("proof.unused", "absent_unused_owner::bindings").unwrap();
    fixture.write(
        "implementation/src/service.rs",
        &generate_rust_with_paths(&graph, "proof.service", &paths).unwrap(),
    );
    fixture.write("implementation/src/lib.rs", "extern crate self as binding_implementation; pub mod service;");
    let output = fixture.cargo("check");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

/// The source marker's nominal interface identity must match even when a
/// different interface in that same module has indistinguishable slot types.
#[test]
fn nominal_interface_substitution_is_rejected() {
    let values = format!("{CURRENT_BASE} interface Other {{ fn height(&self) -> u32; fn width(&self) -> u32; }}");
    let fixture = Fixture::new("binding-nominal-interface", &values, &values);
    fixture.select("pub use super::current::{Other as Base, OtherAbi as BaseAbi};");
    fixture.implementation(
        &values,
        "extern proof.value; use proof.value::Base; interface Service {}",
        "binding_helper::selected",
        "",
    );
    fixture.rejected("same-module nominal interface", "proof.value.Base");
}

/// An explicit object's root marker and implementation must select the same Rust
/// vtable type for the selected interface revision.
#[test]
fn object_projection_identity_still_rejects_a_stale_root_implementation() {
    const OLD: &str = "interface Base { fn tick(&self) -> u32; }";
    const CURRENT: &str = "interface Base { fn tick(&self); }";
    let fixture = Fixture::new("binding-root-implementation", OLD, CURRENT);
    fixture.select("pub use super::old::BaseVtblFor;");
    fixture.implementation(
        CURRENT,
        "interface Service {}",
        "binding_helper::selected",
        r#"
        #[neocogi_com_sdk::com_object(interfaces(binding_helper::selected::Base))]
        struct Counter;
        impl binding_helper::current::Base for Counter {
            fn tick(&self) { }
        }
        impl binding_helper::old::Base for Counter {
            fn tick(&self) -> u32 { 1 }
        }
        pub fn root() -> neocogi_com_sdk::ComArc<neocogi_com_sdk::IUnknown> { ::neocogi_com_sdk::ComArc::<::neocogi_com_sdk::IUnknown>::new(Counter) }
    "#,
    );
    fixture.write("src/lib.rs", "#[test] fn construct() { drop(binding_implementation::root()); }");
    let output = fixture.cargo("test");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(stderr.contains("E0308") && stderr.contains("BaseVTable"), "{stderr}");
}

/// Source owner for the imported-implementation regressions; no locally derived
/// interface may substitute for this imported trait as the object's root.
const IMPORTED_BASE: &str = "interface IBase { fn get(&self) -> u32; }";
/// An otherwise unrelated local value keeps the consuming module concrete.
const IMPORTING_MODULE: &str = "extern proof.value; use proof.value::IBase; struct Anchor { value: u32 }";

/// Selects the actual procedural macro or its printed expansion without changing
/// the implementation's authored trait, state, imported bindings or method body.
fn imported_implementation_source(path: &str, printed: bool, witnesses: bool) -> String {
    let object = if printed {
        let arguments = syn::parse_str(path).unwrap();
        let expanded = crate::codegen::expand_com_object(
            arguments,
            syn::parse_quote!(
                struct Implementation;
            ),
        );
        prettyplease::unparse(&syn::parse2(expanded).unwrap())
    } else {
        format!("#[neocogi_com_sdk::com_object({path})] struct Implementation;")
    };
    let mut source = format!(
        r#"
        {object}
        impl service::IBase for Implementation {{
            fn get(&self) -> u32 {{ 73 }}
        }}
        pub fn root() -> neocogi_com_sdk::ComArc<neocogi_com_sdk::IUnknown> {{ ::neocogi_com_sdk::ComArc::<::neocogi_com_sdk::IUnknown>::new(Implementation) }}
    "#
    );
    if witnesses {
        // PhantomData accepts unsized Wrapper views and requires nominal type
        // equality, without allowing a reference-returning deref coercion.
        for companion in neocogi_com::NcComInterfaceCompanion::ALL {
            let name = format!("IBase{}", companion.suffix());
            let argument = match companion {
                neocogi_com::NcComInterfaceCompanion::VTableFor => "<Implementation>",
                _ => "",
            };
            source.push_str(&format!(
                "#[allow(dead_code)] fn same_{suffix}(x: core::marker::PhantomData<service::{name}{argument}>) -> core::marker::PhantomData<binding_helper::selected::{name}{argument}> {{ x }}\n",
                suffix = companion.suffix().to_ascii_lowercase(),
            ));
        }
    }
    source
}

/// Both root spellings query the same original Rust marker; the imported owner
/// and its borrowed view actually dispatch the generated ABI method.
fn imported_host_source() -> &'static str {
    r#"
    #[test] fn imported_call() {
        let root = binding_implementation::root();
        let imported = root.query::<binding_implementation::service::IBaseAbi>().unwrap();
        let original = root.query::<binding_helper::selected::IBaseAbi>().unwrap();
        assert_eq!(imported.get(), 73);
        let borrowed: neocogi_com_sdk::ComRef<'_, binding_implementation::service::IBaseAbi> = imported.as_com_ref();
        assert_eq!(borrowed.get(), 73);
        assert_eq!(original.get(), 73);
        assert!(imported.as_com_ref().same_object(original.as_com_ref()));
    }
    "#
}

/// Regression for the omitted operation: implement an authored imported interface
/// through its consuming module, not a local derived interface or owner alias.
#[test]
fn imported_interface_paths_construct_implementations() {
    let fixture = Fixture::new("binding-import-surface-host", IMPORTED_BASE, IMPORTED_BASE);
    fixture.select("");
    let manifest = fixture.consumer.directory.path().join("Cargo.toml");
    let mut source = fs::read_to_string(&manifest).unwrap();
    source.push_str("binding-helper={path='helper'}\n");
    fs::write(manifest, source).unwrap();
    fixture.write("src/lib.rs", imported_host_source());
    // First validate identical source/setup with the owner path; it cannot count
    // as closure because both following consuming-path expansions must pass.
    for (path, printed, witnesses) in [
        ("binding_helper::selected::IBase", false, false),
        ("service::IBase", false, true),
        ("service::IBase", true, true),
    ] {
        fixture.implementation(
            IMPORTED_BASE,
            IMPORTING_MODULE,
            "binding_helper::r#mod::r#type",
            &imported_implementation_source(path, printed, witnesses),
        );
        // The owner-only control cannot query a nonexistent imported marker on
        // the unfixed compiler, so use the original marker solely for this row.
        if !witnesses {
            fixture.write(
                "src/lib.rs",
                &imported_host_source().replace("binding_implementation::service::IBaseAbi", "binding_helper::selected::IBaseAbi"),
            );
        } else {
            fixture.write("src/lib.rs", imported_host_source());
        }
        let output = fixture.cargo("test");
        assert!(
            output.status.success(),
            "path={path}, printed={printed}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stdout).contains("test imported_call ... ok"));
    }
}

/// Same-name incompatible exports expose missing wrapper precedence even when
/// associated-type method calls never mention a named Wrapper or VTable.
fn imported_rival_source() -> String {
    let mut source = String::from(
        "#[allow(dead_code)] pub mod rival { pub const MODULE_NAME: &str = \"wrong\"; pub const MODULE_ID: () = (); pub const ABI_FINGERPRINT: () = (); pub const IDL_NAMES: () = ();\n",
    );
    for companion in neocogi_com::NcComInterfaceCompanion::ALL {
        let name = format!("IBase{}", companion.suffix());
        match companion {
            neocogi_com::NcComInterfaceCompanion::VTableFor => source.push_str(&format!("pub struct {name}<T>(core::marker::PhantomData<T>);\n")),
            neocogi_com::NcComInterfaceCompanion::Wrapper => source.push_str(&format!("pub struct {name};\n")),
            neocogi_com::NcComInterfaceCompanion::Abi | neocogi_com::NcComInterfaceCompanion::VTable => source.push_str(&format!("pub struct {name};\n")),
        }
    }
    source.push_str("}\n");
    source
}

/// Both real build APIs must expose the imported implementation's complete family.
/// One rival-glob case witnesses every companion without four extra projects.
#[test]
fn cargo_imported_interface_families_preserve_precedence() {
    let provider = format!("{IMPORTED_BASE} struct Unused {{ value: u32 }} struct Reached {{ value: u32 }} struct Ambient {{ value: ComOption<u32> }}");
    let requester = format!("{IMPORTING_MODULE} use proof.value::{{Unused, Reached}}; struct Reference {{ value: Reached }}");
    let fixture = Fixture::new("binding-import-cargo-host", &provider, &provider);
    fixture.select("");
    fixture.source_packages(&provider, &requester);
    let manifest = fixture.consumer.directory.path().join("Cargo.toml");
    let mut source = fs::read_to_string(&manifest).unwrap();
    source.push_str("binding-helper={path='helper'}\n");
    fs::write(manifest, source).unwrap();
    let resolved = graph(&provider, Some(&requester));
    let owner = resolved.module("proof.service").unwrap();
    fixture.write(
        "src/lib.rs",
        &format!(
            r#"
        {}
        #[test] fn consumer_metadata_keeps_its_owner() {{
            use binding_helper::selected as provider;
            use binding_implementation::service as consumer;

            assert_eq!(consumer::MODULE_NAME, "proof.service");
            assert_eq!(consumer::MODULE_ID.to_uuid_bytes(), {:?});
            assert_eq!(consumer::ABI_FINGERPRINT, {:?});
            assert_eq!(consumer::IDL_NAMES.value_name(consumer::Anchor::IDL_TYPE.id), Some("proof.service.Anchor"));
            let _: provider::Unused = consumer::Unused {{ value: 3 }};
            let unused = consumer::Unused::IDL_TYPE.id;
            let imported = consumer::IBaseAbi::IDL_INTERFACE.identity.iid;
            assert_eq!(provider::IDL_NAMES.value_name(unused), Some("proof.value.Unused"));
            assert_eq!(provider::IDL_NAMES.interface(imported).unwrap().1, "proof.value.IBase");
            assert_eq!(consumer::IDL_NAMES.value_name(unused), None);
            assert_eq!(consumer::IDL_NAMES.interface(imported), None);
            assert_eq!(consumer::IDL_NAMES.value_name(consumer::Reached::IDL_TYPE.id), Some("proof.value.Reached"));
            assert_eq!(consumer::IDL_NAMES.value_name(provider::Ambient::IDL_TYPE.id), None);
            let (dependency, _) = provider::IDL_NAMES.values.iter().find(|(_, name)| name.starts_with("neocogi.lang.")).unwrap();
            assert_eq!(consumer::IDL_NAMES.value_name(*dependency), None);
        }}
        "#,
            imported_host_source(),
            owner.module_id.to_uuid_bytes(),
            owner.abi_fingerprint,
        ),
    );
    for (label, selection) in [
        (
            "shared",
            r#"neocogi_idl::cargo::SharedSources::new("../schemas").module("proof.service", "binding_implementation::service").import("proof.value", "binding_helper::selected").build().map(|mut outputs| outputs.remove(0))"#,
        ),
        (
            "packaged",
            r#"neocogi_idl::cargo::Module::new("../schemas", "proof/service.ncidl").rust_path("binding_implementation::service").build()"#,
        ),
    ] {
        fixture.write(
            "implementation/build.rs",
            &format!(
                r#"fn main() {{
                match {selection} {{
                    Ok(output) => {{
                        std::fs::write("last-output", output.include.parent().unwrap().to_str().unwrap()).unwrap();
                        println!("cargo::rustc-env=SERVICE_BINDINGS={{}}", output.include.display());
                    }}
                    Err(neocogi_idl::BuildError::Resolve(error)) => {{
                        assert!(error.to_string().contains("EIDL021"));
                        panic!("NC_IMPORTED_FAMILY_RESOLVE_REJECTION: {{error}}");
                    }}
                    Err(error) => panic!("wrong rejection phase: {{error}}"),
                }}
            }}"#,
            ),
        );
        let rival = if label == "shared" { imported_rival_source() } else { String::new() };
        let include_glob = if label == "shared" { "pub use crate::rival::*;" } else { "" };
        fixture.write(
            "implementation/src/lib.rs",
            &format!(
                "extern crate self as binding_implementation; {rival} pub mod service {{ {include_glob} include!(env!(\"SERVICE_BINDINGS\")); }} {}",
                imported_implementation_source("service::IBase", false, true),
            ),
        );
        let output = fixture.cargo("test");
        assert!(output.status.success(), "{label}: {}", String::from_utf8_lossy(&output.stderr));
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(stdout.contains("test imported_call ... ok"), "{stdout}");
        assert!(stdout.contains("test consumer_metadata_keeps_its_owner ... ok"), "{stdout}");

        // Reuse these real Cargo builders after a successful publication. A
        // source-level imported-family collision must preserve every seeded file
        // and advertise no successful metadata for the rejected invocation.
        let output_dir = std::path::PathBuf::from(fs::read_to_string(fixture.consumer.directory.path().join("implementation/last-output")).unwrap());
        crate::cargo::test_support::seed_unrelated(&output_dir);
        let before = crate::cargo::test_support::snapshot(&output_dir);
        fixture.write("schemas/proof/service.ncidl", &requester.replace("struct Anchor", "struct IBaseAbi"));
        let rejected = fixture.cargo("check");
        let stderr = String::from_utf8_lossy(&rejected.stderr);
        assert!(!rejected.status.success(), "{label}: imported collision compiled");
        assert!(stderr.contains("NC_IMPORTED_FAMILY_RESOLVE_REJECTION"), "{label}: {stderr}");
        assert!(!stderr.contains("cargo::metadata="), "{label}: rejected build advertised graph ownership");
        assert_eq!(crate::cargo::test_support::snapshot(&output_dir), before);
        fixture.write("schemas/proof/service.ncidl", &requester);
    }
}
