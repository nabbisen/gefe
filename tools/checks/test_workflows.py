"""Self-tests of the check of the workflows."""
import pathlib
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import workflows  # noqa: E402

COMMIT = "0123456789abcdef0123456789abcdef01234567"

# A workflow of the kind that gefe uses, which the check accepts. Each test
# below changes one thing in it.
GOOD = """\
# Every push: the gates of each platform, and the gates that run once.
name: push

on:
  push:
  pull_request:
  workflow_dispatch:

permissions:
  contents: read

defaults:
  run:
    shell: bash

jobs:
  platform:
    strategy:
      fail-fast: false
      matrix:
        os: [ubuntu-24.04, macos-15, windows-2025]
        gate: [lint, test, msrv, rules]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@COMMIT # the version of the action is said here, in a comment: v9.9.9
        with:
          fetch-depth: 0
      - name: The toolchain of the gates
        run: |
          rustup toolchain install "$(python3 tools/gate.py versions rust)" --profile minimal --component clippy,rustfmt --no-self-update
          rustup toolchain install "$(python3 tools/gate.py versions msrv)" --profile minimal --no-self-update
      - uses: actions/cache@COMMIT
        with:
          path: target
          key: ${{ runner.os }}-${{ hashFiles('Cargo.lock', 'tools/versions') }}
      - name: The gate
        run: python3 tools/gate.py ${{ matrix.gate }} --ci
  once:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@COMMIT
      - run: rustup toolchain install "$(python3 tools/gate.py versions rust)" --profile minimal --component rustfmt
      - run: rustup target add thumbv7em-none-eabihf --toolchain "$(python3 tools/gate.py versions rust)"
      - run: rustup component add miri rust-src --toolchain "$(python3 tools/gate.py versions nightly)"
      - run: cargo install --locked cargo-deny --version "$(python3 tools/gate.py versions cargo-deny)"
      - run: python3 tools/gate.py fmt --ci
      - run: python3 tools/gate.py test --fresh --ci
""".replace("COMMIT", COMMIT)


def found(text):
    return workflows.problems_of(text)


def changed(old, new):
    assert GOOD.count(old) >= 1, old
    return GOOD.replace(old, new, 1)


