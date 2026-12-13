//! Production-path small quotas and guarded public regressions. Expected limits
//! come from fixture structure, not the production estimator's returned costs.

use std::path::Path;
use crate::{Module, ModuleGraphError, parse_module};
use super::budget::{CopyKind, Limits};

/// Parses authored source through the same owned syntax boundary as callers.
fn source(path: &str, text: &str) -> Module {
    parse_module(Path::new(path), text).unwrap()
}

/// Runs actual admission, binding, specialization and downstream resolution.
fn resolve(text: &str, limits: Limits) -> Result<crate::ResolvedModules, ModuleGraphError> {
    crate::resolve::resolve_with_limits(vec![source("proof/budget.ncidl", text)], limits)
}

/// One finite phantom instantiation, without unrelated stored layout constraints.
const FINITE: &str = "struct Marker<T> { value: u8 } struct Root { item: Marker<u32> }";

/// No specialization means no generated allowance, however many authored fields.
#[test]
fn semantic_budget_excludes_source_normalization() {
    let text = format!("struct Source {{ {} }}", (0..200).map(|i| format!("field{i}: u32,")).collect::<String>());
    resolve(
        &text,
        Limits {
            work: 0,
            bytes: 0,
            descent: 0,
            ..Limits::default()
        },
    )
    .unwrap();
}

/// Actual copy-site denials cannot be satisfied by estimator-only unit tests.
#[test]
fn semantic_budget_gates_real_declaration_and_argument_copies() {
    for (kind, text) in [
        (CopyKind::Declaration, FINITE.to_owned()),
        (CopyKind::Type, "struct Twice<T> { a: T, b: T } struct Root { item: Twice<u32> }".to_owned()),
    ] {
        let error = resolve(
            &text,
            Limits {
                denied_copy: Some(kind),
                ..Limits::default()
            },
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("test denied generated copy"), "{error}");
    }
}

/// The two visits required just to inspect the first application cannot happen
/// at zero allowance; returning the error still preserves its real source span.
#[test]
fn semantic_budget_zero_work_and_storage_return_source_errors() {
    for limits in [Limits { work: 0, ..Limits::default() }, Limits { bytes: 0, ..Limits::default() }] {
        let error = resolve(FINITE, limits).unwrap_err();
        let ModuleGraphError::Resolution(error) = error else { panic!("wrong phase") };
        assert_eq!(error.diagnostics[0].code, "EIDL060");
        assert_eq!(error.diagnostics[0].labels.len(), 1);
        let span = &error.diagnostics[0].labels[0].span;
        assert_eq!(span.module(), "proof.budget");
        assert_eq!(span.path(), "proof/budget.ncidl");
        assert!(span.start().column > 1);
    }
}

/// One complete request fits in 100 visits; a hundred cache hits cannot fit in
/// 100. Each later independent resolve gets a fresh operation, not a global quota.
#[test]
fn semantic_budget_cache_hits_spend_batch_work() {
    let limits = Limits { work: 100, ..Limits::default() };
    resolve(FINITE, limits).unwrap();
    let repeated = format!(
        "struct Marker<T> {{ value: u8 }} struct Root {{ {} }}",
        (0..100).map(|i| format!("field{i}: Marker<u32>,")).collect::<String>()
    );
    let error = resolve(&repeated, limits).unwrap_err().to_string();
    assert!(error.contains("compiler work limit"), "{error}");
    resolve(FINITE, limits).unwrap();
}

/// Module entry cannot refresh the shared generated-storage allowance.
#[test]
fn semantic_budget_is_shared_across_consumer_modules() {
    let template = source("proof/template.ncidl", &format!("/// {}\nstruct Marker<T> {{ value: u8 }}", "x".repeat(8192)));
    let consumer = |name: &str| source(name, "extern proof.template; use proof.template::Marker; struct Root { value: Marker<u8> }");
    // Each individual copy fits; two copies of the 8 KiB docs alone exceed 12 KiB.
    let limits = Limits { bytes: 12 * 1024, ..Limits::default() };
    crate::resolve::resolve_with_limits(vec![template.clone(), consumer("proof/a.ncidl")], limits).unwrap();
    crate::resolve::resolve_with_limits(vec![template.clone(), consumer("proof/b.ncidl")], limits).unwrap();
    let error = crate::resolve::resolve_with_limits(vec![template, consumer("proof/a.ncidl"), consumer("proof/b.ncidl")], limits)
        .unwrap_err()
        .to_string();
    assert!(error.contains("compiler storage limit"), "{error}");
}

