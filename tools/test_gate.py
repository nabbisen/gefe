"""Self-tests of gate.py: what holds for every gate, the gate before a push, the fresh pass.

The tests run the gates on a small workspace in a temporary folder, and never
on this repository: a gate that tested itself by running itself would not end.
"""
import contextlib
import importlib.util
import io
import json
import os
import pathlib
import py_compile
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import threading
import time
import tomllib
import unittest
from unittest import mock

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE / "checks"))

import child  # noqa: E402
import fixtures  # noqa: E402
import gate  # noqa: E402

MARKER = """\
//! A fixture.
#[cfg(test)]
mod fresh_pass {
    #[cfg(gefe_fresh_seeds)]
    #[test]
    fn the_fresh_pass_ran() {}
}
"""

# What git says of a tree, which a gate does not ask: the tests show what it does not see.
STATUS = ("status", "--porcelain", "--untracked-files=all")

# What the gate says of a list of ignored files that the commit does not hold.
A_LIST = ("a list of ignored files that the commit does not hold: commit it, remove it, or name its folder in "
          "the file that `git rev-parse --git-path info/exclude` names")
A_LIST_AT_THE_TOP = "a list of ignored files that the commit does not hold: commit it or remove it"

# A line that does not compile where a flag of the caller reaches the build.
CALLER_FLAG = '//! A fixture.\n#[cfg(caller_flag)]\ncompile_error!("a flag of the caller reached the build");\n'


def workspace(folder, versions=None):
    """A repository with a small workspace, its lock file and the versions of this repository."""
    root = fixtures.repository(fixtures.write(folder, fixtures.base()))
    (root / "tools").mkdir()
    text = (HERE / "versions").read_text(encoding="utf-8")
    (root / "tools" / "versions").write_text(versions(text) if versions else text, encoding="utf-8")
    (root / ".gitignore").write_text("target\n", encoding="utf-8")
    (root / gate.FORMAT_SETTINGS).write_bytes((HERE.parent / gate.FORMAT_SETTINGS).read_bytes())
    manifest = root / "Cargo.toml"
    manifest.write_text(manifest.read_text(encoding="utf-8").replace(
        'unsafe_code = "forbid"',
        'unsafe_code = "forbid"\nunexpected_cfgs = { level = "allow", check-cfg = [\'cfg(gefe_fresh_seeds)\'] }'),
        encoding="utf-8")
    fixtures.lock(root)
    first = fixtures.commit(root, "the workspace")
    fixtures.git(root, "update-ref", "refs/remotes/origin/main", first)
    return root


def put(root, name, text):
    path = pathlib.Path(root) / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


def call(name, root, *, caller=None, **options):
    """Run a gate on a fixture. Returns (status, what it said)."""
    said = io.StringIO()
    with contextlib.redirect_stdout(said):
        one = gate.Gate(name, root=root, offline=True, caller=caller)
        status = one.call(**options)
    return status, said.getvalue()


def plan(root, **options):
    said = io.StringIO()
    with contextlib.redirect_stdout(said):
        return gate.Gate("prepush", root=root, offline=True).plan(**options)


class Versions(unittest.TestCase):
    def read(self, text):
        with tempfile.TemporaryDirectory() as folder:
            put(folder, "tools/versions", text)
            return gate.read_versions(folder)

    GOOD = "# A comment.\nrust = 1.100.1\nnightly = nightly-2026-11-21\ncargo-deny = 0.20.2\n" \
           "cargo-mutants = 27.1.0\n\nmdbook = 0.5.4\n"

    def test_the_file_is_read(self):
        values = self.read(self.GOOD)
        self.assertEqual(values["rust"], "1.100.1")
        self.assertEqual(values["nightly"], "nightly-2026-11-21")
        self.assertEqual(len(values), 5)

    def test_the_file_of_this_repository_is_read(self):
        values = gate.read_versions(HERE.parent)
        self.assertEqual(set(values), set(gate.VERSION_NAMES))

    def test_a_missing_name_is_refused(self):
        with self.assertRaises(gate.Failed) as raised:
            self.read(self.GOOD.replace("mdbook = 0.5.4\n", ""))
        self.assertIn("names no `mdbook`", str(raised.exception))

    def test_a_name_twice_is_refused(self):
        with self.assertRaises(gate.Failed) as raised:
            self.read(self.GOOD + "rust = 1.99.0\n")
        self.assertIn("a second time", str(raised.exception))

    def test_a_line_of_another_form_is_refused(self):
        for line in ("rust 1.100.1\n", "rust = \n", "rust = 1.100.1 # the compiler\n", "= 1\n"):
            with self.subTest(line):
                with self.assertRaises(gate.Failed):
                    self.read(self.GOOD + line)

    def test_one_value_is_printed_for_a_workflow(self):
        said = io.StringIO()
        with contextlib.redirect_stdout(said):
            status = gate.print_versions(HERE.parent, "rust")
        self.assertEqual(status, 0)
        self.assertEqual(said.getvalue().strip(), gate.read_versions(HERE.parent)["rust"])

    def test_the_minimum_rust_version_is_printed_from_the_manifest(self):
        said = io.StringIO()
        with contextlib.redirect_stdout(said):
            gate.print_versions(HERE.parent, "msrv")
        self.assertEqual(said.getvalue().strip(), gate.minimum_rust(HERE.parent))

    def test_the_newest_stable_compiler_is_named_for_the_notice(self):
        # What a workflow hands to rustup for the notice `latest`, and what that gate then picks up.
        said = io.StringIO()
        with contextlib.redirect_stdout(said):
            self.assertEqual(gate.print_versions(HERE.parent, "latest"), 0)
        self.assertEqual(said.getvalue().strip(), "stable")
        self.assertTrue(re.match(r"(stable|\d+\.\d+(\.\d+)?)-", said.getvalue().strip() + "-x86_64-unknown-linux-gnu"))

    def test_a_name_that_is_not_there_is_an_error(self):
        with contextlib.redirect_stderr(io.StringIO()), contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(gate.print_versions(HERE.parent, "python"), 2)


