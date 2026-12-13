//! Independent bindings freeze traversal order and prove callable compatibility.
use super::test_consumer::Consumer;
use std::{fmt::Write, fs, path::Path, process::Command};

/// A diamond has different preorder identities and postorder methods. Metadata
/// follows reachable fields once, while independently generated views make calls.
#[test]
fn metadata_diamond_order_and_independent_com_calls() {
    let source = "struct Alpha { value: u32 } struct Zeta { nested: Alpha }
        interface Base { fn base(&self) -> Result<u32>; }
        interface Left: Base { fn left(&self) -> Result<u32>; fn get(&self) -> Result<u32>; }
        interface Right: Base { fn get(&self) -> Result<u32>; fn right(&self) -> Result<u32>; }
        interface Leaf: Left + Right { fn echo(&self, value: Zeta) -> Result<Zeta>; }";
    let emit = || {
        let graph = crate::resolve_modules(vec![crate::parse_module(Path::new("proof/order.ncidl"), source).unwrap()]).unwrap();
        crate::generate_rust_with_source_map(&graph, "proof.order").unwrap().source
    };
    let consumer = Consumer::new("traversal-order-peers");
    let root = consumer.directory.path();
    fs::write(root.join("src/producer.rs"), emit()).unwrap();
    fs::write(root.join("src/consumer.rs"), emit()).unwrap();
    fs::write(
        root.join("src/lib.rs"),
        r#"
        mod producer; mod consumer;
        #[neocogi_com_sdk::com_object(producer::Leaf)] struct Probe;
        impl producer::Base for Probe { fn base(&self) -> Result<u32,neocogi_com_sdk::NcStatus> { Ok(11) } }
        impl producer::Left for Probe {
            fn left(&self) -> Result<u32,neocogi_com_sdk::NcStatus> { Ok(22) }
            fn get(&self) -> Result<u32,neocogi_com_sdk::NcStatus> { Ok(23) }
        }
        impl producer::Right for Probe {
            fn get(&self) -> Result<u32,neocogi_com_sdk::NcStatus> { Ok(32) }
            fn right(&self) -> Result<u32,neocogi_com_sdk::NcStatus> { Ok(33) }
        }
        impl producer::Leaf for Probe {
            fn echo(&self, value: producer::Zeta) -> Result<producer::Zeta,neocogi_com_sdk::NcStatus> { Ok(value) }
        }
        #[test] fn metadata_and_calls() {
            use consumer::{BaseAbi,LeftAbi,RightAbi,LeafAbi};
            let metadata = LeafAbi::IDL_INTERFACE;
            assert_eq!(metadata.chain.iter().map(|i| i.iid).collect::<Vec<_>>(), [
                LeafAbi::IDL_INTERFACE.identity.iid, LeftAbi::IDL_INTERFACE.identity.iid,
                BaseAbi::IDL_INTERFACE.identity.iid, RightAbi::IDL_INTERFACE.identity.iid,
            ]);
            let methods = metadata.methods.iter().map(|method| {
                let declaring = metadata.chain.iter().find(|id| id.iid == method.declaring_iid).unwrap();
                (method.name, *declaring, method.declaration_ordinal)
            }).collect::<Vec<_>>();
            assert_eq!(methods, [
                ("base", producer::BaseAbi::IDL_INTERFACE.identity, 0),
                ("left", producer::LeftAbi::IDL_INTERFACE.identity, 0),
                ("get", producer::LeftAbi::IDL_INTERFACE.identity, 1),
                ("get", producer::RightAbi::IDL_INTERFACE.identity, 0),
                ("right", producer::RightAbi::IDL_INTERFACE.identity, 1),
                ("echo", producer::LeafAbi::IDL_INTERFACE.identity, 0),
            ]);
            assert!(std::ptr::eq(metadata.methods[0], BaseAbi::IDL_INTERFACE.methods[0]));
            assert!(std::ptr::eq(metadata.methods[2], LeftAbi::IDL_INTERFACE.methods[2]));
            assert!(std::ptr::eq(metadata.methods[3], RightAbi::IDL_INTERFACE.methods[1]));
            assert!(!std::ptr::eq(metadata.methods[2], metadata.methods[3]));
            assert_eq!(metadata.values.iter().map(|v|v.qualified_name).collect::<Vec<_>>(), ["proof.order.Alpha","proof.order.Zeta"]);
            assert_eq!(producer::ABI_FINGERPRINT,consumer::ABI_FINGERPRINT);
            let owner=::neocogi_com_sdk::ComArc::<::neocogi_com_sdk::IUnknown>::new(Probe);
            let leaf=owner.query::<LeafAbi>().unwrap();
            assert_eq!(leaf.base().unwrap(),11);
            assert_eq!(leaf.left().unwrap(),22);
            assert_eq!(owner.query::<LeftAbi>().unwrap().get().unwrap(),23);
            let right=owner.query::<RightAbi>().unwrap();
            assert_eq!(right.get().unwrap(),32);
            assert_eq!(right.right().unwrap(),33);
            assert_eq!(leaf.echo(consumer::Zeta { nested: consumer::Alpha { value: 47 } }).unwrap().nested.value,47);
        }
    "#,
    )
    .unwrap();
    let output = Command::new("cargo")
        .args(["test", "--offline", "--manifest-path"])
        .arg(root.join("Cargo.toml"))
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
    assert!(String::from_utf8_lossy(&output.stdout).contains("metadata_and_calls ... ok"));
}

