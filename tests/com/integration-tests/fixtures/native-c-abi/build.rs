/// Build the C peer and give its library builder the same target as the test executable.
fn main() {
    println!("cargo:rustc-env=NC_FIXTURE_TARGET={}", std::env::var("TARGET").unwrap());
    println!("cargo:rerun-if-changed=schemas/nc/tests/native_c_abi.ncidl");
    let source = std::fs::read_to_string("schemas/nc/tests/native_c_abi.ncidl").unwrap();
    let module = neocogi_idl::parse_module(std::path::Path::new("nc/tests/native_c_abi.ncidl"), &source).unwrap();
    let graph = neocogi_idl::resolve_modules(vec![module]).unwrap();
    let module = graph.module("nc.tests.native_c_abi").unwrap();
    let capability = module.declarations().iter().find(|declaration| declaration.name == "INativeCapability").unwrap();
    let neocogi_idl::DeclarationKind::Interface(capability) = &capability.kind else {
        panic!("native capability must be an interface")
    };
    // Derive the Rust specialization name from the bound input so a rename
    // of the test enum cannot leave a stale specialization ID in the fixture.
    let read = capability.methods.iter().find(|method| method.name == "read_borrow").unwrap();
    let neocogi_idl::IdlType::Named(input) = &read.parameters[0].ty else {
        panic!("read_borrow must take a closed enum")
    };
    let mut bindings = neocogi_idl::generate_rust(&graph, "nc.tests.native_c_abi").unwrap();
    bindings.push_str(&format!("pub use {} as NativeBorrow;\n", input.rust_path()));
    // Rust and C link the exact generated payload wires for both scoped
    // borrowing and ordinary ownership. No erased result pointer is needed.
    for (name, alias) in [("observed", "OptionalValueBorrow"), ("find", "OptionalValueOwner")] {
        let method = capability.methods.iter().find(|method| method.name == name).unwrap();
        let neocogi_idl::IdlType::Named(returned) = &method.output else {
            panic!("{name} must return a closed enum")
        };
        let id = module.declaration(returned.segments.last().unwrap()).unwrap().id;
        let uuid = id.to_string().replace('-', "");
        bindings.push_str(&format!("pub type {alias} = __nc_idl_type_definition_0_{uuid}_wire;\n"));
    }
    std::fs::write(std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("contracts.rs"), bindings).unwrap();

    println!("cargo:rerun-if-changed=native/caller.c");
    println!("cargo:rerun-if-changed=native/method_result.h");
    println!("cargo:rerun-if-changed=native/abi_fixture.h");
    println!("cargo:rerun-if-changed=native/shared_object.c");
    println!("cargo:rerun-if-changed=native/shared_object.h");
    println!("cargo:rerun-if-changed=native/arrays.c");
    println!("cargo:rerun-if-changed=native/return_slots.c");

    cc::Build::new()
        .file("native/caller.c")
        .file("native/return_slots.c")
        .file("native/shared_object.c")
        .define("RUST_NC_COM_ABI_MAGIC", neocogi_com::NC_COM_ABI_MAGIC.to_string().as_str())
        .define("RUST_NC_COM_ABI_VERSION", neocogi_com::NC_COM_ABI_VERSION.to_string().as_str())
        .std("c11")
        .warnings(true)
        .compile("native_c_abi_fixture");

    cc::Build::new()
        .file("native/arrays.c")
        .std("c17")
        .flag_if_supported("-pedantic-errors")
        .compile("native_c_array_fixture");
}