class Environment(unittest.TestCase):
    CALLER = {
        "PATH": "/somewhere/bin", "HOME": "/home/somebody", "USERPROFILE": "C:\\Users\\somebody",
        "RUSTFLAGS": "-C target-cpu=native", "CARGO_ENCODED_RUSTFLAGS": "-Cdebuginfo=0",
        "RUSTDOCFLAGS": "-A warnings", "RUSTC_WRAPPER": "/somewhere/wrapper", "RUSTC": "/somewhere/rustc",
        "CARGO_TARGET_DIR": "/elsewhere/target", "CARGO_BUILD_JOBS": "64", "RUST_TEST_THREADS": "1",
        "RUSTUP_TOOLCHAIN": "nightly", "PROPTEST_CASES": "1", "PROPTEST_RNG_SEED": "7",
        "CLIPPY_CONF_DIR": "/elsewhere", "CARGO_INCREMENTAL": "1", "CARGO_PROFILE_RELEASE_LTO": "fat",
        "RUST_BACKTRACE": "1", "CI": "true", "MIRIFLAGS": "-Zmiri-disable-isolation",
    }

    def test_only_the_fixed_list_is_passed_on(self):
        env = gate.environment(self.CALLER, "1.100.1", jobs=4, offline=False, root=pathlib.Path("/repository"))
        passed = set(gate.PASSED_ON[gate.system()])
        set_here = {"RUSTUP_TOOLCHAIN", "RUSTUP_AUTO_INSTALL", "CLIPPY_CONF_DIR", "PYTHONUTF8",
                    "PYTHONDONTWRITEBYTECODE", "PYTHONPYCACHEPREFIX", "CARGO_BUILD_JOBS", "RUST_TEST_THREADS", "RUSTFLAGS",
                    "RUSTDOCFLAGS", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "CARGO_TARGET_DIR",
                    "CARGO_BUILD_BUILD_DIR", "CARGO_NET_OFFLINE", "CARGO_TERM_QUIET", "CARGO_TERM_VERBOSE",
                    "CARGO_TERM_COLOR", "CARGO_TERM_PROGRESS_WHEN", "CARGO_TERM_PROGRESS_TERM_INTEGRATION",
                    "CARGO_TERM_HYPERLINKS", "CARGO_TERM_UNICODE"}
        self.assertLessEqual(set(env), passed | set_here)
        self.assertEqual(env["PATH"], "/somewhere/bin")

    def test_no_setting_of_the_caller_changes_a_build(self):
        env = gate.environment(self.CALLER, "1.100.1", jobs=4, offline=False, root=pathlib.Path("/repository"))
        for name in ("CARGO_ENCODED_RUSTFLAGS", "RUSTC", "PROPTEST_CASES", "PROPTEST_RNG_SEED",
                     "CARGO_INCREMENTAL", "CARGO_PROFILE_RELEASE_LTO", "RUST_BACKTRACE", "CI", "MIRIFLAGS"):
            self.assertNotIn(name, env)
        # Set here, and empty: a variable goes before a configuration file of Cargo, also an empty one.
        for name in ("RUSTFLAGS", "RUSTDOCFLAGS", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER"):
            self.assertEqual(env[name], "", name)
        self.assertEqual(pathlib.Path(env["CARGO_TARGET_DIR"]), pathlib.Path("/repository") / "target")
        self.assertEqual(pathlib.Path(env["CARGO_BUILD_BUILD_DIR"]), pathlib.Path("/repository") / "target")
        self.assertEqual(env["RUSTUP_TOOLCHAIN"], "1.100.1")
        self.assertEqual(env["CARGO_BUILD_JOBS"], "4")
        self.assertEqual(env["RUST_TEST_THREADS"], "4")
        self.assertEqual(pathlib.Path(env["CLIPPY_CONF_DIR"]), pathlib.Path("/repository"))
        self.assertEqual(env["RUSTUP_AUTO_INSTALL"], "0")

    def test_no_variable_of_git_is_passed_on(self):
        caller = dict(self.CALLER, GIT_DIR="/elsewhere/.git", GIT_WORK_TREE="/elsewhere",
                      GIT_INDEX_FILE="/elsewhere/index", GIT_CONFIG_GLOBAL="/elsewhere/config",
                      GIT_CONFIG_COUNT="1", GIT_CONFIG_KEY_0="status.showUntrackedFiles", GIT_CONFIG_VALUE_0="no")
        self.assertEqual([name for name in gate.passed_on(caller) if name.startswith("GIT")], [])

    def test_offline_is_asked_for_and_not_found_in_the_environment(self):
        # It is said either way, so that neither the caller's variable nor a file decides it.
        caller = dict(self.CALLER, CARGO_NET_OFFLINE="true")
        self.assertEqual(gate.environment(caller, "1.100.1", jobs=None, offline=False,
                                          root=pathlib.Path("/repository"))["CARGO_NET_OFFLINE"], "false")
        self.assertEqual(gate.environment(self.CALLER, "1.100.1", jobs=None, offline=True,
                                          root=pathlib.Path("/repository"))["CARGO_NET_OFFLINE"], "true")

    def test_what_cargo_prints_is_set_here(self):
        # A gate reads the lines of the tests. `quiet` would take them away.
        caller = dict(self.CALLER, CARGO_TERM_QUIET="true", CARGO_TERM_COLOR="always", CARGO_TERM_VERBOSE="true")
        env = gate.environment(caller, "1.100.1", jobs=None, offline=False, root=pathlib.Path("/repository"))
        self.assertEqual((env["CARGO_TERM_QUIET"], env["CARGO_TERM_VERBOSE"], env["CARGO_TERM_COLOR"]),
                         ("false", "false", "never"))
        self.assertEqual(env["CARGO_TERM_PROGRESS_WHEN"], "never")
        self.assertEqual((env["CARGO_TERM_PROGRESS_TERM_INTEGRATION"], env["CARGO_TERM_HYPERLINKS"],
                          env["CARGO_TERM_UNICODE"]), ("false", "false", "false"))

    def test_every_variable_that_is_passed_on_has_its_reason(self):
        for system, names in gate.PASSED_ON.items():
            for name, reason in names.items():
                self.assertTrue(reason.strip(), (system, name))
                self.assertFalse(name.startswith(("RUSTFLAGS", "CARGO_BUILD", "CARGO_TARGET", "PROPTEST")), name)


class ChangedPackages(unittest.TestCase):
    PACKAGES = {name: (pathlib.PurePosixPath(package["folder"]), set(package.get("dependencies", [])))
                for name, package in fixtures.BASE.items()}
    ALL = set(fixtures.BASE)

    def changed(self, *paths):
        return gate.changed_packages(list(paths), self.PACKAGES)

    def test_no_change_changes_no_package(self):
        self.assertEqual(self.changed(), (set(), False))

    def test_a_file_of_a_package_changes_it_and_what_depends_on_it(self):
        self.assertEqual(self.changed("crates/gefe-ga/src/lib.rs"), ({"gefe-ga", "gefe", "joint-tests"}, False))
        self.assertEqual(self.changed("crates/gefe-core/src/rng.rs"),
                         ({"gefe-core", "gefe-engine", "gefe-ga", "gefe", "joint-tests"}, False))
        self.assertEqual(self.changed("crates/gefe-math/src/sqrt.rs")[0], self.ALL)

    def test_a_package_that_nothing_depends_on_changes_alone(self):
        self.assertEqual(self.changed("joint-tests/pinned/onemax.txt"), ({"joint-tests"}, False))
        self.assertEqual(self.changed("benches/src/lib.rs"), ({"benches"}, False))

    def test_a_manifest_of_a_package_changes_it_and_asks_for_the_check_of_the_dependencies(self):
        self.assertEqual(self.changed("crates/gefe-ga/Cargo.toml"), ({"gefe-ga", "gefe", "joint-tests"}, True))

    def test_anything_under_tools_changes_every_package(self):
        self.assertEqual(self.changed("tools/gate.py"), (self.ALL, False))
        self.assertEqual(self.changed("tools/checks/manifests.py")[0], self.ALL)
        self.assertEqual(self.changed("tools/versions")[0], self.ALL)

    def test_a_file_of_the_workspace_changes_every_package(self):
        for path in ("Cargo.toml", "Cargo.lock", "clippy.toml", "rustfmt.toml", "deny.toml", ".gitattributes", ".gitignore",
                     ".github/workflows/push.yml", "rust-toolchain.toml", ".cargo/config.toml"):
            with self.subTest(path):
                self.assertEqual(self.changed(path)[0], self.ALL)
        self.assertTrue(self.changed("Cargo.lock")[1])
        self.assertTrue(self.changed("docs/src/x.md", "deny.toml")[1])

    def test_a_document_changes_no_package(self):
        self.assertEqual(self.changed("docs/src/project/plan.md", "rfcs/accepted/001-kernel.md", "README.md",
                                      "CHANGELOG.md", "docs/tools/generate.py", "LICENSE", "NOTICE"),
                         (set(), False))

    def test_a_document_inside_a_package_changes_that_package(self):
        self.assertEqual(self.changed("crates/gefe-math/CARRIED.md")[0], self.ALL)
        self.assertEqual(self.changed("benches/README.md"), ({"benches"}, False))

    def test_what_is_not_known_changes_every_package(self):
        self.assertEqual(gate.changed_packages(None, self.PACKAGES), (self.ALL, True))
        self.assertEqual(self.changed("something/new.txt")[0], self.ALL)
        self.assertEqual(self.changed("docs")[0], self.ALL)


class BeforeAPush(unittest.TestCase):
    """The plan of the gate before a push, on a repository of its own."""

    @classmethod
    def setUpClass(cls):
        cls.folder = tempfile.TemporaryDirectory()
        cls.root = workspace(cls.folder.name)
        cls.first = fixtures.git(cls.root, "rev-parse", "HEAD").strip()

    @classmethod
    def tearDownClass(cls):
        cls.folder.cleanup()

    def setUp(self):
        fixtures.git(self.root, "reset", "--quiet", "--hard", self.first)
        fixtures.git(self.root, "clean", "--quiet", "-fd")
        fixtures.git(self.root, "update-ref", "refs/remotes/origin/main", self.first)

    def names(self, plan):
        return [name for name, _ in plan]

    def test_with_no_changed_package_the_gates_of_the_whole_still_run(self):
        self.assertEqual(plan(self.root), [("fmt", None), ("rules", None), ("docs", None)])

    def test_the_plan_is_made_from_this_repository_whatever_git_is_told_by_the_caller(self):
        with tempfile.TemporaryDirectory() as folder:
            other = workspace(pathlib.Path(folder) / "other")
            put(other, "not-committed.txt", "A change in another repository.\n")
            # It does not know the main branch of the remote either. A question about that
            # branch that went to it would make every package count as changed.
            fixtures.git(other, "update-ref", "-d", "refs/remotes/origin/main")
            # The caller's variables name the other repository, whose tree holds a change.
            with mock.patch.dict(os.environ, {"GIT_DIR": str(other / ".git"), "GIT_WORK_TREE": str(other)}):
                made = plan(self.root)
        self.assertEqual(made, [("fmt", None), ("rules", None), ("docs", None)])

    def other(self):
        return gate.other_than_the_commit(self.root, gate.passed_on(dict(os.environ)))

    def assert_seen(self, name, what):
        """The change is in no status, and the gate finds it, refuses the push and says so in a last line."""
        self.assertEqual(fixtures.git(self.root, *STATUS).strip(), "", "the status shows the change")
        self.assertEqual(self.other(), ["%s (%s)" % (name, what)])
        with self.assertRaises(gate.Refused) as refused:
            plan(self.root)
        self.assertIn("changes that are not committed", str(refused.exception))
        self.assertIn("%s (%s)" % (name, what), str(refused.exception))
        status, said = call("fmt", self.root)
        self.assertIn("with changes that are not committed |", said.splitlines()[-1])

    def test_a_tree_that_is_its_commit_holds_nothing_else(self):
        self.assertEqual(self.other(), [])

    def test_a_change_to_a_file_that_git_was_told_not_to_compare_is_seen(self):
        name = "crates/gefe-ga/src/lib.rs"
        for mark, back in (("--skip-worktree", "--no-skip-worktree"),
                           ("--assume-unchanged", "--no-assume-unchanged")):
            with self.subTest(mark):
                fixtures.git(self.root, "update-index", mark, name)
                try:
                    # The mark alone changes nothing.
                    self.assertEqual(self.other(), [])
                    put(self.root, name, "//! Changed, and not compared.\n")
                    self.assert_seen(name, "changed")
                finally:
                    fixtures.git(self.root, "update-index", back, name)
                    fixtures.git(self.root, "checkout", "--", name)

    @unittest.skipUnless(os.name == "posix", "the program that reports is a shell script")
    def test_a_change_that_a_program_which_watches_the_files_does_not_report_is_seen(self):
        name = "crates/gefe-ga/src/lib.rs"
        hook = self.root / ".git" / "reports-nothing"
        hook.write_text("#!/bin/sh\nprintf 'token\\0'\n", encoding="utf-8")
        hook.chmod(0o755)
        fixtures.git(self.root, "config", "core.fsmonitor", str(hook))
        fixtures.git(self.root, "config", "core.fsmonitorHookVersion", "2")
        try:
            # git takes the mark of the program into its index.
            fixtures.git(self.root, "status")
            put(self.root, name, "//! Changed, and not reported.\n")
            self.assert_seen(name, "changed")
        finally:
            fixtures.git(self.root, "config", "--unset", "core.fsmonitor")
            fixtures.git(self.root, "config", "--unset", "core.fsmonitorHookVersion")
            fixtures.git(self.root, "update-index", "--no-fsmonitor")
            hook.unlink()

    @unittest.skipUnless(os.name == "posix", "the program that reports is a shell script")
    def test_a_new_file_that_such_a_program_does_not_report_is_seen(self):
        hook = self.root / ".git" / "reports-nothing"
        hook.write_text("#!/bin/sh\nprintf 'token\\0'\n", encoding="utf-8")
        hook.chmod(0o755)
        for name, value in (("core.fsmonitor", str(hook)), ("core.fsmonitorHookVersion", "2"),
                            ("core.untrackedCache", "true")):
            fixtures.git(self.root, "config", name, value)
        try:
            # git takes into its index what the program said, and the files that it has not seen.
            fixtures.git(self.root, "status")
            put(self.root, "crates/gefe-ga/src/new.rs", "//! New, and not reported.\n")
            self.assertEqual(fixtures.git(self.root, "status", "--porcelain").strip(), "", "the status shows it")
            self.assertEqual(self.other(), ["crates/gefe-ga/src/new.rs (git has not seen it)"])
        finally:
            for name in ("core.fsmonitor", "core.fsmonitorHookVersion", "core.untrackedCache"):
                fixtures.git(self.root, "config", "--unset", name)
            fixtures.git(self.root, "update-index", "--no-fsmonitor", "--no-untracked-cache")
            hook.unlink()

    @unittest.skipUnless(os.name == "posix", "a link is made without a right of its own")
    def test_a_link_is_compared_as_a_link(self):
        (self.root / "link.txt").symlink_to("notes.txt")
        fixtures.commit(self.root, "a link")
        self.assertEqual(self.other(), [])
        (self.root / "link.txt").unlink()
        (self.root / "link.txt").symlink_to("other.txt")
        self.assertEqual(self.other(), ["link.txt (changed)"])
        # A file that holds the name of the target is what a system without links checks out.
        (self.root / "link.txt").unlink()
        put(self.root, "link.txt", "notes.txt")
        self.assertEqual(self.other(), ["link.txt (of another kind)"])

    @unittest.skipUnless(os.name == "posix", "a system with modes of files")
    def test_a_mode_that_git_was_told_not_to_look_at_is_seen(self):
        name = "crates/gefe-ga/src/lib.rs"
        fixtures.git(self.root, "config", "core.fileMode", "false")
        try:
            (self.root / name).chmod(0o755)
            self.assert_seen(name, "of another mode")
        finally:
            (self.root / name).chmod(0o644)
            fixtures.git(self.root, "config", "--unset", "core.fileMode")

    def test_another_folder_that_git_takes_as_the_tree_is_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            elsewhere = pathlib.Path(folder).resolve() / "elsewhere"
            shutil.copytree(self.root, elsewhere, ignore=shutil.ignore_patterns(".git", "target"))
            fixtures.git(self.root, "config", "core.worktree", str(elsewhere))
            try:
                put(self.root, "crates/gefe-ga/src/lib.rs", "//! Changed, where git does not look.\n")
                self.assertEqual(fixtures.git(self.root, *STATUS).strip(), "")
                found = self.other()
                self.assertEqual(len(found), 1, found)
                # git writes a path with the strokes of its own, on every system.
                self.assertIn("git takes %s as the tree" % elsewhere.as_posix(), found[0])
                with self.assertRaises(gate.Refused) as refused:
                    plan(self.root)
                # Nobody compared, so the refusal does not speak of changes.
                self.assertIn("git takes %s as the tree" % elsewhere.as_posix(), str(refused.exception))
                self.assertIn("nothing shows", str(refused.exception))
                self.assertNotIn("changes that are not committed", str(refused.exception))
            finally:
                fixtures.git(self.root, "config", "--unset", "core.worktree")

    def test_each_way_in_which_a_tree_is_not_its_commit_is_named(self):
        put(self.root, "notes.txt", "New.\n")
        self.assertEqual(self.other(), ["notes.txt (git has not seen it)"])
        fixtures.git(self.root, "add", "notes.txt")
        self.assertEqual(self.other(), ["notes.txt (the index holds another state)"])
        fixtures.git(self.root, "reset", "--quiet")
        (self.root / "notes.txt").unlink()
        # A change that is in the index, and taken back in the tree: the tree is the commit, the index is not.
        name = "crates/gefe-ga/src/lib.rs"
        before = (self.root / name).read_bytes()
        put(self.root, name, "//! Changed.\n")
        fixtures.git(self.root, "add", name)
        (self.root / name).write_bytes(before)
        self.assertEqual(self.other(), ["%s (the index holds another state)" % name])
        fixtures.git(self.root, "reset", "--quiet")
        (self.root / name).unlink()
        self.assertEqual(self.other(), ["%s (missing)" % name])
        (self.root / name).mkdir()
        self.assertEqual(self.other(), ["%s (of another kind)" % name])
        (self.root / name).rmdir()
        # The same length, and another byte.
        (self.root / name).write_bytes(before[:-2] + b"?\n")
        self.assertEqual(self.other(), ["%s (changed)" % name])
        # An end of line of another system is another byte.
        (self.root / name).write_bytes(before.replace(b"\n", b"\r\n"))
        self.assertEqual(self.other(), ["%s (changed)" % name])

    def test_a_file_that_a_rule_of_ignoring_names_does_not_count(self):
        put(self.root, "target/debug/built", "Built.\n")
        self.assertEqual(self.other(), [])

    def machine_list(self):
        """The list of ignored files that this machine keeps for the fixture, and what it held."""
        exclude = self.root / ".git" / "info" / "exclude"
        exclude.parent.mkdir(exist_ok=True)
        return exclude, exclude.read_bytes() if exclude.exists() else b""

    def test_a_new_file_whose_name_differs_from_a_committed_one_in_the_case_of_a_letter_is_seen(self):
        if (self.root / "CARGO.TOML").exists():
            self.skipTest("a file system that takes the two names for one")
        # A copy that was made on such a system carries the setting with it.
        fixtures.git(self.root, "config", "core.ignoreCase", "true")
        try:
            put(self.root, "crates/gefe-ga/src/Lib.rs", "//! New, beside `lib.rs`.\n")
            self.assert_seen("crates/gefe-ga/src/Lib.rs", "git has not seen it")
        finally:
            fixtures.git(self.root, "config", "--unset", "core.ignoreCase")
            # Here, and not by the next test: with that setting for all repositories, git would not take it away.
            (self.root / "crates/gefe-ga/src/Lib.rs").unlink(missing_ok=True)

    def test_a_list_of_ignored_files_that_the_commit_does_not_hold_counts_where_it_hides_itself(self):
        try:
            put(self.root, "crates/gefe-ga/tests/.gitignore", "*\n")
            put(self.root, "crates/gefe-ga/tests/extra.rs", "//! A test that the commit does not hold.\n")
            self.assert_seen("crates/gefe-ga/tests/.gitignore", A_LIST)
        finally:
            shutil.rmtree(self.root / "crates/gefe-ga/tests")

    def test_such_a_list_counts_where_another_list_names_it(self):
        # The list does not hide itself. A rule of the machine hides it, and git reads it all the same,
        # because no rule hides its folder.
        exclude, before = self.machine_list()
        try:
            put(self.root, "crates/gefe-ga/tests/.gitignore", "extra.rs\n")
            put(self.root, "crates/gefe-ga/tests/extra.rs", "//! A test that the commit does not hold.\n")
            exclude.write_bytes(before + b".*\n")
            self.assert_seen("crates/gefe-ga/tests/.gitignore", A_LIST)
        finally:
            exclude.write_bytes(before)
            shutil.rmtree(self.root / "crates/gefe-ga/tests")

    @unittest.skipUnless(os.name == "posix", "a system whose names of files can hold a colon")
    def test_such_a_list_counts_in_a_folder_whose_name_git_reads_as_a_pattern(self):
        # A folder at the top exists and is ignored by its place, as the folder of built files is after
        # every build. Each new folder has a name that git, where it is given a pattern, reads as that
        # folder.
        exclude, before = self.machine_list()
        try:
            exclude.write_bytes(before + b"/built/\n")
            put(self.root, "built/debug/file", "Built.\n")
            for where in (":(top)built", ":/built", ":(top)built/deep"):
                try:
                    put(self.root, where + "/.gitignore", "*\n")
                    put(self.root, where + "/new.rs", "//! A file that the commit does not hold.\n")
                    with self.subTest(where):
                        self.assert_seen(where + "/.gitignore", A_LIST)
                finally:
                    shutil.rmtree(self.root / where.split("/")[0])
        finally:
            exclude.write_bytes(before)
            shutil.rmtree(self.root / "built", ignore_errors=True)

    def test_such_a_list_counts_under_its_name_in_any_case_of_its_letters(self):
        exclude, before = self.machine_list()
        try:
            # On a system that takes the two names for one, git reads this file as the list of its folder.
            put(self.root, "crates/gefe-ga/tests/.GITIGNORE", "*\n")
            exclude.write_bytes(before + b".GITIGNORE\n")
            self.assertEqual(self.other(), ["crates/gefe-ga/tests/.GITIGNORE (%s)" % A_LIST])
            # And at the top, where nothing is asked about a folder.
            if not (self.root / ".GitIgnore").exists():
                put(self.root, ".GitIgnore", "*.new\n")
                exclude.write_bytes(before + b".GITIGNORE\n.GitIgnore\n")
                self.assertEqual(self.other(), [".GitIgnore (%s)" % A_LIST_AT_THE_TOP,
                                                "crates/gefe-ga/tests/.GITIGNORE (%s)" % A_LIST])
        finally:
            exclude.write_bytes(before)
            shutil.rmtree(self.root / "crates/gefe-ga/tests")
            if not (self.root / ".gitignore").samefile(self.root / ".GitIgnore") if (self.root / ".GitIgnore").exists() \
                    else False:
                (self.root / ".GitIgnore").unlink()

    def test_each_such_list_is_named_and_one_at_the_top_as_well(self):
        # The commit holds no list at the top from here on.
        fixtures.git(self.root, "rm", "--quiet", "--cached", ".gitignore")
        fixtures.git(self.root, "commit", "--quiet", "-m", "without a list")
        try:
            put(self.root, ".gitignore", "target\n.gitignore\n")
            put(self.root, "benches/tests/.gitignore", "*\n")
            put(self.root, "crates/gefe-ga/tests/.gitignore", "*\n")
            self.assertEqual(self.other(), [".gitignore (%s)" % A_LIST_AT_THE_TOP] + [
                "%s (%s)" % (name, A_LIST) for name in ("benches/tests/.gitignore", "crates/gefe-ga/tests/.gitignore")])
        finally:
            (self.root / ".gitignore").unlink()
            shutil.rmtree(self.root / "benches/tests")
            shutil.rmtree(self.root / "crates/gefe-ga/tests")

    def test_a_list_is_read_by_git_where_no_rule_hides_its_folder(self):
        lists = [b"a/.gitignore", b"b/.gitignore", b"c/.gitignore"]
        # No rule for the first folder, a rule for the second, and a rule that takes the third out again.
        answer = b"\0\0\0a\0" + b".git/info/exclude\x003\0b/\0b\0" + b".gitignore\x007\0!c\0c\0"
        self.assertEqual(gate.in_folders_that_git_reads(lists, answer), [b"a/.gitignore", b"c/.gitignore"])
        # An answer in another form is not read as one for fewer folders.
        with self.assertRaises(ValueError):
            gate.in_folders_that_git_reads(lists, b"\0\0\0a\0")
        with self.assertRaises(ValueError):
            gate.in_folders_that_git_reads(lists, b"a\0b\0c\0")

    def test_a_new_list_that_nothing_hides_is_a_new_file_like_another(self):
        # No rule of it hides anything that is there, and git ignores nothing: it says so by a status of its own.
        put(self.root, "notes/.gitignore", "*.tmp\n")
        put(self.root, "crates/gefe-ga/src/new.rs", "//! New.\n")
        self.assertEqual(self.other(), ["crates/gefe-ga/src/new.rs (git has not seen it)",
                                        "notes/.gitignore (git has not seen it)"])
        # A list that hides everything but itself is named once.
        put(self.root, "notes/.gitignore", "*\n!.gitignore\n")
        (self.root / "crates/gefe-ga/src/new.rs").unlink()
        self.assertEqual(self.other(), ["notes/.gitignore (git has not seen it)"])

    def test_a_folder_with_a_list_of_its_own_does_not_count_where_another_list_hides_it(self):
        exclude, before = self.machine_list()
        with tempfile.TemporaryDirectory() as folder:
            # A list of the machine for every repository, with the name that a list in a folder has.
            everywhere = pathlib.Path(folder).resolve() / ".gitignore"
            everywhere.write_text(".cache/\n", encoding="utf-8")
            fixtures.git(self.root, "config", "core.excludesFile", str(everywhere))
            try:
                exclude.write_bytes(before + b".venv/\n")
                # Hidden by the list of the commit, by the machine's list for this repository, and by its
                # list for every repository. Each folder has a list of its own, as tools write one.
                # The last one is not at the top: what counts is the folder of the list, and not the first
                # folder on the way to it.
                for hidden in ("target/tool", ".venv", ".cache", "docs/.cache"):
                    put(self.root, hidden + "/.gitignore", "*\n")
                    put(self.root, hidden + "/written", "By a tool.\n")
                self.assertEqual(self.other(), [])
            finally:
                exclude.write_bytes(before)
                fixtures.git(self.root, "config", "core.excludesFile", str(fixtures.no_list(self.root)))
                for hidden in ("target/tool", ".venv", ".cache", "docs"):
                    shutil.rmtree(self.root / hidden, ignore_errors=True)

    @unittest.skipUnless(os.name == "posix", "a system on which a test can make a link")
    def test_a_folder_of_the_commit_that_is_a_link_to_another_place_is_seen(self):
        exclude, before = self.machine_list()
        with tempfile.TemporaryDirectory() as folder:
            elsewhere = pathlib.Path(folder).resolve() / "crates"
            shutil.move(str(self.root / "crates"), str(elsewhere))
            (self.root / "crates").symlink_to(elsewhere)
            try:
                # Every file is read through the link, and holds what the commit holds.
                self.assertEqual(self.other(), ["crates (a link, where the commit holds a folder)",
                                                "crates (git has not seen it)"])
                # A list of the machine hides the link from git, and not from the gate.
                exclude.write_bytes(before + b"crates\n")
                self.assertEqual(self.other(), ["crates (a link, where the commit holds a folder)"])
                with self.assertRaises(gate.Refused) as refused:
                    plan(self.root)
                self.assertIn("crates (a link, where the commit holds a folder)", str(refused.exception))
            finally:
                exclude.write_bytes(before)
                (self.root / "crates").unlink()
                shutil.move(str(elsewhere), str(self.root / "crates"))

    @unittest.skipUnless(os.name == "posix", "a system on which a test can make a link")
    def test_a_folder_deep_in_the_commit_that_is_a_link_is_seen(self):
        with tempfile.TemporaryDirectory() as folder:
            elsewhere = pathlib.Path(folder).resolve() / "src"
            inside = self.root / "crates/gefe-ga/src"
            shutil.move(str(inside), str(elsewhere))
            inside.symlink_to(elsewhere)
            try:
                self.assertIn("crates/gefe-ga/src (a link, where the commit holds a folder)", self.other())
            finally:
                inside.unlink()
                shutil.move(str(elsewhere), str(inside))

    def test_the_index_is_compared_with_the_commit_as_it_is_stored(self):
        name = "crates/gefe-ga/src/lib.rs"
        before = (self.root / name).read_bytes()
        put(self.root, name, "//! Changed, and added.\n")
        fixtures.git(self.root, "add", name)
        added = fixtures.git(self.root, "write-tree").strip()
        (self.root / name).write_bytes(before)
        # The summary of the history that git keeps in a file names the tree of the index for the commit.
        fixtures.name_in_the_summary(self.root, self.first, tree=added)
        try:
            self.assertEqual(fixtures.git(self.root, "-c", "core.commitGraph=true", "diff-index", "--cached",
                                          "--name-only", "HEAD").strip(), "", "git does not read the summary")
            self.assertEqual(self.other(), ["%s (the index holds another state)" % name])
        finally:
            (self.root / ".git/objects/info/commit-graph").unlink()

    def planted(self, root, name, source):
        """A compiled file for the module `name` in `root`, which prints that it is one, beside `source`."""
        put(root, name + ".py", 'print("the compiled file")\n')
        compiled = pathlib.Path(root) / "__pycache__" / ("%s.%s.pyc" % (name, sys.implementation.cache_tag))
        compiled.parent.mkdir(exist_ok=True)
        # Compiled so that Python does not look at the source again.
        py_compile.compile(str(pathlib.Path(root) / (name + ".py")), cfile=str(compiled),
                           invalidation_mode=py_compile.PycInvalidationMode.UNCHECKED_HASH)
        put(root, name + ".py", source)

    def said(self, arguments, env):
        done = subprocess.run([sys.executable, *arguments], capture_output=True, text=True, env=env)
        return done.stdout.strip() or done.stderr

    # What the caller has set for Python is not what the tests are about.
    PLAIN = {key: value for key, value in os.environ.items() if not key.startswith("PYTHON")}

    def test_a_python_that_a_gate_starts_reads_no_compiled_file_from_a_folder_of_such_files(self):
        with tempfile.TemporaryDirectory() as folder:
            root = pathlib.Path(folder)
            put(root, "tools/versions", "rust = 1.0.0\n")
            self.planted(root, "planted", 'print("the source")\n')
            code = "import sys; sys.path.insert(0, %r); import planted" % str(root)
            self.assertEqual(self.said(["-B", "-c", code], self.PLAIN), "the compiled file", "the fixture shows nothing")
            env = gate.environment(dict(os.environ), "stable", jobs=None, offline=True, root=root)
            self.assertEqual(env["PYTHONPYCACHEPREFIX"], str(root / "tools" / "versions" / "no-compiled-files"))
            self.assertEqual(self.said(["-c", code], env), "the source")

    def test_the_gate_reads_no_compiled_file_of_its_own_modules(self):
        with tempfile.TemporaryDirectory() as folder:
            tools = pathlib.Path(folder).resolve() / "tools"
            tools.mkdir()
            for name in ("gate.py", "child.py", "heavy.py", "versions"):
                shutil.copy(HERE / name, tools / name)
            shutil.copy(HERE.parent / "Cargo.toml", tools.parent / "Cargo.toml")
            # The first module of gefe that the gate reads, with a compiled file beside it.
            self.planted(tools, "child", (HERE / "child.py").read_text(encoding="utf-8"))
            code = "import sys; sys.path.insert(0, %r); import child" % str(tools)
            self.assertEqual(self.said(["-B", "-c", code], self.PLAIN), "the compiled file", "the fixture shows nothing")
            # Without the option that writes no compiled file, as a caller may start it.
            said = self.said([str(tools / "gate.py"), "versions", "rust"], self.PLAIN)
            self.assertEqual(said, gate.read_versions(HERE.parent)["rust"])
            # Where the file that the place is below is none, the gate ends before it reads a module:
            # as a folder, it can hold a compiled file at the very place where Python is told to look.
            (tools / "versions").unlink()
            with mock.patch.object(sys, "pycache_prefix", str(tools / "versions" / "no-compiled-files")):
                there = pathlib.Path(importlib.util.cache_from_source(str(tools / "child.py")))
            there.parent.mkdir(parents=True)
            beside = tools / "__pycache__" / ("child.%s.pyc" % sys.implementation.cache_tag)
            shutil.copy(beside, there)
            code = ("import sys; sys.pycache_prefix = %r; sys.path.insert(0, %r); import child"
                    % (str(tools / "versions" / "no-compiled-files"), str(tools)))
            self.assertEqual(self.said(["-B", "-c", code], self.PLAIN), "the compiled file", "the fixture shows nothing")
            said = self.said([str(tools / "gate.py"), "versions", "rust"], self.PLAIN)
            self.assertIn("tools/versions is no file", said)
            self.assertNotIn("the compiled file", said)

    def test_a_link_of_the_second_kind_that_windows_has_is_a_link(self):
        with tempfile.TemporaryDirectory() as folder:
            self.assertFalse(gate.is_link(pathlib.Path(folder)))
            self.assertFalse(gate.is_link(pathlib.Path(folder) / "missing"))
            # The fact that Windows gives about such a folder, which no other system has.
            junction = mock.Mock(st_mode=0o040755, st_reparse_tag=0xA0000003)
            other = mock.Mock(st_mode=0o040755, st_reparse_tag=0x80000017)
            with mock.patch.object(gate.os, "lstat", return_value=junction):
                self.assertTrue(gate.is_link(pathlib.Path(folder)))
            with mock.patch.object(gate.os, "lstat", return_value=other):
                self.assertFalse(gate.is_link(pathlib.Path(folder)))

    @unittest.skipUnless(os.name == "posix", "a system with modes of files")
    def test_a_file_that_may_be_run_is_compared_with_its_mode(self):
        put(self.root, "tools/run.sh", "#!/bin/sh\n")
        (self.root / "tools/run.sh").chmod(0o755)
        fixtures.commit(self.root, "a file that may be run")
        self.assertEqual(self.other(), [])
        (self.root / "tools/run.sh").chmod(0o644)
        self.assertEqual(self.other(), ["tools/run.sh (of another mode)"])

    def test_a_file_that_was_written_again_with_the_same_bytes_is_no_change(self):
        path = self.root / "crates/gefe-ga/src/lib.rs"
        path.write_bytes(path.read_bytes())
        # Another time than the one that git remembers for the file.
        os.utime(path, (1_000_000_000, 1_000_000_000))
        self.assertEqual(self.other(), [])

    def test_files_that_hold_nothing_are_compared_like_the_others(self):
        # Two of them, with one stored content, before and between files that hold something.
        put(self.root, ".first", "")
        put(self.root, "crates/gefe-ga/src/empty.rs", "")
        fixtures.commit(self.root, "two files that hold nothing")
        self.assertEqual(self.other(), [])
        put(self.root, "crates/gefe-ga/src/empty.rs", "\n")
        self.assertEqual(self.other(), ["crates/gefe-ga/src/empty.rs (changed)"])

    def test_another_repository_inside_the_commit_is_named_and_not_compared(self):
        fixtures.git(self.root, "update-index", "--add", "--cacheinfo", "160000,%s,inner" % self.first)
        fixtures.git(self.root, "commit", "--quiet", "-m", "another repository inside")
        self.assertEqual(self.other(), ["inner (another repository, which is not compared)"])

    def test_a_file_is_named_once_where_it_is_other_in_two_ways(self):
        name = "crates/gefe-ga/src/lib.rs"
        before = (self.root / name).read_bytes()
        # In the index in one state, and in the tree in a third one.
        put(self.root, name, "//! Changed.\n")
        fixtures.git(self.root, "add", name)
        put(self.root, name, "//! Changed again.\n")
        self.assertEqual(self.other(), ["%s (changed)" % name])
        # Taken out of the index, and still in the tree as the commit holds it.
        (self.root / name).write_bytes(before)
        fixtures.git(self.root, "rm", "--quiet", "--cached", "-f", name)
        self.assertEqual(self.other(), ["%s (the index holds another state)" % name])

    @unittest.skipUnless(os.name == "posix" and os.geteuid() != 0, "a system on which a file can be closed to its owner")
    def test_a_file_that_cannot_be_read_is_named(self):
        name = "crates/gefe-ga/src/lib.rs"
        (self.root / name).chmod(0)
        try:
            self.assertEqual(self.other(), ["%s (not to be read)" % name])
        finally:
            (self.root / name).chmod(0o644)

    @unittest.skipUnless(os.name == "posix", "a system whose names of files can hold a line break")
    def test_a_new_file_is_named_as_it_is_whatever_its_name_holds(self):
        put(self.root, "notes/caf\u00e9\nmore.txt", "New.\n")
        self.assertEqual(self.other(), ["notes/caf\u00e9\nmore.txt (git has not seen it)"])

    def test_a_refusal_names_five_files_and_says_that_there_are_more(self):
        for number in range(5):
            put(self.root, "new-%d.txt" % number, "New.\n")
        with self.assertRaises(gate.Refused) as refused:
            plan(self.root)
        self.assertTrue(str(refused.exception).endswith("new-4.txt (git has not seen it)"), str(refused.exception))
        put(self.root, "new-5.txt", "New.\n")
        with self.assertRaises(gate.Refused) as refused:
            plan(self.root)
        self.assertTrue(str(refused.exception).endswith("new-4.txt (git has not seen it) and more"),
                        str(refused.exception))
        self.assertNotIn("new-5.txt", str(refused.exception))

    def test_an_object_that_git_does_not_hold_is_named(self):
        with self.assertRaises(ValueError) as raised:
            gate.stored_contents(b"0123abcd blob 2\nab\n4567cdef missing\n", [b"0123abcd", b"4567cdef"])
        self.assertIn("does not hold the object 4567cdef", str(raised.exception))

    def test_an_answer_for_another_object_is_not_taken(self):
        answer = b"0123abcd blob 0\n\n4567cdef blob 2\nab\n"
        self.assertEqual(gate.stored_contents(answer, [b"0123abcd", b"4567cdef"]), [b"", b"ab"])
        with self.assertRaises(ValueError) as raised:
            gate.stored_contents(answer, [b"4567cdef", b"0123abcd"])
        self.assertIn("another object than 4567cdef", str(raised.exception))

    def after_its_gates(self, meanwhile):
        """Run the gate before a push with gates that all pass, and with something that happens while the first runs."""
        def passes(part, **options):
            if part.name == "fmt":
                meanwhile()
            return 0
        one = gate.Gate("prepush", root=self.root, offline=True)
        with contextlib.redirect_stdout(io.StringIO()), \
                mock.patch.object(gate.Gate, "call", autospec=True, side_effect=passes):
            one.prepush()
        return one

    def test_the_gate_passes_where_nothing_changed_while_its_gates_ran(self):
        self.assertEqual(self.after_its_gates(lambda: None).notes, ["ran fmt, rules, docs"])

    def test_a_tree_that_changed_while_the_gates_ran_fails_the_gate(self):
        with self.assertRaises(gate.Failed) as failed:
            self.after_its_gates(lambda: put(self.root, "crates/gefe-ga/src/lib.rs", "//! Saved by an editor.\n"))
        self.assertIn("changed while the gates ran", str(failed.exception))
        self.assertIn("crates/gefe-ga/src/lib.rs (changed)", str(failed.exception))
        # The gates ran, so the gate failed: it did not refuse to run.
        self.assertIs(type(failed.exception), gate.Failed)

    def test_the_tree_is_compared_after_the_gates_whatever_git_is_told_by_the_caller(self):
        with tempfile.TemporaryDirectory() as folder:
            other = workspace(pathlib.Path(folder) / "other")
            # The caller's variables name the other repository, whose tree is its commit.
            with mock.patch.dict(os.environ, {"GIT_DIR": str(other / ".git"), "GIT_WORK_TREE": str(other)}):
                with self.assertRaises(gate.Failed) as failed:
                    self.after_its_gates(lambda: put(self.root, "crates/gefe-ga/src/lib.rs", "//! Saved.\n"))
        self.assertIn("crates/gefe-ga/src/lib.rs (changed)", str(failed.exception))

    def test_a_tree_that_cannot_be_compared_after_the_gates_fails_the_gate_with_that_reason(self):
        with tempfile.TemporaryDirectory() as folder:
            try:
                with self.assertRaises(gate.Failed) as failed:
                    self.after_its_gates(lambda: fixtures.git(self.root, "config", "core.worktree", folder))
            finally:
                fixtures.git(self.root, "config", "--unset", "core.worktree")
        self.assertIn("after the gates ran, git takes", str(failed.exception))
        self.assertIn("nothing shows", str(failed.exception))
        self.assertNotIn("changed while", str(failed.exception))
        self.assertIs(type(failed.exception), gate.Failed)

    def test_a_commit_that_was_made_while_the_gates_ran_fails_the_gate(self):
        def commits():
            put(self.root, "crates/gefe-ga/src/lib.rs", "//! Committed in another shell.\n")
            fixtures.commit(self.root, "meanwhile")
        with self.assertRaises(gate.Failed) as failed:
            self.after_its_gates(commits)
        self.assertIn("commit %s was checked out when the gates began" % self.first[:12], str(failed.exception))

    def test_the_commit_is_read_as_it_is_stored(self):
        # A machine can keep an object in the place of another one. What is pushed is what is stored.
        name = "crates/gefe-ga/src/lib.rs"
        stored = fixtures.git(self.root, "rev-parse", "HEAD:" + name).strip()
        put(self.root, "other.txt", "//! Another content.\n")
        other = fixtures.git(self.root, "hash-object", "-w", "other.txt").strip()
        (self.root / "other.txt").unlink()
        fixtures.git(self.root, "replace", stored, other)
        try:
            self.assertEqual(self.other(), [])
        finally:
            fixtures.git(self.root, "replace", "-d", stored)

    def test_a_tree_that_cannot_be_compared_counts_as_changed(self):
        with tempfile.TemporaryDirectory() as folder:
            found = gate.other_than_the_commit(pathlib.Path(folder), gate.passed_on(dict(os.environ)))
        self.assertEqual(len(found), 1, found)
        self.assertIn("could not be compared", found[0])

    def test_a_folder_of_the_repository_is_not_taken_for_its_tree(self):
        found = gate.other_than_the_commit(self.root / "crates", gate.passed_on(dict(os.environ)))
        self.assertEqual(len(found), 1, found)
        self.assertIsInstance(found[0], gate.NotCompared)
        self.assertIn("git takes %s as the tree" % self.root.resolve().as_posix(), found[0])

    def test_the_comparison_is_of_this_repository_whatever_git_is_told_by_the_caller(self):
        with tempfile.TemporaryDirectory() as folder:
            other = workspace(pathlib.Path(folder) / "other")
            put(self.root, "notes.txt", "New.\n")
            # The caller's variables name the other repository, whose tree is its commit.
            with mock.patch.dict(os.environ, {"GIT_DIR": str(other / ".git"), "GIT_WORK_TREE": str(other)}):
                with self.assertRaises(gate.Refused) as refused:
                    plan(self.root)
                status, said = call("fmt", self.root)
        self.assertIn("notes.txt (git has not seen it)", str(refused.exception))
        self.assertIn("with changes that are not committed |", said.splitlines()[-1])

    def test_a_file_with_a_letter_outside_ascii_in_its_name_changes_its_package(self):
        # In lines, git writes such a name in another form, which would be the name of no package.
        put(self.root, "crates/gefe-ga/src/caf\u00e9.rs", "//! A module.\n")
        fixtures.commit(self.root, "a module")
        self.assertIn(("test", ["gefe", "gefe-ga", "joint-tests"]), plan(self.root))

    def test_a_change_to_a_document_runs_the_gates_of_the_whole(self):
        put(self.root, "docs/src/page.md", "A page.\n")
        fixtures.commit(self.root, "a page")
        self.assertEqual(plan(self.root), [("fmt", None), ("rules", None), ("docs", None)])

    def test_a_changed_package_is_linted_and_tested_with_what_depends_on_it(self):
        put(self.root, "crates/gefe-ga/src/lib.rs", "//! Changed.\n")
        fixtures.commit(self.root, "a change")
        self.assertEqual(plan(self.root), [("fmt", None), ("rules", None), ("docs", None),
                                           ("lint", ["gefe", "gefe-ga", "joint-tests"]),
                                           ("test", ["gefe", "gefe-ga", "joint-tests"]), ("nostd", None)])

    # trace: QLT-09
    def test_a_change_to_the_library_does_not_build_for_the_target_without_the_standard_library(self):
        put(self.root, "crates/gefe/src/lib.rs", "//! Changed.\n")
        fixtures.commit(self.root, "a change")
        self.assertEqual(plan(self.root), [("fmt", None), ("rules", None), ("docs", None),
                                           ("lint", ["gefe"]),
                                           ("test", ["gefe"])])

    def test_a_change_to_a_helper_package_does_not_build_for_the_target_without_the_standard_library(self):
        put(self.root, "benches/src/lib.rs", "//! Changed.\n")
        fixtures.commit(self.root, "a change")
        self.assertEqual(plan(self.root), [("fmt", None), ("rules", None), ("docs", None),
                                           ("lint", ["benches"]), ("test", ["benches"])])

    def test_a_change_under_tools_counts_as_a_change_to_every_package(self):
        put(self.root, "tools/versions", (self.root / "tools" / "versions").read_text(encoding="utf-8") + "\n")
        fixtures.commit(self.root, "a change to a tool")
        every = sorted(fixtures.BASE)
        self.assertEqual(plan(self.root), [("fmt", None), ("rules", None), ("docs", None),
                                           ("lint", every), ("test", every), ("nostd", None)])

    def test_a_changed_manifest_also_runs_the_check_of_the_dependencies(self):
        manifest = self.root / "crates" / "gefe-ga" / "Cargo.toml"
        manifest.write_text(manifest.read_text(encoding="utf-8") + "\n# A change.\n", encoding="utf-8")
        fixtures.commit(self.root, "a manifest")
        self.assertEqual(self.names(plan(self.root)), ["fmt", "rules", "docs", "lint", "test", "nostd", "deny"])

    def test_several_commits_since_the_remote_count_together(self):
        put(self.root, "crates/gefe-ga/src/lib.rs", "//! Changed.\n")
        fixtures.commit(self.root, "one")
        put(self.root, "benches/src/lib.rs", "//! Changed.\n")
        fixtures.commit(self.root, "two")
        self.assertIn(("test", ["benches", "gefe", "gefe-ga", "joint-tests"]), plan(self.root))

    def test_a_tree_with_a_change_that_is_not_committed_is_refused(self):
        put(self.root, "crates/gefe-ga/src/lib.rs", "//! Changed, and not committed.\n")
        with self.assertRaises(gate.Refused) as raised:
            plan(self.root)
        self.assertIn("not committed", str(raised.exception))
        self.assertIn("crates/gefe-ga/src/lib.rs", str(raised.exception))

    def test_a_tree_with_a_new_file_that_is_not_committed_is_refused(self):
        put(self.root, "crates/gefe-ga/src/new.rs", "//! New.\n")
        with self.assertRaises(gate.Refused):
            plan(self.root)

    def test_a_new_file_is_seen_whatever_the_settings_of_git_say(self):
        fixtures.git(self.root, "config", "status.showUntrackedFiles", "no")
        try:
            put(self.root, "crates/gefe-ga/src/new.rs", "//! New.\n")
            self.assertEqual(fixtures.git(self.root, "status", "--porcelain").strip(), "")
            with self.assertRaises(gate.Refused) as raised:
                plan(self.root)
            self.assertIn("crates/gefe-ga/src/new.rs", str(raised.exception))
        finally:
            fixtures.git(self.root, "config", "--unset", "status.showUntrackedFiles")

    def test_a_file_that_moved_out_of_a_package_changes_that_package(self):
        put(self.root, "crates/gefe-ga/src/crossover.rs", "//! A module of the crate, long enough to be paired.\n" * 5)
        moved_from = fixtures.commit(self.root, "a module")
        fixtures.git(self.root, "update-ref", "refs/remotes/origin/main", moved_from)
        (self.root / "docs").mkdir(exist_ok=True)
        fixtures.git(self.root, "mv", "crates/gefe-ga/src/crossover.rs", "docs/crossover.md")
        fixtures.commit(self.root, "the module moves under the documents")
        found = plan(self.root)
        self.assertIn(("lint", ["gefe", "gefe-ga", "joint-tests"]), found)
        self.assertIn(("test", ["gefe", "gefe-ga", "joint-tests"]), found)

    def test_a_push_of_a_tag_with_a_message_counts_as_its_commit(self):
        put(self.root, "benches/src/lib.rs", "//! Changed.\n")
        fixtures.commit(self.root, "a change")
        fixtures.git(self.root, "-c", "user.name=somebody", "-c", "user.email=somebody@example.invalid",
                     "tag", "-a", "0.0.1", "-m", "a tag with a message")
        tag = fixtures.git(self.root, "rev-parse", "0.0.1").strip()
        try:
            self.assertNotEqual(tag, fixtures.git(self.root, "rev-parse", "HEAD").strip())
            self.assertIn(("test", ["benches"]), plan(self.root, pushed=[tag]))
        finally:
            fixtures.git(self.root, "tag", "-d", "0.0.1")

    def test_a_refusal_ends_the_gate_with_a_status_that_is_not_0_and_runs_nothing(self):
        put(self.root, "crates/gefe-ga/src/lib.rs", "//! Changed, and not committed.\n")
        status, said = call("prepush", self.root)
        self.assertEqual(status, 2)
        self.assertIn("REFUSED", said)
        self.assertNotIn("$ cargo", said)
        self.assertTrue(said.strip().splitlines()[-1].startswith("gate prepush: FAILED | commit "), said)

    def test_a_push_of_another_commit_than_the_one_that_is_checked_out_is_refused(self):
        put(self.root, "benches/src/lib.rs", "//! Changed.\n")
        second = fixtures.commit(self.root, "a change")
        self.assertIn(("test", ["benches"]), plan(self.root, pushed=[second]))
        with self.assertRaises(gate.Refused) as raised:
            plan(self.root, pushed=[self.first])
        self.assertIn("is checked out", str(raised.exception))

    def test_without_the_main_branch_of_the_remote_every_package_counts_as_changed(self):
        fixtures.git(self.root, "update-ref", "-d", "refs/remotes/origin/main")
        every = sorted(fixtures.BASE)
        self.assertEqual(plan(self.root), [("fmt", None), ("rules", None), ("docs", None),
                                           ("lint", every), ("test", every), ("nostd", None), ("deny", None)])


class TheListOfIgnoredFiles(unittest.TestCase):
    """The list of this repository: what it hides, the gate before a push does not compare."""

    # One folder by its whole path from the root: names of letters, digits, `_`, `-` and `.`, none of which
    # begins with a dot, and no pattern.
    A_FOLDER = re.compile(r"^(/[A-Za-z0-9_][A-Za-z0-9_.-]*)+/$")
    ADVICE = ("a rule of .gitignore is the whole path of one folder from the root, like `/target/`, with no pattern "
              "and no name that begins with a dot: any other rule also meets a file or a folder inside a package, "
              "which a build reads and the gate before a push would not compare. What a tool writes elsewhere, or "
              "into a folder whose name begins with a dot, is named in the list that a copy keeps for itself")

    def rules(self, text):
        """The lines that git reads as rules, as they stand: a space at an end of a line is part of the rule here."""
        return [line for line in text.split("\n") if line and not line.startswith("#")]

    def wrong(self, rules):
        return [rule for rule in rules if not self.A_FOLDER.match(rule)]

    def test_every_rule_is_the_whole_path_of_one_folder_from_the_root(self):
        rules = self.rules((HERE.parent / ".gitignore").read_text(encoding="utf-8"))
        self.assertIn("/target/", rules)
        self.assertEqual(self.wrong(rules), [], self.ADVICE)

    def test_no_rule_names_a_folder_in_which_the_commit_holds_a_file(self):
        # The form cannot tell a folder of a tool from a folder of a package: `/crates/` has the form.
        def held(folder):
            return fixtures.git(HERE.parent, "ls-files", "-z", "--", ":(top,literal)" + folder).split("\0")[:-1]
        for rule in self.rules((HERE.parent / ".gitignore").read_text(encoding="utf-8")):
            with self.subTest(rule):
                self.assertEqual(held(rule.strip("/"))[:3], [], "a rule of .gitignore names a folder of the commit")
        self.assertIn("tools/gate.py", held("tools"), "the question shows nothing")

    def test_a_rule_of_another_form_is_seen(self):
        for rule in ("target/", "/target", "__pycache__/", "*.pdb", "**/*.rs.bk", "rustc-ice-*.txt", "*.rs", "**/*.toml",
                     "lib*.txt", "/*/", "/crates/*/src/", "/[a-z]*/", "/tools/*/__pycache__/", "/mutants.out*/",
                     "!/target/keep/", "/a?c/", ".DS_Store", "/target/ ", " /target/", " # no comment", "/tar get/",
                     "\\/target/", "//", "/", "/target/\r"):
            with self.subTest(rule):
                self.assertEqual(self.wrong(self.rules("/target/\n%s\n" % rule)), [rule])
        self.assertEqual(self.wrong(self.rules("# A comment\n\n/target/\n/docs/book/\n/a.b/c_d/e-f/\n")), [])

    def test_a_fixture_takes_no_list_of_ignored_files_from_the_machine(self):
        with tempfile.TemporaryDirectory() as folder:
            home = pathlib.Path(folder) / "home"
            put(home, ".config/git/ignore", "*\n")
            put(home, ".gitconfig", "[core]\n\texcludesFile = %s\n" % (home / ".config/git/ignore").as_posix())
            with mock.patch.dict(os.environ, {"HOME": str(home), "USERPROFILE": str(home),
                                              "XDG_CONFIG_HOME": str(home / ".config"),
                                              "GIT_CONFIG_GLOBAL": str(home / ".gitconfig")}):
                root = fixtures.repository(pathlib.Path(folder) / "repository")
                put(root, "new.rs", "//! New.\n")
                self.assertEqual(fixtures.git(root, "status", "--porcelain").strip(), "?? new.rs")
                # The machine's list is what would have hidden it.
                fixtures.git(root, "config", "--unset", "core.excludesFile")
                self.assertEqual(fixtures.git(root, "status", "--porcelain").strip(), "", "the fixture shows nothing")


class EveryGate(unittest.TestCase):
    """What holds for every gate, shown on a workspace of its own."""

    @classmethod
    def setUpClass(cls):
        cls.folder = tempfile.TemporaryDirectory()
        cls.root = workspace(pathlib.Path(cls.folder.name) / "workspace")
        cls.first = fixtures.git(cls.root, "rev-parse", "HEAD").strip()

    @classmethod
    def tearDownClass(cls):
        cls.folder.cleanup()

    def setUp(self):
        fixtures.git(self.root, "reset", "--quiet", "--hard", self.first)
        fixtures.git(self.root, "clean", "--quiet", "-fd")

    def test_the_last_line_names_the_gate_the_result_the_commit_and_the_compiler(self):
        status, said = call("test", self.root)
        self.assertEqual(status, 0, said)
        lines = said.strip().splitlines()
        wanted = gate.read_versions(self.root)["rust"]
        self.assertEqual(lines[0].split(" (")[0], "gate test: rustc %s" % wanted)
        self.assertTrue(lines[-1].startswith("gate test: PASSED | commit %s | rustc %s " % (self.first[:12], wanted)),
                        lines[-1])
        # Both builds ran.
        self.assertIn("$ cargo test --locked --workspace\n", said)
        self.assertIn("$ cargo test --locked --workspace --release\n", said)

    def test_the_last_line_says_where_the_tree_is_not_the_commit(self):
        put(self.root, "notes.txt", "not committed\n")
        status, said = call("fmt", self.root)
        self.assertEqual(status, 0, said)
        self.assertIn("commit %s with changes that are not committed" % self.first[:12],
                      said.strip().splitlines()[-1])

    def test_a_crate_that_needs_the_standard_library_does_not_pass_the_build_without_it(self):
        status, said = call("nostd", self.root)
        self.assertEqual(status, 1, said)
        self.assertIn("thumbv7em-none-eabihf", said)
        for name in gate.CORE_CRATES:
            put(self.root, "crates/%s/src/lib.rs" % name, "//! A fixture.\n#![no_std]\n")
        fixtures.commit(self.root, "without the standard library")
        status, said = call("nostd", self.root)
        self.assertEqual(status, 0, said)

    def test_a_file_that_is_not_formatted_fails_the_gate(self):
        put(self.root, "benches/src/lib.rs", "//! A fixture.\npub fn f( ) { }\n")
        status, said = call("fmt", self.root)
        self.assertEqual(status, 1, said)

    def test_a_warning_fails_the_lints(self):
        packages = fixtures.base()
        for package in packages.values():
            package.pop("dependencies", None)
        with tempfile.TemporaryDirectory() as folder:
            root = fixtures.repository(fixtures.write(folder, packages))
            put(root, "tools/versions", (HERE / "versions").read_text(encoding="utf-8"))
            fixtures.lock(root)
            fixtures.commit(root, "a workspace without a warning")
            status, said = call("lint", root)
            self.assertEqual(status, 0, said)
            put(root, "benches/src/lib.rs", "//! A fixture.\nfn never_used() {}\n")
            status, said = call("lint", root)
        self.assertEqual(status, 1, said)
        self.assertIn("never used", said)

    def test_a_dependency_that_nothing_uses_fails_the_lints(self):
        # In the fixture every crate names dependencies that its code does not use.
        status, said = call("lint", self.root)
        self.assertEqual(status, 1, said)
        self.assertIn("unused dependency `gefe-core`", said)

    def test_with_a_compiler_of_another_version_the_first_line_says_so_and_nothing_runs(self):
        with mock.patch.object(gate, "rustc_version", return_value="rustc 1.99.0 (0123456789 2026-10-01)"):
            status, said = call("test", self.root)
        lines = said.strip().splitlines()
        wanted = gate.read_versions(self.root)["rust"]
        self.assertEqual(status, 2)
        self.assertIn("NOT RUN", lines[0])
        self.assertIn("rustc %s, the compiler of tools/versions" % wanted, lines[0])
        self.assertIn("rustc 1.99.0", lines[0])
        self.assertNotIn("$ cargo", said)
        self.assertTrue(lines[-1].startswith("gate test: FAILED | "), lines[-1])
        self.assertIn("rustc 1.99.0", lines[-1])

    def test_a_toolchain_that_is_not_installed_is_not_fetched_and_nothing_runs(self):
        with tempfile.TemporaryDirectory() as folder:
            root = workspace(folder, versions=lambda text: text.replace(
                "rust = %s" % gate.read_versions(HERE.parent)["rust"], "rust = 1.0.0"))
            status, said = call("test", root)
        self.assertEqual(status, 2, said)
        self.assertIn("NOT RUN", said.splitlines()[0])
        self.assertIn("rustc 1.0.0, the compiler of tools/versions", said.splitlines()[0])
        self.assertNotIn("$ cargo", said)

    def test_a_tool_of_another_version_is_said_and_nothing_runs(self):
        with tempfile.TemporaryDirectory() as folder:
            root = workspace(folder, versions=lambda text: text.replace(
                "cargo-deny = %s" % gate.read_versions(HERE.parent)["cargo-deny"], "cargo-deny = 0.0.1"))
            status, said = call("deny", root)
        self.assertEqual(status, 2, said)
        self.assertIn("NOT RUN: tools/versions names cargo-deny 0.0.1", said)
        self.assertNotIn("$ cargo deny", said)

    def test_a_flag_of_the_caller_for_the_compiler_does_not_reach_the_build(self):
        put(self.root, "crates/gefe-math/src/lib.rs", CALLER_FLAG)
        fixtures.commit(self.root, "a line that a flag of the caller would break")
        caller = dict(os.environ, RUSTFLAGS="--cfg caller_flag")
        # The fixture does notice the flag where it arrives.
        reached = subprocess.run(["cargo", "check", "--locked", "--offline", "-p", "gefe-math"], cwd=str(self.root),
                                 env=dict(caller, CARGO_TARGET_DIR=str(self.root / "target" / "reached")),
                                 capture_output=True, text=True)
        self.assertNotEqual(reached.returncode, 0)
        self.assertIn("a flag of the caller reached the build", reached.stderr)
        # Through the gate it does not arrive.
        status, said = call("test", self.root, caller=caller)
        self.assertEqual(status, 0, said)

    def test_a_failing_test_fails_the_gate(self):
        put(self.root, "benches/src/lib.rs", "//! A fixture.\n#[test]\nfn fails() { assert_eq!(1, 2); }\n")
        fixtures.commit(self.root, "a failing test")
        status, said = call("test", self.root)
        self.assertEqual(status, 1, said)
        self.assertIn("the tests of the debug build ended with status", said)
        self.assertTrue(said.strip().splitlines()[-1].startswith("gate test: FAILED | "), said)

    def test_the_fresh_pass_fails_where_its_marker_did_not_run(self):
        status, said = call("test", self.root, fresh=True)
        self.assertEqual(status, 1, said)
        self.assertIn("`fresh_pass::the_fresh_pass_ran` of joint-tests did not run", said)
        self.assertIn("this was not the fresh pass", said)

    def test_the_fresh_pass_passes_where_its_marker_ran_in_both_builds(self):
        put(self.root, "joint-tests/src/lib.rs", MARKER)
        fixtures.commit(self.root, "the marker")
        status, said = call("test", self.root, fresh=True)
        self.assertEqual(status, 0, said)
        # In each build once with every test, and once by itself.
        self.assertEqual(said.count("test fresh_pass::the_fresh_pass_ran ... ok"), 4, said)
        self.assertIn("fresh seeds", said.strip().splitlines()[-1])
        # Without the flag the marker does not exist, and the gate does not ask for it.
        status, said = call("test", self.root)
        self.assertEqual(status, 0, said)
        self.assertNotIn("the_fresh_pass_ran", said)

    def test_the_marker_in_another_package_does_not_count(self):
        put(self.root, "benches/src/lib.rs", MARKER)
        fixtures.commit(self.root, "the marker, in a package that is not the one of the joint tests")
        status, said = call("test", self.root, fresh=True)
        self.assertIn("test fresh_pass::the_fresh_pass_ran ... ok", said)
        self.assertEqual(status, 1, said)
        self.assertIn("of joint-tests did not run", said)

    def test_a_configuration_file_of_cargo_outside_the_repository_does_not_set_flags(self):
        put(self.root, "crates/gefe-math/src/lib.rs", CALLER_FLAG)
        fixtures.commit(self.root, "a line that a flag of the caller would break")
        with tempfile.TemporaryDirectory() as home:
            put(home, "config.toml", '[build]\nrustflags = ["--cfg", "caller_flag"]\n')
            caller = dict(os.environ, CARGO_HOME=home)
            # The fixture does notice the flag where the file is read. This test may itself run
            # under a gate, whose variables go before the file: the trial runs without them.
            bare = {name: value for name, value in caller.items()
                    if name not in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "CARGO_BUILD_RUSTFLAGS")}
            reached = subprocess.run(["cargo", "check", "--locked", "--offline", "-p", "gefe-math"],
                                     cwd=str(self.root), capture_output=True, text=True,
                                     env=dict(bare, CARGO_TARGET_DIR=str(self.root / "target" / "reached")))
            self.assertNotEqual(reached.returncode, 0)
            self.assertIn("a flag of the caller reached the build", reached.stderr)
            # Through the gate it does not arrive.
            status, said = call("test", self.root, caller=caller)
        self.assertEqual(status, 0, said)

    def test_a_configuration_file_of_cargo_outside_the_repository_does_not_move_what_a_build_writes(self):
        with tempfile.TemporaryDirectory() as home:
            elsewhere = pathlib.Path(home) / "elsewhere"
            put(home, "config.toml", "[build]\nbuild-dir = '%s'\n" % elsewhere)
            caller = dict(os.environ, CARGO_HOME=home)
            # The setting does move the files where the file is read. This test may itself run
            # under a gate, whose variables go before the file: the trial runs without them.
            bare = {name: value for name, value in caller.items()
                    if name not in ("CARGO_BUILD_BUILD_DIR", "CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR")}
            subprocess.run(["cargo", "check", "--locked", "--offline", "-p", "gefe-math"], cwd=str(self.root),
                           capture_output=True, text=True, env=bare, check=True)
            self.assertTrue(elsewhere.is_dir(), "the compiler of this test does not know the setting")
            shutil.rmtree(elsewhere)
            shutil.rmtree(self.root / "target", ignore_errors=True)
            # Through the gate it does not arrive.
            status, said = call("test", self.root, caller=caller)
            self.assertEqual(status, 0, said)
            self.assertFalse(elsewhere.exists())

    def test_a_configuration_file_of_cargo_outside_the_repository_does_not_run_the_tests_with_another_program(self):
        # `runner = "true"` would run no test at all, and every test would count as passed.
        put(self.root, "crates/gefe-math/src/lib.rs", "//! A fixture.\n#[test]\nfn fails() { assert_eq!(1, 2); }\n")
        fixtures.commit(self.root, "a test that fails")
        with tempfile.TemporaryDirectory() as home:
            put(home, "config.toml", '[target.%s]\nrunner = "true"\n' % host_of_the_compiler())
            status, said = call("test", self.root, caller=dict(os.environ, CARGO_HOME=home))
        self.assertEqual(status, 2, said)
        self.assertIn("NOT RUN: Cargo reads", said)
        self.assertIn("and it sets `target`", said)
        self.assertNotIn("Compiling", said)
        self.assertTrue(said.splitlines()[-1].startswith("gate test: FAILED"), said)
        status, said = call("test", self.root)
        self.assertEqual(status, 1, said)

    def test_the_commit_of_the_last_line_is_that_of_this_repository_whatever_git_is_told_by_the_caller(self):
        with tempfile.TemporaryDirectory() as folder:
            other = workspace(pathlib.Path(folder) / "other")
            put(other, "README.md", "Another repository.\n")
            elsewhere = fixtures.commit(other, "another commit")
            self.assertNotEqual(elsewhere, self.first)
            with mock.patch.dict(os.environ, {"GIT_DIR": str(other / ".git"), "GIT_WORK_TREE": str(other)}):
                status, said = call("fmt", self.root)
        self.assertEqual(status, 0, said)
        self.assertIn("| commit %s |" % self.first[:12], said.splitlines()[-1])

    def test_a_configuration_file_of_cargo_outside_the_repository_does_not_silence_a_lint(self):
        put(self.root, "benches/src/lib.rs", "//! A fixture.\nfn never_called() {}\n")
        fixtures.commit(self.root, "a function that nothing calls")
        status, said = call("lint", self.root)
        self.assertEqual(status, 1, said)
        with tempfile.TemporaryDirectory() as home:
            put(home, "config.toml", '[build]\nrustflags = ["-A", "dead_code"]\n')
            status, said = call("lint", self.root, caller=dict(os.environ, CARGO_HOME=home))
        self.assertEqual(status, 1, said)
        self.assertIn("never_called", said)

    def test_the_stress_runs_fail_where_their_program_does_not_exist(self):
        status, said = call("stress", self.root)
        self.assertEqual(status, 1, said)
        self.assertIn("the program `stress` of joint-tests does not exist", said)

    def test_the_benchmarks_fail_where_there_is_no_workload(self):
        status, said = call("bench", self.root)
        self.assertEqual(status, 1, said)
        self.assertIn("there is no workload to run", said)

    def test_the_build_without_the_standard_library_fails_where_a_crate_of_the_set_is_missing(self):
        packages = fixtures.base()
        del packages["gefe-ga"]
        packages["joint-tests"]["dependencies"].remove("gefe-ga")
        packages["gefe"]["dependencies"].remove("gefe-ga")
        with tempfile.TemporaryDirectory() as folder:
            root = fixtures.repository(fixtures.write(folder, packages))
            put(root, "tools/versions", (HERE / "versions").read_text(encoding="utf-8"))
            fixtures.lock(root)
            fixtures.commit(root, "a workspace without one of the four crates")
            status, said = call("nostd", root)
        self.assertEqual(status, 1, said)


