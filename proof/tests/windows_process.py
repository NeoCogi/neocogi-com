"""Launch a proof command inside a private Windows Job Object."""

from contextlib import contextmanager, ExitStack
import ctypes as c
from ctypes import wintypes as w
import math
import msvcrt
import os
import subprocess
import time

from run_process import CLEANUP_TIMEOUT_SECONDS


_HANDLE_LIST = 0x00020002
_JOB_LIST = 0x0002000D
_STARTF_USESTDHANDLES = 0x100
_EXTENDED_STARTUPINFO_PRESENT = 0x00080000
_CREATE_UNICODE_ENVIRONMENT = 0x400
_DUPLICATE_SAME_ACCESS = 2
_KILL_ON_JOB_CLOSE = 0x2000
_BASIC_ACCOUNTING = 1
_EXTENDED_LIMIT = 9
_INSUFFICIENT_BUFFER = 122
_WAIT_TIMEOUT = 258


class _StartupInfo(c.Structure):
    """Standard Win32 launch information, including the three standard handles."""

    _fields_ = [
        ("cb", w.DWORD), ("lpReserved", w.LPWSTR), ("lpDesktop", w.LPWSTR),
        ("lpTitle", w.LPWSTR), ("dwX", w.DWORD), ("dwY", w.DWORD),
        ("dwXSize", w.DWORD), ("dwYSize", w.DWORD), ("dwXCountChars", w.DWORD),
        ("dwYCountChars", w.DWORD), ("dwFillAttribute", w.DWORD),
        ("dwFlags", w.DWORD), ("wShowWindow", w.WORD), ("cbReserved2", w.WORD),
        ("lpReserved2", c.POINTER(w.BYTE)), ("hStdInput", w.HANDLE),
        ("hStdOutput", w.HANDLE), ("hStdError", w.HANDLE),
    ]


class _StartupInfoEx(c.Structure):
    """Standard launch information extended with the handle and job lists."""

    _fields_ = [("info", _StartupInfo), ("attributes", c.c_void_p)]


class _ProcessInformation(c.Structure):
    """Owned process and primary thread handles returned by CreateProcessW."""

    _fields_ = [
        ("process", w.HANDLE), ("thread", w.HANDLE),
        ("pid", w.DWORD), ("thread_id", w.DWORD),
    ]


class _BasicLimits(c.Structure):
    """Win32 job limit buffer. Only LimitFlags is set by the runner."""

    _fields_ = [
        ("PerProcessUserTimeLimit", c.c_longlong), ("PerJobUserTimeLimit", c.c_longlong),
        ("LimitFlags", w.DWORD), ("MinimumWorkingSetSize", c.c_size_t),
        ("MaximumWorkingSetSize", c.c_size_t), ("ActiveProcessLimit", w.DWORD),
        ("Affinity", c.c_size_t), ("PriorityClass", w.DWORD), ("SchedulingClass", w.DWORD),
    ]


class _ExtendedLimits(c.Structure):
    """The buffer layout for JobObjectExtendedLimitInformation."""

    _fields_ = [
        ("BasicLimitInformation", _BasicLimits), ("IoInfo", c.c_ulonglong * 6),
        ("ProcessMemoryLimit", c.c_size_t), ("JobMemoryLimit", c.c_size_t),
        ("PeakProcessMemoryUsed", c.c_size_t), ("PeakJobMemoryUsed", c.c_size_t),
    ]


class _Accounting(c.Structure):
    """Job accounting, used to check that inherited diagnostic handles are closed."""

    _fields_ = [
        ("TotalUserTime", c.c_longlong), ("TotalKernelTime", c.c_longlong),
        ("ThisPeriodTotalUserTime", c.c_longlong), ("ThisPeriodTotalKernelTime", c.c_longlong),
        ("TotalPageFaultCount", w.DWORD), ("TotalProcesses", w.DWORD),
        ("ActiveProcesses", w.DWORD), ("TotalTerminatedProcesses", w.DWORD),
    ]


_kernel32 = c.WinDLL("kernel32", use_last_error=True)


def _bind(name, result, *arguments):
    """Declare pointer-width-safe signatures on the Win32 calls used below."""
    function = getattr(_kernel32, name)
    function.restype = result
    function.argtypes = arguments
    return function


_close = _bind("CloseHandle", w.BOOL, w.HANDLE)
_current = _bind("GetCurrentProcess", w.HANDLE)
_duplicate = _bind(
    "DuplicateHandle", w.BOOL, w.HANDLE, w.HANDLE, w.HANDLE,
    c.POINTER(w.HANDLE), w.DWORD, w.BOOL, w.DWORD,
)
_init = _bind(
    "InitializeProcThreadAttributeList", w.BOOL, c.c_void_p, w.DWORD, w.DWORD,
    c.POINTER(c.c_size_t),
)
_attribute = _bind(
    "UpdateProcThreadAttribute", w.BOOL, c.c_void_p, w.DWORD, c.c_size_t,
    c.c_void_p, c.c_size_t, c.c_void_p, c.c_void_p,
)
_delete = _bind("DeleteProcThreadAttributeList", None, c.c_void_p)
_create = _bind(
    "CreateProcessW", w.BOOL, w.LPCWSTR, w.LPWSTR, c.c_void_p, c.c_void_p, w.BOOL,
    w.DWORD, c.c_void_p, w.LPCWSTR, c.POINTER(_StartupInfo), c.POINTER(_ProcessInformation),
)
_create_job = _bind("CreateJobObjectW", w.HANDLE, c.c_void_p, w.LPCWSTR)
_set_job = _bind("SetInformationJobObject", w.BOOL, w.HANDLE, c.c_int, c.c_void_p, w.DWORD)
_query_job = _bind(
    "QueryInformationJobObject", w.BOOL, w.HANDLE, c.c_int, c.c_void_p, w.DWORD,
    c.POINTER(w.DWORD),
)
_terminate_job = _bind("TerminateJobObject", w.BOOL, w.HANDLE, w.UINT)
_wait = _bind("WaitForSingleObject", w.DWORD, w.HANDLE, w.DWORD)
_exit_code = _bind("GetExitCodeProcess", w.BOOL, w.HANDLE, c.POINTER(w.DWORD))


