//! Bound method shape, source projection, and canonical native identity.
use std::path::Path;

use super::*;
use crate::{IdlType, parse_module, resolve_modules};

/// Resolves all variants under the same nominal module identity.
fn resolve(source: &str) -> Result<ResolvedModules, ModuleGraphError> {
    let module = parse_module(Path::new("proof/borrows.ncidl"), source).unwrap();
    resolve_modules(vec![module])
}

/// Intrinsic text has no declaration key. Diagnose the authored position
/// before looking up a concrete projection, including after substitution.
#[test]
fn bare_str_reports_position_specific_source_errors() {
    for (source, code, advice) in [
        ("struct Record { label: str }", "EIDL060", "String"),
        ("struct Record { labels: Vec<[str; 2]> }", "EIDL060", "String"),
        ("enum Label { Text(str) }", "EIDL060", "String"),
        ("struct Unused<T> { label: str, extra: T }", "EIDL060", "String"),
        ("interface Reader { fn read(&self, text: str); }", "EIDL061", "&str"),
        ("interface Reader { fn read(&self) -> str; }", "EIDL062", "ComArc<INcString>"),
        (
            "interface Reader<T> { fn read(&self) -> T; } interface Child: Reader<str> {}",
            "EIDL062",
            "ComArc<INcString>",
        ),
        ("interface Reader { fn read(&self) -> [str; 2]; }", "EIDL060", "copied element"),
        ("interface Reader { fn read(&self, text: &[str]); }", "EIDL060", "copied element"),
        ("interface Reader { fn read(&self, text: &mut [str]); }", "EIDL060", "copied element"),
    ] {
        let source = format!("\n{source}");
        let Err(ModuleGraphError::Resolution(error)) = resolve(&source) else {
            panic!("{source}")
        };
        let [diagnostic] = error.diagnostics.as_slice() else {
            panic!("{source}: {error}")
        };
        assert_eq!(diagnostic.code, code, "{source}: {error}");
        assert!(error.to_string().contains(advice), "{source}: {error}");
        let span = &diagnostic.labels[0].span;
        assert_eq!(span.path(), "proof/borrows.ncidl");
        assert_eq!(span.start().line, 2);
        assert_eq!(span.start().column, source.rfind("str").unwrap(), "{source}");
        assert_eq!(span.end().column, span.start().column + 3);
    }

    // A declared result enum stores its payload. A bare Result name has
    // no special meaning in NCIDL. Only the bundled root status result declares failure.
    for source in [
        "struct Slot<T> { value: T }\nstruct Use { label: Slot<str> }",
        "enum Result<T> { Ok(T), Err }\ninterface Reader { fn read(&self) -> Result<str>; }",
        "\ninterface Reader { fn read(&self) -> ComResult<str, u32>; }",
    ] {
        let Err(ModuleGraphError::Resolution(error)) = resolve(source) else {
            panic!("{source}")
        };
        let [diagnostic] = error.diagnostics.as_slice() else { panic!("{error}") };
        assert_eq!(diagnostic.code, "EIDL060", "{error}");
        assert!(error.to_string().contains("String"), "{error}");
        assert_eq!(diagnostic.labels[0].span.start().line, 2);
        if source.contains("ComResult") {
            assert_eq!(diagnostic.labels[1].span.path(), "neocogi/lang.ncidl");
        } else {
            assert_eq!(diagnostic.labels[1].span.start().line, 1);
        }
    }
    let error = resolve("interface Reader { fn read(&self) -> Result<str>; }").unwrap_err();
    assert!(error.to_string().contains("EIDL070"), "{error}");
    resolve(
        "struct Slot<T> { value: T } struct Valid { slot: Slot<u32>, text: String }
        interface Reader { fn read(&self, text: &str) -> ComArc<INcString>; }",
    )
    .unwrap();
}

/// Every invalid specialization gets one storage error, including payloads
/// shared by several methods. Independent result errors must still surface.
#[test]
fn substituted_text_preserves_independent_diagnostics() {
    let source = "struct Bad { name: str }
        struct Slot<T> { value: T }
        struct Other<T> { value: Vec<T> }
        struct Use { left: Slot<str>, right: Other<str> }
        interface IItem {}
        interface Reader {
            fn read(&self) -> ComResult<ComArc<IItem>, str>;
            fn again(&self) -> ComResult<ComArc<IItem>, str>;
            fn invalid(&self) -> str;
        }";
    let Err(ModuleGraphError::Resolution(error)) = resolve(source) else {
        panic!("invalid stored text")
    };
    assert_eq!(error.diagnostics.len(), 5, "{error}");
    for name in ["Bad", "Slot<str>", "Other<str>", "ComResult<", "Reader::invalid"] {
        assert_eq!(error.diagnostics.iter().filter(|d| d.message.contains(name)).count(), 1, "{error}");
    }
    assert_eq!(error.diagnostics.iter().filter(|d| d.code == "EIDL060").count(), 4);
    assert!(error.diagnostics.iter().any(|d| d.code == "EIDL062"));
}

