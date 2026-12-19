//! Each separately built SDK generates its own declarations for this module.
fn main() {
    for module in neocogi_idl::cargo::SharedSources::new("schemas")
        .module("probe", "fixture_sdk_limits::contracts")
        .build()
        .expect("generate SDK policy fixture")
    {
        println!("cargo::rustc-env=SDK_LIMIT_BINDINGS={}", module.include.display());
    }
}