# trace: TH-49
class Workflows(unittest.TestCase):
    def one(self, text, *words):
        problems = found(text)
        self.assertEqual(len(problems), 1, problems)
        for word in words:
            self.assertIn(word, problems[0])

    def test_a_workflow_of_the_kind_that_gefe_uses_is_accepted(self):
        self.assertEqual(found(GOOD), [])

    # 1. Actions.

    def test_an_action_that_is_named_by_a_tag_is_refused(self):
        self.one(changed("actions/checkout@" + COMMIT, "actions/checkout@v4"), "actions/checkout@v4",
                 "pinned to a commit")

    def test_an_action_that_is_named_by_a_branch_is_refused(self):
        self.one(changed("actions/cache@" + COMMIT, "actions/cache@main"), "actions/cache@main")

    def test_an_action_that_is_named_by_a_short_commit_is_refused(self):
        self.one(changed("actions/cache@" + COMMIT, "actions/cache@" + COMMIT[:12]), "pinned to a commit")

    def test_an_action_of_somebody_else_is_refused_also_when_it_is_pinned(self):
        self.one(changed("actions/cache@" + COMMIT, "someone/cache@" + COMMIT), "someone/cache", "of the host")

    def test_a_step_that_runs_a_container_is_refused(self):
        self.one(changed("actions/cache@" + COMMIT, "docker://alpine"), "docker://alpine")

    # 2. The token, and secrets.

    def test_a_workflow_without_its_permissions_is_refused(self):
        self.one(changed("permissions:\n  contents: read\n\n", ""), "does not begin with `permissions:`")

    def test_a_token_that_may_write_is_refused(self):
        self.one(changed("  contents: read\n", "  contents: write\n"), "permissions")

    def test_a_second_permission_is_refused(self):
        self.one(changed("  contents: read\n", "  contents: read\n  packages: write\n"), "permissions")

    def test_a_job_that_gives_itself_more_is_refused(self):
        self.one(changed("  once:\n    runs-on: ubuntu-24.04\n",
                         "  once:\n    permissions:\n      contents: write\n    runs-on: ubuntu-24.04\n"),
                 "jobs/once", "more than `contents: read`")

    def test_a_secret_is_refused(self):
        self.one(changed("          path: target\n", "          path: target\n          token: ${{ secrets.TOKEN }}\n"),
                 "a secret is used")

    def test_a_trigger_that_runs_code_from_outside_with_rights_is_refused(self):
        self.one(changed("  pull_request:\n", "  pull_request_target:\n"), "pull_request_target")

    # 3. Runners.

    def test_a_runner_that_is_named_as_the_latest_is_refused(self):
        self.one(changed("    runs-on: ubuntu-24.04\n", "    runs-on: ubuntu-latest\n"), "ubuntu-latest",
                 "not named by its version")

    def test_a_runner_of_the_matrix_that_is_named_as_the_latest_is_refused(self):
        self.one(changed("macos-15", "macos-latest"), "macos-latest", "not named by its version")

    def test_a_runner_from_a_matrix_that_has_no_such_list_is_refused(self):
        problems = found(changed("${{ matrix.os }}", "${{ matrix.system }}"))
        # The list `os` names no runner any more, so its numbers are versions that a workflow states.
        self.assertEqual(len(problems), 2, problems)
        self.assertIn("the runner is `matrix.system`, and the matrix has no such list", problems[0])
        self.assertIn("`ubuntu-24.04` states a version", problems[1])

    def test_a_runner_that_is_a_list_of_labels_is_refused(self):
        self.one(changed("    runs-on: ubuntu-24.04\n", "    runs-on: [self-hosted, linux]\n"), "names no runner")

    # 4. Versions.

    def test_a_toolchain_that_is_installed_by_its_number_is_refused(self):
        problems = found(changed('rustup toolchain install "$(python3 tools/gate.py versions msrv)"',
                                 "rustup toolchain install 1.89.0"))
        self.assertEqual(len(problems), 2, problems)
        self.assertTrue(any("states a version (`1.89`)" in p for p in problems), problems)
        self.assertTrue(any("installed at the version of tools/versions" in p for p in problems), problems)

    def test_a_toolchain_that_is_installed_by_the_name_of_its_channel_is_refused(self):
        problems = found(changed('rustup toolchain install "$(python3 tools/gate.py versions msrv)"',
                                 "rustup toolchain install stable"))
        self.assertTrue(any("states a version (`stable`)" in p for p in problems), problems)

    def test_a_tool_that_is_installed_at_a_number_is_refused(self):
        problems = found(changed('--version "$(python3 tools/gate.py versions cargo-deny)"', "--version 0.20.2"))
        self.assertTrue(any("states a version (`0.20`)" in p for p in problems), problems)
        self.assertTrue(any("at the version of tools/versions" in p for p in problems), problems)

    def test_a_version_in_the_input_of_an_action_is_refused(self):
        self.one(changed("          path: target\n", "          path: target\n          toolchain: 1.100.1\n"),
                 "states a version")

    def test_a_tool_that_is_installed_without_its_lock_file_is_refused(self):
        self.one(changed("cargo install --locked cargo-deny", "cargo install cargo-deny"), "--locked")

    def test_a_tool_that_is_installed_at_no_version_is_refused(self):
        self.one(changed(' --version "$(python3 tools/gate.py versions cargo-deny)"', ""),
                 "at the version of tools/versions")

    def test_a_component_for_a_toolchain_that_is_not_named_is_refused(self):
        self.one(changed(' --toolchain "$(python3 tools/gate.py versions nightly)"', ""), "names no toolchain")

    # 5. A workflow contains no check of its own.

    def test_a_step_that_checks_something_without_the_gate_is_refused(self):
        self.one(changed("python3 tools/gate.py fmt --ci", "cargo fmt --all --check"), "cargo fmt",
                 "no check of its own")

    def test_a_step_that_runs_the_tests_itself_is_refused(self):
        self.one(changed("python3 tools/gate.py test --fresh --ci", "cargo test --workspace"), "cargo test",
                 "no check of its own")

    def test_a_second_command_behind_a_gate_is_refused(self):
        self.one(changed("python3 tools/gate.py fmt --ci", "python3 tools/gate.py fmt --ci && cargo test"),
                 "&&", "nothing of the shell")

    def test_a_gate_whose_failure_is_swallowed_is_refused(self):
        self.one(changed("python3 tools/gate.py fmt --ci", "python3 tools/gate.py fmt --ci || true"), "||")

    def test_a_foreign_line_among_the_lines_of_a_step_is_refused(self):
        self.one(changed("--no-self-update\n          rustup", "--no-self-update\n          curl example.invalid\n          rustup"),
                 "curl", "no check of its own")

    def test_a_script_of_another_kind_is_refused(self):
        self.one(changed("python3 tools/gate.py fmt --ci", "python3 tools/other.py"), "no check of its own")

    def test_a_step_with_a_shell_of_its_own_is_refused(self):
        self.one(changed("      - run: python3 tools/gate.py fmt --ci\n",
                         "      - run: python3 tools/gate.py fmt --ci\n        shell: python\n"), "a shell of its own")

    def test_a_job_that_calls_another_workflow_is_refused(self):
        text = GOOD + "  other:\n    uses: ./.github/workflows/other.yml\n"
        self.one(text, "calls another workflow")

    # What cannot be read is refused.

    def test_a_tab_is_refused(self):
        self.one(changed("    runs-on: ubuntu-24.04\n", "\truns-on: ubuntu-24.04\n"), "cannot be read", "a tab")

    def test_an_anchor_is_refused(self):
        self.one(changed("    runs-on: ubuntu-24.04\n", "    runs-on: &runner ubuntu-24.04\n"), "cannot be read")

    def test_a_mapping_in_braces_is_refused(self):
        self.one(changed("permissions:\n  contents: read\n", "permissions: {contents: read}\n"), "cannot be read")

    def test_a_folded_text_is_refused(self):
        self.one(changed("        run: python3 tools/gate.py ${{ matrix.gate }} --ci\n",
                         "        run: >\n          python3 tools/gate.py lint\n"), "cannot be read")

    def test_a_key_twice_is_refused(self):
        self.one(changed("permissions:\n  contents: read\n", "permissions:\n  contents: read\npermissions:\n  contents: write\n"),
                 "cannot be read", "twice")

    def test_an_empty_file_is_refused(self):
        self.one("# nothing\n", "cannot be read")

    # The folder.

    def test_a_folder_without_workflows_is_accepted(self):
        with tempfile.TemporaryDirectory() as folder:
            self.assertEqual(workflows.problems(folder), [])

    def test_the_files_of_the_folder_are_read(self):
        with tempfile.TemporaryDirectory() as folder:
            where = pathlib.Path(folder) / ".github" / "workflows"
            where.mkdir(parents=True)
            (where / "push.yml").write_text(GOOD, encoding="utf-8")
            self.assertEqual(workflows.problems(folder), [])
            (where / "weekly.yml").write_text(changed("macos-15", "macos-latest"), encoding="utf-8")
            (where / "notes.txt").write_text("not a workflow\n", encoding="utf-8")
            problems = workflows.problems(folder)
        self.assertEqual(len(problems), 2, problems)
        self.assertTrue(problems[0].startswith("notes.txt:"), problems)
        self.assertTrue(problems[1].startswith("weekly.yml:"), problems)


if __name__ == "__main__":
    unittest.main()
