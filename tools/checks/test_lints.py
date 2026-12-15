"""Self-tests of the lists of lints and of forbidden methods and macros.

A list that is never tried proves nothing: a name that is misspelled, or a
path that the tool does not resolve, forbids nothing and says nothing. This
test makes a workspace in a temporary folder, with the lints of the real
manifest and the real `clippy.toml` as they are, and with one line for each
rule that breaks it. It holds that each such line is reported under the name
of its rule. A twin without those lines is reported nowhere.

The lines are this test's own list, written from RFC 001, and not read from
the configuration: an entry that is taken out of the configuration thereby
fails the test.

So is the level of each lint. A lint that only warns is reported under its
name all the same, and a build with it passes: the test therefore holds the
level in the manifest against its own table, and holds that the tool reports
the line as an error. `unsafe_code` is forbidden and not only denied: a line
that allows it for one item is itself an error, which a probe of its own tries.

Standard library only.
"""
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent

DOC = '#[doc = "A probe."] '
USED = DOC + "#[must_use] "

# What stands in both twins, and is reported nowhere.
SCAFFOLD = [
    "//! A probe of the lints.",
    DOC + "#[derive(Debug, Clone, Copy)] pub struct Shape;",
    DOC + "pub const ONE: f64 = 1.5;",
    DOC + "pub fn result() -> Result<u8, u8> { Ok(0) }",
    "#[cfg(gefe_fresh_seeds)] " + DOC + "pub fn a_flag_that_exists() {}",
]

# name of the probe -> (the lint that has to report it, the line, a text of the report)
LINTS = {
    "unsafe_code": ("unsafe_code", DOC + "pub unsafe fn probe() {}", "unsafe"),
    "unwrap_used": ("clippy::unwrap_used", USED + "pub fn probe(x: Option<u8>) -> u8 { x.unwrap() }", ""),
    "expect_used": ("clippy::expect_used", USED + 'pub fn probe(x: Option<u8>) -> u8 { x.expect("e") }', ""),
    "panic": ("clippy::panic", DOC + 'pub fn probe() { panic!("p") }', ""),
    "unreachable": ("clippy::unreachable", DOC + "pub fn probe() { unreachable!() }", ""),
    "todo": ("clippy::todo", DOC + "pub fn probe() { todo!() }", ""),
    "unimplemented": ("clippy::unimplemented", DOC + "pub fn probe() { unimplemented!() }", ""),
    "cast_possible_truncation": ("clippy::cast_possible_truncation",
                                 USED + "pub fn probe(x: u64) -> u8 { x as u8 }", ""),
    "cast_possible_wrap": ("clippy::cast_possible_wrap", USED + "pub fn probe(x: u64) -> i64 { x as i64 }", ""),
    "cast_sign_loss": ("clippy::cast_sign_loss", USED + "pub fn probe(x: i64) -> u64 { x as u64 }", ""),
    "cast_precision_loss": ("clippy::cast_precision_loss", USED + "pub fn probe(x: u64) -> f64 { x as f64 }", ""),
    "float_cmp": ("clippy::float_cmp", USED + "pub fn probe(x: f64, y: f64) -> bool { x == y }", ""),
    "float_cmp_const": ("clippy::float_cmp_const", USED + "pub fn probe(x: f64) -> bool { x == ONE }", ""),
    "iter_over_hash_type": ("clippy::iter_over_hash_type",
                            USED + "pub fn probe(m: &std::collections::HashMap<u8, u8>) -> u8 "
                                   "{ let mut n = 0; for k in m.keys() { n ^= *k; } n }", ""),
    "print_stdout": ("clippy::print_stdout", DOC + 'pub fn probe() { println!("x"); }', ""),
    "print_stderr": ("clippy::print_stderr", DOC + 'pub fn probe() { eprintln!("x"); }', ""),
    "dbg_macro": ("clippy::dbg_macro", USED + "pub fn probe(x: u8) -> u8 { dbg!(x) }", ""),
    "missing_docs": ("missing_docs", "pub fn probe() {}", ""),
    "must_use_candidate": ("clippy::must_use_candidate", DOC + "pub fn probe(x: u8) -> u8 { x }", ""),
    "return_self_not_must_use": ("clippy::return_self_not_must_use",
                                 "impl Shape { " + DOC + "pub fn probe(self) -> Self { self } }", ""),
    "unused_must_use": ("unused_must_use", DOC + "pub fn probe() { result(); }", ""),
    "missing_debug_implementations": ("missing_debug_implementations", DOC + "pub struct Probe;", ""),
    "unexpected_cfgs": ("unexpected_cfgs", "#[cfg(gefe_fresh_seed)] " + DOC + "pub fn probe() {}",
                        "gefe_fresh_seed"),
}

