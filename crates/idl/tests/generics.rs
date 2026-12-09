//! Closed generic contracts must agree across independent consuming modules.
use std::path::Path;
use neocogi_idl::{generate_rust, DeclarationKind, Module, ResolvedModules, parse_module, resolve_modules};

/// Gives an inline contract its actual logical module identity.
fn module(path: &str, source: &str) -> Module {
    parse_module(Path::new(path), source).unwrap()
}

/// Shared generic contracts have no knowledge of widgets or application messages.
fn templates() -> Module {
    module(
        "test/transport.ncidl",
        r#"
        interface IReceiver<T> { fn post(&mut self, message: &T) -> Result<()>; }
        interface IStream<T> { fn attach(&mut self, queue: &IReceiver<T>) -> Result<()>; }
    "#,
    )
}

/// An event lives independently of the modules that instantiate its stream.
fn messages() -> Module {
    module("test/messages.ncidl", "enum Event { Changed(u32), Submitted }")
}

/// Builds a concrete class with generic sibling interfaces and a constructor.
fn consumer(name: &str, extra: &str) -> Module {
    module(
        &format!("test/{name}.ncidl"),
        &format!(
            r#"
        extern test.transport;
        extern test.messages;
        use test.transport::IStream;
        use test.messages::Event;
        interface IObject {{ fn value(&self) -> Result<u32>; }}
        interface Object: IObject + IStream<Event> {{}}
        interface Factory {{ fn create(&self) -> Result<ComArc<Object>>; }}
        {extra}
    "#
        ),
    )
}

/// Extracts semantic identities without depending on generated specialization names.
fn instances(graph: &ResolvedModules, owner: &str) -> Vec<(String, neocogi_com::NcGuid, [u8; 32])> {
    let module = graph.module(owner).unwrap();
    module
        .source
        .declarations()
        .iter()
        .zip(&module.declarations)
        .filter(|(source, _)| source.specialization.is_some())
        .map(|(_, identity)| (identity.qualified_name.clone(), identity.id, identity.abi_signature))
        .collect()
}

/// Separate compilation and unrelated consumer declarations cannot change a closed contract.
#[test]
fn independent_consumers_share_specialization_identity_and_signature() {
    let first = resolve_modules(vec![templates(), messages(), consumer("first", "")]).unwrap();
    let second = resolve_modules(vec![consumer("second", "struct Extra { count: u64 }"), messages(), templates()]).unwrap();
    assert_eq!(instances(&first, "test.first"), instances(&second, "test.second"));
    assert_eq!(instances(&first, "test.first").len(), 2);
    let together = resolve_modules(vec![templates(), messages(), consumer("first", ""), consumer("second", "")]).unwrap();
    assert_eq!(instances(&together, "test.first"), instances(&together, "test.second"));
    for owner in ["test.transport", "test.first", "test.second"] {
        let rust = generate_rust(&together, owner).unwrap();
        syn::parse_file(&rust).expect("closed bindings are ordinary Rust interfaces");
    }
    let object = first.module("test.first").unwrap().source.declaration("Object").unwrap();
    assert!(matches!(&object.kind, DeclarationKind::Interface(_)));
}

/// The full event ABI, including nested field changes, participates in stream negotiation.
#[test]
fn changing_argument_layout_changes_signature_but_not_nominal_identity() {
    let first = resolve_modules(vec![templates(), messages(), consumer("first", "")]).unwrap();
    let changed = module("test/messages.ncidl", "enum Event { Changed(u64), Submitted }");
    let second = resolve_modules(vec![templates(), changed, consumer("first", "")]).unwrap();
    for ((_, left_id, left_sig), (_, right_id, right_sig)) in instances(&first, "test.first").into_iter().zip(instances(&second, "test.first")) {
        assert_eq!(left_id, right_id);
        assert_ne!(left_sig, right_sig);
    }
}

