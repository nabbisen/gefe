"""Self-tests of gate.py: what holds for every gate, the gate before a push, the fresh pass.

The tests run the gates on a small workspace in a temporary folder, and never
on this repository: a gate that tested itself by running itself would not end.
"""
import contextlib
import io
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE / "checks"))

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

# A line that does not compile where a flag of the caller reaches the build.
CALLER_FLAG = '//! A fixture.\n#[cfg(caller_flag)]\ncompile_error!("a flag of the caller reached the build");\n'


def workspace(folder, versions=None):
    """A repository with a small workspace, its lock file and the versions of this repository."""
    root = fixtures.repository(fixtures.write(folder, fixtures.base()))
    (root / "tools").mkdir()
    text = (HERE / "versions").read_text(encoding="utf-8")
    (root / "tools" / "versions").write_text(versions(text) if versions else text, encoding="utf-8")
    (root / ".gitignore").write_text("target\n", encoding="utf-8")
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
                    "PYTHONDONTWRITEBYTECODE", "CARGO_BUILD_JOBS", "RUST_TEST_THREADS"}
        self.assertLessEqual(set(env), passed | set_here)
        self.assertEqual(env["PATH"], "/somewhere/bin")

    def test_no_setting_of_the_caller_changes_a_build(self):
        env = gate.environment(self.CALLER, "1.100.1", jobs=4, offline=False, root=pathlib.Path("/repository"))
        for name in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTDOCFLAGS", "RUSTC_WRAPPER", "RUSTC",
                     "CARGO_TARGET_DIR", "PROPTEST_CASES", "PROPTEST_RNG_SEED", "CARGO_INCREMENTAL",
                     "CARGO_PROFILE_RELEASE_LTO", "RUST_BACKTRACE", "CI", "MIRIFLAGS"):
            self.assertNotIn(name, env)
        self.assertEqual(env["RUSTUP_TOOLCHAIN"], "1.100.1")
        self.assertEqual(env["CARGO_BUILD_JOBS"], "4")
        self.assertEqual(env["RUST_TEST_THREADS"], "4")
        self.assertEqual(pathlib.Path(env["CLIPPY_CONF_DIR"]), pathlib.Path("/repository"))
        self.assertEqual(env["RUSTUP_AUTO_INSTALL"], "0")

    def test_offline_is_asked_for_and_not_found_in_the_environment(self):
        caller = dict(self.CALLER, CARGO_NET_OFFLINE="true")
        self.assertNotIn("CARGO_NET_OFFLINE", gate.environment(caller, "1.100.1", jobs=None, offline=False,
                                                               root=pathlib.Path("/repository")))
        self.assertEqual(gate.environment(self.CALLER, "1.100.1", jobs=None, offline=True,
                                          root=pathlib.Path("/repository"))["CARGO_NET_OFFLINE"], "true")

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
        self.assertEqual(self.changed("crates/gefe-ga/src/lib.rs"), ({"gefe-ga", "joint-tests"}, False))
        self.assertEqual(self.changed("crates/gefe-core/src/rng.rs"),
                         ({"gefe-core", "gefe-engine", "gefe-ga", "joint-tests"}, False))
        self.assertEqual(self.changed("crates/gefe-math/src/sqrt.rs")[0], self.ALL)

    def test_a_package_that_nothing_depends_on_changes_alone(self):
        self.assertEqual(self.changed("joint-tests/pinned/onemax.txt"), ({"joint-tests"}, False))
        self.assertEqual(self.changed("benches/src/lib.rs"), ({"benches"}, False))

    def test_a_manifest_of_a_package_changes_it_and_asks_for_the_check_of_the_dependencies(self):
        self.assertEqual(self.changed("crates/gefe-ga/Cargo.toml"), ({"gefe-ga", "joint-tests"}, True))

    def test_anything_under_tools_changes_every_package(self):
        self.assertEqual(self.changed("tools/gate.py"), (self.ALL, False))
        self.assertEqual(self.changed("tools/checks/manifests.py")[0], self.ALL)
        self.assertEqual(self.changed("tools/versions")[0], self.ALL)

    def test_a_file_of_the_workspace_changes_every_package(self):
        for path in ("Cargo.toml", "Cargo.lock", "clippy.toml", "deny.toml", ".gitattributes", ".gitignore",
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

    def test_a_change_to_a_document_runs_the_gates_of_the_whole(self):
        put(self.root, "docs/src/page.md", "A page.\n")
        fixtures.commit(self.root, "a page")
        self.assertEqual(plan(self.root), [("fmt", None), ("rules", None), ("docs", None)])

    def test_a_changed_package_is_linted_and_tested_with_what_depends_on_it(self):
        put(self.root, "crates/gefe-ga/src/lib.rs", "//! Changed.\n")
        fixtures.commit(self.root, "a change")
        self.assertEqual(plan(self.root), [("fmt", None), ("rules", None), ("docs", None),
                                           ("lint", ["gefe-ga", "joint-tests"]),
                                           ("test", ["gefe-ga", "joint-tests"]), ("nostd", None)])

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
        self.assertIn(("test", ["benches", "gefe-ga", "joint-tests"]), plan(self.root))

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
        self.assertEqual(said.count("test fresh_pass::the_fresh_pass_ran ... ok"), 2, said)
        self.assertIn("fresh seeds", said.strip().splitlines()[-1])
        # Without the flag the marker does not exist, and the gate does not ask for it.
        status, said = call("test", self.root)
        self.assertEqual(status, 0, said)
        self.assertNotIn("the_fresh_pass_ran", said)

    def test_the_marker_in_another_package_does_not_count(self):
        put(self.root, "benches/src/lib.rs", MARKER.replace("fn the_fresh_pass_ran", "fn another_test"))
        fixtures.commit(self.root, "another test under the flag")
        status, said = call("test", self.root, fresh=True)
        self.assertEqual(status, 1, said)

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
        with tempfile.TemporaryDirectory() as folder:
            root = fixtures.repository(fixtures.write(folder, packages))
            put(root, "tools/versions", (HERE / "versions").read_text(encoding="utf-8"))
            fixtures.lock(root)
            fixtures.commit(root, "a workspace without one of the four crates")
            status, said = call("nostd", root)
        self.assertEqual(status, 1, said)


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
}
"""

    def run_with(self, fails):
        with tempfile.TemporaryDirectory() as folder:
            root = workspace(folder)
            put(root, "joint-tests/src/bin/stress.rs",
                self.PROGRAM + 'const FAILS: &str = "%s";\n' % fails)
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


if __name__ == "__main__":
    unittest.main()
