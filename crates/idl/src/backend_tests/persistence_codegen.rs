//! Reproducible built-in persistence bindings without a core/build-tool cycle.
//!
//! Core cannot depend on its own IDL compiler or procedural macros. This test
//! runs the ordinary IDL and interface generators and checks both committed
//! halves. Set `NC_UPDATE_PERSISTENCE_BINDINGS=1` to deliberately regenerate them.

use crate as neocogi_idl;
use std::path::Path;

/// Loads the authoritative built-in source through the ordinary dependency path.
fn bundled_graph(name: &str) -> crate::ResolvedModules {
    let dependency = crate::parse_module(Path::new("proof/bootstrap.ncidl"), &format!("extern {name}; interface Bootstrap {{}}")).unwrap();
    crate::resolve_modules(vec![dependency]).unwrap()
}

/// Checks that the built-in contract retains exactly the original IDL identity.
#[test]
fn persistence_bindings_match_idl() {
    let consumer = super::test_consumer::Consumer::new("persistence-binding-proof");
    let graph = bundled_graph("neocogi.com.persistence");
    let generated = neocogi_idl::generate::generate_bootstrap(&graph, "neocogi.com.persistence").unwrap();
    // Each half already points to the public support of its including crate.
    let abi = generated.abi;
    let implementation = generated.implementation;
    check_generated(&consumer.core.join("src/persistence/interfaces.rs"), &abi);
    check_generated(
        &consumer.facade.join("src/persistence/implementations.rs"),
        &format!("use super::*; {}", implementation),
    );
    let scoped = crate::generate::generate_scoped_serialization_adapters(&graph, "neocogi.com.persistence").unwrap();
    check_generated(&consumer.core.join("src/persistence/scoped.rs"), &format!("use super::*; {scoped}"));
}

