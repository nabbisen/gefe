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

    def test_a_module_with_the_name_of_the_built_folder_is_read(self):
        files = dict(BOTH)
        files["src/target/tests.rs"] = "proptest! {}\n"
        files["tests/target/mod.rs"] = "proptest! {}\n"
        problems = found({"gefe-core": files})
        self.assertEqual(len(problems), 2, problems)
        self.assertIn("gefe-core/src/target/tests.rs:1: the macro `proptest!`", problems[0])

    def test_the_macro_under_another_name_is_refused(self):
        for line in ("use proptest::proptest as renamed;", "use proptest::{prop_assert, proptest as renamed};",
                     "use proptest::prelude::{proptest  as  renamed};", "extern crate proptest as library;",
                     "use ::proptest as library;"):
            files = dict(BOTH)
            files["src/sum/tests.rs"] = line + "\n\nrenamed! {\n    #[test]\n    fn a_sum(a in 0u8..9) {}\n}\n"
            problems = found({"gefe-core": files})
            self.assertEqual(len(problems), 1, (line, problems))
            self.assertIn("gefe-core/src/sum/tests.rs:1: the library or its macro under another name", problems[0])

    def test_a_runner_whose_type_is_never_written_is_refused_where_it_is_used(self):
        files = dict(BOTH)
        files["src/sum/tests.rs"] = ("use proptest::strategy::{Strategy, ValueTree};\n\n#[test]\nfn a_sum() {\n"
                                     "    let mut runner = Default::default();\n"
                                     "    let tree = proptest::num::u8::ANY.new_tree(&mut runner);\n}\n")
        problems = found({"gefe-core": files})
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("gefe-core/src/sum/tests.rs:6: a value drawn without `check`, by `new_tree`", problems[0])

    def test_the_function_that_builds_a_runner_inside_is_refused(self):
        files = dict(BOTH)
        files["src/sum/tests.rs"] = "fn sane() {\n    proptest::strategy::check_strategy_sanity(0u8..9, None);\n}\n"
        problems = found({"gefe-core": files})
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("gefe-core/src/sum/tests.rs:2: a runner of the library's defaults", problems[0])

    def test_the_configuration_by_its_own_name_is_refused(self):
        files = dict(BOTH)
        files["src/sum/tests.rs"] = "fn configured() -> proptest::test_runner::Config {\n    todo!()\n}\n"
        problems = found({"gefe-core": files})
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("gefe-core/src/sum/tests.rs:1: a configuration of its own, `test_runner::Config`", problems[0])

    def test_the_parts_of_a_configuration_that_the_tests_of_the_module_read_are_accepted(self):
        files = dict(BOTH)
        files[TESTS] = TESTS_TEXT + "use proptest::test_runner::{RngAlgorithm, RngSeed};\n"
        self.assertEqual(found({"gefe-core": files}), [])

    def test_the_module_is_exempt_by_its_place_and_not_by_its_name(self):
        files = dict(BOTH)
        files["src/other/property_config.rs"] = "proptest! {}\n"
        problems = found({"gefe-core": files})
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("gefe-core/src/other/property_config.rs:1: the macro `proptest!`", problems[0])

    def test_the_configuration_by_its_path_with_blanks_is_refused(self):
        files = dict(BOTH)
        files["src/sum/tests.rs"] = "fn f() { let _ = proptest::test_runner :: Config::default(); }\n"
        problems = found({"gefe-core": files})
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("`test_runner::Config`", problems[0])

    def test_a_runner_and_a_new_tree_of_gefe_s_own_are_accepted(self):
        # Words that gefe may use for something else, in a source that does not name the library.
        files = dict(BOTH)
        files["src/tree.rs"] = "pub struct TestRunner;\npub fn new_tree() -> Tree { Tree }\n"
        self.assertEqual(found({"gefe-core": files}), [])
        # In a source that names it, each is refused, also in a call without the path.
        files["src/tree.rs"] = "use proptest::prelude::*;\nfn f(r: &mut R) { let _ = any::<u8>().new_tree(r); }\n"
        problems = found({"gefe-core": files})
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("by `new_tree`", problems[0])

    def test_the_default_range_of_sizes_is_refused(self):
        files = dict(BOTH)
        files["src/sum/tests.rs"] = "fn sizes() -> SizeRange { SizeRange::default() }\n"
        problems = found({"gefe-core": files})
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("`SizeRange::default`", problems[0])
        # A range that is stated is none of that.
        files["src/sum/tests.rs"] = "fn sizes() -> SizeRange { SizeRange::from(0..=8) }\n"
        self.assertEqual(found({"gefe-core": files}), [])


