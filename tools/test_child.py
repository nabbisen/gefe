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


# What a child starts below itself in these tests. It writes its process id into the file of its first
# argument. Then it would sleep for a minute, in short pieces, and after each it makes the file `.pieces`
# beside that one a byte longer. A hold of the test with all that it started uses up one piece at most, so the
# length of that file is the time in which the process ran, in twentieths of a second and by no clock. Where the
# process comes to its own end, it says so in a third file, `.ended_by_itself`.
INNER = ("import os, sys, time\n"
         "open(sys.argv[1], 'w').write(str(os.getpid()))\n"
         "for _ in range(1200):\n"
         "    time.sleep(0.05)\n"
         "    open(sys.argv[1] + '.pieces', 'ab').write(b'.')\n"
         "open(sys.argv[1] + '.ended_by_itself', 'w').close()\n")

# Half of the minute of that process, in its pieces.
HALF_A_MINUTE = 600

# How often a run with a limit is made again where the limit came before the process below the child ran.
MEASURED_AGAIN = 5


def with_one_below(apart):
    """The code of a child that starts `INNER`: in a group of its own if `apart`, and else in the child's.

    The child would sleep for a minute too, in the same short pieces: a hold
    of a minute does not bring it to its own end.
    """
    return ("import subprocess, sys, time\n"
            "subprocess.Popen([sys.executable, '-c', %r, sys.argv[1]]%s)\n"
            "for _ in range(1200):\n"
            "    time.sleep(0.05)\n" % (INNER, ", process_group=0" if apart else ""))


APART = with_one_below(True)
TOGETHER = with_one_below(False)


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


def pieces(note):
    """How many pieces of its minute the process below a child slept: the time in which it ran."""
    path = pathlib.Path(str(note) + ".pieces")
    return path.stat().st_size if path.is_file() else 0


def at_rest(note, looks=20):
    """Whether the process below a child sleeps no further piece while this test looks, for a second."""
    before = pieces(note)
    for _ in range(looks):
        time.sleep(0.05)
    return pieces(note) == before


def ended_at_its_limit(code, folder, limit):
    """Runs a child that starts `INNER` with a limit, and gives its outcome and the file of the process id.

    The limit is counted by the clock. A hold of the test with all that it
    started can fall before the process below the child ran: then the limit
    comes with the end of the hold, the child is ended first, and nothing was
    measured. Such a run is made again, in a file of its own.
    """
    for attempt in range(MEASURED_AGAIN):
        note = pathlib.Path(folder) / ("pid%d" % attempt)
        outcome = python(code, note, limit=limit)
        # In every run, measured or not: the child was ended by its limit, and not before it. A lower
        # bound by the clock holds under a hold too, which only makes a time longer.
        if not outcome.ended:
            raise AssertionError("the child came to an end that was not that of its limit, with status %r "
                                 "and this output: %r" % (outcome.status, outcome.output))
        if outcome.seconds < limit:
            raise AssertionError("the child was ended after %.3f s, before its limit of %.3f s"
                                 % (outcome.seconds, limit))
        if note.is_file() and note.read_text().strip().isdigit():
            return outcome, note
    raise AssertionError("in each of %d runs the child was ended at its limit, and the process below it had "
                         "written no process id by then. The output of the last run: %r"
                         % (MEASURED_AGAIN, outcome.output))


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
        with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
            outcome, note = ended_at_its_limit(TOGETHER, folder, 1.0)
            self.assertTrue(outcome.ended)
            self.assertNotEqual(outcome.status, 0)
            self.assertTrue(at_rest(note), "the process below the child still runs")
            # It was ended well before the end of its minute. The time is the one in which it ran, and
            # no clock is read for it: a test that is held with all that it started takes as long as
            # the hold.
            self.assertLess(pieces(note), HALF_A_MINUTE)

    @unittest.skipIf(child.WINDOWS, "process groups and sessions are those of POSIX")
    def test_what_a_child_started_in_another_group_is_ended_with_it(self):
        with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
            outcome, note = ended_at_its_limit(APART, folder, 1.5)
            inner = int(note.read_text())
            self.assertTrue(outcome.ended)
            self.assertNotEqual(outcome.status, 0)
            self.assertTrue(gone(inner), "the process %d of another group still runs" % inner)
            # Well before the end of its minute, in the time in which it ran: see the test above.
            self.assertLess(pieces(note), HALF_A_MINUTE)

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
        # Between the half second of the child and the time of the whole call, by the same clock. A bound
        # in seconds would not hold for a test that is held with all that it started.
        begin = time.monotonic()
        outcome = python("import time; time.sleep(0.5)")
        whole = time.monotonic() - begin
        self.assertGreaterEqual(outcome.seconds, 0.5)
        self.assertLessEqual(outcome.seconds, whole)


if __name__ == "__main__":
    unittest.main()
