"""Self-tests of the check of the configuration of the property tests."""
import pathlib
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import fixtures  # noqa: E402
import property_config  # noqa: E402

MODULE = "src/property_config.rs"
TESTS = "src/property_config/tests.rs"

TEXT = "//! The configuration of the property tests.\nuse proptest::test_runner::TestRunner;\n"
TESTS_TEXT = "use super::check;\n\n#[test]\nfn a_run_has_the_stated_number_of_cases() {}\n"
BOTH = {MODULE: TEXT, TESTS: TESTS_TEXT}


def found(files):
    """The problems of a workspace with `files`: text by package and by path in it."""
    with tempfile.TemporaryDirectory() as folder:
        packages = fixtures.base()
        root = fixtures.write(folder, packages)
        for name, by_path in files.items():
            for rel, text in by_path.items():
                path = root / packages[name]["folder"] / rel
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(text.encode("utf-8"))
        return property_config.problems(root)


class TheCopies(unittest.TestCase):
    def test_no_copy_is_accepted(self):
        self.assertEqual(found({}), [])

    def test_one_copy_is_accepted(self):
        self.assertEqual(found({"gefe-core": BOTH}), [])

    def test_copies_of_the_same_text_are_accepted(self):
        self.assertEqual(found({"gefe-core": BOTH, "gefe-engine": BOTH, "gefe-ga": BOTH, "joint-tests": BOTH}), [])

    def test_two_modules_that_differ_are_refused(self):
        other = dict(BOTH)
        other[MODULE] = TEXT + "// one line more\n"
        problems = found({"gefe-core": BOTH, "gefe-ga": other})
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("gefe-ga/src/property_config.rs differs from the copy of gefe-core", problems[0])

    def test_two_files_of_tests_that_differ_are_refused(self):
        other = dict(BOTH)
        other[TESTS] = TESTS_TEXT.replace("a_run_has", "no_run_has")
        problems = found({"gefe-core": BOTH, "gefe-ga": other})
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("gefe-ga/src/property_config/tests.rs differs from the copy of gefe-core", problems[0])

    def test_copies_that_differ_in_one_line_ending_are_refused(self):
        other = dict(BOTH)
        other[MODULE] = TEXT.replace("\n", "\r\n", 1)
        problems = found({"gefe-core": BOTH, "gefe-engine": BOTH, "joint-tests": other})
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("joint-tests", problems[0])

    def test_a_module_without_its_tests_is_refused(self):
        problems = found({"gefe-core": {MODULE: TEXT}})
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("gefe-core: has src/property_config.rs without src/property_config/tests.rs", problems[0])

    def test_tests_without_their_module_are_refused(self):
        problems = found({"gefe-core": {TESTS: TESTS_TEXT}})
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("gefe-core: has src/property_config/tests.rs without src/property_config.rs", problems[0])


class NothingGoesAround(unittest.TestCase):
    def test_a_test_that_calls_the_module_is_accepted(self):
        files = dict(BOTH)
        files["src/sum/tests.rs"] = ("use crate::property_config::check;\nuse proptest::prelude::prop_assert;\n\n"
                                     "#[test]\nfn a_sum() {\n    check(1, 100, &proptest::num::u8::ANY, |_| Ok(()));\n}\n")
        self.assertEqual(found({"gefe-core": files}), [])

    def test_the_macro_of_the_library_is_refused(self):
        files = dict(BOTH)
        files["src/sum/tests.rs"] = "use proptest::prelude::*;\n\nproptest! {\n    #[test]\n    fn a_sum(a in 0u8..9) {}\n}\n"
        problems = found({"gefe-core": files})
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("gefe-core/src/sum/tests.rs:3: the macro `proptest!`", problems[0])

    def test_the_macro_by_its_path_is_refused(self):
        files = dict(BOTH)
        files["tests/sum.rs"] = "proptest::proptest !(|(a in 0u8..9)| {});\n"
        problems = found({"joint-tests": files})
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("joint-tests/tests/sum.rs:1: the macro `proptest!`", problems[0])

    def test_a_runner_of_its_own_is_refused(self):
        files = dict(BOTH)
        files["src/sum/tests.rs"] = "fn run() {\n    let mut runner = proptest::test_runner::TestRunner::default();\n}\n"
        problems = found({"gefe-ga": files})
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("gefe-ga/src/sum/tests.rs:2: a runner of its own, `TestRunner`", problems[0])

    def test_a_configuration_of_its_own_is_refused(self):
        files = dict(BOTH)
        files["benches/sum.rs"] = "use proptest::prelude::ProptestConfig;\n"
        problems = found({"benches": files})
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("benches/benches/sum.rs:1: a configuration of its own, `ProptestConfig`", problems[0])

    def test_the_macro_is_refused_in_a_package_without_the_module(self):
        problems = found({"gefe-math": {"src/lib.rs": "proptest! {}\n"}})
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("gefe-math/src/lib.rs:1: the macro `proptest!`", problems[0])

    def test_the_tests_of_the_module_may_not_build_a_runner(self):
        files = dict(BOTH)
        files[TESTS] = TESTS_TEXT + "use proptest::test_runner::TestRunner;\n"
        problems = found({"gefe-core": files})
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("gefe-core/src/property_config/tests.rs:5: a runner of its own", problems[0])

    def test_other_macros_of_the_library_are_accepted(self):
        files = dict(BOTH)
        files["src/sum/tests.rs"] = ("use proptest::prelude::{prop_assert, prop_assert_eq, prop_oneof};\n"
                                     "fn proptest_strategy() {}\n// A proptest strategy.\n")
        self.assertEqual(found({"gefe-core": files}), [])

    def test_a_built_folder_is_not_read(self):
        files = dict(BOTH)
        files["target/debug/build/out.rs"] = "proptest! {}\n"
        self.assertEqual(found({"gefe-core": files}), [])


if __name__ == "__main__":
    unittest.main()
