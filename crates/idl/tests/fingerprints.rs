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

/// Pins canonical encoding v17, including versionless declarations and generic payloads.
#[test]
fn canonical_module_encoding_has_stable_golden_digest() {
    let source = "enum State: u8 { Empty = 0, Ready = 7 } enum Data<T> { Empty, Value(T) } struct Snapshot { state: State, value: Data<bool> }";
    assert_eq!(
        fingerprint(source),
        [
            168, 24, 71, 179, 211, 239, 36, 127, 32, 119, 44, 178, 206, 54, 118, 109, 154, 209, 242, 172, 124, 130, 205, 167, 11, 11, 178, 21, 190, 208, 144,
            205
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
            107, 199, 234, 155, 210, 49, 79, 20, 209, 243, 58, 0, 116, 189, 239, 49, 3, 134, 18, 20, 97, 228, 236, 56, 4, 124, 201, 186, 130, 16, 53, 20
        ]
    );
    assert_eq!(
        graph.module("proof.derived").unwrap().abi_fingerprint,
        [
            226, 240, 193, 39, 46, 101, 29, 107, 59, 228, 162, 116, 203, 237, 53, 95, 27, 46, 43, 146, 249, 253, 69, 16, 85, 116, 143, 122, 122, 200, 69, 164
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
            98, 142, 102, 36, 131, 151, 210, 188, 41, 26, 55, 181, 125, 150, 116, 223, 147, 134, 186, 241, 36, 97, 189, 141, 116, 245, 16, 169, 137, 53, 41,
            233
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
            120, 176, 19, 115, 71, 12, 92, 28, 172, 112, 146, 72, 241, 25, 240, 27, 18, 26, 75, 132, 150, 180, 84, 54, 38, 70, 78, 198, 109, 75, 134, 140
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
            70, 70, 209, 186, 142, 165, 125, 28, 214, 160, 18, 89, 92, 183, 203, 183, 197, 119, 53, 18, 81, 56, 229, 182, 32, 169, 245, 79, 155, 47, 98, 62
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
            237, 69, 12, 202, 195, 231, 61, 82, 158, 129, 28, 67, 78, 11, 33, 173, 157, 5, 245, 30, 135, 189, 27, 241, 205, 84, 50, 97, 67, 176, 169, 171
        ]
    );
}

/// A stale generated interface remains nominally identical, but cannot supply
/// a typed call slot. A generic parameter may become boxed only when closed.
#[test]
fn old_boxed_call_slots_fail_exact_interface_admission() {
    use neocogi_com::{ComRaw, IUnknownVTable, NC_E_ABI_VERSION, NcAbiDigest, NcInterfaceId, lifetime::EXCLUSIVE_UNKNOWN_VTABLE, raw};

    let graph = resolve_modules(vec![
        parse_module(
            Path::new("proof/loans.ncidl"),
            r#"
            interface ISink<T> { fn take(&self, value: T) -> Result<()>; }
            interface IBoxSink { fn take(&self, value: ComBox<INcString>) -> Result<()>; }
            struct Use { sink: ComPtr<ISink<ComBox<INcString>>> }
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
    for (name, old_digest, new_digest) in [
        ("IBoxSink", &DIRECT_V16, &DIRECT_V17),
        ("ISinkInstance0cd4bba881e3511a8eef3596b56f4352", &GENERIC_V16, &GENERIC_V17),
    ] {
        let current = module.declaration(name).unwrap();
        assert_eq!(&current.abi_signature, new_digest);
        let expected = NcInterfaceId::new(current.id, NcAbiDigest::from_static(new_digest));
        let stale = NcInterfaceId::new(current.id, NcAbiDigest::from_static(old_digest));
        let table = IUnknownVTable {
            interface_id: &stale,
            ..EXCLUSIVE_UNKNOWN_VTABLE
        };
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
