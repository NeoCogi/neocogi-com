# COM serialization

Reusable `rlib` implementation of the COM serialization formats. NCB is always
included and is the default; there is no feature that disables it. `json` adds our custom lightweight JSON codec to the same plugin. The separate
`nc-serialization` package is the thin native entry point and
always enables both NCB and JSON in its shared library.

```rust
use neocogi_com_sdk::serialization::Limits;
let format = neocogi_com_serialization::ncb::format(Limits::default());
let bytes = format.serialize(&42u32).unwrap();
assert_eq!(format.deserialize::<u32>(&bytes).unwrap(), 42);
```

The `plugin` feature exposes `factory()` for direct access to the selection
service and `plugin_descriptor()` for explicit static registration. The descriptor
accessor returns immutable metadata. To publish it in the host's catalog, pass
it to `RuntimeHandle::register_plugin_descriptor`. The host application enables
`neocogi-com-sdk`'s `runtime` feature and links `neocogi-com-host`.

<!-- checked-example: serialization-registration -->
```rust
use neocogi_com_sdk::{ComArc, NcCopyFromBufferOffset, NcStatus, RuntimeHandle};
use neocogi_com_sdk::serialization::{ISerializationFormatAbi, ISerializationPluginAbi};

fn register_formats(runtime: RuntimeHandle) -> Result<ComArc<ISerializationPluginAbi>, NcStatus> {
    let descriptor = neocogi_com_serialization::plugin_descriptor();
    // SAFETY: Linked plugin code and its immutable descriptor live for the process.
    let plugin = unsafe { runtime.register_plugin_descriptor(descriptor) }?;
    plugin.acquire_root::<ISerializationPluginAbi>()
}

fn select_json(formats: &ComArc<ISerializationPluginAbi>) -> Result<ComArc<ISerializationFormatAbi>, NcStatus> {
    formats.format(NcCopyFromBufferOffset::new(0, b"json")).into_result()
}
```

For recoverable allocation failure, acquire the registered plugin as above.
If the root or selected format cannot be allocated, the call returns
`NC_E_OUT_OF_MEMORY`. You can retry on the same registration or root.
Direct Rust factory helpers use infallible allocation and can abort on refusal.

`default_format()` selects NCB. `json` uses counted containers.
`json-graph` also offers sequence assembly to direct clients. Graph saves
use two passes with both formats. Both options write the same JSON and share
the same reader. Explicit selection returns `NC_E_NOINTERFACE` for unknown
names and for either JSON option when the `json` feature is disabled.

Default features provide the static plugin and owned sessions using `alloc`.
The implementation needs no `std` or runtime API feature. Without default
features, NCB fixed-buffer functions and measurement remain allocation-free and
work with `no_std`. `alloc` adds owned NCB objects; `std` optionally enables SDK
standard-library support; `plugin` supplies static registration. Optional JSON
also works with allocation only.

Failures expose `ISerializationDiagnostics` through COM. Convenience operations
return an owned error with a message, logical field/index path and source location
when available. JSON syntax errors include exact byte offsets and line/column; NCB reports
its exact failure cursor. The JSON parser/writer has no runtime dependencies
beyond the SDK and Rust core/alloc libraries.
Text floats must be finite and preserve their bits, including negative zero.

The [current checkout's format contract](../../docs/contracts/SERIALIZATION_FORMATS.md)
covers value grammar, limits, ownership, diagnostics and the optional graph assembly
interface. Published SDK 0.4.0 uses its [release-tag format contract](https://github.com/NeoCogi/neocogi-com/blob/v0.4.0/docs/contracts/SERIALIZATION_FORMATS.md).

From the SDK checkout, run `cargo xtask stage-serialization ./deploy` to build
and stage the `nc-serialization` plugin. The min-size Cargo profile uses nightly,
rebuilt target std, immediate abort and the platform's size flags. The staging
command writes `libnc-serialization.so`, `libnc-serialization.dylib`, or
`nc-serialization.dll` for the host platform. Both formats are built in and NCB
stays default. Static rlib consumers can omit the `json` feature for NCB alone.
Independent SDK consumers and qualification retain stable compiler support.

`cargo build --profile min-size -p neocogi-com-serialization --features json --example format_costs`
builds `format_costs`, whose
round trips include allocations, copying, parsing and typed construction. The
[deployment configuration](../../.cargo/config.toml)
keeps full host procedural-macro diagnostics while stripping target Debug and
panic location data. JSON numbers use functional numeric formatting, so Debug
stripping cannot alter saved values.