# The level of each lint in the manifest, from the table of RFC 001. `forbid`: no line of the code
# can allow it. `warn`: the one lint that a developer may see as a warning; the gate `lint` turns
# every warning into an error.
LEVELS = {name: "deny" for name, _, _ in LINTS.values()}
LEVELS.update({"clippy::disallowed_methods": "deny", "clippy::disallowed_macros": "deny",
               "unsafe_code": "forbid", "missing_docs": "warn"})
# What the tool calls a report of each level.
REPORTED_AS = {"forbid": "error", "deny": "error", "warn": "warning"}

# A line that allows `unsafe` for one item. Under `forbid` the line is itself an error, with this
# code; under `deny` it would be accepted, and the item with it.
ALLOWED_UNSAFE = "#[allow(unsafe_code)] " + DOC + "pub unsafe fn probe() {}"
FORBIDDEN = "E0453"

MATH = "pub fn probe(x: f64) -> f64 { x.%s }"
MATH_METHODS = {
    "sqrt": "sqrt()", "cbrt": "cbrt()", "hypot": "hypot(x)", "ln": "ln()", "ln_1p": "ln_1p()", "log": "log(x)",
    "log2": "log2()", "log10": "log10()", "exp": "exp()", "exp2": "exp2()", "exp_m1": "exp_m1()",
    "powf": "powf(x)", "powi": "powi(2)", "sin": "sin()", "cos": "cos()", "tan": "tan()",
    "sin_cos": "sin_cos().0", "asin": "asin()", "acos": "acos()", "atan": "atan()", "atan2": "atan2(x)",
    "sinh": "sinh()", "cosh": "cosh()", "tanh": "tanh()", "asinh": "asinh()", "acosh": "acosh()",
    "atanh": "atanh()", "floor": "floor()", "ceil": "ceil()", "round": "round()",
    "round_ties_even": "round_ties_even()", "trunc": "trunc()", "fract": "fract()", "mul_add": "mul_add(x, x)",
    "min": "min(x)", "max": "max(x)", "clamp": "clamp(0.0, 1.0)",
}

METHODS = {"f64::" + name: USED + MATH % call for name, call in MATH_METHODS.items()}
HIDDEN_INPUT = {
    "std::env::var": USED + 'pub fn probe() -> bool { std::env::var("A").is_ok() }',
    "std::env::var_os": USED + 'pub fn probe() -> bool { std::env::var_os("A").is_some() }',
    "std::env::vars": USED + "pub fn probe() -> usize { std::env::vars().count() }",
    "std::env::vars_os": USED + "pub fn probe() -> usize { std::env::vars_os().count() }",
    "std::backtrace::Backtrace::capture":
        USED + "pub fn probe() -> std::backtrace::Backtrace { std::backtrace::Backtrace::capture() }",
    "std::backtrace::Backtrace::force_capture":
        USED + "pub fn probe() -> std::backtrace::Backtrace { std::backtrace::Backtrace::force_capture() }",
}
CLOCKS = {
    "std::time::Instant::now": USED + "pub fn probe() -> std::time::Instant { std::time::Instant::now() }",
    "std::time::Instant::elapsed":
        USED + "pub fn probe(i: std::time::Instant) -> std::time::Duration { i.elapsed() }",
    "std::time::SystemTime::now": USED + "pub fn probe() -> std::time::SystemTime { std::time::SystemTime::now() }",
    "std::time::SystemTime::elapsed": USED + "pub fn probe(t: std::time::SystemTime) -> bool { t.elapsed().is_ok() }",
}
THREADS = {
    "std::thread::spawn": USED + "pub fn probe() -> bool { std::thread::spawn(|| ()).join().is_ok() }",
    "std::thread::Scope::spawn": DOC + "pub fn probe() { std::thread::scope(|s| { let _h = s.spawn(|| ()); }); }",
}
FILES = {
    "std::fs::File::create": USED + 'pub fn probe() -> bool { std::fs::File::create("a").is_ok() }',
    "std::fs::rename": USED + 'pub fn probe() -> bool { std::fs::rename("a", "b").is_ok() }',
    "std::fs::write": USED + 'pub fn probe() -> bool { std::fs::write("a", "b").is_ok() }',
}
METHODS.update(HIDDEN_INPUT)
METHODS.update(CLOCKS)
METHODS.update(THREADS)
METHODS.update(FILES)