/// Invalid argument counts and ABI positions fail before generating a COM vtable.
#[test]
fn rejects_open_and_invalid_specializations() {
    for reference in ["IStream", "IStream<Event, Event>", "IStream<u32>"] {
        let source = module(
            "test/invalid.ncidl",
            &format!(
                r#"
            extern test.transport; extern test.messages;
            use test.transport::IStream; use test.messages::Event;
            interface Invalid: {reference} {{}}
        "#
            ),
        );
        assert!(resolve_modules(vec![templates(), messages(), source]).is_err(), "{reference} must fail");
    }
    assert!(parse_module(Path::new("test/generic.ncidl"), "interface Object<T> {}").is_ok());
}

/// Ordinary ABI-safe values also work; generics are not an event-language feature.
#[test]
fn generic_interface_accepts_scalar_arguments_in_valid_positions() {
    let source = module(
        "test/scalars.ncidl",
        r#"
        interface IValue<T> { fn get(&self) -> Result<T>; fn set(&self, value: T) -> Result<()>; }
        interface Counter: IValue<u32> {}
    "#,
    );
    let graph = resolve_modules(vec![source]).unwrap();
    let rust = generate_rust(&graph, "test.scalars").unwrap();
    assert!(rust.contains("value: ::core::primitive::u32"));
}