@unittest.skipUnless(shutil.which("sh") and shutil.which("git"), "the hook and the stand-ins of this test need a POSIX shell")
class TheHookFindsPython(unittest.TestCase):
    """The hook calls Python by the first of its names that really runs.

    On Windows a name can be found and start nothing: `python3` may be a stub
    that points to a store. Stand-ins play that here, on every system: git
    brings the shell that runs the hook, and the same shell runs them.
    """

    STUB = "#!/bin/sh\nexit 49\n"
    WORKS = "#!/bin/sh\nif [ \"$1\" = \"-c\" ]; then exit 0; fi\necho \"%s: $*\"\nexit 7\n"
    # The launcher of Windows takes the version first.
    LAUNCHER = "#!/bin/sh\nif [ \"$1\" != \"-3\" ]; then exit 2; fi\nif [ \"$2\" = \"-c\" ]; then exit 0; fi\necho \"%s: $*\"\nexit 0\n"
    OLD = "#!/bin/sh\nif [ \"$1\" = \"-c\" ]; then exit 1; fi\necho \"%s: $*\"\nexit 0\n"

    def hook(self, **programs):
        with tempfile.TemporaryDirectory() as folder:
            # git from where it is, through a stand-in of its own; Python only from the stand-ins.
            programs["git"] = '#!/bin/sh\nexec "' + pathlib.Path(shutil.which("git")).as_posix() + '" "$@"\n'
            for name, text in programs.items():
                path = pathlib.Path(folder) / name
                # With the line ends of the shell, on every system.
                path.write_text(text % name if "%s: " in text else text, encoding="utf-8", newline="\n")
                path.chmod(0o755)
            done = subprocess.run([shutil.which("sh"), str(HERE / "hooks" / "pre-push")], cwd=str(HERE.parent),
                                  env={"PATH": folder}, capture_output=True, text=True, stdin=subprocess.DEVNULL)
        return done

    def gate(self):
        """The script of the gates as the hook names it: under the root that git prints."""
        root = subprocess.run(["git", "rev-parse", "--show-toplevel"], cwd=str(HERE.parent), capture_output=True,
                              text=True, check=True).stdout.strip()
        return root + "/tools/gate.py"

    def test_the_first_name_is_taken_where_it_runs(self):
        done = self.hook(python3=self.WORKS, python=self.WORKS)
        self.assertEqual(done.stdout.strip(), "python3: -B %s prepush --hook" % self.gate(), done.stderr)
        # The status of the gate is the status of the hook.
        self.assertEqual(done.returncode, 7)

    def test_a_name_that_starts_nothing_is_passed_over(self):
        done = self.hook(python3=self.STUB, python=self.WORKS)
        self.assertEqual(done.stdout.strip(), "python: -B %s prepush --hook" % self.gate(), done.stderr)

    def test_the_launcher_is_called_with_its_version(self):
        done = self.hook(python3=self.STUB, py=self.LAUNCHER)
        self.assertEqual(done.stdout.strip(), "py: -3 -B %s prepush --hook" % self.gate(), done.stderr)

    def test_a_python_that_is_too_old_is_passed_over(self):
        done = self.hook(python3=self.OLD, python=self.WORKS)
        self.assertTrue(done.stdout.startswith("python: "), done.stdout)

    def test_nothing_is_pushed_where_no_python_runs(self):
        done = self.hook(python3=self.STUB)
        self.assertEqual(done.returncode, 1)
        self.assertEqual(done.stdout, "")
        self.assertIn("Nothing is pushed", done.stderr)


def host_of_the_compiler():
    """The platform that the compiler builds for where nothing else is said."""
    said = subprocess.run(["rustc", "-vV"], capture_output=True, text=True, check=True).stdout
    return re.search(r"^host: (\S+)$", said, re.M).group(1)


class TheCratesOfTheGates(unittest.TestCase):
    """Which crates each gate that names a set runs on."""

    def test_the_library_stands_beside_the_crates_of_the_core_layer_and_is_none_of_them(self):
        self.assertEqual(gate.CORE_CRATES, ("gefe-math", "gefe-core", "gefe-engine", "gefe-ga"))
        self.assertEqual(gate.CHECKED_CRATES, ("gefe-math", "gefe-core", "gefe-engine", "gefe-ga", "gefe"))

    # trace: QLT-09
    def test_the_build_without_the_standard_library_is_of_the_four_and_not_of_the_library(self):
        with tempfile.TemporaryDirectory() as folder:
            one = Recorded("nostd", workspace(folder))
            with contextlib.redirect_stdout(io.StringIO()):
                one.nostd()
        self.assertEqual(one.commands, [["cargo", "build", "--locked", "--target", "thumbv7em-none-eabihf",
                                         "-p", "gefe-math", "-p", "gefe-core", "-p", "gefe-engine", "-p", "gefe-ga"]])


class SettingsFromOutside(unittest.TestCase):
    """A configuration file of Cargo outside the repository is an input that a gate cannot switch off."""

    def test_a_file_above_the_repository_and_one_of_the_user_are_found(self):
        with tempfile.TemporaryDirectory() as folder:
            base = pathlib.Path(folder).resolve()
            root = base / "above" / "copy"
            root.mkdir(parents=True)
            self.assertEqual([p for p in gate.settings_from_outside({"CARGO_HOME": str(base / "home")}, root)
                              if base in p.parents], [])
            put(base, "above/.cargo/config.toml", "[build]\n")
            put(base, "home/config.toml", "[build]\n")
            found = [p for p in gate.settings_from_outside({"CARGO_HOME": str(base / "home")}, root)
                     if base in p.parents]
        self.assertEqual(found, [base / "above" / ".cargo" / "config.toml", base / "home" / "config.toml"])

    def test_a_file_of_the_repository_itself_counts_where_git_does_not_track_it(self):
        with tempfile.TemporaryDirectory() as folder:
            root = workspace(folder).resolve()
            caller = dict(os.environ, CARGO_HOME=str(root / "no-such-folder"))
            own = root / ".cargo" / "config.toml"

            def found():
                return [p for p in gate.settings_from_outside(caller, root) if root in p.parents]

            self.assertEqual(found(), [])
            put(root, ".cargo/config.toml", "[build]\n")
            self.assertEqual(found(), [own])
            # A rule of ignoring of this machine hides the file from a status, and not from Cargo.
            put(root, ".git/info/exclude", ".cargo/\n")
            self.assertEqual(fixtures.git(root, *STATUS).strip(), "")
            self.assertEqual(found(), [own])
            # Once it is committed it is a file of the project, which a review reads.
            fixtures.git(root, "add", "--force", ".cargo/config.toml")
            fixtures.commit(root, "settings of the project")
            self.assertEqual(found(), [])
            # Whether git tracks it is asked of this repository, whatever the caller tells git.
            with tempfile.TemporaryDirectory() as second:
                other = workspace(second)
                told = {"GIT_DIR": str(other / ".git"), "GIT_WORK_TREE": str(other)}
                with mock.patch.dict(os.environ, told):
                    caller.update(told)
                    self.assertEqual(found(), [])

    def test_a_folder_of_cargo_that_is_named_from_where_cargo_runs_is_read_there(self):
        # Cargo reads such a name against the folder that it runs in: the repository.
        with tempfile.TemporaryDirectory() as folder:
            base = pathlib.Path(folder).resolve()
            root = base / "copy"
            root.mkdir()
            put(root, "its-home/config.toml", "[profile.dev]\nopt-level = 3\n")
            found = gate.settings_from_outside({"CARGO_HOME": "its-home"}, root)
        self.assertIn(root / "its-home" / "config.toml", found)

    def test_the_folders_above_a_further_folder_are_read_too(self):
        with tempfile.TemporaryDirectory() as folder:
            base = pathlib.Path(folder).resolve()
            root = base / "copy"
            root.mkdir()
            put(base, "temporary/.cargo/config.toml", "[env]\nA = '1'\n")
            put(base, "temporary/files/.cargo/config", "[env]\nA = '1'\n")
            caller = {"CARGO_HOME": str(base / "home")}
            inside = [p for p in gate.settings_from_outside(caller, root) if base in p.parents]
            beside = [p for p in gate.settings_from_outside(caller, root, [base / "temporary" / "files"])
                      if base in p.parents]
        self.assertEqual(inside, [])
        self.assertEqual(beside, [base / "temporary" / "files" / ".cargo" / "config",
                                  base / "temporary" / ".cargo" / "config.toml"])

    def test_the_gate_that_builds_in_a_copy_reads_the_files_above_the_copy(self):
        # The tool for mutation testing copies the repository to the folder for temporary files.
        name = "TMP" if gate.system() == "win32" else "TMPDIR"
        with tempfile.TemporaryDirectory() as folder:
            root = workspace(pathlib.Path(folder) / "copy")
            temporary = pathlib.Path(folder).resolve() / "temporary"
            put(temporary, ".cargo/config.toml", "[target.%s]\nrunner = 'true'\n" % host_of_the_compiler())
            caller = dict(os.environ, CARGO_HOME=str(root / "no-such-folder"))
            caller[name] = str(temporary)
            self.assertEqual(gate.temporary_folder(gate.passed_on(caller)), temporary)
            # Only the step that reads the settings: a gate that went on would start the tool.
            with contextlib.redirect_stdout(io.StringIO()):
                with self.assertRaises(gate.Refused) as refused:
                    gate.Gate("mutants", root=root, offline=True, caller=caller).use_stable()
            self.assertIn("NOT RUN: Cargo reads %s" % (temporary / ".cargo" / "config.toml"), str(refused.exception))
            # A gate that builds in the repository does not read them, and neither does Cargo.
            status, said = call("fmt", root, caller=caller)
            self.assertEqual(status, 0, said)

    def test_what_such_a_file_may_set_is_named_and_everything_else_is_found(self):
        with tempfile.TemporaryDirectory() as folder:
            path = pathlib.Path(folder) / "config.toml"

            def sets(text):
                path.write_text(text, encoding="utf-8")
                return gate.set_from_outside(path)

            self.assertEqual(sets(""), [])
            # How Cargo reaches the network, and what changes no result.
            self.assertEqual(sets("[net]\nretry = 3\ngit-fetch-with-cli = true\n[http]\ntimeout = 10\n"
                                  "[registries.crates-io]\nprotocol = 'sparse'\n[registry]\ndefault = 'x'\n"
                                  "[build]\njobs = 2\n"), [])
            # What a gate sets itself does not arrive, so it may stand there.
            self.assertEqual(sets("[build]\nrustflags = ['-A', 'dead_code']\nrustdocflags = []\n"
                                  "rustc-wrapper = 'sccache'\nrustc-workspace-wrapper = 'x'\n"
                                  "target-dir = '/elsewhere'\nbuild-dir = '/elsewhere'\n"
                                  "[net]\noffline = true\n"
                                  "[term]\nquiet = true\nverbose = false\ncolor = 'always'\nhyperlinks = true\n"
                                  "unicode = true\nprogress = { when = 'always', width = 80 }\n"), [])
            # A setting of those tables that no list names.
            for text, name in (("[term]\nquiet = true\nnew = 1\n", "`term.new`"),
                               ("[net]\nssh = { known-hosts = ['x'] }\n", "`net.ssh`"),
                               ("term = 1\n", "`term`"),
                               ("net = 'x'\n", "`net`")):
                self.assertEqual(sets(text), [name], text)
            for text, name in (("[target.x86_64-unknown-linux-gnu]\nrunner = 'true'\n", "`target`"),
                               ("[target.'cfg(all())']\nrustflags = ['--cfg', 'x']\n", "`target`"),
                               ("[profile.dev]\nopt-level = 1\n", "`profile`"),
                               ("[env]\nPROPTEST_CASES = '1'\n", "`env`"),
                               ("[patch.crates-io]\nlibm = { path = '/elsewhere' }\n", "`patch`"),
                               ("[alias]\ndeny = 'version'\n", "`alias`"),
                               ("[source.crates-io]\nreplace-with = 'mine'\n", "`source`"),
                               ("[unstable]\nbuild-std = ['core']\n", "`unstable`"),
                               ("[build]\ntarget = 'thumbv7em-none-eabihf'\n", "`build.target`"),
                               ("[build]\nincremental = true\njobs = 2\n", "`build.incremental`"),
                               ("[build]\nrustc = '/elsewhere/rustc'\n", "`build.rustc`"),
                               ("build = 1\n", "`build`"),
                               ("paths = ['/elsewhere']\n", "`paths`")):
                self.assertEqual(sets(text), [name], text)
            self.assertEqual(sets("[env]\nA = '1'\n[build]\nrustdoc = 'x'\ndep-info-basedir = 'y'\n"),
                             ["`env`", "`build.rustdoc`", "`build.dep-info-basedir`"])
            # What cannot be read sets what nobody knows.
            self.assertIn("cannot be read", sets("[build\n")[0])
            path.write_bytes(b"[net]\nretry = \xff\n")
            self.assertIn("cannot be read", gate.set_from_outside(path)[0])
            self.assertIn("cannot be read", gate.set_from_outside(pathlib.Path(folder) / "none.toml")[0])

    def test_every_setting_that_such_a_file_may_hold_because_a_gate_sets_it_is_set_by_every_gate(self):
        # On a developer's machine and with `--ci`, with the network and without it.
        for jobs in (None, 4):
            for offline in (False, True):
                env = gate.environment({}, "1.100.1", jobs=jobs, offline=offline, root=pathlib.Path("/repository"))
                for table, settings in gate.OUTSIDE_SET_HERE.items():
                    for setting, variables in settings.items():
                        self.assertTrue(variables, setting)
                        for variable in variables:
                            self.assertIn(variable, env, "%s.%s with jobs=%s" % (table, setting, jobs))
        # The name of a variable is that of its setting, but for the four that are older than that rule.
        older = {"rustflags": "RUSTFLAGS", "rustdocflags": "RUSTDOCFLAGS", "rustc-wrapper": "RUSTC_WRAPPER",
                 "rustc-workspace-wrapper": "RUSTC_WORKSPACE_WRAPPER", "target-dir": "CARGO_TARGET_DIR"}
        for table, settings in gate.OUTSIDE_SET_HERE.items():
            for setting, variables in settings.items():
                expected = older.get(setting) or "CARGO_%s_%s" % (table.upper(), setting.upper().replace("-", "_"))
                self.assertTrue(variables[0] == expected or variables[0].startswith(expected + "_"),
                                (setting, variables))

    def test_no_list_names_a_setting_twice(self):
        for table in set(gate.OUTSIDE_KEYS) | set(gate.OUTSIDE_SET_HERE):
            self.assertNotIn(table, gate.OUTSIDE_TABLES)
            self.assertEqual(set(gate.OUTSIDE_KEYS.get(table, ())) & set(gate.OUTSIDE_SET_HERE.get(table, {})),
                             set())

    def test_a_setting_of_what_cargo_prints_does_not_take_the_lines_of_the_tests_away(self):
        # With `quiet` from such a file the test programs print no line for a test, and the
        # fresh pass could not be told from one that did not run.
        with tempfile.TemporaryDirectory() as folder:
            root = workspace(pathlib.Path(folder) / "copy")
            put(root, "joint-tests/src/lib.rs", MARKER)
            fixtures.commit(root, "the marker of the fresh pass")
            home = pathlib.Path(folder).resolve() / "cargo-home"
            put(pathlib.Path(folder), "cargo-home/config.toml", "[term]\nquiet = true\ncolor = 'always'\n")
            caller = dict(os.environ, CARGO_HOME=str(home))
            status, said = call("test", root, caller=caller, fresh=True)
        self.assertEqual(status, 0, said)
        self.assertIn("| fresh seeds", said.splitlines()[-1])


