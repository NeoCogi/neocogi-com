//! The bundled enums use the ordinary resolver, reflection and call paths.
use std::{fs, path::Path, process::Command};
use neocogi_idl::{Declaration, DeclarationKind, IdlType, Method, ParameterPassing, ReturnPassing, parse_module, resolve_modules};

/// Builds a source under a chosen module name without explicit standard imports.
fn graph(name: &str, source: &str) -> neocogi_idl::ResolvedModules {
    resolve_modules(vec![parse_module(Path::new(&format!("proof/{name}.ncidl")), source).unwrap()]).unwrap()
}

#[test]
fn option_metadata_follows_the_bound_template() {
    let authored = parse_module(
        Path::new("neocogi/lang/OptionInstanceTools.ncidl"),
        "struct Wrapper<T> { value: T } struct Roots { standard: ComOption<u32>, authored: Wrapper<u32> }",
    )
    .unwrap();
    let graph = resolve_modules(vec![authored]).unwrap();
    let generated = neocogi_idl::generate_rust_with_source_map(&graph, "neocogi.lang.OptionInstanceTools").unwrap();
    let wrapper_at = generated
        .source
        .find("qualified_name: \"neocogi.lang.OptionInstanceTools.WrapperInstance")
        .unwrap();
    assert!(
        generated.source[wrapper_at..]
            .split_once("inline_schema:")
            .unwrap()
            .1
            .trim_start()
            .starts_with("::core::option::Option::None")
    );
    assert_eq!(generated.source.matches("inline_schema: ::core::option::Option::Some(").count(), 1);
}

/// Reads callable declarations through the model exposed to downstream tools.
fn methods(declaration: &Declaration) -> &[Method] {
    let DeclarationKind::Interface(interface) = &declaration.kind else {
        panic!("interface expected")
    };
    &interface.methods
}

