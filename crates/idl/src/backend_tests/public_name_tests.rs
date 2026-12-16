//! Public namespace rules are checked at authored inputs and through real COM callers.
use std::{fs, path::Path, process::Command};

/// Resolve a complete authored module without creating a Rust consumer first.
fn resolve(source: &str) -> Result<crate::ResolvedModules, crate::ModuleGraphError> {
    crate::resolve_modules(vec![crate::parse_module(Path::new("proof/names.ncidl"), source).unwrap()])
}

/// Prefix names depend on physical shape, including templates never instantiated.
#[test]
fn physical_prefix_conflicts_are_rejected_at_authored_methods() {
    for generic in ["", "<T>"] {
        for (base, name) in [("", "unknown"), (": Parent", "base")] {
            let source = format!("interface Parent {{}}\ninterface Invalid{generic}{base} {{\n fn {name}(&self) -> u32;\n}}");
            let error = resolve(&source).unwrap_err();
            let crate::ModuleGraphError::Resolution(error) = error else {
                panic!("expected semantic diagnostics")
            };
            let diagnostic = error.diagnostics.iter().find(|d| d.code == "EIDL100").unwrap();
            let text = error.to_string();
            assert!(diagnostic.message.contains("vtable prefix"), "{text}");
            assert!(text.contains("proof/names.ncidl:3:"), "{text}");
            assert!(text.contains(&format!("fn {name}")), "{text}");
        }
    }
    resolve("interface Parent {} interface Root<T> { fn base(&self, unknown: T) -> T; } interface Child<T>: Parent { fn unknown(&self, base: T) -> T; } interface Closed: Child<u32> {}").unwrap();
}

/// Prelude methods are rejected even in unused templates; parameter names remain legal.
#[test]
fn supported_receiver_surface_includes_standard_prelude_blankets() {
    for name in ["into", "try_into", "to_owned", "clone_into"] {
        for generic in ["", "<T>"] {
            let error = resolve(&format!("interface Invalid{generic} {{\n fn {name}(&self) -> u32;\n}}")).unwrap_err();
            let text = error.to_string();
            assert!(text.contains("EIDL100") && text.contains("proof/names.ncidl:2:"), "{text}");
        }
        resolve(&format!("interface Valid {{ fn value(&self, {name}: u32) -> u32; }}")).unwrap();
    }
}

/// Common metadata must be admitted independently of the optional dense helpers.
#[test]
fn flag_metadata_conflict_is_source_local_and_other_public_names_stay_legal() {
    {
        let error = resolve("bitenum Flags: u8 {\n IDL_TYPE = 1\n}").unwrap_err();
        let text = error.to_string();
        assert!(
            text.contains("EIDL021") && text.contains("proof/names.ncidl:2:") && text.contains("per-value metadata"),
            "{text}"
        );
    }
    let graph =
        resolve("struct Data { idl_type: u32 } enum Plain: u8 { COUNT = 0, ALL = 1, NAMES = 2 } bitenum Flags: u8 { KNOWN_BITS = 1, USER_BITS = 2 }").unwrap();
    let rust = crate::generate_rust(&graph, "proof.names").unwrap();
    let file = syn::parse_file(&rust).unwrap();
    for name in ["Data", "Plain", "Flags"] {
        let count = file
            .items
            .iter()
            .filter_map(|item| match item {
                syn::Item::Impl(item) if item.trait_.is_none() => Some(item),
                _ => None,
            })
            .filter(|item| matches!(&*item.self_ty, syn::Type::Path(ty) if ty.path.is_ident(name)))
            .flat_map(|item| &item.items)
            .filter(|item| matches!(item, syn::ImplItem::Const(item) if item.ident == "IDL_TYPE"))
            .count();
        assert_eq!(count, 1, "{name}: common metadata exists exactly once");
    }
}

