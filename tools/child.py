"""One child process: its exit status, its time, and its peak of memory.

`gate.py` and `heavy.py` both start what they run through this file, so that
one place decides how a child is started, measured and ended.

The peak of memory is that of the one process that was started: its resource
usage on Linux and macOS, and the counters of the process on Windows. The
usage of all children together would report an earlier and larger run.

On Linux a reading is never below the peak of the script that started the
child, because the system counts the memory that a new process shares with
its parent until it starts its program. That is some megabytes, and far below
anything that is compared with an allowance.

Standard library only.
"""
import os
import signal
import subprocess
import sys
import threading
import time

WINDOWS = sys.platform == "win32"


class Outcome:
    """What one child process did."""

    def __init__(self, status, seconds, peak, output, ended):
        self.status = status      # the exit status; negative for a signal
        self.seconds = seconds    # from its start to its end
        self.peak = peak          # the peak of its memory in bytes, or None where it cannot be read
        self.output = output      # what it wrote, where that was asked for
        self.ended = ended        # True where it was ended because its time was up


def _peak_windows(handle):
    """The peak working set of a process, from the system's own counters."""
    import ctypes
    from ctypes import wintypes

    class Counters(ctypes.Structure):
        _fields_ = [("cb", wintypes.DWORD),
                    ("PageFaultCount", wintypes.DWORD),
                    ("PeakWorkingSetSize", ctypes.c_size_t),
                    ("WorkingSetSize", ctypes.c_size_t),
                    ("QuotaPeakPagedPoolUsage", ctypes.c_size_t),
                    ("QuotaPagedPoolUsage", ctypes.c_size_t),
                    ("QuotaPeakNonPagedPoolUsage", ctypes.c_size_t),
                    ("QuotaNonPagedPoolUsage", ctypes.c_size_t),
                    ("PagefileUsage", ctypes.c_size_t),
                    ("PeakPagefileUsage", ctypes.c_size_t)]

    counters = Counters()
    counters.cb = ctypes.sizeof(Counters)
    read = ctypes.WinDLL("kernel32", use_last_error=True).K32GetProcessMemoryInfo
    read.argtypes = [wintypes.HANDLE, ctypes.POINTER(Counters), wintypes.DWORD]
    read.restype = wintypes.BOOL
    if not read(int(handle), ctypes.byref(counters), counters.cb):
        return None
    return int(counters.PeakWorkingSetSize)


def end(process):
    """End a child and everything that it started."""
    if process.poll() is not None:
        return
    try:
        if WINDOWS:
            subprocess.run(["taskkill", "/PID", str(process.pid), "/T", "/F"], capture_output=True)
        else:
            # A stopped process does not die of a signal that it never sees.
            os.killpg(process.pid, signal.SIGKILL)
    except (OSError, ProcessLookupError):
        pass


def run(command, *, env, cwd, capture=False, echo=True, started=None, limit=None):
    """Run `command` to its end, and return its Outcome.

    env      the whole environment of the child: nothing else reaches it
    capture  keep what it writes, standard error with standard output
    echo     with `capture`, also pass on what it writes as it comes
    started  called with the process once it runs, for a caller that watches it
    limit    seconds after which the child is ended
    """
    options = {"env": env, "cwd": str(cwd), "stdin": subprocess.DEVNULL}
    if capture:
        options.update(stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if WINDOWS:
        options["creationflags"] = subprocess.CREATE_NEW_PROCESS_GROUP
    else:
        # A group of its own, so that it can be stopped and ended with what it started.
        options["start_new_session"] = True
    sys.stdout.flush()
    begin = time.monotonic()
    process = subprocess.Popen([str(c) for c in command], **options)
    ended = threading.Event()
    timer = None
    if limit is not None:
        def time_is_up():
            ended.set()
            end(process)
        timer = threading.Timer(limit, time_is_up)
        timer.daemon = True
        timer.start()
    output = None
    peak = None
    try:
        if started is not None:
            started(process)
        if capture:
            pieces = []
            for line in process.stdout:
                pieces.append(line)
                if echo:
                    sys.stdout.write(line.decode("utf-8", "replace"))
                    sys.stdout.flush()
            process.stdout.close()
            output = b"".join(pieces).decode("utf-8", "replace")
        if WINDOWS:
            status = process.wait()
            peak = _peak_windows(process._handle)
        else:
            _, raw, usage = os.wait4(process.pid, 0)
            status = os.waitstatus_to_exitcode(raw)
            process.returncode = status
            # Kilobytes on Linux, bytes on macOS.
            peak = usage.ru_maxrss if sys.platform == "darwin" else usage.ru_maxrss * 1024
    except BaseException:
        end(process)
        try:
            process.wait(timeout=10)
        except Exception:
            pass
        raise
    finally:
        if timer is not None:
            timer.cancel()
    seconds = time.monotonic() - begin
    return Outcome(status, seconds, peak, output, ended.is_set())