class SettingsOfTheFormatterAndTheLinter(unittest.TestCase):
    """rustfmt and Clippy read the settings of the repository, and no file that a machine adds."""

    TABS = "//! A fixture.\n\n/// One.\n#[must_use]\npub fn one() -> u32 {\n\t1\n}\n"
    BLANKS = TABS.replace("\t", "    ")

    def test_settings_above_the_repository_or_hidden_in_it_change_nothing(self):
        with tempfile.TemporaryDirectory() as folder:
            root = workspace(pathlib.Path(folder) / "above" / "copy")
            put(root, "crates/gefe-ga/src/lib.rs", self.BLANKS)
            status, said = call("fmt", root)
            self.assertEqual(status, 0, said)
            # Each of these asks for tabs, with which the source above would be refused.
            put(pathlib.Path(folder) / "above", "rustfmt.toml", "hard_tabs = true\n")
            status, said = call("fmt", root)
            self.assertEqual(status, 0, said)
            put(root, ".rustfmt.toml", "hard_tabs = true\n")
            put(root, "crates/gefe-ga/rustfmt.toml", "hard_tabs = true\n")
            put(root, ".git/info/exclude", ".rustfmt.toml\nrustfmt.toml\n")
            status, said = call("fmt", root)
            self.assertEqual(status, 0, said)
            # And a source with tabs is refused, which those files would let pass.
            put(root, "crates/gefe-ga/src/lib.rs", self.TABS)
            status, said = call("fmt", root)
            self.assertEqual(status, 1, said)

    def test_the_gate_names_the_file_of_the_repository_to_the_formatter(self):
        with tempfile.TemporaryDirectory() as folder:
            root = workspace(folder)
            one = Recorded("fmt", root)
            with contextlib.redirect_stdout(io.StringIO()):
                one.fmt()
            self.assertEqual(one.commands, [["cargo", "fmt", "--all", "--check", "--", "--config-path",
                                             str(root / "rustfmt.toml")]])
            # Without the file the gate fails, and does not fall back on whatever rustfmt finds.
            (root / "rustfmt.toml").unlink()
            status, said = call("fmt", root)
            self.assertEqual(status, 1, said)

    def test_the_file_of_the_repository_sets_nothing(self):
        text = (HERE.parent / gate.FORMAT_SETTINGS).read_text(encoding="utf-8")
        self.assertEqual([line for line in text.splitlines() if line.strip() and not line.startswith("#")], [])

    def test_a_file_that_the_linter_reads_before_the_lists_is_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            root = workspace(folder)
            put(root, ".clippy.toml", "")
            # Hidden from a status, and read by Clippy all the same.
            put(root, ".git/info/exclude", ".clippy.toml\n")
            self.assertEqual(fixtures.git(root, *STATUS).strip(), "")
            status, said = call("lint", root)
            self.assertEqual(status, 2, said)
            self.assertIn("NOT RUN: the repository holds `.clippy.toml`", said)
            self.assertNotIn("$ cargo clippy", said)

    @unittest.skipUnless(os.name == "posix", "a link is made without a right of its own")
    def test_such_a_file_that_is_a_link_to_nothing_is_refused_too(self):
        with tempfile.TemporaryDirectory() as folder:
            root = workspace(folder)
            (root / ".clippy.toml").symlink_to(root / "not-there-yet.toml")
            put(root, ".git/info/exclude", ".clippy.toml\n")
            status, said = call("lint", root)
            self.assertEqual(status, 2, said)
            self.assertIn("NOT RUN: the repository holds `.clippy.toml`", said)

    def test_a_gate_says_that_such_a_file_was_read_and_keeps_its_path_out_of_the_last_line(self):
        with tempfile.TemporaryDirectory() as folder:
            root = workspace(folder)
            home = pathlib.Path(folder).resolve() / "cargo-home"
            put(pathlib.Path(folder), "cargo-home/config.toml", "[net]\nretry = 3\n[build]\njobs = 2\n")
            caller = dict(os.environ, CARGO_HOME=str(home))
            said = io.StringIO()
            with contextlib.redirect_stdout(said):
                status = gate.Gate("fmt", root=root, offline=True, caller=caller).call()
        lines = said.getvalue().splitlines()
        self.assertEqual(status, 0, said.getvalue())
        self.assertTrue(any("Cargo also reads %s" % (home / "config.toml") in line for line in lines), lines)
        self.assertIn("| Cargo also reads 1 configuration file from outside the repository", lines[-1])
        self.assertNotIn(str(home), lines[-1])


# What a test program writes for one test that it ran alone, and that passed.
def listing(names):
    """What a test program writes when it is asked for its tests."""
    return "".join("%s: test\n" % name for name in names) + "\n%d test%s, 0 benchmarks\n" % (
        len(names), "" if len(names) == 1 else "s")


# What the call of the examples of the documentation writes for the four crates.
EXAMPLES = "".join("   Doc-tests %s\n\nrunning 3 tests\n\ntest result: ok. 3 passed; 0 failed; 0 ignored\n\n"
                   % name.replace("-", "_") for name in gate.CORE_CRATES)

PASSED_ALONE = ("\nrunning 1 test\ntest %s ... ok\n\n"
                "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 7 filtered out; finished in 0.10s\n")


# The line of a stress run, as the program of `joint-tests` writes it.
STRESS_LINE = "stress %s: the ceiling 7, 3 generations completed, 21 evaluations, genotype length 10, objectives 1\n"


class Recorded(gate.Gate):
    """A gate that runs nothing, and keeps the commands that it would run."""

    def __init__(self, name, root):
        super().__init__(name, root=root, offline=False, caller={})
        self.commands = []
        self.env = {}
        self.compiler = "rustc 0.0.0 (recorded)"

    def use(self, toolchain, accept, wanted):
        pass

    def use_minimum(self):
        pass

    def use_latest(self):
        pass

    def tool(self, name, command, version_of):
        pass

    def run(self, command, **options):
        self.commands.append([str(part) for part in command])
        if "--list" in command:
            # One test, which is not ignored.
            return child.Outcome(0, 0.0, 1, listing([] if "--ignored" in command else ["a_test"]), False)
        if "--exact" in command:
            return child.Outcome(0, 0.0, 1, PASSED_ALONE % "a_test", False)
        if "--doc" in command:
            return child.Outcome(0, 0.0, 1, EXAMPLES, False)
        if command[0] == "stress" and len(command) == 2:
            # A stress run, and not the benchmarks, whose programs this gate gets by the same name.
            return child.Outcome(0, 0.0, 1, STRESS_LINE % command[1], False)
        return child.Outcome(0, 0.0, 1, "Found 3 mutants to test\ntest result: ok. 0 passed\n", False)

    def guarded(self, command, *, timing, limit=None):
        return self.run(command), None

    def mutant_names(self, command, configured):
        # As many as `run` says that the tool found, and the same with the configuration and without.
        self.commands.append([str(part) for part in command] + ["--list", "--json"])
        return ["a mutant", "another", "a third"]

    def mutated_files(self, command):
        self.commands.append([str(part) for part in command] + ["--list-files", "--json", "--no-config"])
        return []

    def packages(self):
        return {name: (pathlib.PurePosixPath("crates") / name, set()) for name in gate.CHECKED_CRATES}

    def quietly(self, command, env, *, started=None):
        return self.run(command)

    def test_programs(self, package):
        return [["--lib"]]

    def generated_pages(self):
        pass

    def programs(self, package, selection, missing):
        self.run(["cargo", "build", "--locked", "--release", "-p", package, *selection])
        return {"stress": "stress"}


class EveryCallOfCargo(unittest.TestCase):
    """The lock file decides: a gate does not resolve the dependencies anew."""

    # `cargo fmt` reads no lock file, and has no such option.
    WITHOUT = ("fmt",)

    def test_every_call_that_reads_the_lock_file_takes_it_as_it_is(self):
        seen = 0
        with tempfile.TemporaryDirectory() as folder:
            root = workspace(folder)
            (root / "docs" / "tools").mkdir(parents=True)
            for folder_of_tests in ("docs/tools", "tools", "tools/checks"):
                put(root, folder_of_tests + "/test_nothing.py", "")
            for name in gate.GATES:
                if name == "prepush":
                    continue
                one = Recorded(name, root)
                # A recorded gate starts no program, so what is installed on the machine decides nothing.
                with contextlib.redirect_stdout(io.StringIO()), \
                        mock.patch.object(gate.subprocess, "run", side_effect=AssertionError("a program was started")), \
                        mock.patch.object(gate.subprocess, "Popen", side_effect=AssertionError("a program was started")):
                    getattr(one, name)()
                for command in one.commands:
                    if command[0] != "cargo" or command[1] in self.WITHOUT:
                        continue
                    seen += 1
                    locked = "--locked" in command or "--cargo-arg=--locked" in command
                    self.assertTrue(locked, "gate %s: %s" % (name, " ".join(command)))
        self.assertGreaterEqual(seen, 14)

    def test_every_call_of_the_interpreter_gate_is_counted_among_them(self):
        # The list of a test program, the list of its ignored tests, and one call for each test.
        with tempfile.TemporaryDirectory() as folder:
            one = Recorded("miri", workspace(folder))
            with contextlib.redirect_stdout(io.StringIO()):
                one.miri()
        kinds = {"--list": 0, "--exact": 0, "--doc": 0}
        for command in one.commands:
            self.assertEqual(command[:4], ["cargo", "miri", "test", "--locked"], command)
            for kind in kinds:
                kinds[kind] += kind in command
        # Two targets; six packages with one test program each; two lists for each program. The one test
        # of each of the five crates is run, and that of the helper package is no pinned run.
        self.assertEqual(kinds, {"--list": 24, "--exact": 10, "--doc": 2})

    def test_every_question_about_the_workspace_takes_the_lock_file_as_it_is(self):
        # The scripts ask Cargo about the workspace in three places. A question without the
        # dependencies reads no lock file today, and carries the option all the same, so
        # that a later change of the question cannot forget it.
        asked = []
        for path in sorted(HERE.glob("*.py")) + sorted((HERE / "checks").glob("*.py")):
            if path.name.startswith("test_"):
                continue
            for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
                if '"metadata"' in line:
                    asked.append("%s:%d" % (path.name, number))
                    self.assertIn('"--locked"', line, "%s:%d" % (path.name, number))
        self.assertGreaterEqual(len(asked), 3, asked)


class SmallDecisions(unittest.TestCase):
    """What a gate decides from text that it was given."""

    def test_the_commits_of_a_push_are_the_second_field_of_each_line(self):
        zeros = "0" * 40
        lines = ["refs/heads/main %s refs/heads/main %s\n" % ("a" * 40, "b" * 40),
                 "\n",
                 "refs/tags/0.1.0 %s refs/tags/0.1.0 %s\n" % ("c" * 40, zeros)]
        self.assertEqual(gate.pushed_commits(lines), ["a" * 40, "c" * 40])

    def test_a_reference_that_is_deleted_sends_no_commit(self):
        zeros = "0" * 40
        self.assertEqual(gate.pushed_commits(["(delete) %s refs/heads/old %s\n" % (zeros, "b" * 40)]), [])

    def test_a_line_of_another_form_fails_the_hook(self):
        with self.assertRaises(gate.Failed):
            gate.pushed_commits(["refs/heads/main %s refs/heads/main\n" % ("a" * 40)])

    def test_fewer_pinned_runs_than_pinned_files_fail_the_interpreter_gate(self):
        self.assertEqual(gate.pinned_runs(0, 0, 0, "a-target"), 0)
        self.assertEqual(gate.pinned_runs(4, 0, 4, "a-target"), 4)
        self.assertEqual(gate.pinned_runs(5, 0, 4, "a-target"), 5)
        self.assertEqual(gate.pinned_runs(2, 0, 0, "a-target"), 2)
        for ran in (0, 1, 3):
            with self.assertRaises(gate.Failed) as raised:
                gate.pinned_runs(ran, 0, 4, "a-target")
            self.assertEqual(str(raised.exception), "joint-tests/pinned holds 4 pinned files, and %d tests of "
                             "`pinned::` passed under the interpreter for a-target" % ran)

    def test_a_pinned_run_that_is_ignored_under_the_interpreter_fails_its_gate(self):
        # Also where as many passed as there are files, and where there is no file.
        for ran, ignored, files in ((4, 1, 4), (8, 2, 4), (0, 1, 0), (0, 3, 3)):
            with self.assertRaises(gate.Failed) as raised:
                gate.pinned_runs(ran, ignored, files, "a-target")
            self.assertTrue(str(raised.exception).startswith(
                "%d pinned runs are ignored under the interpreter for a-target, which are tests of `pinned::`"
                % ignored), raised.exception)

    def test_a_stress_run_counts_where_it_wrote_its_one_line(self):
        line = STRESS_LINE % "population"
        self.assertEqual(gate.STRESS_GENERATIONS, 3)
        self.assertTrue(gate.stress_line(line, "population"))
        # Other lines beside it, and the line ends of Windows.
        self.assertTrue(gate.stress_line("warming up\n%sdone\n" % line, "population"))
        self.assertTrue(gate.stress_line(line.replace("\n", "\r\n"), "population"))
        self.assertTrue(gate.stress_line(STRESS_LINE % "genotype-length", "genotype-length"))
        # A line that begins with the word and not with the word and a blank is no second line.
        self.assertTrue(gate.stress_line(line + "stressful, and done\n", "population"))
        for other in ("", None, "\n", "nothing of the kind\n",
                      # The line of another ceiling, a line twice, and a second line that begins like one.
                      STRESS_LINE % "offspring", line + line, line + "stress population: failed\n",
                      line + STRESS_LINE % "offspring",
                      # Other generations than the three, and a line that is cut short or goes on.
                      line.replace("3 generations", "2 generations"), line.replace("3 generations", "30 generations"),
                      line.replace("3 generations", "13 generations"), line.replace(", objectives 1", ""),
                      line.replace("objectives 1\n", "objectives 1, and more\n"), line.replace("ceiling 7", "ceiling"),
                      line.replace("ceiling 7", "ceiling -7"), "  " + line, line.replace("stress ", "Stress "),
                      line.replace("population:", "population"), line.replace("21 evaluations", "no evaluations"),
                      # A blank at the end, a number that is none, digits of another script, and a sign
                      # that parts lines for some readers and not for the program.
                      line.replace("\n", " \n"), line.replace("\n", "\t\n"), line.replace("ceiling 7", "ceiling "),
                      line.replace("ceiling 7", "ceiling \u0667"), line.replace("3 generations", "\u0663 generations"),
                      line.replace("21 evaluations", "\u0662\u0661 evaluations"), line.replace("length 10", "length \u0661\u0660"),
                      line.replace("objectives 1", "objectives \u0661"), line.replace("objectives 1", "objectives "),
                      line.replace("length 10", "length "), line.replace("21 evaluations", " evaluations"),
                      line.replace("\n", "\x0cmore\n"), line.replace("\n", "\u2028more\n"),
                      line.replace("\n", "\rmore\n")):
            self.assertFalse(gate.stress_line(other, "population"), other)
        # A name is taken as it is, and not as a pattern.
        self.assertFalse(gate.stress_line(STRESS_LINE % "genotype-length", "genotype.length"))
        self.assertFalse(gate.stress_line(STRESS_LINE % "genotypeXlength", "genotype.length"))

    def test_the_list_of_the_mutants_is_read_as_the_names_of_its_entries(self):
        def text(*names):
            return json.dumps([{"name": name, "package": "p", "genre": "FnValue"} for name in names])
        self.assertEqual(gate.listed_mutants(text("b", "a: replace < with \u2028\n")),
                         ["b", "a: replace < with \u2028\n"])
        self.assertEqual(gate.listed_mutants("[]"), [])
        for other, expected in (("", "is not read"), ("a\nb\n", "is not read"), ('{"name": "a"}', "is no list"),
                                ('["a", "b"]', "is no list"), ('[{"name": "a"}, {"file": "b"}]', "is no list"),
                                ('[{"name": 1}]', "is no list"), ("null", "is no list"),
                                (text("a", "b", "a"), "names a mutant twice: a")):
            with self.assertRaises(gate.Failed) as raised:
                gate.listed_mutants(other)
            self.assertIn(expected, str(raised.exception), other)

    def test_the_number_that_the_configuration_states_is_read_from_its_one_line(self):
        with tempfile.TemporaryDirectory() as folder:
            root = pathlib.Path(folder)
            self.assertIsNone(gate.stated_left_out(root))
            file = root / ".cargo" / "mutants.toml"
            file.parent.mkdir()
            for text, expected in (("# Mutants left out: 69\n", 69), ("# Mutants left out: 0\nexclude_re = []\n", 0),
                                   ("# a reason\r\n# Mutants left out: 7\r\nexclude_re = [\r\n]\r\n", 7),
                                   ("exclude_re = [\n    '# Mutants left out: 3',\n]\n# Mutants left out: 12", 12)):
                file.write_bytes(text.encode("utf-8"))
                self.assertEqual(gate.stated_left_out(root), expected, text)
            for text, expected in (("", "states nowhere"), ("exclude_re = []\n", "states nowhere"),
                                   ("# Mutants left out: 69 \n", "states nowhere"),
                                   (" # Mutants left out: 69\n", "states nowhere"),
                                   ("#Mutants left out: 69\n", "states nowhere"),
                                   ("# Mutants left out: -1\n", "states nowhere"),
                                   ("# Mutants left out: many\n", "states nowhere"),
                                   ("# mutants left out: 69\n", "states nowhere"),
                                   ("# Mutants left out: \u0666\u0669\n", "states nowhere"),
                                   # A line ends with a line feed, and with nothing else that a reader may
                                   # take for the end of one.
                                   ("# a reason\u2028# Mutants left out: 5\n", "states nowhere"),
                                   ("# a reason\x0c# Mutants left out: 5\n", "states nowhere"),
                                   ("# a reason\r# Mutants left out: 5\r", "states nowhere"),
                                   ("# Mutants left out: 69\n# Mutants left out: 69\n", "states in 2 lines")):
                file.write_bytes(text.encode("utf-8"))
                with self.assertRaises(gate.Failed) as raised:
                    gate.stated_left_out(root)
                self.assertIn(".cargo/mutants.toml %s how many mutants its patterns leave out" % expected,
                              str(raised.exception), text)
            file.write_bytes(b"# Mutants left out: 1\n# \xff\n")
            with self.assertRaises(gate.Failed) as raised:
                gate.stated_left_out(root)
            self.assertIn(".cargo/mutants.toml is not read", str(raised.exception))
            # A file that is there and cannot be read is not a file that is not there.
            file.unlink()
            file.mkdir()
            with self.assertRaises(gate.Failed) as raised:
                gate.stated_left_out(root)
            self.assertIn(".cargo/mutants.toml is not read", str(raised.exception))
            file.rmdir()
            file.write_bytes(b"# Mutants left out: 1\n")
            with mock.patch.object(gate.pathlib.Path, "read_bytes", side_effect=PermissionError("refused")), \
                    self.assertRaises(gate.Failed) as raised:
                gate.stated_left_out(root)
            self.assertIn(".cargo/mutants.toml is not read: refused", str(raised.exception))

    def test_the_places_of_the_word_are_named_by_file_and_line(self):
        with tempfile.TemporaryDirectory() as folder:
            root = pathlib.Path(folder)
            put(root, "crates/one/src/lib.rs", "fn a() {}\n#[mutants::skip]\nfn b() {}\n\n#[cfg_attr(any(), mutants::skip)]\n")
            put(root, "crates/one/src/b/c.rs", "// A sentence on mutants is refused too.\n")
            put(root, "crates/two/src/lib.rs", "#[mutants\n::skip]\n")
            put(root, "crates/one/src/clean.rs", "fn mutant() {}\nfn skip() {}\nfn mutants_of() {}\nfn the_mutants() {}\n")
            self.assertEqual(gate.marked_to_skip(root, ["crates/one/src/lib.rs", "crates/one/src/clean.rs",
                                                        "crates/one/src/b/c.rs"]),
                             ["crates/one/src/lib.rs:2", "crates/one/src/lib.rs:5", "crates/one/src/b/c.rs:1"])
            self.assertEqual(gate.marked_to_skip(root, ["crates/one/src/../../two/src/lib.rs"]),
                             ["crates/one/src/../../two/src/lib.rs:1"])
            self.assertEqual(gate.marked_to_skip(root, ["crates/one/src/clean.rs"]), [])
            self.assertEqual(gate.marked_to_skip(root, []), [])
            # A source that is not read is no source without the word.
            (root / "crates/one/src/bad.rs").write_bytes(b"fn a() {}\n// \xff\n")
            for name in ("crates/one/src/bad.rs", "crates/one/src/gone.rs", "crates/one/src"):
                with self.assertRaises(gate.Failed) as raised:
                    gate.marked_to_skip(root, ["crates/one/src/clean.rs", name])
                self.assertIn("%s, a source that cargo-mutants names, is not read" % name, str(raised.exception))

    def test_the_sources_of_the_tool_are_read_from_its_list(self):
        listed = json.dumps([{"package": "a", "path": "crates/a/src/lib.rs"},
                             {"package": "a", "path": "crates/a/src/../../shared/x.rs"},
                             {"package": "b", "path": "crates/b/src/other.inc"},
                             {"package": "b", "path": "crates/a/src/lib.rs"}])
        self.assertEqual(gate.listed_files(listed),
                         ["crates/a/src/lib.rs", "crates/a/src/../../shared/x.rs", "crates/b/src/other.inc"])
        for text, expected in (("", "is not read"), ("no list", "is not read"),
                               ("{}", "is not a list of entries with a path"),
                               ('["crates/a/src/lib.rs"]', "is not a list of entries with a path"),
                               ('[{"package": "a"}]', "is not a list of entries with a path"),
                               ('[{"path": 3}]', "is not a list of entries with a path"),
                               ('[{"path": ""}]', "is not a list of entries with a path"),
                               ('[{"path": "a.rs"}, 3]', "is not a list of entries with a path"),
                               # A tool that names no source would have every source pass.
                               ("[]", "names no source that it mutates")):
            with self.assertRaises(gate.Failed) as raised:
                gate.listed_files(text)
            self.assertIn(expected, str(raised.exception), text)

    def test_no_source_of_the_crates_of_this_repository_holds_the_word(self):
        # The gate reads the sources that the tool names. Without the tool: every Rust source of the crates
        # that it mutates.
        files = sorted(path.relative_to(gate.ROOT).as_posix() for name in gate.CHECKED_CRATES
                       for path in (gate.ROOT / "crates" / name).rglob("*.rs"))
        self.assertGreater(len(files), 20)
        self.assertEqual(gate.marked_to_skip(gate.ROOT, files), [])

    def test_the_configuration_of_this_repository_states_its_number(self):
        # Whether it is the right number is held by the gate `mutants`, which needs the tool.
        self.assertGreaterEqual(gate.stated_left_out(gate.ROOT), 0)
        self.assertEqual(gate.MUTANTS_SETTINGS.as_posix(), ".cargo/mutants.toml")

    def test_the_number_of_mutants_is_read_from_what_the_tool_says(self):
        self.assertEqual(gate.mutants_found("Found 233 mutants to test\nok\n"), 233)
        self.assertEqual(gate.mutants_found("Found 1 mutant to test\n"), 1)
        self.assertEqual(gate.mutants_found("Found 0 mutants to test\n"), 0)
        self.assertIsNone(gate.mutants_found("error: no such package\n"))

    def test_the_marker_of_the_fresh_pass_has_to_run_alone_and_pass(self):
        ran = "running 1 test\ntest fresh_pass::the_fresh_pass_ran ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored\n"
        self.assertTrue(gate.fresh_marker_ran(ran))
        self.assertFalse(gate.fresh_marker_ran("running 0 tests\n\ntest result: ok. 0 passed; 0 failed\n"))
        self.assertFalse(gate.fresh_marker_ran(ran.replace("... ok", "... FAILED").replace("ok. 1 passed; 0", "FAILED. 0 passed; 1")))

    def test_the_last_line_of_mutation_testing_says_how_many_mutants_were_found(self):
        with tempfile.TemporaryDirectory() as folder:
            one = Recorded("mutants", workspace(folder))
            said = io.StringIO()
            with contextlib.redirect_stdout(said):
                status = one.call()
        self.assertEqual(status, 0, said.getvalue())
        self.assertIn("mutants found: 3", said.getvalue().strip().splitlines()[-1])
        self.assertIn("left out by the configuration: 0", said.getvalue().strip().splitlines()[-1])


