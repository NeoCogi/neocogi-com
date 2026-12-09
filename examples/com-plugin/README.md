# One implementation, dynamic or static

The implementation independently generates bindings from shared [IDL sources](../schemas/neocogi/idl_example)
with private ordinary Rust state and typed factory methods. It depends on the
COM facade, runs IDL as a build dependency, and receives runtime access from its host:

```rust,ignore
#[neocogi_com_sdk::plugin(name = "nc.examples.factory_plugin_component")]
fn acquire_root(_runtime: neocogi_com_sdk::RuntimeHandle)
    -> Result<neocogi_com_sdk::ComArc<crate::contracts::ExampleFactoryAbi>, neocogi_com_sdk::NcStatus>
{
    Ok(neocogi_com_sdk::ComArc::new(DynamicExampleFactory {
        destroyed_widgets: std::rc::Rc::new(std::cell::Cell::new(0)),
    }))
}
```

This crate is an implementation when it implements the extent interfaces and a caller
when it calls the host's observer or supplied services. Its normal dependency is
the shared SDK; contract generation uses `neocogi-idl` at build time. The
[role/dependency guide](../../docs/COM.md#hosts-callers-and-implementations) explains
why using the SDK or its `runtime` API wrappers selects no host implementation.

The separate [host](../com-host) owns the runtime implementation. Its
`#[neocogi_com_sdk::com_main]` entry receives a copyable handle and registers/acquires
the implementation. A dynamic implementation uses the same host tables without importing
runtime symbols or embedding an implementation. Core admission and discovery use
the [current ABI versions](../../docs/abi.md#abi-identities-and-versions).
Deploy participants from one SDK release.

From the repository root on Linux:

```sh
cargo rustc -p neocogi-example-com-plugin --lib --crate-type cdylib --features dynamic-plugin
cargo build -p neocogi-example-com-host --bin neocogi-example-com
target/debug/neocogi-example-com "$PWD/target/debug/libnc_example_com.so"
```

Deploy the executable and plugin library. No COM runtime library, native bridge,
import library or COM loader environment is needed. macOS uses `.dylib` and Windows
uses `.dll`; ordinary system dependencies still apply. `--release` selects
`target/release` for both commands.

On Windows, ordinary imports for the implementation open search beside the selected
DLL and in System32, subject to Windows module reuse/redirection. Place private
native dependencies beside the implementation; CWD and PATH are not deployment search
directories. Relative paths select explicit files and are resolved once. Later
plugin-issued loads and delay loads retain their own policy. The implementation and
its native dependencies must be trusted; inspection also executes loader code.

For a static implementation:

```sh
cargo run -p neocogi-example-com-host --features monolith
```

Cargo links the implementation rlib and runtime into the host. Only the executable is
deployed. Both compositions print `factory object: 44 x 31` after checking typed
construction, inherited/mutable calls, copied output, domain notifications,
weak-origin promotion/expiry, persistence and final release. The host also
receives a boxed mount, reads and edits its child through receiver-bound
borrows, and checks that dropping the mount destroys the child in the implementation.

The host supplies an observer queue as the construction context and checks
restored notifications with both NCB and JSON. The class derives its saved
schema from `Cell<Extent>` and marks the observer, weak notification source and
caption as runtime fields. The private reader calls the same allocator as
ordinary construction. That allocator binds the new owner's weak notification
source before returning it. The dynamic image exports the class's constructor
table and the monolith imports the same table directly.

The Rust [compatibility task](../../tools/xtask/README.md) builds the
host and plugins independently with selected compiler/panic/LTO/layout policies,
removes targets, and executes a relocated deployment. Its independent peer B
publishes a host-visible marker and acquires A through supplied access. The host
also checks that a conflicting descriptor leaves the shared catalog unchanged.
The [static relocation test](../com-host/tests/build_modes.rs) covers the monolith.
See [qualification](../../docs/abi.md#independent-build-compatibility).

The allocation probe measures observed and unobserved construction separately.
It also runs 10,000 delivered notifications and 10,000 unobserved updates,
checking that unobserved updates allocate nothing.

```sh
cargo run -p neocogi-example-com-host --example event_allocations --features monolith
```
