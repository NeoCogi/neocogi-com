# Repository tasks

`xtask` is an unpublished Rust workspace member. From the checkout, use
`cargo xtask help` to list commands. No Python, Bash, PowerShell, pip packages or
external archive utility is required by the task runner.

Maintainers publish using the dedicated [release procedure](../../docs/guides/RELEASING.md).

| Command | Checks |
| --- | --- |
| `cargo test -p xtask --locked` | Driver regressions, real harness admission, archive extraction and report failures |
| `cargo xtask workspace` | Locked graphs, complete unpublished integration ownership, SDK/host dependency direction, codec-free host runtime graph, and a compiler-free no-default consumer |
| `cargo xtask quality` | Formatting, strict Clippy, allocation modes, ABI snippets, Markdown links and strict rustdoc |
| `cargo xtask markdown` | Local Markdown files and heading anchors; external links are not fetched |
| `cargo xtask msrv` | Rust 1.85 checks, library tests, exact semantic integration cases and feature boundaries |
| `cargo xtask stage-serialization DIRECTORY` | Build the min-size codec plugin and stage it under its deployed native filename |
| `cargo xtask packages` | Eight archives, shipped tests/docs, linked host consumers, downstream COM, and the independent host/plugin tutorial on Rust 1.85 |
| `cargo xtask abi-32` | Core and native-C tests for `NC_COM_32_BIT_TARGET`, defaulting to `i686-unknown-linux-gnu` |
| `cargo xtask compatibility --suite linked` | Native C/ABI checks, native getter origin on Linux GNU/macOS/Windows, relocated host-owned test executables and independent plugins |
| `cargo xtask compatibility --suite cross-version` | Stable host/nightly implementations and the reverse direction |
| `cargo xtask compatibility --suite build-flags` | Both cross-version rows plus release panic/LTO variations |
| `cargo xtask compatibility --suite safety` | Miri ownership, raw-storage and compiler-budget cases |
| `cargo xtask compatibility --suite address` | AddressSanitizer host/plugin execution |
| `cargo xtask compatibility --suite thread` | ThreadSanitizer host/plugin execution |
| `cargo xtask compatibility --suite sanitizers` | Both sanitizer workloads sequentially |

Rustup must have the selected toolchains/components installed. Quality uses
stable rustfmt/Clippy; MSRV and archives use `1.85.0`; compiler variations use
stable/nightly; Miri needs nightly Miri and sanitizer builds need nightly
`rust-src`. Sanitizers currently execute only on `x86_64-unknown-linux-gnu`.
Native checks still require the platform C compiler and linker; 32-bit checks
also require the selected target and matching native multilib support.
`cargo fetch --locked` primes registry inputs for offline archive verification.

The checkout lock uses a newer `trybuild` that copies only inherited workspace
dependencies into its UI projects. That test harness requires Rust 1.88.
`cargo xtask msrv` generates a separate lock in its temporary copy so Cargo
can select a compatible harness for Rust 1.85. Run the MSRV check once with
registry access before repeating it offline. The SDK crates do not depend
on the UI harness.

Checkout-only IDL and inspector suites belong to the unpublished
[`neocogi-tooling-tests`](../../tests/tooling/README.md) owner. Their source and
fixture paths stay intact, while public packages disable integration discovery.
Workspace qualification derives the expected targets from those source files,
so disabling public discovery cannot silently remove a new or existing test.

The floor/archive library phases require named imported-implementation and independent
SharedSources consumer execution. The latter checks legal weak/underscore IDL
names through imports, qualified types and real COM calls across independently
generated bindings. Existing complete library runs supply this evidence; adding
the required name does not add another complete or exact consumer run. Ignored,
missing or similarly named cases cannot satisfy either requirement.

Run ordinary multi-package `cargo package` and the final publish dry-run online.
Cargo 1.97.1 and 1.98.1 can fail offline verification of staged dependencies with
external dev-dependencies with an internal `no hash listed` error. A minimal
two-package reproduction passes normally and fails offline after adding a `syn`
dev-dependency. This is separate from archive completeness: `packages` creates
archives offline with `--no-verify`, then independently builds and tests their
extracted contents on Rust 1.85. It does not replace the online release dry-run.

Tasks invoke argument vectors directly and never evaluate shell commands. The
runner removes ambient compiler/profile/loader overrides, retains tool discovery
and registry credentials, and forces `RUST_TEST_THREADS=1` for every child.
Cargo uses its normal build parallelism and honors a caller's `CARGO_BUILD_JOBS`;
the checkout and CI impose no build-job cap. Task commands run sequentially,
and compiler-spawning test cases use one thread. CI has four jobs total.

