#!/usr/bin/env python3
"""The guard for heavy runs on a developer's machine.

    python3 tools/heavy.py [--timing] -- COMMAND [ARGUMENT ...]

A heavy run is one that keeps the machine busy for long: a stress run, the
benchmarks, mutation testing, the tests under the interpreter. The guard
runs it

- at the lowest priority;
- on at most half the cores: Cargo and the test harness are told so, and on
  Linux the run is bound to half of the processors, which holds for every
  command;
- one at a time, in this copy of the repository;
- after a look at the load and at the temperature;
- pausing above 85 degrees Celsius, until below 70;
- and reports its duration and the peak temperature at the end.

A run that measures time (`--timing`) is not paused, because the pause would be
in its result. It is ended and declared void when the temperature passed the
threshold, and repeated after cooling.

Where a system gives no reading of the temperature or of the load, the guard
says so and applies its other rules. The temperature is read from the sensors
that Linux shows under `/sys/class`: the one place where a script of gefe
reads a path outside the repository, and it only reads.

`gate.py` uses the guard for `stress`, `mutants` and `bench`. The gate `miri`
starts many processes of its own, and is started through the guard as a whole.
A run under the guard finds `GEFE_UNDER_THE_GUARD` in its environment.

Standard library only.
"""
import os
import pathlib
import shutil
import signal
import subprocess
import sys
import threading
import time

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import child  # noqa: E402

ROOT = pathlib.Path(__file__).resolve().parent.parent

HOT = 85.0          # above it a run is paused, or void
COOL = 70.0         # below it a paused run goes on
ATTEMPTS = 3        # of a run that measures time
VOID = 75           # the status of a run that stayed void

# The sensors of a processor, by the names that Linux gives them.
PROCESSOR_SENSORS = ("k10temp", "zenpower", "coretemp", "cpu_thermal", "cpu-thermal", "soc_thermal")


def cores():
    return os.cpu_count() or 1