class Mutated(Recorded):
    """The gate `mutants` with runs of the tool that are written down.

    A run is its status, the seconds for which the guard paused it, and its mutants by their
    outcome. The lists are written where the tool would write them.
    """

    def __init__(self, root, runs, ci=False):
        super().__init__("mutants", root)
        self.ci = ci
        self.runs = list(runs)
        self.timings = []
        self.found = None     # what the tool says that it found, where that is not what its lists name
        self.lists = True     # whether the tool writes its lists
        self.limit = "31"     # the time limit that the tool says it set, or None where it says none
        self.listed = None    # the names of its list with the configuration, where not those of the first run
        self.without = None   # the names of its list without the configuration, where not the same ones
        self.asked = []       # the calls for a list: (the command, whether with the configuration)
        self.envs = []        # the environment of each run of the tool
        self.leaves = False   # whether a run leaves a build behind, as the tool does
        self.builds = []      # what each run of the tool found in the folder of its builds
        self.free = []        # whether the lock of the gate was to be had, at each list and each run
        self.files = None     # the sources that the tool names, where not every source of the crates
        self.asked_files = [] # the calls for the sources: the command

    def mutated_files(self, command):
        self.free.append(self.lock_is_free())
        self.asked_files.append([str(part) for part in command])
        if self.files is not None:
            return list(self.files)
        return sorted(path.relative_to(self.root).as_posix() for path in (self.root / "crates").rglob("*.rs"))

    def lock_is_free(self):
        other = gate.heavy.Lock(self.root / "target" / "mutants.lock")
        free = other.take()
        other.give_back()
        return free

    def mutant_names(self, command, configured):
        self.free.append(self.lock_is_free())
        self.asked.append(([str(part) for part in command], configured))
        if self.listed is not None:
            names = list(self.listed)
        elif isinstance(self.found, int):
            names = ["mutant %d of the list" % number for number in range(self.found)]
        else:
            names = [name for kind in gate.MUTANT_LISTS for name in self.runs[0][2].get(kind, [])]
        return names if configured or self.without is None else list(self.without)

    def guarded(self, command, *, timing, limit=None):
        command = [str(part) for part in command]
        self.commands.append(command)
        self.timings.append(timing)
        self.envs.append(dict(self.env))
        self.free.append(self.lock_is_free())
        build = self.root / "target" / "mutants-build"
        self.builds.append(sorted(path.relative_to(build).as_posix() for path in build.rglob("*"))
                           if build.exists() else None)
        if self.leaves:
            put(self.root, "target/mutants-build/debug/the-build-of-the-last-mutant-of-run-%d" % len(self.commands),
                "a build\n")
        status, paused, lists = self.runs.pop(0)
        folder = self.root / command[command.index("--output") + 1]
        if not folder.is_dir():
            # The tool makes the folder of its record, and not the folder that this one is in.
            raise AssertionError("%s does not exist" % folder)
        if self.lists:
            (folder / "mutants.out").mkdir()
            for kind in gate.MUTANT_LISTS:
                # In bytes, with a line feed at the end of a name, as the gate reads them. Written as
                # text, the lists would get the line ends of the system that the self-tests run on.
                (folder / "mutants.out" / ("%s.txt" % kind)).write_bytes(
                    "".join("%s\n" % name for name in lists.get(kind, [])).encode("utf-8"))
        found = sum(len(names) for names in lists.values()) if self.found is None else self.found
        said = "" if found == "not said" else "Found %d mutants to test\n" % found
        limit = self.limit.pop(0) if isinstance(self.limit, list) else self.limit
        if limit is not None:
            said += "ok       Unmutated baseline in 0s build + 6s test\n INFO Auto-set test timeout to %ss\n" % limit
        report = None
        if not self.ci:
            report = gate.heavy.Report()
            report.paused = paused
        return child.Outcome(status, 0.0, 1, said, False), report


class AMutantOutOfTimeInAPause(unittest.TestCase):
    """The guard holds a hot run still, and the clock of the tool goes on: a mutant that the tool
    names as out of time in such a run is judged again, and no other."""

    A = "crates/gefe-core/src/rng.rs:5:11: replace += with *= in Rng::below"
    B = "crates/gefe-ga/src/real.rs:7:9: replace RealSpace::draw -> f64 with 0.0"
    C = "crates/gefe-math/src/sum.rs:3:5: replace sum -> f64 with 1.0"
    # The tool at the version of `tools/versions` selects such a mutant whatever names it is given.
    FIELD = "crates/gefe-engine/src/limits.rs:99:18: delete field evaluations from struct Limits expression in Limits::evaluations"
    OUT = gate.MUTANTS_OUT_OF_TIME
    MISSED = gate.MUTANTS_MISSED

    def run_it(self, runs, ci=False, found=None, lists=True, limit="31", before=None):
        with tempfile.TemporaryDirectory() as folder:
            one = Mutated(workspace(folder), runs, ci=ci)
            (one.root / "target").mkdir()
            one.found, one.lists, one.limit = found, lists, limit
            if before:
                before(one)
            said = io.StringIO()
            with contextlib.redirect_stdout(said):
                status = one.call()
            self.assertEqual(one.timings, [False] * len(one.commands))
            one.records = sorted(path.relative_to(one.root).as_posix() for path in (one.root / "target").rglob("*")
                                 if path.is_dir())
            return status, said.getvalue(), one

    def test_a_run_that_the_guard_did_not_pause_is_taken_as_the_tool_gives_it(self):
        for status in (self.MISSED, self.OUT):
            ended, said, one = self.run_it([(status, 0.0, {"caught": [self.C], "timeout": [self.A]})])
            self.assertEqual(ended, 1, said)
            self.assertIn("gate mutants: cargo-mutants ended with status %d\n" % status, said)
            self.assertEqual(len(one.commands), 1)
        ended, said, one = self.run_it([(0, 0.0, {"caught": [self.A]})])
        self.assertEqual(ended, 0, said)
        self.assertNotIn("judged again", said)

    def test_a_run_that_passed_is_not_looked_at_again_though_the_guard_paused_it(self):
        ended, said, one = self.run_it([(0, 45.0, {"caught": [self.A]})], lists=False)
        self.assertEqual(ended, 0, said)
        self.assertEqual(len(one.commands), 1)

    def test_a_machine_without_the_guard_takes_the_tool_at_its_word(self):
        ended, said, one = self.run_it([(self.OUT, 0.0, {"timeout": [self.A]})], ci=True)
        self.assertEqual(ended, 1, said)
        self.assertIn("cargo-mutants ended with status 3\n", said)
        self.assertEqual(len(one.commands), 1)

    def test_the_mutants_out_of_time_in_a_paused_run_are_judged_again_by_their_exact_names(self):
        ended, said, one = self.run_it([
            (self.OUT, 45.0, {"caught": [self.C], "timeout": [self.A, self.B], "unviable": ["u"]}),
            (0, 0.0, {"caught": [self.A, self.B]})])
        self.assertEqual(ended, 0, said)
        first, second = one.commands
        self.assertEqual(first[-2:], ["--output", "target"])
        self.assertEqual(second[:len(first) - 2], first[:-2])
        self.assertEqual(second[len(first) - 2:],
                         ["--output", "target/mutants-again/1",
                          "--minimum-test-timeout", "31",
                          "--re", r"^crates/gefe\-core/src/rng\.rs:5:11: replace \+= with \*= in Rng::below$",
                          "--re", r"^crates/gefe\-ga/src/real\.rs:7:9: replace RealSpace::draw \-> f64 with 0\.0$"])
        self.assertIn("the guard paused the run. Judged again, in a run of their own:\n  %s\n  %s\n"
                      % (self.A, self.B), said)
        last = said.strip().splitlines()[-1]
        self.assertIn("mutants found: 4", last)
        self.assertIn("out of time in a run that the guard paused, and judged again: 2", last)

    def test_a_run_that_judges_again_has_the_time_limit_of_the_first_run_as_its_least(self):
        runs = [(self.OUT, 45.0, {"timeout": [self.A]}), (self.OUT, 4.0, {"timeout": [self.A]}),
                (0, 0.0, {"caught": [self.A]})]
        # The tool sets a shorter limit in a run of few mutants: the limit of the first run is passed on.
        ended, said, one = self.run_it(runs, limit=["126", "20", "20"])
        self.assertEqual(ended, 0, said)
        self.assertNotIn("--minimum-test-timeout", one.commands[0])
        for command in one.commands[1:]:
            self.assertEqual(command[command.index("--minimum-test-timeout") + 1], "126")
        ended, said, one = self.run_it(runs, limit=None)
        self.assertEqual(ended, 1, said)
        self.assertEqual(len(one.commands), 1)
        self.assertIn("gate mutants: cargo-mutants did not say the time limit that it set, so a run that judges "
                      "again would not have the limit of this one\n", said)
        self.assertEqual(gate.time_limit("Found 2 mutants to test\n INFO Auto-set test timeout to 31s\n"), "31")
        self.assertEqual(gate.time_limit(" INFO Auto-set test timeout to 20.5s\n"), "20.5")
        for other in ("Auto-set test timeout to s\n", "Auto-set test timeout to 31\n", "Auto-set test timeout to 31m\n",
                      "Found 2 mutants to test\n"):
            self.assertIsNone(gate.time_limit(other), other)

    def test_what_the_tool_judges_beside_what_was_asked_for_counts_like_the_rest(self):
        first = (self.OUT, 45.0, {"caught": [self.C, self.FIELD], "timeout": [self.A]})
        ended, said, _ = self.run_it([first, (0, 0.0, {"caught": [self.A, self.FIELD]})])
        self.assertEqual(ended, 0, said)
        ended, said, _ = self.run_it([first, (0, 0.0, {"caught": [self.A], "unviable": [self.FIELD]})])
        self.assertEqual(ended, 0, said)
        ended, said, _ = self.run_it([first, (self.MISSED, 0.0, {"caught": [self.A], "missed": [self.FIELD]})])
        self.assertEqual(ended, 1, said)
        self.assertIn("gate mutants: missed, in a run that judged again: %s\n" % self.FIELD, said)
        ended, said, _ = self.run_it([first, (self.OUT, 0.0, {"caught": [self.A], "timeout": [self.FIELD]})])
        self.assertEqual(ended, 1, said)
        self.assertIn("out of time in a run that the guard did not pause: %s\n" % self.FIELD, said)
        ended, said, one = self.run_it([first, (self.OUT, 2.0, {"caught": [self.A], "timeout": [self.FIELD]}),
                                        (0, 0.0, {"caught": [self.FIELD]})])
        self.assertEqual(ended, 0, said)
        self.assertEqual(one.commands[2][-2:], ["--re", gate.exactly(self.FIELD)])

    def test_one_that_was_built_and_is_not_built_where_it_is_judged_again_fails(self):
        ended, said, _ = self.run_it([(self.OUT, 1.0, {"timeout": [self.A, self.B]}),
                                      (0, 0.0, {"caught": [self.A], "unviable": [self.B]})])
        self.assertEqual(ended, 1, said)
        self.assertIn("gate mutants: not built where it was judged again, though the run before built it, so no "
                      "test judged it: %s\n" % self.B, said)

    def test_only_what_is_still_out_of_time_in_a_paused_run_is_judged_once_more(self):
        ended, said, one = self.run_it([
            (self.OUT, 45.0, {"timeout": [self.A, self.B]}),
            (self.OUT, 3.0, {"caught": [self.A], "timeout": [self.B]}),
            (0, 9.0, {"caught": [self.B]})])
        self.assertEqual(ended, 0, said)
        self.assertEqual([command.count("--re") for command in one.commands], [0, 2, 1])
        self.assertEqual(one.commands[2][-1], gate.exactly(self.B))
        # Each run that judges again has a record of its own, beside the record of the first run.
        self.assertEqual(one.records, ["target/mutants-again", "target/mutants-again/1",
                                       "target/mutants-again/1/mutants.out", "target/mutants-again/2",
                                       "target/mutants-again/2/mutants.out", "target/mutants.out"])

    def test_out_of_time_in_a_run_that_was_not_paused_fails(self):
        ended, said, one = self.run_it([
            (self.OUT, 45.0, {"timeout": [self.A, self.B]}),
            (self.OUT, 0.0, {"caught": [self.A], "timeout": [self.B]})])
        self.assertEqual(ended, 1, said)
        self.assertIn("gate mutants: out of time in a run that the guard did not pause: %s\n" % self.B, said)
        self.assertEqual(len(one.commands), 2)

    def test_after_three_paused_runs_that_judged_again_the_gate_fails_and_says_not_judged(self):
        self.assertEqual(gate.JUDGED_AGAIN, 3)
        paused = (self.OUT, 5.0, {"timeout": [self.A]})
        ended, said, one = self.run_it([paused] * 5)
        self.assertEqual(ended, 1, said)
        self.assertEqual(len(one.commands), 4)
        self.assertEqual([command[command.index("--output") + 1] for command in one.commands],
                         ["target", "target/mutants-again/1", "target/mutants-again/2", "target/mutants-again/3"])
        self.assertIn("gate mutants: not judged: out of time in each of 3 runs that judged again, and the guard "
                      "paused each. Run the gate again when the machine is cooler: %s\n" % self.A, said)

    def test_missed_in_the_first_run_fails_at_once_and_says_what_was_not_judged_again(self):
        ended, said, one = self.run_it([(self.OUT, 45.0, {"missed": [self.C], "timeout": [self.A, self.B]})])
        self.assertEqual(ended, 1, said)
        self.assertEqual(len(one.commands), 1)
        self.assertIn("cargo-mutants ended with status 3. The guard paused the run. Out of time, and not judged "
                      "again because others were missed: 2\n", said)
        # The tool ends with 3 wherever a mutant ran out of time: with 2, nothing is in doubt.
        ended, said, one = self.run_it([(self.MISSED, 45.0, {"missed": [self.C], "timeout": [self.A]})], lists=False)
        self.assertEqual(ended, 1, said)
        self.assertIn("gate mutants: cargo-mutants ended with status 2\n", said)
        self.assertEqual(len(one.commands), 1)

    def test_missed_where_it_is_judged_again_fails(self):
        ended, said, _ = self.run_it([(self.OUT, 45.0, {"timeout": [self.A, self.B]}),
                                      (self.MISSED, 0.0, {"caught": [self.A], "missed": [self.B]})])
        self.assertEqual(ended, 1, said)
        self.assertIn("gate mutants: missed, in a run that judged again: %s\n" % self.B, said)

    def test_a_run_that_left_out_a_mutant_that_was_asked_for_fails(self):
        for judged in ([self.A], [self.A, self.C], [self.A, self.A], [self.A, self.FIELD, self.C]):
            ended, said, _ = self.run_it([(self.OUT, 45.0, {"timeout": [self.A, self.B]}),
                                          (0, 0.0, {"caught": judged})])
            self.assertEqual(ended, 1, said)
            self.assertIn("gate mutants: cargo-mutants was asked to judge again, and did not judge: %s\n" % self.B,
                          said)

    def test_a_status_of_the_tool_that_its_lists_do_not_bear_out_fails(self):
        first = (self.OUT, 45.0, {"timeout": [self.A]})
        for status, lists, expected in (
                (0, {"timeout": [self.A]}, "ended with status 0, and its lists say otherwise"),
                (0, {"missed": [self.A]}, "ended with status 0, and its lists say otherwise"),
                (self.OUT, {"caught": [self.A]}, "ended with status 3, and its lists say otherwise"),
                (self.MISSED, {"caught": [self.A]}, "ended with status 2, and its lists say otherwise"),
                (self.OUT, {"missed": [self.A]}, "ended with status 3, and its lists say otherwise"),
                (self.MISSED, {"timeout": [self.A], "missed": [self.C]}, "ended with status 2, and its lists say otherwise"),
                (4, {"caught": [self.A]}, "cargo-mutants ended with status 4\n"),
                (1, {"caught": [self.A]}, "cargo-mutants ended with status 1\n")):
            ended, said, _ = self.run_it([first, (status, 2.0, lists)])
            self.assertEqual(ended, 1, said)
            self.assertIn(expected, said)
        # In the first run: out of time by its status, and by its lists nothing is.
        ended, said, one = self.run_it([(self.OUT, 45.0, {"caught": [self.A]})])
        self.assertEqual(ended, 1, said)
        self.assertIn("gate mutants: cargo-mutants ended with status 3\n", said)

    def test_another_status_of_the_first_run_fails_as_it_is_though_the_guard_paused(self):
        for status in (1, self.MISSED, 4, 70, -9):
            ended, said, one = self.run_it([(status, 45.0, {"timeout": [self.A]})], lists=False)
            self.assertEqual(ended, 1, said)
            self.assertIn("gate mutants: cargo-mutants ended with status %d\n" % status, said)
            self.assertEqual(len(one.commands), 1)

    def test_a_run_that_does_not_say_how_many_mutants_it_found_or_found_none_shows_nothing(self):
        for status, paused in ((0, 0.0), (0, 45.0)):
            ended, said, _ = self.run_it([(status, paused, {"caught": [self.A]})], found="not said")
            self.assertEqual(ended, 1, said)
            self.assertIn("gate mutants: cargo-mutants did not say how many mutants it found, so the run shows "
                          "nothing\n", said)
            self.assertIn("mutants found: not said", said.strip().splitlines()[-1])
            ended, said, _ = self.run_it([(status, paused, {})])
            self.assertEqual(ended, 1, said)
            self.assertIn("gate mutants: cargo-mutants found no mutant, so the run shows nothing\n", said)
        # The status of the tool comes first, where it does not say the number.
        ended, said, one = self.run_it([(self.OUT, 45.0, {"timeout": [self.A]})], found="not said")
        self.assertEqual(ended, 1, said)
        self.assertIn("gate mutants: cargo-mutants ended with status 3\n", said)
        self.assertEqual(len(one.commands), 1)
        # A run that judges again and does not say the number fails too.
        with mock.patch.object(gate, "mutants_found", side_effect=[1, None]):
            ended, said, _ = self.run_it([(self.OUT, 45.0, {"timeout": [self.A]}), (0, 0.0, {"caught": [self.A]})])
        self.assertEqual(ended, 1, said)
        self.assertIn("name 1 mutants, and the tool did not say how many it found", said)

    def test_the_tool_is_asked_for_the_whole_of_each_crate_and_of_the_library(self):
        _, said, one = self.run_it([(0, 0.0, {"caught": [self.A]})])
        self.assertEqual(one.commands[0], [
            "cargo", "mutants", "--package", "gefe-math", "--package", "gefe-core", "--package", "gefe-engine",
            "--package", "gefe-ga", "--package", "gefe", "--cargo-arg=--locked", "--no-shuffle", "--colors", "never",
            "--output", "target"], said)

    def test_a_crate_that_the_workspace_does_not_have_fails_before_the_tool_runs(self):
        for absent in gate.CHECKED_CRATES:
            def without(one):
                one.packages = lambda: {name: None for name in gate.CHECKED_CRATES if name != absent}
            ended, said, one = self.run_it([(0, 0.0, {"caught": [self.A]})], before=without)
            self.assertEqual(ended, 1, said)
            self.assertEqual(one.commands, [])
            self.assertIn("gate mutants: the workspace has no package %s, so nothing of it is mutated\n" % absent, said)

    def test_the_record_of_an_earlier_call_does_not_stay(self):
        def stale(one):
            put(one.root, "target/mutants-again/3/mutants.out/timeout.txt", "of an earlier call\n")
        ended, said, one = self.run_it([(0, 0.0, {"caught": [self.A]})], before=stale)
        self.assertEqual(ended, 0, said)
        self.assertEqual(one.records, ["target/mutants.out"])
        ended, said, one = self.run_it([(self.OUT, 45.0, {"timeout": [self.A]}), (0, 0.0, {"caught": [self.A]})],
                                       before=stale)
        self.assertEqual(ended, 0, said)
        self.assertEqual(one.records, ["target/mutants-again", "target/mutants-again/1",
                                       "target/mutants-again/1/mutants.out", "target/mutants.out"])

    def test_a_link_or_a_file_in_the_place_of_the_records_fails_before_the_tool_runs(self):
        def a_file(one):
            put(one.root, "target/mutants-again", "a file\n")

        def a_link(one):
            put(one.root, "elsewhere/kept.txt", "kept\n")
            (one.root / "target" / "mutants-again").symlink_to(one.root / "elsewhere", target_is_directory=True)

        def a_link_to_nothing(one):
            (one.root / "target" / "mutants-again").symlink_to(one.root / "nothing")
        for before, expected in ((a_file, "is not removed: "), (a_link, "is a link, and the gate does not follow it"),
                                 (a_link_to_nothing, "is a link, and the gate does not follow it")):
            if before is not a_file and child.WINDOWS:
                continue
            ended, said, one = self.run_it([(0, 0.0, {"caught": [self.A]})], before=before)
            self.assertEqual(ended, 1, said)
            self.assertEqual(one.commands, [])
            self.assertIn("mutants-again %s" % expected, said)
            if before is a_link:
                self.assertEqual((one.root / "elsewhere").name, "elsewhere")
        with tempfile.TemporaryDirectory() as folder:
            one = Mutated(workspace(folder), [(0, 0.0, {"caught": [self.A]})])
            (one.root / "target").mkdir()
            if not child.WINDOWS:
                a_link(one)
                with contextlib.redirect_stdout(io.StringIO()):
                    self.assertEqual(one.call(), 1)
                self.assertEqual((one.root / "elsewhere" / "kept.txt").read_text(encoding="utf-8"), "kept\n")

    def test_lists_that_are_missing_or_name_another_number_than_the_tool_found_fail(self):
        runs = [(self.OUT, 45.0, {"caught": [self.C], "timeout": [self.A]}), (0, 0.0, {"caught": [self.A]})]
        ended, said, one = self.run_it(runs, lists=False)
        self.assertEqual(ended, 1, said)
        self.assertIn("the list caught.txt of cargo-mutants in", said)
        self.assertEqual(len(one.commands), 1)
        ended, said, one = self.run_it(runs, found=3)
        self.assertEqual(ended, 1, said)
        self.assertIn("name 2 mutants, and the tool found 3", said)
        self.assertEqual(len(one.commands), 1)

    def test_the_lists_are_read_as_the_tool_writes_them(self):
        odd = "a.rs:1:2: replace <impl Größe for W<'a>>::größe -> &'a str with \"日本\u2028語\x0c\""
        with tempfile.TemporaryDirectory() as folder:
            folder = pathlib.Path(folder)

            def write(**texts):
                for kind in gate.MUTANT_LISTS:
                    (folder / ("%s.txt" % kind)).write_bytes(texts.get(kind, "").encode("utf-8"))
            write(caught="%s\n%s\n" % (self.A, odd), timeout="%s\n" % self.B)
            self.assertEqual(gate.mutant_lists(folder, 3),
                             {"caught": [self.A, odd], "missed": [], "timeout": [self.B], "unviable": []})
            for found in (2, 4, None):
                with self.assertRaises(gate.Failed):
                    gate.mutant_lists(folder, found)
            # A line is a name, whatever it holds: a line that is empty or blank is one too many.
            write(caught="%s\n\n%s\n" % (self.A, self.C))
            self.assertEqual(gate.mutant_lists(folder, 3)["caught"], [self.A, "", self.C])
            write(caught="%s\n %s \n" % (self.A, self.C))
            self.assertEqual(gate.mutant_lists(folder, 2)["caught"], [self.A, " %s " % self.C])
            write(caught="%s\n%s" % (self.A, self.C))
            self.assertEqual(gate.mutant_lists(folder, 2)["caught"], [self.A, self.C])
            (folder / "missed.txt").write_bytes(b"a name that is no text: \xff\n")
            with self.assertRaises(gate.Failed) as raised:
                gate.mutant_lists(folder, 3)
            self.assertIn("missed.txt", str(raised.exception))
            write(caught="%s\n" % self.A)
            (folder / "unviable.txt").unlink()
            with self.assertRaises(gate.Failed) as raised:
                gate.mutant_lists(folder, 1)
            self.assertIn("unviable.txt", str(raised.exception))
        self.assertEqual(gate.MUTANT_LISTS, ("caught", "missed", "timeout", "unviable"))

    def test_a_pattern_selects_one_name_and_takes_no_character_of_it_for_a_sign(self):
        self.assertEqual(gate.exactly("a.rs:1:2: replace += with *= in f"),
                         r"^a\.rs:1:2: replace \+= with \*= in f$")
        name = "a/b.rs:1:2: replace <impl A for B<'a>>::f -> Option<&str> with Some(\"x\") [x|y] {z} ^$ #~ a\\b ?"
        self.assertEqual(gate.exactly(name),
                         r"""^a/b\.rs:1:2: replace <impl A for B<'a>>::f \-> Option<\&str> with """
                         r"""Some\("x"\) \[x\|y\] \{z\} \^\$ \#\~ a\\b \?$""")
        # Python reads such a pattern as the tool does: it finds the name, and no name beside it.
        for other in (name, name + "x", "x" + name, name.replace(".", "x"), name.replace("?", "")):
            self.assertEqual(re.search(gate.exactly(name), other) is not None, other == name, other)