/// Gets the actual methods of the named closed declaration.
fn methods<'a>(graph: &'a ResolvedModules, name: &str) -> &'a [Method] {
    let DeclarationKind::Interface(interface) = &graph.module("proof.borrows").unwrap().declaration_model(name).unwrap().kind else {
        panic!("interface");
    };
    &interface.methods
}

/// A scoped callback requires an enum capable of borrowing an interface.
#[test]
fn unused_scoped_templates_reject_impossible_result_shapes() {
    for (prefix, result) in [
        ("", "u32"),
        ("struct Record { value: u32 }", "Record"),
        ("enum Plain { Empty, Number(u32) }", "Plain"),
        ("enum Mixed { View(&IItem), Own(ComArc<IItem>) }", "Mixed"),
        ("enum Mixed<U> { View(&IItem), Other(U) }", "Mixed<ComArc<IItem>>"),
        ("", "&IItem"),
        ("", "ComOption<u32>"),
        ("", "ComOption<&[T]>"),
        ("enum Payload<U> { Missing, Present { value: U } }", "Payload<&T>"),
    ] {
        let source = format!("{prefix}\ninterface IItem {{}}\ninterface IUnused<T> {{\n    #[scoped] fn get(&self) -> {result};\n}}");
        let ModuleGraphError::Resolution(error) = resolve(&source).unwrap_err() else {
            panic!("expected a scoped result diagnostic: {source}");
        };
        let [diagnostic] = error.diagnostics.as_slice() else {
            panic!("expected one scoped result diagnostic: {error}");
        };
        assert_eq!(diagnostic.code, "EIDL062", "{error}");
        assert_eq!(diagnostic.labels[0].span.path(), "proof/borrows.ncidl");
        assert_eq!(diagnostic.labels[0].span.start().line, 4);
        assert!(
            error
                .to_string()
                .contains("IUnused::get result: #[scoped] requires an enum with a borrowed interface case"),
            "{error}"
        );
    }
}

/// Dependent shapes come through open admission and get checked after substitution.
#[test]
fn scoped_templates_defer_bound_parameters_and_interface_targets() {
    for result in ["T", "ComOption<T>", "ComOption<&T>", "neocogi::lang::ComOption<&T>", "ComResult<&mut T, u32>"] {
        let source = format!("interface IVisitor<T> {{ #[scoped] fn get(&self) -> {result}; }}");
        let graph = resolve(&source).unwrap();
        let template = &graph.module("proof.borrows").unwrap().templates()[0];
        let DeclarationKind::Interface(template) = &template.kind else {
            unreachable!()
        };
        assert!(template.methods[0].is_scoped());
        assert_eq!(template.methods[0].return_passing(), None);
    }
    for (result, argument, mutable) in [
        ("ComOption<T>", "&IItem", false),
        ("ComOption<T>", "&mut IItem", true),
        ("ComOption<&T>", "IItem", false),
    ] {
        let source = format!(
            "interface IItem {{}} interface IVisitor<T> {{ #[scoped] fn get(&self) -> {result}; }}
             struct Use {{ visitor: ComArc<IVisitor<{argument}>> }}"
        );
        let graph = resolve(&source).unwrap();
        let declaration = graph
            .module("proof.borrows")
            .unwrap()
            .declarations()
            .iter()
            .find(|item| matches!(item.kind, DeclarationKind::Interface(_)) && item.specialization.is_some())
            .unwrap();
        assert_eq!(
            methods(&graph, &declaration.name)[0].return_passing(),
            Some(ReturnPassing::TaggedBorrow { mutable, scoped: true })
        );
    }
    let scalar = "interface IVisitor<T> { #[scoped] fn get(&self) -> ComOption<T>; } struct Use { visitor: ComArc<IVisitor<u32>> }";
    assert!(resolve(scalar).unwrap_err().to_string().contains("EIDL062"));
    let shape = "struct Value { data: u32 } interface IVisitor<T> { #[scoped] fn get(&self) -> ComOption<&Value>; }";
    resolve(shape).unwrap();
    let closed = format!("{shape} struct Use {{ visitor: ComArc<IVisitor<u32>> }}");
    assert!(resolve(&closed).unwrap_err().to_string().contains("EIDL060"));
}

