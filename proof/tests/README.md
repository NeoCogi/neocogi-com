# Rust ownership and loan probes

Run the probes from the repository root.

```sh
python3 proof/tests/run.py
```

The runner uses installed native Rust stable and Rust 1.85.0 toolchains.
It detects the platform in an empty temporary Rustup home, then lists and runs
exact installed toolchain names in the configured home. It reports missing
toolchains without installing them. A broken installation fails the run after
the other installed compiler has been checked. Subprocess calls for discovery,
compilation, and positive execution use bounded timeouts so a stalled toolchain
cannot prevent checking the next installed compiler. On a system without rustup, it
uses the available `rustc`. Compilation and execution use a temporary directory.

`pass.rs` exercises receiver-bound boxed child loans, a visit under a field
guard, joined worker scopes, and separate transfer and sharing requirements.
Each `fail/` case marks the source line and diagnostic expected from rustc.
The runner verifies the required case inventory before starting a compiler.
A negative probe requires rustc to exit with status `1` and report the
matching diagnostic at that line. Any other exit status fails the probe
even if the diagnostic matches.
These probes use standard Rust boxes and references as the reference behavior
for the ABI v4 WIP COM contract. Generated bindings, native pointer provenance,
and C ABI behavior require separate evidence.

The [proof and implementation map](../README.md#find-the-proof-from-the-rust-code)
points to the corresponding Lean statements, generated bindings, and COM
fixtures. [BorrowExamples.lean](../ComProof/BorrowExamples.lean) shows the
receiver and worker traces alongside their Rust examples.

Run the runner regressions with
`python3 -m unittest discover -s proof/tests`.
