//! Authored contract revisions share one encoding across templates and concrete types.
use std::path::Path;
use neocogi_idl::{parse_module, resolve_modules, ResolvedModules};

/// Resolves a fresh graph so equality never depends on shared compiler caches.
fn graph(source: &str) -> ResolvedModules {
    resolve_modules(vec![parse_module(Path::new("proof/fingerprints.ncidl"), source).unwrap()]).unwrap()
}

/// Reads the exact module revision without conflating it with a declaration's nominal ID.
fn fingerprint(source: &str) -> [u8; 32] {
    graph(source).module("proof.fingerprints").unwrap().abi_fingerprint
}

/// Authored enum assignments change signatures even when the resolved numbers agree.
#[test]
fn integer_assignment_presence_is_contract_data_for_templates_and_concrete_enums() {
    for parameters in ["", "<T>"] {
        let implicit = format!("enum State{parameters}: u32 {{ Empty, Ready }}");
        let explicit = format!("enum State{parameters}: u32 {{ Empty = 0, Ready = 1 }}");
        assert_ne!(fingerprint(&implicit), fingerprint(&explicit));
        assert_eq!(fingerprint(&explicit), fingerprint(&explicit));
    }
}

/// Authored generation policies cannot depend on whether a declaration is generic.
#[test]
fn declaration_policies_are_encoded_uniformly() {
    for parameters in ["", "<T>"] {
        let ordinary = format!("struct Data{parameters} {{ value: u32 }}");
        let changed = format!("#[persistence(default)] {ordinary}");
        assert_ne!(fingerprint(&ordinary), fingerprint(&changed));
        let ordinary = format!("enum State{parameters}: u8 {{ Empty, Ready }}");
        let dense = format!("#[dense] {ordinary}");
        assert_ne!(fingerprint(&ordinary), fingerprint(&dense));
        assert_ne!(fingerprint(&dense), fingerprint(&format!("#[names(snake_case)] {dense}")));
    }
}

/// Structural changes retain nominal identity and change the exact contract signature.
#[test]
fn declaration_names_and_exact_signatures_define_compatibility() {
    let first = graph("enum State: u8 { Empty, Ready }");
    let second = graph("enum State: u8 { Empty = 0, Ready = 1 }");
    let left = first.module("proof.fingerprints").unwrap().declaration("State").unwrap();
    let right = second.module("proof.fingerprints").unwrap().declaration("State").unwrap();
    assert_eq!(left.id, right.id);
    assert_ne!(left.abi_signature, right.abi_signature);
    let renamed = graph("enum StateWithTags: u8 { Empty = 0, Ready = 1 }");
    assert_ne!(right.id, renamed.module("proof.fingerprints").unwrap().declaration("StateWithTags").unwrap().id);
    let duplicate = "enum State { Empty } enum State { Empty }";
    assert!(
        parse_module(Path::new("proof/fingerprints.ncidl"), duplicate)
            .unwrap_err()
            .to_string()
            .contains("EIDL010")
    );
}

/// Neither old spelling nor the ignored integer may influence identity or compatibility.
#[test]
fn deprecated_versions_do_not_enter_module_or_closed_contract_signatures() {
    for source in [
        "struct Value { count: u32 }",
        "enum Value: u8 { Empty = 0, Ready = 7 }",
        "bitenum Value: u8 { ACTIVE = 1 }",
        "interface Value { fn read(&self) -> u32; }",
        "struct Value<T> { count: T } struct Closed { value: Value<u32> }",
        "enum Value<T> { Empty, Present(T) } struct Closed { value: Value<u32> }",
        "interface Value<T> { fn read(&self) -> T; } interface Closed: Value<u32> {}",
    ] {
        for explicit in [false, true] {
            let uuid = "9be73186-f123-47bc-8140-4a57825eeb21";
            let current = if explicit { format!("#[id(\"{uuid}\")] {source}") } else { source.to_owned() };
            let expected = graph(&current);
            let expected = expected.module("proof.fingerprints").unwrap();
            assert!(expected.warnings().is_empty());
            for version in [0, 1, 2, u32::MAX] {
                let old = if explicit {
                    format!("#[version({version})] #[id({version}, \"{uuid}\")] {source}")
                } else {
                    format!("#[version({version})] {source}")
                };
                let actual = graph(&old);
                let actual = actual.module("proof.fingerprints").unwrap();
                assert_eq!(expected.abi_fingerprint, actual.abi_fingerprint, "{old}");
                assert_eq!(expected.declaration_identities(), actual.declaration_identities(), "{old}");
                assert_eq!(actual.warnings().len(), if explicit { 2 } else { 1 });
            }
        }
    }
}