/// A position closes to one passing rule. Storage continues to use ordinary enums.
#[test]
fn standard_optional_root_uses_directional_passing() {
    let graph = resolve(
        "interface ISource {
            fn receive(&self, read: &INcString, write: &mut ISource, optional: ComOption<&INcString>,
                       edit: ComOption<&mut ISource>, text: &str);
            fn echo(&self, value: ComOption<u32>) -> ComOption<u32>;
            fn child(&self) -> ComOption<ComArc<INcString>>;
            fn borrow(&self) -> neocogi::lang::ComOption<&INcString>;
            fn required(&self) -> &INcString;
            fn required_edit(&mut self) -> &mut ISource;
            fn optional_edit(&mut self) -> ComOption<&mut ISource>;
            #[scoped] fn visit(&self) -> ComOption<&INcString>;
            #[scoped] fn visit_edit(&self) -> ComOption<&mut ISource>;
            fn cursor(&mut self) -> ComOption<()>;
        }
        struct Stored { owner: ComOption<ComArc<INcString>> }",
    )
    .unwrap();
    let [
        receive,
        echo,
        child,
        borrowed,
        required,
        required_edit,
        optional_edit,
        visit,
        visit_edit,
        cursor,
    ] = methods(&graph, "ISource")
    else {
        panic!("method count")
    };
    assert_eq!(
        receive.parameters.iter().map(|parameter| parameter.passing().unwrap()).collect::<Vec<_>>(),
        [
            ParameterPassing::SharedBorrow,
            ParameterPassing::MutableBorrow,
            ParameterPassing::TaggedBorrow,
            ParameterPassing::TaggedBorrow,
            ParameterPassing::BorrowedText,
        ]
    );
    assert!(matches!(receive.parameters[2].payload(), IdlType::Named(_)));
    assert_eq!(receive.return_passing().unwrap(), ReturnPassing::Unit);
    assert_eq!(echo.parameters[0].passing().unwrap(), ParameterPassing::Copied);
    assert_eq!(echo.return_passing().unwrap(), ReturnPassing::Copied);
    assert_eq!(child.return_passing().unwrap(), ReturnPassing::TaggedSharedOwner);
    assert_eq!(
        borrowed.return_passing().unwrap(),
        ReturnPassing::TaggedBorrow { mutable: false, scoped: false }
    );
    assert_eq!(required.return_passing().unwrap(), ReturnPassing::BorrowedResult { mutable: false });
    assert_eq!(required_edit.return_passing().unwrap(), ReturnPassing::BorrowedResult { mutable: true });
    assert_eq!(
        optional_edit.return_passing().unwrap(),
        ReturnPassing::TaggedBorrow { mutable: true, scoped: false }
    );
    assert_eq!(visit.return_passing().unwrap(), ReturnPassing::TaggedBorrow { mutable: false, scoped: true });
    assert_eq!(
        visit_edit.return_passing().unwrap(),
        ReturnPassing::TaggedBorrow { mutable: true, scoped: true }
    );
    assert_eq!(cursor.return_passing().unwrap(), ReturnPassing::Copied);
    assert_eq!(
        graph
            .module("proof.borrows")
            .unwrap()
            .declarations()
            .iter()
            .filter(|declaration| declaration.specialization.is_some())
            .count(),
        5,
        "scalars, unit, borrow types and shared owners all use enum specialization"
    );
}

