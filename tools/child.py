"""One child process: its exit status, its time, and its peak of memory.

`gate.py` and `heavy.py` both start what they run through this file, so that
one place decides how a child is started, measured and ended.

The peak of memory is that of the one process that was started: its resource
usage on Linux and macOS, and the counters of the process on Windows. The
usage of all children together would report an earlier and larger run. On
Linux the reading is the largest resident memory of any one process among the
child and those below it that were waited for in their turn: a maximum, and
no sum.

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


def _listed():
    """Every process that the system lists: pid -> (parent, session). POSIX only.

    Linux shows them under `/proc`. Elsewhere the system's `ps` is asked.
    """
    found = {}
    if os.path.isdir("/proc/self"):
        for entry in os.listdir("/proc"):
            if not entry.isdigit():
                continue
            try:
                with open("/proc/%s/stat" % entry, "rb") as stat:
                    # The name of the program stands in brackets and may hold anything.
                    fields = stat.read().decode("utf-8", "replace").rsplit(")", 1)[1].split()
                found[int(entry)] = (int(fields[1]), int(fields[3]))
            except (OSError, ValueError, IndexError):
                continue
        return found
    try:
        done = subprocess.run(["ps", "-A", "-o", "pid=,ppid=,sess="], capture_output=True, text=True)
    except OSError:
        return found
    for line in done.stdout.splitlines():
        fields = line.split()
        try:
            found[int(fields[0])] = (int(fields[1]), int(fields[2]) if fields[2].isdigit() else -1)
        except (ValueError, IndexError):
            continue
    return found


def family(pid):
    """`pid` and everything that it started, as the system lists it now.

    A tool may start its work in a process group of its own, which a signal
    to the group of `pid` does not reach. The family is therefore: what
    descends from `pid`, and what is in the session that `pid` leads, which
    holds a process whose parent has ended.
    """
    listed = _listed()
    found = [pid]
    seen = {pid}
    for one in found:
        for other, (parent, _) in listed.items():
            if parent == one and other not in seen:
                seen.add(other)
                found.append(other)
    for other, (_, session) in listed.items():
        if session == pid and other not in seen:
            seen.add(other)
            found.append(other)
    return found


def signal_family(process, number):
    """Send a signal to a child and to everything that it started. POSIX only.

    The list is read again until a round finds no process that the round
    before did not signal: a process that was just started is caught too.
    """
    if process.returncode is not None:
        return
    signalled = set()
    for _ in range(20):
        fresh = [pid for pid in family(process.pid) if pid not in signalled]
        if not fresh:
            return
        for pid in fresh:
            signalled.add(pid)
            try:
                os.kill(pid, number)
            except (OSError, ProcessLookupError):
                pass


def end(process):
    """End a child and everything that it started."""
    # `returncode` is set where the child was waited for. It is not asked for
    # here: asking would take the child's status away from the one who waits.
    if process.returncode is not None:
        return
    try:
        if WINDOWS:
            subprocess.run(["taskkill", "/PID", str(process.pid), "/T", "/F"], capture_output=True)
        else:
            # A stopped process does not die of a signal that it never sees.
            signal_family(process, signal.SIGKILL)
    except (OSError, ProcessLookupError):
        pass


class Ended(BaseException):
    """This script was told to end. `run` ends its child on the way out."""

    def __init__(self, number):
        super().__init__("signal %d" % number)
        self.number = number


def write_as_utf8():
    """Write as UTF-8 whatever the system's own encoding is, and end a line the same way everywhere.

    Where a system encodes what a program writes in another way, a character
    that the encoding does not have would end a program in the middle of what
    it says, and the diagnostics and the last line would be lost.

    Where a system ends a line with two characters, a shell that takes what
    `gate.py versions` prints keeps the first of them, and a version with a
    carriage return at its end names no toolchain.
    """
    for stream in (sys.stdout, sys.stderr):
        try:
            stream.reconfigure(encoding="utf-8", errors="replace", newline="\n")
        except (AttributeError, ValueError):
            pass


# A further request to end a script counts again when it comes this long after
# the one that counted. Those that must not count come within milliseconds, and
# the slowest ending that was measured took 0.17 s.
AGAIN_SECONDS = 10.0


def end_on_signals(clock=time.monotonic):
    """Make a request to end this script end its child too.

    Without this, a closed terminal or a `kill` would end the script and leave
    the child running, or stopped for ever. Called once, by a script that is
    run as a program.

    The first request is the one that counts, and a further one within
    `AGAIN_SECONDS` is passed over, whether it is a signal to end or the
    interrupt from the keyboard. A terminal that is closed, a `kill` that is
    repeated, or a key that is pressed twice sends a second one some
    milliseconds later: raised too, it would interrupt the ending of the child
    that the first began, and leave the child running. The handler stays in
    its place and returns, so nothing is set that a child would inherit.

    A request that comes later counts again. An exception that a signal
    raises can go astray, as inside a destructor, where Python only reports
    it, and an ending can fail to end: the script can then be asked once
    more, and is not left to SIGKILL, which would leave what it started.

    The time is that of the clock, which goes on while the script is held. A
    script that is held for longer than that, with a further request waiting,
    takes that one as a new request when it goes on. It needs a script that
    is asked itself while a guard above it holds it: ask the guard.

    The three requests raise the same exception, so that a script says its
    last line for the interrupt from the keyboard as for the other two.

    While the script leaves, Python puts the system's own handling back. A
    request that arrives then ends the script at once, with the status of
    that signal: its child is ended by then.

    The interrupt from the keyboard is taken only where Python handles it. A
    process that was started with it ignored, as a job in the background of
    a shell is, leaves it ignored.
    """
    counted = []

    def ended(number, _frame):
        now = clock()
        if counted and now - counted[0] < AGAIN_SECONDS:
            return
        counted[:] = [now]
        raise Ended(number)
    for name in ("SIGTERM", "SIGHUP"):
        number = getattr(signal, name, None)
        if number is not None:
            signal.signal(number, ended)
    if signal.getsignal(signal.SIGINT) is signal.default_int_handler:
        signal.signal(signal.SIGINT, ended)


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