/// Regenerating both peers can hide an extra Rust helper or an unadvertised native slot.
#[test]
fn persistable_exposes_only_the_declared_writer() {
    let module = "neocogi.com.persistence";
    let graph = bundled_graph(module);
    let bootstrap = crate::generate::generate_bootstrap(&graph, module).unwrap().abi;
    let peer = crate::generate_rust(&graph, module).unwrap();
    for (kind, source) in [("bootstrap", bootstrap), ("peer", peer)] {
        let file = syn::parse_file(&source).unwrap();
        // Neither generator should publish a second, native description of the methods.
        for item in &file.items {
            let syn::Item::Impl(block) = item else { continue };
            for member in &block.items {
                let syn::ImplItem::Const(constant) = member else { continue };
                let name = &constant.ident;
                assert!(name != "METHOD_DESCRIPTORS" && name != "INTERFACE_DESCRIPTOR", "{kind} emitted {name}");
            }
        }
        let mut traits = file.items.iter().filter_map(|item| match item {
            syn::Item::Trait(item) if item.ident == "IPersistable" => Some(item),
            _ => None,
        });
        let contract = traits.next().expect("missing IPersistable");
        assert!(traits.next().is_none(), "duplicate {kind} IPersistable");
        let [syn::TraitItem::Fn(write)] = contract.items.as_slice() else {
            panic!("{kind} IPersistable must declare only write");
        };
        assert_eq!(write.sig.ident, "write");
        assert!(write.default.is_none());
        assert!(contract.supertraits.is_empty());

        let table = file
            .items
            .iter()
            .find_map(|item| match item {
                syn::Item::Struct(item) if item.ident == "IPersistableVTable" => Some(item),
                _ => None,
            })
            .expect("missing IPersistableVTable");
        assert!(table.attrs.contains(&syn::parse_quote!(#[repr(C)])));
        let fields: Vec<_> = table.fields.iter().map(|field| field.ident.as_ref().unwrap().to_string()).collect();
        assert_eq!(fields, ["unknown", "write"], "{kind} IPersistableVTable");
    }
}

/// Formats one generated half and either verifies it or explicitly refreshes it.
fn check_generated(path: &Path, tokens: &str) {
    let file = syn::parse_file(tokens).unwrap();
    super::name_ownership_tests::check_private_bindings(&file, None);
    let serialization = path.parent().and_then(Path::file_name).is_some_and(|name| name == "serialization");
    let (origin, test) = if serialization {
        ("serialization/formats.ncidl", "serialization_bindings_match_idl")
    } else {
        ("persistence/objects.ncidl", "persistence_bindings_match_idl")
    };
    let origin = format!("core/schemas/neocogi/com/{origin}");
    let expected = format!(
        "// Generated from {origin}.\n\
         // Regenerate: NC_UPDATE_PERSISTENCE_BINDINGS=1 cargo test -p neocogi-idl {test}\n\n{}",
        prettyplease::unparse(&file),
    );
    if std::env::var_os("NC_UPDATE_PERSISTENCE_BINDINGS").as_deref() == Some(std::ffi::OsStr::new("1")) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, &expected).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap(), expected, "stale bindings: {}", path.display());
}

/// Serialization protocols have one NCIDL owner and share owned/scoped wire lowering.
#[test]
fn serialization_bindings_match_idl() {
    let consumer = super::test_consumer::Consumer::new("serialization-binding-proof");
    let graph = bundled_graph("neocogi.com.serialization");
    let bindings = crate::generate::generate_bootstrap(&graph, "neocogi.com.serialization").unwrap();
    check_generated(&consumer.core.join("src/serialization/interfaces.rs"), &bindings.abi);
    check_generated(
        &consumer.facade.join("src/serialization/implementations.rs"),
        &format!("use super::*; {}", bindings.implementation),
    );
    let scoped = crate::generate::generate_scoped_serialization_adapters(&graph, "neocogi.com.serialization").unwrap();
    check_generated(&consumer.core.join("src/serialization/scoped.rs"), &format!("use super::*; {scoped}"));
}

#[test]
fn bootstrap_values_are_automatic_scalar_records() {
    let generate = |source| {
        let module = crate::parse_module(Path::new("proof/bootstrap.ncidl"), source).unwrap();
        let graph = crate::resolve_modules(vec![module]).unwrap();
        crate::generate::generate_bootstrap(&graph, "proof.bootstrap")
    };
    let record = generate("struct Metadata { status: Status, count: u64 }").unwrap();
    assert!(record.abi.contains("impl crate::ComSerialize for Metadata"));
    assert!(record.abi.contains("impl crate::ComDeserialize for Metadata"));
    assert!(record.abi.contains("__NC_RUST_BINDING"));
    assert!(record.implementation.is_empty());

    for source in [
        "struct Metadata { name: String }",
        "struct Metadata { bytes: Vec<u8> }",
        "struct Nested { count: u64 } struct Metadata { count: Nested }",
        "enum Metadata: u8 { Value = 0 }",
        "#[persistence(default)] struct Metadata { count: u64 }",
    ] {
        let error = generate(source).err().expect(source);
        assert!(error.to_string().contains("only built-in scalar fields"), "{source}: {error}");
    }
    let error = generate("struct Metadata<T> { value: T }").err().unwrap();
    assert!(error.to_string().contains("open templates"));
}

/// Ordinary IDL users can provide mutable access to the built-in format interface.
#[test]
fn idl_methods_accept_builtin_serializers_from_the_shared_source_contract() {
    let consumer = super::test_consumer::Consumer::new("serialization-interface-consumer").with_serialization();
    let user = crate::parse_module(
        Path::new("proof/serialization.ncidl"),
        r#"
        extern neocogi.com.serialization;
        use neocogi.com.serialization::ISerializer;
        interface Emitter { fn emit(&self, output: &mut ISerializer) -> ComResult<(), Status>; }
    "#,
    )
    .unwrap();
    let graph = crate::resolve_modules(vec![user]).unwrap();
    let paths = crate::generate::RustModulePaths::default();
    let bindings = crate::generate::generate_rust_with_paths(&graph, "proof.serialization", &paths).unwrap();
    let source = format!(
        r#"
        {bindings}
        #[neocogi_com_sdk::com_object(Emitter)] struct Object;
        impl Emitter for Object {{
            fn emit(&self,output:neocogi_com_sdk::ComMut<'_,ISerializerAbi>)->neocogi_com_sdk::ComResult<(), neocogi_com_sdk::NcStatus> {{
                neocogi_com_sdk::serialization::Serializer::new(output).serialize(&42u32).into()
            }}
        }}
        #[test] fn real_format_call(){{
            use neocogi_com_serialization::ncb::NcbSerializer;
            use neocogi_com_sdk::serialization::{{ISerializationOutputAbi,Limits}};
            let object=::neocogi_com_sdk::ComArc::<EmitterAbi>::new(Object);
            let mut writer=NcbSerializer::create(Limits::default()).unwrap();
            object.emit(writer.as_com_mut()).into_result().unwrap();
            let output=writer.query_ref::<ISerializationOutputAbi>().unwrap();
            let mut bytes=neocogi_com_sdk::NcOutputBuffer::new();
            output.copy_to(bytes.output(0,output.byte_len().into_result().unwrap() as usize)).into_result().unwrap();
            assert_eq!(neocogi_com_serialization::ncb::from_slice::<u32>(bytes.as_slice()).unwrap(),42);
        }}
    "#
    );
    super::name_ownership_tests::run_consumers_with_files(consumer, [("builtin COM parameter".into(), source)], &[], &["real_format_call"]);
}

