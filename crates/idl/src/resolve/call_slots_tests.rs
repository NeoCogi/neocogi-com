//! Bound method shape, source projection, and canonical native identity.
use std::path::Path;

use super::*;
use crate::{IdlType, parse_module, resolve_modules};

/// Resolves all variants under the same nominal module identity.
fn resolve(source: &str) -> Result<ResolvedModules, ModuleGraphError> {
    let module = parse_module(Path::new("proof/loans.ncidl"), source).unwrap();
    resolve_modules(vec![module])
}

/// Gets the actual methods of the named closed declaration.
fn methods<'a>(graph: &'a ResolvedModules, name: &str) -> &'a [Method] {
    let DeclarationKind::Interface(interface) = &graph.module("proof.loans").unwrap().source.declaration(name).unwrap().kind else {
        panic!("interface");
    };
    &interface.methods
}

/// A scoped callback requires the bundled option of a possible borrowed interface.
#[test]
fn unused_scoped_templates_reject_impossible_result_shapes() {
    for (prefix, result) in [
        ("", "u32"),
        ("", "Result<u32>"),
        ("", "&IItem"),
        ("", "Option<u32>"),
        ("", "Option<&[T]>"),
        ("enum Option<U> { Missing, Present(U) }", "Option<&T>"),
    ] {
        let source = format!("{prefix}\ninterface IItem {{}}\ninterface IUnused<T> {{\n    #[scoped] fn get(&self) -> {result};\n}}");
        let ModuleGraphError::Resolution(error) = resolve(&source).unwrap_err() else {
            panic!("expected a scoped result diagnostic: {source}");
        };
        let [diagnostic] = error.diagnostics.as_slice() else {
            panic!("expected one scoped result diagnostic: {error}");
        };
        assert_eq!(diagnostic.code, "EIDL062", "{error}");
        assert_eq!(diagnostic.labels[0].span.path(), "proof/loans.ncidl");
        assert_eq!(diagnostic.labels[0].span.start().line, 4);
        assert!(error.to_string().contains("IUnused::get result: #[scoped] requires Option<&I>"), "{error}");
    }
}

/// Dependent shapes come through open admission and get checked after substitution.
#[test]
fn scoped_templates_defer_bound_parameters_and_interface_targets() {
    for result in ["T", "Option<T>", "Option<&T>", "neocogi::lang::Option<&T>"] {
        let source = format!("interface IVisitor<T> {{ #[scoped] fn get(&self) -> {result}; }}");
        let graph = resolve(&source).unwrap();
        let template = &graph.module("proof.loans").unwrap().source.templates()[0];
        let DeclarationKind::Interface(template) = &template.kind else {
            unreachable!()
        };
        assert!(template.methods[0].is_scoped());
        assert_eq!(template.methods[0].return_passing(), None);
    }
    for (result, argument, mutable) in [
        ("Option<T>", "&IItem", false),
        ("Result<Option<T>>", "&mut IItem", true),
        ("Option<&T>", "IItem", false),
    ] {
        let source = format!(
            "interface IItem {{}} interface IVisitor<T> {{ #[scoped] fn get(&self) -> {result}; }}
             struct Use {{ visitor: ComArc<IVisitor<{argument}>> }}"
        );
        let graph = resolve(&source).unwrap();
        let declaration = graph
            .module("proof.loans")
            .unwrap()
            .source
            .declarations()
            .iter()
            .find(|item| item.specialization.is_some())
            .unwrap();
        assert_eq!(
            methods(&graph, &declaration.name)[0].return_passing(),
            Some(ReturnPassing::ScopedBorrow { mutable })
        );
    }
    let scalar = "interface IVisitor<T> { #[scoped] fn get(&self) -> Option<T>; } struct Use { visitor: ComArc<IVisitor<u32>> }";
    assert!(resolve(scalar).unwrap_err().to_string().contains("EIDL062"));
    let shape = "struct Value { data: u32 } interface IVisitor<T> { #[scoped] fn get(&self) -> Option<&Value>; }";
    resolve(shape).unwrap();
    let closed = format!("{shape} struct Use {{ visitor: ComArc<IVisitor<u32>> }}");
    assert!(resolve(&closed).unwrap_err().to_string().contains("EIDL060"));
}

