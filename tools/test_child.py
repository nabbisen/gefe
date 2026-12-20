"""Self-tests of the reading of one child process: its peak of memory, its time, its end."""
import os
import pathlib
import signal
import subprocess
import sys
import tempfile
import time
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import child  # noqa: E402

HERE = pathlib.Path(__file__).resolve().parent
MIB = 2 ** 20

# A child that holds `amount` bytes of memory that it has written to.
HOLD = "import sys; held = bytearray(b'\\x01') * int(sys.argv[1]); print(len(held))"


# A child that starts a child of its own in another process group, as a tool
# does that ends its work by itself. That one writes its process id into the
# file of the first argument, and both would sleep for a minute.
# A child that starts a process in a group of its own. That one writes its number into a file, and where it
# comes to its own end, it says so in a file beside it: a test then knows that nothing ended it, by no clock.
# Its minute is slept in short pieces, so that a hold of the test with all that it started uses none of it up.
APART = ("import subprocess, sys, time\n"
         "inner = ('import os, sys, time; open(sys.argv[1], \"w\").write(str(os.getpid())); '\n"
         "         '[time.sleep(0.05) for _ in range(1200)]; '\n"
         "         'open(sys.argv[1] + \".ended_by_itself\", \"w\").close()')\n"
         "subprocess.Popen([sys.executable, '-c', inner, sys.argv[1]], process_group=0)\n"
         "time.sleep(60)\n")


# The requests that `end_on_signals` takes on this system. A self-test that calls it puts each back.
REQUESTS = [getattr(signal, name) for name in ("SIGTERM", "SIGHUP", "SIGINT") if hasattr(signal, name)]


def alive(pid):
    """Whether a process runs. One that has ended and was not waited for does not count."""
    try:
        os.kill(pid, 0)
    except (OSError, ProcessLookupError):
        return False
    try:
        with open("/proc/%d/stat" % pid) as stat:
            return stat.read().rsplit(")", 1)[1].split()[0] != "Z"
    except OSError:
        return True


def gone(pid, patience=60.0):
    """Whether a process ends within `patience` seconds of the time in which this test ran.

    The time is counted in looks, and by no clock: a test that is held with
    all that it started does not use it up.
    """
    for _ in range(int(patience / 0.05)):
        if not alive(pid):
            return True
        time.sleep(0.05)
    return not alive(pid)


def written(path, patience=60.0):
    """The process id that a child wrote into a file.

    The bound is far and is counted in looks, by no clock: a test that was
    held with its child while the child started does not fail by that.
    """
    for _ in range(int(patience / 0.05) + 1):
        text = path.read_text() if path.is_file() else ""
        if text.strip().isdigit():
            return int(text)
        time.sleep(0.05)
    raise AssertionError("the child wrote no process id into %s" % path)


def python(code, *arguments, **options):
    return child.run([sys.executable, "-B", "-c", code, *[str(a) for a in arguments]],
                     env=dict(os.environ), cwd=HERE, capture=True, echo=False, **options)


