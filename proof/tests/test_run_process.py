"""Exercise command ownership with real subprocesses and file output."""

import _thread
from contextlib import redirect_stderr, redirect_stdout
import errno
import io
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from unittest.mock import Mock, patch

import run
import run_process
from run_process import run_command


FIXTURE = str(Path(__file__).resolve())


def _await_file(path):
    """Wait for a fixture process to prove that it started."""
    end = time.monotonic() + 5
    while not path.exists():
        if time.monotonic() >= end:
            raise RuntimeError(f"Missing fixture readiness file {path.name}.")
        time.sleep(0.02)


def _ready(role):
    """Publish a complete PID so the root can exit as soon as it observes readiness."""
    pending = Path(f"{role}.tmp")
    pending.write_text(str(os.getpid()), encoding="ascii")
    pending.replace(f"{role}.pid")


def _fixture(role):
    """Create a finite test tree whose children inherit both output files."""
    if role == "nested":
        result = run_command(
            [sys.executable, "-c", "import sys; sys.stdout.buffer.write(b'inside nested job\\n')"],
            cwd=Path.cwd(), env=os.environ.copy(), timeout=5, capture_output=True,
        )
        result.check_returncode()
        sys.stdout.buffer.write(result.stdout)
        return 0
    if role == "grandchild":
        print("grandchild stdout", flush=True)
        print("grandchild stderr", file=sys.stderr, flush=True)
        _ready(role)
    elif role == "child":
        subprocess.Popen(
            [sys.executable, "-B", FIXTURE, "grandchild"], stdout=sys.stdout, stderr=sys.stderr,
        )
        _ready(role)
    else:
        subprocess.Popen(
            [sys.executable, "-B", FIXTURE, "child"], stdout=sys.stdout, stderr=sys.stderr,
        )
        _await_file(Path("grandchild.pid"))
        _await_file(Path("child.pid"))
        print("root stdout", flush=True)
        print("root stderr", file=sys.stderr, flush=True)
        if role == "early":
            return 1

    # Bound the helpers themselves in case the runner regresses.
    time.sleep(8)
    return 0


def _alive(pid):
    """Observe liveness without signalling a process selected by a numeric PID."""
    if os.name == "nt":
        import ctypes as c
        from ctypes import wintypes as w

        kernel = c.WinDLL("kernel32", use_last_error=True)
        kernel.OpenProcess.argtypes = (w.DWORD, w.BOOL, w.DWORD)
        kernel.OpenProcess.restype = w.HANDLE
        kernel.WaitForSingleObject.argtypes = (w.HANDLE, w.DWORD)
        kernel.WaitForSingleObject.restype = w.DWORD
        kernel.CloseHandle.argtypes = (w.HANDLE,)
        kernel.CloseHandle.restype = w.BOOL
        handle = kernel.OpenProcess(0x100000, False, pid)  # SYNCHRONIZE
        if not handle:
            if c.get_last_error() == 87:  # ERROR_INVALID_PARAMETER: no such process
                return False
            raise c.WinError(c.get_last_error())
        try:
            state = kernel.WaitForSingleObject(handle, 0)
            if state not in (0, 258):
                raise c.WinError(c.get_last_error())
            return state == 258
        finally:
            kernel.CloseHandle(handle)

    output = subprocess.run(
        ["ps", "-o", "stat=", "-p", str(pid)], capture_output=True, text=True, timeout=2,
    )
    state = output.stdout.strip()
    return bool(state) and state[0] not in "XZ"