/// Wide IDL ancestry must compile through ordinary object construction on the floor.
#[test]
fn wide_interface_compiles_and_dispatches_through_compact_tables() {
    const PARENTS: usize = 384;
    let mut schema = String::new();
    let mut implementations = String::new();
    for parent in 0..PARENTS {
        let method = match parent {
            0 => "fn first(&self) -> Result<u32>;",
            383 => "fn last(&self) -> Result<u32>;",
            _ => "",
        };
        writeln!(schema, "interface I{parent} {{ {method} }}").unwrap();
        let implementation = match parent {
            0 => "fn first(&self) -> Result<u32, neocogi_com_sdk::NcStatus> { Ok(17) }",
            383 => "fn last(&self) -> Result<u32, neocogi_com_sdk::NcStatus> { Ok(42) }",
            _ => "",
        };
        writeln!(implementations, "impl I{parent} for Implementation {{ {implementation} }}").unwrap();
    }
    let bases = (0..PARENTS).map(|parent| format!("I{parent}")).collect::<Vec<_>>().join(" + ");
    writeln!(schema, "interface Wide: {bases} {{}} interface Extra {{}}").unwrap();
    let graph = crate::resolve_modules(vec![crate::parse_module(Path::new("proof/wide.ncidl"), &schema).unwrap()]).unwrap();
    let bindings = crate::generate_rust(&graph, "proof.wide").unwrap();
    let implementation = format!(
        r#"
        {bindings}
        #[neocogi_com_sdk::com_object(interfaces(Wide, Extra))] struct Implementation;
        impl Wide for Implementation {{}}
        impl Extra for Implementation {{}}
        {implementations}

        #[test] fn dispatch() {{
            assert_eq!(Implementation::COM_INTERFACE_COUNT, {count});
            assert_eq!(WideAbi::INTERFACE_CHAIN.len(), {wide});
            let owner = ::neocogi_com_sdk::ComArc::<::neocogi_com_sdk::IUnknown>::new(Implementation);
            let wide = owner.query::<WideAbi>().unwrap();
            assert_eq!(wide.first(), Ok(17));
            assert_eq!(wide.query::<I383Abi>().unwrap().last(), Ok(42));
            assert_eq!(wide.query::<ExtraAbi>().unwrap().as_raw().object, wide.as_raw().object);
        }}
        "#,
        count = PARENTS + 4,
        wide = PARENTS + 1,
    );
    let consumer = Consumer::new("wide-interface-projection");
    super::name_ownership_tests::run_consumers_with_files(consumer, [("wide interface".into(), implementation)], &[], &["dispatch"]);
}