/// Following the standard spelling remains a lexical decision, including in templates.
#[test]
fn optional_slot_resolution_preserves_shadowing_and_closes_after_substitution() {
    let graph = resolve(
        "enum ComOption<T> { Empty, Item(T) }
        interface ILookup<T> { fn get(&self) -> neocogi::lang::ComOption<T>; }
        interface IGeneric<T> { fn get(&self) -> T; }
        interface IBuffer<T> { fn fill(&self, output: &mut T); }
        interface ILocal { fn get(&self) -> ComOption<u32>; }
        struct Paths {
            child: ComArc<ILookup<ComArc<INcString>>>,
            borrow: ComArc<ILookup<&INcString>>,
            scalar: ComArc<ILookup<u32>>,
            whole: ComArc<IGeneric<neocogi::lang::ComOption<ComArc<INcString>>>>,
            buffers: ComArc<IBuffer<[u8]>>,
        }",
    )
    .unwrap();
    assert_eq!(methods(&graph, "ILocal")[0].return_passing().unwrap(), ReturnPassing::Copied);
    let actual = graph.module("proof.borrows").unwrap().declarations().iter().filter_map(|declaration| {
        let DeclarationKind::Interface(interface) = &declaration.kind else {
            return None;
        };
        let specialization = declaration.specialization.as_ref()?;
        Some((specialization.template.segments[0].as_str(), &interface.methods[0]))
    });
    let mut lookup = actual
        .clone()
        .filter(|(template, _)| *template == "ILookup")
        .map(|(_, method)| method.return_passing().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(lookup.len(), 3);
    for expected in [
        ReturnPassing::TaggedSharedOwner,
        ReturnPassing::TaggedBorrow { mutable: false, scoped: false },
        ReturnPassing::Copied,
    ] {
        let index = lookup.iter().position(|passing| *passing == expected).unwrap();
        lookup.swap_remove(index);
    }
    assert_eq!(
        actual
            .clone()
            .find(|(template, _)| *template == "IGeneric")
            .unwrap()
            .1
            .return_passing()
            .unwrap(),
        ReturnPassing::TaggedSharedOwner
    );
    assert_eq!(
        actual.clone().find(|(template, _)| *template == "IBuffer").unwrap().1.parameters[0]
            .passing()
            .unwrap(),
        ParameterPassing::OutputBuffer
    );
}

/// Plain methods with writable buffers reserve their storage before dispatch.
#[test]
fn writable_output_methods_support_plain_success_types() {
    for returns in ["", " -> ()", " -> u32", " -> ComOption<ComArc<INcString>>"] {
        for source in [
            format!("interface IBuffer {{ fn fill(&self, output: &mut [bool]){returns}; }}"),
            format!("interface IBuffer<T> {{ fn fill(&self, output: &mut T){returns}; }} interface IUse: IBuffer<[bool]> {{}}"),
        ] {
            resolve(&source).unwrap();
        }
    }
}

#[test]
fn imported_writable_buffer_admission_identifies_the_template_and_request() {
    let template_path = Path::new("implementation/buffers.ncidl");
    let request_path = Path::new("consumer/call.ncidl");
    let request = "extern implementation.buffers;\nuse implementation.buffers::IBuffer;\ninterface ICall: IBuffer<[bool]> {}";
    let declared = "interface IBuffer<T> {\n    fn fill(&self, output: &mut T) -> &INcString;\n}";
    let template = parse_module(template_path, declared).unwrap();
    resolve_modules(vec![template.clone()]).unwrap();
    let error = resolve_modules(vec![template, parse_module(request_path, request).unwrap()]).unwrap_err();
    let ModuleGraphError::Resolution(error) = error else { panic!("{error}") };
    let [diagnostic] = error.diagnostics.as_slice() else { panic!("{error}") };
    assert_eq!(diagnostic.code, "EIDL062");
    let [cause, instantiation] = diagnostic.labels.as_slice() else {
        panic!("{error}")
    };
    for (label, path, line, source) in [(cause, template_path, 2, declared), (instantiation, request_path, 3, request)] {
        assert_eq!(label.span.path(), path.to_str().unwrap());
        assert_eq!(label.span.start().line, line);
        assert_eq!(label.source().unwrap().text(), source);
    }

    let accepted = declared.replace(" -> &INcString", "");
    let graph = resolve_modules(vec![
        parse_module(template_path, &accepted).unwrap(),
        parse_module(request_path, request).unwrap(),
    ])
    .unwrap();
    let instance = graph
        .module("consumer.call")
        .unwrap()
        .declarations()
        .iter()
        .find(|declaration| declaration.specialization.is_some())
        .unwrap();
    let DeclarationKind::Interface(interface) = &instance.kind else {
        panic!("expected an interface")
    };
    assert_eq!(interface.methods[0].parameters[0].passing(), Some(ParameterPassing::OutputBuffer));
}

/// A cached result projection grants no permission to use that type as
/// storage, even when the value template never materializes its parameter.
#[test]
fn whole_result_projection_does_not_license_value_uses() {
    let result = "ComResult<ComOption<&IItem>, Status>";
    let source = format!("interface IClosed: ISource<{result}> {{}}");
    for invalid in [
        format!("struct Invalid {{ field: {result} }}"),
        format!("struct Invalid {{ field: Phantom<{result}> }}"),
        format!("enum Invalid {{ Wrapped({result}) }}"),
        format!("interface IUnused<T> {{}} interface Invalid: IUnused<{result}> {{}}"),
        format!("interface IUnused<T> {{}} interface Invalid: IUnused<Vec<{result}>> {{}}"),
        format!("interface IExtra<V, T> {{ fn get(&self) -> V; }} interface Invalid: IExtra<{result}, {result}> {{}}"),
    ] {
        for (uses, line) in [(format!("{source}\n{invalid}"), 5), (format!("{invalid}\n{source}"), 4)] {
            let text = format!("interface IItem {{}}\ninterface ISource<T> {{ fn get(&self) -> T; }}\nstruct Phantom<T> {{ n: u32 }}\n{uses}");
            let Err(ModuleGraphError::Resolution(error)) = resolve(&text) else {
                panic!("{text}")
            };
            assert!(!error.diagnostics.is_empty());
            for diagnostic in &error.diagnostics {
                assert_eq!(diagnostic.code, "EIDL060", "{text}: {error}");
                assert_eq!(diagnostic.labels[0].span.start().line, line, "{text}: {error}");
                assert!(diagnostic.message.contains("requires an owned field"), "{text}: {error}");
            }
        }
    }
    for misuse in [
        "fn take(&self, value: T);",
        "fn take(&self, value: &T);",
        "fn wrapped(&self) -> ComOption<T>;",
        "fn twice(&self) -> ComResult<T, Status>;",
    ] {
        let text = format!("interface IItem {{}} interface ISource<T> {{ fn get(&self) -> T; {misuse} }} {source}");
        assert!(resolve(&text).is_err(), "{text}");
    }
}

/// A generic value specialization follows the same field ownership checks
/// whether the enum comes from the prelude or the application.
#[test]
fn wrapped_generic_borrows_require_owned_value_fields() {
    for (import, argument) in [
        ("use neocogi.lang::ComOption;", "Phantom<ComOption<&IBorrow>>"),
        ("use neocogi.lang::ComOption;", "Phantom<ComOption<&mut IBorrow>>"),
        ("", "Phantom<Vec<neocogi::lang::ComOption<&IBorrow>>>"),
        ("", "Phantom<ComOption<&str>>"),
        ("", "Phantom<ComOption<&mut str>>"),
        ("enum ComOption<T> { Empty, Some(T) }", "Phantom<ComOption<&IBorrow>>"),
    ] {
        let source = format!(
            "{import}\ninterface IBorrow {{}}\ninterface ILookup<T> {{ fn get(&self) -> T; }}
             struct Phantom<T> {{ n: u32 }}\nstruct Use {{ value: {argument} }}"
        );
        let ModuleGraphError::Resolution(error) = resolve(&source).unwrap_err() else {
            panic!("expected an ownership diagnostic: {source}");
        };
        let diagnostic = error
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.message.contains("requires an owned field"))
            .unwrap_or_else(|| panic!("{source}: {error}"));
        assert_eq!(diagnostic.labels[0].span.path(), "proof/borrows.ncidl");
        assert_eq!(diagnostic.labels[0].span.start().line, 5);
        assert!(!diagnostic.message.contains("ComOptionInstance"), "{diagnostic:?}");
    }
    for callable_phantom in [
        "interface IBorrow {} struct Phantom<T> { n: u32 }
         interface IUse { fn inspect(&self, value: Phantom<ComOption<&IBorrow>>); }",
        "interface IBorrow {} enum Borrow<T> { Present(&IBorrow) }
         interface IUse { fn get(&self) -> Borrow<ComOption<&IBorrow>>; }",
        "interface IBorrow {} enum Borrow<T> { Present(&IBorrow) }
         interface IUse { fn get(&self) -> Borrow<&IBorrow>; }",
    ] {
        assert!(
            resolve(callable_phantom)
                .unwrap_err()
                .to_string()
                .contains("requires an owned field type argument")
        );
    }
    let boxed = "interface IBorrow {} struct Phantom<T> { n: u32 }
        struct Use { field: Phantom<ComOption<ComBox<IBorrow>>> }";
    assert!(resolve(boxed).is_ok());
}

