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
            190, 15, 86, 167, 127, 120, 241, 129, 111, 173, 46, 182, 188, 55, 199, 148, 103, 117, 116, 46, 96, 237, 206, 66, 145, 49, 253, 134, 168, 245, 10,
            44,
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
            17, 168, 233, 169, 129, 90, 5, 41, 83, 14, 137, 89, 110, 7, 70, 86, 254, 226, 124, 250, 170, 144, 236, 156, 47, 176, 167, 138, 183, 25, 214, 178,
        ]
    );
    assert_eq!(
        graph.module("proof.derived").unwrap().abi_fingerprint,
        [
            105, 94, 120, 234, 30, 37, 43, 55, 188, 183, 93, 128, 97, 232, 62, 52, 34, 237, 246, 48, 189, 120, 155, 165, 180, 25, 17, 79, 234, 217, 168, 39,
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
            28, 182, 111, 3, 41, 145, 59, 59, 184, 93, 67, 82, 221, 158, 122, 43, 232, 94, 192, 69, 183, 44, 19, 245, 7, 137, 19, 173, 77, 143, 137, 251,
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
            207, 183, 65, 50, 223, 197, 119, 44, 206, 212, 229, 22, 42, 143, 161, 96, 150, 123, 192, 186, 116, 137, 159, 109, 222, 73, 205, 108, 208, 96, 255,
            148,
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
            162, 252, 66, 228, 207, 244, 156, 216, 141, 146, 13, 135, 148, 176, 153, 205, 156, 28, 25, 176, 0, 201, 57, 191, 17, 12, 9, 167, 168, 250, 234,
            202,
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
            205, 249, 139, 208, 76, 253, 35, 228, 83, 239, 126, 144, 195, 27, 37, 176, 78, 191, 243, 194, 193, 0, 140, 79, 58, 30, 93, 223, 37, 107, 130, 252,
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
            Path::new("proof/borrows.ncidl"),
            r#"
            interface ISink<T> { fn take(&self, value: T); }
            interface IBoxSink { fn take(&self, value: ComBox<INcString>); }
            struct Use { sink: ComArc<ISink<ComBox<INcString>>> }
        "#,
        )
        .unwrap(),
    ])
    .unwrap();
    let module = graph.module("proof.borrows").unwrap();
    // Resolve the same source under the earlier signature grammar and the
    // previous implicit-result grammar. Both must fail exact admission.
    const PREVIOUS_DIRECT: [u8; 32] = [
        11, 119, 56, 98, 215, 170, 72, 187, 165, 68, 109, 228, 243, 10, 196, 82, 229, 19, 226, 76, 52, 228, 40, 4, 154, 150, 228, 148, 246, 22, 141, 0,
    ];
    const IMPLICIT_DIRECT: [u8; 32] = [
        27, 127, 34, 245, 235, 125, 75, 12, 124, 138, 126, 168, 67, 128, 228, 46, 117, 153, 51, 115, 173, 95, 222, 11, 117, 114, 178, 150, 42, 229, 22, 196,
    ];
    const CURRENT_DIRECT: [u8; 32] = [
        203, 9, 67, 239, 76, 51, 115, 153, 80, 143, 239, 238, 87, 3, 240, 158, 237, 156, 225, 31, 71, 203, 213, 84, 235, 1, 177, 178, 87, 40, 103, 248,
    ];
    const PREVIOUS_CLOSED: [u8; 32] = [
        184, 231, 196, 208, 232, 14, 252, 127, 100, 29, 60, 16, 34, 129, 128, 217, 83, 227, 16, 52, 0, 19, 116, 175, 117, 109, 2, 3, 7, 117, 171, 134,
    ];
    const IMPLICIT_CLOSED: [u8; 32] = [
        19, 193, 221, 68, 215, 144, 97, 13, 184, 91, 238, 74, 95, 8, 1, 59, 143, 209, 239, 181, 247, 211, 68, 175, 90, 22, 11, 122, 248, 108, 34, 50,
    ];
    const CURRENT_CLOSED: [u8; 32] = [
        159, 156, 148, 98, 168, 48, 216, 216, 109, 232, 181, 205, 41, 243, 190, 136, 149, 248, 29, 54, 22, 230, 151, 191, 20, 57, 253, 129, 128, 216, 33, 86,
    ];
    for (name, previous, signature) in [
        ("IBoxSink", &PREVIOUS_DIRECT, &CURRENT_DIRECT),
        ("IBoxSink", &IMPLICIT_DIRECT, &CURRENT_DIRECT),
        ("ISinkInstance47c8c4d8fed455709f365bc0d639aa8a", &PREVIOUS_CLOSED, &CURRENT_CLOSED),
        ("ISinkInstance47c8c4d8fed455709f365bc0d639aa8a", &IMPLICIT_CLOSED, &CURRENT_CLOSED),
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