/// Exercise the released names directly and by inheritance. Prefix names,
/// metadata, implementation statuses and prelude methods retain their owners.
#[test]
fn accepted_names_execute_through_shared_borrowed_exclusive_and_weak_handles() {
    let bindings = super::name_ownership_tests::contract(
        r#"
        interface Parent {
            fn query_interface(&self) -> u32;
            fn add_ref(&self) -> u32;
            fn release(&self) -> u32;
            fn into_unknown(&self) -> u32;
        }
        interface Root { fn base(&self, into: u32, try_into: u32, to_owned: u32, clone_into: u32) -> u32; }
        interface Child: Parent { fn unknown(&self) -> u32; }
        bitenum Flags: u8 { KNOWN_BITS = 1, USER_BITS = 2 }
    "#,
    );
    let source = r#"
        #![allow(dead_code)]
        use neocogi_com_sdk::{NcStatus, NC_E_CLOSED};
        use std::sync::atomic::{AtomicUsize, Ordering};
        $BINDINGS
        static ENTRIES: AtomicUsize = AtomicUsize::new(0);
        #[neocogi_com_sdk::com_object(interfaces(Root, Child))] struct Shared;
        #[neocogi_com_sdk::com_object(interfaces(Root, Child), ownership = exclusive)] struct Exclusive;
        macro_rules! implement {
            ($ty:ty) => {
                impl Parent for $ty {
                    fn query_interface(&self) -> Result<u32, NcStatus> { Ok(11) }
                    fn add_ref(&self) -> Result<u32, NcStatus> { Ok(12) }
                    fn release(&self) -> Result<u32, NcStatus> { Ok(13) }
                    fn into_unknown(&self) -> Result<u32, NcStatus> { Ok(14) }
                }
                impl Root for $ty {
                    fn base(&self, into: u32, try_into: u32, to_owned: u32, clone_into: u32) -> Result<u32, NcStatus> {
                        ENTRIES.fetch_add(1, Ordering::SeqCst);
                        Ok(into + try_into + to_owned + clone_into)
                    }
                }
                impl Child for $ty {
                    fn unknown(&self) -> Result<u32, NcStatus> { ENTRIES.fetch_add(1, Ordering::SeqCst); Err(NC_E_CLOSED) }
                }
            }
        }
        implement!(Shared); implement!(Exclusive);
        #[test] fn calls_and_metadata_keep_their_owners() {
            use neocogi_com_sdk::ComArc;

            let owner = ::neocogi_com_sdk::ComArc::<::neocogi_com_sdk::IUnknown>::new(Shared);
            macro_rules! check_methods {
                ($view:expr) => {{
                    let view = $view;
                    assert_eq!(view.query_interface(), Ok(11));
                    assert_eq!(view.add_ref(), Ok(12));
                    assert_eq!(view.release(), Ok(13));
                    assert_eq!(view.into_unknown(), Ok(14));
                }}
            }
            check_methods!(owner.query::<ParentAbi>().unwrap());
            check_methods!(owner.query::<ChildAbi>().unwrap());
            let root = owner.query::<RootAbi>().unwrap();
            assert_eq!(root.base(1, 2, 3, 67), Ok(73));
            assert_eq!(root.as_com_ref().base(1, 2, 3, 67), Ok(73));
            assert_eq!(owner.query::<ChildAbi>().unwrap().unknown(), Err(NC_E_CLOSED));
            let _: ComArc<RootAbi> = root.clone().into();
            let _: Result<ComArc<RootAbi>, std::convert::Infallible> = root.clone().try_into();
            let mut copy = root.to_owned(); root.clone_into(&mut copy);
            assert_eq!(ENTRIES.load(Ordering::SeqCst), 3, "blanket operations are handle operations");
            let weak = root.downgrade();
            assert_eq!(weak.upgrade().unwrap().unwrap().base(1, 2, 3, 67), Ok(73));
            drop(copy);
            drop(root);
            drop(owner);
            assert!(weak.upgrade().unwrap().is_none());
            let boxed = neocogi_com_sdk::ComBox::<RootAbi>::new(Exclusive);
            check_methods!(boxed.query_ref::<ChildAbi>().unwrap());
            assert_eq!(boxed.base(1, 2, 3, 67), Ok(73));
            assert_eq!(boxed.query_ref::<ChildAbi>().unwrap().unknown(), Err(NC_E_CLOSED));
            assert_eq!(ENTRIES.load(Ordering::SeqCst), 6);
            assert_eq!((Flags::KNOWN_BITS | Flags::USER_BITS).raw(), 3);
            let _ = Flags::IDL_TYPE;
            let _ = RootAbi::IDL_INTERFACE;
        }
    "#
    .replace("$BINDINGS", &bindings);
    super::name_ownership_tests::run_consumers_with_files(
        super::test_consumer::Consumer::new("public-name-controls"),
        [
            ("ordinary".into(), source.clone()),
            ("printed".into(), prettyplease::unparse(&syn::parse_file(&source).unwrap())),
        ],
        &[],
        &["calls_and_metadata_keep_their_owners"],
    );
}