class WhereTheToolBuildsAndWhatItLeavesOut(unittest.TestCase):
    """The tool builds in a folder of the gate's own, from nothing at each call; and the gate counts
    what the configuration of the tool leaves out (RFC 001, "Testing and verification")."""

    A, B, C = AMutantOutOfTimeInAPause.A, AMutantOutOfTimeInAPause.B, AMutantOutOfTimeInAPause.C
    OUT = gate.MUTANTS_OUT_OF_TIME
    PASSES = [(0, 0.0, {"caught": [A, B]})]

    def run_it(self, runs, before=None, ci=False, patched=None):
        with tempfile.TemporaryDirectory() as folder:
            one = Mutated(workspace(folder), runs, ci=ci)
            (one.root / "target").mkdir()
            # A gate has the folders of every gate, until the gate `mutants` sets its own.
            one.env = {"CARGO_TARGET_DIR": str(one.root / "target"),
                       "CARGO_BUILD_BUILD_DIR": str(one.root / "target"), "KEPT": "as it was"}
            if before:
                before(one)
            said = io.StringIO()
            with contextlib.redirect_stdout(said), (patched or contextlib.nullcontext()):
                status = one.call()
            one.left = sorted(path.relative_to(one.root).as_posix() for path in (one.root / "target").rglob("*"))
            # The lock of the call is given back, however the call ended.
            lock = gate.heavy.Lock(one.root / "target" / "mutants.lock")
            self.assertTrue(lock.take(), said.getvalue())
            lock.give_back()
            return status, said.getvalue(), one

    def test_every_run_of_the_tool_builds_in_the_folder_of_this_gate_and_nowhere_else(self):
        runs = [(self.OUT, 45.0, {"timeout": [self.A, self.B]}), (self.OUT, 3.0, {"caught": [self.A], "timeout": [self.B]}),
                (0, 0.0, {"caught": [self.B]})]
        ended, said, one = self.run_it(runs)
        self.assertEqual(ended, 0, said)
        self.assertEqual(len(one.envs), 3)
        build = str(one.root / "target" / "mutants-build")
        for env in one.envs:
            self.assertEqual(env, {"CARGO_TARGET_DIR": build, "CARGO_BUILD_BUILD_DIR": build, "KEPT": "as it was"})
        self.assertEqual(gate.MUTANTS_BUILD.as_posix(), "target/mutants-build")
        # The records stay where they were.
        self.assertEqual([command[command.index("--output") + 1] for command in one.commands],
                         ["target", "target/mutants-again/1", "target/mutants-again/2"])

    def test_the_environment_of_another_gate_keeps_the_folder_of_every_gate(self):
        with tempfile.TemporaryDirectory() as folder:
            root = workspace(folder)
            env = gate.environment({}, "1.0.0", jobs=None, offline=True, root=root)
        self.assertEqual(env["CARGO_TARGET_DIR"], str(root / "target"))
        self.assertEqual(env["CARGO_BUILD_BUILD_DIR"], str(root / "target"))

    def test_each_run_of_the_tool_finds_its_folder_without_the_build_of_a_run_before(self):
        def an_earlier_call(one):
            one.leaves = True
            put(one.root, "target/mutants-build/debug/the-build-of-an-earlier-call", "a build\n")
            put(one.root, "target/debug/the-build-of-another-gate", "a build\n")
        runs = [(self.OUT, 45.0, {"timeout": [self.A, self.B]}), (self.OUT, 3.0, {"caught": [self.A], "timeout": [self.B]}),
                (0, 0.0, {"caught": [self.B]})]
        ended, said, one = self.run_it(runs, before=an_earlier_call)
        self.assertEqual(ended, 0, said)
        # None of the three found anything there: not the build of the earlier call, and not that of the run before.
        self.assertEqual(one.builds, [None, None, None])
        # What the last run left stays, and the build of another gate was not touched.
        self.assertIn("target/mutants-build/debug/the-build-of-the-last-mutant-of-run-3", one.left)
        self.assertNotIn("target/mutants-build/debug/the-build-of-the-last-mutant-of-run-2", one.left)
        self.assertIn("target/debug/the-build-of-another-gate", one.left)

    def test_every_run_that_judges_again_starts_from_nothing_up_to_the_last(self):
        def leaves(one):
            one.leaves = True
        self.assertEqual(gate.JUDGED_AGAIN, 3)
        runs = [(self.OUT, 45.0, {"timeout": [self.A, self.B]}), (self.OUT, 3.0, {"caught": [self.A], "timeout": [self.B]}),
                (self.OUT, 2.0, {"timeout": [self.B]}), (0, 0.0, {"caught": [self.B]})]
        ended, said, one = self.run_it(runs, before=leaves)
        self.assertEqual(ended, 0, said)
        self.assertEqual(one.builds, [None, None, None, None])

    def test_a_machine_without_the_guard_builds_in_the_same_folder_and_from_nothing(self):
        def an_earlier_call(one):
            put(one.root, "target/mutants-build/debug/the-build-of-an-earlier-call", "a build\n")
        ended, said, one = self.run_it(list(self.PASSES), before=an_earlier_call, ci=True)
        self.assertEqual(ended, 0, said)
        build = str(one.root / "target" / "mutants-build")
        self.assertEqual(one.envs, [{"CARGO_TARGET_DIR": build, "CARGO_BUILD_BUILD_DIR": build, "KEPT": "as it was"}])
        self.assertEqual(one.builds, [None])
        self.assertIn("left out by the configuration: 0", said.strip().splitlines()[-1])

    def test_a_folder_of_builds_that_is_not_removed_whole_fails_before_the_tool_runs(self):
        def an_earlier_call(one):
            put(one.root, "target/mutants-build/debug/the-build-of-an-earlier-call", "a build\n")
        for error in (PermissionError("a part may not be removed"), OSError("busy")):
            def remove(folder, ignore_errors=False, error=error, **more):
                # As the real one: with the option, what is not removed is passed over.
                if not ignore_errors:
                    raise error
            refused = mock.patch.object(gate.shutil, "rmtree", side_effect=remove)
            ended, said, one = self.run_it(list(self.PASSES), before=an_earlier_call, patched=refused)
            self.assertEqual(ended, 1, said)
            self.assertEqual(one.commands, [])
            self.assertIn("mutants-build is not removed: %s\n" % error, said)
            self.assertIn("target/mutants-build/debug/the-build-of-an-earlier-call", one.left)

    def test_a_second_call_in_the_same_copy_is_refused_before_it_removes_anything(self):
        def at_work(one):
            # What the first call wrote so far, and the lock that it holds.
            put(one.root, "target/mutants-build/debug/what-the-first-call-builds", "a build\n")
            put(one.root, "target/mutants-again/1/mutants.out/caught.txt", "of the first call\n")
            one.first = gate.heavy.Lock(one.root / "target" / "mutants.lock")
            self.assertTrue(one.first.take())
            self.addCleanup(one.first.give_back)
        for ci in (False, True):
            with tempfile.TemporaryDirectory() as folder:
                one = Mutated(workspace(folder), list(self.PASSES), ci=ci)
                (one.root / "target").mkdir()
                at_work(one)
                said = io.StringIO()
                with contextlib.redirect_stdout(said):
                    self.assertEqual(one.call(), 1)
                self.assertIn("gate mutants: another call of the gate mutants is at work in this copy of the "
                              "repository: it holds target/mutants.lock. Nothing was removed, and nothing was run\n",
                              said.getvalue())
                self.assertIn("gate mutants: FAILED", said.getvalue().strip().splitlines()[-1])
                # No list was asked for, no run was started, and both folders are as the first call has them.
                self.assertEqual((one.asked_files, one.asked, one.commands), ([], [], []))
                for kept in ("target/mutants-build/debug/what-the-first-call-builds",
                             "target/mutants-again/1/mutants.out/caught.txt"):
                    self.assertTrue((one.root / kept).is_file(), kept)
                # Once the first call has ended, the next one runs.
                one.first.give_back()
                with contextlib.redirect_stdout(io.StringIO()):
                    self.assertEqual(one.call(), 0)
                self.assertEqual(len(one.commands), 1)
        self.assertEqual(gate.MUTANTS_LOCK.as_posix(), "target/mutants.lock")

    def test_a_call_holds_its_lock_through_its_lists_and_every_run(self):
        runs = [(self.OUT, 45.0, {"caught": [self.A], "timeout": [self.B]}), (0, 0.0, {"caught": [self.B]})]
        for ci, runs in ((False, runs), (True, list(self.PASSES))):
            ended, said, one = self.run_it(list(runs), ci=ci)
            self.assertEqual(ended, 0, said)
            # The sources, two lists, and then each run of the tool: at none of them was the lock to be had.
            self.assertEqual(one.free, [False] * (3 + len(runs)))
        # A call that fails gives it back too, which `run_it` asks after every call.
        ended, said, one = self.run_it([(gate.MUTANTS_MISSED, 0.0, {"missed": [self.A]})])
        self.assertEqual((ended, one.free), (1, [False, False, False, False]), said)

    def test_a_target_without_the_folder_gets_it_with_the_lock(self):
        with tempfile.TemporaryDirectory() as folder:
            one = Mutated(workspace(folder), list(self.PASSES))
            self.assertFalse((one.root / "target").exists())
            with contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(one.call(), 0)
            self.assertEqual(one.free, [False, False, False, False])

    def test_a_lock_that_is_a_link_or_is_not_opened_fails_and_nothing_is_touched(self):
        def a_link_to_nothing(root):
            os.symlink(root / "elsewhere" / "made-by-the-gate", root / "target" / "mutants.lock")

        def a_link_to_a_file(root):
            put(root, "elsewhere/a-file", "as it was\n")
            os.symlink(root / "elsewhere" / "a-file", root / "target" / "mutants.lock")

        def a_folder(root):
            (root / "target" / "mutants.lock").mkdir()

        def a_target_that_is_a_file(root):
            (root / "target").rmdir()
            put(root, "target", "a file\n")

        for state, expected in ((a_link_to_nothing, "target/mutants.lock is a link, and the gate does not follow it"),
                                (a_link_to_a_file, "target/mutants.lock is a link, and the gate does not follow it"),
                                (a_folder, "target/mutants.lock is not opened: "),
                                (a_target_that_is_a_file, "target/mutants.lock is not opened: ")):
            with tempfile.TemporaryDirectory() as folder:
                one = Mutated(workspace(folder), list(self.PASSES))
                (one.root / "target").mkdir()
                try:
                    state(one.root)
                except (OSError, NotImplementedError) as error:
                    if state in (a_link_to_nothing, a_link_to_a_file):
                        continue  # a system that lets this user make no link
                    raise error
                said = io.StringIO()
                with contextlib.redirect_stdout(said):
                    self.assertEqual(one.call(), 1, state.__name__)
                self.assertIn("gate mutants: %s" % expected, said.getvalue(), state.__name__)
                self.assertIn("gate mutants: FAILED", said.getvalue().strip().splitlines()[-1])
                self.assertEqual((one.asked_files, one.asked, one.commands), ([], [], []), state.__name__)
                self.assertFalse((one.root / "elsewhere" / "made-by-the-gate").exists())
                if state is a_link_to_a_file:
                    self.assertEqual((one.root / "elsewhere" / "a-file").read_text(encoding="utf-8"), "as it was\n")
        with tempfile.TemporaryDirectory() as folder:
            one = Mutated(workspace(folder), list(self.PASSES))
            with mock.patch.object(gate.heavy.Lock, "take", side_effect=PermissionError("may not be opened")), \
                    contextlib.redirect_stdout(io.StringIO()) as said:
                self.assertEqual(one.call(), 1)
            self.assertIn("gate mutants: target/mutants.lock is not opened: may not be opened\n", said.getvalue())
            self.assertEqual((one.asked_files, one.asked, one.commands), ([], [], []))

    def test_a_source_that_holds_the_word_of_the_attribute_fails_before_a_list_is_asked_for(self):
        marks = ("#[mutants::skip]\nfn one() {}\n",
                 # The compiler passes over this one, in a crate that is no procedural macro, and the tool reads it.
                 "#[cfg_attr(proc_macro, mutants::skip)]\nfn one() {}\n",
                 "#[cfg_attr(test, mutants :: skip)]\nfn one() {}\n",
                 "#[mutants::\n    skip]\nfn one() {}\n",
                 "#[::mutants::skip]\nfn one() {}\n",
                 # The tool reads the path with a comment between its parts too.
                 "#[cfg_attr(proc_macro, mutants /* between */ :: skip)]\nfn one() {}\n",
                 "#[cfg_attr(proc_macro, mutants // between\n::skip)]\nfn one() {}\n",
                 "// No function here is marked for mutants.\n")
        # A source of a crate, one under a name that is no `.rs`, and one that an attribute places outside
        # the folder of its crate: the gate reads what the tool names, as the tool names it.
        places = ("crates/gefe-core/src/deep/inside.rs", "crates/gefe-ga/src/other.inc",
                  "crates/gefe-engine/src/../../shared/x.rs")
        for mark in marks:
            for place in places:
                def marked(one, place=place, mark=mark):
                    put(one.root, place, "// A module.\n\n%s" % mark)
                    one.files = ["crates/gefe-math/src/lib.rs", place]
                ended, said, one = self.run_it(list(self.PASSES), before=marked)
                self.assertEqual(ended, 1, (mark, place, said))
                self.assertEqual(len(one.asked_files), 1)
                self.assertEqual((one.asked, one.commands), ([], []))
                self.assertIn("gate mutants: a source that cargo-mutants mutates holds the word `mutants`: %s:3. With "
                              "`mutants::skip` a source tells the tool to make no mutant of a function" % place, said)
                self.assertIn("gate mutants: FAILED", said.strip().splitlines()[-1])

        # What only looks like it; and a source that the tool does not name is not read.
        def not_marked(one):
            put(one.root, "crates/gefe-core/src/near.rs",
                "use my_mutants::skip;\nfn mutants_skip() {}\n// mutant: skip nothing, and mutantsx::skip\n")
            put(one.root, "joint-tests/src/marked.rs", "#[mutants::skip]\nfn one() {}\n")
            put(one.root, "crates/gefe-core/src/not_reached.rs", "#[mutants::skip]\nfn one() {}\n")
            one.files = ["crates/gefe-core/src/lib.rs", "crates/gefe-core/src/near.rs"]
        ended, said, one = self.run_it(list(self.PASSES), before=not_marked)
        self.assertEqual(ended, 0, said)
        # The sources are asked for with the command of the run, before the lists.
        self.assertEqual(one.asked_files, [one.asked[0][0]])

    def test_a_source_that_the_tool_names_and_that_is_not_read_fails(self):
        def named_and_not_there(one):
            one.files = ["crates/gefe-core/src/lib.rs", "crates/gefe-core/src/gone.rs"]
        ended, said, one = self.run_it(list(self.PASSES), before=named_and_not_there)
        self.assertEqual(ended, 1, said)
        self.assertIn("gate mutants: crates/gefe-core/src/gone.rs, a source that cargo-mutants names, is not read: ",
                      said)
        self.assertEqual((one.asked, one.commands), ([], []))

    def test_a_link_or_a_file_in_the_place_of_the_builds_fails_before_the_tool_runs(self):
        def a_file(one):
            put(one.root, "target/mutants-build", "a file\n")

        def a_link(one):
            put(one.root, "elsewhere/kept.txt", "kept\n")
            (one.root / "target" / "mutants-build").symlink_to(one.root / "elsewhere", target_is_directory=True)
        for before, expected in ((a_file, "is not removed: "), (a_link, "is a link, and the gate does not follow it")):
            if before is a_link and child.WINDOWS:
                continue
            with tempfile.TemporaryDirectory() as folder:
                one = Mutated(workspace(folder), list(self.PASSES))
                (one.root / "target").mkdir()
                before(one)
                said = io.StringIO()
                with contextlib.redirect_stdout(said):
                    self.assertEqual(one.call(), 1)
                self.assertEqual(one.commands, [])
                self.assertIn("mutants-build %s" % expected, said.getvalue())
                if before is a_link:
                    self.assertEqual((one.root / "elsewhere" / "kept.txt").read_text(encoding="utf-8"), "kept\n")

    def test_a_folder_of_the_gate_is_removed_with_what_it_holds_and_a_link_is_not_followed(self):
        with tempfile.TemporaryDirectory() as folder:
            root = pathlib.Path(folder)
            gate.emptied(root / "not there")
            put(root, "its/own/deep/file.txt", "x\n")
            gate.emptied(root / "its")
            self.assertFalse((root / "its").exists())
            if not child.WINDOWS:
                put(root, "kept/file.txt", "kept\n")
                for target in (root / "kept", root / "nothing"):
                    link = root / "a-link"
                    link.symlink_to(target)
                    with self.assertRaises(gate.Failed) as raised:
                        gate.emptied(link)
                    self.assertIn("is a link, and the gate does not follow it", str(raised.exception))
                    link.unlink()
                self.assertEqual((root / "kept" / "file.txt").read_text(encoding="utf-8"), "kept\n")

    def configured(self, stated, listed, without, text=None, runs=None):
        def before(one):
            if stated is not None or text is not None:
                put(one.root, ".cargo/mutants.toml",
                    text if text is not None else "# The reasons.\n# Mutants left out: %d\nexclude_re = []\n" % stated)
            one.listed, one.without = listed, without
        return self.run_it(list(runs or self.PASSES), before=before)

    def test_the_gate_counts_what_the_configuration_leaves_out_and_says_the_number(self):
        ended, said, one = self.configured(2, [self.A, self.B], [self.A, "x", self.B, "y"])
        self.assertEqual(ended, 0, said)
        self.assertIn("left out by the configuration: 2", said.strip().splitlines()[-1])
        # Both lists are asked for before the tool runs, with the command of the run.
        self.assertEqual([configured for _, configured in one.asked], [True, False])
        for command, _ in one.asked:
            self.assertEqual(command, one.commands[0][:-2])
        self.assertLess(said.index("left out"), said.index("mutants found"))
        # Without a configuration nothing is left out, and nothing is stated.
        ended, said, _ = self.configured(None, [self.A, self.B], [self.A, self.B])
        self.assertEqual(ended, 0, said)
        self.assertIn("left out by the configuration: 0", said.strip().splitlines()[-1])
        ended, said, _ = self.configured(0, [self.A, self.B], [self.B, self.A])
        self.assertEqual(ended, 0, said)

    def test_another_number_than_the_configuration_states_fails_before_the_tool_runs(self):
        for stated, without in ((1, [self.A, "x", self.B, "y"]), (3, [self.A, "x", self.B, "y"]),
                                (0, [self.A, self.B, "x"]), (1, [self.A, self.B])):
            ended, said, one = self.configured(stated, [self.A, self.B], without)
            self.assertEqual(ended, 1, said)
            self.assertEqual(one.commands, [])
            left = sorted(set(without) - {self.A, self.B})
            self.assertIn("gate mutants: .cargo/mutants.toml leaves out %d mutants, and states %d. "
                          % (len(left), stated), said)
            # The names of what is left out are said, each in a line.
            for name in left:
                self.assertIn("left out           %s\n" % name, said)
            self.assertNotIn("left out by the configuration", said.strip().splitlines()[-1])

    def test_a_configuration_that_states_no_number_or_two_fails_before_the_tool_runs(self):
        for text, expected in (("exclude_re = []\n", "states nowhere"),
                               ("# Mutants left out: 2\n# Mutants left out: 2\n", "states in 2 lines")):
            ended, said, one = self.configured(None, [self.A, self.B], [self.A, "x", self.B, "y"], text=text)
            self.assertEqual(ended, 1, said)
            self.assertEqual(one.commands, [])
            self.assertIn("gate mutants: .cargo/mutants.toml %s how many mutants" % expected, said)

    def test_mutants_that_are_left_out_without_a_configuration_fail(self):
        ended, said, one = self.configured(None, [self.A, self.B], [self.A, self.B, "x"])
        self.assertEqual(ended, 1, said)
        self.assertEqual(one.commands, [])
        self.assertIn("gate mutants: 1 mutants are left out, and there is no .cargo/mutants.toml", said)
        self.assertIn("left out           x\n", said)

    def test_a_mutant_that_only_the_list_with_the_configuration_names_fails(self):
        ended, said, one = self.configured(1, [self.A, self.B], [self.A, "x", "y"])
        self.assertEqual(ended, 1, said)
        self.assertEqual(one.commands, [])
        self.assertIn("gate mutants: with its configuration cargo-mutants lists a mutant that it does not list "
                      "without: %s\n" % self.B, said)

    def test_a_run_that_finds_another_number_of_mutants_than_its_list_named_fails(self):
        for listed in ([self.A], [self.A, self.B, self.C]):
            ended, said, one = self.configured(None, listed, listed)
            self.assertEqual(ended, 1, said)
            self.assertEqual(len(one.commands), 1)
            self.assertIn("gate mutants: cargo-mutants found 2 mutants in its run, and its list before the run "
                          "named %d: the tree or the configuration changed on the way\n" % len(listed), said)
        # Also where the guard paused the run and the tool named a mutant as out of time: nothing is judged again.
        paused = [(self.OUT, 45.0, {"caught": [self.A], "timeout": [self.B]}), (0, 0.0, {"caught": [self.B]})]
        ended, said, one = self.configured(None, [self.A], [self.A], runs=paused)
        self.assertEqual(ended, 1, said)
        self.assertEqual(len(one.commands), 1)
        self.assertIn("gate mutants: cargo-mutants found 2 mutants in its run, and its list before the run named 1",
                      said)

    def test_the_tool_is_asked_for_its_list_with_the_configuration_and_without(self):
        with tempfile.TemporaryDirectory() as folder:
            one = gate.Gate("mutants", root=workspace(folder), offline=True, caller={})
            one.env = {"OF": "the gate"}
            command = ["cargo", "mutants", "--package", "gefe-math"]
            answer = subprocess.CompletedProcess([], 0, stdout='[{"name": "a"}, {"name": "b"}]', stderr="a warning\n")
            for configured, more in ((True, ["--list", "--json"]), (False, ["--list", "--json", "--no-config"])):
                with contextlib.redirect_stdout(io.StringIO()), \
                        mock.patch.object(gate.subprocess, "run", return_value=answer) as run:
                    self.assertEqual(one.mutant_names(command, configured), ["a", "b"])
                run.assert_called_once()
                self.assertEqual(run.call_args.args, (command + more,))
                # What the tool writes to standard error is kept apart from its list, and it reads nothing.
                self.assertEqual(run.call_args.kwargs, {
                    "env": {"OF": "the gate"}, "cwd": str(one.root), "stdin": subprocess.DEVNULL,
                    "capture_output": True, "text": True, "encoding": "utf-8"})
            # The sources are asked for without the configuration, which can leave a file out.
            files = subprocess.CompletedProcess([], 0, stdout='[{"package": "p", "path": "crates/p/src/lib.rs"}]',
                                                stderr="a warning\n")
            with contextlib.redirect_stdout(io.StringIO()) as said, \
                    mock.patch.object(gate.subprocess, "run", return_value=files) as run:
                self.assertEqual(one.mutated_files(command), ["crates/p/src/lib.rs"])
            run.assert_called_once()
            self.assertEqual(run.call_args.args, (command + ["--list-files", "--json", "--no-config"],))
            self.assertEqual(run.call_args.kwargs, {
                "env": {"OF": "the gate"}, "cwd": str(one.root), "stdin": subprocess.DEVNULL,
                "capture_output": True, "text": True, "encoding": "utf-8"})
            self.assertEqual(said.getvalue(),
                             "$ cargo mutants --package gefe-math --list-files --json --no-config\n")
            failed = subprocess.CompletedProcess([], 1, stdout="", stderr="error: no such package\n")
            for patched, expected in (({"return_value": failed}, "ended with status 1 where it was asked for a "
                                                                 "list: error: no such package"),
                                      ({"side_effect": OSError("not found")}, "the list of cargo-mutants is not had: "
                                                                              "not found")):
                for ask in (lambda: one.mutant_names(command, True), lambda: one.mutated_files(command)):
                    with contextlib.redirect_stdout(io.StringIO()), \
                            mock.patch.object(gate.subprocess, "run", **patched), \
                            self.assertRaises(gate.Failed) as raised:
                        ask()
                    self.assertIn(expected, str(raised.exception))


class AGateThatCallsTheGuard(unittest.TestCase):
    """A pause from outside is one that such a gate cannot see: it is not started through the guard."""

    def test_it_refuses_at_once_where_it_was_started_through_the_guard(self):
        with tempfile.TemporaryDirectory() as folder:
            root = workspace(folder)
            for name in ("stress", "bench", "mutants"):
                for ci in (False, True):
                    one = Recorded(name, root)
                    one.ci = ci
                    one.caller = {gate.heavy.UNDER_GUARD: "1"}
                    one.use = mock.Mock(side_effect=AssertionError("it went on"))
                    said = io.StringIO()
                    with contextlib.redirect_stdout(said):
                        status = one.call()
                    self.assertEqual(status, 1, said.getvalue())
                    self.assertEqual(one.commands, [])
                    self.assertTrue(said.getvalue().startswith(
                        "gate %s: the gate %s calls the guard by itself, and was started through the guard. "
                        "Start it plainly: python3 tools/gate.py %s\n" % (name, name, name)), said.getvalue())

    def test_it_runs_where_it_was_started_plainly(self):
        with tempfile.TemporaryDirectory() as folder:
            root = workspace(folder)
            (root / "target").mkdir()
            for caller in ({}, {gate.heavy.UNDER_GUARD: "0"}):
                one = Recorded("mutants", root)
                one.caller = caller
                with contextlib.redirect_stdout(io.StringIO()):
                    self.assertEqual(one.call(), 0)
                # The call for the sources, two calls for a list, and the one run.
                self.assertEqual([[word for word in ("--list-files", "--list") if word in command]
                                  for command in one.commands], [["--list-files"], ["--list"], ["--list"], []])

    def test_the_command_is_said_as_a_shell_takes_it(self):
        with tempfile.TemporaryDirectory() as folder:
            one = Recorded("mutants", workspace(folder))
            command = ["cargo", "mutants", "--re", r"^a\.rs:1:2: replace f \-> bool with true$"]
            report = gate.heavy.Report()
            said = io.StringIO()
            with contextlib.redirect_stdout(said), \
                    mock.patch.object(gate.heavy, "run", return_value=("an outcome", report)) as run:
                self.assertEqual(gate.Gate.guarded(one, command, timing=False), ("an outcome", report))
            run.assert_called_once()
            first = said.getvalue().splitlines()[0]
            self.assertEqual(first, r"$ cargo mutants --re '^a\.rs:1:2: replace f \-> bool with true$'")
            self.assertEqual(shlex.split(first[2:]), command)


class GeneratedPages(unittest.TestCase):
    """The pages that the generator writes are committed as it writes them."""

    GENERATOR = ("import pathlib, sys\n"
                 "pathlib.Path(sys.argv[1], 'docs', 'src', 'made.md').write_text('made by the generator\\n')\n")

    def pages(self, folder, committed):
        root = workspace(folder)
        put(root, "docs/tools/generate.py", self.GENERATOR)
        put(root, "docs/src/made.md", committed)
        fixtures.commit(root, "the generator and its page")
        one = gate.Gate("docs", root=root, offline=True)
        said = io.StringIO()
        with contextlib.redirect_stdout(said):
            one.use_stable()
            one.generated_pages()
        return root

    def test_pages_that_are_up_to_date_pass(self):
        with tempfile.TemporaryDirectory() as folder:
            self.pages(folder, "made by the generator\n")

    def test_a_page_that_is_not_up_to_date_fails_and_is_written(self):
        with tempfile.TemporaryDirectory() as folder:
            with self.assertRaises(gate.Failed) as raised:
                self.pages(folder, "written by hand\n")
            self.assertIn("docs/src/made.md", str(raised.exception))
            self.assertIn("not up to date", str(raised.exception))
            written = pathlib.Path(folder, "docs", "src", "made.md").read_text()
            self.assertEqual(written, "made by the generator\n")


class StressRuns(unittest.TestCase):
    """The stress runs, with a program that stands in for the real one."""

    PROGRAM = """\
//! A stand-in for the program of the stress runs.
fn main() {
    let name = std::env::args().nth(1).unwrap_or_default();
    match name.as_str() {
        "population" | "offspring" | "tournament" | "genotype-length" | "objectives" => {}
        _ => std::process::exit(2),
    }
    if std::env::var_os("NEVER_SET").is_none() && name == FAILS {
        std::process::exit(3);
    }
    if WRITES {
        println!("stress {name}: the ceiling 7, 3 generations completed, 21 evaluations, genotype length 10, objectives 1");
    }
}
"""

    def run_with(self, fails, writes=True):
        with tempfile.TemporaryDirectory() as folder:
            root = workspace(folder)
            put(root, "joint-tests/src/bin/stress.rs",
                self.PROGRAM + 'const FAILS: &str = "%s";\nconst WRITES: bool = %s;\n'
                % (fails, "true" if writes else "false"))
            fixtures.commit(root, "a stand-in")
            said = io.StringIO()
            with contextlib.redirect_stdout(said):
                one = gate.Gate("stress", root=root, offline=True, ci=True)
                status = one.call()
            return status, said.getvalue()

    def test_each_of_the_five_runs_is_a_process_of_its_own_with_its_time_and_its_peak_of_memory(self):
        status, said = self.run_with("none")
        self.assertEqual(status, 0, said)
        for name in gate.STRESS_RUNS:
            self.assertRegex(said, r"stress %s +\d+\.\d s +\d+\.\d\d GiB +status 0" % name)
        self.assertIn("5 stress runs", said.strip().splitlines()[-1])

    def test_one_run_that_fails_fails_the_gate_and_the_others_still_run(self):
        status, said = self.run_with("tournament")
        self.assertEqual(status, 1, said)
        self.assertIn("tournament: ended with status 3", said)
        self.assertRegex(said, r"stress objectives +\d+\.\d s .* status 0")

    def test_a_run_that_ends_with_0_and_did_not_write_its_line_counts_as_not_run(self):
        status, said = self.run_with("none", writes=False)
        self.assertEqual(status, 1, said)
        for name in gate.STRESS_RUNS:
            self.assertRegex(said, r"stress %s +\d+\.\d s .* status 0" % name)
            self.assertIn("%s: ended with status 0 and did not write its line, so it counts as not run" % name, said)
        self.assertNotIn("5 stress runs", said.strip().splitlines()[-1])

    def test_a_run_through_the_guard_is_held_to_its_line_too(self):
        class Silent(Recorded):
            def run(self, command, **options):
                if command[0] == "stress" and len(command) == 2:
                    self.commands.append([str(part) for part in command])
                    return child.Outcome(0, 0.0, 1, "", False)
                return super().run(command, **options)
        for kind, expected in ((Recorded, 0), (Silent, 1)):
            with tempfile.TemporaryDirectory() as folder:
                one = kind("stress", workspace(folder))
                self.assertFalse(one.ci)
                said = io.StringIO()
                with contextlib.redirect_stdout(said):
                    self.assertEqual(one.call(), expected, said.getvalue())
                self.assertEqual([command[1] for command in one.commands if command[0] == "stress"],
                                 list(gate.STRESS_RUNS))
                self.assertEqual("did not write its line" in said.getvalue(), expected == 1)

    def test_the_line_of_a_run_is_passed_on(self):
        status, said = self.run_with("none")
        self.assertEqual(status, 0, said)
        for name in gate.STRESS_RUNS:
            self.assertIn(STRESS_LINE % name, said)

    def test_a_peak_of_memory_above_the_allowance_fails_the_gate(self):
        with mock.patch.object(gate, "STRESS_BYTES", 1024):
            status, said = self.run_with("none")
        self.assertEqual(status, 1, said)
        self.assertIn("is above the stress allowance", said)

    def test_a_run_above_the_allowance_of_time_is_ended_and_fails_the_gate(self):
        with tempfile.TemporaryDirectory() as folder:
            root = workspace(folder)
            put(root, "joint-tests/src/bin/stress.rs",
                "//! A stand-in that does not end in time.\n"
                "fn main() { std::thread::sleep(std::time::Duration::from_secs(60)); }\n")
            fixtures.commit(root, "a stand-in")
            said = io.StringIO()
            with contextlib.redirect_stdout(said), mock.patch.object(gate, "STRESS_SECONDS", 1), \
                    mock.patch.object(gate, "STRESS_RUNS", ("population",)):
                status = gate.Gate("stress", root=root, offline=True, ci=True).call()
        self.assertEqual(status, 1, said.getvalue())
        self.assertIn("above the stress allowance", said.getvalue())
        self.assertIn("and ended", said.getvalue())