/// A position closes to one passing rule. Storage continues to use ordinary enums.
#[test]
fn standard_optional_root_uses_directional_passing() {
    let graph = resolve(
        "interface ISource {
            fn receive(&self, read: &INcString, write: &mut ISource, optional: Option<&INcString>,
                       edit: Option<&mut ISource>, text: &str);
            fn echo(&self, value: Option<u32>) -> Result<Option<u32>>;
            fn child(&self) -> Option<ComArc<INcString>>;
            fn loan(&self) -> Result<neocogi::lang::Option<&INcString>>;
            fn required(&self) -> &INcString;
            fn required_edit(&mut self) -> &mut ISource;
            fn optional_edit(&mut self) -> Option<&mut ISource>;
            #[scoped] fn visit(&self) -> Option<&INcString>;
            #[scoped] fn visit_edit(&self) -> Result<Option<&mut ISource>>;
            fn cursor(&mut self) -> Option<()>;
        }
        struct Stored { owner: Option<ComArc<INcString>> }",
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
            ParameterPassing::SharedBorrow { optional: false },
            ParameterPassing::MutableBorrow { optional: false },
            ParameterPassing::SharedBorrow { optional: true },
            ParameterPassing::MutableBorrow { optional: true },
            ParameterPassing::BorrowedText,
        ]
    );
    assert!(matches!(receive.parameters[2].payload(), IdlType::Named(_)));
    assert_eq!(
        (receive.return_passing().unwrap(), receive.return_projection),
        (ReturnPassing::Unit, ReturnProjection::Direct)
    );
    assert_eq!(echo.parameters[0].passing().unwrap(), ParameterPassing::Copied);
    assert_eq!(echo.return_passing().unwrap(), ReturnPassing::Copied);
    assert_eq!(
        (child.return_passing().unwrap(), child.return_projection),
        (ReturnPassing::SharedOwner { optional: true }, ReturnProjection::Direct)
    );
    assert_eq!(
        (borrowed.return_passing().unwrap(), borrowed.return_projection),
        (ReturnPassing::BorrowedResult { mutable: false, optional: true }, ReturnProjection::Fallible)
    );
    assert_eq!(
        required.return_passing().unwrap(),
        ReturnPassing::BorrowedResult { mutable: false, optional: false }
    );
    assert_eq!(
        required_edit.return_passing().unwrap(),
        ReturnPassing::BorrowedResult { mutable: true, optional: false }
    );
    assert_eq!(
        optional_edit.return_passing().unwrap(),
        ReturnPassing::BorrowedResult { mutable: true, optional: true }
    );
    assert_eq!(visit.return_passing().unwrap(), ReturnPassing::ScopedBorrow { mutable: false });
    assert_eq!(visit_edit.return_passing().unwrap(), ReturnPassing::ScopedBorrow { mutable: true });
    assert_eq!(
        (cursor.return_passing().unwrap(), cursor.return_projection),
        (ReturnPassing::Copied, ReturnProjection::Direct)
    );
    assert_eq!(
        graph
            .module("proof.loans")
            .unwrap()
            .source
            .declarations
            .iter()
            .filter(|declaration| declaration.specialization.is_some())
            .count(),
        3,
        "only ordinary scalar, unit and stored-owner Option values specialize"
    );
}

