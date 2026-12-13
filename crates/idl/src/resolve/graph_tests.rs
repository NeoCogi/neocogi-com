//! Public semantic graph regressions isolate small-stack failures from the harness.
use std::{path::Path, process::Command};
use crate::{Module, ModuleGraphError, ResolvedModules, parse_module, resolve_modules};

/// More nominal edges than the original 513-record crashing input; each source
/// expression stays shallow and each successful inline layout remains one byte.
const EDGES: usize = 1024;

/// Builds ordered or cyclic local layout edges without deep source syntax.
fn layout_module(interface: bool, cycle: bool, reverse: bool) -> Module {
    let mut lines = (0..=EDGES)
        .map(|index| {
            let next = (index < EDGES).then_some(index + 1).or(cycle.then_some(0));
            if interface {
                match next {
                    Some(next) => format!("interface A{index:04}: A{next:04} {{}}\n"),
                    None => format!("interface A{index:04} {{}}\n"),
                }
            } else {
                match next {
                    Some(next) => format!("struct A{index:04} {{ next: A{next:04} }}\n"),
                    None => format!("struct A{index:04} {{ value: u8 }}\n"),
                }
            }
        })
        .collect::<Vec<_>>();
    if reverse {
        lines.reverse();
    }
    parse_module(Path::new("proof/layout.ncidl"), &lines.concat()).unwrap()
}

/// Builds a module chain whose dependency order must determine fingerprints,
/// independent of the supplied module order. No layout edge crosses modules.
fn dependency_modules(cycle: bool) -> Vec<Module> {
    (0..=EDGES)
        .map(|index| {
            let next = (index < EDGES).then_some(index + 1).or(cycle.then_some(0));
            let dependency = next.map_or_else(String::new, |next| format!("extern proof.m{next:04};\n"));
            parse_module(
                Path::new(&format!("proof/m{index:04}.ncidl")),
                &format!("{dependency}struct Value {{ value: u8 }}\n"),
            )
            .unwrap()
        })
        .collect()
}

/// Checks the whole canonical graph, not only the success status of traversal.
fn assert_same_identities(first: &ResolvedModules, second: &ResolvedModules) {
    assert_eq!(first.modules().len(), second.modules().len());
    for (first, second) in first.modules().iter().zip(second.modules()) {
        assert_eq!(first.module_id, second.module_id);
        assert_eq!(first.abi_fingerprint, second.abi_fingerprint);
        assert_eq!(first.declaration_identities(), second.declaration_identities());
        assert_eq!(first.dependencies, second.dependencies);
    }
}

/// Completed table lookups honor logical segments and check a projection's full name.
#[test]
fn bound_lookup_uses_the_exact_module_and_declaration() {
    let modules = ["proof_x.ncidl", "proof/x.ncidl", "proof.ncidl"]
        .map(|path| parse_module(Path::new(path), "struct Zebra { value: u8 } struct Alpha { value: u16 }").unwrap());
    let graph = resolve_modules(modules.into()).unwrap();
    for name in ["proof", "proof.x", "proof_x"] {
        let owner = graph.module(name).unwrap();
        let canonical = format!("{name}.Zebra");
        assert_eq!(owner.declaration("Zebra").unwrap().qualified_name, canonical);
        assert_eq!(owner.local_projection(&canonical).unwrap().declaration.name, "Zebra");
        assert!(owner.local_projection("other.Zebra").is_none());
        assert!(owner.declaration("Missing").is_none());
    }
    assert!(graph.module("proof.x.").is_none());
}

