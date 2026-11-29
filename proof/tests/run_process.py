"""Run one proof command and dispose of its process tree before reading output."""

import codecs
from contextlib import closing
import errno
import io
import locale
import os
import select
import signal
import subprocess
import sys
import tempfile
import time


CLEANUP_TIMEOUT_SECONDS = 5


class PosixCommand:
    """Keep the session leader unreaped until its process group has been signalled."""

    def __init__(self, argv, *, cwd, env, stdin, stdout, stderr):
        if signal.getsignal(signal.SIGCHLD) != signal.SIG_DFL:
            raise RuntimeError("The proof runner must own child reaping.")
        self.process = subprocess.Popen(
            argv, cwd=cwd, env=env, stdin=stdin, stdout=stdout, stderr=stderr,
            start_new_session=True,
        )
        self.owns_group = True

    def wait_until(self, deadline):
        """Observe exit while the kernel still reserves the leader's PID."""
        pid = self.process.pid
        if sys.platform == "darwin":
            with closing(select.kqueue()) as queue:
                watch = select.kevent(
                    pid, filter=select.KQ_FILTER_PROC, flags=select.KQ_EV_ADD,
                    fflags=select.KQ_NOTE_EXIT,
                )
                try:
                    queue.control([watch], 0, 0)
                except ProcessLookupError:
                    # Darwin may remove an exiting process before we attach.
                    # We still own its unreaped PID.
                    return True
                return bool(queue.control(None, 1, max(0, deadline - time.monotonic())))

        while True:
            try:
                exited = os.waitid(os.P_PID, pid, os.WEXITED | os.WNOHANG | os.WNOWAIT)
            except ChildProcessError:
                self.owns_group = False
                raise
            if exited is not None:
                return True
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                return False
            time.sleep(min(0.02, remaining))

    def finish(self):
        """Stop remaining group members, then reap our direct child."""
        if not self.owns_group:
            raise RuntimeError("Lost ownership of the proof command's process group.")
        self.owns_group = False
        deadline = time.monotonic() + CLEANUP_TIMEOUT_SECONDS
        try:
            os.killpg(self.process.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        except PermissionError as error:
            if sys.platform != "darwin" or error.errno != errno.EPERM:
                raise
            # Darwin skips zombies in killpg and can return EPERM for a group
            # containing only exited processes. The unreaped leader still pins
            # the group ID while we distinguish that from a live member.
            members = subprocess.run(
                ["/bin/ps", "-A", "-o", "pgid=", "-o", "state="], capture_output=True, text=True,
                check=True, timeout=max(0, deadline - time.monotonic()),
            )
            # Apple's ps can report a process-table read error on stderr with exit 0.
            if members.stderr or not members.stdout.strip():
                raise
            group = str(self.process.pid)
            if any(
                pgid == group and not state.startswith("Z")
                for pgid, state in map(str.split, members.stdout.splitlines())
            ):
                raise
        finally:
            # An actual compiler exit remains available after signalling its group.
            status = self.process.wait(timeout=max(0, deadline - time.monotonic()))
        return status


def _wait_and_finish(command, argv, timeout):
    """Preserve the command's primary outcome when cleanup also fails."""
    try:
        if not command.wait_until(time.monotonic() + timeout):
            raise subprocess.TimeoutExpired(argv, timeout)
    except BaseException as failure:
        try:
            command.finish()
        except Exception as cleanup:
            raise failure from cleanup
        raise
    return command.finish()


def _read_capture(file):
    """Read a fixed snapshot even if cleanup could not stop a writer."""
    length = os.fstat(file.fileno()).st_size
    file.seek(0)
    return file.read(length)


def _encoding():
    """Use the same default encoding as subprocess text mode."""
    return "utf-8" if sys.flags.utf8_mode else locale.getpreferredencoding(False)


def _decode_capture(data):
    """Apply the decoding and universal newlines of subprocess text mode."""
    return data.decode(_encoding()).replace("\r\n", "\n").replace("\r", "\n")


def _replay(file, stream):
    """Show previously visible output in chunks, keeping each stream separate."""
    remaining = os.fstat(file.fileno()).st_size
    file.seek(0)
    windows_console = os.name == "nt" and stream.isatty()
    # WindowsConsoleIO expects a complete UTF-8 sequence on every write.
    buffer = None if windows_console else getattr(stream, "buffer", None)
    decoder = None if buffer is not None else codecs.getincrementaldecoder(
        "utf-8" if windows_console else _encoding()
    )(errors="replace")
    if windows_console:
        decoder = io.IncrementalNewlineDecoder(decoder, True)
    stream.flush()
    while remaining and (data := file.read(min(65536, remaining))):
        remaining -= len(data)
        if buffer is not None:
            buffer.write(data)
        else:
            stream.write(decoder.decode(data))
    if buffer is not None:
        buffer.flush()
    else:
        stream.write(decoder.decode(b"", final=True))
        stream.flush()


def run_command(argv, *, cwd, env, timeout, capture_output=False):
    """Run a noninteractive command with separate file-backed diagnostics."""
    if os.name == "nt":
        from windows_process import WindowsCommand
        launch = WindowsCommand
    else:
        launch = PosixCommand

    with (
        open(os.devnull, "rb") as stdin,
        tempfile.TemporaryFile(dir=cwd) as stdout,
        tempfile.TemporaryFile(dir=cwd) as stderr,
    ):
        command = launch(argv, cwd=cwd, env=env, stdin=stdin, stdout=stdout, stderr=stderr)
        try:
            status = _wait_and_finish(command, argv, timeout)
        except subprocess.TimeoutExpired as failure:
            if capture_output:
                failure.output = _read_capture(stdout)
                failure.stderr = _read_capture(stderr)
            raise
        finally:
            if not capture_output:
                _replay(stdout, sys.stdout)
                _replay(stderr, sys.stderr)

        if capture_output:
            return subprocess.CompletedProcess(
                argv, status, _decode_capture(_read_capture(stdout)), _decode_capture(_read_capture(stderr)),
            )
        return subprocess.CompletedProcess(argv, status)