MACROS = {
    "std::print": DOC + 'pub fn probe() { print!("x"); }',
    "std::println": DOC + 'pub fn probe() { println!("x"); }',
    "std::eprint": DOC + 'pub fn probe() { eprint!("x"); }',
    "std::eprintln": DOC + 'pub fn probe() { eprintln!("x"); }',
    "std::dbg": USED + "pub fn probe(x: u8) -> u8 { dbg!(x) }",
}

# A crate without the standard library has these three methods of `f64`. The
# other forbidden paths do not exist there, and the lists have to be accepted
# all the same.
NO_STD = {"f64::" + name: USED + "pub fn probe(x: f64) -> f64 { x.%s }" % MATH_METHODS[name]
          for name in ("min", "max", "clamp")}

# What code of tests may do, and what it may not. A line that ends in `//~ LINT`
# has to be reported under that lint, and is left out of the twin. `//~ -` only
# leaves a line out of the twin.
TEST_MODULE = """\
#[cfg(test)]
mod tests {
    fn helper(x: Option<u8>) -> u8 { x.unwrap() }
    fn parsed(text: &str) -> Result<u8, core::num::ParseIntError> { text.parse() }
    #[test]
    fn allowed() {
        let numbers = [1_u8, 2];
        assert_eq!(helper(numbers.first().copied()), 1);
        assert_eq!(numbers[1], 2);
        assert_eq!(parsed("3").expect("a number"), 3);
        if parsed("x").is_ok() { panic!("no number"); }
    }
    #[test] fn a_forbidden_method_in_a_test() { assert!(2.0_f64.sqrt() > 1.0); } //~ clippy::disallowed_methods
    #[test] fn a_printing_macro_in_a_test() { println!("x"); } //~ clippy::disallowed_macros
}
"""
INTEGRATION_TEST = """\
//! An integration test.
fn helper(x: Option<u8>) -> u8 { x.unwrap_or(0) }
fn unwrapping_helper(x: Option<u8>) -> u8 { x.unwrap() } //~ clippy::unwrap_used
#[test] fn a_helper_outside_a_test_function() { assert_eq!(unwrapping_helper(Some(1)), 1); } //~ -
#[test]
fn inside_a_test_function() {
    let numbers = [1_u8];
    assert_eq!(helper(numbers.first().copied()), 1);
    assert_eq!(numbers.first().copied().unwrap(), 1);
}
"""
# The one reviewed line at the top of a file of an integration test (RFC 001): it
# names what the helpers of the file use, and then nothing is reported.
WITH_ITS_LINE = """\
//! An integration test whose helper unwraps, with the line that says so.
#![expect(clippy::unwrap_used, reason = "a helper of this test unwraps what the test gave it")]
fn unwrapping_helper(x: Option<u8>) -> u8 { x.unwrap() }
#[test]
fn a_helper_outside_a_test_function() { assert_eq!(unwrapping_helper(Some(1)), 1); }
"""
EXAMPLE = """\
//! An example.
fn first(numbers: &[u8]) -> u8 { numbers.first().copied().unwrap() } //~ clippy::unwrap_used
fn main() {
    let numbers = [1_u8];
    assert_eq!(first(&numbers), 1); //~ -
    assert_eq!(numbers.len(), 1);
}
"""


def lints_of_the_workspace():
    """The tables of lints of the real manifest, as text."""
    lines = (ROOT / "Cargo.toml").read_text(encoding="utf-8").splitlines()
    kept, inside = [], False
    for line in lines:
        if line.startswith("["):
            inside = line.startswith("[workspace.lints")
        if inside:
            kept.append(line)
    assert kept, "the manifest of the workspace has no table of lints"
    return "\n".join(kept) + "\n"


def name_of(index):
    return "p%03d" % index