/// Long owned docs/span/key payloads are charged by actual template admission.
#[test]
fn semantic_budget_charges_generated_documentation() {
    let text = format!("/// {}\n{FINITE}", "x".repeat(8192));
    let error = resolve(&text, Limits { bytes: 4096, ..Limits::default() }).unwrap_err().to_string();
    assert!(error.contains("compiler storage limit"), "{error}");
    resolve(&text, Limits::default()).unwrap();
}

/// Separate template and argument heights fitting does not authorize their sum.
#[test]
fn semantic_budget_checks_destination_plus_argument_height() {
    let text = "struct Place<T> { value: Vec<Vec<T>> } struct Root { value: Place<Vec<Vec<u8>>> }";
    let error = resolve(text, Limits { descent: 6, ..Limits::default() }).unwrap_err().to_string();
    assert!(error.contains("compiler nesting limit"), "{error}");
    resolve(text, Limits::default()).unwrap();
}

/// A finite permutation cycle must preserve descent across declaration reentry.
#[test]
fn semantic_budget_composes_reentrant_descent() {
    let text = "struct Rotate<A, B> { next: Vec<Vec<Vec<Rotate<B, A>>>> } struct Root { value: Rotate<u8, u16> }";
    let error = resolve(text, Limits { descent: 10, ..Limits::default() }).unwrap_err().to_string();
    assert!(error.contains("compiler nesting limit"), "{error}");
    resolve(text, Limits::default()).unwrap();
}

/// At the admission boundary, an exact active cache hit is not a new instance.
#[test]
fn semantic_budget_preserves_recursive_reuse_at_admission_limit() {
    let text = "struct Node<T> { value: T, children: Vec<Node<T>> } struct Root { value: Node<u8> }";
    resolve(
        text,
        Limits {
            instances_depth: 1,
            instances: 1,
            ..Limits::default()
        },
    )
    .unwrap();
}

/// Borrowed slice normalization and interface bases move their existing values;
/// substitutions still cross the genuine copy gate and preserve callable shapes.
#[test]
fn semantic_budget_covers_bases_and_borrowed_slice_substitutions() {
    for text in [
        "interface IBase<T> { fn take(&self, value: &T) -> Result<()>; } interface IDerived: IBase<Slice<u8>> {}",
        "interface IBase<T> {} interface IDerived: IBase<u8> {}",
    ] {
        let error = resolve(
            text,
            Limits {
                denied_copy: Some(CopyKind::Declaration),
                ..Limits::default()
            },
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("test denied generated copy"), "{error}");
        resolve(text, Limits::default()).unwrap();
    }
}

/// The copied body still includes both authored borrow and unsized-slice nodes.
/// That source cost applies even if the template precedes its first user.
#[test]
fn authored_slice_template_copy_uses_raw_descent() {
    for template in ["ABuffer", "ZBuffer"] {
        let text = format!(
            "interface {template}<T> {{ fn put(&self, values: &[u8]) -> Result<()>; }}
             interface Main: {template}<u8> {{}}"
        );
        let mut module = source("proof/budget.ncidl", &text);
        let buffer = module.declarations.iter_mut().find(|item| item.name == template).unwrap();
        let crate::DeclarationKind::Interface(buffer) = &mut buffer.kind else {
            panic!("expected a buffer interface");
        };
        // The parser folds this spelling early. Exercise the internal
        // normalization path by restoring the admitted small raw shape.
        buffer.methods[0].parameters[0].ty = crate::IdlType::Borrowed(Box::new(
            crate::IdlType::UnsizedSlice(Box::new(crate::IdlType::Scalar(crate::ScalarType::U8))),
        ));
        let resolve = |descent| crate::resolve::resolve_with_limits(vec![module.clone()], Limits { descent, ..Limits::default() });
        let error = resolve(4).unwrap_err();
        assert!(error.to_string().contains("compiler nesting limit"), "{error}");
        let graph = resolve(5).unwrap();
        let retained = &graph.module("proof.budget").unwrap().templates()[0];
        let crate::DeclarationKind::Interface(retained) = &retained.kind else {
            panic!("expected the retained interface template");
        };
        assert!(matches!(retained.methods[0].parameters[0].ty, crate::IdlType::Slice(_)));
    }
}

