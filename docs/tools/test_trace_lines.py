#!/usr/bin/env python3
"""Tests of trace_lines.py: what it has to accept, and what it has to refuse.

Usage: python3 -B docs/tools/test_trace_lines.py
"""
import pathlib
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import trace_lines  # noqa: E402

KNOWN = {"ENG-09", "ENG-15", "INV-05", "TH-24", "LIM-population"}


def run(files):
    """Read a tree made of {relative path: text}."""
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        for name, text in files.items():
            path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        return trace_lines.read(root, KNOWN)


def names_of(res):
    return {t.name: names for t, names in res.by_test.items()}


class Accepted(unittest.TestCase):
    def test_no_sources(self):
        res = run({"README.md": "nothing"})
        self.assertEqual((res.errors, res.lines, res.files, len(res.by_test)), ([], 0, 0, 0))

    def test_one_test(self):
        res = run({"crates/a/src/x/tests.rs":
                   "// trace: ENG-09 INV-05\n#[test]\nfn elite_stays() {}\n"})
        self.assertEqual(res.errors, [])
        self.assertEqual(names_of(res), {"elite_stays": ["ENG-09", "INV-05"]})
        test = next(iter(res.by_test))
        self.assertEqual((test.file, test.line), ("crates/a/src/x/tests.rs", 3))

    def test_attributes_and_comments_between(self):
        res = run({"crates/a/src/t.rs":
                   "// trace: TH-24\n// why this matters\n#[test]\n#[should_panic]\nfn refuses() {}\n"})
        self.assertEqual(res.errors, [])
        self.assertEqual(names_of(res), {"refuses": ["TH-24"]})

    def test_block_of_tests(self):
        res = run({"crates/a/src/t.rs":
                   "// trace: ENG-15\nmod refusals {\n    #[test]\n    fn zero() {}\n\n"
                   "    fn helper() {}\n\n    #[test]\n    fn above() {\n        if true {\n        }\n    }\n}\n\n"
                   "#[test]\nfn outside() {}\n"})
        self.assertEqual(res.errors, [])
        self.assertEqual(names_of(res), {"zero": ["ENG-15"], "above": ["ENG-15"]})

    def test_property_test_is_an_ordinary_test(self):
        res = run({"crates/a/src/t.rs":
                   "// trace: INV-05\n#[test]\nfn holds() {\n"
                   "    check(1, 100, &ANY, |x| {\n        prop_assert!(x == x);\n        Ok(())\n    });\n}\n"})
        self.assertEqual(res.errors, [])
        self.assertEqual(names_of(res), {"holds": ["INV-05"]})

    def test_block_of_the_test_library_is_an_error(self):
        res = run({"crates/a/src/t.rs":
                   "// trace: INV-05\nproptest! {\n    #![proptest_config(config())]\n\n    #[test]\n"
                   "    fn holds(x in any::<u64>()) {\n        prop_assert!(x == x);\n    }\n}\n"})
        self.assertEqual(len(res.errors), 1, res.errors)
        self.assertIn("above neither a test nor a group of tests: proptest! {", res.errors[0])
        self.assertEqual(names_of(res), {})

    def test_module_in_its_file(self):
        res = run({
            "crates/a/src/rng.rs": "// trace: TH-24\n#[cfg(test)]\nmod tests;\n",
            "crates/a/src/rng/tests.rs": "mod below;\n\n#[test]\nfn one() {}\n",
            "crates/a/src/rng/tests/below.rs": "#[test]\nfn two() {}\n",
        })
        self.assertEqual(res.errors, [])
        self.assertEqual(names_of(res), {"one": ["TH-24"], "two": ["TH-24"]})

    def test_module_declared_in_the_root_of_a_crate(self):
        res = run({
            "joint-tests/src/lib.rs": "// trace: ENG-09\n#[cfg(test)]\nmod optima;\n",
            "joint-tests/src/optima.rs": "#[test]\nfn found() {}\n",
        })
        self.assertEqual(res.errors, [])
        self.assertEqual(names_of(res), {"found": ["ENG-09"]})

    def test_a_test_and_its_group_are_joined(self):
        res = run({"crates/a/src/t.rs":
                   "// trace: ENG-15\nmod m {\n    // trace: TH-24 ENG-15\n    #[test]\n    fn t() {}\n}\n"})
        self.assertEqual(res.errors, [])
        self.assertEqual(sorted(names_of(res)["t"]), ["ENG-15", "TH-24"])

    def test_tests_that_do_not_run_are_not_counted_in_a_group(self):
        res = run({"crates/a/src/t.rs":
                   "// trace: ENG-15\nmod m {\n    #[test]\n    #[ignore]\n    fn slow() {}\n\n"
                   "    #[test]\n    #[cfg(gefe_fresh_seeds)]\n    fn fresh() {}\n\n    #[test]\n    fn runs() {}\n}\n"})
        self.assertEqual(res.errors, [])
        self.assertEqual(names_of(res), {"runs": ["ENG-15"]})

    def test_a_test_that_only_the_interpreter_leaves_out(self):
        res = run({"crates/a/src/t.rs":
                   "// trace: ENG-09\n#[test]\n#[cfg_attr(miri, ignore)]\nfn long() {}\n\n"
                   "// trace: ENG-15\nmod m {\n    #[test]\n    #[cfg_attr(miri, ignore)]\n    fn also_long() {}\n}\n"})
        self.assertEqual(res.errors, [])
        self.assertEqual(names_of(res), {"long": ["ENG-09"], "also_long": ["ENG-15"]})

    def test_a_test_of_a_script(self):
        res = run({"tools/checks/test_rules.py":
                   "import unittest\n\n\nclass Rules(unittest.TestCase):\n"
                   "    # trace: TH-24\n    def test_refuses(self):\n        pass\n\n"
                   "    def helper(self):\n        pass\n"})
        self.assertEqual(res.errors, [])
        self.assertEqual(names_of(res), {"test_refuses": ["TH-24"]})
        self.assertEqual(next(iter(res.by_test)).file, "tools/checks/test_rules.py")

    def test_a_class_of_tests_of_a_script(self):
        res = run({"tools/checks/test_rules.py":
                   "import unittest\n\n\n# trace: TH-24 ENG-15\nclass Rules(unittest.TestCase):\n"
                   "    def setUp(self):\n        pass\n\n    def test_one(self):\n        if True:\n            pass\n\n"
                   "    @unittest.skip(\"later\")\n    def test_skipped(self):\n        pass\n\n"
                   "    def test_two(self):\n        pass\n\n\nclass Other(unittest.TestCase):\n"
                   "    def test_three(self):\n        pass\n"})
        self.assertEqual(res.errors, [])
        self.assertEqual(names_of(res), {"Rules.test_one": ["TH-24", "ENG-15"], "Rules.test_two": ["TH-24", "ENG-15"]})

    def test_a_sentence_in_a_script(self):
        res = run({"tools/gate.py": "# trace the calls of the child\ndef run():\n    pass\n"})
        self.assertEqual((res.errors, res.lines, res.files), ([], 0, 1))

    def test_build_output_is_not_read(self):
        res = run({"crates/a/target/debug/x.rs": "// trace: NOPE\nfn x() {}\n"})
        self.assertEqual((res.errors, res.files), ([], 0))

    def test_a_sentence_that_begins_with_the_word(self):
        res = run({"crates/a/src/t.rs":
                   "// trace of the stream, for the reader\n// Trace the path back.\nfn helper() {}\n"})
        self.assertEqual((res.errors, res.lines), ([], 0))

    def test_by_name(self):
        res = run({"crates/a/src/t.rs":
                   "// trace: ENG-09\n#[test]\nfn a() {}\n\n// trace: ENG-09 TH-24\n#[test]\nfn b() {}\n"})
        by = res.by_name()
        self.assertEqual([t.name for t in by["ENG-09"]], ["a", "b"])
        self.assertEqual([t.name for t in by["TH-24"]], ["b"])

    def test_by_name_is_in_the_order_of_file_and_line(self):
        res = run({
            "crates/a/src/rng.rs": "// trace: ENG-09\n#[cfg(test)]\nmod tests;\n",
            "crates/a/src/rng/tests.rs": "#[test]\nfn first() {}\n\n// trace: ENG-09 TH-24\n#[test]\nfn second() {}\n",
        })
        self.assertEqual(res.errors, [])
        self.assertEqual([t.name for t in res.by_name()["ENG-09"]], ["first", "second"])