/// Canonical v27 digests for a diamond, an unused external edge and a
/// disconnected component, including canonical ordering when source inputs differ.
#[test]
fn authored_graph_fingerprints_match_the_current_encoding() {
    let mut modules = [
        ("proof/leaf.ncidl", "struct Value { value: u32 }"),
        ("proof/left.ncidl", "extern proof.leaf; struct Left { value: u8 }"),
        ("proof/right.ncidl", "extern proof.leaf; struct Right { value: bool }"),
        ("proof/root.ncidl", "extern proof.right; extern proof.left; interface Root {}"),
        ("proof/idle.ncidl", "struct Idle { value: u8 }"),
    ]
    .into_iter()
    .map(|(path, source)| parse_module(Path::new(path), source).unwrap())
    .collect::<Vec<_>>();
    let first = resolve_modules(modules.clone()).unwrap();
    modules.reverse();
    let reversed = resolve_modules(modules).unwrap();
    assert_same_identities(&first, &reversed);
    for (name, expected) in [
        ("proof.idle", "7efb3f367e3ef96e0214e82f89fc4222ee616c57a7c5e558c8f6814a6fec4b89"),
        ("proof.leaf", "366bce3014bcaabceebaedd9a108f250125f2f0bdd1f80781a5a32a18af3dcfd"),
        ("proof.left", "0b779d6064f1e16d96cb14d3db98df3256976b623eff1ae0be571168b0b70b13"),
        ("proof.right", "8854e5609d9a9da28721b65690615ba40447a3392b8e9b6f2dd55a6931d8fefe"),
        ("proof.root", "8e4355e923baa3d7156422587554d98a88e0828fa396bc0d7ec3caf9ffdc8016"),
    ] {
        assert_eq!(first.module(name).unwrap().fingerprint_hex(), expected, "{name}");
    }
}

/// Long finite source graphs succeed and late cycles remain structured errors
/// on the caller stack used by MSVC build scripts. Child watchdogs turn an
/// accidental abort/hang into an ordinary failing regression on every native OS.
#[test]
fn authored_graphs_resolve_on_a_small_caller_stack() {
    const SELECT: &str = "NEOCOGI_IDL_AUTHORED_GRAPH_CASE";
    const TEST: &str = "resolve::graph_tests::authored_graphs_resolve_on_a_small_caller_stack";
    if let Ok(case) = std::env::var(SELECT) {
        #[cfg(target_os = "linux")]
        crate::bounded_child::cap();
        std::thread::Builder::new()
            .stack_size(1024 * 1024)
            .spawn(move || match case.as_str() {
                "records" | "interfaces" => {
                    let interface = case == "interfaces";
                    let first = resolve_modules(vec![layout_module(interface, false, false)]).unwrap();
                    assert_eq!(first.module("proof.layout").unwrap().declarations().len(), EDGES + 1);
                    let reverse = resolve_modules(vec![layout_module(interface, false, true)]).unwrap();
                    assert_same_identities(&first, &reverse);
                }
                "record-cycle" | "interface-cycle" => {
                    let module = layout_module(case == "interface-cycle", true, false);
                    let ModuleGraphError::Resolution(error) = resolve_modules(vec![module]).unwrap_err() else {
                        panic!("expected semantic cycle error")
                    };
                    let diagnostic = &error.diagnostics[0];
                    assert_eq!(diagnostic.code, "EIDL063");
                    assert!(diagnostic.message.ends_with("A1024 -> A0000"));
                    assert_eq!(diagnostic.labels[0].span.path(), "proof/layout.ncidl");
                    assert_eq!(diagnostic.labels[0].span.start().line, EDGES + 1);
                }
                "modules" => {
                    let mut modules = dependency_modules(false);
                    let first = resolve_modules(modules.clone()).unwrap();
                    modules.reverse();
                    let reverse = resolve_modules(modules).unwrap();
                    assert_same_identities(&first, &reverse);
                    for index in 0..EDGES {
                        let current = first.module(&format!("proof.m{index:04}")).unwrap();
                        let next = first.module(&format!("proof.m{:04}", index + 1)).unwrap();
                        assert_eq!(current.dependencies[0].abi_fingerprint, next.abi_fingerprint);
                    }
                }
                "module-cycle" => {
                    let error = resolve_modules(dependency_modules(true)).unwrap_err();
                    assert!(error.to_string().contains("contract dependency cycle: proof.m0000 -> proof.m0001"));
                    assert!(error.to_string().contains("proof.m1024 -> proof.m0000"));
                }
                other => panic!("unknown graph case {other}"),
            })
            .unwrap()
            .join()
            .unwrap();
        println!("authored graph completed without native recursion");
        return;
    }
    let mut failures = Vec::new();
    for case in ["records", "record-cycle", "interfaces", "interface-cycle", "modules", "module-cycle"] {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command.args(["--exact", TEST, "--nocapture", "--test-threads=1"]).env(SELECT, case);
        let output = crate::bounded_child::run(command);
        if !output.status.success() {
            failures.push(format!("{case}: {}\n{}", output.status, String::from_utf8_lossy(&output.stderr)));
        } else {
            assert!(String::from_utf8_lossy(&output.stdout).contains("authored graph completed without native recursion"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
