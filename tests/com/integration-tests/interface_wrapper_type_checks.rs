//! Compile the actual generated facade under the active compiler, without snapshots.

use std::{collections::BTreeSet, fs, path::Path, process::Command};

/// Tests semantic rejection, so stable/MSRV diagnostic source snippets may differ.
#[test]
fn interface_wrappers_cannot_replace_pointer_pair() {
    let owner = Path::new(env!("CARGO_MANIFEST_DIR"));
    let facade = owner.join("../../crates/com");
    let compiler = owner.join("../../crates/idl");
    let schema = facade.join("../../schemas/nc/tests/weak_com.ncidl");
    let boxed_schema = facade.join("../../schemas/nc/tests/exclusive_com.ncidl");
    let project = tempfile::tempdir().unwrap();
    fs::create_dir(project.path().join("src")).unwrap();
    fs::write(project.path().join("Cargo.toml"), format!(
        "[package]\nname='interface-wrapper-type-checks'\nversion='0.0.0'\nedition='2024'\n[workspace]\n[dependencies]\nneocogi-com-sdk={{path={facade:?}}}\n[build-dependencies]\nneocogi-idl={{path={compiler:?}}}\n"
    )).unwrap();
    fs::write(
        project.path().join("build.rs"),
        format!(
            r#"
        fn main() {{
            let source=std::fs::read_to_string({schema:?}).unwrap();
            let module=neocogi_idl::parse_module(std::path::Path::new("nc/tests/weak_com.ncidl"), &source).unwrap();
            let graph=neocogi_idl::resolve_modules(vec![module]).unwrap();
            let rust=neocogi_idl::generate_rust(&graph,"nc.tests.weak_com").unwrap();
            let out=std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
            std::fs::write(out.join("bindings.rs"),rust).unwrap();
            let mut source=std::fs::read_to_string({boxed_schema:?}).unwrap();
            source.push_str("interface IReceiverLoan {{ fn pick(&self, other: &IValue) -> ComOption<&IValue>; fn local(&self, owned: ComBox<IValue>) -> ComOption<&IValue>; }}");
            let module=neocogi_idl::parse_module(std::path::Path::new("nc/tests/exclusive_com.ncidl"),&source).unwrap();
            let graph=neocogi_idl::resolve_modules(vec![module]).unwrap();
            let mut rust=neocogi_idl::generate_rust(&graph,"nc.tests.exclusive_com").unwrap();
            let resolved=graph.module("nc.tests.exclusive_com").unwrap();
            let neocogi_idl::DeclarationKind::Interface(contract)=&resolved.declaration_model("ISameAllocationBorrow").unwrap().kind else {{
                panic!("shared view interface expected");
            }};
            let neocogi_idl::IdlType::Named(view)=&contract.methods[0].output else {{
                panic!("closed shared view enum expected");
            }};
            let id=resolved.declaration(view.segments.last().unwrap()).unwrap().id;
            rust.push_str(&format!("type SharedViewWire = __nc_idl_type_definition_0_{{}}_wire;\n", id.to_string().replace('-', "")));
            std::fs::write(out.join("boxed.rs"),rust).unwrap();
        }}
    "#
        ),
    )
    .unwrap();
    let mut cargo = Command::new(env!("CARGO"));
    let version = cargo.arg("--version").output().unwrap();
    assert!(version.status.success());
    println!("active wrapper type-check compiler: {}", String::from_utf8_lossy(&version.stdout).trim());

    let check_with_args = |body: &str, args: &[&str]| {
        fs::write(
            project.path().join("src/lib.rs"),
            format!(
                r#"
            #![allow(dead_code)]
            use neocogi_com_sdk::{{ComArc, ComRef, ComMut, ComBox}};
            mod boxed {{ include!(concat!(env!("OUT_DIR"),"/boxed.rs")); }}
            mod abi {{
                include!(concat!(env!("OUT_DIR"),"/bindings.rs"));
                fn optional<T>(value: neocogi_com_sdk::ComOption<T>) -> Option<T> {{ value.into() }}
                {body}
            }}
        "#
            ),
        )
        .unwrap();
        Command::new(env!("CARGO"))
            .args(["check", "--offline", "--manifest-path"])
            .arg(project.path().join("Cargo.toml"))
            .args(args)
            .env(
                "CARGO_TARGET_DIR",
                std::env::var_os("CARGO_TARGET_DIR").unwrap_or_else(|| facade.join("../../target").into_os_string()),
            )
            .output()
            .unwrap()
    };
    let check = |body: &str| check_with_args(body, &[]);
    let positive = check(
        r#"
        fn calls(owner: &mut super::ComBox<IDerivedAbi>) {
            let _ = owner.value();
            let _ = owner.close();
            let mut borrow = owner.as_com_mut();
            let _ = borrow.as_com_ref().value();
            let _ = borrow.close();
        }
        fn joined(owner: &mut super::ComBox<super::boxed::IContainerAbi>) {
            let mut child=optional(owner.child_mut().unwrap()).unwrap();
            std::thread::scope(|scope| {
                let mut nested=child.as_com_mut();
                scope.spawn(move || nested.set(3)).join().unwrap().unwrap();
            });
            child.set(4).unwrap();
        }
        fn shared_callback_worker(
            implementation: &super::ComBox<super::boxed::IContainerAbi>,
            input: super::ComBox<super::boxed::IValueAbi>,
        ) {
            let _ = super::boxed::IContainerAbi::with_visit_input(implementation.as_com_ref(), input, |borrow| {
                std::thread::scope(|inner| inner.spawn(move || optional(borrow).unwrap().value()).join().unwrap())
            });
        }
        fn valid_swap(a: &mut super::ComArc<IDerivedAbi>, b: &mut super::ComArc<IDerivedAbi>) { std::mem::swap(a,b); }
        fn inherited_borrow_source(mut borrow: super::ComMut<'_, super::boxed::IDerivedExclusiveChildAbi>) {
            let read = optional(borrow.child_read().unwrap()).unwrap();
            let _ = read.value();
            let _ = borrow.reset();
            let _ = super::boxed::IExclusiveChildAbi::with_child_visit(borrow.as_com_mut(), |child| optional(child).unwrap().set(3));
            let _ = borrow.child_read();
        }
        fn shared<T: ?Sized+Send+Sync>() {}
        fn reference_proof() { shared::<ISharedWrapper>(); }
    "#,
    );
    assert!(positive.status.success(), "{}", String::from_utf8_lossy(&positive.stderr));
    let overridden = check(
        r#"
        use neocogi_com_sdk::{ComInterface, IUNKNOWN_INTERFACE_ID, IUnknownVTable, NcAbiDigest,
            NcAbiThreadingMode, NcGuid, NcInterfaceId, __NcSupportedBy};

        struct ManualInterface(core::convert::Infallible, core::marker::PhantomData<*mut ()>);
        unsafe impl<S: ?Sized> __NcSupportedBy<S> for ManualInterface {}
        unsafe impl ComInterface for ManualInterface {
            const INTERFACE_ID: NcInterfaceId = IUNKNOWN_INTERFACE_ID;
            type VTable = IUnknownVTable;
            const THREADING: NcAbiThreadingMode = NcAbiThreadingMode::LocalOnly;
            const IID: NcGuid = Self::INTERFACE_ID.iid;
            const ABI_SIGNATURE: NcAbiDigest = Self::INTERFACE_ID.abi_signature;
        }
    "#,
    );
    let error = String::from_utf8_lossy(&overridden.stderr);
    assert!(!overridden.status.success(), "{error}");
    for constant in ["IID", "ABI_SIGNATURE"] {
        assert!(error.contains(&format!("error[E0438]: const `{constant}` is not a member of trait `ComInterface`")), "{error}");
    }

    // Both calls release their reservation at return. Only the explicit reborrow preserves the named ComMut.
    let reborrow = r#"
        fn reuse(relay: super::ComRef<'_, super::boxed::IMutableRelayAbi>, mut input: super::ComMut<'_, super::boxed::IValueAbi>) {
            let _ = super::boxed::IMutableRelayAbi::with_relay_mut(relay, input.as_com_mut(), |view| optional(view).unwrap().value());
            let _ = input.value();
        }
    "#;
    let accepted = check(reborrow);
    assert!(accepted.status.success(), "{}", String::from_utf8_lossy(&accepted.stderr));
    let moved = check(&reborrow.replace("input.as_com_mut()", "input"));
    let error = String::from_utf8_lossy(&moved.stderr);
    assert!(
        !moved.status.success() && error.contains("error[E0382]") && error.contains("let _ = input.value();"),
        "{error}"
    );

    // A normal return from the implementation must yield the continuation's result.
    // No public status can substitute for R, and the FnOnce value moves on call.
    for (implementation, diagnostic) in [("neocogi_com_sdk::NC_OK", "E0308"), ("let _ = deliver(Ok(neocogi_com_sdk::ComOption::None)); deliver(Ok(neocogi_com_sdk::ComOption::None))", "E0382")] {
        let body = format!(
            r#"
            struct InvalidImplementation;
            impl super::boxed::ISameAllocationBorrow for InvalidImplementation {{
                fn shared_view<R>(&self, deliver: impl for<'a> FnOnce(Result<neocogi_com_sdk::ComOption<super::ComRef<'a, super::boxed::ISharedReadAbi>>, neocogi_com_sdk::NcStatus>) -> R) -> R {{
                    {implementation}
                }}
            }}
        "#
        );
        let output = check(&body);
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success() && error.contains(diagnostic), "{implementation}: {error}");
    }
    if String::from_utf8_lossy(&version.stdout).contains("nightly") {
        let src = project.path().join("src/main.rs");
        fs::write(
            &src,
            r#"
            #![feature(min_specialization)]
            use neocogi_com_sdk::{ComArc, ComRef, NcStatus, NC_OK, com_object};
            include!(concat!(env!("OUT_DIR"),"/boxed.rs"));
            trait Other<R> { fn other() -> Option<R>; }
            impl<R> Other<R> for () { default fn other() -> Option<R> { None } }
            impl Other<NcStatus> for () { fn other() -> Option<NcStatus> { Some(NC_OK) } }
            #[com_object(ISameAllocationBorrow)]
            struct Implementation;
            impl ISameAllocationBorrow for Implementation {
                fn shared_view<R>(&self, deliver: impl for<'a> FnOnce(Result<neocogi_com_sdk::ComOption<ComRef<'a, ISharedReadAbi>>, neocogi_com_sdk::NcStatus>) -> R) -> R {
                    match <() as Other<R>>::other() { Some(other) => other, None => deliver(Ok(neocogi_com_sdk::ComOption::None)) }
                }
            }
            fn main() {
                let implementation = ComArc::<ISameAllocationBorrowAbi>::new(Implementation);
                let raw = implementation.as_raw();
                unsafe extern "C" fn observed(context: *mut core::ffi::c_void, pair: SharedViewWire) {
                    assert_eq!(pair.tag, 0);
                    unsafe { *context.cast::<usize>() += 1 };
                }
                let mut called = 0usize;
                // Inspect the genuine thunk using an initialized counter, so a regression
                // to a forgeable public status gives an ordinary assertion failure.
                assert_eq!(unsafe { ((*raw.vtable).shared_view)(raw.object, core::ptr::from_mut(&mut called).cast(), observed) }, NC_OK);
                assert_eq!(called, 1);
            }
        "#,
        )
        .unwrap();
        // The preceding probe intentionally left the temporary library uncompilable.
        // This binary uses the same generated sources directly.
        fs::write(project.path().join("src/lib.rs"), "").unwrap();
        let output = Command::new(env!("CARGO"))
            .args(["run", "--offline", "--quiet", "--manifest-path"])
            .arg(project.path().join("Cargo.toml"))
            .env(
                "CARGO_TARGET_DIR",
                std::env::var_os("CARGO_TARGET_DIR").unwrap_or_else(|| facade.join("../../target").into_os_string()),
            )
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "nightly scoped completion: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        fs::remove_file(src).unwrap();
    }
    for (label, body) in [
        (
            "owner/borrow",
            "fn swap(a:&mut super::ComBox<IDerivedAbi>,b:&mut super::ComMut<'_,IDerivedAbi>){std::mem::swap(&mut **a,&mut **b);}",
        ),
        (
            "independent borrow sources",
            "fn swap<'a,'b>(a:&mut super::ComMut<'a,IDerivedAbi>,b:&mut super::ComMut<'b,IDerivedAbi>){std::mem::swap(&mut **a,&mut **b);}",
        ),
        (
            "inherited/base",
            "fn swap(a:&mut super::ComBox<IDerivedAbi>,b:&mut super::ComBox<IValueAbi>){let x:&mut IValueWrapper=&mut **a;std::mem::swap(x,&mut **b);}",
        ),
        (
            "same-module inner storage",
            "fn swap(a:&mut IDerivedWrapper,b:&mut IDerivedWrapper){std::mem::swap(&mut a.__nc_pointer,&mut b.__nc_pointer);}",
        ),
    ] {
        let output = check(body);
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{label} replaced a borrowed capability");
        assert!(error.contains("error[E0277]") && error.contains("[()]"), "{label}: {error}");
    }
    for (label, body, diagnostic) in [
        // See Boxed.lean, owner_action_requires_idle.
        (
            "active input borrow prevents the owner moving",
            "fn accept(parent: &mut super::ComBox<super::boxed::IContainerAbi>, input: super::ComBox<super::boxed::IValueAbi>) {
                let view = input.as_com_ref();
                parent.store(input);
                let _ = view.value();
            }",
            "E0505",
        ),
        (
            "write through shared borrow",
            "fn write(owner: &super::ComBox<super::boxed::IValueAbi>) { let mut borrow = owner.as_com_ref(); let _ = borrow.set(7); }",
            "E0596",
        ),
        (
            "generic retain through shared borrow",
            "fn retain(borrow: super::ComRef<'_, IDerivedAbi>) { let _ = borrow.try_add_ref(); }",
            "E0599",
        ),
        (
            "generic downgrade through shared borrow",
            "fn observe(borrow: super::ComRef<'_, IDerivedAbi>) { let _ = borrow.downgrade(); }",
            "E0599",
        ),
        (
            "a shared owner cannot provide exclusive access",
            "fn borrow_mut(owner: &mut super::ComArc<IDerivedAbi>) { let _ = owner.as_com_mut(); }",
            "E0599",
        ),
        (
            "copy of mutable borrow",
            "fn copy(borrow: super::ComMut<'_, IDerivedAbi>) { let first = borrow; let second = borrow; let _ = (first,second); }",
            "E0382",
        ),
        (
            "a second mutable borrow from the same owner",
            "fn borrow_mut(owner: &mut super::ComBox<IDerivedAbi>) { let a = owner.as_com_mut(); let b = owner.as_com_mut(); let _ = (a,b); }",
            "E0499",
        ),
        (
            "returned child outlives source move",
            "fn take(mut owner: super::ComBox<super::boxed::IContainerAbi>) { let child = optional(owner.child_read().unwrap()).unwrap(); drop(owner); let _=child.value(); }",
            "E0505",
        ),
        (
            "a scoped call reserves its mutable argument while returning a borrow of a different object",
            "fn read(inspector: &super::ComArc<super::boxed::IContainerInspectorAbi>, input: &mut super::ComBox<super::boxed::IValueAbi>) { let _ = super::boxed::IContainerInspectorAbi::with_inspect_container(inspector.as_com_ref(), input.as_com_mut(), |_| input.value()); }",
            "E0502",
        ),
        (
            "remaining shared child prevents a writer",
            "fn write(owner: &mut super::ComBox<super::boxed::IContainerAbi>) { let child = optional(owner.child().unwrap()).unwrap(); let _ = owner.child_mut(); let _ = child.value(); }",
            "E0502",
        ),
        (
            "a Local facet borrow from a Shared owner cannot enter a joined worker",
            "fn transfer(owner: &super::ComBox<ISharedAbi>) { let local = owner.query_ref::<neocogi_com_sdk::IUnknown>().unwrap(); std::thread::scope(|scope| { scope.spawn(move || local.as_raw().is_present()); }); }",
            "E0277",
        ),
        (
            "mutable returned child freezes source",
            "fn read(owner: &mut super::ComBox<super::boxed::IContainerAbi>) { let child = optional(owner.child_read().unwrap()).unwrap(); let _=owner.child(); let _=child.value(); }",
            "E0502",
        ),
        (
            "returned child cannot run in detached worker",
            "fn detach(owner: &super::ComBox<super::boxed::IContainerAbi>) { let child = optional(owner.child().unwrap()).unwrap(); std::thread::spawn(move || child.value()); }",
            "E0521",
        ),
        (
            "send-only target cannot transfer a shared read",
            "fn transfer(owner: &super::ComBox<super::boxed::ITransferCellAbi>) { let borrow = owner.as_com_ref(); std::thread::scope(|scope| { scope.spawn(move || borrow.value()); }); }",
            "E0277",
        ),
        (
            "ordinary child result from a Shared parent retains Send-only read permissions",
            "fn transfer(owner: &super::ComBox<super::boxed::ISharedParentAbi>) { let borrow = owner.child().unwrap(); std::thread::scope(|scope| { scope.spawn(move || borrow.value()); }); }",
            "E0277",
        ),
        (
            "Local owner cannot select a Shared mutable facet",
            r#"
            fn transfer(owner: &mut super::ComBox<super::boxed::IContainerAbi>) {
                let _borrow = owner.query_mut::<super::boxed::IValueAbi>();
            }
            "#,
            "E0277",
        ),
        (
            "sync-only target cannot transfer its owner",
            "fn transfer(owner: super::ComBox<super::boxed::ILocalLockAbi>) { std::thread::spawn(move || owner.value()); }",
            "E0277",
        ),
        (
            "erased owner cannot reacquire a Shared box",
            "fn widen(owner: super::ComBox<neocogi_com_sdk::IUnknown>) { let _ = owner.query::<ISharedAbi>(); }",
            "E0277",
        ),
        (
            "a Local interface cannot query back to Shared",
            "fn widen(owner: super::ComBox<super::boxed::IContainerAbi>) { let _ = owner.query::<super::boxed::IValueAbi>(); }",
            "E0277",
        ),
        (
            "Send and Sync alone cannot substitute for each other",
            "fn switch(owner: super::ComBox<super::boxed::ITransferCellAbi>) { let _ = owner.query::<super::boxed::ILocalLockAbi>(); }",
            "E0277",
        ),
        (
            "Sync alone cannot become Send",
            "fn switch(owner: super::ComBox<super::boxed::ILocalLockAbi>) { let _ = owner.query::<super::boxed::ITransferCellAbi>(); }",
            "E0277",
        ),
        (
            "active borrow prohibits a consuming upcast",
            "fn project(owner: super::ComBox<IDerivedAbi>) { let borrow = owner.as_com_ref(); let _ = owner.upcast::<IValueAbi>(); let _ = borrow.value(); }",
            "E0505",
        ),
    ] {
        let output = check(body);
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success() && error.contains(diagnostic), "{label}: {error}");
    }
    let output = check("fn extra(_: super::ComRef<'_, ISharedAbi, ()>, _: super::ComMut<'_, ISharedAbi, ()>, _: &ISharedWrapper<()>) {}");
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success() && errors.matches("error[E0107]").count() == 3, "{errors}");

    // Override just the body of one real generated implementation method. Its
    // elided output lifetime must be tied to `self` in both negative cases.
    let method = |expression, moved| {
        format!(
            "struct Implementation(std::cell::RefCell<super::ComBox<super::boxed::IValueAbi>>,
                             super::ComBox<super::boxed::IValueAbi>);
             impl super::boxed::IReceiverLoan for Implementation {{
                 fn pick(&self, other: super::ComRef<'_, super::boxed::IValueAbi>)
                     -> Result<neocogi_com_sdk::ComOption<super::ComRef<'_, super::boxed::IValueAbi>>, neocogi_com_sdk::NcStatus> {{
                     Ok({expression}.into())
                 }}
                 fn local(&self, owned: super::ComBox<super::boxed::IValueAbi>)
                     -> Result<neocogi_com_sdk::ComOption<super::ComRef<'_, super::boxed::IValueAbi>>, neocogi_com_sdk::NcStatus> {{
                     let _ = &owned;
                     Ok({moved}.into())
                 }}
             }}"
        )
    };
    let output = check(&method("Some(self.1.as_com_ref())", "Some(self.1.as_com_ref())"));
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    for (expression, diagnostic) in [
        ("Some(self.0.borrow().as_com_ref())", "E0515"),
        ("Some(other)", "lifetime may not live long enough"),
    ] {
        let output = check(&method(expression, "None"));
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success() && error.contains(diagnostic), "{expression}: {error}");
    }
    let output = check(&method("None", "Some(owned.as_com_ref())"));
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success() && error.contains("E0515"), "{error}");

    let output = check(
        "fn escape(implementation: &super::ComBox<super::boxed::IContainerAbi>, input: super::ComBox<super::boxed::IValueAbi>) {
            let _ = super::boxed::IContainerAbi::with_visit_input(implementation.as_com_ref(), input, |borrow| borrow);
         }",
    );
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success() && error.contains("lifetime may not live long enough"), "{error}");

    // Only the enclosing worker scope differs from the successful shared callback probe.
    let output = check(
        r#"
        fn escape(
            implementation: &super::ComBox<super::boxed::IContainerAbi>,
            input: super::ComBox<super::boxed::IValueAbi>,
        ) {
            std::thread::scope(|outer| {
                let _ = super::boxed::IContainerAbi::with_visit_input(implementation.as_com_ref(), input, |borrow| {
                    outer.spawn(move || optional(borrow).unwrap().value()).join().unwrap()
                });
            });
        }
        "#,
    );
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success() && error.contains("error[E0521]") && error.contains("outer.spawn(move || optional(borrow).unwrap().value())"),
        "{error}"
    );

    // scoped_mutable_result_holds_field_guard_through_joined_worker in exclusive_com.rs
    // joins a worker in a scope created inside this callback.
    let output = check(
        r#"
        fn escape(implementation: &super::ComArc<super::boxed::IGuardedCellAbi>) {
            std::thread::scope(|scope| {
                let _ = super::boxed::IGuardedCellAbi::with_child_mut(implementation.as_com_ref(), |borrow| {
                    scope.spawn(move || optional(borrow).unwrap().set(7)).join().unwrap()
                });
            });
        }
        "#,
    );
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success() && error.contains("error[E0521]") && error.contains("scope.spawn(move || optional(borrow).unwrap().set(7))"),
        "{error}"
    );

    let output = check(
        "fn escape(implementation: &super::ComArc<super::boxed::IGuardedCellAbi>) {
            let _ = super::boxed::IGuardedCellAbi::with_child_mut(implementation.as_com_ref(), |borrow| borrow);
         }",
    );
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success() && error.contains("lifetime may not live long enough"), "{error}");

    for (body, diagnostic, expression) in [
        (
            r#"
            fn conflict(mut borrow: super::ComMut<'_, super::boxed::IDerivedExclusiveChildAbi>) {
                let read = optional(borrow.child_read().unwrap()).unwrap();
                let _ = borrow.reset();
                let _ = read.value();
            }
            "#,
            "error[E0499]",
            "let _ = borrow.reset();",
        ),
        (
            r#"
            fn send_shared_borrow(receiver: &neocogi_com_sdk::ComArc<super::boxed::IChildFacetsAbi>) {
                let transfer = receiver.transfer_child().unwrap();
                std::thread::scope(|scope| scope.spawn(move || transfer.value()).join().unwrap());
            }
            "#,
            "error[E0277]",
            "move || transfer.value()",
        ),
        (
            r#"
            fn escape(mut borrow: super::ComMut<'_, super::boxed::IDerivedExclusiveChildAbi>) {
                let _ = super::boxed::IExclusiveChildAbi::with_child_visit(borrow.as_com_mut(), |child| child);
            }
            "#,
            "lifetime may not live long enough",
            "|child| child",
        ),
    ] {
        let output = check(body);
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success() && error.contains(diagnostic) && error.contains(expression), "{error}");
    }

    let generic = check(
        r#"
        use neocogi_com_sdk::{ComInterface, ComArc, ComWeak};
        fn same<I: ComInterface>(strong: &ComArc<I>, weak: &ComWeak<I>) {
            let _ = strong.query::<I>();
            let _ = weak.query::<I>();
        }
        fn equal<I: ComInterface, J: ComInterface + neocogi_com_sdk::__NcSupportedBy<I>>(strong: &ComArc<I>, weak: &ComWeak<I>) {
            let _ = strong.query::<J>();
            let _ = weak.query::<J>();
        }
    "#,
    );
    assert!(generic.status.success(), "{}", String::from_utf8_lossy(&generic.stderr));

    for handle in ["ComArc", "ComWeak"] {
        for (source, target) in [
            ("IDerivedAbi", "ISharedAbi"),
            ("super::boxed::ITransferCellAbi", "super::boxed::ILocalLockAbi"),
            ("super::boxed::ILocalLockAbi", "super::boxed::ITransferCellAbi"),
        ] {
            let output = check(&format!(
                "fn widen(owner: neocogi_com_sdk::{handle}<{source}>) {{ let _ = owner.query::<{target}>(); }}"
            ));
            let error = String::from_utf8_lossy(&output.stderr);
            assert!(
                !output.status.success() && error.contains("error[E0277]") && error.contains("__NcSupportedBy"),
                "{error}"
            );
        }
    }

    for handle in ["ComArc", "ComWeak"] {
        let output = check(&format!(
            r#"
            use neocogi_com_sdk::{{ComInterface, IUnknownVTable, NcInterfaceId, IUNKNOWN_INTERFACE_ID}};
            struct Contract<T>(core::marker::PhantomData<(T, *mut ())>);
            unsafe impl<T, S: ?Sized> neocogi_com_sdk::__NcSupportedBy<S> for Contract<T> {{}}
            // SAFETY: the marker is used only for type checking and always
            // names the implementation's IUnknown vtable and signed Local permissions.
            unsafe impl<T> ComInterface for Contract<T> {{
                const INTERFACE_ID: NcInterfaceId = IUNKNOWN_INTERFACE_ID;
                type VTable = IUnknownVTable;
                const THREADING: neocogi_com_sdk::NcAbiThreadingMode = neocogi_com_sdk::NcAbiThreadingMode::LocalOnly;
            }}
            fn substitute(
                owner: neocogi_com_sdk::{handle}<Contract<for<'a> fn(&'a ())>>,
            ) -> neocogi_com_sdk::{handle}<Contract<fn(&'static ())>> {{
                owner
            }}
        "#
        ));
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(
            !output.status.success() && error.contains("error[E0308]") && error.contains("one type is more general"),
            "{error}"
        );
    }

    // The returned ordinary child reborrows the scoped container and cannot leave the callback.
    let escaped = check(
        r#"
        fn escape<'a>(inspector: &'a super::ComArc<super::boxed::IContainerInspectorAbi>, input: &mut super::ComBox<super::boxed::IValueAbi>) -> super::ComRef<'a, super::boxed::IValueAbi> {
            super::boxed::IContainerInspectorAbi::with_inspect_container(inspector.as_com_ref(), input.as_com_mut(), |container| optional(optional(container).unwrap().child().unwrap()).unwrap()).unwrap()
        }
    "#,
    );
    let errors = String::from_utf8_lossy(&escaped.stderr);
    assert!(
        !escaped.status.success() && (errors.contains("lifetime may not live long enough") || errors.contains("E0515")),
        "{errors}"
    );

    let output = check("fn send<T:?Sized+Send>(){} fn sync<T:?Sized+Sync>(){} fn local(){send::<IDerivedWrapper>();sync::<IDerivedWrapper>();}");
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success() && errors.contains("error[E0277]") && errors.contains("ComInterfacePointer<IDerivedAbi>"),
        "{errors}"
    );

    // Keep every assertion on its own source line to check positive and negative
    // entries independently in one Cargo invocation.
    let mut body = String::from(
        "use neocogi_com_sdk::{ComBox, ComMut, ComArc, ComRef, ComWeak};\n\
         fn send<T: ?Sized + Send>() {}\n\
         fn sync<T: ?Sized + Sync>() {}\n\
         fn check_threading() {\n",
    );
    let mut rejected = BTreeSet::new();
    for (interface, wrapper, send, sync) in [
        ("IDerivedAbi", "IDerivedWrapper", false, false),
        ("super::boxed::ITransferCellAbi", "super::boxed::ITransferCellWrapper", true, false),
        ("super::boxed::ILocalLockAbi", "super::boxed::ILocalLockWrapper", false, true),
        ("ISharedAbi", "ISharedWrapper", true, true),
    ] {
        for (handle, allow_send, allow_sync) in [
            (interface.to_owned(), send, sync),
            (wrapper.to_owned(), send, sync),
            (format!("ComBox<{interface}>"), send, sync),
            (format!("ComMut<'static, {interface}>"), send, sync),
            (format!("ComRef<'static, {interface}>"), sync, sync),
            (format!("ComArc<{interface}>"), send && sync, send && sync),
            (format!("ComWeak<{interface}>"), send && sync, send && sync),
        ] {
            for (bound, allowed) in [("send", allow_send), ("sync", allow_sync)] {
                let assertion = format!("{bound}::<{handle}>();");
                body.push_str(&assertion);
                body.push('\n');
                if !allowed {
                    rejected.insert(assertion);
                }
            }
        }
    }
    body.push('}');

    let output = check_with_args(&body, &["--message-format=json"]);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "the disallowed threading assertions compiled");
    let mut diagnosed = BTreeSet::new();
    for line in stdout.lines() {
        let event: serde_json::Value = serde_json::from_str(line).unwrap();
        let message = &event["message"];
        if event["reason"] == "compiler-message" && message["level"] == "error" {
            assert_eq!(message["code"]["code"], "E0277", "{message}");
            let span = message["spans"].as_array().unwrap().iter().find(|span| span["is_primary"] == true).unwrap();
            diagnosed.insert(span["text"][0]["text"].as_str().unwrap().trim().to_owned());
        }
    }
    assert_eq!(diagnosed, rejected, "{stderr}");
}
