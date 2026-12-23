"""Self-tests of the guard for heavy runs.

The readings of the temperature and of the load are given by the test, so
that each rule of the guard is tried without heating a machine.
"""
import io
import os
import pathlib
import signal
import sys
import tempfile
import threading
import unittest
from unittest import mock

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import child  # noqa: E402
import heavy  # noqa: E402

HERE = pathlib.Path(__file__).resolve().parent
SLEEP = [sys.executable, "-B", "-c", "import time; time.sleep(1.0); print('done')"]
# A child that says the longest time that it stood still between two of its steps.
# A child that says, by a file at the path that it is given, that it is in its
# loop, and at its end the longest time between two turns of the loop.
GAPS = [sys.executable, "-B", "-c",
        "import sys, time\n"
        "open(sys.argv[1], 'w').close()\n"
        "longest, last = 0.0, time.monotonic()\n"
        "for _ in range(80):\n"
        "    time.sleep(0.025)\n"
        "    now = time.monotonic()\n"
        "    longest, last = max(longest, now - last), now\n"
        "print('%.3f' % longest)\n"]
SHOW = [sys.executable, "-B", "-c",
        "import os; print(os.environ['CARGO_BUILD_JOBS'], os.environ['RUST_TEST_THREADS'], "
        "os.environ['GEFE_UNDER_THE_GUARD'])"]
# A child that starts the program of GAPS in a process group of its own, as a
# tool does that ends its work by itself, and passes on what that one says.
GAPS_APART = [sys.executable, "-B", "-c",
              "import subprocess, sys\n"
              "done = subprocess.run([sys.executable, '-c', sys.argv[1], sys.argv[2]], process_group=0,\n"
              "                      capture_output=True, text=True)\n"
              "print(done.stdout.strip())\n", GAPS[-1]]
# A child that says its priority, and how many processors it may run on.
PLACE = [sys.executable, "-B", "-c",
         "import os\n"
         "print(os.getpriority(os.PRIO_PROCESS, 0) if hasattr(os, 'getpriority') else 'none',\n"
         "      len(os.sched_getaffinity(0)) if hasattr(os, 'sched_getaffinity') else 'none')\n"]


class Readings:
    """A sensor that gives the readings of a list, one for each call, and then its last one."""

    def __init__(self, *values):
        self.values = list(values)
        self.lock = threading.Lock()

    def __call__(self):
        with self.lock:
            return self.values.pop(0) if len(self.values) > 1 else self.values[0]


class Since(Readings):
    """A sensor that reads 50 until a file is there, and then gives the readings of its list.

    A test whose child has to be at work when a reading comes makes the child
    write the file. How long a machine takes to start the child then decides
    nothing.
    """

    def __init__(self, path, *values):
        super().__init__(*values)
        self.path = pathlib.Path(path)

    def __call__(self):
        return super().__call__() if self.path.exists() else 50.0


def guarded(command, folder, **options):
    said = []
    options.setdefault("sensor", Readings(50.0))
    options.setdefault("load_of", lambda: 0.0)
    options.setdefault("step", 0.05)
    outcome, report = heavy.run(command, env=dict(os.environ), cwd=HERE, capture=True, echo=False,
                                lock_path=pathlib.Path(folder) / "heavy.lock", say=said.append, **options)
    return outcome, report, said