/// Resolved free identities and parameter ordinals ignore imports, source parts and binder spelling.
#[test]
fn template_free_names_use_resolved_identity() {
    let before = "struct Item { value: u32 } struct Data<T> { item: Item, value: T }";
    let after = "struct Item { value: u32 } struct Data<Value> { item: proof::fingerprints::Item, value: Value }";
    assert_eq!(fingerprint(before), fingerprint(after));
}

/// Pins canonical ABI encoding, including versionless declarations and generic payloads.
#[test]
fn canonical_module_encoding_has_stable_golden_digest() {
    let source = "enum State: u8 { Empty = 0, Ready = 7 } enum Data<T> { Empty, Value(T) } struct Snapshot { state: State, value: Data<bool> }";
    assert_eq!(
        fingerprint(source),
        [
            65, 155, 207, 172, 171, 247, 202, 231, 229, 51, 111, 50, 202, 59, 23, 135,
            24, 212, 50, 199, 155, 146, 255, 32, 104, 217, 207, 26, 218, 142, 121, 66,
        ]
    );
}

/// Rust method-wrapper companion names do not enter canonical interface identities.
/// These goldens include a generic imported base, mutable derived method,
/// and the legitimate authored interface named Client.
#[test]
fn canonical_interfaces_keep_exact_identities() {
    let sources = [
        (
            "proof/base.ncidl",
            "struct Value { number: u32 } interface Base<T> { fn echo(&self, value: T) -> T; }",
        ),
        (
            "proof/derived.ncidl",
            "extern proof.base; interface Derived: proof::base::Base<u32> { fn set_value(&mut self, value: u32); } interface Client { fn call(&self) -> u32; }",
        ),
    ];
    let graph = resolve_modules(
        sources
            .into_iter()
            .map(|(path, source)| parse_module(Path::new(path), source).unwrap())
            .collect(),
    )
    .unwrap();
    assert_eq!(
        graph.module("proof.base").unwrap().abi_fingerprint,
        [
            168, 220, 241, 79, 43, 85, 53, 137, 71, 203, 163, 113, 132, 136, 127, 177,
            33, 154, 98, 202, 16, 113, 164, 179, 233, 137, 76, 241, 68, 199, 23, 92,
        ]
    );
    assert_eq!(
        graph.module("proof.derived").unwrap().abi_fingerprint,
        [
            46, 0, 45, 134, 91, 26, 200, 52, 252, 92, 96, 193, 237, 7, 248, 130,
            5, 234, 239, 99, 223, 196, 243, 238, 195, 128, 174, 143, 187, 97, 162, 24,
        ]
    );
    let declaration = graph
        .module("proof.base")
        .unwrap()
        .declaration_identities()
        .iter()
        .find(|declaration| declaration.qualified_name == "proof.base.Value")
        .unwrap();
    assert_eq!(declaration.id.to_string(), "d5cbba42-a5b8-5fc5-bea5-6501f55276b3");
    assert_eq!(
        declaration.abi_signature,
        [
            207, 135, 248, 89, 133, 104, 183, 218, 110, 115, 113, 113, 115, 154, 1, 138,
            173, 63, 83, 184, 52, 245, 178, 226, 135, 246, 219, 204, 104, 67, 180, 146,
        ]
    );
    let declaration = graph
        .module("proof.derived")
        .unwrap()
        .declaration_identities()
        .iter()
        .find(|declaration| declaration.qualified_name == "proof.base.BaseInstance3d933e6484685ca6993bfb6bd7a4aedb")
        .unwrap();
    assert_eq!(declaration.id.to_string(), "3d933e64-8468-5ca6-993b-fb6bd7a4aedb");
    assert_eq!(
        declaration.abi_signature,
        [
            122, 73, 184, 219, 28, 138, 58, 208, 82, 115, 185, 170, 59, 73, 38, 64,
            126, 94, 146, 48, 10, 131, 198, 24, 124, 108, 75, 67, 127, 51, 136, 193,
        ]
    );
    let declaration = graph
        .module("proof.derived")
        .unwrap()
        .declaration_identities()
        .iter()
        .find(|declaration| declaration.qualified_name == "proof.derived.Client")
        .unwrap();
    assert_eq!(declaration.id.to_string(), "fb47ac05-e084-5081-8d76-45f013e6b236");
    assert_eq!(
        declaration.abi_signature,
        [
            12, 86, 123, 180, 122, 172, 196, 114, 246, 155, 124, 2, 48, 139, 151, 117,
            15, 169, 63, 192, 134, 251, 101, 3, 113, 149, 193, 242, 110, 167, 224, 135,
        ]
    );
    let declaration = graph
        .module("proof.derived")
        .unwrap()
        .declaration_identities()
        .iter()
        .find(|declaration| declaration.qualified_name == "proof.derived.Derived")
        .unwrap();
    assert_eq!(declaration.id.to_string(), "4648447b-8190-5503-a7bc-3137a4546be3");
    assert_eq!(
        declaration.abi_signature,
        [
            122, 192, 253, 20, 122, 212, 78, 97, 67, 109, 104, 58, 18, 203, 59, 34,
            119, 80, 16, 245, 41, 16, 237, 198, 106, 19, 141, 159, 240, 161, 82, 108,
        ]
    );
}

