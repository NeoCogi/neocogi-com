//! Authored contract revisions share one encoding across templates and concrete types.
use std::path::Path;
use neocogi_idl::{parse_module, resolve_modules, DeclarationIdentity, ResolvedModules};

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
            105, 84, 16, 147, 123, 139, 34, 146, 161, 20, 219, 66, 191, 179, 64, 207, 64, 157, 29, 85, 255, 108, 249, 187, 175, 59, 192, 246, 232, 241, 115,
            105
        ]
    );
    assert_eq!(
        graph.module("proof.derived").unwrap().abi_fingerprint,
        [
            176, 143, 178, 109, 110, 219, 203, 186, 204, 101, 18, 158, 105, 36, 55, 91, 44, 178, 124, 165, 244, 27, 70, 16, 84, 72, 12, 12, 103, 126, 203, 42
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
            155, 74, 8, 230, 121, 89, 142, 76, 171, 176, 2, 238, 33, 222, 78, 49, 233, 164, 161, 76, 45, 46, 4, 188, 141, 43, 39, 46, 69, 4, 175, 228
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
    reject_stale(
        declaration,
        &[
            207, 183, 65, 50, 223, 197, 119, 44, 206, 212, 229, 22, 42, 143, 161, 96, 150, 123, 192, 186, 116, 137, 159, 109, 222, 73, 205, 108, 208, 96, 255,
            148,
        ],
        &[
            232, 108, 130, 44, 170, 77, 114, 64, 104, 39, 20, 54, 110, 156, 191, 92, 25, 61, 106, 104, 209, 234, 173, 192, 134, 167, 37, 127, 196, 12, 196, 154,
        ],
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
            150, 72, 144, 186, 42, 100, 21, 123, 100, 18, 6, 13, 156, 57, 114, 182, 86, 242, 110, 125, 87, 104, 192, 245, 238, 28, 200, 121, 16, 118, 165, 68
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
    reject_stale(
        declaration,
        &[
            205, 249, 139, 208, 76, 253, 35, 228, 83, 239, 126, 144, 195, 27, 37, 176, 78, 191, 243, 194, 193, 0, 140, 79, 58, 30, 93, 223, 37, 107, 130, 252,
        ],
        &[
            209, 44, 96, 111, 81, 235, 87, 137, 108, 126, 137, 90, 173, 107, 200, 109, 209, 212, 182, 85, 152, 154, 14, 233, 248, 70, 225, 218, 197, 249, 75,
            241,
        ],
    );
}

/// A stale generated interface remains nominally identical, but fails the
/// exact signature check, even for drafts with the same native ABI version.
#[test]
fn previous_draft_signatures_fail_exact_interface_admission() {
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
    // Keep snapshots of the earlier signature grammar, implicit results and
    // ordinary methods with a native status. All three must fail admission.
    const PREVIOUS_DIRECT: [u8; 32] = [
        11, 119, 56, 98, 215, 170, 72, 187, 165, 68, 109, 228, 243, 10, 196, 82, 229, 19, 226, 76, 52, 228, 40, 4, 154, 150, 228, 148, 246, 22, 141, 0,
    ];
    const IMPLICIT_DIRECT: [u8; 32] = [
        27, 127, 34, 245, 235, 125, 75, 12, 124, 138, 126, 168, 67, 128, 228, 46, 117, 153, 51, 115, 173, 95, 222, 11, 117, 114, 178, 150, 42, 229, 22, 196,
    ];
    const CURRENT_DIRECT: [u8; 32] = [
        119, 22, 217, 9, 136, 28, 73, 139, 90, 9, 20, 236, 18, 81, 8, 193, 188, 181, 84, 207, 240, 12, 91, 126, 226, 206, 194, 111, 196, 149, 210, 4,
    ];
    const STATUS_DIRECT: [u8; 32] = [
        203, 9, 67, 239, 76, 51, 115, 153, 80, 143, 239, 238, 87, 3, 240, 158, 237, 156, 225, 31, 71, 203, 213, 84, 235, 1, 177, 178, 87, 40, 103, 248,
    ];
    const PREVIOUS_CLOSED: [u8; 32] = [
        184, 231, 196, 208, 232, 14, 252, 127, 100, 29, 60, 16, 34, 129, 128, 217, 83, 227, 16, 52, 0, 19, 116, 175, 117, 109, 2, 3, 7, 117, 171, 134,
    ];
    const IMPLICIT_CLOSED: [u8; 32] = [
        19, 193, 221, 68, 215, 144, 97, 13, 184, 91, 238, 74, 95, 8, 1, 59, 143, 209, 239, 181, 247, 211, 68, 175, 90, 22, 11, 122, 248, 108, 34, 50,
    ];
    const CURRENT_CLOSED: [u8; 32] = [
        129, 106, 34, 86, 92, 147, 188, 117, 65, 1, 56, 140, 30, 163, 118, 165, 35, 138, 74, 153, 137, 146, 67, 119, 5, 19, 245, 3, 5, 1, 186, 251,
    ];
    const STATUS_CLOSED: [u8; 32] = [
        159, 156, 148, 98, 168, 48, 216, 216, 109, 232, 181, 205, 41, 243, 190, 136, 149, 248, 29, 54, 22, 230, 151, 191, 20, 57, 253, 129, 128, 216, 33, 86,
    ];
    for (name, previous, signature) in [
        ("IBoxSink", &PREVIOUS_DIRECT, &CURRENT_DIRECT),
        ("IBoxSink", &IMPLICIT_DIRECT, &CURRENT_DIRECT),
        ("IBoxSink", &STATUS_DIRECT, &CURRENT_DIRECT),
        ("ISinkInstance47c8c4d8fed455709f365bc0d639aa8a", &PREVIOUS_CLOSED, &CURRENT_CLOSED),
        ("ISinkInstance47c8c4d8fed455709f365bc0d639aa8a", &IMPLICIT_CLOSED, &CURRENT_CLOSED),
        ("ISinkInstance47c8c4d8fed455709f365bc0d639aa8a", &STATUS_CLOSED, &CURRENT_CLOSED),
    ] {
        let current = module.declaration(name).unwrap();
        reject_stale(current, previous, signature);
    }
}

/// Checks the old table's identity before accessing any incompatible method.
/// The two snapshots pin both revisions independently of this compiler.
fn reject_stale(current: &DeclarationIdentity, previous: &'static [u8; 32], signature: &'static [u8; 32]) {
    use neocogi_com::{ComRaw, IUnknownVTable, NC_E_ABI_VERSION, NcAbiDigest, NcInterfaceId};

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

/// Each delivery mode must change its own signature. Separate modules avoid
/// passing because a neighbouring slot happened to change the module digest.
#[test]
fn status_returning_drafts_fail_for_every_delivery_mode() {
    for (module, source, interface, iid, previous, current) in [
        (
            "unit",
            "interface IUnit { fn noop(&self); }",
            "IUnit",
            "19f2c13f-c8cd-5654-85ef-05267fb7ae4d",
            &[
                1, 192, 222, 52, 11, 145, 44, 190, 170, 246, 51, 251, 107, 134, 7, 186, 207, 24, 84, 154, 160, 77, 81, 31, 96, 40, 43, 105, 40, 90, 209, 24,
            ],
            &[
                66, 46, 109, 235, 116, 189, 83, 166, 13, 174, 173, 91, 104, 232, 232, 79, 127, 173, 180, 69, 252, 150, 151, 82, 142, 249, 203, 166, 251, 26,
                37, 239,
            ],
        ),
        (
            "plain",
            "interface IPlain { fn number(&self) -> u32; }",
            "IPlain",
            "1176f3f9-6546-5ba2-8a8d-969042a6f699",
            &[
                28, 68, 39, 87, 49, 199, 2, 115, 190, 170, 150, 55, 180, 124, 33, 197, 178, 57, 119, 200, 245, 194, 91, 205, 9, 36, 149, 254, 201, 125, 222,
                170,
            ],
            &[
                100, 199, 206, 166, 205, 65, 141, 60, 68, 169, 251, 170, 33, 195, 35, 93, 97, 20, 132, 106, 140, 37, 63, 244, 181, 72, 86, 179, 17, 179, 171,
                38,
            ],
        ),
        (
            "checked",
            "interface IChecked { fn number(&self) -> ComResult<u32, Status>; }",
            "IChecked",
            "c73c755d-71d2-52e8-b21a-61a15543deb0",
            &[
                97, 253, 230, 95, 81, 4, 91, 93, 191, 23, 113, 52, 149, 249, 75, 144, 102, 38, 109, 86, 2, 223, 149, 40, 221, 177, 1, 9, 192, 49, 166, 106,
            ],
            &[
                127, 57, 168, 188, 82, 189, 163, 83, 179, 133, 127, 67, 121, 8, 151, 57, 9, 221, 210, 31, 53, 198, 137, 61, 200, 205, 171, 241, 161, 157, 82,
                248,
            ],
        ),
        (
            "view",
            "interface IView { #[scoped] fn visit(&self) -> ComOption<&IView>; }",
            "IView",
            "56a06b09-73ea-5997-9b60-58a7f4da38d8",
            &[
                70, 92, 125, 190, 146, 241, 168, 254, 146, 166, 65, 134, 34, 26, 222, 237, 43, 90, 239, 121, 199, 241, 70, 129, 30, 73, 232, 234, 65, 226, 221,
                78,
            ],
            &[
                51, 69, 89, 31, 192, 49, 54, 209, 24, 183, 207, 237, 200, 57, 207, 238, 191, 206, 49, 155, 22, 38, 109, 140, 147, 243, 253, 132, 104, 192, 149,
                189,
            ],
        ),
        (
            "checkedview",
            "interface ICheckedView { #[scoped] fn visit(&self) -> ComResult<ComOption<&ICheckedView>, Status>; }",
            "ICheckedView",
            "cf20447c-1725-5d70-b43c-b92a43977b7a",
            &[
                117, 182, 113, 99, 19, 27, 7, 166, 130, 210, 73, 60, 16, 68, 65, 141, 220, 64, 118, 229, 93, 96, 222, 147, 114, 128, 12, 23, 216, 69, 240, 32,
            ],
            &[
                100, 214, 192, 230, 5, 32, 210, 31, 161, 151, 84, 134, 30, 82, 206, 100, 240, 104, 54, 187, 106, 83, 38, 181, 207, 213, 196, 222, 166, 97, 144,
                185,
            ],
        ),
    ] {
        let path = format!("proof/{module}.ncidl");
        let graph = resolve_modules(vec![parse_module(Path::new(&path), source).unwrap()]).unwrap();
        let declaration = graph.module(&format!("proof.{module}")).unwrap().declaration(interface).unwrap();
        assert_eq!(declaration.id.to_string(), iid);
        reject_stale(declaration, previous, current);
    }
    // A standalone data contract has no dependency on any method.
    let data = parse_module(Path::new("proof/data.ncidl"), "struct Data { count: u32 }").unwrap();
    let graph = resolve_modules(vec![data]).unwrap();
    assert_eq!(
        graph.module("proof.data").unwrap().fingerprint_hex(),
        "8972d24767c538b7760a67918c2ed4b7c71fac278bbaea428dac3d8152c566bb"
    );
}