/// Authored delivery and the closed slot rule describe separate parts of a method.
#[test]
fn public_model_exposes_authored_delivery_and_resolved_passing() {
    let source = r#"
        interface IItem {}
        interface ICatalog {
            fn required(&self, item: &IItem) -> &IItem;
            fn optional(&self, item: OPTIONAL<&IItem>) -> OPTIONAL<&IItem>;
            fn required_mut(&mut self, item: &mut IItem) -> &mut IItem;
            fn optional_mut(&mut self, item: OPTIONAL<&mut IItem>) -> OPTIONAL<&mut IItem>;
            #[scoped]
            fn visit(&self) -> OPTIONAL<&IItem>;
            #[scoped]
            fn visit_mut(&self) -> OPTIONAL<&mut IItem>;
        }
        interface ILookup<T> {
            fn lookup(&mut self, item: OPTIONAL<T>) -> OPTIONAL<T>;
        }
        struct Use { lookup: ComArc<ILookup<&mut IItem>> }
    "#;
    let expected = [
        ReturnPassing::BorrowedResult { mutable: false },
        ReturnPassing::TaggedBorrow { mutable: false, scoped: false },
        ReturnPassing::BorrowedResult { mutable: true },
        ReturnPassing::TaggedBorrow { mutable: true, scoped: false },
        ReturnPassing::TaggedBorrow { mutable: false, scoped: true },
        ReturnPassing::TaggedBorrow { mutable: true, scoped: true },
    ];
    for (import, name) in [
        ("", "ComOption"),
        ("extern neocogi.lang; use neocogi.lang::ComOption;", "ComOption"),
        ("", "neocogi::lang::ComOption"),
    ] {
        let source = format!("{import}\n{}", source.replace("OPTIONAL", name));
        let parsed = parse_module(Path::new("proof/slots.ncidl"), &source).unwrap();
        let authored = methods(parsed.declaration("ICatalog").unwrap());
        assert_eq!(
            authored.iter().map(Method::is_scoped).collect::<Vec<_>>(),
            [false, false, false, false, true, true]
        );
        assert!(matches!(authored[1].output, IdlType::Named(_)));
        assert!(authored.iter().all(|method| method.return_passing().is_none()));
        assert!(authored.iter().flat_map(|method| &method.parameters).all(|input| input.passing().is_none()));

        let graph = resolve_modules(vec![parsed]).unwrap();
        let module = graph.module("proof.slots").unwrap();
        let closed = methods(module.declaration_model("ICatalog").unwrap());
        assert_eq!(closed.iter().map(Method::return_passing).collect::<Vec<_>>(), expected.map(Some));
        assert!(closed[4].is_scoped());
        let IdlType::Named(output) = &closed[1].output else {
            panic!("optional result must keep its bound enum")
        };
        let bound = module.declaration_model(output.segments.last().unwrap()).unwrap();
        let DeclarationKind::Enum(enumeration) = &bound.kind else {
            panic!("resolved enum")
        };
        let neocogi_idl::VariantFields::Tuple(fields) = &enumeration.variants[1].fields else {
            panic!("present case")
        };
        assert!(matches!(fields.as_slice(), [IdlType::Borrowed(_)]));
        let IdlType::Named(input) = &closed[1].parameters[0].ty else {
            panic!("optional input must keep its bound enum")
        };
        assert_eq!(input.segments, output.segments);
        assert_eq!(
            closed
                .iter()
                .flat_map(|method| &method.parameters)
                .map(|input| input.passing())
                .collect::<Vec<_>>(),
            [
                Some(ParameterPassing::SharedBorrow),
                Some(ParameterPassing::TaggedBorrow),
                Some(ParameterPassing::MutableBorrow),
                Some(ParameterPassing::TaggedBorrow),
            ]
        );

        let template = module.templates().iter().find(|declaration| declaration.name == "ILookup").unwrap();
        let DeclarationKind::Interface(template) = &template.kind else {
            unreachable!()
        };
        assert_eq!(template.methods[0].parameters[0].passing(), None);
        assert_eq!(template.methods[0].return_passing(), None);
        let specialization = module
            .declarations()
            .iter()
            .find(|declaration| declaration.specialization.is_some() && matches!(declaration.kind, DeclarationKind::Interface(_)))
            .unwrap();
        let lookup = &methods(specialization)[0];
        assert_eq!(lookup.parameters[0].passing(), Some(ParameterPassing::TaggedBorrow));
        assert_eq!(lookup.return_passing(), Some(ReturnPassing::TaggedBorrow { mutable: true, scoped: false }));
    }

    let local = graph(
        "local_slots",
        "enum ComOption<T> { Missing, Present(T) } interface ICatalog { fn value(&self) -> ComOption<u32>; }",
    );
    let value = &methods(local.module("proof.local_slots").unwrap().declaration_model("ICatalog").unwrap())[0];
    assert_eq!(value.return_passing(), Some(ReturnPassing::Copied));
    assert!(matches!(value.output, IdlType::Named(_)));
}

/// The bundled template reaches identical closed identities through both import
/// paths; prelude lookup still preserves ordinary lexical shadowing.
#[test]
fn option_is_an_ordinary_shadowable_library_enum() {
    let library = parse_module(Path::new("neocogi/lang.ncidl"), neocogi_com::__NC_LANG_IDL_SOURCE).unwrap();
    assert!(
        library.declaration("ComOption").unwrap().explicit_id.is_none(),
        "the bundled template derives identity from its name"
    );
    let implicit = graph("first", "struct Value { value: ComOption<u32> }");
    let explicit = graph(
        "second",
        "extern neocogi.lang; use neocogi.lang::ComOption; struct Value { value: ComOption<u32> }",
    );
    let instance = |graph: &neocogi_idl::ResolvedModules, owner| {
        let module = graph.module(owner).unwrap();
        let declaration = module.declarations().iter().find(|declaration| declaration.specialization.is_some()).unwrap();
        let DeclarationKind::Enum(value) = &declaration.kind else {
            panic!("ordinary enum expected")
        };
        assert_eq!(value.variants.iter().map(|variant| variant.name.as_str()).collect::<Vec<_>>(), ["None", "Some"]);
        assert!(graph.values().definitions[&module.declaration(&declaration.name).unwrap().qualified_name].copied);
        let identity = module.declaration(&declaration.name).unwrap();
        identity.clone()
    };
    let first = instance(&implicit, "proof.first");
    let second = instance(&explicit, "proof.second");
    assert_eq!((first.id, first.abi_signature), (second.id, second.abi_signature));
    let local = graph("local", "enum ComOption<T> { Missing, Present(T) } struct Value { value: ComOption<u32> }");
    assert!(local.module("neocogi.lang").is_none());
    let named = graph("named", "struct Option { value: u32 } struct Value { value: Option }");
    assert!(named.module("neocogi.lang").is_none());
}