class Probe:
    """One package of the probe workspace: its lines, and what each has to report."""

    def __init__(self, name, no_std=False):
        self.name = name
        self.no_std = no_std
        self.lines = []          # (text, lint or None, a text of the report, title)
        self.files = {}          # other files of the package: relative path -> text

    def add(self, title, lint, line, text=""):
        # Each probe has a name of its own, so that two of them do not collide.
        self.lines.append((line.replace("fn probe", "fn %s" % name_of(len(self.lines)), 1)
                           .replace("struct Probe", "struct P%03d" % len(self.lines), 1), lint, text, title))

    def source(self, twin):
        head = ["//! A probe of the lints."] + (["#![no_std]"] if self.no_std else []) + SCAFFOLD[1:]
        body = [line for line, lint, _, _ in self.lines if not (twin and lint)]
        return "\n".join(head + body) + "\n"


def write(root, probes, twin):
    root = pathlib.Path(root)
    members = ", ".join('"crates/%s"' % p.name for p in probes)
    (root / "Cargo.toml").write_text('[workspace]\nresolver = "3"\nmembers = [%s]\n\n%s'
                                     % (members, lints_of_the_workspace()), encoding="utf-8")
    (root / "clippy.toml").write_bytes((ROOT / "clippy.toml").read_bytes())
    for probe in probes:
        folder = root / "crates" / probe.name
        (folder / "src").mkdir(parents=True)
        (folder / "Cargo.toml").write_text(
            '[package]\nname = "%s"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n'
            "[lints]\nworkspace = true\n" % probe.name, encoding="utf-8")
        source = probe.source(twin)
        for path, text in probe.files.items():
            kept = "\n".join(l.split(" //~ ")[0] for l in text.splitlines() if not (twin and " //~ " in l)) + "\n"
            if path == "src/lib.rs":
                source += kept
                continue
            (folder / path).parent.mkdir(parents=True, exist_ok=True)
            (folder / path).write_text(kept, encoding="utf-8")
        (folder / "src" / "lib.rs").write_text(source, encoding="utf-8")


def clippy(root):
    """Run the linter on the probe workspace. Returns (file, line) -> [(lint, text)], and the status."""
    env = dict(os.environ)
    env["CLIPPY_CONF_DIR"] = str(root)
    env["CARGO_NET_OFFLINE"] = "true"
    for name in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC_WRAPPER", "CARGO_TARGET_DIR"):
        env.pop(name, None)
    done = subprocess.run(["cargo", "clippy", "--workspace", "--all-targets", "--keep-going", "--message-format", "json"],
                          cwd=str(root), env=env, capture_output=True, text=True, encoding="utf-8")
    reports = {}
    for line in done.stdout.splitlines():
        if not line.startswith("{"):
            continue
        message = json.loads(line)
        if message.get("reason") != "compiler-message":
            continue
        inner = message["message"]
        code = (inner.get("code") or {}).get("code")
        for span in inner.get("spans", []):
            if span.get("is_primary"):
                where = (pathlib.PurePosixPath(span["file_name"].replace("\\", "/")), span["line_start"])
                reports.setdefault(where, []).append((code, inner["message"]))
                LEVEL_OF[where, code] = inner.get("level")
    return reports, done.returncode, done.stderr


# (file, line), lint -> the level under which the tool reported it: "error" or "warning".
LEVEL_OF = {}


def build():
    """The probes: a crate with the standard library, one without, and one for code of tests."""
    std = Probe("with-std")
    for title, (lint, line, text) in LINTS.items():
        std.add("the lint " + title, lint, line, text)
    for path, line in METHODS.items():
        std.add("the method " + path, "clippy::disallowed_methods", line, "`%s`" % path)
    for path, line in MACROS.items():
        std.add("the macro " + path, "clippy::disallowed_macros", line, "`%s`" % path)
    bare = Probe("without-std", no_std=True)
    for path, line in NO_STD.items():
        bare.add("the method " + path, "clippy::disallowed_methods", line, "`%s`" % path)
    # Code of tests stands in a package whose library is clean: a library that is
    # refused would keep the linter from reading the tests and examples that use it.
    tests = Probe("test-code")
    tests.files["src/lib.rs"] = TEST_MODULE
    tests.files["tests/integration.rs"] = INTEGRATION_TEST
    tests.files["tests/with_its_line.rs"] = WITH_ITS_LINE
    tests.files["examples/example.rs"] = EXAMPLE
    # A package of its own: this error is found before the lints run, and would hide them.
    allowed = Probe("allowed-unsafe")
    allowed.add("an allowance of unsafe_code", FORBIDDEN, ALLOWED_UNSAFE, "unsafe_code")
    return [std, bare, tests, allowed]