/// An invalid owning result contributes one shared-enum diagnostic and
/// does not suppress independent errors in other methods.
#[test]
fn tagged_owner_field_errors_do_not_hide_other_invalid_methods() {
    let source = "interface IItem {} enum Mixed { Owner(ComArc<IItem>), Text(String) }
        interface IService { fn get(&self) -> Mixed; fn again(&self) -> Mixed; fn other(&self) -> String; }";
    let ModuleGraphError::Resolution(error) = resolve(source).unwrap_err() else {
        panic!("expected slot errors")
    };
    assert_eq!(error.diagnostics.len(), 2, "{error}");
    assert!(error.to_string().contains("has no copied ABI lowering"), "{error}");
    assert!(error.to_string().contains("return ComArc<INcString>"), "{error}");
}

/// Rejected library cases keep the caller's request and template field.
#[test]
fn invalid_tagged_enum_case_preserves_specialization_provenance() {
    for payload in ["&IItem", "ComArc<IItem>"] {
        let source = format!(
            "interface IItem {{}}
interface IService {{ fn read(&self) -> ComResult<{payload}, String>; }}"
        );
        let ModuleGraphError::Resolution(error) = resolve(&source).unwrap_err() else {
            panic!("invalid enum case")
        };
        let [diagnostic] = error.diagnostics.as_slice() else { panic!("{error}") };
        assert!(
            diagnostic.message.contains("ComResult<") && diagnostic.message.contains("has no copied ABI lowering"),
            "{error}"
        );
        assert!(!diagnostic.message.contains("ComResultInstance"), "{error}");
        assert_eq!(diagnostic.labels[0].span.path(), "proof/borrows.ncidl");
        assert_eq!(diagnostic.labels[0].span.start().line, 2);
        assert_eq!(diagnostic.labels[1].span.path(), "neocogi/lang.ncidl");
    }
}