/// A stale generated interface remains nominally identical, but fails the
/// exact signature check, even for drafts with the same native ABI version.
#[test]
fn previous_draft_signatures_fail_exact_interface_admission() {
    use neocogi_com::{ComRaw, IUnknownVTable, NC_E_ABI_VERSION, NcAbiDigest, NcInterfaceId};

    let graph = resolve_modules(vec![
        parse_module(
            Path::new("proof/loans.ncidl"),
            r#"
            interface ISink<T> { fn take(&self, value: T); }
            interface IBoxSink { fn take(&self, value: ComBox<INcString>); }
            struct Use { sink: ComArc<ISink<ComBox<INcString>>> }
        "#,
        )
        .unwrap(),
    ])
    .unwrap();
    let module = graph.module("proof.loans").unwrap();
    const PREVIOUS_DIRECT: [u8; 32] = [
        227, 90, 40, 71, 207, 102, 81, 228, 153, 147, 97, 11, 134, 34, 138, 240,
        224, 93, 131, 41, 162, 250, 64, 83, 251, 142, 2, 55, 183, 215, 220, 202,
    ];
    const CURRENT_DIRECT: [u8; 32] = [
        34, 11, 146, 31, 127, 35, 207, 172, 232, 56, 250, 77, 234, 132, 226, 142,
        216, 178, 47, 59, 253, 89, 255, 11, 162, 230, 141, 159, 200, 125, 147, 174,
    ];
    const PREVIOUS_CLOSED: [u8; 32] = [
        255, 240, 220, 101, 242, 236, 133, 32, 5, 213, 143, 196, 102, 70, 132, 128,
        49, 77, 196, 230, 136, 98, 138, 228, 121, 234, 111, 153, 73, 135, 33, 96,
    ];
    const CURRENT_CLOSED: [u8; 32] = [
        100, 249, 63, 184, 96, 17, 123, 30, 171, 206, 160, 157, 203, 109, 73, 34,
        125, 209, 235, 82, 29, 251, 234, 157, 88, 241, 170, 210, 34, 150, 182, 54,
    ];

    for (name, previous, signature) in [
        ("IBoxSink", &PREVIOUS_DIRECT, &CURRENT_DIRECT),
        ("ISinkInstance0cd4bba881e3511a8eef3596b56f4352", &PREVIOUS_CLOSED, &CURRENT_CLOSED),
    ] {
        let current = module.declaration(name).unwrap();
        assert_eq!(&current.abi_signature, signature);
        let expected = NcInterfaceId::new(current.id, NcAbiDigest::from_static(signature));
        let stale = NcInterfaceId::new(current.id, NcAbiDigest::from_static(previous));
        let table = IUnknownVTable { interface_id: &stale };
        let mut storage = 0_u8;
        let pair = ComRaw {
            object: (&raw mut storage).cast(),
            vtable: &table,
        };
        // SAFETY: the identity check only reads the initialized common prefix
        // and identity. It never calls a slot or reads the object storage.
        assert_eq!(unsafe { neocogi_com::testing::validate_iunknown(pair, &expected) }, Err(NC_E_ABI_VERSION));
    }
}