class Lints(unittest.TestCase):
    """One run of the linter on the probe, and one on its twin, for all tests of this class."""

    @classmethod
    def setUpClass(cls):
        cls.probes = build()
        cls.folder = tempfile.TemporaryDirectory()
        base = pathlib.Path(cls.folder.name)
        (base / "probe").mkdir()
        (base / "twin").mkdir()
        write(base / "probe", cls.probes, twin=False)
        write(base / "twin", cls.probes, twin=True)
        cls.reports, cls.status, cls.errors = clippy(base / "probe")
        cls.twin_reports, cls.twin_status, cls.twin_errors = clippy(base / "twin")

    @classmethod
    def tearDownClass(cls):
        cls.folder.cleanup()

    def reported(self, probe, title):
        """Hold that the line of `title` is reported under its lint, with its text."""
        source = probe.source(False).splitlines()
        for line, lint, text, name in probe.lines:
            if name != title:
                continue
            number = source.index(line) + 1
            where = (pathlib.PurePosixPath("crates/%s/src/lib.rs" % probe.name), number)
            got = self.reports.get(where, [])
            self.assertTrue(any(code == lint and text in message for code, message in got),
                            "%s: the line is not reported as %s with %r.\n  line: %s\n  reported there: %s\n%s"
                            % (title, lint, text, line, got, self.errors[-2000:] if not self.reports else ""))
            # And at its level: a lint that only warns is reported too, and refuses nothing.
            wanted = REPORTED_AS[LEVELS[lint]] if lint in LEVELS else "error"
            self.assertEqual(LEVEL_OF.get((where, lint)), wanted,
                             "%s: %s is reported as %s, and not as %s" % (title, lint, LEVEL_OF.get((where, lint)), wanted))
            return
        self.fail("no probe is named %s" % title)

    def all_reported(self, probe, titles):
        self.assertTrue(titles)
        for title in titles:
            with self.subTest(title):
                self.reported(probe, title)

    def marked(self, probe, path, text):
        """Hold that each line of a file that is marked with `//~ LINT` is reported under that lint."""
        offset = len(probe.source(False).splitlines()) if path == "src/lib.rs" else 0
        file = pathlib.PurePosixPath("crates/%s/%s" % (probe.name, path))
        marks = 0
        for number, line in enumerate(text.splitlines(), 1):
            if " //~ " in line:
                marks += 1
                lint = line.split(" //~ ")[1].strip()
                if lint == "-":
                    continue
                got = self.reports.get((file, number + offset), [])
                self.assertTrue(any(code == lint for code, _ in got),
                                "%s line %d is not reported as %s: %s" % (path, number, lint, got))
        self.assertTrue(marks)

    def quiet(self, probe, path, text, lints):
        """Hold that no line of a file without a mark is reported under one of `lints`."""
        offset = len(probe.source(False).splitlines()) if path == "src/lib.rs" else 0
        file = pathlib.PurePosixPath("crates/%s/%s" % (probe.name, path))
        for number, line in enumerate(text.splitlines(), 1):
            if " //~ " not in line:
                got = [code for code, _ in self.reports.get((file, number + offset), []) if code in lints]
                self.assertEqual(got, [], "%s line %d: %s" % (path, number, line))

    def test_the_linter_ran_on_the_probe_and_refused_it(self):
        self.assertTrue(self.reports, self.errors[-3000:])
        self.assertNotEqual(self.status, 0)

    def test_the_twin_without_the_breaking_lines_is_reported_nowhere(self):
        self.assertEqual(self.twin_reports, {}, self.twin_errors[-3000:])
        self.assertEqual(self.twin_status, 0, self.twin_errors[-3000:])

    def test_every_lint_of_the_starting_set_reports_the_line_that_breaks_it(self):
        self.all_reported(self.probes[0], ["the lint " + name for name in LINTS])

    # trace: SAF-16
    def test_unsafe_code_is_refused(self):
        self.reported(self.probes[0], "the lint unsafe_code")

    # trace: SAF-16
    def test_a_line_that_allows_unsafe_code_is_itself_refused(self):
        self.reported(self.probes[3], "an allowance of unsafe_code")

    def test_every_lint_has_the_level_of_the_table(self):
        import tomllib
        manifest = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["lints"]
        stated = {}
        for group, prefix in (("rust", ""), ("clippy", "clippy::")):
            for name, entry in manifest[group].items():
                stated[prefix + name] = entry["level"] if isinstance(entry, dict) else entry
        self.assertEqual(stated, LEVELS)
        # The table of this test holds one lint that warns, and none that is allowed.
        self.assertEqual(sorted(name for name, level in LEVELS.items() if level not in ("deny", "forbid")),
                         ["missing_docs"])

    def test_every_math_and_rounding_method_of_the_platform_is_refused(self):
        self.assertEqual(len(MATH_METHODS), 37)
        self.all_reported(self.probes[0], ["the method f64::" + name for name in MATH_METHODS])

    # trace: REP-13
    def test_every_hidden_input_is_refused(self):
        self.all_reported(self.probes[0], ["the method " + path for path in HIDDEN_INPUT])
        self.reported(self.probes[0], "the lint iter_over_hash_type")

    # trace: TH-39
    def test_every_reading_of_a_clock_is_refused(self):
        self.all_reported(self.probes[0], ["the method " + path for path in CLOCKS])

    def test_every_thread_that_is_started_without_a_builder_is_refused(self):
        self.all_reported(self.probes[0], ["the method " + path for path in THREADS])

    def test_every_call_that_truncates_or_renames_a_file_is_refused(self):
        self.all_reported(self.probes[0], ["the method " + path for path in FILES])

    # trace: TEL-04
    def test_every_printing_macro_is_refused(self):
        self.all_reported(self.probes[0], ["the macro " + path for path in MACROS])
        self.reported(self.probes[0], "the lint print_stdout")
        self.reported(self.probes[0], "the lint print_stderr")
        self.reported(self.probes[0], "the lint dbg_macro")

    def test_a_crate_without_the_standard_library_accepts_the_lists_and_is_held_to_them(self):
        bare = self.probes[1]
        self.all_reported(bare, ["the method " + path for path in NO_STD])
        # Nothing else is said about that crate: no path of the lists is reported as unknown.
        own = [where for where in self.reports if where[0].parts[1] == bare.name]
        self.assertEqual(len(own), len(NO_STD), [self.reports[w] for w in own])

    def test_code_of_tests_may_unwrap_expect_panic_and_index_and_nothing_more(self):
        allowed = ("clippy::unwrap_used", "clippy::expect_used", "clippy::panic", "clippy::indexing_slicing")
        self.marked(self.probes[2], "src/lib.rs", TEST_MODULE)
        self.quiet(self.probes[2], "src/lib.rs", TEST_MODULE, allowed)

    def test_a_helper_of_an_integration_test_and_an_example_are_held_to_the_rules(self):
        allowed = ("clippy::unwrap_used", "clippy::expect_used", "clippy::panic")
        self.marked(self.probes[2], "tests/integration.rs", INTEGRATION_TEST)
        self.quiet(self.probes[2], "tests/integration.rs", INTEGRATION_TEST, allowed)
        self.marked(self.probes[2], "examples/example.rs", EXAMPLE)

    def test_the_reviewed_line_at_the_top_of_an_integration_test_is_accepted_where_it_is_needed(self):
        file = pathlib.PurePosixPath("crates/test-code/tests/with_its_line.rs")
        self.assertEqual([got for where, got in self.reports.items() if where[0] == file], [])

    def test_the_real_lists_name_what_this_test_tries_and_nothing_else(self):
        import tomllib
        table = tomllib.loads((ROOT / "clippy.toml").read_text(encoding="utf-8"))
        methods = {entry["path"] for entry in table["disallowed-methods"]}
        macros = {entry["path"] for entry in table["disallowed-macros"]}
        self.assertEqual(methods, set(METHODS))
        self.assertEqual(macros, set(MACROS))
        for entry in table["disallowed-methods"] + table["disallowed-macros"]:
            self.assertTrue(entry.get("reason"), entry)
        manifest = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["lints"]
        named = set(manifest["rust"]) | {"clippy::" + name for name in manifest["clippy"]}
        tried = {lint for lint, _, _ in LINTS.values()} | {"clippy::disallowed_methods", "clippy::disallowed_macros"}
        self.assertEqual(named, tried)


if __name__ == "__main__":
    unittest.main()
