"""Self-tests of the reading of one child process: its peak of memory, its time, its end."""
import os
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import child  # noqa: E402

HERE = pathlib.Path(__file__).resolve().parent
MIB = 2 ** 20

# A child that holds `amount` bytes of memory that it has written to.
HOLD = "import sys; held = bytearray(b'\\x01') * int(sys.argv[1]); print(len(held))"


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

    def test_the_time_of_a_child_is_measured(self):
        outcome = python("import time; time.sleep(0.5)")
        self.assertGreaterEqual(outcome.seconds, 0.5)
        self.assertLess(outcome.seconds, 20)


if __name__ == "__main__":
    unittest.main()