class Scripted(Recorded):
    """The interpreter gate with test programs that are written here.

    The gate is the real one down to the call that starts a process: `run`
    and `quietly` are its own, and `child_run` stands in the place of
    `child.run`.

    `tests` names, for a package, the tests that its library lists; for
    another test program of it, the key is the package and the options that
    select the program, as one text. Where the tests differ by target, the
    value is a dictionary from the target. `programs` are the test programs
    of a package, where it has more than its library. `ignored` are the
    tests that are listed as ignored. `wrote` is what a test writes that
    does not pass alone: its status and its output. `lists` and `examples`
    are what a list call and the call of the examples answer, where not what
    is usual: for a package, and for a target.
    """

    run = gate.Gate.run
    quietly = gate.Gate.quietly

    def __init__(self, root, tests, ignored=(), wrote=None, ci=False, programs=None, lists=None, examples=None):
        super().__init__("miri", root)
        self.ci = ci
        self.tests = tests
        self.ignored = set(ignored)
        self.wrote = wrote or {}
        self.programs = programs or {}
        self.lists = lists or {}
        self.examples = examples or {}
        self.calls = []
        self.barrier = None
        self.peaks = {}
        self.seconds = {}    # how long a test took: by its name, or by its target and name

    def test_programs(self, package):
        return self.programs.get(package, [["--lib"]])

    def package_of(self, command):
        return command[command.index("-p") + 1]

    def target_of(self, command):
        return command[command.index("--target") + 1]

    def program_of(self, command):
        """The package of a call, with the options that select another program than its library."""
        words = command[command.index("-p") + 2:command.index("--")]
        return " ".join([self.package_of(command)] + ([] if words == ["--lib"] else words))

    def child_run(self, command, *, env, cwd, capture=False, echo=True, started=None, limit=None):
        command = [str(part) for part in command]
        self.commands.append(command)
        self.calls.append({"command": command, "env": env, "echo": echo, "limit": limit, "capture": capture})
        target = self.target_of(command)
        if "--list" in command:
            answer = self.lists.get((self.package_of(command), "--ignored" in command))
            if answer is not None:
                return child.Outcome(answer[0], 0.0, 1, answer[1], False)
            names = self.tests.get(self.program_of(command), [])
            if isinstance(names, dict):
                names = names[target]
            if "--ignored" in command:
                names = [name for name in names if name in self.ignored] + sorted(self.ignored - self.every_test())
                return child.Outcome(0, 0.0, 1, listing(names), False)
            # The first list call of a program builds it.
            return child.Outcome(0, 0.0, 1, "   Compiling a-package\n" + listing(names), False)
        if "--exact" in command:
            name = command[-1]
            if self.barrier is not None:
                self.barrier.wait()
            status, output = self.wrote.get((target, name), self.wrote.get(name, (0, PASSED_ALONE % name)))
            took = self.seconds.get((target, name), self.seconds.get(name, 0.0))
            return child.Outcome(status, took, self.peaks.get(name, 1), output, False)
        status, output = self.examples.get(target, (0, EXAMPLES))
        return child.Outcome(status, 0.0, 1, output, False)

    def every_test(self):
        found = set()
        for names in self.tests.values():
            for listed in (names.values() if isinstance(names, dict) else [names]):
                found.update(listed)
        return found


# A program in the place of cargo, for the tests that need processes that run: it lists two quick tests and
# the slow ones that it is given. A slow test starts a process of its own, writes the numbers of both into a
# file of its name, and waits until it is ended. The bound is far, and counted in short sleeps, so that it is
# of the time in which the program ran: where a slow test or the process below it reaches it, it says so in a
# further file.
STAND_IN = r"""
import os, pathlib, subprocess, sys, time
# The same lines on every system: the real harness ends a line with one character.
sys.stdout.reconfigure(newline="\n")
folder, slow = pathlib.Path(sys.argv[1]), sys.argv[2].split(",")
asked = sys.argv[sys.argv.index("--") + 1:]
names = ["quick_1", "quick_2"] + slow
WAIT = "import time\nfor _ in range(1200):\n    time.sleep(0.1)\n"
if asked[0] == "--list":
    names = [] if "--ignored" in asked else names
    print("".join("%s: test\n" % name for name in names) + "\n%d tests, 0 benchmarks" % len(names))
else:
    name = asked[1]
    print("\nrunning 1 test\ntest %s ... " % name, end="", flush=True)
    if name in slow:
        said = "import pathlib, sys\npathlib.Path(sys.argv[1]).write_text('')\n"
        below = subprocess.Popen([sys.executable, "-c", WAIT + said, str(folder / (name + ".below_ended_by_itself"))])
        (folder / (name + ".part")).write_text("%d %d" % (os.getpid(), below.pid))
        os.replace(folder / (name + ".part"), folder / name)
        exec(WAIT)
        (folder / (name + ".ended_by_itself")).write_text("")
    print("ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n")
"""


def gone(pid, patience=60.0):
    """Whether a process ends within `patience` seconds. One that ended and was not waited for counts as gone."""
    until = time.monotonic() + patience
    while True:
        try:
            os.kill(pid, 0)
            with open("/proc/%d/stat" % pid) as stat:
                if stat.read().rsplit(")", 1)[1].split()[0] == "Z":
                    return True
        except ProcessLookupError:
            return True
        except OSError:
            pass
        if time.monotonic() > until:
            return False
        time.sleep(0.05)


class Moved:
    """The time awake of the gate, as a test moves it: a look gives what `at` makes of the time before.

    `starts` are the times at which a test started: the gate looks once for
    each, in the thread that starts it. `at` is asked in the main thread
    alone, where the gate looks while it waits.
    """

    def __init__(self, at):
        self.at = at
        self.seconds = 0.0
        self.starts = []

    def look(self):
        if threading.current_thread() is threading.main_thread():
            self.seconds = self.at(self.seconds)
        else:
            self.starts.append(self.seconds)
        return self.seconds