/// Reparse even a single-part directory module using its original source topology.
#[test]
fn reparsing_directory_module_preserves_specializations_and_optional_results() {
    let directory = Path::new("proof/service");
    let path = Path::new("proof/service/objects.ncidl");
    let text = "struct Slot<T> { item: T } struct Record { item: Slot<u32> }\n\
        interface Item {} interface Store { fn get(&self) -> Result<Option<ComArc<Item>>>; }";
    let parse = |path, text| crate::parse_module_parts(directory, &[crate::ModuleSource { path, text }]).unwrap();
    let first = crate::resolve_modules(vec![parse(path, text)]).unwrap();
    let original = first.module("proof.service").unwrap();
    let part = &original.sources()[0];
    assert_eq!(part.module(), "proof.service");
    assert_eq!(part.path(), path.to_str().unwrap());
    let second = crate::resolve_modules(vec![parse(Path::new(part.path()), part.text()), source("proof/alpha.ncidl", "interface Alpha {}")]).unwrap();
    let reparsed = second.module("proof.service").unwrap();
    assert_eq!(reparsed.abi_fingerprint, original.abi_fingerprint);
    assert_eq!(reparsed.declaration_identities(), original.declaration_identities());
    let crate::DeclarationKind::Interface(store) = &reparsed.declaration_model("Store").unwrap().kind else {
        panic!("expected Store interface");
    };
    assert_eq!(store.methods[0].return_passing(), Some(crate::ReturnPassing::SharedOwner { optional: true }));
}

/// Finite duplicate/phantom constructors proceed through exact origins,
/// signatures and qualified borrowed documentation, not just expansion alone.
#[test]
fn bounded_application_generates_qualified_spelling() {
    let text = "struct Pair<A, B> { marker: u8 } struct Marker<T> { marker: u8 } struct Root { value: Marker<Pair<Pair<u8, u8>, Pair<u8, u8>>> }";
    let graph = resolve(
        text,
        Limits {
            work: 4000,
            bytes: 100_000,
            ..Limits::default()
        },
    )
    .unwrap();
    let generated = crate::generate_rust(&graph, "proof.budget").unwrap();
    assert!(generated.contains("proof::budget::Marker<proof::budget::Pair<"));
}

/// Tiny input that formerly manufactured an exponentially duplicated phantom tree.
#[cfg(all(target_os = "linux", not(miri)))]
const PAIR_GROWTH: &str = "struct Pair<A, B> { marker: u8 } struct Grow<T> { children: Vec<Grow<Pair<T, T>>> } struct Root { value: Grow<u8> }";