/// Forward display labels can coincide without collapsing authored metadata,
/// numeric identity or the result of a real copied call. Exercise a closed
/// specialization without depending on its generated Rust identifier.
#[test]
fn dense_labels_preserve_authored_names_and_numeric_calls() {
    let graph = resolve(
        "#[dense] #[names(snake_case)] enum Axis: u8 { UrlValue, URLValue }
         #[dense] #[names(snake_case)] enum Mark<T>: u8 { UrlValue, URLValue }
         #[dense] enum Unnamed: u8 { UrlValue, URLValue }
         interface Echo {
             fn axis(&self, value: Axis) -> Axis;
             fn mark(&self, value: Mark<u32>) -> Mark<u32>;
         }",
    )
    .unwrap();
    let module = graph.module("proof.names").unwrap();
    let mark = module.declarations().iter().find(|d| d.specialization.is_some()).unwrap();
    let source = r#"
        $BINDINGS
        type Closed = $MARK;
        #[neocogi_com_sdk::com_object(Echo)]
        struct Mirror;
        impl Echo for Mirror {
            fn axis(&self, value: Axis) -> Result<Axis, neocogi_com_sdk::NcStatus> { Ok(value) }
            fn mark(&self, value: Closed) -> Result<Closed, neocogi_com_sdk::NcStatus> { Ok(value) }
        }
        #[test]
        fn labels_are_forward_only() {
            let echo = neocogi_com_sdk::ComArc::<EchoAbi>::new(Mirror);
            for shape in [Axis::IDL_TYPE.shape, Closed::IDL_TYPE.shape, Unnamed::IDL_TYPE.shape] {
                let neocogi_com_sdk::idl_metadata::TypeShape::NumericEnum { variants, .. } = shape else { panic!() };
                assert_eq!((variants[0].name, variants[0].tag), ("UrlValue", 0));
                assert_eq!((variants[1].name, variants[1].tag), ("URLValue", 1));
            }
            assert_eq!(Axis::NAMES, ["url_value", "url_value"]);
            assert_eq!(Closed::NAMES, Axis::NAMES);
            for raw in [0, 1] {
                let axis = echo.axis(Axis::from_raw(raw)).unwrap();
                let mark = echo.mark(Closed::from_raw(raw)).unwrap();
                assert_eq!((axis.raw(), mark.raw()), (raw, raw));
                assert_eq!(axis.canonical_name(), Some("url_value"));
                assert_eq!(mark.canonical_name(), Some("url_value"));
            }
            assert_eq!(Axis::from_raw(2).canonical_name(), None);
            assert_eq!(Closed::from_raw(255).canonical_name(), None);
        }
    "#
    .replace("$BINDINGS", &crate::generate_rust(&graph, "proof.names").unwrap())
    .replace("$MARK", &mark.name);
    super::name_ownership_tests::run_consumers_with_files(
        super::test_consumer::Consumer::new("dense-name-controls"),
        [("ordinary".into(), source)],
        &[],
        &["labels_are_forward_only"],
    );
}

/// Normalized input names cannot occupy the public accessor's module namespace.
#[test]
fn plugin_accessor_checks_rust_identity_at_input() {
    for name in ["plugin_descriptor", "r#plugin_descriptor"] {
        let function = syn::parse_str(&format!("fn {name}() -> Result<ComArc<RootAbi>, NcStatus> {{ todo!() }}")).unwrap();
        let error = crate::codegen::expand_plugin(syn::parse_str("name = \"proof.names\"").unwrap(), function).unwrap_err();
        assert!(error.to_string().contains("generated plugin_descriptor accessor"));
    }
}