/// Both Cargo routes resolve bundled APIs without a separate source crate
/// or the SDK crate's default Rust dependency name.
#[test]
fn cargo_builders_resolve_bundled_contracts_through_renamed_sdk() {
    let consumer = super::test_consumer::Consumer::new("renamed-bundled-abi");
    let root = consumer.directory.path();
    let manifest_path = root.join("Cargo.toml");
    let manifest = std::fs::read_to_string(&manifest_path).unwrap();
    let links = crate::cargo::contract_links_name("proof.packaged");
    let sdk = format!("renamed_sdk={{package='neocogi-com-sdk',path={:?}}}", consumer.facade);
    let mut manifest = manifest
        .lines()
        .map(|line| if line.starts_with("neocogi-com-sdk=") { sdk.as_str() } else { line })
        .collect::<Vec<_>>()
        .join("\n");
    manifest = manifest.replace("[workspace]", &format!("links={links:?}\n[workspace]"));
    std::fs::write(
        manifest_path,
        manifest + &format!("\n[build-dependencies]\nneocogi-idl={{path={:?}}}\n", Path::new(env!("CARGO_MANIFEST_DIR"))),
    )
    .unwrap();
    std::fs::create_dir_all(root.join("schemas/proof")).unwrap();
    std::fs::write(
        root.join("schemas/proof/packaged.ncidl"),
        "extern neocogi.com.serialization; use neocogi.com.serialization::ISerializer;
         interface IPackaged { fn encode(&self, writer: &mut ISerializer); }",
    )
    .unwrap();
    std::fs::write(
        root.join("schemas/proof/shared.ncidl"),
        "extern neocogi.com.persistence; use neocogi.com.persistence::IPersistable;
         interface IShared { fn object(&self) -> ComArc<IPersistable>; }",
    )
    .unwrap();
    std::fs::write(
        root.join("build.rs"),
        r#"fn main() {
            let packaged = neocogi_idl::cargo::Module::new("schemas", "proof/packaged.ncidl")
                .rust_path("fixture::packaged").sdk_path("renamed_sdk").build().unwrap();
            let shared = neocogi_idl::cargo::SharedSources::new("schemas")
                .module("proof.shared", "fixture::shared").sdk_path("renamed_sdk")
                .build().unwrap().remove(0);
            println!("cargo::rustc-env=PACKAGED_BINDINGS={}", packaged.include.display());
            println!("cargo::rustc-env=SHARED_BINDINGS={}", shared.include.display());
        }"#,
    )
    .unwrap();
    std::fs::write(
        root.join("src/lib.rs"),
        r#"extern crate self as fixture;
        pub mod packaged { include!(env!("PACKAGED_BINDINGS")); }
        pub mod shared { include!(env!("SHARED_BINDINGS")); }
        use renamed_sdk::ComInterface;
        #[test]
        fn exact_bundled_contracts() {
            assert_eq!(packaged::ISerializerAbi::INTERFACE_ID, renamed_sdk::serialization::ISerializerAbi::INTERFACE_ID);
            assert_eq!(shared::IPersistableAbi::INTERFACE_ID, renamed_sdk::persistence::IPersistableAbi::INTERFACE_ID);
        }"#,
    )
    .unwrap();
    let target = super::fixture_target::FixtureTarget::new(root);
    let output = std::process::Command::new("cargo")
        .args(["test", "--offline", "--lib", "--manifest-path"])
        .arg(root.join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", target.path())
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("test exact_bundled_contracts ... ok"));
}

