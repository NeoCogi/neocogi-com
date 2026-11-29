"""Compile the Rust reference probes with the installed supported compilers."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


TESTS = Path(__file__).resolve().parent
TOOLCHAINS = ("stable", "1.85.0")
DISCOVERY_TIMEOUT_SECONDS = 30
COMPILE_TIMEOUT_SECONDS = 60
RUN_TIMEOUT_SECONDS = 30
REQUIRED_FAILURES = (
    "ancestor_move.rs",
    "detached_loan.rs",
    "outer_scope.rs",
    "overlapping_exclusive_loans.rs",
    "read_mutably_borrowed_source.rs",
    "return_guard_loan.rs",
    "return_visitor_loan.rs",
    "send_shared_cell.rs",
    "send_sync_only_owner.rs",
)


def compilers(work, environment):
    """Select installed compilers using Rustup's clean-home host detection."""
    rustup = shutil.which("rustup")
    if rustup is None:
        print("rustup unavailable. Checking the installed rustc.", flush=True)
        rustc = shutil.which("rustc")
        if rustc is None:
            raise SystemExit("No rustc is available.")
        return [[os.path.abspath(rustc)]]
    rustup = os.path.abspath(rustup)

    def query(arguments, env):
        try:
            result = subprocess.run(
                [rustup, *arguments], cwd=work, env=env, capture_output=True, text=True,
                timeout=DISCOVERY_TIMEOUT_SECONDS,
            )
        except subprocess.TimeoutExpired as error:
            raise SystemExit(
                f"rustup {' '.join(arguments)} timed out after {error.timeout}s."
            ) from None
        if result.returncode != 0:
            raise SystemExit(f"rustup {' '.join(arguments)} failed: {result.stderr.strip()}")
        return result.stdout

    # The real home's configured default host can differ from the local platform.
    empty_home = work / "host-detection"
    empty_home.mkdir()
    detected = query(["show"], {**environment, "RUSTUP_HOME": str(empty_home)})
    prefix = "Default host: "
    host = next((line[len(prefix):].strip() for line in detected.splitlines() if line.startswith(prefix)), "")
    if not host:
        raise SystemExit("rustup show did not identify the local host.")

    installed = query(["toolchain", "list"], environment)
    names = {line.split()[0] for line in installed.splitlines() if line.strip()}
    commands = []
    for channel in TOOLCHAINS:
        toolchain = f"{channel}-{host}"
        if toolchain in names:
            commands.append([rustup, "run", toolchain, "rustc"])
        else:
            print(f"Skipping Rust {toolchain}. Toolchain is not installed.", flush=True)
    if not commands:
        raise SystemExit(f"No supported Rust toolchain is installed for {host}.")
    return commands


def failure_cases():
    """Require the named probes before discovering compilers or running a test."""
    directory = TESTS / "fail"
    missing = [name for name in REQUIRED_FAILURES if not (directory / name).is_file()]
    if missing:
        raise SystemExit(f"Missing required Rust proof probes: {', '.join(missing)}")
    return [(source, *expected_failure(source)) for source in sorted(directory.glob("*.rs"))]


def expected_failure(source):
    """Read the one diagnostic marker and its source line."""
    markers = [
        (line, text.split("// ERROR ", 1)[1])
        for line, text in enumerate(source.read_text(encoding="utf-8").splitlines(), 1)
        if "// ERROR " in text
    ]
    if len(markers) != 1:
        raise SystemExit(f"{source.name}: expected one // ERROR marker")
    return markers[0]


def check_rejection(compiler, case, work, environment):
    """Require an ordinary rustc rejection on the annotated expression."""
    source, line, expected = case
    result = subprocess.run(
        compiler + [
            "--edition=2024", "--crate-type=lib", "--emit=metadata",
            "--error-format=json", str(source), "-o", str(work / "fail.rmeta"),
        ],
        cwd=work,
        env=environment,
        capture_output=True,
        text=True,
        timeout=COMPILE_TIMEOUT_SECONDS,
    )
    if result.returncode != 1:
        raise RuntimeError(
            f"{source.name}:{line}: expected rustc rejection (exit 1), "
            f"got {result.returncode}\n{result.stderr}"
        )

    diagnostics = [
        json.loads(message)
        for message in result.stderr.splitlines()
        if message.startswith("{")
    ]
    errors = [
        diagnostic for diagnostic in diagnostics
        if diagnostic["level"] == "error" and diagnostic["spans"]
    ]
    if len(errors) == 1:
        error = errors[0]
        code = (error["code"] or {}).get("code")
        primary_lines = {
            span["line_start"] for span in error["spans"]
            if span["is_primary"] and Path(span["file_name"]) == source
        }
        if line in primary_lines and expected in (code, error["message"]):
            print(f"  {source.name} rejected as expected ({expected})", flush=True)
            return

    observed = "".join(error["rendered"] for error in errors) or result.stderr
    raise RuntimeError(f"{source.name}:{line}: expected {expected}\n{observed}")


def run_probes(compiler, failures, work, environment):
    """Use one exact compiler for the positive and negative controls."""
    executable = work / ("pass.exe" if os.name == "nt" else "pass")
    subprocess.run(
        compiler + ["--version"], cwd=work, env=environment, check=True,
        timeout=COMPILE_TIMEOUT_SECONDS,
    )
    subprocess.run(
        compiler + ["--edition=2024", str(TESTS / "pass.rs"), "-o", str(executable)],
        cwd=work, env=environment, check=True, timeout=COMPILE_TIMEOUT_SECONDS,
    )
    subprocess.run(
        [str(executable)], cwd=work, env=environment, check=True,
        timeout=RUN_TIMEOUT_SECONDS,
    )
    print("  pass.rs compiled and ran", flush=True)
    for case in failures:
        check_rejection(compiler, case, work, environment)
    print(f"  Completed {len(failures)} expected rejections", flush=True)


def main():
    """Run the executable positive case and check all compile-fail cases."""
    failures = failure_cases()
    environment = os.environ.copy()
    environment.pop("RUSTUP_TOOLCHAIN", None)
    environment["RUSTUP_AUTO_INSTALL"] = "0"
    if home := environment.get("RUSTUP_HOME"):
        environment["RUSTUP_HOME"] = os.path.abspath(home)
    errors = []
    with tempfile.TemporaryDirectory(prefix="neocogi-rust-probes-") as temporary:
        work = Path(temporary).resolve()
        for compiler in compilers(work, environment):
            try:
                with tempfile.TemporaryDirectory(dir=work) as compiler_work:
                    run_probes(compiler, failures, Path(compiler_work), environment)
            except Exception as error:
                # A broken compiler or its diagnostics must fail this run
                # without suppressing the checks for the next toolchain.
                errors.append(f"{' '.join(compiler)}: {type(error).__name__}: {error}")
    if errors:
        for error in errors:
            print(error, file=sys.stderr)
        raise SystemExit("Rust proof probes failed.")


if __name__ == "__main__":
    main()
