"""Test compiler selection and proof evidence without installing toolchains."""

from contextlib import redirect_stderr, redirect_stdout
import io
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import run


def compiler_error(source, line):
    """A rustc JSON diagnostic with one primary span on the expected line."""
    return {
        "level": "error", "code": {"code": "E0505"},
        "message": "cannot move out of a borrowed value", "rendered": "error[E0505]",
        "spans": [{"file_name": str(source), "line_start": line, "is_primary": True}],
    }


class RunnerTests(unittest.TestCase):
    def test_negative_probe_requires_ordinary_exit(self):
        source = run.TESTS / "fail" / "ancestor_move.rs"
        line, expected = run.expected_failure(source)
        case = (source, line, expected)
        matching = json.dumps(compiler_error(source, line)).encode("utf-8")
        for status, stderr in [(0, matching), (101, matching), (-15, matching), (101, b"{invalid UTF-8 \xff")]:
            with self.subTest(status=status, stderr=stderr):
                result = subprocess.CompletedProcess(["rustc"], status, b"", stderr)
                with patch.object(run, "run_command", return_value=result):
                    with self.assertRaisesRegex(RuntimeError, rf"got {status}") as error:
                        run.check_rejection(result.args, case, source.parent, {})
                self.assertIn(stderr.decode("utf-8", errors="replace"), str(error.exception))

    def test_ordinary_exit_requires_diagnostic_evidence(self):
        source = run.TESTS / "fail" / "ancestor_move.rs"
        line, expected = run.expected_failure(source)
        diagnostic = compiler_error(source, line)
        matching = json.dumps(diagnostic)
        footer = json.dumps({"level": "error", "spans": [], "message": "aborting due to 1 previous error"})
        message = "lifetime may not live long enough"
        uncoded = json.dumps(dict(diagnostic, code=None, message=message))
        secondary_only = json.dumps(dict(diagnostic, spans=[dict(diagnostic["spans"][0], is_primary=False)]))
        cases = [
            ("coded with footer", expected, line, matching + "\n" + footer, None),
            ("exact uncoded message", message, line, uncoded, None),
            ("wrong code", "E0277", line, matching, RuntimeError),
            ("inexact message", "lifetime", line, uncoded, RuntimeError),
            ("wrong file", expected, line, json.dumps(compiler_error(source.with_name("other.rs"), line)), RuntimeError),
            ("wrong line", expected, line + 1, matching, RuntimeError),
            ("secondary span", expected, line, secondary_only, RuntimeError),
            ("extra error", expected, line, matching + "\n" + matching, RuntimeError),
            ("malformed JSON", expected, line, "{invalid json", json.JSONDecodeError),
        ]
        for name, expected, line, stderr, failure in cases:
            with self.subTest(name=name):
                result = subprocess.CompletedProcess(["rustc"], 1, b"", stderr.encode("utf-8"))
                case = (source, line, expected)
                with patch.object(run, "run_command", return_value=result), redirect_stdout(io.StringIO()) as output:
                    if failure:
                        with self.assertRaises(failure):
                            run.check_rejection(result.args, case, source.parent, {})
                    else:
                        run.check_rejection(result.args, case, source.parent, {})
                        self.assertIn("rejected as expected", output.getvalue())

    def test_diagnostic_records_use_utf8_and_byte_lf(self):
        filename = "directory\u2028name/ancestor_move.rs"
        source = Path(filename if os.name == "nt" else os.fsdecode(filename.encode("utf-8")))
        matching = json.dumps(compiler_error(filename, 7), ensure_ascii=False).encode("utf-8")
        for stderr in (matching, b"rustup notice\r\n" + matching + b"\r\n"):
            with self.subTest(stderr=stderr):
                result = subprocess.CompletedProcess(["rustc"], 1, b"", stderr)
                with patch.object(run, "run_command", return_value=result), redirect_stdout(io.StringIO()) as output:
                    run.check_rejection(result.args, (source, 7, "E0505"), source.parent, {})
                self.assertIn("rejected as expected", output.getvalue())

        result = subprocess.CompletedProcess(["rustc"], 1, b"", b'{"message":"\xff"}\n' + matching)
        with patch.object(run, "run_command", return_value=result), self.assertRaises(UnicodeDecodeError):
            run.check_rejection(result.args, (source, 7, "E0505"), source.parent, {})

    @unittest.skipIf(os.name == "nt", "POSIX filesystem encoding test")
    def test_rustc_path_round_trips_utf8_under_ascii_filesystem_encoding(self):
        filename = "café/ancestor_move.rs"
        source = Path("caf\udcc3\udca9/ancestor_move.rs")
        stderr = json.dumps(compiler_error(filename, 7), ensure_ascii=False).encode("utf-8")
        result = subprocess.CompletedProcess(["rustc"], 1, b"", stderr)

        def ascii_fsdecode(data):
            return data.decode("ascii", errors="surrogateescape")

        with (
            patch.object(run, "run_command", return_value=result),
            patch.object(os, "fsdecode", side_effect=ascii_fsdecode),
            redirect_stdout(io.StringIO()) as output,
        ):
            run.check_rejection(result.args, (source, 7, "E0505"), source.parent, {})
        self.assertIn("rejected as expected", output.getvalue())

    def test_abnormal_exit_still_runs_the_other_compiler(self):
        compilers = [["rustup", "run", "stable", "rustc"], ["rustup", "run", "1.85.0", "rustc"]]
        source = run.TESTS / "fail" / "ancestor_move.rs"
        line, expected = run.expected_failure(source)
        case = (source, line, expected)
        stderr = json.dumps(compiler_error(source, line)).encode("utf-8")
        negative_compilers = []

        def probe(command, **options):
            if "--error-format=json" not in command:
                return subprocess.CompletedProcess(command, 0)
            negative_compilers.append(command[:4])
            status = 101 if command[:4] == compilers[0] else 1
            return subprocess.CompletedProcess(command, status, b"", stderr)

        with (
            patch.object(run, "compilers", return_value=compilers),
            patch.object(run, "failure_cases", return_value=[case]),
            patch.object(run, "run_command", side_effect=probe),
            redirect_stdout(io.StringIO()) as output,
            redirect_stderr(io.StringIO()) as errors,
        ):
            with self.assertRaisesRegex(SystemExit, "proof probes failed"):
                run.main()
        self.assertEqual(negative_compilers, compilers)
        self.assertEqual(output.getvalue().count("Completed 1 expected rejections"), 1)
        self.assertIn("rustup run stable rustc: RuntimeError:", errors.getvalue())
        self.assertIn("got 101", errors.getvalue())

    def test_detected_host_controls_selection(self):
        # The configured home's default differs from the local Rustup platform.
        environment = {"RUSTUP_HOME": "/configured", "RUSTUP_AUTO_INSTALL": "0"}
        native = "x86_64-unknown-linux-gnu"
        foreign = "aarch64-unknown-linux-gnu"

        def query(command, *, cwd, env, **options):
            self.assertEqual(cwd, work)
            self.assertEqual(env["RUSTUP_AUTO_INSTALL"], "0")
            if command[1:] == ["show"]:
                self.assertEqual(list(Path(env["RUSTUP_HOME"]).iterdir()), [])
                host = foreign if env["RUSTUP_HOME"] == "/configured" else native
                output = f"Default host: {host}\n"
            else:
                self.assertEqual(command[1:], ["toolchain", "list"])
                self.assertEqual(env, environment)
                output = f"stable-{foreign} (default)\n1.85.0-{native}\n"
            return subprocess.CompletedProcess(command, 0, output.encode("ascii"), b"")

        with tempfile.TemporaryDirectory() as directory:
            work = Path(directory)
            rustup = work / "rustup"
            with (
                patch.object(run.shutil, "which", return_value=str(rustup)),
                patch.object(run, "run_command", side_effect=query),
                redirect_stdout(io.StringIO()),
            ):
                self.assertEqual(
                    run.compilers(work, environment),
                    [[str(rustup), "run", f"1.85.0-{native}", "rustc"]],
                )

    def test_missing_probes_fail_before_compiler_discovery(self):
        for names in ((), run.REQUIRED_FAILURES[1:]):
            with tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                (root / "fail").mkdir()
                for name in names:
                    (root / "fail" / name).write_text("// ERROR E0000\n", encoding="utf-8")
                with patch.object(run, "TESTS", root), patch.object(run, "compilers") as compilers:
                    with self.assertRaisesRegex(SystemExit, "ancestor_move.rs"):
                        run.main()
                    compilers.assert_not_called()

    def test_broken_compiler_still_checks_the_other(self):
        commands = [["rustup", "run", "stable", "rustc"], ["rustup", "run", "1.85.0", "rustc"]]
        for malformed in (ValueError, KeyError, TypeError, AttributeError):
            diagnostic = malformed("invalid compiler diagnostic")
            with (
                self.subTest(failure=malformed),
                patch.object(run, "compilers", return_value=commands),
                patch.object(run, "run_probes", side_effect=[diagnostic, None]) as probes,
                redirect_stderr(io.StringIO()) as errors,
            ):
                with self.assertRaisesRegex(SystemExit, "proof probes failed"):
                    run.main()
                self.assertEqual([call.args[0] for call in probes.call_args_list], commands)
                self.assertNotEqual(probes.call_args_list[0].args[2], probes.call_args_list[1].args[2])
                self.assertIn("invalid compiler diagnostic", errors.getvalue())

    def test_stalled_compiler_still_checks_the_other(self):
        compilers = [["rustup", "run", "stable", "rustc"], ["rustup", "run", "1.85.0", "rustc"]]
        source = run.TESTS / "fail" / "ancestor_move.rs"
        line, expected = run.expected_failure(source)
        case = (source, line, expected)
        stderr = json.dumps(compiler_error(source, line)).encode("utf-8")
        second_steps = []

        def probe(command, **options):
            self.assertIsNotNone(options.get("timeout"))
            if command[:4] == compilers[0]:
                raise subprocess.TimeoutExpired(command, options["timeout"]) from RuntimeError("job cleanup expired")
            second_steps.append(command)
            if "--error-format=json" in command:
                return subprocess.CompletedProcess(command, 1, b"", stderr)
            return subprocess.CompletedProcess(command, 0)

        with (
            patch.object(run, "compilers", return_value=compilers),
            patch.object(run, "failure_cases", return_value=[case]),
            patch.object(run, "run_command", side_effect=probe),
            redirect_stdout(io.StringIO()) as output,
            redirect_stderr(io.StringIO()) as errors,
        ):
            with self.assertRaisesRegex(SystemExit, "proof probes failed"):
                run.main()
        self.assertEqual(len(second_steps), 4)
        self.assertIn("pass.rs compiled and ran", output.getvalue())
        self.assertIn("Completed 1 expected rejections", output.getvalue())
        self.assertIn("rustup run stable rustc: TimeoutExpired:", errors.getvalue())
        self.assertIn("job cleanup expired", errors.getvalue())

    def test_discovery_timeout_identifies_command(self):
        for failing_args in (["show"], ["toolchain", "list"]):
            with self.subTest(failing_args=failing_args), tempfile.TemporaryDirectory() as directory:
                work = Path(directory)
                rustup = work / "rustup"

                def query(command, *, timeout=None, **options):
                    self.assertEqual(timeout, run.DISCOVERY_TIMEOUT_SECONDS)
                    if command[1:] == failing_args:
                        raise subprocess.TimeoutExpired(command, timeout)
                    return subprocess.CompletedProcess(command, 0, b"Default host: x86_64-unknown-linux-gnu\n", b"")

                with (
                    patch.object(run.shutil, "which", return_value=str(rustup)),
                    patch.object(run, "run_command", side_effect=query),
                ):
                    with self.assertRaisesRegex(
                        SystemExit,
                        rf"rustup {' '.join(failing_args)} timed out after {run.DISCOVERY_TIMEOUT_SECONDS}s",
                    ):
                        run.compilers(work, {})
