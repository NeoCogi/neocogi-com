//! Printed bindings must preserve values after macro syntax contexts are lost.
use crate as neocogi_idl;
use std::{fs, path::Path, process::Command};
use quote::quote;

/// Round trips alone cannot distinguish a direct slot from an unnecessary
/// pair of checked conversions. Inspect both sides of an isolated method.
#[test]
fn only_unrestricted_scalar_slots_skip_inline_conversion() {
    let emit = |ty: &str| {
        let source = format!("interface Echo {{ fn echo(&self, value: {ty}) -> {ty}; }}");
        let module = crate::parse_module(Path::new("proof/direct.ncidl"), &source).unwrap();
        let graph = crate::resolve_modules(vec![module]).unwrap();
        crate::generate_rust(&graph, "proof.direct").unwrap()
    };
    for ty in ["i8", "i16", "i32", "i64", "u8", "u16", "u32", "u64", "f32", "f64", "Guid", "Status"] {
        let code = emit(ty);
        for operation in ["encode_inline", "decode_inline", "write_inline"] {
            assert!(!code.contains(operation), "{ty} still calls {operation}");
        }
    }
    for ty in ["bool", "[u32; 2]", "ComOption<u32>"] {
        let code = emit(ty);
        assert!(
            code.contains("encode_inline") && code.contains("decode_inline") && code.contains("write_inline"),
            "{ty}"
        );
    }
}

/// A caller can edit a detached syntax model after parsing. Resolution
/// still owns the public metadata name and the private prefix.
#[test]
fn detached_declaration_cannot_capture_generated_names() {
    for name in [
        "IDL_NAMES",
        "__nc_value",
        "r#__nc_value",
        "__nc_idl_type_definition_0",
        "__nc_persist_value_Item",
    ] {
        let mut module = neocogi_idl::parse_module(Path::new("proof/names.ncidl"), "struct Anchor { value: u32 }").unwrap();
        let span = module.declarations[0].span.clone();
        module.declarations[0].name = name.to_owned();
        let neocogi_idl::ModuleGraphError::Resolution(error) = neocogi_idl::resolve_modules(vec![module]).unwrap_err() else {
            panic!("expected the generated name to fail resolution");
        };
        let diagnostic = error.diagnostics.iter().find(|diagnostic| diagnostic.code == "EIDL021").unwrap();
        assert!(diagnostic.message.contains(name));
        assert_eq!(diagnostic.labels[0].span, span);
    }
}