def jobs():
    """At most half the cores."""
    return max(1, cores() // 2)


def temperature():
    """The highest reading of the processor in degrees Celsius, or None."""
    readings = []
    base = pathlib.Path("/sys/class/hwmon")
    try:
        for sensor in sorted(base.iterdir()) if base.is_dir() else []:
            try:
                name = (sensor / "name").read_text().strip()
            except OSError:
                continue
            if name not in PROCESSOR_SENSORS:
                continue
            for entry in sensor.glob("temp*_input"):
                try:
                    readings.append(int(entry.read_text().strip()) / 1000.0)
                except (OSError, ValueError):
                    pass
        if not readings:
            zones = pathlib.Path("/sys/class/thermal")
            for entry in zones.glob("thermal_zone*/temp") if zones.is_dir() else []:
                try:
                    readings.append(int(entry.read_text().strip()) / 1000.0)
                except (OSError, ValueError):
                    pass
    except OSError:
        return None
    return max(readings) if readings else None


def load():
    """The load of the last minute, or None where the system gives none."""
    try:
        return os.getloadavg()[0]
    except (AttributeError, OSError):
        return None


class Busy(Exception):
    """Another heavy run holds the lock, or the machine did not come to rest."""


class Lock:
    """One heavy run at a time. The system gives the lock back when its holder ends."""

    def __init__(self, path):
        self.path = pathlib.Path(path)
        self.handle = None

    def take(self):
        self.path.parent.mkdir(parents=True, exist_ok=True)
        handle = open(self.path, "a+")
        try:
            if child.WINDOWS:
                import msvcrt
                handle.seek(0)
                msvcrt.locking(handle.fileno(), msvcrt.LK_NBLCK, 1)
            else:
                import fcntl
                fcntl.flock(handle.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError:
            handle.close()
            return False
        self.handle = handle
        return True

    def give_back(self):
        if self.handle is not None:
            self.handle.close()
            self.handle = None


# What a run under the guard finds in its environment, so that it can tell.
UNDER_GUARD = "GEFE_UNDER_THE_GUARD"


def tell(text):
    """Say a line at once: in a file, a line that waits stands far from what it is about."""
    print(text, flush=True)


def lower_priority(say=tell):
    """The lowest priority, for this process and for what it starts. Says so where it cannot."""
    if child.WINDOWS:
        import ctypes
        from ctypes import wintypes
        kernel = ctypes.WinDLL("kernel32", use_last_error=True)
        kernel.GetCurrentProcess.argtypes = []
        kernel.GetCurrentProcess.restype = wintypes.HANDLE
        kernel.SetPriorityClass.argtypes = [wintypes.HANDLE, wintypes.DWORD]
        kernel.SetPriorityClass.restype = wintypes.BOOL
        if not kernel.SetPriorityClass(kernel.GetCurrentProcess(), 0x00000040):  # IDLE_PRIORITY_CLASS
            say("heavy: the priority could not be lowered: error %d" % ctypes.get_last_error())
        return
    try:
        os.setpriority(os.PRIO_PROCESS, 0, 19)
    except OSError as error:
        say("heavy: the priority could not be lowered: %s" % error)
    tool = shutil.which("ionice")
    if tool:
        subprocess.run([tool, "-c", "3", "-p", str(os.getpid())], capture_output=True)


def bind_to_half():
    """Bind this process, and what it starts, to half of its processors. Linux only.

    Returns the number of processors that it is bound to, or None where the
    system has no such binding. A command that does not ask how many jobs it
    may run is held to half the cores by this, and by nothing else.
    """
    if not hasattr(os, "sched_setaffinity"):
        return None
    try:
        allowed = sorted(os.sched_getaffinity(0))
        half = allowed[:max(1, min(len(allowed), jobs()))]
        os.sched_setaffinity(0, half)
        return len(half)
    except OSError:
        return None


class Report:
    def __init__(self):
        self.seconds = 0.0
        self.peak_temperature = None
        self.paused = 0.0
        self.attempts = 0
        self.void = False

    def line(self):
        heat = ("peak temperature %.0f °C" % self.peak_temperature if self.peak_temperature is not None
                else "no reading of the temperature on this system")
        parts = ["heavy run: %.1f s" % self.seconds, heat]
        if self.paused:
            parts.append("paused for %.1f s" % self.paused)
        if self.attempts > 1:
            parts.append("%d attempts" % self.attempts)
        if self.void:
            parts.append("VOID: the temperature passed %.0f °C in every attempt" % HOT)
        return ", ".join(parts)


def _wait_for(condition, patience, step, sleep):
    waited = 0.0
    while not condition():
        if waited >= patience:
            return False
        sleep(step)
        waited += step
    return True


def run(command, *, env, cwd, timing=False, capture=False, echo=True, limit=None,
        sensor=temperature, load_of=load, lock_path=None, patience=1800.0, step=2.0,
        say=tell, sleep=time.sleep):
    """Run a heavy command under the guard. Returns (child.Outcome or None, Report).

    The outcome is None where the run stayed void. Raises Busy where another
    heavy run holds the lock or the machine did not come to rest within
    `patience` seconds.
    """
    report = Report()
    lock = Lock(lock_path or ROOT / "target" / "heavy.lock")
    if not lock.take():
        say("heavy: another heavy run holds %s. Waiting for it, for at most %d minutes"
            % (lock.path.name, patience // 60))
        if not _wait_for(lock.take, patience, step, sleep):
            raise Busy("another heavy run holds %s" % lock.path.name)
    try:
        lower_priority(say)
        if bind_to_half() is None:
            say("heavy: this system does not bind a run to processors. Cargo and the test harness "
                "are told to use %d" % jobs())
        env = dict(env)
        env["CARGO_BUILD_JOBS"] = str(jobs())
        env["RUST_TEST_THREADS"] = str(jobs())
        env[UNDER_GUARD] = "1"

        # Each decision uses one reading.
        waited = 0.0
        while True:
            busy = load_of()
            if busy is None:
                say("heavy: this system gives no reading of the load")
                break
            if busy < jobs():
                break
            if waited >= patience:
                raise Busy("the load stayed at %.1f, at or above half the cores (%d)" % (busy, jobs()))
            if waited == 0.0:
                say("heavy: the load is %.1f, at or above half the cores (%d). Waiting for the machine "
                    "to come to rest, for at most %d minutes" % (busy, jobs(), patience // 60))
            sleep(step)
            waited += step

        def note(value):
            if value is not None and (report.peak_temperature is None or value > report.peak_temperature):
                report.peak_temperature = value
            return value

        if note(sensor()) is None:
            say("heavy: this system gives no reading of the temperature")

        def cool_down():
            value = note(sensor())
            if value is None or value < HOT:
                return
            say("heavy: %.0f °C, waiting until below %.0f °C" % (value, COOL))
            waited = 0.0
            while True:
                value = note(sensor())
                if value is None or value < COOL:
                    return
                if waited >= patience:
                    raise Busy("the temperature stayed at %.0f °C" % value)
                sleep(step)
                waited += step

        begin = time.monotonic()
        outcome = None
        while report.attempts < (ATTEMPTS if timing else 1):
            report.attempts += 1
            cool_down()
            passed = threading.Event()
            done = threading.Event()
            watching = []

            def watch(process):
                def said(text):
                    # A line that cannot be written at all, as into a pipe whose reader has gone or onto a
                    # full disk, must not end the watcher: the run would stay held, and the guard with it.
                    try:
                        say(text)
                    except (OSError, ValueError):
                        pass

                def loop():
                    while not done.is_set():
                        value = note(sensor())
                        if value is not None and value >= HOT:
                            if timing:
                                passed.set()
                                child.end(process)
                                return
                            stopped = time.monotonic()
                            # Held first, and said then: a line that cannot be written, as into a pipe
                            # that nobody reads, leaves the run held and not hot.
                            _signal_family(process, signal.SIGSTOP)
                            said("heavy: %.0f °C, paused until below %.0f °C" % (value, COOL))
                            while not done.is_set():
                                value = note(sensor())
                                if value is None or value < COOL:
                                    break
                                sleep(step)
                            # Counted first, and let go then: a run that ends as soon as it goes on
                            # has its pause in the report when the guard returns.
                            report.paused += time.monotonic() - stopped
                            _signal_family(process, signal.SIGCONT)
                            said("heavy: goes on")
                        done.wait(step)
                watching.append(threading.Thread(target=loop, daemon=True))
                watching[-1].start()

            try:
                outcome = child.run(command, env=env, cwd=cwd, capture=capture, echo=echo,
                                    started=watch, limit=limit)
            finally:
                done.set()
                # A run that was ended while it was held: the watcher lets it go and counts the pause.
                # It is waited for, and not for long, because its line may go where nobody reads.
                for watcher in watching:
                    watcher.join(2 * step + 1.0)
            if not passed.is_set():
                break
            outcome = None
            say("heavy: the temperature passed %.0f °C. This run is void" % HOT)
        report.void = outcome is None
        report.seconds = time.monotonic() - begin
        return outcome, report
    finally:
        lock.give_back()


def _signal_family(process, number):
    """Stop a run, or let it go on: the child and everything that it started."""
    if child.WINDOWS:
        return
    child.signal_family(process, number)


def main(arguments):
    timing = False
    if arguments[:1] == ["--timing"]:
        timing = True
        arguments = arguments[1:]
    if arguments[:1] != ["--"] or len(arguments) < 2:
        print("usage: python3 tools/heavy.py [--timing] -- COMMAND [ARGUMENT ...]", file=sys.stderr)
        return 2
    # The line of the report holds a sign of degrees, whatever the terminal or the pipe expects.
    child.write_as_utf8()
    child.end_on_signals()
    try:
        outcome, report = run(arguments[1:], env=dict(os.environ), cwd=os.getcwd(), timing=timing)
    except Busy as busy:
        print("heavy: not run: %s" % busy)
        return VOID
    except child.Ended as ended:
        print("heavy: ended by signal %d, and the run with it" % ended.number)
        return 128 + ended.number
    print(report.line())
    if outcome is None:
        return VOID
    return outcome.status if outcome.status >= 0 else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