/// The scoped dynamic C export and the ordinary Rust acquisition may share spelling.
#[test]
fn plugin_export_spelling_is_legal_with_dynamic_feature_off_and_on() {
    let consumer = super::test_consumer::Consumer::new("plugin-public-name-controls").with_host_owner();
    let manifest = consumer.directory.path().join("Cargo.toml");
    let mut cargo = fs::read_to_string(&manifest).unwrap();
    cargo += "\n[features]\ndynamic-plugin=[]\n";
    fs::write(&manifest, cargo).unwrap();
    let bindings = super::name_ownership_tests::contract("interface Root { fn value(&self) -> u32; }");
    for printed in [false, true] {
        let function: syn::ItemFn = syn::parse_quote! {
            fn nc_get_plugin_descriptor(_runtime: neocogi_com_sdk::RuntimeHandle) -> Result<neocogi_com_sdk::ComArc<RootAbi>, neocogi_com_sdk::NcStatus> {
                Ok(::neocogi_com_sdk::ComArc::new(Implementation))
            }
        };
        let args = quote::quote! { name = "proof.public_names" };
        let plugin = if printed {
            crate::codegen::expand_plugin(syn::parse2(args).unwrap(), function).unwrap()
        } else {
            quote::quote! { #[neocogi_com_sdk::plugin(#args)] #function }
        };
        let source = format!(
            r#"
            #![allow(dead_code)]
            {bindings}
            #[neocogi_com_sdk::com_object(interfaces(Root))] struct Implementation;
            impl Root for Implementation {{ fn value(&self) -> Result<u32, neocogi_com_sdk::NcStatus> {{ Ok(73) }} }}
            {plugin}
            #[test] fn acquire_through_actual_descriptor() {{
                let descriptor = plugin_descriptor();
                // SAFETY: This process host supplies static tables and the
                // generated adapter initializes its selected result arm.
                let raw = unsafe {{
                    descriptor.acquire.unwrap()(neocogi_com_host::initialize_process())
                        .try_into_raw_owner(<RootAbi as neocogi_com_sdk::ComInterface>::INTERFACE_ID)
                }}.unwrap();
                // SAFETY: success supplies a live common prefix; erasure leaves
                // the Root identity intact rather than converting to IUnknown.
                assert_eq!(unsafe {{ *(*raw.view.vtable).interface_id }}, <RootAbi as neocogi_com_sdk::ComInterface>::INTERFACE_ID);
                // SAFETY: factory completion checked the signed Root view and
                // transferred one live owner.
                let owner = unsafe {{ neocogi_com_sdk::ComArc::<RootAbi>::from_raw(raw.cast()) }};
                assert_eq!(owner.value(), Ok(73));
            }}
        "#
        );
        fs::write(consumer.directory.path().join("src/lib.rs"), source).unwrap();
        for features in [vec![], vec!["--features", "dynamic-plugin"]] {
            let output = Command::new("cargo")
                .args(["test", "--offline", "--manifest-path"])
                .arg(&manifest)
                .args(features)
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "printed={printed}: {}\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
        }
    }
}

/// Imported templates retain their authored diagnostic owner before closing.
#[test]
fn imported_template_conflicts_keep_the_definition_span() {
    for name in ["unknown", "into", "try_into", "to_owned", "clone_into"] {
        let definition = crate::parse_module(
            Path::new("proof/definitions.ncidl"),
            &format!("interface Template<T> {{\n fn {name}(&self) -> T;\n}}"),
        )
        .unwrap();
        let consumer = crate::parse_module(
            Path::new("proof/consumer.ncidl"),
            "extern proof.definitions; use proof.definitions::Template; interface Closed: Template<u32> {}",
        )
        .unwrap();
        let error = crate::resolve_modules(vec![consumer, definition]).unwrap_err().to_string();
        assert!(error.contains("proof/definitions.ncidl:2:") && error.contains("EIDL100"), "{error}");
    }
}

/// no_std callers use the same method policy and keep ordinary conversion controls.
#[test]
fn accepted_wrapper_and_prelude_controls_compile_without_std_or_alloc() {
    let consumer = super::test_consumer::Consumer::new("public-name-no-std-controls");
    let manifest = consumer.directory.path().join("Cargo.toml");
    fs::write(&manifest, format!("[package]\nname='public-name-no-std-controls'\nversion='0.0.0'\nedition='2024'\n[workspace]\n[dependencies]\nneocogi-com-sdk={{path={:?},default-features=false}}\n", consumer.facade)).unwrap();
    let bindings =
        super::name_ownership_tests::contract("interface Root { fn base(&self, into: u32, try_into: u32, to_owned: u32, clone_into: u32) -> u32; }");
    fs::write(
        consumer.directory.path().join("src/lib.rs"),
        format!(
            r#"
        #![no_std]
        #![allow(dead_code)]
        {bindings}
        pub fn call(value: neocogi_com_sdk::ComRef<'_, RootAbi>) -> Result<u32, neocogi_com_sdk::NcStatus> {{
            value.base(1, 2, 3, 67)
        }}
        pub fn convert(value: neocogi_com_sdk::ComArc<RootAbi>) -> neocogi_com_sdk::ComArc<RootAbi> {{ value.into() }}
        pub fn try_convert(value: neocogi_com_sdk::ComArc<RootAbi>) -> Result<neocogi_com_sdk::ComArc<RootAbi>, core::convert::Infallible> {{ value.try_into() }}
    "#
        ),
    )
    .unwrap();
    let output = Command::new("cargo")
        .args(["check", "--offline", "--manifest-path"])
        .arg(&manifest)
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}