/// Expands the same value/interface macros used by an IDL consumer, then prints
/// them as standalone Rust. The resulting crate cannot benefit from mixed-site
/// contexts, so its runtime checks prove structural name separation as well.
#[test]
fn printed_bindings_preserve_authored_values_and_arguments() {
    let consumer = super::test_consumer::Consumer::new("printed-hygiene-proof").with_serialization();
    let project = &consumer.directory;
    for (module, source) in [
        ("values", include_str!("fixtures/identifier_hygiene.ncidl")),
        ("shadow", include_str!("fixtures/identifier_shadow.ncidl")),
        ("arguments", include_str!("fixtures/identifier_arguments.ncidl")),
        ("support", include_str!("fixtures/identifier_support.ncidl")),
    ] {
        let graph = neocogi_idl::resolve_modules(vec![neocogi_idl::parse_module(Path::new(&format!("proof/{module}.ncidl")), source).unwrap()]).unwrap();
        let generated = neocogi_idl::generate_rust(&graph, &format!("proof.{module}")).unwrap();
        // The backend already emitted the complete typed ABI. Printing and
        // reparsing cannot rely on proc-macro hygiene or a second contract parser.
        let parsed = syn::parse_file(&generated).unwrap();
        super::name_ownership_tests::check_private_bindings(&parsed, None);
        fs::write(project.path().join(format!("src/{module}.rs")), prettyplease::unparse(&parsed)).unwrap();
    }
    // Share the semantic assertions with the ordinary procedural-macro path.
    fs::write(project.path().join("src/lib.rs"), include_str!("fixtures/identifier_hygiene.rs")).unwrap();
    fs::create_dir(project.path().join("tests")).unwrap();
    fs::write(
        project.path().join("tests/public_value_wire.rs"),
        format!(
            "extern crate printed_hygiene_proof as fixture;\n{}",
            include_str!("fixtures/public_value_wire.rs")
        ),
    )
    .unwrap();
    let result = Command::new("cargo")
        .args(["test", "--offline", "--manifest-path"])
        .arg(project.path().join("Cargo.toml"))
        // Share the caller's build cache when available; all child work completes
        // before the temporary source project and standalone target are removed.
        .env(
            "CARGO_TARGET_DIR",
            std::env::var_os("CARGO_TARGET_DIR")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| project.path().join("target")),
        )
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        String::from_utf8_lossy(&result.stdout)
            .lines()
            .any(|line| line == "test public_wires_and_storage_preserve_bound_idl_types ... ok"),
        "cross-crate Wire/Storage case did not execute: {}",
        String::from_utf8_lossy(&result.stdout)
    );
    // Archives and floor runs must execute this case, even if others still pass.
    assert!(
        String::from_utf8_lossy(&result.stdout)
            .lines()
            .any(|line| line == "test keyword_dispatch::weak_and_near_keyword_members_execute ... ok"),
        "legal keyword member case did not execute: {}",
        String::from_utf8_lossy(&result.stdout)
    );
    assert!(
        String::from_utf8_lossy(&result.stdout)
            .lines()
            .any(|line| line == "test semantic_primitive_shadow::idl_u32_keeps_identity_and_physical_abi ... ok"),
        "IDL primitive ABI case did not execute: {}",
        String::from_utf8_lossy(&result.stdout)
    );
    assert!(
        String::from_utf8_lossy(&result.stdout)
            .lines()
            .any(|line| line == "test primitive_shadow::primitives_and_helpers_keep_owned_types ... ok"),
        "primitive/helper ownership case did not execute: {}",
        String::from_utf8_lossy(&result.stdout)
    );
}

/// Object expansion must survive printing with authored support names in both ownership modes.
#[test]
fn printed_object_bindings_keep_storage_and_support_names_private() {
    let consumer = super::test_consumer::Consumer::new("printed-object-storage-proof");
    let mut generated = String::from(
        r#"
        use neocogi_com_sdk::NcStatus;
        mod core {}
        type Result = ();
        type Send = ();
        type Sync = ();
        struct SharedComObject;
        struct ExclusiveComObject;
    "#,
    );
    generated += &super::name_ownership_tests::contract("interface IValue { fn value(&self) -> u32; }");
    for (name, options) in [
        ("Shared", quote! { interfaces(IValue) }),
        ("Exclusive", quote! { IValue, ownership = exclusive }),
    ] {
        let ident = syn::Ident::new(name, proc_macro2::Span::call_site());
        let object = syn::parse2(quote! { struct #ident<Result> { value: u32, _state: Result } }).unwrap();
        let expanded = crate::codegen::expand_com_object(syn::parse2(options).unwrap(), object);
        generated += &prettyplease::unparse(&syn::parse2(expanded).unwrap());
        generated += &format!(
            r#"
            impl<Result> IValue for {name}<Result> {{
                fn value(&self) -> u32 {{
                    self.value
                }}
            }}
        "#
        );
    }
    generated += r#"
        #[test]
        fn printed_implementations_execute_real_calls() {
            let shared = ::neocogi_com_sdk::ComArc::<IValueAbi>::new(Shared { value: 73, _state: () });
            assert_eq!(shared.value(), 73);
            let exclusive = neocogi_com_sdk::ComBox::<neocogi_com_sdk::IUnknown>::new(Exclusive { value: 91, _state: () });
            let projection = exclusive.query_ref::<IValueAbi>().unwrap();
            assert_eq!(projection.value(), 91);
            let owner = exclusive.query::<IValueAbi>().unwrap();
            assert_eq!(owner.value(), 91);
        }
    "#;
    fs::write(consumer.directory.path().join("src/lib.rs"), generated).unwrap();
    let output = Command::new("cargo")
        .args(["test", "--offline", "--manifest-path"])
        .arg(consumer.directory.path().join("Cargo.toml"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
}
