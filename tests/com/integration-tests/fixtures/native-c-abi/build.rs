fn main() {
    println!("cargo:rerun-if-changed=schemas/nc/tests/native_c_abi.ncidl");
    let source = std::fs::read_to_string("schemas/nc/tests/native_c_abi.ncidl").unwrap();
    let module = neocogi_idl::parse_module(std::path::Path::new("nc/tests/native_c_abi.ncidl"), &source).unwrap();
    let graph = neocogi_idl::resolve_modules(vec![module]).unwrap();
    let bindings = neocogi_idl::generate_rust(&graph, "nc.tests.native_c_abi").unwrap();
    std::fs::write(std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("contracts.rs"), bindings).unwrap();

    println!("cargo:rerun-if-changed=native/caller.c");
    println!("cargo:rerun-if-changed=native/abi_fixture.h");
    println!("cargo:rerun-if-changed=native/shared_provider.c");
    println!("cargo:rerun-if-changed=native/shared_provider.h");
    println!("cargo:rerun-if-changed=native/arrays.c");

    cc::Build::new()
        .file("native/caller.c")
        .file("native/shared_provider.c")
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