/// Public production limits, including real bundled parsing, must return a
/// source-located error under a memory ceiling and on a one-MiB semantic caller.
#[cfg(all(target_os = "linux", not(miri)))]
#[test]
fn public_expansion_limits_are_bounded_on_small_caller_stack() {
    const SELECT: &str = "NEOCOGI_IDL_PUBLIC_BUDGET_CASE";
    const TEST: &str = "specialize::tests::public_expansion_limits_are_bounded_on_small_caller_stack";
    if let Ok(case) = std::env::var(SELECT) {
        let text = match case.as_str() {
            "pair" => PAIR_GROWTH.to_owned(),
            "triple" => PAIR_GROWTH.replace("Pair<A, B>", "Pair<A, B, C>").replace("Pair<T, T>", "Pair<T, T, T>"),
            "linear" => "struct Grow<T> { children: Vec<Grow<Option<T>>> } struct Root { value: Grow<u8> }".to_owned(),
            "finite" => FINITE.to_owned(),
            "boundary" => {
                let mut text = String::new();
                for index in 0..64 {
                    text.push_str(&format!("struct Link{index}<T> {{ next: Vec<Link{}<T>> }}", (index + 1).min(63)));
                }
                text.push_str("struct Root { value: Link0<u8> }");
                text
            }
            other => panic!("unknown child {other}"),
        };
        let parsed = source("proof/growth.ncidl", &text);
        crate::bounded_child::cap();
        std::thread::Builder::new()
            .stack_size(1024 * 1024)
            .spawn(move || {
                let result = crate::resolve_modules(vec![parsed]);
                if case == "finite" || case == "boundary" {
                    result.unwrap();
                } else {
                    let error = result.unwrap_err();
                    let ModuleGraphError::Resolution(error) = error else { panic!("wrong phase") };
                    let diagnostic = &error.diagnostics[0];
                    assert_eq!(diagnostic.code, "EIDL060");
                    if case != "linear" {
                        assert!(
                            [
                                "compiler work limit",
                                "compiler storage limit",
                                "compiler nesting limit",
                                "compiler inline nesting limit"
                            ]
                            .iter()
                            .any(|reason| diagnostic.message.contains(reason)),
                            "{diagnostic:?}"
                        );
                    }
                    assert_eq!(diagnostic.labels.len(), 1);
                    assert_eq!(diagnostic.labels[0].span.module(), "proof.growth");
                    assert_eq!(diagnostic.labels[0].span.path(), "proof/growth.ncidl");
                    assert!(diagnostic.labels[0].span.start().column > 1);
                    eprintln!("{case}: {}", diagnostic.message);
                }
            })
            .unwrap()
            .join()
            .unwrap();
        println!("observed bounded public resolution");
        return;
    }
    for case in ["finite", "boundary", "pair", "triple", "linear"] {
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command.args(["--exact", TEST, "--nocapture", "--test-threads=1"]).env(SELECT, case);
        let output = crate::bounded_child::run(command);
        assert!(
            output.status.success(),
            "{case}: {:?}\n{}\n{}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stdout).contains("observed bounded public resolution"));
    }
}

/// A retained output-slice argument must not be documented as a readable slice.
#[test]
fn closed_output_slice_spelling_is_preserved() {
    let graph = resolve("struct Marker<T> { marker: u8 } struct Root { value: Marker<&mut [u8]> }", Limits::default()).unwrap();
    let generated = crate::generate_rust(&graph, "proof.budget").unwrap();
    assert!(generated.contains("proof::budget::Marker<&mut [u8]>"), "{generated}");
}

/// Inline source halves fit separately; their substituted destination is admitted
/// before either real copy gate, independently of combined active Descent.
#[test]
fn composed_inline_height_is_checked_before_generated_copies() {
    let wrap = |ty: &str, n: usize| format!("{}{}{}", "[".repeat(n), ty, "; 1]".repeat(n));
    for declaration in [
        format!("struct Place<T> {{ value: {} }}", wrap("T", 48)),
        format!("enum Place<T> {{ Value({}) }}", wrap("T", 48)),
        format!("enum Place<T> {{ Value {{ item: {} }} }}", wrap("T", 48)),
        format!("interface Place<T> {{ fn get(&self) -> Result<{}>; }}", wrap("T", 48)),
        format!("interface Place<T> {{ fn put(&self, value: &[{}]) -> Result<()>; }}", wrap("T", 47)),
        format!("interface Base<T> {{}} interface Place<T>: Base<{}> {{}}", wrap("T", 47)),
    ] {
        let interface = declaration.contains("interface");
        let request = |depth| {
            let argument = wrap("u8", depth);
            if interface {
                format!("{declaration} interface Root: Place<{argument}> {{}}")
            } else {
                format!("{declaration} struct Root {{ item: Place<{argument}> }}")
            }
        };
        let text = request(48); // 48 wrappers + argument height 49 = 97 > 96.
        for denied in [None, Some(CopyKind::Declaration), Some(CopyKind::Type)] {
            let error = resolve(&text, Limits { denied_copy: denied, ..Limits::default() }).unwrap_err();
            let ModuleGraphError::Resolution(error) = error else {
                panic!("resolution error required")
            };
            assert_eq!(error.diagnostics[0].code, "EIDL060");
            assert!(error.to_string().contains("compiler inline nesting limit"), "{error}");
            assert_eq!(error.diagnostics[0].labels[0].span.path(), "proof/budget.ncidl");
        }
        // One less wrapper composes to exactly 96, including interface bases.
        resolve(&request(47), Limits::default()).unwrap();
    }
}

/// Borrowing a substituted unsized slice becomes one Slice node, and phantom
/// arguments retain their own bounded type roots even without a stored field.
#[test]
fn composed_height_preserves_slice_normalization_and_phantom_arguments() {
    let element = format!("{}u8{}", "[".repeat(93), "; 1]".repeat(93));
    let text = format!("interface View<T> {{ fn take(&self, value: &T) -> Result<()>; }} interface Root: View<Slice<{element}>> {{}}");
    resolve(&text, Limits::default()).unwrap();
    let argument = format!("{}u8{}", "Vec<".repeat(94), ">".repeat(94));
    resolve(
        &format!("struct Phantom<T> {{ marker: u8 }} struct Root {{ item: Phantom<{argument}> }}"),
        Limits::default(),
    )
    .unwrap();
}
