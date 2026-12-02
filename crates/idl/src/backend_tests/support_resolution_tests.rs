//! Executable normal/printed consumers cover support lookup in plugin and decoder emission.
use std::{fs, process::Command};
use proc_macro2::TokenStream;
use quote::quote;

/// Every record entrypoint delegates to the same default-decoding policy.
#[derive(Clone, Copy, Debug)]
enum Decoder {
    /// Rust-local persistent data derives the decoder without a COM value layout.
    Derive,
    /// Copied ABI records emit a decoder alongside their checked value codec.
    Copied,
    /// Owned ABI records use that same decoder with owned value storage.
    Owned,
}

/// Renders the actual expander output as source, deliberately losing syntax contexts.
fn printed(tokens: TokenStream) -> String {
    prettyplease::unparse(&syn::parse2(tokens).unwrap())
}

/// Emits the target record normally or directly through its production expander.
fn decoder_source(style: Decoder, unrelated_return: bool, expand: bool) -> String {
    let record: syn::ItemStruct = syn::parse_quote! {
        struct Settings { value: u32, enabled: bool }
    };
    let declaration = match (style, expand) {
        (Decoder::Derive, false) => quote! { #[derive(neocogi_com_sdk::ComDeserialize)] #[com_deserialize(default)] #record }.to_string(),
        (Decoder::Derive, true) => {
            let input = syn::parse2(quote! { #[com_deserialize(default)] #record }).unwrap();
            let implementation = crate::codegen::expand_com_deserialize_derive(input).unwrap();
            printed(quote! { #record #implementation })
        }
        (Decoder::Copied | Decoder::Owned, _) => {
            let retained = if matches!(style, Decoder::Owned) { ", retained: Vec<u8>" } else { "" };
            super::name_ownership_tests::contract(&format!("#[persistence(default)] struct Settings {{ value: u32, enabled: bool{retained} }}"))
        }
    };
    let retained = if matches!(style, Decoder::Owned) { ", retained: vec![]" } else { "" };
    let inherent = if unrelated_return {
        "fn default() -> u32 { 123 }"
    } else {
        &format!("fn default() -> Self {{ Self {{ value: 123, enabled: false{retained} }} }}")
    };
    format!(
        r#"
        #![allow(dead_code)]
        {declaration}
        impl ::core::default::Default for Settings {{
            fn default() -> Self {{ Self {{ value: 7, enabled: true{retained} }} }}
        }}
        impl Settings {{ {inherent} }}
        #[derive(neocogi_com_sdk::ComSerialize)]
        struct Prefix {{ value: u32 }}
        #[derive(neocogi_com_sdk::ComSerialize)]
        struct Complete {{ value: u32, enabled: bool }}
        #[test]
        fn trait_defaults_apply_only_to_absent_fields() {{
            let empty = neocogi_com_serialization::ncb::from_slice::<Settings>(b"NCB\x01\0\0\0\0").unwrap();
            assert_eq!((empty.value, empty.enabled), (7, true));
            let prefix = neocogi_com_serialization::ncb::to_vec(&Prefix {{ value: 73 }}).unwrap();
            let partial = neocogi_com_serialization::ncb::from_slice::<Settings>(&prefix).unwrap();
            assert_eq!((partial.value, partial.enabled), (73, true));
            let mut complete = neocogi_com_serialization::ncb::to_vec(&Complete {{ value: 91, enabled: false }}).unwrap();
            let full = neocogi_com_serialization::ncb::from_slice::<Settings>(&complete).unwrap();
            assert_eq!((full.value, full.enabled), (91, false));
            *complete.last_mut().unwrap() = 2; // A present malformed bool cannot become its default.
            assert!(neocogi_com_serialization::ncb::from_slice::<Settings>(&complete).is_err());
            assert!(neocogi_com_serialization::ncb::from_slice::<Settings>(&prefix[..prefix.len()-1]).is_err());
        }}
    "#
    )
}

/// Emits one independent plugin case so one namespace failure cannot mask another.
fn plugin_source(shadow: &str, explicit_version: bool, expand: bool) -> String {
    let version = explicit_version.then(|| quote! { , version = "4.5.6" });
    let args = quote! { name = "nc.tests.support_resolution" #version };
    let function: syn::ItemFn = syn::parse_quote! {
        fn acquire(_runtime: neocogi_com_sdk::RuntimeHandle) -> Result<neocogi_com_sdk::ComArc<IRootAbi>, neocogi_com_sdk::NcStatus> {
            Ok(::neocogi_com_sdk::ComArc::new(Root))
        }
    };
    let plugin = if expand {
        printed(crate::codegen::expand_plugin(syn::parse2(args).unwrap(), function).unwrap())
    } else {
        quote! { #[neocogi_com_sdk::plugin(#args)] #function }.to_string()
    };
    let bindings = super::name_ownership_tests::contract("interface IRoot { fn value(&self) -> Result<u32>; }");
    let expected = if explicit_version {
        r#""4.5.6""#
    } else {
        r#"::core::env!("CARGO_PKG_VERSION")"#
    };
    format!(
        r#"
        #![allow(dead_code, non_snake_case, unused_macros)]
        {bindings}
        #[neocogi_com_sdk::com_object(interfaces(IRoot))]
        struct Root;
        impl IRoot for Root {{ fn value(&self) -> Result<u32, neocogi_com_sdk::NcStatus> {{ Ok(73) }} }}
        {shadow}
        {plugin}
        #[test]
        fn descriptor_and_acquisition_use_generator_support() {{
            let descriptor = plugin_descriptor();
            // SAFETY: the generated descriptor's text is static in this executable.
            assert_eq!(unsafe {{ descriptor.plugin_version.as_str() }}.unwrap(), {expected});
            // SAFETY: The process host supplies its static graph and the generated
            // adapter returns a selected result arm with the exact factory identity.
            let raw = unsafe {{
                descriptor.acquire.unwrap()(neocogi_com_host::initialize_process())
                    .try_into_raw_owner(<IRootAbi as neocogi_com_sdk::ComInterface>::INTERFACE_ID)
            }}.unwrap();
            // SAFETY: the successful transfer has a live common prefix, whose
            // identity remains IRoot even though its raw transport is erased.
            assert_eq!(unsafe {{ *(*raw.view.vtable).interface_id }}, <IRootAbi as neocogi_com_sdk::ComInterface>::INTERFACE_ID);
            // SAFETY: Factory completion established the exact signed IRoot view
            // and transferred one live reference.
            let root = unsafe {{ neocogi_com_sdk::ComArc::<IRootAbi>::from_raw(raw.cast()) }};
            assert_eq!(root.value().unwrap(), 73);
        }}
    "#
    )
}

/// Executes each real consumer and accumulates independent failures for useful baseline evidence.
fn run_cases(consumer: super::test_consumer::Consumer, cases: impl IntoIterator<Item = (String, String)>) {
    let mut failures = Vec::new();
    for (name, source) in cases {
        fs::write(consumer.directory.path().join("src/lib.rs"), source).unwrap();
        let output = Command::new("cargo")
            .args(["test", "--offline", "--manifest-path"])
            .arg(consumer.directory.path().join("Cargo.toml"))
            .output()
            .unwrap();
        if !output.status.success() {
            failures.push(format!(
                "{name}:\n{}\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            ));
        } else {
            assert!(
                String::from_utf8_lossy(&output.stdout).contains("1 passed"),
                "{name}: no semantic test executed"
            );
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Both a wrong-return-type inherent method and a plausible wrong value must be harmless.
#[test]
fn every_decoder_entrypoint_selects_trait_defaults_in_normal_and_printed_rust() {
    run_cases(
        super::test_consumer::Consumer::new("support-resolution-proof").with_serialization(),
        [Decoder::Derive, Decoder::Copied, Decoder::Owned].into_iter().flat_map(|style| {
            [false, true].into_iter().flat_map(move |unrelated| {
                // IDL already emits complete printed Rust; only standalone derives
                // have distinct ordinary procedural and explicit printed paths.
                let expansions = if matches!(style, Decoder::Derive) { vec![false, true] } else { vec![true] };
                expansions.into_iter().map(move |expand| {
                    (
                        format!("{style:?}, unrelated return={unrelated}, printed={expand}"),
                        decoder_source(style, unrelated, expand),
                    )
                })
            })
        }),
    );
}

/// Value and macro namespaces have separate adversarial controls, including silent wrong metadata.
#[test]
fn plugin_support_lookup_is_explicit_in_normal_and_printed_rust() {
    let cases = [
        ("control", "", false),
        ("Some wrong arity", "fn Some() {}", false),
        (
            "Some wrong value",
            r#"const fn Some(_: unsafe extern "C" fn(*const neocogi_com_sdk::NcHostApi, *mut neocogi_com_sdk::ComRaw<neocogi_com_sdk::IUnknown>) -> neocogi_com_sdk::NcStatus) -> Option<unsafe extern "C" fn(*const neocogi_com_sdk::NcHostApi, *mut neocogi_com_sdk::ComRaw<neocogi_com_sdk::IUnknown>) -> neocogi_com_sdk::NcStatus> { None }"#,
            false,
        ),
        ("env wrong type", "macro_rules! env { ($key:literal) => { 99_u32 }; }", false),
        ("env wrong value", "macro_rules! env { ($key:literal) => { \"99.0.0\" }; }", false),
        ("explicit version", "macro_rules! env { ($key:literal) => { 99_u32 }; }", true),
    ];
    run_cases(
        super::test_consumer::Consumer::new("plugin-support-resolution-proof").with_host_owner(),
        cases
            .into_iter()
            .flat_map(|(name, shadow, version)| [false, true].map(move |expand| (format!("{name}, printed={expand}"), plugin_source(shadow, version, expand)))),
    );
}

/// Only the version selected by the implementation participates in descriptor admission.
#[test]
fn plugin_version_is_validated_in_the_plugin_crate() {
    let consumer = super::test_consumer::Consumer::new("plugin-version-proof").with_host_owner();
    let path = consumer.directory.path().join("Cargo.toml");
    let manifest = fs::read_to_string(&path).unwrap();
    for (length, explicit, succeeds) in [(128, false, true), (129, false, false), (129, true, true)] {
        let prefix = "1.2.3-";
        let version = format!("{prefix}{}", "x".repeat(length - prefix.len()));
        fs::write(&path, manifest.replacen("version='0.0.0'", &format!("version='{version}'"), 1)).unwrap();
        fs::write(consumer.directory.path().join("src/lib.rs"), plugin_source("", explicit, false)).unwrap();
        let output = Command::new("cargo")
            .args(["test", "--offline", "--manifest-path"])
            .arg(&path)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.success(), succeeds, "{length} bytes, explicit={explicit}:\n{stderr}");
        if succeeds {
            assert!(String::from_utf8_lossy(&output.stdout).contains("test descriptor_and_acquisition_use_generator_support ... ok"));
        } else {
            assert!(
                stderr.contains("error[E0080]") && stderr.contains("invalid plugin descriptor version"),
                "{stderr}"
            );
        }
    }
}

/// Const evaluation sees the resolved GUIDs even when authored paths differ.
#[test]
fn plugin_rejects_invalid_resolved_contracts() {
    let consumer = super::test_consumer::Consumer::new("plugin-dependency-proof");
    for (root, dependencies, message) in [
        ("IUnknown", "[FIRST, ALIAS]", "duplicate plugin dependency GUID"),
        ("IUnknown", "[NIL]", "nil plugin dependency"),
        ("IUnknown", "[SELF]", "self plugin dependency"),
        ("Unsigned", "[]", "unsigned plugin root"),
    ] {
        let source = format!(
            r#"
            use neocogi_com_sdk::{{ComArc, IUnknown, NcGuid, NcStatus, RuntimeHandle, guid_from_qualified_name}};
            const FIRST: NcGuid = guid_from_qualified_name("nc.tests.Other");
            const ALIAS: NcGuid = FIRST;
            const NIL: NcGuid = NcGuid::nil();
            const SELF: NcGuid = guid_from_qualified_name("nc.tests.Dependency");
            struct Unsigned;
            unsafe impl neocogi_com_sdk::__NcSupportedBy<Unsigned> for Unsigned {{}}
            unsafe impl neocogi_com_sdk::ComInterface for Unsigned {{
                const INTERFACE_ID: neocogi_com_sdk::NcInterfaceId =
                    neocogi_com_sdk::NcInterfaceId::new(FIRST, neocogi_com_sdk::NcAbiDigest::EMPTY);
                const THREADING: neocogi_com_sdk::NcAbiThreadingMode = neocogi_com_sdk::NcAbiThreadingMode::LocalOnly;
                type VTable = neocogi_com_sdk::IUnknownVTable;
            }}
            #[neocogi_com_sdk::plugin(name = "nc.tests.Dependency", dependencies = {dependencies})]
            fn root(_: RuntimeHandle) -> Result<ComArc<{root}>, NcStatus> {{ unreachable!() }}
        "#
        );
        fs::write(consumer.directory.path().join("src/lib.rs"), source).unwrap();
        let output = Command::new("cargo")
            .args(["check", "--offline", "--manifest-path"])
            .arg(consumer.directory.path().join("Cargo.toml"))
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            !output.status.success() && stderr.contains("error[E0080]") && stderr.contains(message),
            "{stderr}"
        );
    }
}
