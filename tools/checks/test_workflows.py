"""Self-tests of the check of the workflows."""
import contextlib
import io
import itertools
import os
import pathlib
import re
import sys
import tempfile
import tomllib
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
          persist-credentials: false
      - name: The toolchain of the gates
        run: |
          rustup toolchain install "$(python3 tools/gate.py versions rust)" --profile minimal --component clippy,rustfmt --no-self-update
          rustup toolchain install "$(python3 tools/gate.py versions msrv)" --profile minimal --no-self-update
      - name: The gate
        run: python3 tools/gate.py ${{ matrix.gate }} --ci
  once:
    runs-on: ubuntu-24.04
    timeout-minutes: 60
    steps:
      - uses: actions/checkout@COMMIT
        with:
          persist-credentials: false
      - run: rustup toolchain install "$(python3 tools/gate.py versions rust)" --profile minimal --component rustfmt
      - run: rustup toolchain install "$(python3 tools/gate.py versions nightly)" --profile minimal --component miri,rust-src --target thumbv7em-none-eabihf
      - run: cargo install --locked cargo-deny --version "$(python3 tools/gate.py versions cargo-deny)"
      - run: python3 tools/gate.py fmt --ci
      - run: python3 tools/gate.py test --fresh --ci
""".replace("COMMIT", COMMIT)


# The commit of the fixtures is no commit of an action. The table of the check
# names it for the time of these tests, and the real table is held by a test
# of its own below.
REAL_COMMITS = {action: dict(commits) for action, commits in workflows.COMMITS.items()}
workflows.COMMITS["actions/checkout"] = {COMMIT: "v9.9.9"}
# The runners of the fixtures are other names than the real ones, so that a
# test cannot pass by a name of the real table.
REAL_RUNNERS = tuple(workflows.RUNNERS)
workflows.RUNNERS = ("ubuntu-24.04", "macos-15", "windows-2025")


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
        self.one(changed("actions/checkout@" + COMMIT, "actions/checkout@main"), "actions/checkout@main")

    def test_an_action_that_is_named_by_a_short_commit_is_refused(self):
        self.one(changed("actions/checkout@" + COMMIT, "actions/checkout@" + COMMIT[:12]), "pinned to a commit")

    def test_an_action_of_somebody_else_is_refused_also_when_it_is_pinned(self):
        self.one(changed("actions/checkout@" + COMMIT, "someone/checkout@" + COMMIT), "someone/checkout", "of the host")

    def test_a_step_that_runs_a_container_is_refused(self):
        self.one(changed("actions/checkout@" + COMMIT, "docker://alpine"), "docker://alpine")

    # 2. The token, and secrets.

    def test_a_workflow_without_its_permissions_is_refused(self):
        self.one(changed("permissions:\n  contents: read\n\n", ""), "does not begin with `permissions:`")

    def test_a_token_that_may_write_is_refused(self):
        self.one(changed("  contents: read\n", "  contents: write\n"), "permissions")

    def test_a_second_permission_is_refused(self):
        self.one(changed("  contents: read\n", "  contents: read\n  packages: write\n"), "permissions")

    def test_a_job_that_gives_itself_more_is_refused(self):
        problems = found(changed("  once:\n    runs-on: ubuntu-24.04\n",
                                 "  once:\n    permissions:\n      contents: write\n    runs-on: ubuntu-24.04\n"))
        self.assertEqual(len(problems), 2, problems)
        self.assertIn("jobs/once: `permissions` gives the token more than `contents: read`", problems[0])
        self.assertIn("job once: the key `permissions`", problems[1])

    def test_a_job_with_rights_of_its_own_is_refused_even_where_they_are_the_same(self):
        self.one(changed("  once:\n    runs-on: ubuntu-24.04\n",
                         "  once:\n    permissions:\n      contents: read\n    runs-on: ubuntu-24.04\n"),
                 "job once: the key `permissions`")

    def test_a_job_that_waits_for_another_is_refused(self):
        # The service skips a job whose need failed, and a skipped job is not a failed one.
        self.one(changed(ONCE, ONCE + "    needs: platform\n"), "job once: the key `needs`")

    def test_a_limit_on_the_jobs_of_a_matrix_is_refused(self):
        self.one(changed("      fail-fast: false\n", "      fail-fast: false\n      max-parallel: 1\n"),
                 "the key `max-parallel`")

    def test_a_secret_is_refused(self):
        problems = found(changed("name: push\n", "name: push with ${{ secrets.TOKEN }}\n"))
        self.assertEqual(len(problems), 2, problems)
        self.assertIn("a secret is used", problems[0])
        self.assertIn("the expression `${{ secrets.TOKEN }}` reads something else", problems[1])

    def test_a_secret_is_refused_however_it_is_written(self):
        # The host reads the names of an expression without regard to their case.
        for written in ("SECRETS.TOKEN", "Secrets.Token", "secrets['TOKEN']"):
            problems = found(changed("name: push\n", "name: push with ${{ %s }}\n" % written))
            self.assertTrue(any("a secret is used" in p for p in problems), (written, problems))

    def test_the_token_of_the_run_is_refused_in_an_expression(self):
        self.one(changed("name: push\n", "name: push with ${{ github.token }}\n"),
                 "the expression `${{ github.token }}` reads something else")
        self.one(changed("name: push\n", "name: push by ${{ github.actor }}\n"),
                 "the expression `${{ github.actor }}` reads something else")
        self.one(changed("name: push\n", "name: push on ${{ runner.arch }}\n"),
                 "the expression `${{ runner.arch }}` reads something else")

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
        # The list `os` names no runner any more: nothing uses it, and its numbers are versions that
        # a workflow states.
        self.assertEqual(len(problems), 3, problems)
        self.assertIn("the runner is `matrix.system`, and the matrix has no such list", problems[0])
        self.assertIn("`matrix.os` is used by no step", problems[1])
        self.assertIn("`ubuntu-24.04` states a version", problems[2])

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
        self.assertEqual(len(problems), 2, problems)
        self.assertTrue(any("states a version (`0.20`)" in p for p in problems), problems)
        self.assertTrue(any('--version "$(python3 tools/gate.py versions NAME)"`, and with nothing else' in p
                            for p in problems), problems)

    def test_a_version_in_the_input_of_an_action_is_refused(self):
        problems = found(changed("          fetch-depth: 0\n", "          fetch-depth: 0\n          toolchain: 1.100.1\n"))
        self.assertEqual(len(problems), 2, problems)
        self.assertIn("`toolchain` is no setting of `actions/checkout`", problems[0])
        self.assertIn("states a version", problems[1])

    def test_a_version_in_a_name_is_refused(self):
        self.one(changed("      - name: The gate\n", "      - name: The gate, with Rust 1.89\n"), "states a version (`1.89`)")

    def test_a_tool_that_is_installed_without_its_lock_file_is_refused(self):
        self.one(changed("cargo install --locked cargo-deny", "cargo install cargo-deny"), "--locked")

    def test_a_tool_that_is_installed_at_no_version_is_refused(self):
        self.one(changed(' --version "$(python3 tools/gate.py versions cargo-deny)"', ""),
                 '--version "$(python3 tools/gate.py versions NAME)"`, and with nothing else')

    def test_a_component_or_a_target_is_added_with_its_toolchain_and_in_no_command_of_its_own(self):
        for line in ('rustup target add thumbv7em-none-eabihf --toolchain "$(python3 tools/gate.py versions rust)"',
                     'rustup component add miri rust-src --toolchain "$(python3 tools/gate.py versions nightly)"',
                     "rustup target add thumbv7em-none-eabihf", "rustup component add miri"):
            with self.subTest(line):
                self.one(changed(LAST, "      - run: %s\n" % line), "A workflow contains no check of its own")

    def test_python_is_called_by_one_name(self):
        self.one(changed("python3 tools/gate.py fmt --ci", "python tools/gate.py fmt --ci"),
                 "A workflow contains no check of its own")
        self.one(changed('"$(python3 tools/gate.py versions cargo-deny)"', '"$(python tools/gate.py versions cargo-deny)"'),
                 "a tool is installed as")

    # 5. A workflow contains no check of its own.

    def test_a_step_that_checks_something_without_the_gate_is_refused(self):
        self.one(changed("python3 tools/gate.py fmt --ci", "cargo fmt --all --check"), "cargo fmt",
                 "no check of its own")

    def test_a_step_that_runs_the_tests_itself_is_refused(self):
        self.one(changed("python3 tools/gate.py test --fresh --ci", "cargo test --workspace"), "cargo test",
                 "no check of its own")

    def test_a_second_command_behind_a_gate_is_refused(self):
        self.one(changed("python3 tools/gate.py fmt --ci", "python3 tools/gate.py fmt --ci && cargo test"),
                 "`&&` is no option of the gate `fmt`")

    def test_a_gate_whose_failure_is_swallowed_is_refused(self):
        self.one(changed("python3 tools/gate.py fmt --ci", "python3 tools/gate.py fmt --ci || true"), "||")

    def test_a_foreign_line_among_the_lines_of_a_step_is_refused(self):
        self.one(changed("--no-self-update\n          rustup", "--no-self-update\n          curl example.invalid\n          rustup"),
                 "curl", "no check of its own")

    def test_a_script_of_another_kind_is_refused(self):
        self.one(changed("python3 tools/gate.py fmt --ci", "python3 tools/other.py"), "no check of its own")

    def test_a_step_with_a_shell_of_its_own_is_refused(self):
        self.one(changed("      - run: python3 tools/gate.py fmt --ci\n",
                         "      - run: python3 tools/gate.py fmt --ci\n        shell: python\n"),
                 "the key `shell` is not one that a workflow of gefe may hold here")

    def test_a_job_that_calls_another_workflow_is_refused(self):
        text = GOOD + "  other:\n    uses: someone/else/.github/workflows/other.yml@main\n"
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
            (where / "second.yml").write_text(changed("macos-15", "macos-latest"), encoding="utf-8")
            (where / "notes.txt").write_text("not a workflow\n", encoding="utf-8")
            problems = workflows.problems(folder)
        self.assertEqual(len(problems), 2, problems)
        self.assertTrue(problems[0].startswith("notes.txt:"), problems)
        self.assertTrue(problems[1].startswith("second.yml:"), problems)


GATE = "      - name: The gate\n        run: python3 tools/gate.py ${{ matrix.gate }} --ci\n"
LAST = "      - run: python3 tools/gate.py test --fresh --ci\n"
ONCE = "  once:\n    runs-on: ubuntu-24.04\n"

# A job as the long gates have it: the notice of the newest compiler, which may fail.
NOTICE = """\
  latest:
    runs-on: ubuntu-24.04
    continue-on-error: true
    steps:
      - uses: actions/checkout@COMMIT
        with:
          persist-credentials: false
      - run: python3 tools/gate.py latest --ci