class Refused(unittest.TestCase):
    def one_error(self, files, part):
        res = run(files)
        self.assertEqual(len(res.errors), 1, res.errors)
        self.assertIn(part, res.errors[0])
        self.assertEqual(len(res.by_test), 0)
        return res

    def test_unknown_name(self):
        res = run({"crates/a/src/t.rs": "// trace: ENG-99\n#[test]\nfn t() {}\n"})
        self.assertEqual(len(res.errors), 1)
        self.assertIn("ENG-99 does not exist", res.errors[0])

    def test_forms_that_are_not_the_form(self):
        for line in ("//trace: ENG-09", "// Trace: ENG-09", "// trace ENG-09", "// trace:  ENG-09",
                     "// trace: ENG-09, TH-24 ", "/// trace: ENG-09", "// trace:"):
            with self.subTest(line=line):
                self.one_error({"crates/a/src/t.rs": line + "\n#[test]\nfn t() {}\n"}, "not of the form")

    def test_named_twice(self):
        res = run({"crates/a/src/t.rs": "// trace: ENG-09 ENG-09\n#[test]\nfn t() {}\n"})
        self.assertEqual(len(res.errors), 1)
        self.assertIn("named twice", res.errors[0])

    def test_above_a_helper(self):
        self.one_error({"crates/a/src/t.rs": "// trace: ENG-09\nfn helper() {}\n"}, "which is no test")

    def test_above_an_ignored_test(self):
        self.one_error({"crates/a/src/t.rs": "// trace: ENG-09\n#[test]\n#[ignore]\nfn t() {}\n"}, "ignored")

    def test_above_a_test_left_out_by_a_flag(self):
        self.one_error({"crates/a/src/t.rs": "// trace: ENG-09\n#[cfg(gefe_fresh_seeds)]\n#[test]\nfn t() {}\n"},
                       "a flag can leave out")

    def test_above_a_group_left_out_by_a_flag(self):
        self.one_error({"crates/a/src/t.rs":
                        "// trace: ENG-09\n#[cfg(feature = \"x\")]\nmod m {\n    #[test]\n    fn t() {}\n}\n"},
                       "a flag can leave out")

    def test_an_empty_line_between(self):
        self.one_error({"crates/a/src/t.rs": "// trace: ENG-09\n\n#[test]\nfn t() {}\n"}, "directly above")

    def test_at_the_end_of_a_file(self):
        self.one_error({"crates/a/src/t.rs": "#[test]\nfn t() {}\n// trace: ENG-09\n"}, "directly above")

    def test_above_something_else(self):
        self.one_error({"crates/a/src/t.rs": "// trace: ENG-09\nconst N: usize = 1;\n"}, "neither a test nor a group")

    def test_two_lines_above_one_test(self):
        res = run({"crates/a/src/t.rs": "// trace: ENG-09\n// trace: TH-24\n#[test]\nfn t() {}\n"})
        self.assertEqual(len(res.errors), 1, res.errors)
        self.assertIn("two trace lines", res.errors[0])
        self.assertEqual(names_of(res), {"t": ["TH-24"]})

    def test_a_group_without_a_test(self):
        self.one_error({"crates/a/src/t.rs": "// trace: ENG-09\nmod m {\n    fn helper() {}\n}\n"},
                       "without a test")

    def test_a_module_without_its_file(self):
        self.one_error({"crates/a/src/t.rs": "// trace: ENG-09\n#[cfg(test)]\nmod tests;\n"}, "was not found")

    def test_a_block_that_does_not_end(self):
        self.one_error({"crates/a/src/t.rs": "// trace: ENG-09\nmod m {\n    #[test]\n    fn t() {}\n  }\n"},
                       "end of the block")

    def test_a_group_ignored_by_another_flag_under_the_interpreter(self):
        self.one_error({"crates/a/src/t.rs": "// trace: ENG-09\n#[test]\n#[cfg_attr(windows, ignore)]\nfn t() {}\n"},
                       "a flag can leave out")

    def test_script_above_a_helper(self):
        self.one_error({"tools/x.py": "# trace: TH-24\ndef helper():\n    pass\n"}, "which is no test")

    def test_script_above_a_skipped_test(self):
        self.one_error({"tools/x.py": "# trace: TH-24\n@unittest.skip(\"no\")\ndef test_a(self):\n    pass\n"}, "skipped")

    def test_script_above_a_skipped_class(self):
        self.one_error({"tools/x.py":
                        "# trace: TH-24\n@unittest.skipIf(True, \"no\")\nclass A(unittest.TestCase):\n"
                        "    def test_a(self):\n        pass\n"}, "skipped")

    def test_script_class_without_a_test(self):
        self.one_error({"tools/x.py": "# trace: TH-24\nclass A:\n    def helper(self):\n        pass\n"},
                       "without a test")

    def test_script_forms_that_are_not_the_form(self):
        for line in ("#trace: TH-24", "# Trace: TH-24", "# trace TH-24", "# trace: TH-24,"):
            with self.subTest(line=line):
                res = run({"tools/x.py": line + "\ndef test_a():\n    pass\n"})
                self.assertEqual(len(res.errors), 1, res.errors)

    def test_script_unknown_name(self):
        res = run({"tools/x.py": "# trace: TH-99\ndef test_a():\n    pass\n"})
        self.assertEqual(len(res.errors), 1)
        self.assertIn("TH-99 does not exist", res.errors[0])

    def test_script_an_empty_line_between(self):
        self.one_error({"tools/x.py": "# trace: TH-24\n\ndef test_a():\n    pass\n"}, "directly above")

    def test_in_the_benchmarks(self):
        self.one_error({"benches/src/main.rs": "// trace: ENG-09\nfn main() {}\n"}, "outside the tests")


if __name__ == "__main__":
    unittest.main()
