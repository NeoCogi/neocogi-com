//! Intrinsic spellings share identities while ownership remains explicit.
use std::path::Path;
use neocogi_idl::{IdlType, DeclarationKind, parse_module, resolve_modules};

/// Resolves one isolated source under a fixed logical identity for ABI comparisons.
fn graph(source: &str) -> neocogi_idl::ResolvedModules {
    resolve_modules(vec![parse_module(Path::new("proof/intrinsics.ncidl"), source).unwrap()]).unwrap()
}

/// Nonintrinsic names use ordinary declarations, even when they name containers.
#[test]
fn former_slice_and_array_aliases_are_ordinary_names() {
    let resolved = graph("struct Slice<T> { item: T } struct Array<T> { item: T } struct Data { a: Slice<u8>, b: Array<bool> }");
    assert!(resolved.module("proof.intrinsics").unwrap().declaration("Data").is_some());
}

/// Closing a borrowed generic referent selects the ordinary slice calling convention.
#[test]
fn generic_slice_referents_normalize_after_substitution() {
    let resolved = graph("interface IInput<T> { fn read(&self, values: &T) -> Result<()>; } interface Reader: IInput<[u32]> {}");
    let module = &resolved.modules()[0];
    let instance = module.declarations().iter().find(|value| value.specialization.is_some()).unwrap();
    let DeclarationKind::Interface(interface) = &instance.kind else {
        panic!("interface instance expected")
    };
    let method = &interface.methods[0];
    assert_eq!(method.parameters[0].ty, IdlType::Slice(Box::new(IdlType::Scalar(neocogi_idl::ScalarType::U32))));
    neocogi_idl::generate_rust(&resolved, "proof.intrinsics").unwrap();
}

/// A borrowed spelling cannot silently become owned storage in a record.
#[test]
fn vector_fields_own_values_and_slice_fields_are_rejected() {
    let resolved = graph("struct Node { children: Vec<Node> }");
    assert!(matches!(
        resolved.values().definitions["proof.intrinsics.Node"].fields[0],
        neocogi_idl::ValueType::Sequence(_)
    ));
    for field in ["&[u8]", "[u8]", "Vec<[u8]>"] {
        let source = format!("struct Data {{ items: {field} }}");
        let parsed = parse_module(Path::new("proof/invalid.ncidl"), &source).unwrap();
        let error = resolve_modules(vec![parsed]).unwrap_err().to_string();
        assert!(error.contains("EIDL060"), "{field}: {error}");
    }
}

/// Intrinsic counts are fixed compile-time integers, with no implicit evaluator.
#[test]
fn arrays_reject_nonliteral_or_out_of_range_lengths() {
    for ty in [
        "[u8;]",
        "[u8; u32]",
        "[u8; -1]",
        "[u8; 4294967296]",
        "[u8; {1 + 1}]",
    ] {
        let source = format!("struct Data {{ items: {ty} }}");
        assert!(parse_module(Path::new("proof/invalid.ncidl"), &source).is_err(), "{ty}");
    }
    graph("struct Empty { items: [u8; 0] }");
}

/// Named generic constructors use the same parsed argument list and binder.
#[test]
fn intrinsic_arity_is_checked_after_parsing() {
    for constructor in ["Vec", "ComArc", "ComWeak", "ComBox"] {
        for arguments in ["", "<u8, u32>"] {
            let source = format!("struct Data {{ items: {constructor}{arguments} }}");
            let parsed = parse_module(Path::new("proof/invalid.ncidl"), &source).unwrap();
            let error = resolve_modules(vec![parsed]).unwrap_err().to_string();
            assert!(error.contains("expects one type argument"), "{source}: {error}");
        }
    }
    let parsed = parse_module(
        Path::new("proof/invalid.ncidl"),
        "struct Alpha { item: Missing } interface Item {} interface Invalid: ComArc<Item> {}",
    ).unwrap();
    let error = resolve_modules(vec![parsed]).unwrap_err().to_string();
    assert!(error.contains("unknown IDL type \"Missing\""), "{error}");
    assert!(error.contains("interface base must resolve to a named interface"), "{error}");
}