class PeakOfMemory(unittest.TestCase):
    def test_a_child_that_holds_a_stated_amount_is_measured_between_that_amount_and_twice_it(self):
        amount = 256 * MIB
        outcome = python(HOLD, amount)
        self.assertEqual(outcome.status, 0, outcome.output)
        self.assertIsNotNone(outcome.peak)
        self.assertGreaterEqual(outcome.peak, amount)
        self.assertLessEqual(outcome.peak, 2 * amount)

    def test_a_smaller_child_after_a_larger_one_is_not_reported_with_the_peak_of_the_first(self):
        large, small = 256 * MIB, 32 * MIB
        first = python(HOLD, large)
        second = python(HOLD, small)
        self.assertGreaterEqual(first.peak, large)
        self.assertGreaterEqual(second.peak, small)
        self.assertLess(second.peak, large // 2)

    def test_two_children_of_one_size_are_measured_alike(self):
        amount = 64 * MIB
        readings = [python(HOLD, amount).peak for _ in range(2)]
        self.assertLess(abs(readings[0] - readings[1]), 16 * MIB, readings)


class OneChild(unittest.TestCase):
    def test_the_status_and_the_output_are_those_of_the_child(self):
        outcome = python("import sys; print('written'); sys.stderr.write('also\\n'); sys.exit(3)")
        self.assertEqual(outcome.status, 3)
        self.assertIn("written", outcome.output)
        self.assertIn("also", outcome.output)
        self.assertFalse(outcome.ended)

    def test_only_the_given_environment_reaches_the_child(self):
        env = {name: os.environ[name] for name in ("PATH", "SYSTEMROOT") if name in os.environ}
        env["GIVEN"] = "yes"
        os.environ["GEFE_SELF_TEST_OF_THE_CALLER"] = "must not arrive"
        try:
            outcome = child.run([sys.executable, "-B", "-c",
                                 "import os; print(os.environ.get('GIVEN'), "
                                 "os.environ.get('GEFE_SELF_TEST_OF_THE_CALLER'))"],
                                env=env, cwd=HERE, capture=True, echo=False)
        finally:
            del os.environ["GEFE_SELF_TEST_OF_THE_CALLER"]
        self.assertEqual(outcome.output.strip(), "yes None")

    def test_a_child_whose_time_is_up_is_ended_with_what_it_started(self):
        # The child starts a child of its own, and both would sleep for a minute.
        code = ("import subprocess, sys, time; "
                "subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(60)']); time.sleep(60)")
        outcome = python(code, limit=1.0)
        self.assertTrue(outcome.ended)
        self.assertNotEqual(outcome.status, 0)
        self.assertLess(outcome.seconds, 30)

    @unittest.skipIf(child.WINDOWS, "process groups and sessions are those of POSIX")
    def test_what_a_child_started_in_another_group_is_ended_with_it(self):
        with tempfile.TemporaryDirectory() as folder:
            note = pathlib.Path(folder) / "pid"
            outcome = python(APART, note, limit=1.5)
            inner = written(note)
            self.assertTrue(outcome.ended)
            # Not after the minute that the inner process would sleep: it was ended.
            self.assertLess(outcome.seconds, 30)
            self.assertTrue(gone(inner), "the process %d of another group still runs" % inner)

    @unittest.skipIf(child.WINDOWS, "process groups and sessions are those of POSIX")
    def test_the_family_of_a_child_holds_what_it_started_in_another_group(self):
        with tempfile.TemporaryDirectory() as folder:
            note = pathlib.Path(folder) / "pid"
            seen = {}

            def started(process):
                seen["inner"] = written(note)
                seen["family"] = child.family(process.pid)
                seen["outer"] = process.pid
                child.end(process)
            python(APART, note, started=started)
        self.assertIn(seen["outer"], seen["family"])
        self.assertIn(seen["inner"], seen["family"])
        self.assertNotIn(os.getpid(), seen["family"])
        self.assertTrue(gone(seen["inner"]))

    def test_ending_a_child_that_has_ended_does_nothing(self):
        seen = {}
        outcome = python("print('done')", started=lambda process: seen.update(process=process))
        self.assertEqual(outcome.status, 0)
        # The status is known, so nothing is signalled: the process id may belong to another by now.
        self.assertIsNotNone(seen["process"].returncode)
        child.end(seen["process"])

    @unittest.skipIf(child.WINDOWS, "the signals are those of POSIX")
    def test_a_request_to_end_the_script_ends_its_child_too(self):
        # A script as `gate.py` and `heavy.py` are: it runs a child that would sleep for a minute.
        # The interrupt from the keyboard is one of the requests, and ends the script by the same exception.
        # The script takes it whatever this test was started with.
        script = ("import os, signal, sys\n"
                  "sys.path.insert(0, %r)\n"
                  "import child\n"
                  "signal.signal(signal.SIGINT, signal.default_int_handler)\n"
                  "child.end_on_signals()\n"
                  "try:\n"
                  "    child.run([sys.executable, '-c', %r, sys.argv[1]], env=dict(os.environ), cwd=%r)\n"
                  "except child.Ended as ended:\n"
                  "    sys.exit(128 + ended.number)\n"
                  % (str(HERE), APART, str(HERE)))
        for number in (signal.SIGTERM, signal.SIGHUP, signal.SIGINT):
            with tempfile.TemporaryDirectory() as folder:
                note = pathlib.Path(folder) / "pid"
                outer = subprocess.Popen([sys.executable, "-B", "-c", script, str(note)],
                                         start_new_session=True)
                try:
                    inner = written(note)
                    outer.send_signal(number)
                    self.assertEqual(outer.wait(timeout=600), 128 + number)
                    self.assertTrue(gone(inner), "after signal %d the process %d still runs" % (number, inner))
                finally:
                    if outer.poll() is None:
                        outer.kill()

    @unittest.skipIf(child.WINDOWS, "the signals are those of POSIX")
    def test_a_second_request_to_end_the_script_does_not_interrupt_the_first(self):
        # The script says when its child runs, is told to end, and is told again at once and some more times:
        # a second request that were raised too would leave the block that ends the child. The interrupt
        # from the keyboard is one of the requests. The script takes it whatever this test was started with.
        script = ("import os, signal, sys\n"
                  "sys.path.insert(0, %r)\n"
                  "import child\n"
                  "signal.signal(signal.SIGINT, signal.default_int_handler)\n"
                  "child.end_on_signals()\n"
                  "try:\n"
                  "    child.run([sys.executable, '-c', %r, sys.argv[1]], env=dict(os.environ), cwd=%r)\n"
                  "except child.Ended as ended:\n"
                  "    sys.exit(128 + ended.number)\n"
                  % (str(HERE), APART, str(HERE)))
        for first, second in ((signal.SIGTERM, signal.SIGHUP), (signal.SIGHUP, signal.SIGTERM),
                              (signal.SIGTERM, signal.SIGTERM), (signal.SIGTERM, signal.SIGINT),
                              (signal.SIGINT, signal.SIGINT), (signal.SIGINT, signal.SIGTERM)):
            with tempfile.TemporaryDirectory() as folder:
                note = pathlib.Path(folder) / "pid"
                outer = subprocess.Popen([sys.executable, "-B", "-c", script, str(note)],
                                         start_new_session=True)
                try:
                    inner = written(note)
                    outer.send_signal(first)
                    for _ in range(40):
                        if outer.poll() is not None:
                            break
                        outer.send_signal(second)
                        time.sleep(0.001)
                    # Two requests that arrive together are handled in the order of their numbers, so
                    # the status names one of the two. Or the script is ended by a further one while it
                    # leaves, when its handler is gone: its child was ended before that.
                    self.assertIn(outer.wait(timeout=600), (128 + first, 128 + second, -first, -second))
                    self.assertTrue(gone(inner, patience=600.0), "after the signals %d and %d the process "
                                    "%d still runs" % (first, second, inner))
                    self.assertFalse(pathlib.Path(folder, "pid.ended_by_itself").exists(),
                                     "after the signals %d and %d nothing ended the process below the child: "
                                     "it came to its own end" % (first, second))
                finally:
                    if outer.poll() is None:
                        outer.kill()

    def test_a_request_counts_again_when_it_comes_clearly_later(self):
        # The handler itself, on a clock of the test. No signal is sent.
        kept = {number: signal.getsignal(number) for number in REQUESTS}
        now = [100.0]
        try:
            signal.signal(signal.SIGINT, signal.default_int_handler)
            child.end_on_signals(clock=lambda: now[0])
            handler = signal.getsignal(signal.SIGTERM)
            self.assertIs(signal.getsignal(signal.SIGINT), handler)
        finally:
            for number, before in kept.items():
                signal.signal(number, before)
        with self.assertRaises(child.Ended) as first:
            handler(signal.SIGTERM, None)
        self.assertEqual(first.exception.number, signal.SIGTERM)
        # Within the time: passed over, whichever request it is, and the time is counted from the one that
        # counted, not from the last one that was passed over.
        for later in (0.001, 5.0, child.AGAIN_SECONDS - 0.001):
            now[0] = 100.0 + later
            self.assertIsNone(handler(signal.SIGINT, None))
            self.assertIsNone(handler(signal.SIGTERM, None))
        now[0] = 100.0 + child.AGAIN_SECONDS
        with self.assertRaises(child.Ended) as again:
            handler(signal.SIGINT, None)
        self.assertEqual(again.exception.number, signal.SIGINT)
        now[0] += 1.0
        self.assertIsNone(handler(signal.SIGTERM, None))
        self.assertGreaterEqual(child.AGAIN_SECONDS, 5.0)

    def test_the_interrupt_from_the_keyboard_stays_ignored_where_the_script_was_started_so(self):
        kept = {number: signal.getsignal(number) for number in REQUESTS}
        try:
            signal.signal(signal.SIGINT, signal.SIG_IGN)
            child.end_on_signals()
            self.assertIs(signal.getsignal(signal.SIGINT), signal.SIG_IGN)
            self.assertIsNot(signal.getsignal(signal.SIGTERM), kept[signal.SIGTERM])
        finally:
            for number, before in kept.items():
                signal.signal(number, before)

    def test_the_time_of_a_child_is_measured(self):
        outcome = python("import time; time.sleep(0.5)")
        self.assertGreaterEqual(outcome.seconds, 0.5)
        self.assertLess(outcome.seconds, 20)


if __name__ == "__main__":
    unittest.main()