def _checked(value, operation):
    """Read the Win32 error before another API call can overwrite it."""
    if not value:
        error = c.WinError(c.get_last_error())
        raise OSError(error.errno, f"{operation}: {error.strerror}", None, error.winerror)
    return value


@contextmanager
def _launch_attributes(handles, job):
    """Hold the handle arrays and attribute storage through process creation."""
    size = c.c_size_t()
    if _init(None, 2, 0, c.byref(size)) or c.get_last_error() != _INSUFFICIENT_BUFFER:
        _checked(False, "Get process attribute list size")
    storage = c.create_string_buffer(size.value)
    _checked(_init(storage, 2, 0, c.byref(size)), "Initialize process attribute list")
    try:
        jobs = (w.HANDLE * 1)(job)
        for attribute, value in ((_HANDLE_LIST, handles), (_JOB_LIST, jobs)):
            _checked(
                _attribute(storage, 0, attribute, c.byref(value), c.sizeof(value), None, None),
                "Set process launch attribute",
            )
        yield c.cast(storage, c.c_void_p)
    finally:
        _delete(storage)


def _launch(argv, cwd, env, streams, job):
    """Create the command with the job and its standard handle list in one call."""
    with ExitStack() as copies:
        handles = (w.HANDLE * 3)()
        parent = _current()
        for index, stream in enumerate(streams):
            inheritable = w.HANDLE()
            _checked(
                _duplicate(
                    parent, msvcrt.get_osfhandle(stream.fileno()), parent,
                    c.byref(inheritable), 0, True, _DUPLICATE_SAME_ACCESS,
                ),
                "Duplicate standard handle",
            )
            copies.callback(_close, inheritable)
            handles[index] = inheritable.value

        command_line = c.create_unicode_buffer(subprocess.list2cmdline(argv))
        environment = c.create_unicode_buffer(
            "\0".join(f"{key}={value}" for key, value in sorted(env.items(), key=lambda item: item[0].upper()))
            + "\0",
        )
        info = _StartupInfoEx()
        info.info.cb = c.sizeof(info)
        info.info.dwFlags = _STARTF_USESTDHANDLES
        info.info.hStdInput, info.info.hStdOutput, info.info.hStdError = handles
        process = _ProcessInformation()
        try:
            with _launch_attributes(handles, job) as attributes:
                info.attributes = attributes
                _checked(
                    _create(
                        argv[0], command_line, None, None, True,
                        _EXTENDED_STARTUPINFO_PRESENT | _CREATE_UNICODE_ENVIRONMENT,
                        environment, os.fspath(cwd), c.byref(info.info), c.byref(process),
                    ),
                    f"Create process in job ({argv[0]})",
                )
            return process.process
        except BaseException:
            if process.process:
                _close(process.process)
            raise
        finally:
            if process.thread:
                _close(process.thread)


class WindowsCommand:
    """Own a non-breakaway tree and the separate handle for its root status."""

    def __init__(self, argv, *, cwd, env, stdin, stdout, stderr):
        with ExitStack() as cleanup:
            self.job = _checked(_create_job(None, None), "Create proof command job")
            cleanup.callback(_close, self.job)
            limits = _ExtendedLimits()
            limits.BasicLimitInformation.LimitFlags = _KILL_ON_JOB_CLOSE
            _checked(
                _set_job(self.job, _EXTENDED_LIMIT, c.byref(limits), c.sizeof(limits)),
                "Configure proof command job",
            )
            self.process = _launch(argv, cwd, env, (stdin, stdout, stderr), self.job)
            cleanup.pop_all()

    def wait_until(self, deadline):
        """Wait in short slices so Python can deliver an interrupt."""
        while True:
            remaining = deadline - time.monotonic()
            status = _wait(self.process, math.ceil(1000 * max(0, min(remaining, 0.05))))
            if status == 0:
                return True
            if status != _WAIT_TIMEOUT:
                _checked(False, "Wait for proof command")
            if remaining <= 0:
                return False

    def _active(self):
        """Count the processes still in this job, including nested jobs."""
        accounting = _Accounting()
        _checked(
            _query_job(self.job, _BASIC_ACCOUNTING, c.byref(accounting), c.sizeof(accounting), None),
            "Read proof command job accounting",
        )
        return accounting.ActiveProcesses

    def finish(self):
        """Stop the job and wait for descendants to release their handles."""
        try:
            deadline = time.monotonic() + CLEANUP_TIMEOUT_SECONDS
            if self._active():
                _checked(_terminate_job(self.job, 1), "Terminate proof command job")
            while self._active():
                remaining = deadline - time.monotonic()
                if remaining <= 0:
                    raise RuntimeError("Timed out waiting for proof command job cleanup.")
                time.sleep(min(0.02, remaining))
            if not self.wait_until(deadline):
                raise RuntimeError("Timed out waiting for the proof command to exit.")
            code = w.DWORD()
            _checked(_exit_code(self.process, c.byref(code)), "Read proof command exit code")
            return code.value
        finally:
            _close(self.job)
            _close(self.process)
