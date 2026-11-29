"""Test proof registry and compiler selection without installing toolchains."""

from contextlib import redirect_stderr, redirect_stdout
import io
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import run


class RunnerTests(unittest.TestCase):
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
            return subprocess.CompletedProcess(command, 0, output, "")

        with tempfile.TemporaryDirectory() as directory:
            work = Path(directory)
            rustup = work / "rustup"
            with (
                patch.object(run.shutil, "which", return_value=str(rustup)),
                patch.object(run.subprocess, "run", side_effect=query),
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