/// Empty arrays are legal storage, but an actual callable value representation
/// must be expressible in portable C before Rust bindings are generated.
#[test]
fn zero_length_arrays_reject_each_reachable_callable_wire() {
    for source in [
        "interface IUse { fn take(&self, value: [u64; 0]); }",
        "interface IUse { fn get(&self) -> Result<[[u8; 0]; 2]>; }",
        "struct Data { empty: [u64; 0], stamp: u8 } interface IUse { fn take(&self, value: Data); }",
        "interface IUse { fn take(&self, value: Option<[u8; 0]>); }",
        "interface IUse { fn take(&self, values: &[[u32; 0]]); }",
        "interface IUse { fn fill(&mut self, values: &mut [[u32; 0]]) -> Result<()>; }",
        "struct Data { items: Vec<[u8; 0]> } interface IUse { fn take(&self, value: &Data); }",
        "interface ITemplate<T> { fn take(&self, value: T); } interface IUse: ITemplate<[u8; 0]> {}",
    ] {
        let input = parse_module(Path::new("proof/wire.ncidl"), source).unwrap();
        let neocogi_idl::ModuleGraphError::Resolution(error) = resolve_modules(vec![input]).unwrap_err() else {
            panic!("expected a source-located slot error");
        };
        let [diagnostic] = error.diagnostics.as_slice() else {
            panic!("expected a single slot diagnostic for {source}: {error}");
        };
        assert_eq!(diagnostic.code, "EIDL101", "{error}");
        assert!(diagnostic.message.contains("zero-length fixed array"), "{error}");
        assert_eq!(diagnostic.labels[0].span.path(), "proof/wire.ncidl");
    }
}

/// The bound supplying graph determines the wire. Cycles through Vec must
/// complete, and phantom type arguments must not create fields.
#[test]
fn zero_length_array_admission_tracks_specialized_fields() {
    let owner = parse_module(
        Path::new("proof/library.ncidl"),
        "struct Node<T> { children: Vec<Node<T>>, item: T }
         struct Phantom<T> { item: u8 }",
    )
    .unwrap();
    for (argument, portable) in [("[u8; 1]", true), ("[u8; 0]", false)] {
        let use_site = parse_module(
            Path::new("proof/wire.ncidl"),
            &format!(
                "extern proof.library; use proof.library::{{Node, Phantom}};
                 struct Stored {{ field: Node<[u8; 0]> }}
                 interface IUse {{
                     fn borrow(&self, value: &Node<{argument}>);
                     fn phantom(&self, value: Phantom<[u8; 0]>);
                 }}"
            ),
        )
        .unwrap();
        let result = resolve_modules(vec![owner.clone(), use_site]);
        if portable {
            let graph = result.unwrap();
            assert!(neocogi_idl::generate_rust(&graph, "proof.wire").is_ok());
        } else {
            let error = result.unwrap_err().to_string();
            assert!(error.contains("EIDL101") && error.contains("IUse::borrow parameter value"), "{error}");
        }
    }
}

/// Resolver acceptance is backed by compiling and calling generated bindings.
#[test]
fn copied_arrays_compile_and_cross_real_com_thunks() {
    let resolved = graph(
        r#"
        struct Flags { bits: [[bool; 2]; 2] }
        interface IArrays {
            fn echo(&self, value: [bool; 3]) -> Result<[bool; 3]>;
            fn record(&self, value: Flags) -> Result<Flags>;
            fn input(&self, values: &[[bool; 3]]) -> Result<u32>;
            fn output(&self, values: &mut [[bool; 3]]) -> Result<()>;
        }
    "#,
    );
    assert!(resolved.values().definitions["proof.intrinsics.Flags"].copied);
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let project = tempfile::tempdir().unwrap();
    std::fs::create_dir(project.path().join("src")).unwrap();
    std::fs::write(
        project.path().join("Cargo.toml"),
        format!(
            "[package]\nname='array-proof'\nversion='0.0.0'\nedition='2024'\n[workspace]\n[dependencies]\nneocogi-com-sdk={{path={:?}}}\n",
            root.join("crates/com")
        ),
    )
    .unwrap();
    let generated = neocogi_idl::generate_rust(&resolved, "proof.intrinsics").unwrap();
    std::fs::write(
        project.path().join("src/lib.rs"),
        generated + "\n" + include_str!("fixtures/arrays.rs").replace("//!", "//").as_str(),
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
}