/// Imported templates still resolve the bundled option after transitive substitution.
#[test]
fn transitive_specialization_keeps_optional_borrow_slots() {
    let leaf = parse_module(
        Path::new("proof/leaf.ncidl"),
        "use neocogi.lang::ComOption;
        interface ILookup<T> {
            fn read(&mut self, value: ComOption<T>) -> ComOption<T>;
        }",
    )
    .unwrap();
    let bridge = parse_module(
        Path::new("proof/bridge.ncidl"),
        "extern proof.leaf; use proof.leaf::ILookup; interface IWrapped<T>: ILookup<T> {}",
    )
    .unwrap();
    let consumer = parse_module(
        Path::new("proof/borrows.ncidl"),
        "extern proof.bridge; use proof.bridge::IWrapped; struct Root { lookup: ComArc<IWrapped<&mut INcString>> }",
    )
    .unwrap();
    let graph = resolve_modules(vec![leaf, bridge, consumer]).unwrap();
    let instance = graph
        .module("proof.borrows")
        .unwrap()
        .declarations()
        .iter()
        .find(|decl| decl.specialization.as_ref().is_some_and(|origin| origin.template.segments == ["ILookup"]))
        .unwrap();
    let method = &methods(&graph, &instance.name)[0];
    assert_eq!(method.parameters[0].passing().unwrap(), ParameterPassing::TaggedBorrow);
    assert_eq!(method.return_passing().unwrap(), ReturnPassing::TaggedBorrow { mutable: true, scoped: false });
}

/// Every inherited guarantee survives and each mode has a distinct native digest.
#[test]
fn threading_modes_form_a_two_guarantee_lattice() {
    let modes = [
        "!builtins::Send + !builtins::Sync",
        "builtins::Send + !builtins::Sync",
        "!builtins::Send + builtins::Sync",
        "builtins::Send + builtins::Sync",
    ];
    // Captured from the pre-migration compiler for `proof.borrows.IBorrow`.
    let signatures = [
        "9e2653cd481801e2c0ce9d69f04b79642644edf3bbddea7ddd77c831ffd7f564",
        "86054067420ecc8d83d21c547fbc33c424d7a02f17c680637a3318fe3e7b3542",
        "f12e485c338143730ce226a3e5fe20c41b76321129c8b53efc5a8850bf9c8594",
        "282649f266a15c0afde08eb6f6300ffb9927281234fe63851f5638416d201e63",
    ];
    for ((bounds, digest), admitted_bases) in modes.into_iter().zip(signatures).zip([
        [true, false, false, false],
        [true, true, false, false],
        [true, false, true, false],
        [true, true, true, true],
    ]) {
        let source = format!("interface IBorrow: {bounds} {{}}");
        let graph = resolve(&source).unwrap();
        let identity = graph.module("proof.borrows").unwrap().declaration("IBorrow").unwrap();
        assert_eq!(identity.id.to_string(), "87cc3a06-8226-52f5-8e26-3790e4816afb");
        let actual = identity.abi_signature.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
        assert_eq!(actual, digest);
        for (base, allowed) in modes.into_iter().zip(admitted_bases) {
            for bases in ["IBase", "IFirst + IBase"] {
                let source = format!("interface IFirst {{}} interface IBase: {base} {{}} interface IBorrow: {bounds} + {bases} {{}}");
                let result = resolve(&source);
                if allowed {
                    result.unwrap();
                } else {
                    assert!(result.unwrap_err().to_string().contains("EIDL052"), "{source}");
                }
            }
        }
    }
}