/// Generated thunks normalize nonnegative value-conversion errors and still settle boxed inputs.
#[test]
fn generated_thunks_normalize_value_conversion_errors() {
    let consumer = super::test_consumer::Consumer::new("thunk-conversion-status-proof");
    let codec = crate::parse_module(Path::new("proof/codec.ncidl"), "struct CustomCodec { code: i32 }").unwrap();
    let service = crate::parse_module(
        Path::new("proof/service.ncidl"),
        r#"
        extern proof.codec;
        use proof.codec::CustomCodec;
        interface IItem {}
        enum Selection { Borrowed(&IItem), Copied(CustomCodec) }
        interface IService {
            fn round_trip(&mut self, item: ComBox<IItem>, input: CustomCodec) -> ComResult<CustomCodec, Status>;
            fn produce(&self) -> ComResult<CustomCodec, Status>;
            fn collect(&self, output: &mut [u32], fail: bool, status: Status) -> ComResult<CustomCodec, Status>;
            fn fill(&self, output: &mut [CustomCodec]) -> ComResult<(), Status>;
            fn visit(&self) -> ComResult<Selection, Status>;
        }
        "#,
    )
    .unwrap();
    let graph = crate::resolve_modules(vec![codec, service]).unwrap();
    let mut paths = crate::generate::RustModulePaths::default();
    paths.insert("proof.codec", "proof_codec_host::codec").unwrap();
    let codec_bindings = crate::generate::generate_rust(&graph, "proof.codec").unwrap();
    let (before_value, rest) = codec_bindings
        .split_once("unsafe impl ::neocogi_com_sdk::ComValue for CustomCodec {")
        .expect("generated CustomCodec ComValue impl");
    let (_, after_value) = rest
        .split_once("impl ::neocogi_com_sdk::ComValueType for CustomCodec {")
        .expect("generated CustomCodec ComValueType impl");
    let custom_com_value = r#"
    unsafe impl ::neocogi_com_sdk::ComValue for CustomCodec {
        const INLINE: bool = true;
        type AbiRepr = __NcAbiRepr;
        type KeepAlive = ();

        fn encode_value(&self, _budget: &mut ::neocogi_com_sdk::ValueBudget) -> ::core::result::Result<(Self::AbiRepr, Self::KeepAlive), ::neocogi_com_sdk::NcStatus> {
            _budget.value(|_| unsafe { self.encode_prechecked() })
        }
        unsafe fn encode_prechecked(&self) -> Result<(Self::AbiRepr, ()), ::neocogi_com_sdk::NcStatus> {
            if let Some(status) = ENCODE_ERROR.with(Cell::get) {
                return ::core::result::Result::Err(status);
            }
            ::core::result::Result::Ok((__NcAbiRepr { code: self.code }, ()))
        }

        unsafe fn decode_value(wire: &Self::AbiRepr, _budget: &mut ::neocogi_com_sdk::ValueBudget) -> ::core::result::Result<Self, ::neocogi_com_sdk::NcStatus> {
            _budget.value(|_| unsafe { Self::decode_prechecked(wire) })
        }
        unsafe fn decode_prechecked(wire: &Self::AbiRepr) -> Result<Self, ::neocogi_com_sdk::NcStatus> {
            if let Some(status) = DECODE_ERROR.with(Cell::get) {
                return ::core::result::Result::Err(status);
            }
            ::core::result::Result::Ok(Self { code: wire.code })
        }
    }
    impl ::neocogi_com_sdk::ComValueType for CustomCodec {"#;
    let codec_bindings = format!("{before_value}{custom_com_value}{after_value}");
    // The identity still matches when only a private Rust codec changes.
    // Exercise each use in isolation so another slot cannot mask the error.
    for (declaration, inline, expected) in [
        ("fn plain(&self) -> CustomCodec;", true, "plain method requires an infallible inline codec"),
        ("fn view(&self, input: &CustomCodec);", true, "plain method requires an infallible inline codec"),
        (
            "fn fill(&self, output: &mut [CustomCodec]) -> ComResult<(), Status>;",
            false,
            "matched ABI requires an inline codec",
        ),
        ("fn read(&self, input: &[CustomCodec]);", true, "converted input slices require ComResult"),
    ] {
        let source = format!("extern proof.codec; use proof.codec::CustomCodec; interface IConsumer {{ {declaration} }}");
        let service = crate::parse_module(Path::new("proof/service.ncidl"), &source).unwrap();
        let codec = crate::parse_module(Path::new("proof/codec.ncidl"), "struct CustomCodec { code: i32 }").unwrap();
        let graph = crate::resolve_modules(vec![codec, service]).unwrap();
        let bindings = crate::generate::generate_rust_with_paths(&graph, "proof.service", &paths).unwrap();
        let codec = if declaration.contains("&[") {
            // Keep valid inline conversion while withholding the direct layout proof.
            codec_bindings.replace("const INLINE: bool = true;", "const INFALLIBLE_INLINE: bool = true;")
        } else {
            codec_bindings.replace("const INLINE: bool = true;", &format!("const INLINE: bool = {inline};"))
        };
        let fixture = format!(
            r#"
            extern crate self as proof_codec_host;
            pub mod codec {{
                use core::cell::Cell;
                use neocogi_com_sdk::NcStatus;
                thread_local! {{
                    static DECODE_ERROR: Cell<Option<NcStatus>> = const {{ Cell::new(None) }};
                    static ENCODE_ERROR: Cell<Option<NcStatus>> = const {{ Cell::new(None) }};
                }}
                {codec}
            }}
            {bindings}
        "#
        );
        std::fs::write(consumer.directory.path().join("src/lib.rs"), fixture).unwrap();
        let result = std::process::Command::new("cargo")
            .args(["check", "--offline", "--manifest-path"])
            .arg(consumer.directory.path().join("Cargo.toml"))
            .output()
            .unwrap();
        let error = String::from_utf8_lossy(&result.stderr);
        assert!(
            !result.status.success() && error.contains("E0080") && error.contains(expected),
            "{declaration}: {error}"
        );
    }
    let bindings = crate::generate::generate_rust_with_paths(&graph, "proof.service", &paths).unwrap();
    let source = format!(
        r#"
        extern crate self as proof_codec_host;
        pub mod codec {{
            use core::cell::Cell;
            use neocogi_com_sdk::NcStatus;

            thread_local! {{
                pub static DECODE_ERROR: Cell<Option<NcStatus>> = const {{ Cell::new(None) }};
                pub static ENCODE_ERROR: Cell<Option<NcStatus>> = const {{ Cell::new(None) }};
            }}

            {codec_bindings}
        }}

        {bindings}

        use std::sync::{{Arc, atomic::{{AtomicUsize, Ordering}}}};
        use neocogi_com_sdk::{{ComBox, NcStatus}};

        #[neocogi_com_sdk::com_object(IItem, ownership = exclusive)]
        struct Item(#[com_persist(skip)] Arc<AtomicUsize>);
        impl IItem for Item {{}}
        impl Drop for Item {{
            fn drop(&mut self) {{
                self.0.fetch_add(1, Ordering::SeqCst);
            }}
        }}

        #[neocogi_com_sdk::com_object(IService, ownership = exclusive)]
        struct Service(#[com_persist(skip)] Arc<AtomicUsize>);
        impl IService for Service {{
            fn round_trip(&mut self, _item: ComBox<IItemAbi>, input: codec::CustomCodec) -> neocogi_com_sdk::ComResult<codec::CustomCodec, NcStatus> {{
                self.0.fetch_add(1, Ordering::SeqCst);
                neocogi_com_sdk::ComResult::Ok(input)
            }}
            fn produce(&self) -> neocogi_com_sdk::ComResult<codec::CustomCodec, NcStatus> {{
                self.0.fetch_add(1, Ordering::SeqCst);
                neocogi_com_sdk::ComResult::Ok(codec::CustomCodec {{ code: 7 }})
            }}
            fn collect(&self, mut output: neocogi_com_sdk::NcOutputWriter<'_, u32>, fail: bool, status: NcStatus) -> neocogi_com_sdk::ComResult<codec::CustomCodec, NcStatus> {{
                output.push(42).unwrap();
                if fail {{
                    neocogi_com_sdk::ComResult::Err(status)
                }} else {{
                    neocogi_com_sdk::ComResult::Ok(codec::CustomCodec {{ code: 7 }})
                }}
            }}
            fn fill(&self, mut output: neocogi_com_sdk::NcOutputWriter<'_, codec::CustomCodec>) -> neocogi_com_sdk::ComResult<(), NcStatus> {{
                self.0.fetch_add(1, Ordering::SeqCst);
                output.push(codec::CustomCodec {{ code: 7 }}).unwrap();
                neocogi_com_sdk::ComResult::Ok(())
            }}
            fn visit(&self) -> neocogi_com_sdk::ComResult<Selection<'_>, NcStatus> {{
                self.0.fetch_add(1, Ordering::SeqCst);
                neocogi_com_sdk::ComResult::Ok(Selection::Copied(codec::CustomCodec {{ code: 7 }}))
            }}
        }}

        #[test]
        fn value_conversion_errors_normalize_and_drop_boxed_inputs() {{
            use neocogi_com_sdk::{{ComValue, NC_E_INVALID_ARG, NC_OK}};
            let cases = [
                (NC_OK, NC_E_INVALID_ARG),
                (NcStatus::from_code(1), NC_E_INVALID_ARG),
                (NcStatus::from_code(-12), NcStatus::from_code(-12)),
            ];
            let calls = Arc::new(AtomicUsize::new(0));
            let mut service = ComBox::<IServiceAbi>::new(Service(calls.clone()));
            let raw = service.as_raw();
            let input_wire: <codec::CustomCodec as ComValue>::AbiRepr =
                neocogi_com_sdk::encode_inline(&codec::CustomCodec {{ code: 7 }}).unwrap();
            let sentinel_wire: <codec::CustomCodec as ComValue>::AbiRepr =
                neocogi_com_sdk::encode_inline(&codec::CustomCodec {{ code: 0x55aa_1234 }}).unwrap();

            for (raw_error, expected) in cases {{
                // A copied result must complete before either side publishes its buffer.
                let mut words = neocogi_com_sdk::NcOutputBuffer::<u32>::new();
                let success = service.collect(words.output(0, 1), false, raw_error);
                assert_eq!(success.into_result().unwrap().code, 7);
                assert_eq!(words.as_slice(), &[42]);
                let failure = service.collect(words.output(0, 1), true, raw_error);
                assert_eq!(failure.into_result().err(), Some(raw_error));
                assert!(words.is_empty());

                codec::ENCODE_ERROR.with(|cell| cell.set(Some(raw_error)));
                let (mut word, mut written) = (0, 99);
                let mut out = neocogi_com_sdk::ValueResult::ok(sentinel_wire);
                // SAFETY: a live receiver and distinct writable capacity, count and result.
                unsafe {{ ((*raw.vtable).collect)(raw.object, 0, 1, &mut word, &mut written, 0, raw_error, &mut out) }};
                assert_eq!((word, written), (42, 0));
                // SAFETY: a normal return initialized the active result arm.
                assert_eq!(unsafe {{ out.take() }}.err(), Some(expected));
                codec::ENCODE_ERROR.with(|cell| cell.set(None));
                codec::DECODE_ERROR.with(|cell| cell.set(Some(raw_error)));
                let rejected = service.collect(words.output(0, 1), false, raw_error);
                assert_eq!(rejected.into_result().err(), Some(expected));
                assert!(words.is_empty());

                // 1. Input decode_inline failure: method must not run, deliver an error, drop the box once.
                let drops = Arc::new(AtomicUsize::new(0));
                let item = ComBox::<IItemAbi>::new(Item(drops.clone()));
                let mut out = neocogi_com_sdk::ValueResult::ok(sentinel_wire);
                let before_calls = calls.load(Ordering::SeqCst);
                unsafe {{ ((*raw.vtable).round_trip)(raw.object, item, input_wire, &mut out) }};
                assert_eq!(unsafe {{ out.take() }}.err(), Some(expected));
                assert_eq!(calls.load(Ordering::SeqCst), before_calls);
                assert_eq!(drops.load(Ordering::SeqCst), 1);

                // 2. Return encode_inline failure: deliver an error, drop the box once.
                codec::DECODE_ERROR.with(|cell| cell.set(None));
                codec::ENCODE_ERROR.with(|cell| cell.set(Some(raw_error)));
                let drops = Arc::new(AtomicUsize::new(0));
                let item = ComBox::<IItemAbi>::new(Item(drops.clone()));
                let mut out = neocogi_com_sdk::ValueResult::ok(sentinel_wire);
                unsafe {{ ((*raw.vtable).round_trip)(raw.object, item, input_wire, &mut out) }};
                assert_eq!(unsafe {{ out.take() }}.err(), Some(expected));
                assert_eq!(calls.load(Ordering::SeqCst), before_calls + 1);
                assert_eq!(drops.load(Ordering::SeqCst), 1);

                // Caller preparation fails before the box crosses the boundary.
                let drops = Arc::new(AtomicUsize::new(0));
                let item = ComBox::<IItemAbi>::new(Item(drops.clone()));
                let result = service.round_trip(item, codec::CustomCodec {{ code: 7 }});
                assert_eq!(result.into_result().err(), Some(expected));
                assert_eq!(calls.load(Ordering::SeqCst), before_calls + 1);
                assert_eq!(drops.load(Ordering::SeqCst), 1);

                // Return decoding, buffer acquisition and tagged payload decoding
                // can each fail locally after a successful implementation call.
                codec::ENCODE_ERROR.with(|cell| cell.set(None));
                codec::DECODE_ERROR.with(|cell| cell.set(Some(raw_error)));
                assert_eq!(service.produce().into_result().err(), Some(expected));
                let mut buffer = neocogi_com_sdk::NcOutputBuffer::new();
                assert_eq!(service.fill(buffer.output(0, 1)).into_result(), Err(expected));
                assert!(buffer.is_empty());
                assert_eq!(service.visit().into_result().err(), Some(expected));
                assert_eq!(calls.load(Ordering::SeqCst), before_calls + 4);
                codec::DECODE_ERROR.with(|cell| cell.set(None));
            }}
        }}
        "#
    );
    super::name_ownership_tests::run_consumers_with_files(
        consumer,
        [("thunk value conversion normalization".into(), source)],
        &[],
        &["value_conversion_errors_normalize_and_drop_boxed_inputs"],
    );
}