class TheModuleTakesNoDefault(unittest.TestCase):
    def test_a_value_from_a_default_in_the_module_is_refused(self):
        for line in ("        max_global_rejects: Config::default().max_global_rejects,\n",
                     "        ..Config::default()\n", "        ..Default::default()\n",
                     "    let config = Config { cases, ..Default :: default () };\n"):
            with self.subTest(line):
                files = dict(BOTH)
                files[MODULE] = TEXT + line
                problems = found({"gefe-core": files})
                self.assertEqual(len(problems), 1, problems)
                self.assertIn("gefe-core/src/property_config.rs:3: a value from a default", problems[0])

    def test_a_comment_of_the_module_may_speak_of_a_default(self):
        files = dict(BOTH)
        files[MODULE] = TEXT + "/// No value is taken from `Config::default()`.\n    // Nor from `default()`.\n"
        self.assertEqual(found({"gefe-core": files}), [])

    def test_each_copy_is_looked_at(self):
        files = dict(BOTH)
        files[MODULE] = TEXT + "..Config::default()\n"
        problems = found({"gefe-core": files, "gefe-ga": files})
        self.assertEqual(len(problems), 2, problems)


class NoFileOfFailures(unittest.TestCase):
    def test_a_file_that_only_speaks_of_regressions_is_accepted(self):
        files = dict(BOTH)
        files["notes/known-regressions"] = "None.\n"
        files["notes/known-regressions.md"] = "None.\n"
        files["src/regressions.rs"] = "//! Tests of regressions.\n"
        self.assertEqual(found({"gefe-core": files}), [])

    def test_a_file_of_failures_by_the_library_s_other_name_is_refused(self):
        files = dict(BOTH)
        files["src/sum/tests.regressions"] = "cc 2cf9\n"
        self.assertEqual(len(found({"gefe-core": files})), 1)

    def test_a_file_of_failures_beside_a_source_is_refused(self):
        files = dict(BOTH)
        files["src/sum/tests.proptest-regressions"] = "cc 2cf9 # shrinks to 1000\n"
        problems = found({"gefe-core": files})
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("gefe-core/src/sum/tests.proptest-regressions: a file of failures", problems[0])

    def test_a_file_of_failures_with_a_suffix_of_its_own_is_refused(self):
        files = dict(BOTH)
        files["src/property_config.review-regressions"] = "cc 2cf9\n"
        self.assertEqual(len(found({"gefe-core": files})), 1)

    def test_the_folder_of_failures_is_refused(self):
        files = dict(BOTH)
        files["proptest-regressions/sum/tests.txt"] = "cc 2cf9\n"
        problems = found({"gefe-core": files})
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("gefe-core/proptest-regressions: a file of failures", problems[0])

    def test_it_is_refused_in_a_package_without_the_module(self):
        self.assertEqual(len(found({"gefe-ga": {"tests/a.proptest-regressions": "cc 2cf9\n"}})), 1)

    def test_a_source_that_tests_regressions_is_accepted(self):
        files = dict(BOTH)
        files["tests/regressions.rs"] = "#[test]\nfn a() {}\n"
        files["src/regressions/tests.rs"] = "#[test]\nfn a() {}\n"
        self.assertEqual(found({"gefe-core": files}), [])

    def test_a_built_folder_is_not_read(self):
        files = dict(BOTH)
        files["target/debug/a.proptest-regressions"] = "cc 2cf9\n"
        self.assertEqual(found({"gefe-core": files}), [])


if __name__ == "__main__":
    unittest.main()
