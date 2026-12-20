# Rust ownership and borrow probes

Run the probes from the repository root.

```sh
python3 proof/tests/run.py
```

The runner uses installed native Rust stable and Rust 1.85.0 toolchains.
It detects the platform in an empty temporary Rustup home, then lists and runs
exact installed toolchain names in the configured home. It reports missing
toolchains without installing them. A broken installation fails the run after
the other installed compiler has been checked. On a system without rustup,
the runner uses the available `rustc`.

Each command runs with noninteractive input and separate temporary files for
stdout and stderr. Previously visible output appears after the command settles.
The two streams keep their contents, and their interleaving can change.

The runner bounds command execution and cleanup. It terminates the tree on
timeout, interruption during the wait, or root exit with descendants still
running. Linux and macOS use a private process group, covering descendants that
stay in that group. Windows creates each command in a private Job Object and
waits for it to drain before releasing the diagnostic files. This uses Windows 10
or Server 2016 and later, as required by the standard supported Windows Rust
toolchains. The existing native CI jobs run the proof probes and process tests.

`pass.rs` exercises nested receiver-bound references to boxed children, early
release of method arguments, joined worker scopes, and separate transfer and
sharing requirements.
Each `fail/` case marks the source line and diagnostic expected from rustc.
The runner verifies the required case inventory before starting a compiler.
A negative probe requires rustc to exit with status `1` and report the
matching diagnostic at that line. Any other exit status fails the probe
even if the diagnostic matches. The runner parses rustc's LF-delimited UTF-8
JSON and compares primary spans to the expected filesystem path and line.
These probes use standard Rust boxes and references as the reference behavior
for the frozen ABI v4 COM contract. Generated bindings, native pointer provenance,
and C ABI behavior require separate evidence.

The [proof and implementation map](../README.md#find-the-proof-from-the-rust-code)
points to the corresponding Lean statements, generated bindings, and COM
fixtures. [BorrowExamples.lean](../ComProof/BorrowExamples.lean) shows the
receiver and worker traces alongside their Rust examples.

Run the runner regressions with
`python3 -m unittest discover -s proof/tests`.