class TheInterpreterGate(unittest.TestCase):
    """Each test in a process of its own (RFC 001, "Gates")."""

    def gate_with(self, tests, pinned_files=0, **options):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        root = workspace(folder.name)
        for number in range(pinned_files):
            put(root, "joint-tests/pinned/%d.json" % number, "{}\n")
        return Scripted(root, tests, **options)

    def run_it(self, one):
        """What the gate said, and the error that it ended with, if any."""
        said = io.StringIO()
        error = None
        with contextlib.redirect_stdout(said), mock.patch.object(gate.child, "run", one.child_run):
            try:
                one.miri()
            except gate.Failed as failed:
                error = str(failed)
        return said.getvalue(), error

    def exact(self, one, target=None):
        """The tests that were run by their exact names: (target, package and program, name)."""
        return [(one.target_of(c), one.program_of(c), c[-1]) for c in one.commands
                if "--exact" in c and (target is None or target in c)]

    def test_each_test_is_run_once_by_its_exact_name_for_each_target(self):
        tests = {"gefe-math": ["a::one", "a::two"], "gefe-core": ["b::one"], "joint-tests": ["pinned::run", "other"]}
        one = self.gate_with(tests)
        said, error = self.run_it(one)
        self.assertIsNone(error, said)
        expected = [(target, package, name) for target in gate.MIRI_TARGETS
                    for package, name in (("gefe-math", "a::one"), ("gefe-math", "a::two"), ("gefe-core", "b::one"),
                                          ("joint-tests", "pinned::run"))]
        self.assertEqual(sorted(self.exact(one)), sorted(expected))
        for command in one.commands:
            if "--exact" in command:
                # The name is the last word, after the option, so that it selects and no option is read from it.
                self.assertEqual(command[-3:-1], ["--", "--exact"], command)
        for target in gate.MIRI_TARGETS:
            self.assertIn("%s: 3 tests passed, 0 ignored, 12 examples, 1 pinned runs, 0 pinned runs ignored"
                          % target, one.notes)
        self.assertRegex(said, r"(?m)^ok +\d+\.\d s  a::two$")

    def test_every_test_program_of_a_package_is_run(self):
        programs = {"gefe-core": [["--lib"], ["--test", "public_types"], ["--bin", "tool"]],
                    "joint-tests": [["--lib"], ["--test", "runs"]]}
        tests = {"gefe-core": ["a"], "gefe-core --test public_types": ["b", "c"], "gefe-core --bin tool": ["d"],
                 "joint-tests": ["pinned::e"], "joint-tests --test runs": ["pinned::f"]}
        one = self.gate_with(tests, programs=programs)
        said, error = self.run_it(one)
        self.assertIsNone(error, said)
        expected = [(target, program, name) for target in gate.MIRI_TARGETS
                    for program, name in (("gefe-core", "a"), ("gefe-core --test public_types", "b"),
                                          ("gefe-core --test public_types", "c"), ("gefe-core --bin tool", "d"),
                                          ("joint-tests", "pinned::e"), ("joint-tests --test runs", "pinned::f"))]
        self.assertEqual(sorted(self.exact(one)), sorted(expected))
        self.assertIn("%s: 4 tests passed, 0 ignored, 12 examples, 2 pinned runs, 0 pinned runs ignored"
                      % gate.MIRI_TARGETS[1], one.notes)

    def test_a_package_of_the_four_without_a_test_program_fails_the_gate(self):
        for package in ("gefe-core", "gefe"):
            one = self.gate_with({"gefe-math": ["a"]}, programs={package: []})
            _, error = self.run_it(one)
            self.assertIn("the package %s has no test program" % package, error)

    def test_a_test_of_the_helper_package_outside_a_module_of_pinned_runs_is_not_run(self):
        names = ["pinned::run", "deep::pinned::more::run", "known_optima::sphere", "unpinned::x", "pinned",
                 "other::pinned"]
        one = self.gate_with({"joint-tests": names})
        self.run_it(one)
        self.assertEqual({name for _, _, name in self.exact(one)}, {"pinned::run", "deep::pinned::more::run"})
        self.assertIn("%s: 0 tests passed, 0 ignored, 12 examples, 2 pinned runs, 0 pinned runs ignored"
                      % gate.MIRI_TARGETS[0], one.notes)

    def test_a_test_that_is_ignored_under_the_interpreter_is_named_and_not_run(self):
        one = self.gate_with({"gefe-core": ["slow", "quick"]}, ignored=["slow"])
        said, error = self.run_it(one)
        self.assertIsNone(error, said)
        self.assertEqual({name for _, _, name in self.exact(one)}, {"quick"})
        self.assertRegex(said, r"(?m)^ignored +slow$")
        self.assertIn("%s: 1 tests passed, 1 ignored, 12 examples, 0 pinned runs, 0 pinned runs ignored"
                      % gate.MIRI_TARGETS[0], one.notes)

    def test_a_test_that_fails_fails_the_gate_and_the_others_still_run(self):
        failed = (101, "\nrunning 1 test\ntest b ... FAILED\n\nthe reason\n"
                       "test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2 filtered out\n")
        one = self.gate_with({"gefe-math": ["a", "b", "c"], "gefe-core": ["d"]}, wrote={"b": failed})
        said, error = self.run_it(one)
        self.assertIn("2 tests did not pass", error)
        self.assertIn("b (%s -p gefe-math --lib)" % gate.MIRI_TARGETS[0], error)
        self.assertIn("b (%s -p gefe-math --lib)" % gate.MIRI_TARGETS[1], error)
        self.assertEqual(len(self.exact(one)), 8)
        self.assertRegex(said, r"(?m)^FAILED +\d+\.\d s  b, with status 101:$")
        self.assertIn("the reason", said)
        self.assertRegex(said, r"(?m)^ok +\d+\.\d s  d$")
        # The whole command for that test alone, with the flag that the gate builds with.
        self.assertIn("to run it alone: RUSTFLAGS='--cfg chacha20_backend=\"soft\"' cargo +%s miri test --locked "
                      "--target %s -p gefe-math --lib -- --exact 'b'"
                      % (one.versions["nightly"], gate.MIRI_TARGETS[0]), said)
        self.assertRegex(one.versions["nightly"], r"^nightly-\d{4}-\d\d-\d\d$")

    def test_a_test_for_which_something_is_built_again_fails_the_gate_although_it_passed(self):
        built = (0, "   Compiling gefe-math v0.1.0-dev (/somewhere/crates/gefe-math)\n"
                    "    Finished `test` profile [unoptimized + debuginfo] target(s) in 2.10s\n" + PASSED_ALONE % "b")
        one = self.gate_with({"gefe-math": ["a", "b", "c"]}, wrote={"b": built})
        said, error = self.run_it(one)
        self.assertIn("2 tests did not pass", error)
        self.assertIn("b (%s -p gefe-math --lib), built again during the run" % gate.MIRI_TARGETS[0], error)
        self.assertRegex(said, r"(?m)^BUILT +\d+\.\d s  b, for which something was built again: ")
        self.assertIn("Compiling gefe-math", said)
        self.assertEqual(said.count("to run it alone: "), 2)
        self.assertRegex(said, r"(?m)^ok +\d+\.\d s  c$")
        self.assertEqual(len(self.exact(one)), 6)
        # A line of a build is one of cargo, at the start of a line. The word inside what a test wrote is none.
        self.assertTrue(gate.built_again("   Compiling a v0.1.0 (/b)\n"))
        self.assertTrue(gate.built_again("first\nCompiling a v0.1.0\n"))
        self.assertFalse(gate.built_again("test a ... it said: Compiling is slow\nok\n"))
        self.assertFalse(gate.built_again("    Finished `test` profile\n     Running unittests src/lib.rs\n"))

    def test_a_process_that_ran_no_test_or_another_one_does_not_count_as_passed(self):
        nothing = "\nrunning 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 8 filtered out\n"
        another = PASSED_ALONE % "a_longer_name"
        two = PASSED_ALONE % "a" + PASSED_ALONE % "a"
        two_results = PASSED_ALONE % "a" + "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured\n"
        twice = ("\nrunning 1 test\ntest a ... ok\ntest a ... ok\n\n"
                 "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 6 filtered out\n")
        skipped = "\nrunning 1 test\ntest a ... ignored\n\ntest result: ok. 0 passed; 0 failed; 1 ignored\n"
        both = ("\nrunning 2 tests\ntest a ... ok\ntest b ... ok\n\n"
                "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 6 filtered out\n")
        beside = ("\nrunning 2 tests\ntest a ... ok\ntest b ... ignored\n\n"
                  "test result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 6 filtered out\n")
        ended = (-9, PASSED_ALONE % "a")
        for wrote in ((0, nothing), (0, another), (0, two), (0, two_results), (0, twice), (0, skipped), (0, both), (0, beside), ended,
                      (0, "")):
            one = self.gate_with({"gefe-core": ["a"]}, wrote={"a": wrote})
            said, error = self.run_it(one)
            self.assertIsNotNone(error, wrote)
            self.assertIn("2 tests did not pass", error)
        self.assertTrue(gate.one_test_passed(PASSED_ALONE % "a", "a"))
        # A name is compared as it is written, and is no pattern.
        self.assertFalse(gate.one_test_passed(PASSED_ALONE % "a_b", "a.b"))
        self.assertFalse(gate.one_test_passed(PASSED_ALONE % "a::b", "b"))
        self.assertFalse(gate.one_test_passed(PASSED_ALONE % "ab", "a"))

    def test_a_test_that_passed_counts_as_passed_whatever_stands_between_its_name_and_its_result(self):
        result = "\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 7 filtered out; finished in 0.10s\n"
        # A test that has to panic, and a test during which the interpreter or the test itself wrote a line.
        has_to_panic = "\nrunning 1 test\ntest a - should panic ... ok\n" + result
        warned = "\nrunning 1 test\ntest a ... warning: something of the interpreter\n  at a place\nok\n" + result
        for wrote in (has_to_panic, warned):
            self.assertTrue(gate.one_test_passed(wrote, "a"), wrote)
            one = self.gate_with({"gefe-core": ["a"]}, wrote={"a": (0, wrote)})
            said, error = self.run_it(one)
            self.assertIsNone(error, said)
        # The same with a result that does not say that one test passed.
        failed = warned.replace("ok. 1 passed; 0 failed", "FAILED. 0 passed; 1 failed")
        self.assertFalse(gate.one_test_passed(failed, "a"))

    def test_more_than_five_failures_are_counted_and_five_are_named(self):
        names = ["t%d" % number for number in range(4)]
        one = self.gate_with({"gefe-core": names}, wrote={name: (1, "") for name in names})
        _, error = self.run_it(one)
        self.assertIn("8 tests did not pass", error)
        self.assertEqual(error.count("(%s" % gate.MIRI_TARGETS[0]), 4)
        self.assertEqual(error.count("(%s" % gate.MIRI_TARGETS[1]), 1)
        self.assertTrue(error.endswith("; and more"))

    def test_an_ignored_pinned_run_is_counted_and_an_ignored_test_beside_them_is_not_looked_at(self):
        one = self.gate_with({"joint-tests": ["pinned::run", "pinned::slow", "other::slow"]},
                             ignored=["pinned::slow", "other::slow"])
        said, error = self.run_it(one)
        # An ignored pinned run fails the gate, after the others ran: also where no pinned file is there.
        self.assertIn("1 pinned runs are ignored under the interpreter for %s" % gate.MIRI_TARGETS[0], error)
        self.assertRegex(said, r"(?m)^ignored +pinned::slow$")
        self.assertNotIn("other::slow", said)
        self.assertEqual({name for _, _, name in self.exact(one)}, {"pinned::run"})
        self.assertIn("%s: 0 tests passed, 0 ignored, 12 examples, 1 pinned runs, 1 pinned runs ignored"
                      % gate.MIRI_TARGETS[0], one.notes)

    def test_a_test_that_is_listed_as_ignored_and_not_listed_fails_the_gate(self):
        one = self.gate_with({"gefe-core": ["a"]}, ignored=["b"])
        _, error = self.run_it(one)
        self.assertIn("lists a test as ignored that it does not list: b", error)
        self.assertEqual(self.exact(one), [])

    def test_a_list_that_fails_fails_the_gate_and_runs_no_test_of_that_program(self):
        for ignored in (False, True):
            one = self.gate_with({"gefe-math": ["m"], "gefe-core": ["a"]},
                                 lists={("gefe-core", ignored): (101, "error: could not compile\n")})
            _, error = self.run_it(one)
            self.assertIn("the list of the %stests of %s -p gefe-core --lib ended with status 101"
                          % ("ignored " if ignored else "", gate.MIRI_TARGETS[0]), error)
            self.assertEqual(self.exact(one), [(gate.MIRI_TARGETS[0], "gefe-math", "m")])

    def test_a_list_that_is_not_understood_fails_the_gate(self):
        # No line that counts, a line that counts another number, and the short form of the list.
        for output in ("", "a: test\n", "a: test\n\n2 tests, 0 benchmarks\n", "a: test\nb: test\n\n1 test, 0 benchmarks\n"):
            one = self.gate_with({"gefe-core": ["a"]}, lists={("gefe-core", False): (0, output)})
            _, error = self.run_it(one)
            self.assertIn("the list of the tests of %s -p gefe-core --lib was not understood" % gate.MIRI_TARGETS[0],
                          error, output)
            self.assertEqual(self.exact(one), [])

    def test_the_tests_that_failed_before_a_list_failed_are_named_with_it(self):
        one = self.gate_with({"gefe-math": ["m"], "gefe-core": ["a"]}, wrote={"m": (101, "")},
                             lists={("gefe-core", False): (101, "")})
        _, error = self.run_it(one)
        self.assertIn("ended with status 101; and before that, 1 tests did not pass", error)
        self.assertIn("m (%s -p gefe-math --lib)" % gate.MIRI_TARGETS[0], error)

    def test_pinned_files_without_a_pinned_run_fail_the_gate(self):
        one = self.gate_with({"gefe-core": ["a"], "joint-tests": ["other"]}, pinned_files=2)
        _, error = self.run_it(one)
        self.assertIn("holds 2 pinned files, and 0 tests", error)
        # One run for two files is one too few: each file is that of a run of its own.
        one = self.gate_with({"gefe-core": ["a"], "joint-tests": ["pinned::run"]}, pinned_files=2)
        _, error = self.run_it(one)
        self.assertIn("holds 2 pinned files, and 1 tests of `pinned::` passed under the interpreter for %s"
                      % gate.MIRI_TARGETS[0], error)
        for runs in (["pinned::run", "pinned::other"], ["pinned::run", "pinned::other", "pinned::third"]):
            one = self.gate_with({"gefe-core": ["a"], "joint-tests": runs}, pinned_files=2)
            self.assertIsNone(self.run_it(one)[1])

    def test_pinned_files_without_a_pinned_run_for_one_target_fail_the_gate(self):
        first, second = gate.MIRI_TARGETS
        for with_one, without in ((first, second), (second, first)):
            one = self.gate_with({"joint-tests": {with_one: ["pinned::run"], without: []}}, pinned_files=1)
            _, error = self.run_it(one)
            self.assertIn("holds 1 pinned files", error)
            self.assertTrue(error.endswith("for %s" % without), error)

    def test_a_pinned_run_that_fails_is_named_as_that_and_not_as_one_that_is_missing(self):
        one = self.gate_with({"joint-tests": ["pinned::run"]}, pinned_files=2, wrote={"pinned::run": (101, "")})
        _, error = self.run_it(one)
        self.assertIn("pinned::run", error)
        self.assertNotIn("pinned files", error)

    def test_every_process_gets_the_flag_for_the_plain_code_and_a_test_writes_nothing_while_it_runs(self):
        one = self.gate_with({"gefe-core": ["a"]})
        self.run_it(one)
        self.assertGreaterEqual(len(one.calls), 2 * (6 * 2 + 1 + 1))
        for call in one.calls:
            self.assertEqual(call["env"]["RUSTFLAGS"], '--cfg chacha20_backend="soft"', call["command"])
            self.assertTrue(call["capture"], call["command"])
            # What one test writes is shown whole, and only where it failed: several run at a time.
            self.assertEqual(call["echo"], "--exact" not in call["command"], call["command"])
            # No call has a limit by the clock: the gate counts the hour of a test itself.
            self.assertIsNone(call["limit"], call["command"])
        self.assertEqual(gate.MIRI_TEST_SECONDS, 3600)

    def test_the_examples_of_the_documentation_run_in_one_call_for_each_target(self):
        one = self.gate_with({})
        self.run_it(one)
        calls = [c for c in one.commands if "--doc" in c]
        self.assertEqual(len(calls), len(gate.MIRI_TARGETS))
        for call, target in zip(calls, gate.MIRI_TARGETS):
            self.assertEqual(call[call.index("--target") + 1], target)
            self.assertEqual([call[at + 1] for at, word in enumerate(call) if word == "-p"],
                             list(gate.CORE_CRATES))

    def test_examples_that_fail_or_that_did_not_run_fail_the_gate(self):
        second = gate.MIRI_TARGETS[1]
        one = self.gate_with({}, examples={second: (101, EXAMPLES)})
        _, error = self.run_it(one)
        self.assertIn("the examples of the documentation under the interpreter for %s ended with status 101"
                      % second, error)
        without_one = EXAMPLES.replace("   Doc-tests gefe_core\n", "")
        not_ok = EXAMPLES.replace("ok. 3 passed; 0 failed", "FAILED. 2 passed; 1 failed", 1)
        for output in ("", without_one, not_ok, "test result: ok. 12 passed; 0 failed;\n"):
            one = self.gate_with({}, examples={second: (0, output)})
            _, error = self.run_it(one)
            self.assertIn("the examples of the documentation did not all run for %s" % second, error, output)

    def test_the_examples_that_passed_are_counted_by_crate(self):
        two_results = ("   Doc-tests gefe_core\n\nrunning 2 tests\ntest result: ok. 2 passed; 0 failed; 0 ignored\n"
                       "\nrunning 5 tests\ntest result: ok. 5 passed; 0 failed; 0 ignored\n"
                       "   Doc-tests gefe_math\n\nrunning 0 tests\n\ntest result: ok. 0 passed; 0 failed;\n")
        self.assertEqual(gate.examples_passed(two_results, ("gefe-core", "gefe-math")), 7)
        self.assertIsNone(gate.examples_passed(two_results, ("gefe-core", "gefe-math", "gefe-ga")))
        # A heading without a result is a crate whose examples did not run.
        self.assertIsNone(gate.examples_passed("   Doc-tests gefe_core\n", ("gefe-core",)))
        # A result before any heading belongs to no crate.
        self.assertIsNone(gate.examples_passed("test result: ok. 2 passed; 0 failed;\n   Doc-tests gefe_core\n",
                                               ("gefe-core",)))

    def test_as_many_run_at_a_time_as_half_the_cores_and_as_the_machine_has_with_ci(self):
        for ci, expected in ((False, gate.heavy.jobs()), (True, os.cpu_count() or 1)):
            one = self.gate_with({"gefe-core": ["a"]}, ci=ci)
            real = gate.concurrent.futures.ThreadPoolExecutor
            with mock.patch.object(gate.concurrent.futures, "ThreadPoolExecutor", side_effect=real) as pool:
                self.run_it(one)
            for call in pool.call_args_list:
                self.assertEqual(call.kwargs, {"max_workers": expected})
            self.assertEqual(pool.call_count, 2 * 6)

    def test_several_tests_run_at_a_time(self):
        # Each test waits for a second one that runs beside it. One at a time, none would come.
        one = self.gate_with({"gefe-core": ["t%d" % number for number in range(6)]}, ci=True)
        # The bound is far: it is there for a gate that runs one at a time, and not for a machine that is held.
        one.barrier = threading.Barrier(2, timeout=600)
        with mock.patch.object(gate.os, "cpu_count", return_value=4):
            said, error = self.run_it(one)
        self.assertIsNone(error, said)
        self.assertEqual(len(self.exact(one)), 12)

    def stand_in(self, slow):
        """A gate, and the call of a program in the place of cargo whose slow tests wait until they are ended."""
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        root = workspace(folder.name)
        (root / "stand_in.py").write_text(STAND_IN, encoding="utf-8")
        one = Scripted(root, {}, ci=True)
        return one, root, [sys.executable, "-B", str(root / "stand_in.py"), str(root), ",".join(slow), "--target", "x"]

    def running(self, root, slow):
        """The slow tests that run or ran: for each name, the numbers of its process and of the one below it."""
        return {name: [int(number) for number in (root / name).read_text().split()]
                for name in slow if (root / name).is_file()}

    def assert_ended_and_gone(self, root, started):
        """No slow test came to its own end, and nothing of one is left."""
        for name, numbers in started.items():
            self.assertFalse((root / (name + ".ended_by_itself")).exists(), name)
            # What a test started was ended with it: the gate did not wait until that came to its own end.
            self.assertFalse((root / (name + ".below_ended_by_itself")).exists(), name)
            if not gate.child.WINDOWS:
                for number in numbers:
                    self.assertTrue(gone(number), "%s: the process %d still runs" % (name, number))

    def test_a_request_to_end_the_gate_ends_the_tests_that_run_and_starts_no_further_one(self):
        slow = ["slow_%d" % number for number in range(6)]
        one, root, program = self.stand_in(slow)
        looks = []

        def at(seconds):
            # The request comes when two slow tests run. No clock decides it. A gate that never comes to two
            # is asked after many looks, and the test then fails by what it counts.
            looks.append(len(self.running(root, slow)))
            if (looks[-1] >= 2 or len(looks) == 1200) and "asked" not in looks:
                looks.append("asked")
                # As a request to end arrives: raised in the main thread, where the gate looks. No signal
                # is sent, so nothing depends on how this test was started.
                raise gate.child.Ended(15)
            return seconds
        with mock.patch.object(gate.os, "cpu_count", return_value=2), mock.patch.object(gate, "Awake", lambda: Moved(at)), \
                contextlib.redirect_stdout(io.StringIO()):
            with self.assertRaises(gate.child.Ended):
                one.each_in_a_process(program, dict(os.environ), [])
        started = self.running(root, slow)
        # Two at a time, so the four others were never started.
        self.assertEqual(len(started), 2, started)
        # The gate did not wait for one, and ended each with what it had started.
        self.assert_ended_and_gone(root, started)

    def test_a_test_that_does_not_end_is_ended_after_its_limit_and_named_as_that(self):
        # One at a time, so the two quick tests are over when the slow one starts. From there on, each look
        # of the gate finds a quarter of an hour gone.
        one, root, program = self.stand_in(["slow"])
        failures = []
        said = io.StringIO()

        def at(seconds):
            return seconds + (900.0 if self.running(root, ["slow"]) else 0.0)
        with mock.patch.object(gate.os, "cpu_count", return_value=1), mock.patch.object(gate, "Awake", lambda: Moved(at)), \
                contextlib.redirect_stdout(said):
            counted = one.each_in_a_process(program, dict(os.environ), failures)
        self.assertEqual(counted, (2, 0))
        self.assertEqual(failures, ["slow (x), ended after 60 minutes"])
        self.assertRegex(said.getvalue(), r"(?m)^ENDED +\d+\.\d s  slow, which did not end by itself:$")
        self.assertRegex(said.getvalue(), r"(?m)^ok +\d+\.\d s  quick_2$")
        self.assertIn("to run it alone: ", said.getvalue())
        self.assert_ended_and_gone(root, self.running(root, ["slow"]))

    def test_the_limit_of_a_test_begins_where_the_test_starts(self):
        # One at a time: the second slow test starts when the first was ended, and has an hour of its own.
        slow = ["slow_a", "slow_b"]
        one, root, program = self.stand_in(slow)
        failures = []
        clocks = []
        ended = {}
        real = gate.child.end

        def at(seconds):
            # The clock moves while the slow test that runs now has written its file: one file more than
            # tests were ended. So no process has a time by the clock in which it must have started.
            return seconds + (900.0 if len(self.running(root, slow)) > len(ended) else 0.0)

        def clock():
            clocks.append(Moved(at))
            return clocks[-1]

        def end(process):
            ended.setdefault(process.pid, clocks[-1].seconds)
            real(process)
        with mock.patch.object(gate.os, "cpu_count", return_value=1), mock.patch.object(gate, "Awake", clock), \
                mock.patch.object(gate.child, "end", end), contextlib.redirect_stdout(io.StringIO()):
            counted = one.each_in_a_process(program, dict(os.environ), failures)
        self.assertEqual(counted, (2, 0))
        self.assertEqual(sorted(failures), ["slow_a (x), ended after 60 minutes", "slow_b (x), ended after 60 minutes"])
        started = self.running(root, slow)
        # The two slow tests were ended, and no other: a test that ended by itself is looked at no longer.
        self.assertEqual(set(ended), {started["slow_a"][0], started["slow_b"][0]})
        # Four tests started, in the order of the list, and each of the slow ones was ended an hour after
        # its own start, and not before.
        starts = clocks[-1].starts
        self.assertEqual(len(starts), 4, starts)
        for name, start in zip(slow, starts[2:]):
            self.assertGreaterEqual(ended[started[name][0]] - start, 3600.0, name)
            self.assertLess(ended[started[name][0]] - start, 3600.0 + 900.0, name)
        self.assertGreaterEqual(starts[3], ended[started["slow_a"][0]])
        self.assert_ended_and_gone(root, started)

    def test_the_time_in_which_the_gate_was_held_counts_against_no_test(self):
        # The gate's own count of time, on a clock that finds a quarter of an hour gone at every look: as if
        # the guard held the gate between every two. Eight looks after the slow test started, two hours have
        # gone by the clock, the request to end comes, and the test was not ended for its limit.
        one, root, program = self.stand_in(["slow"])
        failures = []
        said = io.StringIO()
        seen = {"clock": 0.0, "looks": 0, "asked": False}

        def clock():
            seen["clock"] += 900.0
            if threading.current_thread() is threading.main_thread() and self.running(root, ["slow"]):
                seen["looks"] += 1
                if seen["looks"] == 8 and not seen["asked"]:
                    seen["asked"] = True
                    raise gate.child.Ended(15)
            return seen["clock"]
        real = gate.Awake
        with mock.patch.object(gate, "Awake", lambda: real(clock=clock)), contextlib.redirect_stdout(said):
            with self.assertRaises(gate.child.Ended):
                one.each_in_a_process(program, dict(os.environ), failures)
        self.assertTrue(seen["asked"])
        self.assertEqual(failures, [])
        self.assertNotIn("ENDED", said.getvalue())
        self.assert_ended_and_gone(root, self.running(root, ["slow"]))

    def test_the_gate_looks_more_often_than_the_longest_stretch_that_counts(self):
        # Otherwise every stretch would count as the longest, and the time awake would run ahead of the clock.
        self.assertLessEqual(2 * gate.MIRI_WAIT_SECONDS, gate.MIRI_LOOK_SECONDS)
        one = self.gate_with({"gefe-core": ["a", "b"]})
        real = gate.concurrent.futures.wait
        with mock.patch.object(gate.concurrent.futures, "wait", side_effect=real) as waited:
            self.run_it(one)
        self.assertGreater(waited.call_count, 0)
        for call in waited.call_args_list:
            self.assertEqual(call.kwargs["timeout"], gate.MIRI_WAIT_SECONDS)

    def test_a_stretch_without_a_look_counts_as_one_short_one(self):
        ticks = iter([100.0, 100.5, 101.0, 401.0, 401.5, 404.5, 410.5])
        awake = gate.Awake(clock=lambda: next(ticks))
        self.assertEqual(awake.seconds, 0.0)
        self.assertEqual(awake.look(), 0.5)
        self.assertEqual(awake.look(), 1.0)
        # Held for five minutes: one stretch of the longest that counts.
        self.assertEqual(awake.look(), 1.0 + gate.MIRI_LOOK_SECONDS)
        self.assertEqual(awake.look(), 2.5)
        # Stretches of three and of six seconds each count as the longest.
        self.assertEqual(awake.look(), 3.5)
        self.assertEqual(awake.look(), 4.5)
        self.assertEqual(awake.seconds, 4.5)
        self.assertEqual(gate.MIRI_LOOK_SECONDS, 1.0)

    def test_the_test_programs_of_a_package_are_its_library_its_programs_its_integration_tests_and_a_tested_example(
            self):
        def target(kind, name, test=True):
            return {"kind": [kind], "name": name, "test": test}
        workspace_of = {
            "workspace_members": ["a 0.1.0", "b 0.1.0", "d 0.1.0", "e 0.1.0"],
            "packages": [
                {"id": "a 0.1.0", "name": "a", "targets": [
                    target("lib", "a"), target("test", "public_types"), target("test", "another"),
                    target("bin", "stress"), target("bin", "untested", test=False),
                    target("example", "sphere", test=False), target("bench", "speed", test=False),
                    target("custom-build", "build-script-build", test=False)]},
                {"id": "b 0.1.0", "name": "b", "targets": [target("lib", "b", test=False)]},
                {"id": "a 9.9.9", "name": "a", "targets": [target("lib", "a")]},
                {"id": "d 0.1.0", "name": "d", "targets": [target("lib", "d"), target("example", "sphere-2d"),
                                                           target("example", "untested", test=False)]},
                {"id": "h 0.1.0", "name": "h", "targets": [target("lib", "h"), target("bench", "speed")]},
                # A target that is reported as a program and an example at once is neither alone.
                {"id": "j 0.1.0", "name": "j", "targets": [{"kind": ["bin", "example"], "name": "j", "test": True}]},
                {"id": "e 0.1.0", "name": "e", "targets": [{"kind": ["lib"], "name": "e"}]},
                {"id": "f 0.1.0", "name": "f", "targets": [{"kind": ["cdylib", "rlib"], "name": "f", "test": True}]},
                {"id": "g 0.1.0", "name": "g", "targets": [target("proc-macro", "g")]},
            ],
        }
        workspace_of["workspace_members"] += ["f 0.1.0", "g 0.1.0", "h 0.1.0", "j 0.1.0"]
        # A library of any kind is the library of its package.
        self.assertEqual(gate.test_programs(workspace_of, "f"), [["--lib"]])
        self.assertEqual(gate.test_programs(workspace_of, "g"), [["--lib"]])
        self.assertEqual(gate.test_programs(workspace_of, "a"),
                         [["--bin", "stress"], ["--lib"], ["--test", "another"], ["--test", "public_types"]])
        self.assertEqual(gate.test_programs(workspace_of, "b"), [])
        # An example that its manifest marks as tested is a test program, and one that it does not mark is none.
        # It is selected by its name as the manifest has it, with its dash.
        self.assertEqual(gate.test_programs(workspace_of, "d"), [["--example", "sphere-2d"], ["--lib"]])
        for package, message in (("c", "no package c"),
                                 # A tested target of a kind that is not known is not passed over.
                                 ("h", "the target speed of h is tested, and of a kind that the interpreter gate "
                                       "does not know: bench"),
                                 ("j", "the target j of j is tested, and of a kind that the interpreter gate "
                                       "does not know: bin, example"),
                                 ("e", "cargo does not say whether the target e of e is tested")):
            with self.assertRaises(gate.Failed) as raised:
                gate.test_programs(workspace_of, package)
            self.assertIn(message, str(raised.exception))

    def test_the_test_programs_of_this_repository_are_those_of_its_files(self):
        one = gate.Gate("miri", root=gate.ROOT, offline=True, ci=True)
        one.env = gate.environment(dict(os.environ), one.versions["rust"], jobs=None, offline=True, root=gate.ROOT)
        for package in (*gate.CHECKED_CRATES, "joint-tests", "benches"):
            folder = gate.ROOT / ("crates" if package in gate.CHECKED_CRATES else "") / package
            self.assertTrue((folder / "Cargo.toml").is_file(), folder)
            expected = [["--lib"]]
            expected += [["--test", file.stem] for file in sorted((folder / "tests").glob("*.rs"))]
            expected += [["--bin", file.stem] for file in sorted((folder / "src" / "bin").glob("*.rs"))]
            if (folder / "src" / "main.rs").is_file():
                expected.append(["--bin", package])
            # An example is a test program where the manifest marks it as tested, and only there.
            manifest = tomllib.loads((folder / "Cargo.toml").read_text(encoding="utf-8"))
            expected += [["--example", one_example["name"]] for one_example in manifest.get("example", [])
                         if one_example.get("test") is True]
            self.assertEqual(one.test_programs(package), sorted(expected), package)
        # Written out once, on purpose: a unit that adds an integration test to this crate changes this line,
        # and sees that the gate found it.
        self.assertEqual(one.test_programs("gefe-core"), [["--lib"], ["--test", "public_types"]])

    def test_the_workspace_is_asked_once_for_the_test_programs_of_all_packages(self):
        one = Recorded("miri", gate.ROOT)
        answer = {"workspace_members": ["a 0.1.0"],
                  "packages": [{"id": "a 0.1.0", "name": "a", "targets": [{"kind": ["lib"], "name": "a", "test": True}]}]}
        with mock.patch.object(gate.Gate, "workspace", return_value=answer) as asked:
            for _ in range(3):
                self.assertEqual(gate.Gate.test_programs(one, "a"), [["--lib"]])
        self.assertEqual(asked.call_count, 1)

    def test_the_second_list_call_of_a_program_that_builds_fails_the_gate(self):
        built = "   Compiling gefe-core v0.1.0-dev (/somewhere/crates/gefe-core)\n" + listing([])
        one = self.gate_with({"gefe-math": ["a"], "gefe-core": ["b"]}, lists={("gefe-core", True): (0, built)})
        said, error = self.run_it(one)
        self.assertIn("the list of the ignored tests of %s -p gefe-core --lib built something again"
                      % gate.MIRI_TARGETS[0], error)
        # The tests of the program before it ran, and none of this one.
        self.assertEqual([name for _, _, name in self.exact(one)], ["a"])
        # The first list call of a program builds it: the fixture answers every such call with a line of a
        # build, here and in every other test of this class, and that fails nothing.
        self.assertTrue(gate.built_again(listing([]).join(["   Compiling a-package\n", ""])))

    def test_an_ignored_pinned_run_fails_the_gate_whatever_else_passed(self):
        one = self.gate_with({"joint-tests": ["pinned::slow"]}, ignored=["pinned::slow"], pinned_files=1)
        _, error = self.run_it(one)
        self.assertIn("1 pinned runs are ignored under the interpreter", error)
        # As many pass as there are files, and one more is ignored: that fails too.
        one = self.gate_with({"joint-tests": ["pinned::run", "pinned::slow"]}, ignored=["pinned::slow"],
                             pinned_files=1)
        _, error = self.run_it(one)
        self.assertIn("1 pinned runs are ignored under the interpreter", error)

    def test_a_pinned_file_in_a_folder_below_is_a_pinned_file(self):
        one = self.gate_with({"joint-tests": ["other"]})
        put(one.root, "joint-tests/pinned/of_a_unit/1.json", "{}\n")
        _, error = self.run_it(one)
        self.assertIn("holds 1 pinned files", error)

    def test_the_gate_runs_every_target_or_the_one_that_was_asked_for(self):
        tests = {"gefe-core": ["a"], "gefe-math": ["b"]}
        one = self.gate_with(tests)
        self.assertEqual(one.targets, gate.MIRI_TARGETS)
        # A gate keeps the targets that it is made with.
        for targets in ((gate.MIRI_TARGETS[0],), (gate.MIRI_TARGETS[1],), gate.MIRI_TARGETS):
            self.assertEqual(gate.Gate("miri", root=one.root, targets=targets).targets, targets)
            self.assertEqual(gate.Gate("miri", root=one.root, targets=list(targets)).targets, targets)
        self.assertEqual(gate.Gate("miri", root=one.root).targets, gate.MIRI_TARGETS)
        _, error = self.run_it(one)
        self.assertIsNone(error)
        self.assertEqual({one.target_of(command) for command in one.commands}, set(gate.MIRI_TARGETS))
        for target in gate.MIRI_TARGETS:
            one = self.gate_with(tests)
            one.targets = (target,)
            _, error = self.run_it(one)
            self.assertIsNone(error)
            # Every call, of the tests and of the examples of the documentation alike.
            self.assertEqual({one.target_of(command) for command in one.commands}, {target})
            self.assertEqual(self.exact(one), [(target, "gefe-math", "b"), (target, "gefe-core", "a")])
            notes = " | ".join(one.notes)
            self.assertIn("%s: 2 tests passed" % target, notes)
            for other in set(gate.MIRI_TARGETS) - {target}:
                self.assertNotIn(other, notes)

    def test_a_target_is_asked_for_on_the_command_line_and_is_one_that_the_gate_knows(self):
        made = []

        class Kept(gate.Gate):
            def __init__(self, name, **options):
                made.append((name, options["targets"]))
                raise gate.Failed("made, and not run")

        said = io.StringIO()

        def ends(arguments):
            with contextlib.redirect_stdout(said), contextlib.redirect_stderr(io.StringIO()), \
                    mock.patch.object(gate, "Gate", Kept):
                try:
                    return gate.main(arguments)
                except SystemExit as ended:
                    return "refused: %s" % ended.code
        for target in gate.MIRI_TARGETS:
            self.assertEqual(ends(["miri", "--ci", "--target=%s" % target]), 2)
            self.assertEqual(ends(["miri", "--target", target]), 2)
            self.assertEqual(made, [("miri", (target,))] * 2)
            made.clear()
        self.assertEqual(ends(["miri"]), 2)
        self.assertEqual(made, [("miri", gate.MIRI_TARGETS)])
        made.clear()
        for arguments in (["miri", "--target=x86_64-unknown-linux-gnu"], ["miri", "--target="], ["miri", "--target"],
                          ["miri", "--target=%s" % ",".join(gate.MIRI_TARGETS)]):
            self.assertEqual(ends(arguments), "refused: 2", arguments)
        # It is an option of this gate, and of no other.
        others = [name for name in gate.GATES if name != "miri"] + ["versions"]
        self.assertGreater(len(others), 10)
        for name in others:
            self.assertEqual(ends([name, "--target=%s" % gate.MIRI_TARGETS[0]]), "refused: 2", name)
        self.assertEqual(made, [])
        # Twice: the second would win in silence, and the first would not run.
        for first, second in ((0, 1), (1, 0), (0, 0)):
            said.seek(0)
            said.truncate()
            for more in ([], ["--ci"], ["--offline"]):
                said.seek(0)
                said.truncate()
                self.assertEqual(ends(["miri", "--target=%s" % gate.MIRI_TARGETS[first], *more,
                                       "--target", gate.MIRI_TARGETS[second]]), 2)
                self.assertEqual(said.getvalue(),
                                 "gate miri: `--target` names one target. Without it, each of them runs\n")
        self.assertEqual(made, [])
        self.assertEqual(gate.MIRI_TARGETS, ("s390x-unknown-linux-gnu", "i686-unknown-linux-gnu"))

    def test_the_gate_says_so_where_it_is_started_without_the_guard(self):
        for ci, caller, expected in ((False, {}, True), (False, {gate.heavy.UNDER_GUARD: "1"}, False),
                                     (False, {gate.heavy.UNDER_GUARD: "0"}, True), (True, {}, False)):
            one = self.gate_with({"gefe-core": ["a"]}, ci=ci)
            one.caller = caller
            said, error = self.run_it(one)
            self.assertIsNone(error, said)
            self.assertEqual("started without the guard" in said, expected, (ci, caller))
            if expected:
                self.assertTrue(said.startswith("gate miri: this gate is a heavy run"), said[:80])
                self.assertIn("`python3 tools/heavy.py -- python3 tools/gate.py miri`", said)
        # Where one target was asked for, the command that is named asks for it too.
        for target in gate.MIRI_TARGETS:
            one = self.gate_with({"gefe-core": ["a"]})
            one.targets, one.caller = (target,), {}
            said, error = self.run_it(one)
            self.assertIsNone(error, said)
            self.assertIn("`python3 tools/heavy.py -- python3 tools/gate.py miri --target=%s`" % target, said)
        self.assertEqual(gate.heavy.UNDER_GUARD, "GEFE_UNDER_THE_GUARD")

    def clock_of(self, *runs):
        """A clock for the gate, by which the run for each target in turn takes the given seconds."""
        looks = []
        for number, took in enumerate(runs):
            looks += [100000.0 * number, 100000.0 * number + took]
        return iter(looks).__next__

    def test_a_run_above_its_mark_fails_the_gate_with_ci_and_one_at_its_mark_passes(self):
        first, second = gate.MIRI_TARGETS
        mark = 90 * 60
        for ci in (True, False):
            one = self.gate_with({"gefe-core": ["a"]}, ci=ci)
            one.clock = self.clock_of(mark, mark)
            said, error = self.run_it(one)
            self.assertIsNone(error, said)
            for above, at, targets in ((first, second, (mark + 0.5, mark)), (second, first, (mark, mark + 0.5))):
                one = self.gate_with({"gefe-core": ["a"]}, ci=ci)
                one.clock = self.clock_of(*targets)
                said, error = self.run_it(one)
                self.assertEqual(error, "the run for %s took 5400.5 s, above its mark of 90 minutes" % above
                                 if ci else None, said)
                self.assertIn("the run for %s took 5400.5 s" % above, one.notes)
                self.assertIn("the run for %s took 5400.0 s" % at, one.notes)

    def test_a_test_above_its_mark_fails_the_gate_with_ci_and_one_at_its_mark_passes(self):
        first, second = gate.MIRI_TARGETS
        tests = {"gefe-core": ["a", "b"], "gefe": ["c"], "joint-tests": ["pinned::d"]}
        mark = 30 * 60
        for ci in (True, False):
            one = self.gate_with(tests, ci=ci)
            one.seconds = {"a": mark, "b": mark, "c": mark, "pinned::d": mark}
            said, error = self.run_it(one)
            self.assertIsNone(error, said)
            # A test of a crate, one of the library and a pinned run, for one target each.
            for name, package in (("b", "gefe-core"), ("c", "gefe"), ("pinned::d", "joint-tests")):
                one = self.gate_with(tests, ci=ci)
                one.seconds = {"a": mark, (second, name): mark + 0.5}
                said, error = self.run_it(one)
                self.assertEqual(error, "above the mark of 30 minutes for one test: 1, %s (%s -p %s --lib) at 1800.5 s"
                                 % (name, second, package) if ci else None, said)
                self.assertIn("the longest test took 1800.5 s, %s (%s -p %s --lib)" % (name, second, package),
                              one.notes)

    def test_five_of_the_tests_above_the_mark_are_named_and_all_are_counted(self):
        names = ["t%d" % number for number in range(6)]
        one = self.gate_with({"gefe-core": names}, ci=True)
        one.targets = gate.MIRI_TARGETS[:1]
        one.seconds = {name: 1900.0 for name in names}
        _, error = self.run_it(one)
        self.assertTrue(error.startswith("above the mark of 30 minutes for one test: 6, "), error)
        self.assertEqual(error.count(" at 1900.0 s"), 5)
        self.assertTrue(error.endswith(" and more"), error)

    def test_the_tests_that_failed_and_the_marks_that_were_passed_are_both_named(self):
        one = self.gate_with({"gefe-core": ["a", "b"]}, ci=True, wrote={"a": (101, "")})
        one.targets = gate.MIRI_TARGETS[:1]
        one.clock = self.clock_of(6000.0)
        one.seconds = {"b": 2000.0}
        _, error = self.run_it(one)
        self.assertTrue(error.startswith("1 tests did not pass"), error)
        self.assertIn("; the run for %s took 6000.0 s, above its mark of 90 minutes; above the mark of 30 minutes"
                      % gate.MIRI_TARGETS[0], error)

    def test_the_marks_are_named_with_a_failure_that_ends_the_run_of_a_target(self):
        one = self.gate_with({"gefe-math": ["m"], "gefe-core": ["a"]}, ci=True,
                             lists={("gefe-core", False): (101, "")})
        one.clock = self.clock_of(6000.0)
        one.seconds = {"m": 2000.0}
        _, error = self.run_it(one)
        self.assertIn("ended with status 101; and before that, the run for %s took 6000.0 s, above its mark of 90 "
                      "minutes; above the mark of 30 minutes for one test: 1, m (" % gate.MIRI_TARGETS[0], error)

    def last_line_of(self, one):
        said = io.StringIO()
        with contextlib.redirect_stdout(said), mock.patch.object(gate.child, "run", one.child_run):
            status = one.call()
        return status, said.getvalue().strip().splitlines()[-1]

    def test_the_last_line_names_the_time_of_the_run_and_of_its_longest_test(self):
        first, second = gate.MIRI_TARGETS
        for ci in (True, False):
            for wrote, ended in (({}, 0), ({"b": (101, "")}, 1)):
                one = self.gate_with({"gefe-math": ["a"], "gefe-core": ["b", "c"]}, ci=ci, wrote=wrote)
                one.clock = self.clock_of(12.0, 34.5)
                one.seconds = {(first, "a"): 1.0, (first, "b"): 7.0, (first, "c"): 2.0,
                               (second, "a"): 9.0, (second, "b"): 3.0, (second, "c"): 2.0}
                status, last = self.last_line_of(one)
                self.assertEqual(status, ended, last)
                self.assertIn(" | the run for %s took 12.0 s | the longest test took 7.0 s, b (%s -p gefe-core --lib) | "
                              % (first, first), last)
                self.assertIn(" | the run for %s took 34.5 s | the longest test took 9.0 s, a (%s -p gefe-math --lib) | "
                              % (second, second), last)

    def test_the_last_line_names_the_time_of_a_run_that_ended_before_a_test(self):
        one = self.gate_with({"gefe-math": ["a"]}, lists={("gefe-math", False): (101, "")})
        one.clock = self.clock_of(3.0)
        status, last = self.last_line_of(one)
        self.assertEqual(status, 1, last)
        self.assertIn(" | the run for %s took 3.0 s | no test was timed for %s | " % ((gate.MIRI_TARGETS[0],) * 2), last)

    def test_the_marks_are_two_numbers_and_stand_below_what_ends_a_job_and_a_test(self):
        self.assertEqual(gate.MIRI_RUN_MARK_SECONDS, 90 * 60)
        self.assertEqual(gate.MIRI_TEST_MARK_SECONDS, 30 * 60)
        # The workflow's own limit of the job is held beside the hour in the self-tests of the workflows.
        self.assertGreater(gate.MIRI_TEST_SECONDS, gate.MIRI_TEST_MARK_SECONDS)
        # The time of a run is that of the clock that never goes back.
        self.assertIs(self.gate_with({}).clock, time.monotonic)

    def test_the_tests_of_the_library_run_and_the_examples_of_its_documentation_do_not(self):
        one = self.gate_with({"gefe": ["g"]})
        said, error = self.run_it(one)
        self.assertIsNone(error, said)
        self.assertEqual(self.exact(one), [(target, "gefe", "g") for target in gate.MIRI_TARGETS])
        calls = [c for c in one.commands if "--doc" in c]
        self.assertEqual(len(calls), len(gate.MIRI_TARGETS))
        for call in calls:
            self.assertEqual([call[at + 1] for at, word in enumerate(call) if word == "-p"],
                             ["gefe-math", "gefe-core", "gefe-engine", "gefe-ga"])

    def test_a_workspace_without_the_library_fails_the_gate(self):
        one = self.gate_with({})
        answer = {"workspace_members": [], "packages": []}
        for name in (*gate.CORE_CRATES, "joint-tests"):
            identity = "%s 0.1.0" % name
            answer["workspace_members"].append(identity)
            answer["packages"].append({"id": identity, "name": name,
                                       "targets": [{"kind": ["lib"], "name": name, "test": True}]})
        # The gate's own reading of what cargo says, in the place of the stand-in's.
        one.test_programs = lambda package: gate.Gate.test_programs(one, package)
        with mock.patch.object(gate.Gate, "workspace", return_value=answer):
            _, error = self.run_it(one)
        self.assertEqual(error, "the workspace has no package gefe, so its tests cannot run")

    def test_the_last_line_names_the_largest_memory_of_one_test(self):
        one = self.gate_with({"gefe-math": ["a", "b"], "gefe-core": ["c"]})
        one.peaks = {"a": 5 * 2 ** 20, "b": 7 * 2 ** 20 + 9, "c": 3 * 2 ** 20}
        self.run_it(one)
        self.assertEqual(one.notes[-1], "the largest resident memory of one process of a test: 7 MiB")
        # Also where the gate failed.
        one = self.gate_with({"gefe-math": ["a"]}, wrote={"a": (101, "")})
        one.peaks = {"a": 2 * 2 ** 20}
        self.assertIsNotNone(self.run_it(one)[1])
        self.assertEqual(one.notes[-1], "the largest resident memory of one process of a test: 2 MiB")

    def test_the_names_of_a_list_are_those_of_its_tests_where_its_count_agrees(self):
        listed = ("   Compiling gefe-core\n     Running unittests src/lib.rs\n"
                  "a::b::one: test\na::two: test\nspeed: benchmark\nlast: test\n\n3 tests, 1 benchmark\n")
        self.assertEqual(gate.listed_tests(listed), ["a::b::one", "a::two", "last"])
        self.assertEqual(gate.listed_tests("\n0 tests, 0 benchmarks\n"), [])
        self.assertEqual(gate.listed_tests("one: test\n\n1 test, 0 benchmarks\n"), ["one"])
        for unclear in ("", "a: test\n", "a: test\n\n2 tests, 0 benchmarks\n", ": test\n\n1 test, 0 benchmarks\n",
                        "a: test\n\n1 test, 0 benchmarks\n1 test, 0 benchmarks\n"):
            self.assertIsNone(gate.listed_tests(unclear), unclear)

    def test_a_pinned_run_is_a_test_of_a_module_named_for_them(self):
        for name in ("pinned::run", "a::pinned::run", "pinned::deeper::run"):
            self.assertTrue(gate.is_pinned_run(name), name)
        for name in ("unpinned::run", "pinned", "a::pinned", "pinned_runs::run", "run"):
            self.assertFalse(gate.is_pinned_run(name), name)


if __name__ == "__main__":
    unittest.main()