class ProcessTests(unittest.TestCase):
    def assert_tree_stopped(self, work):
        """Require both descendant IDs and distinguish terminated Unix zombies."""
        for role in ("child", "grandchild"):
            pid = int((work / f"{role}.pid").read_text(encoding="ascii"))
            end = time.monotonic() + 2
            while _alive(pid):
                if time.monotonic() >= end:
                    self.fail(f"{role} {pid} was still running after command cleanup")
                time.sleep(0.02)

    def test_timeout_stops_tree_and_captures_both_streams(self):
        first = [sys.executable, "-B", FIXTURE, "stall"]
        second = ["working compiler"]
        source = run.TESTS / "fail" / "ancestor_move.rs"
        line, expected = run.expected_failure(source)
        diagnostic = json.dumps({
            "level": "error", "code": {"code": expected},
            "message": "cannot move out of a borrowed value",
            "spans": [{"is_primary": True, "file_name": str(source), "line_start": line}],
        }).encode("utf-8")
        expired = []
        second_steps = []

        def invoke(argv, **options):
            if argv[:len(first)] == first:
                started = time.monotonic()
                try:
                    return run_command(argv, **{**options, "capture_output": True, "timeout": 3})
                except subprocess.TimeoutExpired as error:
                    self.assertLess(time.monotonic() - started, 7)
                    self.assertEqual(error.cmd, first + ["--version"])
                    self.assertIn(b"root stdout", error.stdout)
                    self.assertIn(b"grandchild stderr", error.stderr)
                    self.assert_tree_stopped(options["cwd"])
                    expired.append(options["cwd"])
                    raise

            second_steps.append(argv)
            if "--error-format=json" in argv:
                return subprocess.CompletedProcess(argv, 1, b"", diagnostic)
            return subprocess.CompletedProcess(argv, 0)

        with (
            patch.object(run, "compilers", return_value=[first, second]),
            patch.object(run, "failure_cases", return_value=[(source, line, expected)]),
            patch.object(run, "run_command", side_effect=invoke),
            redirect_stdout(io.StringIO()) as stdout,
            redirect_stderr(io.StringIO()) as stderr,
        ):
            with self.assertRaisesRegex(SystemExit, "Rust proof probes failed"):
                run.main()
        self.assertEqual(len(expired), 1, stderr.getvalue())
        self.assertFalse(expired[0].exists())
        self.assertEqual(len(second_steps), 4)
        self.assertIn("Completed 1 expected rejections", stdout.getvalue())
        self.assertIn("TimeoutExpired:", stderr.getvalue())

    def test_early_exit_stops_descendants_and_keeps_root_status(self):
        with tempfile.TemporaryDirectory() as directory:
            work = Path(directory)
            result = run_command(
                [sys.executable, "-B", FIXTURE, "early"],
                cwd=work, env=os.environ.copy(), timeout=5, capture_output=True,
            )
            self.assertEqual(result.returncode, 1, result.stderr)
            self.assertIn(b"root stderr", result.stderr)
            self.assertIn(b"grandchild stdout", result.stdout)
            self.assert_tree_stopped(work)
        self.assertFalse(work.exists())

    def test_interrupt_cleans_up_owned_tree(self):
        with tempfile.TemporaryDirectory() as directory:
            work = Path(directory)
            cancelled = threading.Event()

            def interrupt_after_ready():
                while not cancelled.wait(0.02):
                    if all((work / f"{role}.pid").exists() for role in ("child", "grandchild")):
                        if os.name == "nt":
                            _thread.interrupt_main()
                        else:
                            signal.pthread_kill(threading.main_thread().ident, signal.SIGINT)
                        return

            sender = threading.Thread(target=interrupt_after_ready)
            sender.start()
            try:
                with self.assertRaises(KeyboardInterrupt):
                    run_command(
                        [sys.executable, "-B", FIXTURE, "stall"],
                        cwd=work, env=os.environ.copy(), timeout=5, capture_output=True,
                    )
            finally:
                cancelled.set()
                sender.join()
            self.assert_tree_stopped(work)
        self.assertFalse(work.exists())

    def test_arguments_capture_and_failure_replay(self):
        program = (
            "import os, sys, unicodedata; "
            "assert sys.stdin.read() == ''; "
            "assert sys.argv[1] == os.environ['PROOF_ARGUMENT']; "
            "assert unicodedata.normalize('NFC', os.path.basename(os.getcwd())) == sys.argv[1]; "
            "sys.stdout.buffer.write(b'stdout\\r\\n'); "
            "sys.stderr.buffer.write(b'stderr\\r\\n'); sys.exit(int(sys.argv[2]))"
        )
        directory_name = "proof é space"
        with tempfile.TemporaryDirectory() as directory:
            work = Path(directory) / directory_name
            work.mkdir()
            env = {**os.environ, "PROOF_ARGUMENT": directory_name}
            # Windows exit code 259 is also the GetExitCodeProcess STILL_ACTIVE constant.
            code = 259 if os.name == "nt" else 1
            argv = [sys.executable, "-c", program, directory_name, str(code)]
            result = run_command(argv, cwd=work, env=env, timeout=5, capture_output=True)
            self.assertEqual((result.returncode, result.stdout, result.stderr), (code, b"stdout\r\n", b"stderr\r\n"))
            result = run_command(
                [sys.executable, "-c", "pass"], cwd=work, env=env, timeout=5, capture_output=True,
            )
            self.assertEqual(result.returncode, 0)
            with redirect_stdout(io.StringIO()) as stdout, redirect_stderr(io.StringIO()) as stderr:
                result = run_command(argv, cwd=work, env=env, timeout=5)
                self.assertEqual(result.returncode, code)
                self.assertEqual(stdout.getvalue(), "stdout\r\n")
                self.assertEqual(stderr.getvalue(), "stderr\r\n")

    @unittest.skipIf(os.name == "nt", "POSIX process group test")
    def test_darwin_group_permission_error_checks_for_live_members(self):
        for state in ("Z", "R", "E", None):
            with self.subTest(state=state):
                process = Mock(pid=432)
                process.wait.return_value = 1

                def inspect(argv, **_):
                    process.wait.assert_not_called()
                    if state is None:
                        return subprocess.CompletedProcess(argv, 0, stdout="", stderr="Failure calling sysctl")
                    return subprocess.CompletedProcess(argv, 0, stdout=f" 432 Z\n 123 R\n 432 {state}\n", stderr="")

                with (
                    patch.object(run_process.sys, "platform", "darwin"),
                    patch.object(run_process.subprocess, "Popen", return_value=process),
                    patch.object(run_process.os, "killpg", side_effect=PermissionError(errno.EPERM, "killpg")),
                    patch.object(run_process.subprocess, "run", side_effect=inspect) as listing,
                ):
                    command = run_process.PosixCommand([], cwd=None, env=None, stdin=None, stdout=None, stderr=None)
                    if state == "Z":
                        self.assertEqual(command.finish(), 1)
                    else:
                        with self.assertRaises(PermissionError):
                            command.finish()
                listing.assert_called_once()
                process.wait.assert_called_once()

    def test_windows_console_replay_keeps_utf8_characters_whole(self):
        console = io.StringIO()
        console.isatty = lambda: True
        console.buffer = io.BytesIO()
        text = "a" * 65535 + "é" + "b\n"
        with tempfile.TemporaryFile() as output:
            output.write(text.replace("\n", "\r\n").encode("utf-8"))
            output.flush()
            with patch.object(run_process.os, "name", "nt"):
                run_process._replay(output, console)
        self.assertEqual(console.getvalue(), text)
        self.assertEqual(console.buffer.getvalue(), b"")

    @unittest.skipUnless(os.name == "nt", "Windows Job Object test")
    def test_windows_nested_job_and_refused_launch(self):
        import windows_process as native

        with tempfile.TemporaryDirectory() as directory:
            work = Path(directory)
            result = run_command(
                [sys.executable, "-B", FIXTURE, "nested"],
                cwd=work, env=os.environ.copy(), timeout=8, capture_output=True,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(result.stdout, b"inside nested job\n")

            real_attributes = native._launch_attributes
            with patch.object(native, "_launch_attributes", lambda handles, job: real_attributes(handles, None)):
                with self.assertRaisesRegex(OSError, "Set process launch attribute|Create process in job"):
                    run_command(
                        [sys.executable, "-c", "from pathlib import Path; Path('executed').touch()"],
                        cwd=work, env=os.environ.copy(), timeout=5,
                    )
            self.assertFalse((work / "executed").exists())


if __name__ == "__main__":
    sys.exit(_fixture(sys.argv[1]))