/// Following the standard spelling remains a lexical decision, including in templates.
#[test]
fn optional_slot_resolution_preserves_shadowing_and_closes_after_substitution() {
    let graph = resolve(
        "enum Option<T> { Empty, Item(T) }
        interface ILookup<T> { fn get(&self) -> Result<neocogi::lang::Option<T>>; }
        interface IGeneric<T> { fn get(&self) -> Result<T>; }
        interface IBuffer<T> { fn fill(&self, output: &mut T) -> Result<()>; }
        interface ILocal { fn get(&self) -> Result<Option<u32>>; }
        struct Paths {
            child: ComArc<ILookup<ComArc<INcString>>>,
            loan: ComArc<ILookup<&INcString>>,
            scalar: ComArc<ILookup<u32>>,
            whole: ComArc<IGeneric<neocogi::lang::Option<ComArc<INcString>>>>,
            buffers: ComArc<IBuffer<Slice<u8>>>,
        }",
    )
    .unwrap();
    assert_eq!(methods(&graph, "ILocal")[0].return_passing().unwrap(), ReturnPassing::Copied);
    let actual = graph.module("proof.loans").unwrap().source.declarations.iter().filter_map(|declaration| {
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
        ReturnPassing::SharedOwner { optional: true },
        ReturnPassing::BorrowedResult { mutable: false, optional: true },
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
        ReturnPassing::SharedOwner { optional: true }
    );
    assert_eq!(
        actual.clone().find(|(template, _)| *template == "IBuffer").unwrap().1.parameters[0]
            .passing()
            .unwrap(),
        ParameterPassing::OutputBuffer
    );
}

/// Writable outputs need a status channel on both sides after slice substitution.
#[test]
fn writable_output_methods_require_explicit_result() {
    for returns in ["", " -> ()", " -> u32", " -> Option<ComArc<INcString>>"] {
        for source in [
            format!("interface IBuffer {{\n    fn fill(&self, output: &mut [bool]){returns};\n}}"),
            format!("interface IBuffer<T> {{\n    fn fill(&self, output: &mut T){returns};\n}}\ninterface IUse: IBuffer<Slice<bool>> {{}}"),
        ] {
            let ModuleGraphError::Resolution(error) = resolve(&source).unwrap_err() else {
                panic!("expected an output result diagnostic: {source}");
            };
            let [diagnostic] = error.diagnostics.as_slice() else {
                panic!("expected exactly one output result diagnostic: {error}");
            };
            assert_eq!(diagnostic.code, "EIDL062", "{error}");
            assert_eq!(diagnostic.labels[0].span.path(), "proof/loans.ncidl");
            assert_eq!(diagnostic.labels[0].span.start().line, 2);
            assert!(error.to_string().contains("writable output buffers require an explicit Result"), "{error}");
        }
    }
}

#[test]
fn imported_writable_buffer_admission_identifies_the_template_and_request() {
    let template_path = Path::new("implementation/buffers.ncidl");
    let request_path = Path::new("consumer/call.ncidl");
    let request = "extern implementation.buffers;\nuse implementation.buffers::IBuffer;\ninterface ICall: IBuffer<Slice<bool>> {}";
    let declared = "interface IBuffer<T> {\n    fn fill(&self, output: &mut T);\n}";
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

    let accepted = declared.replace("&mut T);", "&mut T) -> Result<()>;");
    let graph = resolve_modules(vec![
        parse_module(template_path, &accepted).unwrap(),
        parse_module(request_path, request).unwrap(),
    ])
    .unwrap();
    let instance = graph
        .module("consumer.call")
        .unwrap()
        .source
        .declarations()
        .iter()
        .find(|declaration| declaration.specialization.is_some())
        .unwrap();
    let DeclarationKind::Interface(interface) = &instance.kind else {
        panic!("expected an interface")
    };
    assert_eq!(interface.methods[0].parameters[0].passing(), Some(ParameterPassing::OutputBuffer));
}

/// A retained generic argument cannot carry the bundled optional borrow wrapper.
#[test]
fn wrapped_generic_borrows_report_the_argument_using_bound_option_identity() {
    for (import, argument) in [
        ("", "ComArc<ILookup<Option<&INcString>>>"),
        ("use neocogi.lang::Option;", "Phantom<Option<&ILoan>>"),
        ("use neocogi.lang::Option;", "Phantom<Option<&mut ILoan>>"),
        ("", "Phantom<Vec<neocogi::lang::Option<&ILoan>>>"),
    ] {
        let source = format!(
            "{import}\ninterface ILoan {{}}\ninterface ILookup<T> {{ fn get(&self) -> Result<T>; }}
             struct Phantom<T> {{ n: u32 }}\nstruct Use {{ value: {argument} }}"
        );
        let ModuleGraphError::Resolution(error) = resolve(&source).unwrap_err() else {
            panic!("expected a resolution diagnostic: {source}");
        };
        let [diagnostic] = error.diagnostics.as_slice() else {
            panic!("expected one argument diagnostic: {error}");
        };
        assert_eq!(diagnostic.code, "EIDL102", "{error}");
        assert_eq!(diagnostic.labels[0].span.path(), "proof/loans.ncidl");
        assert_eq!(diagnostic.labels[0].span.start().line, 5);
        assert!(error.to_string().contains("specialize T with &I"), "{error}");
    }
    for argument in ["Option<&str>", "Option<&mut str>"] {
        let source = format!("interface ILoan {{}} struct Phantom<T> {{ n: u32 }} struct Use {{ field: Phantom<{argument}> }}");
        let error = resolve(&source).unwrap_err().to_string();
        assert!(!error.contains("EIDL102"), "{error}");
    }
    let boxed = "interface ILoan {} struct Phantom<T> { n: u32 }
        struct Use { field: Phantom<Option<ComBox<ILoan>>> }";
    assert!(resolve(boxed).is_ok());
    let shadowed = "interface ILoan {} enum Option<T> { Empty, Some(T) }
        struct Phantom<T> { n: u32 } struct Use { field: Phantom<Option<&ILoan>> }";
    assert!(!resolve(shadowed).unwrap_err().to_string().contains("EIDL102"));
}

/// Imported templates still resolve the bundled option after transitive substitution.
#[test]
fn transitive_specialization_keeps_optional_borrow_slots() {
    let leaf = parse_module(
        Path::new("proof/leaf.ncidl"),
        "use neocogi.lang::Option;
        interface ILookup<T> {
            fn read(&mut self, value: Option<T>) -> Result<Option<T>>;
        }",
    )
    .unwrap();
    let bridge = parse_module(
        Path::new("proof/bridge.ncidl"),
        "extern proof.leaf; use proof.leaf::ILookup; interface IWrapped<T>: ILookup<T> {}",
    )
    .unwrap();
    let consumer = parse_module(
        Path::new("proof/loans.ncidl"),
        "extern proof.bridge; use proof.bridge::IWrapped; struct Root { lookup: ComArc<IWrapped<&mut INcString>> }",
    )
    .unwrap();
    let graph = resolve_modules(vec![leaf, bridge, consumer]).unwrap();
    let instance = graph
        .module("proof.loans")
        .unwrap()
        .source
        .declarations()
        .iter()
        .find(|decl| decl.specialization.as_ref().is_some_and(|origin| origin.template.segments == ["ILookup"]))
        .unwrap();
    let method = &methods(&graph, &instance.name)[0];
    assert_eq!(method.parameters[0].passing().unwrap(), ParameterPassing::MutableBorrow { optional: true });
    assert_eq!(
        method.return_passing().unwrap(),
        ReturnPassing::BorrowedResult { mutable: true, optional: true }
    );
}

/// Every inherited guarantee survives and each mode has a distinct native digest.
#[test]
fn threading_modes_form_a_two_guarantee_lattice() {
    let mut signatures = std::collections::BTreeSet::new();
    let modes = ["local", "send", "sync", "shared"];
    for (name, admitted_bases) in modes.into_iter().zip([
        [true, false, false, false],
        [true, true, false, false],
        [true, false, true, false],
        [true, true, true, true],
    ]) {
        let source = format!("#[threading({name})] interface ILoan {{}}");
        let graph = resolve(&source).unwrap();
        let identity = graph.module("proof.loans").unwrap().declaration("ILoan").unwrap();
        assert!(signatures.insert(identity.abi_signature));
        for (base, allowed) in modes.into_iter().zip(admitted_bases) {
            for bases in ["IBase", "IFirst + IBase"] {
                let source = format!("interface IFirst {{}} #[threading({base})] interface IBase {{}} #[threading({name})] interface ILoan: {bases} {{}}");
                assert_eq!(resolve(&source).is_ok(), allowed, "{source}");
            }
        }
    }
}

/// Reject unsupported return and input shapes before lowering.
#[test]
fn invalid_direct_and_scoped_forms_reject_before_generation() {
    for source in [
        "interface IService { fn get(&self) -> ComArc<INcString>; }",
        "interface IService { fn get(&self) -> Result<Option<ComBox<INcString>>>; }",
        "interface IService { fn get(&self) -> Result<Option<ComWeak<INcString>>>; }",
        "interface IService { fn get(&self) -> &mut INcString; }",
        "interface IService { fn get(&self) -> Option<&mut INcString>; }",
        "interface IService { #[scoped] fn get(&self) -> &INcString; }",
        "interface IService { #[scoped] fn get(&self) -> Option<u32>; }",
        "interface IService { #[scoped] fn get(&self) -> u32; }",
        "interface IService { fn get(&self, bytes: &mut [u8]) -> Result<Option<&INcString>>; }",
        "interface IService { #[scoped] fn get(&self, bytes: &mut [u8]) -> Result<Option<&INcString>>; }",
        "interface IService { fn accept(&self, child: &mut u32); }",
        "interface IService { fn accept(&self, child: &mut str); }",
        "interface IService { fn get(&self) -> Option<&str>; }",
        "struct Data { n: u32 } interface IService { fn accept(&self, child: Option<&Data>); }",
        "interface IService { fn accept(&self, child: ComArc<INcString>); }",
        "enum Option<T> { Empty, Some(T) } interface IService { fn get(&self) -> Result<Option<&INcString>>; }",
        "struct Store { value: Option<&INcString> }",
    ] {
        let error = resolve(source).expect_err(source).to_string();
        assert!(!error.contains("EIDL099") && !error.contains("EIDL102"), "{source}: {error}");
    }
}

/// The marker helper and an ordinary inherited method occupy distinct Rust namespaces.
#[test]
fn scoped_getter_coexists_with_inherited_with_prefix_method() {
    let graph = resolve(
        "interface IBase { fn with_caption(&self) -> Result<u32>; }
         interface IDerived: IBase { #[scoped] fn caption(&self) -> Option<&INcString>; }",
    )
    .unwrap();
    assert_eq!(
        methods(&graph, "IDerived")[0].return_passing().unwrap(),
        ReturnPassing::ScopedBorrow { mutable: false }
    );
}

/// Only native slot differences enter the interface and specialization identities.
#[test]
fn native_identity_distinguishes_slots_but_ignores_rust_status_projection() {
    let identities = |method: &str| {
        let graph = resolve(&format!("interface IService {{ {method} }}")).unwrap();
        let declaration = graph.module("proof.loans").unwrap().declaration("IService").unwrap();
        (declaration.id, declaration.abi_signature, declaration.rust_binding)
    };
    let omitted = identities("fn get(&self);");
    let explicit_unit = identities("fn get(&self) -> ();");
    assert_eq!(omitted, explicit_unit);
    for (plain, checked) in [
        ("fn get(&self);", "fn get(&self) -> Result<()>;"),
        (
            "fn get(&self, value: ComBox<INcString>);",
            "fn get(&self, value: ComBox<INcString>) -> Result<()>;",
        ),
        (
            "fn get(&self) -> Option<ComArc<INcString>>;",
            "fn get(&self) -> Result<neocogi::lang::Option<ComArc<INcString>>>;",
        ),
        ("fn get(&self) -> Option<&INcString>;", "fn get(&self) -> Result<Option<&INcString>>;"),
        ("fn get(&self) -> u32;", "fn get(&self) -> Result<u32>;"),
        ("fn get(&mut self) -> &mut INcString;", "fn get(&mut self) -> Result<&mut INcString>;"),
        (
            "#[scoped] fn get(&self) -> Option<&INcString>;",
            "#[scoped] fn get(&self) -> Result<Option<&INcString>>;",
        ),
    ] {
        let plain = identities(plain);
        let checked = identities(checked);
        assert_eq!((plain.0, plain.1), (checked.0, checked.1));
        assert_ne!(plain.2, checked.2);
    }
    let differing = [
        identities("fn get(&self, value: ComBox<INcString>) -> Result<()>;"),
        identities("fn get(&self, value: &INcString) -> Result<()>;"),
        identities("fn get(&self, value: &mut INcString) -> Result<()>;"),
        identities("fn get(&self, value: Option<&INcString>) -> Result<()>;"),
        identities("fn get(&self, value: Option<&mut INcString>) -> Result<()>;"),
        identities("fn get(&self) -> Result<ComArc<INcString>>;"),
        identities("fn get(&self) -> Result<Option<ComArc<INcString>>>;"),
        identities("fn get(&self) -> Result<Option<&INcString>>;"),
        identities("fn get(&self) -> Result<&INcString>;"),
        identities("fn get(&mut self) -> Result<&mut INcString>;"),
        identities("fn get(&mut self) -> Result<Option<&mut INcString>>;"),
        identities("#[scoped] fn get(&self) -> Result<Option<&INcString>>;"),
        identities("#[scoped] fn get(&self) -> Result<Option<&mut INcString>>;"),
    ];
    for first in 0..differing.len() {
        for second in first + 1..differing.len() {
            assert_ne!(differing[first].1, differing[second].1);
        }
    }
    let direct = resolve("interface ILookup<T> { fn get(&self) -> Option<T>; } struct Use { item: ComArc<ILookup<ComArc<INcString>>> }").unwrap();
    let checked = resolve("interface ILookup<T> { fn get(&self) -> Result<Option<T>>; } struct Use { item: ComArc<ILookup<ComArc<INcString>>> }").unwrap();
    let closed = |graph: &ResolvedModules| {
        let module = graph.module("proof.loans").unwrap();
        let instance = module
            .source
            .declarations
            .iter()
            .find(|declaration| matches!(declaration.kind, DeclarationKind::Interface(_)))
            .unwrap();
        let declaration = module.declaration(&instance.name).unwrap();
        (declaration.id, declaration.abi_signature, declaration.rust_binding)
    };
    let direct = closed(&direct);
    let checked = closed(&checked);
    assert_eq!((direct.0, direct.1), (checked.0, checked.1));
    assert_ne!(direct.2, checked.2);
}