""".replace("COMMIT", COMMIT)


# trace: TH-49
class OnlyWhatIsNamed(unittest.TestCase):
    """A workflow holds what the lists of the check name, and nothing else.

    Each test is one way in which a workflow could run code of its own, hide
    a failure, or take what it runs from elsewhere.
    """

    def one(self, text, *words):
        problems = found(text)
        self.assertEqual(len(problems), 1, problems)
        for word in words:
            self.assertIn(word, problems[0])

    def some(self, text, *words):
        problems = found(text)
        self.assertTrue(problems, "accepted")
        for word in words:
            self.assertTrue(any(word in p for p in problems), (word, problems))

    # A value of the matrix is pasted into a line before the shell reads it.

    def test_a_value_of_the_matrix_that_swallows_a_failure_is_refused(self):
        # In a list of lines, where a value may stand in quotes.
        self.some(changed("        gate: [lint, test, msrv, rules]\n",
                          '        gate:\n          - "lint || true"\n          - test\n'),
                  "`matrix.gate` is no list of plain values")
        # In a list in brackets an item is a plain word, and the reader refuses any other.
        self.one(changed("gate: [lint, test, msrv, rules]", 'gate: ["lint || true", test]'),
                 "an item of a list in brackets that is no plain word")

    def test_a_value_of_the_matrix_that_is_no_gate_is_refused(self):
        self.one(changed("gate: [lint, test, msrv, rules]", "gate: [lint, test, versions]"),
                 "as `python3 tools/gate.py versions --ci`", "it calls no gate that a workflow may call")

    def test_a_value_of_the_matrix_that_is_another_command_is_refused(self):
        text = changed("gate: [lint, test, msrv, rules]", "tool: [cargo, python3]\n        gate: [lint]")
        text = text.replace("run: python3 tools/gate.py ${{ matrix.gate }} --ci",
                            "run: ${{ matrix.tool }} tools/gate.py ${{ matrix.gate }} --ci")
        self.one(text, "as `cargo tools/gate.py lint --ci`", "neither a call of tools/gate.py nor")

    def test_a_matrix_that_adds_a_combination_outside_its_lists_is_refused(self):
        for key in ("include", "exclude"):
            self.some(changed("        gate: [lint, test, msrv, rules]\n",
                              "        gate: [lint, test, msrv, rules]\n        %s:\n          - os: ubuntu-latest\n" % key),
                      "the matrix holds `%s`" % key)

    def test_a_list_of_the_matrix_that_nothing_uses_is_refused(self):
        self.one(changed("        gate: [lint, test, msrv, rules]\n",
                         "        gate: [lint, test, msrv, rules]\n        spare: [one, two]\n"),
                 "`matrix.spare` is used by no step")

    def test_an_expression_that_is_no_value_of_the_matrix_is_refused_in_a_line(self):
        self.some(changed(LAST, "      - run: python3 tools/gate.py ${{ github.event.head_commit.message }} --ci\n"),
                  "reads something else than a value of the matrix", "an expression that is no value of the matrix")

    # The shell.

    def test_another_shell_for_every_step_is_refused(self):
        for shell in ("pwsh", "\"bash -c 'cargo test || true; exit 0' {0}\"", "sh"):
            self.one(changed("    shell: bash\n", "    shell: %s\n" % shell), "`shell: bash`, and nothing else")

    def test_a_workflow_that_names_no_shell_is_refused(self):
        # On one system the shell of the host reports only the last command of a step.
        self.one(changed("defaults:\n  run:\n    shell: bash\n", ""), "`shell: bash`, and nothing else")

    def test_another_shell_for_one_job_is_refused(self):
        self.one(changed(ONCE, ONCE + "    defaults:\n      run:\n        shell: pwsh\n"),
                 "job once: the key `defaults`")

    def test_another_folder_for_every_step_is_refused(self):
        self.one(changed("    shell: bash\n", "    shell: bash\n    working-directory: elsewhere\n"),
                 "`shell: bash`, and nothing else")

    # Code from elsewhere.

    def test_a_job_in_a_container_is_refused(self):
        self.one(changed(ONCE, ONCE + "    container: someone/image\n"), "the key `container`")

    def test_a_job_with_a_service_is_refused(self):
        self.one(changed(ONCE, ONCE + "    services:\n      database:\n        image: someone/image\n"),
                 "the key `services`")

    def test_an_action_of_the_host_that_is_not_in_the_table_is_refused(self):
        for other in ("github-script", "cache", "setup-python", "upload-artifact"):
            with self.subTest(other):
                self.one(changed("      - uses: actions/checkout@" + COMMIT, "      - uses: actions/%s@%s" % (other, COMMIT)),
                         "`actions/%s` is not an action that a workflow of gefe may use" % other)

    def test_a_copy_of_another_repository_is_refused(self):
        for setting in ("repository: someone/else", "ref: refs/pull/1/head", "token: abc", "path: elsewhere"):
            self.one(changed("          fetch-depth: 0\n", "          fetch-depth: 0\n          %s\n" % setting),
                     "is no setting of `actions/checkout`")

    def test_a_copy_that_keeps_the_token_is_refused(self):
        self.one(changed("          fetch-depth: 0\n          persist-credentials: false\n", "          fetch-depth: 0\n"),
                 "`actions/checkout` needs the setting `persist-credentials`")
        self.one(changed("          persist-credentials: false\n", "          persist-credentials: true\n"),
                 "the setting `persist-credentials` has to be `false`")

    def test_a_commit_that_the_table_does_not_name_for_the_action_is_refused(self):
        # Forty digits alone do not show that a commit is one of the action.
        other = "f" * 40
        self.one(changed("      - uses: actions/checkout@" + COMMIT, "      - uses: actions/checkout@" + other),
                 "the commit of `actions/checkout@%s` is not one that the table of this check names" % other)

    def test_the_table_of_commits_names_only_actions_of_the_table_of_actions(self):
        self.assertEqual(set(REAL_COMMITS), set(workflows.ACTIONS))
        for action, commits in REAL_COMMITS.items():
            for commit, version in commits.items():
                self.assertRegex(commit, r"^[0-9a-f]{40}$", action)
                self.assertRegex(version, r"^v[0-9]+\.[0-9]+\.[0-9]+$", action)

    def test_a_tool_of_another_name_at_the_version_of_a_tool_is_refused(self):
        self.one(changed("cargo install --locked cargo-deny --version", "cargo install --locked another-crate --version"),
                 "`another-crate` is no tool of tools/versions")

    def test_a_tool_at_the_version_of_another_tool_is_refused(self):
        self.one(changed('--version "$(python3 tools/gate.py versions cargo-deny)"',
                         '--version "$(python3 tools/gate.py versions mdbook)"'),
                 "the tool `cargo-deny` is installed at the version of `mdbook`")

    def test_a_tool_from_another_place_is_refused(self):
        for option in ("--path tools", "--registry other", "--git somewhere", "--force"):
            self.one(changed("cargo install --locked cargo-deny --version",
                             "cargo install --locked cargo-deny %s --version" % option), "and with nothing else")

    def test_a_toolchain_from_another_server_is_refused(self):
        # A variable that a tool reads: where a toolchain comes from, what is loaded before a script.
        for variable in ("RUSTUP_DIST_SERVER: https://example.invalid/dist", "BASH_ENV: tools/x.sh",
                         "PYTHONPATH: elsewhere", "RUSTC_WRAPPER: tools/wrapper"):
            self.one(changed("permissions:\n", "env:\n  %s\n\npermissions:\n" % variable),
                     "the workflow: the key `env`")
            self.one(changed(ONCE, ONCE + "    env:\n      %s\n" % variable), "job once: the key `env`")
            self.one(changed(LAST, LAST + "        env:\n          %s\n" % variable), "the key `env`")

    def test_a_toolchain_with_an_option_that_is_not_named_is_refused(self):
        self.one(changed("--profile minimal --component rustfmt", "--profile minimal --component rustfmt --force"),
                 "`--force` is no option that a workflow may give here")
        self.one(changed("--profile minimal --component rustfmt", "--profile complete --component rustfmt"),
                 "the option `--profile` takes minimal")

    def test_a_toolchain_that_is_no_toolchain_of_the_versions_is_refused(self):
        self.one(changed('rustup toolchain install "$(python3 tools/gate.py versions msrv)"',
                         'rustup toolchain install "$(python3 tools/gate.py versions mdbook)"'),
                 "a toolchain is installed at the version of tools/versions")

    # A failure that does not fail the run.

    def test_a_step_that_may_fail_is_refused(self):
        self.one(changed(LAST, LAST + "        continue-on-error: true\n"), "the key `continue-on-error`")

    def test_a_step_that_is_skipped_is_refused(self):
        self.one(changed(LAST, LAST + "        if: false\n"), "the key `if`")

    def test_a_job_that_is_skipped_is_refused(self):
        self.one(changed(ONCE, ONCE + "    if: false\n"), "job once: the key `if`")

    def test_a_job_that_may_fail_is_refused(self):
        self.one(changed(ONCE, ONCE + "    continue-on-error: true\n"),
                 "job once: may fail without failing the run, and calls fmt, test",
                 "Only a job that calls the gate `latest`")

    def test_the_job_of_the_notice_may_fail(self):
        self.assertEqual(found(GOOD + NOTICE), [])

    def test_the_job_of_the_notice_may_not_call_another_gate_too(self):
        self.one(GOOD + NOTICE + "      - run: python3 tools/gate.py test --ci\n",
                 "job latest: may fail without failing the run, and calls latest, test")

    def test_a_gate_that_only_prints_its_help_is_refused(self):
        self.one(changed(LAST, "      - run: python3 tools/gate.py fmt --help --ci\n"),
                 "`--help` is no option of the gate `fmt` in a workflow")

    def test_a_gate_without_the_option_for_a_machine_that_runs_nothing_else_is_refused(self):
        self.one(changed(LAST, "      - run: python3 tools/gate.py test --fresh\n"), "a gate is called with `--ci`")

    def test_an_option_of_another_gate_is_refused(self):
        self.one(changed(LAST, "      - run: python3 tools/gate.py lint --fresh --ci\n"),
                 "`--fresh` is no option of the gate `lint`")

    def test_a_gate_for_a_developers_machine_is_refused(self):
        for name in ("prepush", "mutants", "bench"):
            with self.subTest(name):
                self.one(changed(LAST, "      - run: python3 tools/gate.py %s --ci\n" % name),
                         "it calls no gate that a workflow may call")

    def test_a_tool_for_a_developers_machine_is_refused(self):
        self.one(changed("cargo install --locked cargo-deny --version \"$(python3 tools/gate.py versions cargo-deny)\"",
                         "cargo install --locked cargo-mutants --version \"$(python3 tools/gate.py versions cargo-mutants)\""),
                 "`cargo-mutants` is no tool")

    def test_no_step_keeps_a_cache(self):
        # A cache of built files can make a job report the build of another commit (RFC 001).
        cache = ("      - uses: actions/cache@%s\n        with:\n          path: target\n"
                 "          key: build\n" % COMMIT)
        self.one(changed(LAST, cache + LAST), "`actions/cache` is not an action that a workflow of gefe may use")
        self.assertEqual(list(workflows.ACTIONS), ["actions/checkout"])

    def test_an_expression_reads_a_value_of_the_matrix_and_nothing_else(self):
        for inner in ("runner.os", "hashFiles('Cargo.lock', 'tools/versions')", "github.sha", "matrix", "matrix.os || 1"):
            with self.subTest(inner):
                self.some(changed("name: push\n", "name: push ${{ %s }}\n" % inner),
                          "the expression `${{ %s }}` reads something else than a value of the matrix" % inner)

    def test_the_whole_history_or_the_last_commit_and_nothing_between(self):
        for depth in ("1", "2", "00", "all"):
            with self.subTest(depth):
                self.one(changed("          fetch-depth: 0\n", "          fetch-depth: %s\n" % depth),
                         "the setting `fetch-depth` has to be 0")

    def test_a_component_or_a_target_that_no_list_names_is_refused(self):
        for old, new in (("--component clippy,rustfmt", "--component clippy,llvm-tools"),
                         ("--component clippy,rustfmt", "--component clippy,clippy"),
                         ("--component clippy,rustfmt", "--component rust.docs"),
                         ("--component clippy,rustfmt", "--component clippy:x"),
                         ("--component clippy,rustfmt", "--component"),
                         ("--target thumbv7em-none-eabihf", "--target wasm32-unknown-unknown"),
                         ("--target thumbv7em-none-eabihf", "--target thumbv7em-none-eabihf,x86_64-pc-windows-msvc")):
            with self.subTest(new):
                self.one(changed(old, new), "takes one of")
        self.assertEqual(set(workflows.SEVERAL), {o for o, v in workflows.TOOLCHAIN_OPTIONS.items() if v is None})

    def test_rustup_installs_a_toolchain_and_does_nothing_else(self):
        for other in ("uninstall", "link", "list"):
            with self.subTest(other):
                self.one(changed('rustup toolchain install "$(python3 tools/gate.py versions msrv)"',
                                 'rustup toolchain %s "$(python3 tools/gate.py versions msrv)"' % other),
                         "A workflow contains no check of its own")
        for line in ("rustup default stable", "rustup update", "rustup self update"):
            with self.subTest(line):
                self.some(changed(LAST, "      - run: %s\n" % line), "A workflow contains no check of its own")

    def test_an_option_of_a_gate_is_given_once_and_a_gate_takes_no_version(self):
        self.one(changed(LAST, "      - run: python3 tools/gate.py test --fresh --fresh --ci\n"), "an option twice")
        self.one(changed(LAST, "      - run: python3 tools/gate.py test --ci --ci\n"), "an option twice")
        self.one(changed(LAST, '      - run: python3 tools/gate.py test --ci "$(python3 tools/gate.py versions rust)"\n'),
                 "a call of a gate takes no version")

    def test_a_toolchain_is_installed_in_its_smallest_form(self):
        for profile in ("default", "complete", "minimal,default"):
            with self.subTest(profile):
                self.one(changed("versions msrv)\" --profile minimal", "versions msrv)\" --profile %s" % profile),
                         "the option `--profile` takes minimal")
        self.assertEqual(workflows.TOOLCHAIN_OPTIONS["--profile"], ("minimal",))

    def test_a_value_of_a_matrix_and_the_name_of_a_job_are_plain_words(self):
        dashes = "        gate:\n          - lint\n          - %s\n"
        self.assertEqual(found(changed("        gate: [lint, test, msrv, rules]\n", dashes % "test")), [])
        for value in ("a b", "a/b", "'a b'", "-a", ".a"):
            with self.subTest(value):
                self.some(changed("        gate: [lint, test, msrv, rules]\n", dashes % value))
        # Also where the value reaches no command and no runner, and only the name of a job shows it.
        head = "  platform:\n    strategy:\n      fail-fast: false\n      matrix:\n"
        named = "  platform:\n    name: ${{ matrix.note }}\n    strategy:\n      fail-fast: false\n      matrix:\n        note:\n          - %s\n"
        self.assertEqual(found(changed(head, named % "first")), [])
        for value in ("a b", "a/b"):
            with self.subTest(note=value):
                self.one(changed(head, named % value), "`matrix.note` is no list of plain values")
        for job in ("_once", "o_n-c-e1"):
            with self.subTest(job):
                problems = found(changed("  once:\n", "  %s:\n" % job))
                self.assertEqual(any("its name is no plain word" in p for p in problems), job.startswith("_"), problems)

    def test_a_runner_for_another_processor_is_no_name_of_the_form(self):
        for runner in ("ubuntu-24.04-arm", "windows-11-arm", "macos-15-intel", "ubuntu-slim"):
            with self.subTest(runner):
                self.one(changed("    runs-on: ubuntu-24.04\n", "    runs-on: %s\n" % runner),
                         "the runner `%s` is not named by its version" % runner)

    def test_an_option_of_a_gate_belongs_to_that_gate(self):
        for gate in ("miri", "lint", "deny"):
            with self.subTest(gate):
                self.one(changed(LAST, "      - run: python3 tools/gate.py %s --fresh --ci\n" % gate),
                         "`--fresh` is no option of the gate `%s`" % gate)
        self.assertEqual(workflows.GATE_OPTIONS, {"--fresh": ("test",),
                                                  "--target=s390x-unknown-linux-gnu": ("miri",),
                                                  "--target=i686-unknown-linux-gnu": ("miri",)})

    def test_the_interpreter_is_called_for_one_target_that_the_gate_knows(self):
        big, small = ("--target=%s" % target for target in workflows.MIRI_TARGETS)
        call = "      - run: python3 tools/gate.py miri --ci%s\n"
        one_target = "the gate `miri` is called for one target in a workflow"
        for options, expected in (
                ("", one_target), (" %s %s" % (big, small), one_target), (" %s %s" % (big, big), "an option twice"),
                (" --target=x86_64-unknown-linux-gnu", "`--target=x86_64-unknown-linux-gnu` is no option of the gate `miri`"),
                (" --target=", "`--target=` is no option of the gate `miri`"),
                (" --target %s" % workflows.MIRI_TARGETS[0], "`--target` is no option of the gate `miri`"),
                (" %s --fresh" % big, "`--fresh` is no option of the gate `miri`")):
            with self.subTest(options):
                self.one(changed(LAST, call % options), expected)
        for target in (big, small):
            self.assertEqual(found(changed(LAST, call % (" " + target))), [])
            for gate in ("test", "lint", "latest"):
                self.one(changed(LAST, "      - run: python3 tools/gate.py %s --ci %s\n" % (gate, target)),
                         "`%s` is no option of the gate `%s`" % (target, gate))

    def test_the_targets_of_the_interpreter_are_those_of_the_gate(self):
        sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent))
        import gate
        self.assertEqual(workflows.MIRI_TARGETS, gate.MIRI_TARGETS)

    def test_a_word_of_a_line_holds_nothing_of_the_shell(self):
        for word in ("A=b", "x=1", "$HOME", "a;b", "a&&b", "`x`", "a|b", ">out", "*"):
            with self.subTest(word):
                self.some(changed(LAST, "      - run: python3 tools/gate.py test --ci %s\n" % word))

    def test_a_step_holds_the_keys_of_its_kind_and_no_other(self):
        for key in ("id: gate", "timeout-minutes: 5", "continue-on-error: true", "if: always()", "env: x",
                    "working-directory: crates", "shell: sh"):
            with self.subTest(key):
                self.some(changed(LAST, LAST + "        %s\n" % key), "the key `%s`" % key.split(":")[0])
        self.assertEqual(workflows.USES_KEYS, ("uses", "with"))
        self.one(changed("      - uses: actions/checkout@" + COMMIT + "\n", "      - name: The copy\n        uses: actions/checkout@" + COMMIT + "\n"),
                 "the key `name`")
        self.assertEqual(workflows.RUN_KEYS, ("name", "run"))

    def test_every_job_of_a_matrix_runs_to_its_end(self):
        self.one(changed("      fail-fast: false\n", "      fail-fast: true\n"), "a strategy holds `fail-fast: false`")
        self.one(changed("      fail-fast: false\n", ""), "a strategy holds `fail-fast: false`")
        self.one(changed("      fail-fast: false\n", "      fail-fast: never\n"), "a strategy holds `fail-fast: false`")

    def test_a_time_limit_is_a_number_of_minutes_from_one_on(self):
        for minutes in ("0", "00", "1000", "1.5", "-1", "sixty"):
            with self.subTest(minutes):
                self.some(changed("    timeout-minutes: 60\n", "    timeout-minutes: %s\n" % minutes))
        for minutes in ("1", "60", "360", "999"):
            with self.subTest(minutes):
                self.assertEqual(found(changed("    timeout-minutes: 60\n", "    timeout-minutes: %s\n" % minutes)), [])

    # What starts a workflow.

    def test_an_event_that_is_not_named_is_refused(self):
        for event in ("pull_request_target", "workflow_run", "issue_comment", "release"):
            self.some(changed("  workflow_dispatch:\n", "  workflow_dispatch:\n  %s:\n" % event),
                      "the event `%s` is not one" % event)

    def test_a_start_by_hand_with_an_input_is_refused(self):
        self.one(changed("  workflow_dispatch:\n", "  workflow_dispatch:\n    inputs:\n      gate:\n        type: string\n"),
                 "`workflow_dispatch` takes no input")

    def test_a_start_by_hand_takes_no_filter(self):
        self.one(changed("  workflow_dispatch:\n", "  workflow_dispatch:\n    branches: [main]\n"),
                 "`workflow_dispatch` takes no input")

    def test_a_schedule_is_no_event_of_the_list(self):
        # No workflow starts by the calendar (ADR-0046).
        text = changed("  push:\n", "  push:\n  schedule:\n    - cron: '17 3 * * 1'\n")
        self.one(text, "the event `schedule` is not one that a workflow of gefe may start with")
        self.assertEqual(workflows.TRIGGERS, ("push", "pull_request", "workflow_dispatch"))

    def test_the_events_are_keys_and_no_text_and_no_list(self):
        events = "on:\n  push:\n  pull_request:\n  workflow_dispatch:\n"
        for other in ("on: push\n", "on: [push, pull_request]\n", "on:\n  - push\n"):
            with self.subTest(other):
                self.some(changed(events, other), "`on` names no event")

    def test_a_push_may_be_held_to_the_main_branch_alone(self):
        # How the long gates start. The list in brackets and the list of one item are the same to YAML.
        for below in ("    branches: [main]\n", "    branches:\n      - main\n"):
            with self.subTest(below):
                self.assertEqual(found(changed("  push:\n", "  push:\n" + below)), [])
        self.assertEqual(workflows.MAIN_ALONE, {"branches": ["main"]})

    def test_a_workflow_that_starts_for_some_branches_only_is_refused(self):
        # A filter can leave out every branch, and a workflow that never starts fails nothing.
        for below in ("branches: [master]", "branches: [main, next]", "branches: [main, main]", "branches: [Main]",
                      "branches: []", "branches: main", "branches-ignore: [main]", "tags: [x]", "paths: [crates]",
                      "paths-ignore: [docs]", "branches: [main]\n    paths: [crates]",
                      "branches: [main]\n    tags: [x]", "branches: [main]\n    branches-ignore: [next]",
                      "branches: [main]\n    paths: []", "branches: [main]\n    tags: []", "Branches: [main]"):
            with self.subTest(below):
                self.one(changed("  push:\n", "  push:\n    %s\n" % below), "`push` holds nothing, or the main branch alone")

    def test_a_pull_request_takes_no_filter_at_all(self):
        for below in ("branches: [main]", "branches-ignore: [main]", "paths: [crates]", "types: [opened]"):
            with self.subTest(below):
                self.one(changed("  pull_request:\n", "  pull_request:\n    %s\n" % below),
                         "`pull_request` holds nothing")

    # What the reader could be made to pass over.

    def test_a_quoted_text_that_does_not_end_on_its_line_is_refused(self):
        # In YAML a quoted text may run on over lines, and two quotes inside one are one quote.
        # A text that this check took for finished would then swallow the keys below it,
        # `permissions` and `defaults` among them, up to a quote that stands in a comment.
        swallowed = GOOD.replace("name: push\n", "name: 'push ''\n", 1).replace("on:\n", "# '\non:\n", 1)
        self.assertNotEqual(swallowed, GOOD)
        self.one(swallowed, "cannot be read", "a quote directly after a quoted text")
        for name in ("'''", "'a ''", "'a''b'", '"a""b"', "'a", '"a', "a 'b", "it's", "'a'\"b\""):
            self.one(changed("name: push\n", "name: %s\n" % name), "cannot be read")
        self.one(changed("[lint, test, msrv, rules]", "['lint, test, msrv, rules]"), "cannot be read")

    def test_a_comment_sign_inside_quotes_is_refused(self):
        # Inside a text without quotes around it, a quote is a character, and ` #` starts a comment.
        for name in ("x' # y'", 'a "b # c" d', "'a # b'"):
            self.one(changed("name: push\n", "name: %s\n" % name),
                     "cannot be read", "a `#` after a blank inside quotes")
        self.assertEqual(found(changed("name: push\n", "name: 'a#b' # a comment\n")), [])

    def test_a_dash_without_a_blank_is_no_item_of_a_list(self):
        text = changed("      - name: The gate\n", "      -name: The gate\n")
        self.one(text, "cannot be read")

    def test_names_that_differ_only_in_their_case_are_refused(self):
        self.some(changed("  once:\n", "  Platform:\n"), "two jobs have names that differ only in their case")
        self.some(changed("        gate: [lint, test, msrv, rules]\n",
                          "        gate: [lint, test, msrv, rules]\n        GATE: [lint]\n"),
                  "two lists of the matrix have names that differ only in their case")

    def test_a_list_of_the_matrix_with_the_name_of_a_key_is_held_to_the_rule_of_versions(self):
        self.some(changed("        gate: [lint, test, msrv, rules]\n",
                          "        gate: [lint, test, msrv, rules]\n        uses: [1.89.0, 1.90.0]\n"),
                  "states a version (`1.89`)")

    def test_a_quote_that_is_escaped_does_not_hide_the_rest_of_a_line(self):
        self.one(changed("          fetch-depth: 0\n", '          fetch-depth: "\\" # ${{ secrets.X }}"\n'),
                 "cannot be read", "a backslash inside double quotes")

    def test_a_mark_of_this_check_in_a_line_is_refused(self):
        self.some(changed(LAST, "      - run: python3 tools/gate.py test --ci <version> <matrix>\n"), "`<version>`")
        self.one(changed("name: push\n", "name: push\x00rust\n"), "cannot be read", "a control character")

    def test_a_blank_of_another_kind_is_refused(self):
        # A blank to this check, and none to a shell: the two would read different words.
        for blank in ("\u00a0", "\u2028", "\u3000"):
            self.one(changed("python3 tools/gate.py fmt --ci", "python3 tools/gate.py fmt%s--ci" % blank),
                     "cannot be read", "a character outside ASCII")

    def test_a_version_glued_to_a_word_is_two_words(self):
        self.some(changed('--version "$(python3 tools/gate.py versions cargo-deny)"',
                          '--version "$(python3 tools/gate.py versions cargo-deny)"extra'), "and with nothing else")

    def test_a_version_glued_to_the_word_before_or_after_it_is_refused(self):
        # A shell glues what touches: `"$(...)"--profile` is one word to it, and would be two here.
        for old, new in (('versions msrv)" --profile', 'versions msrv)"--profile'),
                         ('rustup toolchain install "$(python3 tools/gate.py versions msrv)"',
                          'rustup toolchain install x"$(python3 tools/gate.py versions msrv)"'),
                         ('cargo-deny --version "$(', 'cargo-deny --version"$('),
                         ('rustup toolchain install "$(python3 tools/gate.py versions nightly)"',
                          'rustup toolchain install"$(python3 tools/gate.py versions nightly)"')):
            self.assertTrue(found(changed(old, new)), new)

    def test_keys_of_another_case_are_not_known(self):
        self.some(changed("permissions:\n  contents: read\n", "Permissions:\n  contents: read\n"), "the key `Permissions`")
        self.one(changed(LAST, LAST + "        Shell: python\n"), "the key `Shell`")

    # The form of a workflow.

    def test_a_workflow_without_a_job_is_refused(self):
        self.one(GOOD[:GOOD.index("jobs:")] + "jobs:\n", "the workflow has no job")

    def test_a_job_without_a_step_is_refused(self):
        self.one(GOOD + "  empty:\n    runs-on: ubuntu-24.04\n", "job empty: has no step")

    def test_a_step_with_an_action_and_a_command_is_refused(self):
        self.one(changed(LAST, LAST + "        uses: actions/checkout@%s\n" % COMMIT), "has to hold either `uses` or `run`")

    def test_the_commands_of_the_page_for_contributors_are_lines_that_a_workflow_may_hold(self):
        # The page shows how a toolchain and a tool are installed. A workflow installs them the same way.
        page = (pathlib.Path(__file__).resolve().parent.parent.parent / "docs" / "src" / "project"
                / "development.md").read_text(encoding="utf-8")
        lines = [line for line in page.splitlines() if line.startswith(("rustup ", "cargo install "))]
        self.assertGreaterEqual(len(lines), 7, lines)
        # One tool is for a developer's machine alone. Its line has the form of the others.
        apart = 'cargo install --locked cargo-mutants --version "$(python3 tools/gate.py versions cargo-mutants)"'
        self.assertIn(apart, lines)
        for line in lines:
            with self.subTest(line):
                self.assertIsNone(workflows.run_line(line.replace("cargo-mutants", "cargo-deny") if line == apart else line))

    def test_the_lists_of_this_check_are_those_of_the_gate_script(self):
        sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent))
        import gate
        # A workflow calls every gate but those of a developer's machine, and installs every tool but theirs.
        # And none calls the stress runs before their program exists: a test below holds that.
        self.assertEqual(set(gate.GATES) - set(workflows.GATES), {"prepush", "mutants", "bench", "stress"})
        self.assertLessEqual(set(workflows.GATES), set(gate.GATES))
        self.assertEqual((set(gate.VERSION_NAMES) | {"msrv", "latest"}) - set(workflows.TOOLCHAINS) - set(workflows.TOOLS),
                         {"cargo-mutants"})
        self.assertLessEqual(set(workflows.TOOLCHAINS) | set(workflows.TOOLS), set(gate.VERSION_NAMES) | {"msrv", "latest"})
        for name in workflows.TOOLCHAINS + workflows.TOOLS:
            with contextlib.redirect_stdout(io.StringIO()) as said:
                self.assertEqual(gate.print_versions(gate.ROOT, name), 0, name)
            self.assertTrue(said.getvalue().strip(), name)
        self.assertIn(workflows.NOTICE, gate.GATES)


SECOND_LINE = '\n          rustup toolchain install "$(python3 tools/gate.py versions msrv)"'


# trace: TH-49
class WhatIsAcceptedIsYaml(unittest.TestCase):
    """What the check accepts, every other reader of YAML accepts too.

    The service refuses a file that is no YAML and creates no job. Each test
    is a text that this check read as a workflow and that is none.
    """

    def unreadable(self, text, *words):
        problems = found(text)
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("cannot be read", problems[0])
        for word in words:
            self.assertIn(word, problems[0])

    def test_a_colon_in_a_value_without_quotes_is_refused(self):
        # To YAML the colon starts a key inside a value. A name of a step is where it happens.
        self.unreadable(changed("      - name: The gate\n", "      - name: The gate: one\n"), "a colon before a blank")
        self.unreadable(changed("name: push\n", "name: push:\n"), "a colon before a blank or at the end")
        self.assertEqual(found(changed("      - name: The gate\n", "      - name: 'The gate: one'\n")), [])
        self.assertEqual(found(changed("      - name: The gate\n", "      - name: The gate:one\n")), [])

    def test_a_value_without_quotes_that_begins_like_something_else_is_refused(self):
        for start in ("- push", "? push", "]push", "}push", ",push", ": push", "#push", ".push", "/push",
                      "&push", "*push", "!push", "{push", ">push", "@push", "`push", "%push", "[push", "-push"):
            with self.subTest(start):
                self.assertEqual(len(found(changed("name: push\n", "name: %s\n" % start))), 1)
        self.unreadable(changed("name: push\n", "name: - push\n"), "begins with a letter, a digit")
        self.unreadable(changed("      - name: The gate\n", '      - name: - "The gate"\n'), "begins with a letter")

    def test_the_first_characters_that_a_workflow_of_gefe_needs_are_accepted(self):
        for value in ("push", "9 gates", "$HOME is no place", "~ is home"):
            with self.subTest(value):
                self.assertEqual(found(changed("name: push\n", "name: %s\n" % value)), [])

    def test_an_item_in_brackets_that_is_no_plain_word_is_refused(self):
        for items in ("[lint, 'test']", "[lint, [test]]", "[lint, te st]", "[lint,, test]", "[lint, test,]",
                      "[lint, {a: b}]", "[lint, -test]", "[lint, t:est]"):
            with self.subTest(items):
                self.unreadable(changed("[lint, test, msrv, rules]", items))

    def test_more_than_one_blank_after_a_dash_is_refused(self):
        # The keys of the step stand two columns in from the dash, and YAML wants them under the first.
        self.unreadable(changed("      - name: The gate\n", "      -   name: The gate\n"),
                        "more than one blank after the dash")
        self.unreadable(changed("      - name: The gate\n", "      -  name: The gate\n"),
                        "more than one blank after the dash")

    def test_a_line_of_a_block_to_the_left_of_its_first_is_refused(self):
        self.unreadable(changed(SECOND_LINE, SECOND_LINE.replace("          rustup", "         rustup")),
                        "to the left of its first line")
        # Further to the right is a line of the block like any other.
        self.assertEqual(found(changed(SECOND_LINE, SECOND_LINE.replace("          rustup", "            rustup"))), [])

    def test_a_blank_at_the_end_of_a_line_is_refused(self):
        self.unreadable(changed("name: push\n", "name: push \n"), "a blank at the end of a line")
        # A line of blanks alone after the key of a block is no YAML where it is longer than the block.
        self.unreadable(changed("        run: |\n", "        run: |\n" + " " * 30 + "\n"), "a blank at the end of a line")
        self.unreadable(changed("jobs:\n", "  \njobs:\n"), "a blank at the end of a line")
        # An empty line is none of that.
        self.assertEqual(found(changed("        run: |\n", "        run: |\n\n")), [])

    def test_a_block_of_lines_for_another_key_is_refused(self):
        # YAML ends a block with a line break, which this check drops: `bash` here, and `bash`
        # with a line break there.
        for old, new in (("    shell: bash\n", "    shell: |\n      bash\n"),
                         ("    runs-on: ubuntu-24.04\n", "    runs-on: |\n      ubuntu-24.04\n"),
                         ("name: push\n", "name: |\n  push\n"),
                         ("          persist-credentials: false\n", "          persist-credentials: |\n            false\n"),
                         ("      - uses: actions/checkout@" + COMMIT + "\n", "      - uses: |\n          actions/checkout@" + COMMIT + "\n"),
                         ("          fetch-depth: 0\n", "          fetch-depth: |\n            0\n"),
                         ("    timeout-minutes: 60\n", "    timeout-minutes: |\n      60\n")):
            with self.subTest(new):
                self.unreadable(changed(old, new), "a block of lines, `|`, for")
        # And the table itself: a key that is added to it is a decision, with its own test.
        self.assertEqual(workflows.BLOCKS, ("run",))

    def test_a_truth_value_or_a_number_in_quotes_is_refused(self):
        # In quotes it is a text, and what the service makes of that was not tried: it is refused.
        for old, new in (("          persist-credentials: false\n", "          persist-credentials: 'false'\n"),
                         ("          persist-credentials: false\n", '          persist-credentials: "false"\n'),
                         ("      fail-fast: false\n", "      fail-fast: 'false'\n"),
                         ("      fail-fast: false\n", "      fail-fast: 'False'\n"),
                         ("    timeout-minutes: 60\n", "    timeout-minutes: '60'\n"),
                         ("          fetch-depth: 0\n", '          fetch-depth: "0"\n'),
                         ("name: push\n", "name: 'true'\n"),
                         ("name: push\n", "name: 'no'\n"),
                         ("name: push\n", "name: ''\n"),
                         ("name: push\n", "name: '~'\n"),
                         ("name: push\n", "name: '1.5'\n")):
            with self.subTest(new):
                self.unreadable(changed(old, new), "in quotes")
        # A text in quotes stays a text.
        self.assertEqual(found(changed("name: push\n", "name: 'push it'\n")), [])

    def test_a_block_of_lines_in_another_form_is_named_as_one(self):
        # A maintainer who wrote a block is told about blocks, and not about quotes.
        for form in ("|-", "|+", ">", ">-", "|2"):
            with self.subTest(form):
                self.unreadable(changed("        run: |\n", "        run: %s\n" % form),
                                "a block of lines in a form that this check does not read: %s" % form)

    def test_the_other_forms_of_a_block_are_refused(self):
        for mark in ("|-", "|+", "|2", ">", ">-"):
            with self.subTest(mark):
                self.assertEqual(len(found(changed("        run: |\n", "        run: %s\n" % mark))), 1)

    def test_a_quoted_text_that_holds_its_own_quote_is_refused(self):
        # Without this, `"a" "b"` is the one text `a" "b` to this check, and no YAML.
        for name in ('"a" "b"', "'a' 'b'", '"a" b "c"'):
            with self.subTest(name):
                self.unreadable(changed("name: push\n", "name: %s\n" % name), "holds its own quote")


# trace: TH-49
class WhatNeverStarts(unittest.TestCase):
    """A workflow that never starts, or a job that no runner takes, fails nothing."""

    def one(self, text, *words):
        problems = found(text)
        self.assertEqual(len(problems), 1, problems)
        for word in words:
            self.assertIn(word, problems[0])

    def test_a_runner_that_the_table_does_not_name_is_refused(self):
        for runner in ("ubuntu-99", "ubuntu-22.04", "macos-14", "windows-2022"):
            with self.subTest(runner):
                self.one(changed("    runs-on: ubuntu-24.04\n", "    runs-on: %s\n" % runner),
                         "the runner `%s` is not one that the table of this check names" % runner)
        self.one(changed("macos-15", "macos-99"), "the runner `macos-99` is not one that the table")

    def test_the_table_of_runners_names_each_by_its_version(self):
        for runner in REAL_RUNNERS + workflows.RUNNERS:
            self.assertRegex(runner, workflows.RUNNER)
        self.assertEqual(len(set(REAL_RUNNERS)), len(REAL_RUNNERS))


def used_by(tree):
    """What one workflow uses, and the jobs that the service makes of it: read from its tree, as the check reads it.

    A comment is no use, and neither is a value of a matrix that no command
    takes. A job of the file is one job of the service for every combination
    of the values of its matrix, whether a line names the list or not, and a
    line counts as the shell will see it in that job.

    Returns the uses, and for every job of the service: (the job of the file,
    its name as the service shows it, its runner, the gates that it calls with
    their options, one entry for every call).
    """
    used = {"events": set(tree["on"]), "keys of a workflow": set(tree), "keys of a job": set(),
            "keys of a strategy": set(), "keys of a step with an action": set(), "keys of a step with commands": set(),
            "settings": set(), "runners": set(), "commits": set(), "gates": set(), "options of a gate": set(),
            "toolchains": set(), "options of a toolchain": set(), "values of an option": set(), "components": set(),
            "targets": set(), "tools": set()}
    made = []
    for identifier, job in tree["jobs"].items():
        used["keys of a job"] |= set(job)
        strategy = job.get("strategy", {})
        used["keys of a strategy"] |= set(strategy)
        matrix = strategy.get("matrix", {})
        for step in job["steps"]:
            if "uses" in step:
                used["keys of a step with an action"] |= set(step)
                action, _, commit = step["uses"].partition("@")
                used["commits"].add((action, commit))
                used["settings"] |= {(action, key) for key in step.get("with", {})}
            else:
                used["keys of a step with commands"] |= set(step)
        for values in itertools.product(*matrix.values()):
            one = dict(zip(matrix, values))

            def pasted(text):
                for key, value in one.items():
                    text = text.replace("${{ matrix.%s }}" % key, value)
                return text

            runner = pasted(job["runs-on"])
            used["runners"].add(runner)
            calls = []
            for step in job["steps"]:
                for line in pasted(step.get("run", "")).splitlines():
                    words = workflows.words_of(line)
                    if words[:2] == ["python3", "tools/gate.py"]:
                        options = tuple(sorted(word for word in words[3:] if word != "--ci"))
                        used["gates"].add(words[2])
                        used["options of a gate"] |= {(option, words[2]) for option in options}
                        calls.append((words[2],) + options)
                    elif words[:3] == ["rustup", "toolchain", "install"]:
                        used["toolchains"].add(words[3].lstrip(workflows.MARK))
                        rest = words[4:]
                        for at, word in enumerate(rest):
                            if word not in workflows.TOOLCHAIN_OPTIONS:
                                continue
                            used["options of a toolchain"].add(word)
                            if word == "--component":
                                used["components"] |= set(rest[at + 1].split(","))
                            elif word == "--target":
                                used["targets"] |= set(rest[at + 1].split(","))
                            elif workflows.TOOLCHAIN_OPTIONS[word]:
                                used["values of an option"].add((word, rest[at + 1]))
                    elif words[:2] == ["cargo", "install"]:
                        used["tools"].add(words[3])
            made.append((identifier, pasted(job.get("name", identifier)), runner, calls))
    return used, made


# trace: TH-49
class TheListsHoldWhatTheWorkflowsUse(unittest.TestCase):
    """An entry that no workflow uses is a way that nobody watches. Each list is cut to the two files.

    The files are read as the check reads them, each by itself, and the lists
    are compared with what the two use together: nothing more, nothing less.
    """

    @classmethod
    def setUpClass(cls):
        cls.folder = pathlib.Path(__file__).resolve().parent.parent.parent / workflows.FOLDER
        cls.texts = {path.name: path.read_text(encoding="utf-8") for path in sorted(cls.folder.iterdir())}
        cls.used = {name: used_by(workflows.read(text))[0] for name, text in cls.texts.items()}

    def together(self, what):
        return set().union(*(used[what] for used in self.used.values()))

    def test_the_folder_holds_the_two_workflows_of_the_design_and_nothing_else(self):
        self.assertEqual(sorted(self.texts), ["long.yml", "push.yml"])

    def test_every_gate_is_called_with_every_option_that_it_may_take(self):
        self.assertEqual(self.together("gates"), set(workflows.GATES))
        self.assertEqual(self.together("options of a gate"),
                         {(option, gate) for option, gates in workflows.GATE_OPTIONS.items() for gate in gates})

    def test_every_toolchain_and_every_tool_is_installed(self):
        self.assertEqual(self.together("toolchains"), set(workflows.TOOLCHAINS))
        self.assertEqual(self.together("options of a toolchain"), set(workflows.TOOLCHAIN_OPTIONS))
        self.assertEqual(self.together("values of an option"),
                         {(option, value) for option, values in workflows.TOOLCHAIN_OPTIONS.items()
                          for value in values or ()})
        self.assertEqual(self.together("components"), set(workflows.COMPONENTS))
        self.assertEqual(self.together("targets"), set(workflows.TARGETS))
        self.assertEqual(self.together("tools"), set(workflows.TOOLS))

    def test_every_runner_and_every_commit_is_used(self):
        self.assertEqual(self.together("runners"), set(REAL_RUNNERS))
        self.assertEqual(self.together("commits"),
                         {(action, commit) for action, commits in REAL_COMMITS.items() for commit in commits})
        self.assertEqual(self.together("settings"),
                         {(action, key) for action, (needed, allowed) in workflows.ACTIONS.items()
                          for key in tuple(needed) + tuple(allowed)})

    def test_the_version_of_an_action_stands_beside_its_commit(self):
        # A comment is nothing to the service. It tells a reader which version the forty digits are.
        lines = [line.strip() for text in self.texts.values() for line in text.splitlines() if "uses:" in line]
        self.assertTrue(lines)
        for line in lines:
            action, _, rest = line.partition("uses: ")[2].partition("@")
            commit, _, version = rest.partition(" # ")
            self.assertEqual(REAL_COMMITS[action].get(commit), version, line)

    def test_every_event_starts_a_workflow(self):
        self.assertEqual(self.together("events"), set(workflows.TRIGGERS))

    def test_the_filter_of_the_main_branch_is_used(self):
        pushes = [workflows.read(text)["on"].get("push", "no push") for text in self.texts.values()]
        self.assertIn(workflows.MAIN_ALONE, pushes)

    def test_every_key_is_used(self):
        self.assertEqual(self.together("keys of a workflow"), set(workflows.WORKFLOW_KEYS))
        self.assertEqual(self.together("keys of a job"), set(workflows.JOB_KEYS))
        self.assertEqual(self.together("keys of a strategy"), set(workflows.STRATEGY_KEYS))
        self.assertEqual(self.together("keys of a step with an action"), set(workflows.USES_KEYS))
        self.assertEqual(self.together("keys of a step with commands"), set(workflows.RUN_KEYS))


# trace: TH-49 VER-15
class TheWorkflowsAreThoseOfTheDesign(unittest.TestCase):
    """The table "Workflows" of RFC 001: what starts each file, and which gate runs where.

    The check holds what a workflow may contain. It cannot know what the
    workflows are for: a file without its jobs, or one that no push starts,
    passes it. This holds each file to the table.
    """

    LINUX, MACOS, WINDOWS = "ubuntu-26.04", "macos-26", "windows-2025"
    TABLE = {
        "push.yml": {
            # Each event with what stands below it: nothing, which is every branch.
            "events": {"push": None, "pull_request": None, "workflow_dispatch": None},
            "on each platform": {("lint",), ("test",), ("msrv",), ("rules",)},
            "once, on Linux": {("fmt",), ("nostd",), ("deny",), ("docs",)},
        },
        "long.yml": {
            # A push to the main branch, and by hand. Nothing by the calendar (ADR-0046).
            "events": {"push": {"branches": ["main"]}, "workflow_dispatch": None},
            # And `stress`, from the unit on that brings the program of the stress runs.
            "on each platform": {("test", "--fresh")},
            "once, on Linux": {("latest",)},
            # A job for each target of the interpreter: the two together passed the time at which a
            # job is made shorter (RFC 001, "CI").
            "once for each target, on Linux": "miri",
        },
    }

    @staticmethod
    def for_each_target(row):
        """The calls of the gate that a workflow runs once for each target of the interpreter."""
        gate = row.get("once for each target, on Linux")
        return {(gate, "--target=%s" % target) for target in workflows.MIRI_TARGETS} if gate else set()

    @classmethod
    def setUpClass(cls):
        folder = pathlib.Path(__file__).resolve().parent.parent.parent / workflows.FOLDER
        cls.trees = {name: workflows.read((folder / name).read_text(encoding="utf-8")) for name in cls.TABLE}

    def test_the_platforms_are_the_runners_of_the_table_of_the_check(self):
        self.assertEqual({self.LINUX, self.MACOS, self.WINDOWS}, set(REAL_RUNNERS))

    def test_each_workflow_starts_with_the_events_of_the_table(self):
        for name, row in self.TABLE.items():
            with self.subTest(name):
                self.assertEqual(self.trees[name]["on"], row["events"])
                self.assertEqual(self.trees[name]["name"] + ".yml", name)

    def test_a_job_is_one_gate_on_one_runner(self):
        # The result of each gate on each platform stands for itself: a gate that fails does not
        # keep the gates after it from running.
        for name, tree in self.trees.items():
            for identifier, shown, runner, calls in used_by(tree)[1]:
                with self.subTest(workflow=name, job=shown):
                    self.assertEqual(len(calls), 1, calls)

    def test_each_gate_runs_where_the_table_says_and_once_there(self):
        for name, row in self.TABLE.items():
            made = used_by(self.trees[name])[1]
            for runner in (self.LINUX, self.MACOS, self.WINDOWS):
                with self.subTest(workflow=name, runner=runner):
                    here = [call for _, _, where, calls in made if where == runner for call in calls]
                    expected = row["on each platform"] | ((row["once, on Linux"] | self.for_each_target(row))
                                                          if runner == self.LINUX else set())
                    # As lists: a gate that runs twice on a runner is not the table.
                    self.assertEqual(sorted(here), sorted(expected))

    def test_the_name_of_a_job_says_its_gate_and_where_it_runs(self):
        # A run is read by the names of its jobs. A job that runs once, on Linux, has the name of
        # its gate. A job of a platform is `GATE on RUNNER`, with words between for an option. A job
        # of a target is `GATE for TARGET`.
        for name, row in self.TABLE.items():
            for identifier, shown, runner, calls in used_by(self.trees[name])[1]:
                with self.subTest(workflow=name, job=shown):
                    # Without a name the service makes one of the values of the matrix.
                    if "matrix" in self.trees[name]["jobs"][identifier].get("strategy", {}):
                        self.assertIn("name", self.trees[name]["jobs"][identifier])
                    gate = calls[0][0]
                    if calls[0] in row["once, on Linux"]:
                        self.assertEqual((shown, runner), (gate, self.LINUX))
                    elif calls[0] in self.for_each_target(row):
                        self.assertEqual((shown, runner),
                                         ("%s for %s" % (gate, calls[0][1].partition("=")[2]), self.LINUX))
                    elif calls[0][1:]:
                        self.assertRegex(shown, "^%s [a-z ]+ on %s$" % (gate, re.escape(runner)))
                    else:
                        self.assertEqual(shown, "%s on %s" % (gate, runner))

    def test_only_the_job_of_the_notice_may_fail(self):
        for name, tree in self.trees.items():
            may_fail = [job for job, below in tree["jobs"].items() if "continue-on-error" in below]
            self.assertEqual(may_fail, ["latest"] if name == "long.yml" else [], name)

    def test_every_job_has_a_time_limit(self):
        # Without one a job that hangs holds a runner for the six hours of the service.
        for name, tree in self.trees.items():
            for job, below in tree["jobs"].items():
                self.assertIn("timeout-minutes", below, "%s: %s" % (name, job))

    def test_the_job_of_the_interpreter_outlasts_what_its_gate_allows_one_test(self):
        # The gate ends a test that takes too long and says which. A job that ends first says nothing.
        sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent))
        import gate
        jobs = {identifier for identifier, shown, runner, calls in used_by(self.trees["long.yml"])[1]
                if calls[0][0] == "miri"}
        self.assertEqual(len(jobs), 1, jobs)
        limit = int(self.trees["long.yml"]["jobs"][jobs.pop()]["timeout-minutes"])
        # And half an hour for the copy, the toolchain and the build.
        self.assertGreaterEqual(limit, gate.MIRI_TEST_SECONDS // 60 + 30)

    def test_no_job_calls_the_stress_runs_before_their_program_exists(self):
        # A workflow holds no job that cannot pass, and the gate `stress` fails while it has nothing
        # to run (RFC 001, "CI"). The change that brings the program brings the three jobs of `stress`
        # in `long.yml`, the gate in the list of the check, and the test that the time limit of such a
        # job outlasts what the gate allows its runs. This test fails then, and is replaced by that one.
        # Cargo finds a program `stress` as a file or a folder of that name under `src/bin`, or as
        # a binary target that the manifest names, which is read here as Cargo reads it.
        root = pathlib.Path(__file__).resolve().parent.parent.parent
        package = root / "joint-tests"
        programs = sorted(path.name for path in (package / "src" / "bin").glob("stress*")) \
            if (package / "src" / "bin").is_dir() else []
        manifest = tomllib.loads((package / "Cargo.toml").read_text(encoding="utf-8"))
        # By its name, or by the name of its file or of the folder of its `main.rs`.
        named = []
        for target in manifest.get("bin", []):
            path = pathlib.PurePosixPath(str(target.get("path", "")).replace("\\", "/"))
            if "stress" in (target.get("name"), path.stem, path.parent.name if path.stem == "main" else None):
                named.append(target)
        self.assertEqual((programs, named), ([], []),
                         "the program of the stress runs exists: `long.yml` gets its jobs of `stress`")
        self.assertNotIn("stress", workflows.GATES)
        for name, tree in self.trees.items():
            for identifier, shown, runner, calls in used_by(tree)[1]:
                with self.subTest(workflow=name, job=shown):
                    self.assertNotIn("stress", [call[0] for call in calls])


class TheFolder(unittest.TestCase):
    """The files of the folder of the workflows."""

    def problems(self, name, data):
        with tempfile.TemporaryDirectory() as folder:
            root = pathlib.Path(folder)
            (root / workflows.FOLDER).mkdir(parents=True)
            if data is None:
                (root / workflows.FOLDER / name).mkdir()
            else:
                (root / workflows.FOLDER / name).write_bytes(data)
            return workflows.problems(root)

    def test_a_workflow_that_the_check_accepts_is_accepted_as_a_file(self):
        self.assertEqual(self.problems("push.yml", GOOD.encode("utf-8")), [])

    def test_a_file_that_is_no_text_is_refused_and_ends_nothing(self):
        problems = self.problems("push.yml", b"name: push\n\xff\xfe\n")
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("push.yml: cannot be read as a file of text", problems[0])

    def test_a_folder_with_the_name_of_a_workflow_is_refused_and_ends_nothing(self):
        problems = self.problems("push.yml", None)
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("push.yml: cannot be read as a file of text", problems[0])

    def test_a_workflow_with_the_other_ending_is_refused(self):
        # The service runs `NAME.yaml` too. gefe has one ending, so that every file which the
        # service runs is one that the self-tests of the design read.
        self.assertEqual(self.problems("third.yml", GOOD.encode("ascii")), [])
        problems = self.problems("third.yaml", GOOD.encode("ascii"))
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("third.yaml: a file in the folder of the workflows that is no workflow of gefe", problems[0])

    def test_a_workflow_that_is_a_link_is_refused(self):
        # The check would read through the link, and what the service reads there was not tried.
        with tempfile.TemporaryDirectory() as folder:
            root = pathlib.Path(folder)
            (root / workflows.FOLDER).mkdir(parents=True)
            (root / "elsewhere.yml").write_text(GOOD, encoding="utf-8")
            try:
                os.symlink(root / "elsewhere.yml", root / workflows.FOLDER / "push.yml")
            except (OSError, NotImplementedError) as error:
                self.skipTest("this system makes no link here: %s" % error)
            problems = workflows.problems(root)
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("push.yml: a link, and no file", problems[0])

    def test_a_folder_of_the_workflows_that_is_a_link_is_refused(self):
        for linked in (workflows.FOLDER.parent, workflows.FOLDER):
            with self.subTest(linked.as_posix()), tempfile.TemporaryDirectory() as folder:
                root = pathlib.Path(folder)
                (root / "elsewhere" / "workflows").mkdir(parents=True)
                (root / "elsewhere" / "workflows" / "push.yml").write_text(GOOD, encoding="utf-8")
                target = root / "elsewhere" if linked == workflows.FOLDER.parent else root / "elsewhere" / "workflows"
                (root / linked).parent.mkdir(parents=True, exist_ok=True)
                try:
                    os.symlink(target, root / linked, target_is_directory=True)
                except (OSError, NotImplementedError) as error:
                    self.skipTest("this system makes no link here: %s" % error)
                problems = workflows.problems(root)
                self.assertEqual(len(problems), 1, problems)
                self.assertIn("%s: a link, and no folder" % linked.as_posix(), problems[0])

    def test_a_file_of_another_kind_is_refused(self):
        problems = self.problems("notes.txt", b"notes\n")
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("notes.txt: a file in the folder of the workflows that is no workflow", problems[0])

    def test_a_repository_without_the_folder_has_no_problem(self):
        with tempfile.TemporaryDirectory() as folder:
            self.assertEqual(workflows.problems(folder), [])


if __name__ == "__main__":
    unittest.main()
