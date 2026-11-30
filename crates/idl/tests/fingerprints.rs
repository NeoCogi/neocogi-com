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
        "interface Value { fn read(&self) -> Result<u32>; }",
        "struct Value<T> { count: T } struct Closed { value: Value<u32> }",
        "enum Value<T> { Empty, Present(T) } struct Closed { value: Value<u32> }",
        "interface Value<T> { fn read(&self) -> Result<T>; } interface Closed: Value<u32> {}",
    ] {
        for explicit in [false, true] {
            let uuid = "9be73186-f123-47bc-8140-4a57825eeb21";
            let current = if explicit { format!("#[id(\"{uuid}\")] {source}") } else { source.to_owned() };
            let expected = graph(&current);
            let expected = expected.module("proof.fingerprints").unwrap();
            assert!(expected.source.warnings.is_empty());
            for version in [0, 1, 2, u32::MAX] {
                let old = if explicit {
                    format!("#[version({version})] #[id({version}, \"{uuid}\")] {source}")
                } else {
                    format!("#[version({version})] {source}")
                };
                let actual = graph(&old);
                let actual = actual.module("proof.fingerprints").unwrap();
                assert_eq!(expected.abi_fingerprint, actual.abi_fingerprint, "{old}");
                assert_eq!(expected.declarations, actual.declarations, "{old}");
                assert_eq!(actual.source.warnings.len(), if explicit { 2 } else { 1 });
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

/// Pins canonical encoding v20, including versionless declarations and generic payloads.
#[test]
fn canonical_module_encoding_has_stable_golden_digest() {
    let source = "enum State: u8 { Empty = 0, Ready = 7 } enum Data<T> { Empty, Value(T) } struct Snapshot { state: State, value: Data<bool> }";
    assert_eq!(
        fingerprint(source),
        [
            40, 222, 53, 243, 251, 165, 14, 138, 233, 13, 87, 191, 98, 154, 204, 207, 135, 158, 61, 49, 88, 196, 56, 28, 231, 83, 170, 27, 2, 102, 21, 159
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
            "struct Value { number: u32 } interface Base<T> { fn echo(&self, value: T) -> Result<T>; }",
        ),
        (
            "proof/derived.ncidl",
            "extern proof.base; interface Derived: proof::base::Base<u32> { fn set_value(&mut self, value: u32) -> Result<()>; } interface Client { fn call(&self) -> Result<u32>; }",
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
            154, 92, 164, 48, 112, 165, 36, 34, 120, 53, 206, 115, 141, 74, 82, 111, 96, 14, 204, 25, 252, 85, 178, 101, 202, 11, 71, 18, 222, 79, 51, 52
        ]
    );
    assert_eq!(
        graph.module("proof.derived").unwrap().abi_fingerprint,
        [
            24, 136, 127, 32, 196, 14, 111, 131, 227, 167, 230, 96, 116, 197, 93, 52, 97, 50, 222, 226, 135, 29, 103, 165, 117, 8, 201, 12, 191, 210, 59, 54
        ]
    );
    let declaration = graph
        .module("proof.base")
        .unwrap()
        .declarations
        .iter()
        .find(|declaration| declaration.qualified_name == "proof.base.Value")
        .unwrap();
    assert_eq!(declaration.id.to_string(), "d5cbba42-a5b8-5fc5-bea5-6501f55276b3");
    assert_eq!(
        declaration.abi_signature,
        [
            209, 232, 52, 168, 15, 156, 214, 134, 80, 182, 58, 176, 14, 78, 214, 113, 110, 38, 34, 158, 33, 183, 93, 79, 169, 176, 48, 147, 164, 70, 150, 171
        ]
    );
    let declaration = graph
        .module("proof.derived")
        .unwrap()
        .declarations
        .iter()
        .find(|declaration| declaration.qualified_name == "proof.base.BaseInstance3d933e6484685ca6993bfb6bd7a4aedb")
        .unwrap();
    assert_eq!(declaration.id.to_string(), "3d933e64-8468-5ca6-993b-fb6bd7a4aedb");
    assert_eq!(
        declaration.abi_signature,
        [
            66, 164, 76, 69, 48, 231, 210, 56, 133, 9, 196, 102, 179, 90, 170, 117, 14, 35, 81, 116, 107, 115, 173, 202, 232, 106, 31, 121, 36, 83, 173, 127
        ]
    );
    let declaration = graph
        .module("proof.derived")
        .unwrap()
        .declarations
        .iter()
        .find(|declaration| declaration.qualified_name == "proof.derived.Client")
        .unwrap();
    assert_eq!(declaration.id.to_string(), "fb47ac05-e084-5081-8d76-45f013e6b236");
    assert_eq!(
        declaration.abi_signature,
        [
            145, 132, 111, 222, 216, 204, 129, 199, 231, 242, 17, 39, 210, 53, 19, 23, 53, 123, 227, 213, 97, 238, 88, 120, 136, 68, 231, 21, 168, 90, 2, 146
        ]
    );
    let declaration = graph
        .module("proof.derived")
        .unwrap()
        .declarations
        .iter()
        .find(|declaration| declaration.qualified_name == "proof.derived.Derived")
        .unwrap();
    assert_eq!(declaration.id.to_string(), "4648447b-8190-5503-a7bc-3137a4546be3");
    assert_eq!(
        declaration.abi_signature,
        [
            230, 255, 27, 48, 135, 73, 21, 81, 239, 129, 191, 170, 206, 107, 236, 85, 149, 129, 151, 72, 210, 152, 143, 40, 191, 158, 186, 224, 240, 68, 163,
            10
        ]
    );
}

/// A stale generated interface remains nominally identical, but cannot supply
/// a typed call slot. A generic parameter may become boxed only when closed.
#[test]
fn old_boxed_call_slots_fail_exact_interface_admission() {
    use neocogi_com::{ComRaw, IUnknownVTable, NC_E_ABI_VERSION, NcAbiDigest, NcInterfaceId, raw};

    let graph = resolve_modules(vec![
        parse_module(
            Path::new("proof/loans.ncidl"),
            r#"
            interface ISink<T> { fn take(&self, value: T) -> Result<()>; }
            interface IBoxSink { fn take(&self, value: ComBox<INcString>) -> Result<()>; }
            struct Use { sink: ComArc<ISink<ComBox<INcString>>> }
        "#,
        )
        .unwrap(),
    ])
    .unwrap();
    let module = graph.module("proof.loans").unwrap();
    const DIRECT_V16: [u8; 32] = [
        67, 93, 17, 59, 150, 67, 185, 38, 226, 48, 67, 118, 134, 217, 158, 61, 202, 101, 145, 233, 19, 37, 239, 43, 184, 254, 96, 116, 111, 45, 91, 236,
    ];
    const GENERIC_V16: [u8; 32] = [
        207, 75, 62, 24, 74, 142, 124, 93, 85, 3, 214, 194, 199, 206, 169, 4, 238, 126, 103, 75, 66, 232, 15, 201, 147, 248, 47, 253, 136, 26, 108, 97,
    ];
    const DIRECT_V17: [u8; 32] = [
        235, 58, 133, 113, 241, 85, 207, 136, 128, 185, 14, 248, 152, 209, 29, 219, 38, 97, 192, 252, 207, 74, 37, 133, 32, 221, 81, 130, 198, 141, 83, 150,
    ];
    const GENERIC_V17: [u8; 32] = [
        87, 173, 221, 139, 137, 181, 52, 147, 96, 55, 31, 248, 254, 230, 65, 44, 123, 250, 27, 153, 49, 80, 161, 28, 175, 189, 69, 135, 246, 197, 58, 176,
    ];
    const DIRECT_V18: [u8; 32] = [
        26, 175, 49, 57, 87, 236, 102, 49, 212, 74, 105, 74, 17, 117, 173, 194, 225, 156, 40, 118, 248, 227, 112, 80, 83, 113, 123, 195, 132, 54, 194, 177,
    ];
    const GENERIC_V18: [u8; 32] = [
        26, 3, 13, 98, 22, 25, 200, 20, 73, 145, 94, 137, 155, 205, 64, 224, 191, 247, 152, 45, 232, 44, 125, 116, 54, 251, 88, 198, 201, 153, 68, 62,
    ];
    const DIRECT_V19: [u8; 32] = [
        126, 27, 45, 13, 189, 166, 229, 174, 229, 228, 188, 103, 69, 191, 226, 146, 42, 56, 49, 63, 43, 9, 71, 176, 100, 149, 138, 84, 249, 18, 114, 116,
    ];
    const GENERIC_V19: [u8; 32] = [
        246, 18, 126, 192, 26, 52, 84, 220, 175, 65, 118, 160, 202, 73, 57, 186, 138, 251, 48, 47, 255, 92, 186, 240, 36, 163, 238, 87, 168, 35, 66, 145,
    ];
    const DIRECT_V20: [u8; 32] = [
        71, 183, 74, 1, 216, 67, 131, 90, 18, 225, 141, 189, 8, 185, 213, 247, 57, 213, 162, 37, 105, 22, 34, 19, 230, 149, 113, 42, 48, 113, 95, 16,
    ];
    const GENERIC_V20: [u8; 32] = [
        73, 195, 130, 186, 236, 145, 104, 160, 75, 235, 243, 50, 124, 163, 33, 226, 165, 14, 217, 96, 169, 241, 194, 191, 10, 116, 38, 94, 147, 188, 41, 124,
    ];
    for (name, old_digests, new_digest) in [
        ("IBoxSink", [&DIRECT_V16, &DIRECT_V17, &DIRECT_V18, &DIRECT_V19], &DIRECT_V20),
        (
            "ISinkInstance0cd4bba881e3511a8eef3596b56f4352",
            [&GENERIC_V16, &GENERIC_V17, &GENERIC_V18, &GENERIC_V19],
            &GENERIC_V20,
        ),
    ] {
        let current = module.declaration(name).unwrap();
        assert_eq!(&current.abi_signature, new_digest);
        let expected = NcInterfaceId::new(current.id, NcAbiDigest::from_static(new_digest));
        for old_digest in old_digests {
            let stale = NcInterfaceId::new(current.id, NcAbiDigest::from_static(old_digest));
            let table = IUnknownVTable { interface_id: &stale };
            let mut storage = 0_u8;
            let pair = ComRaw {
                object: (&raw mut storage).cast(),
                vtable: &table,
            };
            // SAFETY: the identity check only reads the initialized common prefix
            // and identity. It never calls a slot or reads the object storage.
            assert_eq!(unsafe { raw::__nc_validate_iunknown_interface(pair, &expected) }, Err(NC_E_ABI_VERSION));
        }
    }
}