class Guard(unittest.TestCase):
    def test_at_most_half_the_cores(self):
        self.assertGreaterEqual(heavy.jobs(), 1)
        self.assertLessEqual(heavy.jobs(), max(1, heavy.cores() // 2))
        with tempfile.TemporaryDirectory() as folder:
            outcome, _, _ = guarded(SHOW, folder)
        # The two numbers of jobs, and the mark by which a run can tell that it is under the guard.
        self.assertEqual(outcome.output.split(), [str(heavy.jobs())] * 2 + ["1"])
        self.assertEqual(heavy.UNDER_GUARD, "GEFE_UNDER_THE_GUARD")

    def test_the_guard_says_a_line_at_once(self):
        with mock.patch("builtins.print") as printed:
            heavy.tell("a line")
        printed.assert_called_once_with("a line", flush=True)
        self.assertIs(heavy.run.__kwdefaults__["say"], heavy.tell)

    @unittest.skipIf(child.WINDOWS, "no reading of the temperature on this system, so nothing is paused")
    def test_a_run_is_held_before_the_guard_says_so_and_goes_on_before_the_guard_says_that(self):
        # A line that cannot be written, as into a full pipe that nobody reads, must not keep a hot run going.
        events = []
        real = heavy._signal_family

        def signalled(process, number):
            events.append(number)
            real(process, number)
        with tempfile.TemporaryDirectory() as folder:
            at_work = os.path.join(folder, "at-work")
            with mock.patch.object(heavy, "_signal_family", signalled):
                outcome, _ = heavy.run(GAPS + [at_work], env=dict(os.environ), cwd=HERE, capture=True, echo=False,
                                       lock_path=pathlib.Path(folder) / "heavy.lock", step=0.2,
                                       sensor=Since(at_work, 90.0, 60.0), load_of=lambda: 0.0, say=events.append)
        self.assertEqual(outcome.status, 0)

        def line(words):
            return next(at for at, event in enumerate(events) if isinstance(event, str) and words in event)
        self.assertLess(events.index(signal.SIGSTOP), line("paused until below"), events)
        self.assertLess(events.index(signal.SIGCONT), line("goes on"), events)

    @unittest.skipIf(child.WINDOWS, "no reading of the temperature on this system, so nothing is paused")
    def test_a_line_that_cannot_be_written_does_not_leave_the_run_held(self):
        # The guard's lines fail, as into a pipe whose reader has gone or into a file that was closed. The
        # run is hot twice: it is held, goes on, is held again, goes on, and ends. A guard whose watcher
        # ended with the first line would leave the run held for ever: the test then ends that run after
        # many looks, which count the time in which the test itself ran, and fails. A watcher that ended
        # with the second line would not hold the run again.
        seen = {}
        result = {}
        real = heavy._signal_family

        def signalled(process, number):
            seen["process"] = process
            seen.setdefault("signals", []).append(number)
            real(process, number)

        def say(text):
            if "paused" in text:
                raise BrokenPipeError(32, "nobody reads")
            if "goes on" in text:
                raise ValueError("I/O operation on closed file")

        def guarded_run(folder, at_work):
            result["outcome"], result["report"] = heavy.run(
                GAPS + [at_work], env=dict(os.environ), cwd=HERE, capture=True, echo=False,
                lock_path=pathlib.Path(folder) / "heavy.lock", step=0.1,
                sensor=Since(at_work, 90.0, 60.0, 90.0, 60.0), load_of=lambda: 0.0, say=say)
        with tempfile.TemporaryDirectory() as folder:
            at_work = os.path.join(folder, "at-work")
            with mock.patch.object(heavy, "_signal_family", signalled):
                run = threading.Thread(target=guarded_run, args=(folder, at_work), daemon=True)
                run.start()
                for _ in range(2400):
                    run.join(0.05)
                    if not run.is_alive():
                        break
                left_held = run.is_alive()
                if left_held:
                    child.end(seen["process"])
                    run.join(60)
        self.assertFalse(left_held, "the run was left held")
        self.assertEqual(result["outcome"].status, 0)
        self.assertEqual(seen["signals"], [signal.SIGSTOP, signal.SIGCONT] * 2)
        self.assertGreater(result["report"].paused, 0.0)

    def test_the_duration_and_the_peak_temperature_are_reported(self):
        with tempfile.TemporaryDirectory() as folder:
            outcome, report, _ = guarded(SLEEP, folder, sensor=Readings(50.0, 61.0, 58.0))
        self.assertEqual(outcome.status, 0)
        self.assertGreaterEqual(report.seconds, 1.0)
        self.assertEqual(report.peak_temperature, 61.0)
        self.assertIn("peak temperature 61 °C", report.line())
        self.assertIn("heavy run: ", report.line())

    @unittest.skipIf(child.WINDOWS, "no reading of the temperature on this system, so nothing is paused")
    def test_a_run_is_paused_above_the_threshold_until_it_is_cool(self):
        # The readings are cool until the child is in its loop. Then 90, three readings that are not
        # cool enough, and 60.
        with tempfile.TemporaryDirectory() as folder:
            at_work = os.path.join(folder, "at-work")
            outcome, report, said = guarded(GAPS + [at_work], folder, step=0.2,
                                            sensor=Since(at_work, 90.0, 80.0, 75.0, 72.0, 60.0))
        self.assertEqual(outcome.status, 0)
        # The child stood still for the three readings that were not cool enough.
        self.assertGreaterEqual(float(outcome.output), 0.4, outcome.output)
        self.assertGreaterEqual(report.paused, 0.4)
        self.assertEqual(report.peak_temperature, 90.0)
        self.assertEqual(report.attempts, 1)
        self.assertTrue(any("paused until below 70" in line for line in said), said)
        self.assertTrue(any("goes on" in line for line in said), said)
        self.assertIn("paused for", report.line())

    @unittest.skipIf(child.WINDOWS, "no reading of the temperature on this system, so nothing is paused")
    def test_the_pause_of_a_run_that_ends_as_soon_as_it_goes_on_is_in_the_report(self):
        # The child writes the file and has a second left. It is held for longer than that, so it
        # ends at once when it goes on. A gate reads the report as soon as the guard returns.
        ends = [sys.executable, "-B", "-c",
                "import pathlib, sys, time\npathlib.Path(sys.argv[1]).write_text('at work')\ntime.sleep(1.0)\n"]
        for _ in range(2):
            with tempfile.TemporaryDirectory() as folder:
                at_work = os.path.join(folder, "at-work")
                outcome, report, _ = guarded(ends + [at_work], folder, step=0.2,
                                             sensor=Since(at_work, 90.0, *[80.0] * 7, 60.0))
            self.assertEqual(outcome.status, 0)
            self.assertGreaterEqual(report.paused, 1.2)
            # Counted once: the run stood still for no longer than it took.
            self.assertLessEqual(report.paused, report.seconds)
            self.assertIn("paused for", report.line())

    @unittest.skipIf(child.WINDOWS, "no reading of the temperature on this system, so nothing is paused")
    def test_a_pause_is_counted_before_the_run_goes_on(self):
        # What the report holds at the moment at which the run is let go on: a run can end from then.
        reports, counted = [], []
        real = heavy._signal_family

        class Kept(heavy.Report):
            def __init__(self):
                super().__init__()
                reports.append(self)

        def signalled(process, number):
            if number == signal.SIGCONT:
                counted.append(reports[0].paused)
            real(process, number)

        with tempfile.TemporaryDirectory() as folder:
            at_work = os.path.join(folder, "at-work")
            with mock.patch.object(heavy, "Report", Kept), mock.patch.object(heavy, "_signal_family", signalled):
                outcome, report, _ = guarded(GAPS + [at_work], folder, step=0.2,
                                             sensor=Since(at_work, 90.0, 80.0, 75.0, 72.0, 60.0))
        self.assertEqual(outcome.status, 0)
        self.assertEqual(len(counted), 1, counted)
        self.assertGreaterEqual(counted[0], 0.4)
        self.assertEqual(report.paused, counted[0])

    @unittest.skipIf(child.WINDOWS, "no reading of the temperature on this system, so nothing is paused")
    def test_the_pause_of_a_run_that_is_ended_while_it_is_held_is_in_the_report(self):
        # The sensor never reads cool again, and the run is ended at its limit while it is held. The
        # watcher counts the pause when it sees that, and the guard waits for it.
        sleeps = [sys.executable, "-B", "-c",
                  "import pathlib, sys, time\npathlib.Path(sys.argv[1]).write_text('at work')\ntime.sleep(60)\n"]
        with tempfile.TemporaryDirectory() as folder:
            at_work = os.path.join(folder, "at-work")
            outcome, report, _ = guarded(sleeps + [at_work], folder, step=0.2, limit=3.0,
                                         sensor=Since(at_work, 90.0, 80.0))
        self.assertTrue(outcome.ended)
        self.assertGreaterEqual(report.paused, 1.0)
        self.assertLessEqual(report.paused, report.seconds)

    @unittest.skipIf(child.WINDOWS, "no reading of the temperature on this system, so nothing is paused")
    def test_a_pause_holds_what_the_run_started_in_another_group(self):
        with tempfile.TemporaryDirectory() as folder:
            at_work = os.path.join(folder, "at-work")
            outcome, report, _ = guarded(GAPS_APART + [at_work], folder, step=0.2,
                                         sensor=Since(at_work, 90.0, 80.0, 75.0, 72.0, 60.0))
        self.assertEqual(outcome.status, 0)
        self.assertGreaterEqual(float(outcome.output), 0.4, outcome.output)
        self.assertGreaterEqual(report.paused, 0.4)

    @unittest.skipIf(child.WINDOWS, "the priority of a process is read in another way on this system")
    def test_a_run_has_the_lowest_priority(self):
        with tempfile.TemporaryDirectory() as folder:
            outcome, _, said = guarded(PLACE, folder)
        self.assertEqual(outcome.output.split()[0], "19", said)

    @unittest.skipUnless(hasattr(os, "sched_getaffinity"), "this system does not bind a run to processors")
    def test_a_run_is_bound_to_at_most_half_the_cores(self):
        with tempfile.TemporaryDirectory() as folder:
            outcome, _, said = guarded(PLACE, folder)
        self.assertLessEqual(int(outcome.output.split()[1]), heavy.jobs(), said)
        self.assertGreaterEqual(int(outcome.output.split()[1]), 1)

    def test_a_run_that_waits_says_what_it_waits_for(self):
        with tempfile.TemporaryDirectory() as folder:
            other = heavy.Lock(pathlib.Path(folder) / "heavy.lock")
            self.assertTrue(other.take())
            said = []
            try:
                with self.assertRaises(heavy.Busy):
                    heavy.run(SHOW, env=dict(os.environ), cwd=HERE, capture=True, echo=False, patience=0.1,
                              step=0.05, lock_path=pathlib.Path(folder) / "heavy.lock", say=said.append,
                              sensor=Readings(50.0), load_of=lambda: 0.0)
            finally:
                other.give_back()
            self.assertTrue(any("Waiting for it" in line for line in said), said)
            with self.assertRaises(heavy.Busy):
                heavy.run(SHOW, env=dict(os.environ), cwd=HERE, capture=True, echo=False, patience=0.1,
                          step=0.05, lock_path=pathlib.Path(folder) / "heavy.lock", say=said.append,
                          sensor=Readings(50.0), load_of=lambda: float(heavy.cores()))
            self.assertTrue(any("Waiting for the machine to come to rest" in line for line in said), said)

    def test_a_run_that_measures_time_is_void_above_the_threshold_and_repeated_after_cooling(self):
        # In the first attempt the temperature passes the threshold. The second stays cool.
        with tempfile.TemporaryDirectory() as folder:
            outcome, report, said = guarded(SLEEP, folder, timing=True,
                                            sensor=Readings(50.0, 50.0, 90.0, 60.0))
        self.assertIsNotNone(outcome)
        self.assertEqual(outcome.status, 0)
        self.assertEqual(report.attempts, 2)
        self.assertEqual(report.paused, 0.0)
        self.assertFalse(report.void)
        self.assertTrue(any("This run is void" in line for line in said), said)

    def test_a_run_that_measures_time_and_is_hot_in_every_attempt_stays_void(self):
        main = threading.main_thread()

        def sensor():
            # Cool where the guard looks before an attempt, and hot where it watches the run.
            return 60.0 if threading.current_thread() is main else 95.0
        with tempfile.TemporaryDirectory() as folder:
            outcome, report, _ = guarded(SLEEP, folder, timing=True, sensor=sensor)
        self.assertIsNone(outcome)
        self.assertTrue(report.void)
        self.assertEqual(report.attempts, heavy.ATTEMPTS)
        self.assertIn("VOID", report.line())

    def test_a_run_does_not_start_while_the_machine_is_hot(self):
        with tempfile.TemporaryDirectory() as folder:
            with self.assertRaises(heavy.Busy) as raised:
                guarded(SLEEP, folder, sensor=Readings(91.0), patience=0.1)
        self.assertIn("temperature stayed", str(raised.exception))

    def test_a_system_without_a_reading_says_so_and_runs(self):
        with tempfile.TemporaryDirectory() as folder:
            outcome, report, said = guarded(SHOW, folder, sensor=lambda: None, load_of=lambda: None)
        self.assertEqual(outcome.status, 0)
        self.assertIsNone(report.peak_temperature)
        self.assertTrue(any("no reading of the temperature" in line for line in said), said)
        self.assertTrue(any("no reading of the load" in line for line in said), said)
        self.assertIn("no reading of the temperature", report.line())

    def test_a_run_does_not_start_while_the_machine_is_loaded(self):
        with tempfile.TemporaryDirectory() as folder:
            with self.assertRaises(heavy.Busy) as raised:
                guarded(SHOW, folder, load_of=lambda: float(heavy.cores()), patience=0.1)
        self.assertIn("load stayed", str(raised.exception))

    def test_one_heavy_run_at_a_time(self):
        with tempfile.TemporaryDirectory() as folder:
            other = heavy.Lock(pathlib.Path(folder) / "heavy.lock")
            self.assertTrue(other.take())
            try:
                with self.assertRaises(heavy.Busy) as raised:
                    guarded(SHOW, folder, patience=0.1)
                self.assertIn("another heavy run", str(raised.exception))
            finally:
                other.give_back()
            outcome, _, _ = guarded(SHOW, folder)
            self.assertEqual(outcome.status, 0)

    def test_the_line_of_the_report_is_written_whatever_the_encoding_of_the_output_is(self):
        # As a program of its own, with an output that knows ASCII only. The run itself is a stand-in.
        program = ("import sys; sys.path.insert(0, %r); import heavy\n"
                   "report = heavy.Report(); report.peak_temperature = 61.0\n"
                   "heavy.run = lambda *a, **k: (None, report)\n"
                   "sys.exit(heavy.main(['--', 'nothing']))\n" % str(HERE))
        import subprocess
        done = subprocess.run([sys.executable, "-B", "-c", program], capture_output=True,
                              env=dict(os.environ, PYTHONIOENCODING="ascii", PYTHONUTF8="0"))
        self.assertEqual(done.returncode, heavy.VOID, done.stderr)
        self.assertIn("peak temperature 61 °C".encode("utf-8"), done.stdout)

    def test_the_lock_is_given_back_after_a_run(self):
        with tempfile.TemporaryDirectory() as folder:
            guarded(SHOW, folder)
            again = heavy.Lock(pathlib.Path(folder) / "heavy.lock")
            self.assertTrue(again.take())
            again.give_back()


class WhatAScriptPrints(unittest.TestCase):
    def test_a_line_ends_the_same_way_on_every_system(self):
        # Where a system ends a line with two characters, a shell that takes a version from
        # `gate.py versions` would keep the first of them.
        written = io.BytesIO()
        stream = io.TextIOWrapper(written, encoding="ascii", newline="\r\n")
        with mock.patch.object(sys, "stdout", stream), mock.patch.object(sys, "stderr", stream):
            child.write_as_utf8()
            print("1.100.1")
            stream.flush()
        self.assertEqual(written.getvalue(), b"1.100.1\n")


if __name__ == "__main__":
    unittest.main()