/// A local ComResult shadows the prelude while a qualified path still names
/// the compiler's ordinary two-parameter enum.
#[test]
fn result_is_an_ordinary_shadowable_library_enum() {
    let local = graph("shadow", "enum ComResult<T> { Custom(T) } struct Local { value: ComResult<u32> }");
    assert!(local.module("neocogi.lang").is_none());
    let source = "enum ComResult<T> { Custom(T) }
        struct Both { local: ComResult<u32>, standard: neocogi::lang::ComResult<u32, Status> }";
    let graph = graph("both", source);
    let module = graph.module("proof.both").unwrap();
    let variant_names = |declaration: &Declaration| {
        let DeclarationKind::Enum(enumeration) = &declaration.kind else {
            panic!("enum expected")
        };
        enumeration.variants.iter().map(|variant| variant.name.clone()).collect::<Vec<_>>()
    };
    let variants = module
        .declarations()
        .iter()
        .filter(|declaration| declaration.specialization.is_some())
        .map(variant_names)
        .collect::<Vec<_>>();
    assert!(variants.contains(&vec!["Custom".to_owned()]));
    assert!(variants.contains(&vec!["Ok".to_owned(), "Err".to_owned()]));
}

/// Only the resolved, outermost bundled status result changes a method's contract.
#[test]
fn method_status_uses_bound_identity_after_substitution() {
    let resolved = graph(
        "status",
        r#"
        enum ComResult<T, E> { First(T), Second(E) }
        interface Local {
            fn shadow(&self) -> ComResult<u32, Status>;
            fn nested(&self) -> ComOption<neocogi::lang::ComResult<u32, Status>>;
            fn other(&self) -> neocogi::lang::ComResult<u32, bool>;
            fn explicit(&self) -> neocogi::lang::ComResult<u32, Status>;
        }
        interface Generic<T> { fn read(&self) -> T; }
        interface Closed: Generic<neocogi::lang::ComResult<u32, Status>> {}
    "#,
    );
    let module = resolved.module("proof.status").unwrap();
    let slots = methods(module.declaration_model("Local").unwrap());
    assert_eq!(slots.iter().map(Method::is_fallible).collect::<Vec<_>>(), [false, false, false, true]);
    let generic = module.declarations().iter().find(|item| item.name.starts_with("GenericInstance")).unwrap();
    let [read] = methods(generic) else { panic!("one specialized read slot") };
    assert!(read.is_fallible());
    assert!(matches!(read.output, IdlType::Scalar(neocogi_idl::ScalarType::U32)));
    for spelling in ["Option<u32>", "Result<u32, Status>"] {
        let source = format!("interface Missing {{ fn read(&self) -> {spelling}; }}");
        let module = parse_module(Path::new("proof/missing.ncidl"), &source).unwrap();
        assert!(resolve_modules(vec![module]).is_err());
    }
}

/// Generic payloads cannot smuggle borrows, ownership transfer, or infinite layouts into calls.
#[test]
fn ordinary_optional_payload_rules_apply_at_every_use_site() {
    for source in [
        "struct Invalid { value: ComOption<&IUnknown> }",
        "struct Invalid { value: ComOption<&mut IUnknown> }",
        "interface Invalid { fn text(&self) -> ComOption<String>; }",
        "struct Invalid { child: ComOption<Invalid> }",
        "struct Invalid { value: ComOption<[u8]> }",
    ] {
        assert!(
            resolve_modules(vec![parse_module(Path::new("proof/invalid.ncidl"), source).unwrap()]).is_err(),
            "{source}"
        );
    }
    graph("tree", "struct Tree { children: ComOption<Vec<Tree>> }");
    let source = "enum Substitute<T> { Value(T) }";
    assert!(resolve_modules(vec![parse_module(Path::new("neocogi/lang.ncidl"), source).unwrap()]).is_err());
}