Compiler and documentation flags/executable selectors include their ordinary,
encoded and supported `CARGO_BUILD_*` spellings. Output-directory aliases and
ambient warning-level policy are removed too; each task owns those settings.
Strict documentation selects `-D warnings -D missing-docs` through Cargo's encoded
flag source, which takes precedence over ordinary flags and Cargo flag settings.
Driver regressions observe the actual Runner/Cargo diagnostic and exercise native
Rustdoc executable sentinels, valid docs, and owned output paths. They do not
assume every removed selector was a separate demonstrated lint bypass.

This policy retains ordinary OS discovery and registry/auth inputs. It trusts
PATH, the installed toolchains and Cargo configuration; it is not a sandbox for
hostile config files or a promise to replace every configured compiler executable.

The checkout's ordinary `cargo build --profile min-size` owns all deployment
settings and follows the `nightly` channel. Qualification runs stable/Rust 1.85 against
source copies in system temporary storage, outside checkout Cargo configuration
discovery. Those small source trees omit `.cargo` and the checkout toolchain pin.
Their temporary parent is canonicalized before the source owner is created, so
the owner, Cargo patch paths and child working directories share one spelling.
This prevents aliases such as macOS `/var` and `/private/var` from producing
duplicate SDK package identities in a consumer lockfile.
The canonical temporary parent must be outside the checkout. Select a different
parent through `TMPDIR` on Unix or `TMP` or `TEMP` on Windows if necessary.
Archive verification creates its extracted sources under the same admitted parent.
On Windows, canonical source parents use an equivalent ordinary Win32 spelling
when available. Extended paths remain intact when simplification would change
their meaning. This keeps canonical aliases resolved without forcing `\\?\`
names into child temporary directories and MSVC linker inputs. A native Windows
driver regression builds a DLL below the inherited temporary root, including
spaces and Unicode; the full loader policy fixture remains required in CI.
Large artifacts and task work stay below `target/xtask-work` on the checkout's
filesystem. Both source and output owners are retired before success; sources
remain alive while tests use embedded manifest paths. Copied fixtures exclude
build outputs, Git data and private plans/reviews. Copied source and archive
workspaces exclude their `target` and `tmp` subtrees from
workspace membership. The runner points `TMPDIR`, `TMP` and `TEMP` to the source
tree's `tmp` so generated Cargo projects, including a fresh Miri sysroot build, remain independent
of every enclosing workspace during Cargo's ancestor search.
Independently built native roles are copied and cleaned before relocated
execution. Task-owned sources/targets are explicitly retired before success;
failure unwinding also attempts cleanup. Interrupted processes can leave scratch;
`cargo clean` removes its disk outputs. Let running tasks finish before cleaning.

Archive verification extracts with Rust gzip/tar libraries into a workspace
containing only archive members and generated consumers, without shared package
metadata. SDK patches point exclusively at extracted siblings. The authoritative
strings/bytes example and its schema are copied from the checkout as consumer
inputs; no checkout SDK code supplies an archive dependency. The getting-started
host and plugin are copied with their common schema and built as separate projects
against those same extracted SDKs. Cargo reports their actual native artifacts;
qualification checks the real call, overflow status, and inspector dump/check.
Cargo selects each extracted package's supported tests and doctests through ordinary `cargo test`;
the gate does not issue unsupported cdylib-only doctest operations. Both named
IDL consumer tests must actually execute successfully. All three native CI platforms run this archive/tutorial gate.

Compatibility accepts `--report PATH`. Relative paths belong to the caller's
working directory. Receipts record the selected compiler/panic/LTO policies,
nonempty exact and complete test execution, and SHA-256 of relocated host test
executables. Native sample staging selects the files Cargo reports for the expected
manifest, target kind and source, then verifies the copy under its deployment name.
A new invocation writes `running` before validating or copying its
checkout, including when the binary's original checkout no longer exists, then
`passed` only after every selected case and source teardown finish; failures
write `failed`, retaining completed cases. An interruption leaves `running`,
which is never success. Exit status is authoritative even if output contains a
success marker. Missing components, artifacts, cases and unsupported native
execution fail rather than silently skipping work.

The archive gate links its host from the extracted Rust 1.85 packages. Repeated
initialization, registration and real COM calls must observe the same catalog.
