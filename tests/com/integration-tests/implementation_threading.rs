//! Compile implementation admission with the active compiler and execute valid COM calls.

use std::{fs, path::Path, process::Command};

/// Implementation traits and signed owner types enforce the same interface permissions.
#[test]
fn signed_interfaces_determine_shared_owner_permissions() {
    let owner = Path::new(env!("CARGO_MANIFEST_DIR"));
    let facade = owner.join("../../crates/com");
    let core = owner.join("../../crates/core");
    let host = owner.join("../../crates/host");
    let compiler = owner.join("../../crates/idl");
    let project = tempfile::tempdir().unwrap();
    fs::create_dir(project.path().join("src")).unwrap();
    fs::write(project.path().join("Cargo.toml"), format!(
        "[package]\nname='implementation-threading-admission'\nversion='0.0.0'\nedition='2024'\n[workspace]\n[dependencies]\nneocogi-com-sdk={{path={facade:?},features=['runtime']}}\nneocogi-com={{path={core:?}}}\nneocogi-com-host={{path={host:?}}}\n[build-dependencies]\nneocogi-idl={{path={compiler:?}}}\n"
    )).unwrap();
    fs::write(
        project.path().join("contract.ncidl"),
        r#"
        interface Local { fn value(&self) -> u32; }
        interface Shared: builtins::Send + builtins::Sync { fn value(&self) -> u32; }
        interface Derived: Shared + builtins::Send + builtins::Sync {}
        interface Combined: builtins::Send + Local + builtins::Sync + Shared {}
        interface Diamond: Derived + Combined + builtins::Send + builtins::Sync {}
        interface Transfer: builtins::Send + !builtins::Sync {}
        interface Share: !builtins::Send + builtins::Sync { fn value(&self) -> u32; }
        interface LoanSlots {
            fn check(&self, local: &Local, shared: &Shared, transfer: &Transfer, share: &Share) -> u32;
        }
    "#,
    )
    .unwrap();
    fs::write(
        project.path().join("build.rs"),
        r##"
        fn main() {
            let source = std::fs::read_to_string("contract.ncidl").unwrap();
            let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
            let schema = std::path::Path::new("proof/threading.ncidl");
            let local = source.replace("interface Shared: builtins::Send + builtins::Sync", "interface Shared");
            let module = neocogi_idl::parse_module(schema, &source).unwrap();
            let graph = neocogi_idl::resolve_modules(vec![module]).unwrap();
            std::fs::write(out.join("bindings.rs"), neocogi_idl::generate_rust(&graph, "proof.threading").unwrap()).unwrap();
            // Preserve every declaration and change only one threading mode.
            let module = neocogi_idl::parse_module(schema, &local).unwrap();
            let graph = neocogi_idl::resolve_modules(vec![module]).unwrap();
            std::fs::write(out.join("local_root.rs"), neocogi_idl::generate_rust(&graph, "proof.threading").unwrap()).unwrap();
        }
    "##,
    )
    .unwrap();

    // One consumer and target are reused sequentially. Only source changes between
    // cases; positive binaries execute actual generated tables, not checked stubs.
    let invoke = |action: &str, body: &str| {
        fs::write(
            project.path().join("src/main.rs"),
            format!(
                r#"
            #![allow(dead_code, unused_imports)]
            use neocogi_com_sdk::{{com_object, ComBox, ComInterface, ComArc, ComRef, NcStatus}};
            use std::{{cell::Cell, marker::PhantomData, rc::Rc, sync::{{Arc, MutexGuard}}}};
            mod bindings {{ include!(concat!(env!("OUT_DIR"), "/bindings.rs")); }}
            use bindings::*;
            fn send<T: Send>() {{}}
            fn sync<T: Sync>() {{}}
            {body}
        "#
            ),
        )
        .unwrap();
        let output = Command::new(env!("CARGO"))
            .args([action, "--offline", "--manifest-path"])
            .arg(project.path().join("Cargo.toml"))
            .env(
                "CARGO_TARGET_DIR",
                std::env::var_os("CARGO_TARGET_DIR").unwrap_or_else(|| facade.join("../../target").into_os_string()),
            )
            .output()
            .unwrap();
        println!("implementation case {action}: {}", String::from_utf8_lossy(&output.stdout));
        output
    };

    for attribute in ["interfaces(Shared)", "Shared"] {
        let body = format!(
            r#"
            #[com_object({attribute})]
            struct Implementation {{ #[com_persist(skip)] state: Arc<u32> }}
            impl Shared for Implementation {{ fn value(&self) -> Result<u32, NcStatus> {{ Ok(*self.state) }} }}
            fn main() {{
                let pointer = ComArc::<SharedAbi>::new(Implementation {{ state: Arc::new(42) }});
                send::<ComArc<SharedAbi>>();
                sync::<ComArc<SharedAbi>>();
                let raw = pointer.as_raw();
                assert_eq!(pointer.query::<SharedAbi>().unwrap().as_raw(), raw);
                assert_eq!(pointer.clone().as_raw(), raw);
                std::thread::spawn(move || assert_eq!(pointer.value(), Ok(42))).join().unwrap();
                assert_eq!(<SharedAbi as ComInterface>::THREADING.as_raw(), 1);
                println!("shared implementation called");
            }}
        "#
        );
        let output = invoke("run", &body);
        assert!(output.status.success(), "{attribute}: {}", String::from_utf8_lossy(&output.stderr));
        assert!(String::from_utf8_lossy(&output.stdout).contains("shared implementation called"));
    }

    let output = invoke(
        "run",
        r#"
        #[com_object(interfaces(Local))]
        struct Implementation { #[com_persist(skip)] state: Rc<u32> }
        impl Local for Implementation { fn value(&self) -> Result<u32, NcStatus> { Ok(*self.state) } }
        fn main() {
            // Establish each independent marker fixture before using it negatively.
            send::<Cell<u32>>();
            sync::<MutexGuard<'static, u32>>();
            let pointer: ComArc<LocalAbi> = ComArc::new(Implementation { state: Rc::new(42) });
            assert_eq!(pointer.value().unwrap(), 42);
            println!("local implementation and marker premises passed");
        }
    "#,
    );
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("local implementation and marker premises passed"));

    let output = invoke(
        "run",
        r#"
        use std::sync::atomic::{AtomicUsize, Ordering};
        #[com_object(interfaces(Diamond), ownership = exclusive)]
        struct Implementation<T: Send + Sync + 'static> { state: T, drops: Arc<AtomicUsize> }
        impl<T: Send + Sync + 'static> Drop for Implementation<T> {
            fn drop(&mut self) { self.drops.fetch_add(1, Ordering::SeqCst); }
        }
        impl<T: Send + Sync + 'static> Local for Implementation<T> { fn value(&self) -> Result<u32, NcStatus> { Ok(42) } }
        impl<T: Send + Sync + 'static> Shared for Implementation<T> { fn value(&self) -> Result<u32, NcStatus> { Ok(42) } }
        impl<T: Send + Sync + 'static> Derived for Implementation<T> {}
        impl<T: Send + Sync + 'static> Combined for Implementation<T> {}
        impl<T: Send + Sync + 'static> Diamond for Implementation<T> {}
        #[com_object(interfaces(Shared))]
        struct Phantom<T: 'static> { marker: PhantomData<fn() -> T> }
        impl<T: 'static> Shared for Phantom<T> { fn value(&self) -> Result<u32, NcStatus> { Ok(7) } }
        fn main() {
            let drops = Arc::new(AtomicUsize::new(0));
            let make = || ComBox::<DiamondAbi>::new(Implementation { state: Arc::new(1u32), drops: drops.clone() });
            let owner = make();
            assert_eq!(Implementation::<Arc<u32>>::COM_INTERFACE_COUNT, 6);
            assert_eq!(owner.as_raw(), owner.query_ref::<DiamondAbi>().unwrap().as_raw());
            let local = owner.query_ref::<LocalAbi>().unwrap();
            assert!(local.same_object(owner.as_com_ref()));
            std::thread::scope(|scope| {
                let shared = owner.query_ref::<SharedAbi>().unwrap();
                let worker = scope.spawn(move || assert_eq!(shared.value(), Ok(42)));
                assert_eq!(local.value(), Ok(42));
                worker.join().unwrap();
            });
            let derived = owner.query_ref::<DerivedAbi>().unwrap();
            let base = &**derived;
            std::thread::scope(|scope| scope.spawn(move || assert_eq!(base.value(), Ok(42))).join().unwrap());
            let expected = owner.query_ref::<CombinedAbi>().unwrap().as_raw();
            let combined: ComBox<CombinedAbi> = owner.upcast();
            assert_eq!(combined.as_raw(), expected);
            let borrowed = combined.as_com_ref();
            let base: &LocalWrapper = &*borrowed;
            assert_eq!(base.value(), Ok(42));
            let root = combined.query_ref::<neocogi_com_sdk::IUnknown>().unwrap().as_raw();
            assert_eq!(combined.upcast::<neocogi_com_sdk::IUnknown>().as_raw(), root);
            assert_eq!(drops.load(Ordering::SeqCst), 1);

            let owner = make();
            std::thread::spawn(move || {
                let expected = owner.query_ref::<LocalAbi>().unwrap().as_raw();
                let local: ComBox<LocalAbi> = owner.upcast();
                assert_eq!(local.as_raw(), expected);
                assert_eq!(local.value(), Ok(42));
                drop(local);
            }).join().unwrap();
            assert_eq!(drops.load(Ordering::SeqCst), 2);
            let pointer: ComArc<SharedAbi> = ComArc::new(Phantom::<Rc<u32>> { marker: PhantomData });
            assert_eq!(pointer.value().unwrap(), 7);
            println!("generic exclusive projections and phantom called");
        }
    "#,
    );
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("generic exclusive projections and phantom called"));

    const MISSING_VTABLE: &str = "the implementation has no vtable for the requested interface";
    for (statement, diagnostic) in [
        ("drop(ComBox::<TransferAbi>::new(Implementation));", MISSING_VTABLE),
        ("drop(ComBox::<local_root::SharedAbi>::new(Implementation));", MISSING_VTABLE),
        (
            "drop(ComBox::<DerivedAbi>::new(Implementation).upcast::<LocalAbi>());",
            "upcast target is not an exact declared base",
        ),
        (
            "drop(ComBox::<DerivedAbi>::new(Implementation).upcast::<local_root::SharedAbi>());",
            "upcast target is not an exact declared base",
        ),
    ] {
        let output = invoke(
            "build",
            &format!(
                r#"
                mod local_root {{ include!(concat!(env!("OUT_DIR"), "/local_root.rs")); }}
                #[com_object(interfaces(Derived, Local), ownership = exclusive)] struct Implementation;
                impl Shared for Implementation {{ fn value(&self) -> Result<u32, NcStatus> {{ Ok(42) }} }}
                impl Derived for Implementation {{}}
                impl Local for Implementation {{ fn value(&self) -> Result<u32, NcStatus> {{ Ok(7) }} }}
                fn main() {{ {statement} }}
            "#
            ),
        );
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(
            !output.status.success() && error.contains("E0080") && error.contains(diagnostic),
            "{statement}: {error}"
        );
    }

    for target in ["TransferAbi", "local_root::SharedAbi"] {
        let output = invoke(
            "build",
            &format!(
                r#"
                mod local_root {{ include!(concat!(env!("OUT_DIR"), "/local_root.rs")); }}
                #[com_object(Derived)] struct Implementation;
                impl Shared for Implementation {{ fn value(&self) -> Result<u32, NcStatus> {{ Ok(42) }} }}
                impl Derived for Implementation {{}}
                fn main() {{ drop(ComArc::<{target}>::new(Implementation)); }}
            "#
            ),
        );
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(
            !output.status.success() && error.contains("E0080") && error.contains(MISSING_VTABLE),
            "{target}: {error}"
        );
    }

    // The owner and the lowered argument use the signed marker for
    // each of the four capabilities.
    let output = invoke(
        "run",
        r#"
        #[com_object(interfaces(Local))]
        struct LocalImplementation;
        impl Local for LocalImplementation { fn value(&self) -> Result<u32, NcStatus> { Ok(19) } }

        #[com_object(interfaces(Shared))]
        struct SharedImplementation;
        impl Shared for SharedImplementation { fn value(&self) -> Result<u32, NcStatus> { Ok(23) } }

        #[com_object(interfaces(Transfer))]
        struct TransferImplementation;
        impl Transfer for TransferImplementation {}

        #[com_object(interfaces(Share))]
        struct ShareImplementation(#[com_persist(skip)] MutexGuard<'static, u32>);
        impl Share for ShareImplementation { fn value(&self) -> Result<u32, NcStatus> { Ok(*self.0) } }

        #[com_object(LoanSlots)]
        struct Slots;
        impl LoanSlots for Slots {
            fn check(
                &self, local: ComRef<'_, LocalAbi>, shared: ComRef<'_, SharedAbi>,
                _transfer: ComRef<'_, TransferAbi>, share: ComRef<'_, ShareAbi>,
            ) -> Result<u32, NcStatus> {
                let invoking_thread = std::thread::current().id();
                let value = std::thread::scope(|scope| {
                    scope.spawn(move || {
                        assert_ne!(std::thread::current().id(), invoking_thread);
                        share.value()
                    }).join().unwrap()
                })?;
                Ok(local.value()? + shared.value()? + value)
            }
        }

        fn main() {
            assert_eq!(<LocalAbi as ComInterface>::THREADING.as_raw(), 0);
            assert_eq!(<SharedAbi as ComInterface>::THREADING.as_raw(), 1);
            assert_eq!(<TransferAbi as ComInterface>::THREADING.as_raw(), 2);
            assert_eq!(<ShareAbi as ComInterface>::THREADING.as_raw(), 3);
            let local: ComArc<LocalAbi> = ComArc::new(LocalImplementation);
            let shared: ComArc<SharedAbi> = ComArc::new(SharedImplementation);
            let transfer: ComArc<TransferAbi> = ComArc::new(TransferImplementation);
            use neocogi_com_sdk::{
                NcAbiPassingDescriptor, NcAbiTypeDescriptor, NC_ABI_PASSING_COM_REF,
                NC_ABI_THREADING_THREAD_LOCAL, NC_ABI_THREADING_THREAD_SAFE,
                NC_ABI_THREADING_THREAD_SEND, NC_ABI_THREADING_THREAD_SYNC,
            };
            let [descriptor] = std::hint::black_box(&LoanSlotsAbi::METHOD_DESCRIPTORS);
            let expected = [
                ("local", NC_ABI_THREADING_THREAD_LOCAL, LocalAbi::INTERFACE_ID),
                ("shared", NC_ABI_THREADING_THREAD_SAFE, SharedAbi::INTERFACE_ID),
                ("transfer", NC_ABI_THREADING_THREAD_SEND, TransferAbi::INTERFACE_ID),
                ("share", NC_ABI_THREADING_THREAD_SYNC, ShareAbi::INTERFACE_ID),
            ];
            assert_eq!(descriptor.param_count as usize, expected.len());
            // SAFETY: the generated descriptor owns this permanent parameter array.
            let parameters = unsafe { std::slice::from_raw_parts(descriptor.params, expected.len()) };
            for (actual, (name, threading, identity)) in parameters.iter().zip(expected) {
                // SAFETY: each name comes from the same static descriptor.
                assert_eq!(unsafe { actual.name.as_str() }.unwrap(), name);
                assert_eq!(actual.passing, NcAbiPassingDescriptor { tag: NC_ABI_PASSING_COM_REF, threading });
                assert_eq!(actual.ty, NcAbiTypeDescriptor::from_interface(identity));
            }

            static VALUE: std::sync::Mutex<u32> = std::sync::Mutex::new(67);
            let share: ComArc<ShareAbi> = ComArc::new(ShareImplementation(VALUE.lock().unwrap()));
            let slots = ComArc::<LoanSlotsAbi>::new(Slots);
            assert_eq!(slots.check(local.as_com_ref(), shared.as_com_ref(), transfer.as_com_ref(), share.as_com_ref()), Ok(109));
            assert!(VALUE.try_lock().is_err());
            drop(share);
            assert_eq!(*VALUE.try_lock().unwrap(), 67);
        }
    "#,
    );
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));

    let output = invoke(
        "check",
        r#"
        fn cannot_borrow_shared(owner: &ComBox<LocalAbi>) {
            let _ = owner.query_ref::<SharedAbi>();
        }
        fn main() {}
    "#,
    );
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success() && error.contains("E0277") && error.contains("query_ref::<SharedAbi>"),
        "{error}"
    );

    let output = invoke(
        "check",
        r#"
        fn cannot_send_local_base_of_shared_borrow(owner: &ComBox<CombinedAbi>) {
            let combined = owner.as_com_ref();
            let base: &LocalWrapper = &combined;
            assert_eq!(base.value(), Ok(42));
            std::thread::scope(|scope| scope.spawn(move || base.value()).join().unwrap());
        }
        fn main() {}
    "#,
    );
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success() && error.contains("E0277") && error.contains("move || base.value()"),
        "{error}"
    );

    // A different generated threading declaration with the same IID signs a
    // different contract. The real host rejects it before calling bootstrap.
    let output = invoke(
        "run",
        r#"
        mod local_root { include!(concat!(env!("OUT_DIR"), "/local_root.rs")); }
        use std::sync::atomic::{AtomicUsize, Ordering};
        static ACQUIRED: AtomicUsize = AtomicUsize::new(0);
        #[com_object(Derived)]
        struct Implementation;
        impl Shared for Implementation { fn value(&self) -> Result<u32, NcStatus> { Ok(42) } }
        impl Derived for Implementation {}
        #[neocogi_com_sdk::plugin(name = "nc.tests.threading-admission")]
        fn acquire(_runtime: neocogi_com_sdk::RuntimeHandle) -> Result<ComArc<SharedAbi>, NcStatus> {
            ACQUIRED.fetch_add(1, Ordering::SeqCst);
            Ok(ComArc::new(Implementation))
        }
        fn main() {
            let runtime = neocogi_com_host::initialize_runtime();
            let plugin = unsafe { runtime.register_plugin_descriptor(plugin_descriptor()) }.unwrap();
            assert_eq!(SharedAbi::INTERFACE_ID.iid, local_root::SharedAbi::INTERFACE_ID.iid);
            assert_ne!(SharedAbi::INTERFACE_ID, local_root::SharedAbi::INTERFACE_ID);
            assert_eq!(plugin.acquire_root::<local_root::SharedAbi>().unwrap_err(), neocogi_com_sdk::NC_E_ABI_VERSION);
            assert_eq!(ACQUIRED.load(Ordering::SeqCst), 0);
            let root = plugin.acquire_root::<SharedAbi>().unwrap();
            std::thread::spawn(move || {
                let derived = root.query::<DerivedAbi>().unwrap();
                assert_eq!(derived.value().unwrap(), 42);
            }).join().unwrap();
            assert_eq!(ACQUIRED.load(Ordering::SeqCst), 1);
        }
    "#,
    );
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));

    let output = invoke(
        "check",
        r#"
        use neocogi_com::serialization::{IDeserializer, IDeserializerAbi, ScopedDeserializer};
        use neocogi_com::serialization::scope::ScopedComObject;
        fn local_codec<T: IDeserializer>(owner: &mut ScopedComObject<T>) -> neocogi_com::ComMut<'_, IDeserializerAbi> {
            ScopedDeserializer::<T>::borrow_mut(owner)
        }
        fn main() {}
    "#,
    );
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let output = invoke(
        "check",
        r#"
        use neocogi_com::serialization::{IDeserializer, ScopedDeserializer};
        use neocogi_com::serialization::scope::ScopedComObject;
        fn wrong_storage<A: IDeserializer, B: IDeserializer>(owner: &mut ScopedComObject<A>) {
            let _ = ScopedDeserializer::<B>::borrow_mut(owner);
        }
        fn main() {}
    "#,
    );
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success() && error.contains("E0308") && error.contains("ScopedDeserializer::<B>::borrow_mut(owner)"),
        "{error}"
    );
    let output = invoke(
        "check",
        r#"
        use neocogi_com::serialization::{IDeserializer, ScopedDeserializer};
        use neocogi_com::serialization::scope::ScopedComObject;
        fn wrong_thread<T: IDeserializer>(owner: &mut ScopedComObject<T>) {
            let borrow = ScopedDeserializer::borrow_mut(owner);
            std::thread::scope(|scope| scope.spawn(move || borrow.as_raw().is_present()).join().unwrap());
        }
        fn main() {}
    "#,
    );
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success() && error.contains("E0277") && error.contains("IDeserializerAbi") && error.contains("move || borrow.as_raw()"),
        "{error}"
    );

    // Independent Send and Sync failures catch either missing implementation bound.
    for (attribute, state, marker) in [
        ("interfaces(Shared)", "Rc<u32>", "Send"),
        ("Shared", "Rc<u32>", "Send"),
        ("interfaces(Shared)", "Cell<u32>", "Sync"),
        ("interfaces(Shared)", "MutexGuard<'static, u32>", "Send"),
        ("interfaces(Shared), ownership = exclusive", "Rc<u32>", "Send"),
    ] {
        println!("reject shared implementation: {attribute}, {state}, missing {marker}");
        let output = invoke(
            "check",
            &format!(
                r#"
            #[com_object({attribute})] struct Implementation {{ #[com_persist(skip)] state: {state} }}
            impl Shared for Implementation {{ fn value(&self) -> Result<u32, NcStatus> {{ Ok(42) }} }}
            fn main() {{}}
        "#
            ),
        );
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{attribute} admitted shared {state}");
        assert!(
            error.contains("error[E0277]") && error.contains(marker) && error.contains("Shared"),
            "{attribute}/{state}: {error}"
        );
    }
    for (label, body) in [
        (
            "generic",
            r#"
            #[com_object(interfaces(Shared))] struct Implementation<T: 'static> { state: Rc<u32>, marker: PhantomData<fn() -> T> }
            impl<T: 'static> Shared for Implementation<T> { fn value(&self) -> Result<u32, NcStatus> { Ok(42) } }
            fn main() {}
        "#,
        ),
        (
            "required sibling",
            r#"
            #[com_object(interfaces(Combined))] struct Implementation { #[com_persist(skip)] state: Rc<u32> }
            impl Local for Implementation { fn value(&self) -> Result<u32, NcStatus> { Ok(42) } }
            impl Shared for Implementation { fn value(&self) -> Result<u32, NcStatus> { Ok(42) } }
            impl Combined for Implementation {}
            fn main() {}
        "#,
        ),
        (
            "inherited prefix",
            r#"
            #[com_object(interfaces(Derived))] struct Implementation { #[com_persist(skip)] state: Rc<u32> }
            impl Shared for Implementation { fn value(&self) -> Result<u32, NcStatus> { Ok(42) } }
            impl Derived for Implementation {}
            fn main() {}
        "#,
        ),
        (
            "trait without object macro",
            r#"
            struct Implementation { state: Rc<u32> }
            impl Shared for Implementation { fn value(&self) -> Result<u32, NcStatus> { Ok(42) } }
            fn main() {}
        "#,
        ),
    ] {
        println!("reject implementation path: {label}");
        let output = invoke("check", body);
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{label} admitted Rc");
        assert!(error.contains("error[E0277]") && error.contains("Send"), "{label}: {error}");
    }
}