/// Uses names recovered from declarations so the fixture never guesses specialization hashes.
#[test]
fn optional_copied_values_and_borrowed_owned_values_cross_com() {
    // The first base has only a status-bearing direct borrow. Its prefix must
    // still work through the derived marker in a downstream crate.
    let source = concat!(
        include_str!("../examples/generic_values.ncidl"),
        "
        interface IVisit {
            #[scoped] fn visit(&self, available: bool) -> ComResult<&IToken, Status>;
        }
        interface IDerivedVisit: IVisit {}
    "
    );
    let resolved = graph("options", source);
    let module = resolved.module("proof.options").unwrap();
    let DeclarationKind::Struct(names) = &module.declaration_model("OptionalValues").unwrap().kind else {
        unreachable!()
    };
    let mut generated = String::from(r#"include!(concat!(env!("OUT_DIR"), "/ncidl.include.rs"));"#);
    for (field, alias) in [
        (&names.fields[0], "MaybeCount"),
        (&names.fields[1], "MaybeText"),
        (&names.fields[2], "MaybeToken"),
        (&names.fields[3], "MaybeFlag"),
        (&names.fields[5], "Selection"),
    ] {
        let IdlType::Named(name) = &field.ty else { unreachable!() };
        generated += &format!(
            "\n/// Test-facing name for a resolved ordinary enum.\npub use {} as {alias};\n",
            name.rust_path()
        );
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let project = tempfile::tempdir().unwrap();
    fs::create_dir(project.path().join("src")).unwrap();
    fs::write(project.path().join("Cargo.toml"), format!("[package]\nname='option-proof'\nversion='0.0.0'\nedition='2024'\nlinks='nc_contract_70726f6f662e6f7074696f6e73'\n[workspace]\n[dependencies]\nneocogi-com-sdk={{path={:?}}}\n", root.join("crates/com"))).unwrap();
    let manifest = project.path().join("Cargo.toml");
    fs::write(
        &manifest,
        fs::read_to_string(&manifest).unwrap() + &format!("\n[build-dependencies]\nneocogi-idl={{path={:?}}}\n", root.join("crates/idl")),
    )
    .unwrap();
    fs::create_dir_all(project.path().join("idl/proof")).unwrap();
    fs::write(project.path().join("idl/proof/options.ncidl"), source).unwrap();
    fs::write(
        project.path().join("build.rs"),
        "fn main() { neocogi_idl::cargo::Module::new(\"idl\", \"proof/options.ncidl\").build().unwrap(); }",
    )
    .unwrap();
    fs::write(project.path().join("src/contract.rs"), generated).unwrap();
    fs::write(project.path().join("src/lib.rs"), include_str!("fixtures/standard_library.rs")).unwrap();
    let cargo = |command: &str| {
        Command::new("cargo")
            .args([command, "--offline", "--manifest-path"])
            .arg(&manifest)
            .env(
                "CARGO_TARGET_DIR",
                std::env::var_os("CARGO_TARGET_DIR").unwrap_or_else(|| root.join("target").into_os_string()),
            )
            .output()
            .unwrap()
    };
    let result = cargo("test");
    assert!(
        result.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    // Keep the template witness intact and give only the constructor proof
    // a unit variant where it requires a function taking the declared payload.
    for payload in ["u32", "&IToken"] {
        let source = format!("interface IToken {{}} interface Reader {{ fn get(&self) -> ComOption<{payload}>; }}");
        let bindings = neocogi_idl::generate_rust(&graph("options", &source), "proof.options").unwrap();
        let (before, proof) = bindings.split_once("fn assert_variants").unwrap();
        let (signature, rest) = proof.split_once("::Some;").unwrap();
        let invalid = format!("{before}fn assert_variants{signature}::None;{rest}");
        fs::write(project.path().join("src/lib.rs"), invalid).unwrap();
        let result = cargo("check");
        let errors = String::from_utf8_lossy(&result.stderr);
        assert!(
            !result.status.success() && errors.contains("E0308") && errors.contains("::None"),
            "{payload}: {errors}"
        );
    }
}