/// Two independently generated projections can query and call the same COM object.
#[test]
fn closed_generic_calls_cross_generated_module_boundaries() {
    use std::{fs, process::Command};
    let template = module(
        "proof/contracts.ncidl",
        "interface IValue<T> { fn get(&self) -> Result<T>; fn set(&self, value: T) -> Result<()>; }",
    );
    let source = "extern proof.contracts; use proof.contracts::IValue; interface Counter: IValue<u32> {}";
    let graph = resolve_modules(vec![template, module("proof/producer.ncidl", source), module("proof/consumer.ncidl", source)]).unwrap();
    let owner = graph.module("proof.producer").unwrap();
    let contract = &owner.source.declarations().iter().find(|source| source.specialization.is_some()).unwrap().name;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let project = tempfile::tempdir().unwrap();
    fs::create_dir(project.path().join("src")).unwrap();
    fs::write(
        project.path().join("Cargo.toml"),
        format!(
            "[package]\nname='generic-proof'\nversion='0.0.0'\nedition='2024'\n[workspace]\n[dependencies]\nneocogi-com-sdk={{path={:?}}}\nneocogi-com-host={{path={:?}}}\n",
            root.join("crates/com"), root.join("crates/host")
        ),
    )
    .unwrap();
    for name in ["producer", "consumer"] {
        fs::write(
            project.path().join(format!("src/{name}.rs")),
            generate_rust(&graph, &format!("proof.{name}")).unwrap(),
        )
        .unwrap();
    }
    fs::write(
        project.path().join("src/lib.rs"),
        format!(
            r#"
        pub mod producer;
        pub mod consumer;
        #[neocogi_com_sdk::com_object(producer::Counter)]
        /// Concrete storage implements one generated specialization.
        struct Counter {{ value: std::cell::Cell<u32> }}
        impl producer::Counter for Counter {{}}
        impl producer::{contract} for Counter {{
            /// Reads ordinary exclusively owned state through COM.
            fn get(&self) -> Result<u32, neocogi_com_sdk::NcStatus> {{ Ok(self.value.get()) }}
            /// Mutates the same state through either independently generated wrapper.
            fn set(&self, value: u32) -> Result<(), neocogi_com_sdk::NcStatus> {{ self.value.set(value); Ok(()) }}
        }}
        #[neocogi_com_sdk::plugin(name = "proof.closed.generic")]
        /// Closed generic projections are ordinary plugin roots.
        fn acquire_root(_runtime: ::neocogi_com_sdk::RuntimeHandle) -> Result<neocogi_com_sdk::ComArc<producer::{contract}Abi>, neocogi_com_sdk::NcStatus> {{
            Ok(::neocogi_com_sdk::ComArc::new(Counter {{ value: 7.into() }}))
        }}
        #[test]
        fn calls_peer_specialization() {{
            let descriptor = plugin_descriptor();
            // SAFETY: The real process host supplies static tables and the
            // generated adapter initializes a result for this exact specialization.
            let raw = unsafe {{
                (descriptor.acquire.unwrap())(neocogi_com_host::initialize_process()).try_into_raw_owner(descriptor.root_factory)
            }}.unwrap();
            // SAFETY: the adapter transferred the exact generated specialization.
            let owner = unsafe {{ neocogi_com_sdk::ComArc::<producer::{contract}Abi>::from_raw(raw.cast()) }};
            let peer = owner.query::<consumer::{contract}Abi>().unwrap();
            assert_eq!(peer.get(), Ok(7));
            peer.set(41).unwrap();
            assert_eq!(owner.query::<producer::{contract}Abi>().unwrap().get(), Ok(41));
            assert!(owner.query::<consumer::CounterAbi>().is_err());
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
}

/// Value templates use the same substitution and layout rules as interface templates.
#[test]
fn generic_values_reject_invalid_closed_layout_and_ownership() {
    for body in [
        "struct Boxed<T> { value: T } struct Bad { value: Boxed<IToken> }",
        "struct Handle<I> { value: ComArc<I> } struct Bad { value: Handle<u32> }",
        "struct Loop<T> { child: Option<Loop<T>> } struct Bad { value: Loop<u32> }",
        "struct Boxed<T> { value: T } struct Bad { value: Boxed }",
        "enum Choice<T> { Value(T) } struct Bad { value: Choice<u32, bool> }",
        "struct Grow<T> { children: Vec<Grow<Option<T>>> } struct Bad { value: Grow<u32> }",
        "struct Marker<T> { value: u32 } struct Bad { value: Marker<ComArc<u32>> }",
        "struct Boxed<T> { value: T } interface IBad { fn get(&self) -> Result<Boxed<String>>; }",
    ] {
        let source = module("proof/bad.ncidl", &format!("interface IToken {{}} {body}"));
        assert!(resolve_modules(vec![source]).is_err(), "must reject {body}");
    }
    for source in ["struct Invalid<String> { value: String }", "struct Boxed<T, T> { value: T }"] {
        assert!(parse_module(Path::new("proof/bad.ncidl"), source).is_err());
    }
}

/// Independently generated bindings agree after binder renaming and reject changed bindings.
/// Exercises copied calls and recursive enum events through actual checked COM projections.
#[test]
fn parameter_renames_preserve_cross_module_calls_and_event_adapters() {
    use std::{fs, process::Command};
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let template_source = r#"
        struct Pair<T, U> { first: T, second: U }
        struct Node<T> { value: T, children: Vec<Node<T>> }
        enum Change<T>: u8 { Set(T), Clear }
        struct Handle<I> { object: ComArc<I> }
        interface IValueReceiver<T> { fn accept(&mut self, value: &T) -> Result<()>; }
        interface IExchange<T> { fn roundtrip(&self, value: T) -> Result<T>; }
    "#;
    // Each declaration selects its own binder names, including recursive uses.
    // Only spelling changes; the consumer is compiled from a separate graph.
    let renamed_template_source = r#"
        struct Pair<Left, Right> { first: Left, second: Right }
        struct Node<Item> { value: Item, children: Vec<Node<Item>> }
        enum Change<Payload>: u8 { Set(Payload), Clear }
        struct Handle<Object> { object: ComArc<Object> }
        interface IValueReceiver<Item> { fn accept(&mut self, value: &Item) -> Result<()>; }
        interface IExchange<Value> { fn roundtrip(&self, value: Value) -> Result<Value>; }
    "#;
    let consumer_source = r#"
        extern proof.templates;
        use proof.templates::{Pair, Node, Change, Handle, IExchange, IValueReceiver};

        interface ExchangeFactory { fn create(&self, events: &Option<u32>) -> Result<ComArc<Exchange>>; }
        interface Exchange: IExchange<Pair<bool, bool>> {}
        interface Receiver: IValueReceiver<Change<Node<String>>> {}
        interface IData { fn inspect(&self, owner: &Handle<IUnknown>) -> Result<()>; }
    "#;
    // Resolve independently: accidental dependence on the other consumer's
    // generated declarations cannot make this ABI compatibility proof pass.
    let make_graph = |_name: &str, template_source: &str| {
        resolve_modules(vec![
            module("proof/templates.ncidl", template_source),
            module("proof/contract.ncidl", consumer_source),
        ])
        .unwrap()
    };
    let producer = make_graph("producer", template_source);
    let consumer = make_graph("consumer", renamed_template_source);
    // The concrete fields remain bool/bool, but swapping their binding positions
    // changes the template contract and must fail actual interface negotiation.
    let rebound_template_source = renamed_template_source.replace("first: Left, second: Right", "first: Right, second: Left");
    let rebound = make_graph("rebound", &rebound_template_source);
    assert_eq!(instances(&producer, "proof.contract"), instances(&consumer, "proof.contract"));
    assert_eq!(
        producer.values(),
        consumer.values(),
        "recursive metadata uses canonical identities, not consumer paths"
    );
    let owner = producer.module("proof.contract").unwrap();
    let instance = |template: &str| {
        owner
            .source
            .declarations()
            .iter()
            .find(|declaration| {
                declaration
                    .specialization
                    .as_ref()
                    .is_some_and(|source| source.template.segments.last().unwrap() == template)
            })
            .unwrap()
            .name
            .clone()
    };
    let pair = instance("Pair");
    let node = instance("Node");
    let change = instance("Change");
    let exchange = instance("IExchange");
    let receiver = instance("IValueReceiver");
    let project = tempfile::tempdir().unwrap();
    fs::create_dir(project.path().join("src")).unwrap();
    fs::write(
        project.path().join("Cargo.toml"),
        format!(
            "[package]\nname='generic-values-proof'\nversion='0.0.0'\nedition='2024'\n[workspace]\n[dependencies]\nneocogi-com-sdk={{path={:?}}}\nneocogi-com-host={{path={:?}}}\n",
            root.join("crates/com"), root.join("crates/host")
        ),
    )
    .unwrap();
    for (name, graph) in [("producer", &producer), ("consumer", &consumer), ("rebound", &rebound)] {
        fs::write(project.path().join(format!("src/{name}.rs")), generate_rust(graph, "proof.contract").unwrap()).unwrap();
    }
    fs::write(
        project.path().join("src/lib.rs"),
        format!(
            r#"
        pub mod producer;
        pub mod consumer;
        pub mod rebound;
        #[neocogi_com_sdk::com_object(producer::Exchange)]
        /// A real COM implementation uses its own generated Pair specialization.
        struct Exchange;
        impl producer::Exchange for Exchange {{}}
        impl producer::{exchange} for Exchange {{
            /// Returning the acquired value exercises both generated wire directions.
            fn roundtrip(&self, value: producer::{pair}) -> Result<producer::{pair}, neocogi_com_sdk::NcStatus> {{ Ok(value) }}
        }}
        /// Renamed template binders negotiate and round-trip copied boolean fields.
        #[test]
        fn independently_generated_values_share_wire_contract() {{
            let object = ::neocogi_com_sdk::ComArc::<::neocogi_com_sdk::IUnknown>::new(Exchange);
            let peer = object.query::<consumer::{exchange}Abi>().unwrap();
            let result = peer.roundtrip(consumer::{pair} {{ first: true, second: false }}).unwrap();
            assert!(result.first);
            assert!(!result.second);
        }}
        /// Equal closed layouts do not erase a changed template binding contract.
        #[test]
        fn changed_parameter_positions_fail_interface_negotiation() {{
            let object = ::neocogi_com_sdk::ComArc::<::neocogi_com_sdk::IUnknown>::new(Exchange);
            let actual = producer::{exchange}Abi::IDL_INTERFACE;
            let expected = rebound::{exchange}Abi::IDL_INTERFACE;
            assert_eq!(actual.identity.iid, expected.identity.iid);
            assert_ne!(actual.identity.abi_signature, expected.identity.abi_signature);
            assert_eq!(expected.names.interface(expected.identity.iid).unwrap().0, expected.identity);
            assert_eq!(object.query::<rebound::{exchange}Abi>().err(), Some(neocogi_com_sdk::NC_E_ABI_VERSION));
        }}
        /// A renamed peer receives an owned recursive enum through a real COM queue.
        #[test]
        fn recursive_value_and_generic_event_receiver_acquire_snapshots() {{
            let node = producer::{node} {{ value: "parent".into(), children: vec![producer::{node} {{ value: "child".into(), children: vec![] }}] }};
            let value = producer::{change}::Set(node);
            let copied = neocogi_com_sdk::NcValueRef::new(&value).unwrap().to_owned().unwrap();
            let producer::{change}::Set(node) = copied else {{ panic!("selected alternative changed") }};
            assert_eq!(node.children[0].value, "child");
            #[neocogi_com_sdk::com_object(consumer::Receiver, ownership = exclusive)]
            /// Consumer-owned concrete queue is compiled against renamed template parameters.
            struct Queue;
            impl consumer::Receiver for Queue {{}}
            impl consumer::{receiver} for Queue {{
                /// Decode through the peer's own generated recursive wire representation.
                fn accept(&mut self, value: neocogi_com_sdk::NcValueRef<'_, consumer::{change}>) -> Result<(), neocogi_com_sdk::NcStatus> {{
                    let consumer::{change}::Set(node) = value.to_owned()? else {{ panic!("wrong event") }};
                    assert_eq!(node.value, "parent");
                    assert_eq!(node.children[0].value, "child");
                    Ok(())
                }}
            }}
            let mut producer_view = neocogi_com_sdk::ComBox::<producer::{receiver}Abi>::new(Queue);
            producer_view.as_com_mut().accept(neocogi_com_sdk::NcValueRef::new(&value).unwrap()).unwrap();
            let descriptor = producer::ReceiverAbi::IDL_INTERFACE;
            let node = producer::{node}::IDL_TYPE;
            let peer = consumer::{node}::IDL_TYPE;
            assert_eq!((node.id, node.abi_signature, node.qualified_name), (peer.id, peer.abi_signature, peer.qualified_name));
            assert_eq!(descriptor.value(node.id), Some(&node));
            assert_eq!(descriptor.names.value_name(node.id), Some(node.qualified_name));
            let neocogi_com_sdk::idl_metadata::TypeShape::Struct(fields) = node.shape else {{ panic!("record shape") }};
            let neocogi_com_sdk::idl_metadata::ValueType::Sequence(child) = fields[1].ty else {{ panic!("recursive sequence") }};
            let neocogi_com_sdk::idl_metadata::ValueType::Named(reference) = *child else {{ panic!("named recursive field") }};
            assert_eq!(reference.id, node.id);
            assert_eq!(reference.definition().unwrap().id, node.id);
            use neocogi_com_sdk::idl_metadata::{{FieldMetadata, NamedValue, ValueType}};
            use neocogi_com_sdk::persistence::schema::{{ClassSchema, encode_schema, saved_type_id, schema_len}};
            const ROOT: ClassSchema = ClassSchema::record("proof.Root", &[FieldMetadata {{
                name: "node",
                ty: ValueType::Named(NamedValue::of::<producer::{node}>()),
            }}]);
            static SCHEMA: [u8; schema_len(ROOT)] = encode_schema(ROOT);
            const SAVED: neocogi_com_sdk::TypeId = saved_type_id(ROOT.nominal, &SCHEMA);
            let count_at = b"neocogi.persisted-stream.v1\0".len();
            assert_eq!(&SCHEMA[count_at..count_at + 4], &2u32.to_be_bytes());
            assert_ne!(SAVED.guid, ROOT.nominal);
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
}

/// Field order changes the closed value ABI without changing its nominal identity.
#[test]
fn value_template_layout_is_part_of_specialized_signatures() {
    let graph = |fields: &str| {
        resolve_modules(vec![
            module("proof/templates.ncidl", &format!("struct Pair<T> {{ {fields} }}")),
            module(
                "proof/consumer.ncidl",
                "extern proof.templates; use proof.templates::Pair; struct Payload { pair: Pair<bool> }",
            ),
        ])
        .unwrap()
    };
    let first = instances(&graph("first: T, second: u32"), "proof.consumer");
    let changed = instances(&graph("second: u32, first: T"), "proof.consumer");
    assert_eq!(first[0].1, changed[0].1);
    assert_ne!(first[0].2, changed[0].2);
}