/// Imported generic bases retain their permissions after concrete substitution.
#[test]
fn specialized_base_checks_threading_and_hashes_normalized_bounds() {
    let resolve_graph = |bounds: &str, base: &str| {
        let generic = format!("interface Forward<Send>: {bounds}Send {{}}");
        let consumer = format!(
            "extern proof.generic; use proof.generic::Forward; \
             interface Send{base} {{}} interface Closed: Forward<Send> + builtins::Sync {{}}"
        );
        resolve_modules(vec![
            parse_module(Path::new("proof/generic.ncidl"), &generic).unwrap(),
            parse_module(Path::new("proof/consumer.ncidl"), &consumer).unwrap(),
        ])
    };
    let shorthand = resolve_graph("builtins::Sync + ", ": builtins::Sync").unwrap();
    let explicit = resolve_graph("!builtins::Send + builtins::Sync + ", ": builtins::Sync").unwrap();
    for name in ["proof.generic", "proof.consumer"] {
        let shorthand = shorthand.module(name).unwrap();
        let explicit = explicit.module(name).unwrap();
        assert_eq!(shorthand.abi_fingerprint, explicit.abi_fingerprint);
        assert_eq!(shorthand.declaration_identities(), explicit.declaration_identities());
    }
    let error = resolve_graph("builtins::Sync + ", ": builtins::Send + builtins::Sync").unwrap_err();
    assert!(error.to_string().contains("EIDL052"), "{error}");
}

/// Direct and tagged slots include the exact imported interface permissions.
#[test]
fn direct_and_tagged_contracts_change_with_imported_threading() {
    let graph = |bounds: &str| {
        let borrow = format!("interface IBorrow{bounds} {{}}");
        let consumer = "extern proof.permissions; use proof.permissions::IBorrow;
            enum View { Missing, Borrowed(&IBorrow) }
            interface Direct { fn read(&self, value: &IBorrow); }
            interface Tagged { fn read(&self, value: View); }";
        resolve_modules(vec![
            parse_module(Path::new("proof/permissions.ncidl"), &borrow).unwrap(),
            parse_module(Path::new("proof/consumer.ncidl"), consumer).unwrap(),
        ])
        .unwrap()
    };
    let local = graph("");
    let sync = graph(": builtins::Sync");
    for (module, names) in [("proof.permissions", &["IBorrow"][..]), ("proof.consumer", &["View", "Direct", "Tagged"][..])] {
        for name in names {
            let local = local.module(module).unwrap().declaration(name).unwrap();
            let sync = sync.module(module).unwrap().declaration(name).unwrap();
            assert_eq!(local.id, sync.id, "{name}");
            assert_ne!(local.abi_signature, sync.abi_signature, "{name}");
        }
    }
}

/// Reject unsupported return and input shapes before lowering.
#[test]
fn invalid_scoped_forms_reject_before_generation() {
    for source in [
        "interface IService { fn get(&self) -> ComOption<ComBox<INcString>>; }",
        "interface IService { fn get(&self) -> ComOption<ComWeak<INcString>>; }",
        "interface IService { fn get(&self) -> &mut INcString; }",
        "interface IService { fn get(&self) -> ComOption<&mut INcString>; }",
        "interface IService { #[scoped] fn get(&self) -> &INcString; }",
        "interface IService { #[scoped] fn get(&self) -> ComOption<u32>; }",
        "interface IService { #[scoped] fn get(&self) -> u32; }",
        "interface IService { fn get(&self, bytes: &mut [u8]) -> ComOption<&INcString>; }",
        "interface IService { #[scoped] fn get(&self, bytes: &mut [u8]) -> ComOption<&INcString>; }",
        "interface IService { fn accept(&self, child: &mut u32); }",
        "interface IService { fn accept(&self, child: &mut str); }",
        "interface IService { fn get(&self) -> ComOption<&str>; }",
        "struct Data { n: u32 } interface IService { fn accept(&self, child: ComOption<&Data>); }",
        "interface IService { fn accept(&self, child: ComArc<INcString>); }",
        "struct Store { value: ComOption<&INcString> }",
    ] {
        let error = resolve(source).expect_err(source).to_string();
        assert!(!error.contains("EIDL099"), "{source}: {error}");
    }
}

/// An inactive case cannot grant authority or make unsupported storage valid.
#[test]
fn interface_borrow_cases_follow_their_declared_positions() {
    let declarations = "interface IRead {} interface IEdit {}
        enum View { Read(&IRead), Edit(&mut IEdit), Count(u32) }
        enum WithOwner { View(&IRead), Own(ComArc<IRead>) }";
    let valid = format!(
        "{declarations}
        interface IService {{
            fn read(&self, item: View);
            fn result(&mut self) -> View;
            fn result_or_owner(&self) -> WithOwner;
            #[scoped] fn visit(&self) -> View;
        }}"
    );
    resolve(&valid).unwrap();
    for invalid in [
        "enum Borrow<T> { View(&str) }",
        "enum Borrow<T> { View(&[T]) }",
        "struct Data { n: u32 } enum Borrow<T> { View(&mut Data) }",
        "enum Borrow { Read(&IRead, u32) }",
        "enum Borrow { Read { item: &IRead } }",
        "interface IService { fn result(&self) -> View; }",
        "interface IService { fn input(&self, input: WithOwner); }",
        "interface IService { #[scoped] fn visit(&self) -> WithOwner; }",
        "interface IService { fn input(&self, input: &View); }",
        "interface IService { fn input(&self, input: &[View]); }",
        "struct Data { nested: ComResult<View, u32> }",
    ] {
        let source = format!(
            "{declarations}
{invalid}"
        );
        assert!(resolve(&source).is_err(), "{source}");
    }
}

