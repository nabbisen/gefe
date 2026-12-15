"""Self-tests of the check of the configuration of the property tests."""
import pathlib
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import fixtures  # noqa: E402
import property_config  # noqa: E402

TEXT = "//! The configuration of the property tests.\npub const CASES: u32 = 256;\n"


def found(copies):
    with tempfile.TemporaryDirectory() as folder:
        packages = fixtures.base()
        root = fixtures.write(folder, packages)
        for name, text in copies.items():
            (root / packages[name]["folder"] / "src" / "property_config.rs").write_bytes(text.encode("utf-8"))
        return property_config.problems(root)


class PropertyConfig(unittest.TestCase):
    def test_no_copy_is_accepted(self):
        self.assertEqual(found({}), [])

    def test_one_copy_is_accepted(self):
        self.assertEqual(found({"gefe-core": TEXT}), [])

    def test_copies_of_the_same_text_are_accepted(self):
        self.assertEqual(found({"gefe-core": TEXT, "gefe-engine": TEXT, "gefe-ga": TEXT, "joint-tests": TEXT}), [])

    def test_two_copies_that_differ_are_refused(self):
        problems = found({"gefe-core": TEXT, "gefe-ga": TEXT.replace("256", "64")})
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("gefe-ga/src/property_config.rs differs from the copy of gefe-core", problems[0])

    def test_copies_that_differ_in_one_line_ending_are_refused(self):
        problems = found({"gefe-core": TEXT, "gefe-engine": TEXT, "joint-tests": TEXT.replace("\n", "\r\n", 1)})
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("joint-tests", problems[0])


if __name__ == "__main__":
    unittest.main()