/// The marker helper and an ordinary inherited method occupy distinct Rust namespaces.
#[test]
fn scoped_getter_coexists_with_inherited_with_prefix_method() {
    let graph = resolve(
        "interface IBase { fn with_caption(&self) -> u32; }
         interface IDerived: IBase { #[scoped] fn caption(&self) -> ComOption<&INcString>; }",
    )
    .unwrap();
    assert_eq!(
        methods(&graph, "IDerived")[0].return_passing().unwrap(),
        ReturnPassing::TaggedBorrow { mutable: false, scoped: true }
    );
}

/// C signature encodes argument and output types and their native passing.
#[test]
fn native_identity_distinguishes_slots_and_enum_data() {
    let identities = |method: &str| {
        let graph = resolve(&format!("enum ComResult<T, E> {{ Ok(T), Err(E) }} interface IService {{ {method} }}")).unwrap();
        let declaration = graph.module("proof.borrows").unwrap().declaration("IService").unwrap();
        (declaration.id, declaration.abi_signature, declaration.rust_binding)
    };
    let omitted = identities("fn get(&self);");
    let explicit_unit = identities("fn get(&self) -> ();");
    assert_eq!(omitted, explicit_unit);
    assert_eq!(
        identities("fn get(&self) -> ComOption<ComArc<INcString>>;"),
        identities("fn get(&self) -> neocogi::lang::ComOption<ComArc<INcString>>;")
    );
    assert_ne!(identities("fn get(&self) -> u32;").1, identities("fn get(&self) -> ComResult<u32, Status>;").1);
    let differing = [
        identities("fn get(&self, value: ComBox<INcString>);"),
        identities("fn get(&self, value: &INcString);"),
        identities("fn get(&self, value: &ComArc<INcString>);"),
        identities("fn get(&self, value: &ComWeak<INcString>);"),
        identities("fn get(&self, value: &ComBox<INcString>);"),
        identities("fn get(&self, value: &mut INcString);"),
        identities("fn get(&self, value: ComOption<&INcString>);"),
        identities("fn get(&self, value: ComOption<&mut INcString>);"),
        identities("fn get(&self) -> ComArc<INcString>;"),
        identities("fn get(&self) -> ComOption<ComArc<INcString>>;"),
        identities("fn get(&self) -> ComOption<&INcString>;"),
        identities("fn get(&self) -> &INcString;"),
        identities("fn get(&mut self) -> &mut INcString;"),
        identities("fn get(&mut self) -> ComOption<&mut INcString>;"),
        identities("#[scoped] fn get(&self) -> ComOption<&INcString>;"),
        identities("#[scoped] fn get(&self) -> ComOption<&mut INcString>;"),
    ];
    for first in 0..differing.len() {
        for second in first + 1..differing.len() {
            assert_ne!(differing[first].1, differing[second].1);
        }
    }
}

/// Detect allocations implied by the closed element before generating a
/// plain slot. A status result can report failure on either side of dispatch.
#[test]
fn converted_readable_slices_require_a_recoverable_method_after_substitution() {
    let types = "enum Mode: u8 { Off = 0, On = 1 } bitenum Flags: u8 { ONE = 1 } struct Data { modes: [Mode; 2] }";
    for element in ["()", "ComOption<()>", "Mode", "Flags", "Data", "[Data; 2]"] {
        for contract in [
            format!("interface I {{ fn read(&self, items: &[{element}]); }}"),
            format!("interface IRead<T> {{ fn read(&self, items: &[T]); }} interface I: IRead<{element}> {{}}"),
        ] {
            let source = format!("{types} {contract}");
            let Err(ModuleGraphError::Resolution(error)) = resolve(&source) else {
                panic!("{source}")
            };
            assert!(error.diagnostics.iter().any(|d| d.code == "EIDL102"), "{error}");
            assert!(error.to_string().contains("ComResult"), "{error}");
            resolve(&source.replace("]);", "]) -> ComResult<(), Status>;")).unwrap();
        }
    }
    resolve("struct Data { ok: bool } interface I { fn read(&self, bits: &[bool], records: &[Data]); }").unwrap();
}
