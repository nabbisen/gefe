"""Self-tests of the check of the workflows."""
import contextlib
import io
import pathlib
import re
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
          persist-credentials: false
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
workflows.COMMITS["actions/cache"] = {COMMIT: "v9.9.9"}
# The table of the runners is empty too until a workflow uses one.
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
        problems = found(changed("          key: ${{ runner.os }}-", "          key: ${{ secrets.TOKEN }}-${{ runner.os }}-"))
        self.assertEqual(len(problems), 3, problems)
        self.assertIn("a secret is used", problems[0])
        self.assertIn("the expression `${{ secrets.TOKEN }}` reads something else", problems[1])
        self.assertIn("the setting `key` has to be parts joined by `-`", problems[2])

    def test_a_secret_is_refused_however_it_is_written(self):
        # The host reads the names of an expression without regard to their case.
        for written in ("SECRETS.TOKEN", "Secrets.Token", "secrets['TOKEN']"):
            problems = found(changed("          key: ${{ runner.os }}-", "          key: ${{ %s }}-" % written))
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
        problems = found(changed("          path: target\n", "          path: target\n          toolchain: 1.100.1\n"))
        self.assertEqual(len(problems), 2, problems)
        self.assertIn("`toolchain` is no setting of `actions/cache`", problems[0])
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
            (where / "weekly.yml").write_text(changed("macos-15", "macos-latest"), encoding="utf-8")
            (where / "notes.txt").write_text("not a workflow\n", encoding="utf-8")
            problems = workflows.problems(folder)
        self.assertEqual(len(problems), 2, problems)
        self.assertTrue(problems[0].startswith("notes.txt:"), problems)
        self.assertTrue(problems[1].startswith("weekly.yml:"), problems)


GATE = "      - name: The gate\n        run: python3 tools/gate.py ${{ matrix.gate }} --ci\n"
LAST = "      - run: python3 tools/gate.py test --fresh --ci\n"
CACHE = "          path: target\n"
KEY = "          key: ${{ runner.os }}-${{ hashFiles('Cargo.lock', 'tools/versions') }}\n"
ONCE = "  once:\n    runs-on: ubuntu-24.04\n"

# A job as the weekly run has it: the notice of the newest compiler, which may fail.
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
        self.one(changed("      - uses: actions/cache@" + COMMIT, "      - uses: actions/github-script@" + COMMIT),
                 "`actions/github-script` is not an action that a workflow of gefe may use")

    def test_a_copy_of_another_repository_is_refused(self):
        for setting in ("repository: someone/else", "ref: refs/pull/1/head", "token: abc", "path: elsewhere"):
            self.one(changed("          fetch-depth: 0\n", "          fetch-depth: 0\n          %s\n" % setting),
                     "is no setting of `actions/checkout`")

    def test_a_copy_that_keeps_the_token_is_refused(self):
        self.one(changed("          fetch-depth: 0\n          persist-credentials: false\n", "          fetch-depth: 0\n"),
                 "`actions/checkout` needs the setting `persist-credentials`")
        self.one(changed("          persist-credentials: false\n", "          persist-credentials: true\n"),
                 "the setting `persist-credentials` has to be `false`")

    def test_a_cache_of_anything_but_what_a_build_writes_is_refused(self):
        # A cache is put back after the copy of the repository. One that holds files of the
        # repository would replace the commit of the run by the files of an older run.
        for path in ("../elsewhere", ".", "tools", "crates", ".git", ".github", "Cargo.lock", "/", "/usr/bin",
                     "~/.rustup", "~/.cargo/config.toml", "~/.cargo", "target/../tools", "target/"):
            # As one of several lines, where the reader takes every line as it stands.
            self.one(changed(CACHE, "          path: |\n            %s\n" % path),
                     "the setting `path` has to be one of target")
            # And on the line of its key, where the reader refuses some of them before the rule does.
            self.assertEqual(len(found(changed(CACHE, "          path: %s\n" % path))), 1, path)

    def test_the_folders_that_a_cache_may_hold_are_accepted(self):
        for path in workflows.CACHED:
            self.assertEqual(found(changed(CACHE, "          path: %s\n" % path)), [], path)
        several = "          path: |\n            target\n            ~/.cargo/registry\n            ~/.cargo/git\n"
        self.assertEqual(found(changed(CACHE, several)), [])
        self.one(changed(CACHE, several + "            tools\n"), "the setting `path`")
        self.one(changed(CACHE, several + "            target\n"), "the setting `path`")

    def test_a_cache_that_is_not_keyed_by_the_lock_file_and_the_versions_is_refused(self):
        for other in ("x", "${{ runner.os }}", "${{ runner.os }}-${{ hashFiles('Cargo.lock') }}",
                      "${{ runner.os }}-${{ hashFiles('tools/versions', 'Cargo.lock') }}",
                      "tools-${{ hashFiles('Cargo.lock', 'tools/versions') }}",
                      "${{ hashFiles('Cargo.lock', 'tools/versions') }}-${{ runner.os }}",
                      "${{ runner.os }}-${{ hashFiles('Cargo.lock', 'tools/versions') }}-x",
                      "${{ runner.os }}-${{ hashFiles('**') }}",
                      "${{ runner.os }}--${{ hashFiles('Cargo.lock', 'tools/versions') }}",
                      "${{ runner.os }}-A b-${{ hashFiles('Cargo.lock', 'tools/versions') }}"):
            self.some(changed(KEY, "          key: %s\n" % other), "the setting `key` has to be parts joined by `-`")
        for good in ("tools-${{ runner.os }}", "${{ runner.os }}-${{ matrix.gate }}", "a1-${{ runner.os }}-b2"):
            text = changed(KEY, "          key: %s-${{ hashFiles('Cargo.lock', 'tools/versions') }}\n" % good)
            self.assertEqual(found(text), [], good)

    def test_a_cache_that_takes_an_older_one_where_its_key_is_not_found_is_refused(self):
        self.one(changed(KEY, KEY + "          restore-keys: ${{ runner.os }}-\n"), "`restore-keys`")

    def test_a_commit_that_the_table_does_not_name_for_the_action_is_refused(self):
        # Forty digits alone do not show that a commit is one of the action.
        other = "f" * 40
        self.one(changed("      - uses: actions/cache@" + COMMIT, "      - uses: actions/cache@" + other),
                 "the commit of `actions/cache@%s` is not one that the table of this check names" % other)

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

    def test_a_cache_of_installed_programs_is_refused(self):
        self.one(changed(CACHE, "          path: ~/.cargo/bin\n"), "the setting `path` has to be one of target")

    # What starts a workflow.

    def test_an_event_that_is_not_named_is_refused(self):
        for event in ("pull_request_target", "workflow_run", "issue_comment", "release"):
            self.some(changed("  workflow_dispatch:\n", "  workflow_dispatch:\n  %s:\n" % event),
                      "the event `%s` is not one" % event)

    def test_a_start_by_hand_with_an_input_is_refused(self):
        self.one(changed("  workflow_dispatch:\n", "  workflow_dispatch:\n    inputs:\n      gate:\n        type: string\n"),
                 "`workflow_dispatch` takes no input")

    def test_a_schedule_is_accepted(self):
        text = changed("  push:\n", "  push:\n  schedule:\n    - cron: '17 3 * * 1'\n")
        self.assertEqual(found(text), [])

    def test_a_workflow_that_starts_for_some_branches_only_is_refused(self):
        # A filter can leave out every branch, and a workflow that never starts fails nothing.
        for below in ("branches: [main]", "branches-ignore: [main]", "tags: [x]", "paths: [crates]"):
            self.one(changed("  push:\n", "  push:\n    %s\n" % below), "`push` holds nothing")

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
        self.one(changed("          key: ${{ runner.os }}-", '          key: "\\" # ${{ secrets.X }}"\n          spare: ${{ runner.os }}-'),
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
        self.assertEqual(set(gate.GATES) - set(workflows.GATES), {"prepush", "mutants", "bench"})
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
                         ("      - uses: actions/cache@" + COMMIT + "\n", "      - uses: |\n          actions/cache@" + COMMIT + "\n"),
                         (KEY, "          key: |\n  " + KEY),
                         ("          fetch-depth: 0\n", "          fetch-depth: |\n            0\n"),
                         ("    timeout-minutes: 60\n", "    timeout-minutes: |\n      60\n")):
            with self.subTest(new):
                self.unreadable(changed(old, new), "a block of lines, `|`, for")
        self.unreadable(changed("  push:\n", "  push:\n  schedule:\n    - cron: |\n        17 3 * * 1\n"),
                        "a block of lines, `|`, for `cron`")
        # And the table itself: a key that is added to it is a decision, with its own test.
        self.assertEqual(workflows.BLOCKS, ("run", "path"))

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

    def scheduled(self, cron):
        return changed("  push:\n", "  push:\n  schedule:\n    - cron: '%s'\n" % cron)

    def test_a_schedule_on_a_day_of_the_week_is_accepted(self):
        for cron in ("0 0 * * 0", "17 3 * * 1", "59 23 * * 6"):
            with self.subTest(cron):
                self.assertEqual(found(self.scheduled(cron)), [])

    def test_a_schedule_of_another_form_is_refused(self):
        # The 31st of February never comes, and a 31st that is also a Monday comes seldom.
        for cron in ("0 0 31 2 *", "17 3 31 * 1", "17 3 1 * 1", "0 0 * * *", "*/5 * * * *", "60 3 * * 1", "17 24 * * 1", "17 3 * * 7",
                     "17 3 * 2 1", "17 3 * * 1-5", "17 3 * * 1,3", "17 3 * * MON", "17 3 * * 1 ", " 17 3 * * 1",
                     "17  3 * * 1", "017 3 * * 1", "@weekly", ""):
            with self.subTest(cron):
                self.one(self.scheduled(cron), "`MINUTE HOUR * * DAY`")

    def test_a_runner_that_the_table_does_not_name_is_refused(self):
        for runner in ("ubuntu-99", "ubuntu-22.04", "macos-15-arm", "windows-2022"):
            with self.subTest(runner):
                self.one(changed("    runs-on: ubuntu-24.04\n", "    runs-on: %s\n" % runner),
                         "the runner `%s` is not one that the table of this check names" % runner)
        self.one(changed("macos-15", "macos-99"), "the runner `macos-99` is not one that the table")

    def test_the_table_of_runners_names_each_by_its_version(self):
        for runner in REAL_RUNNERS + workflows.RUNNERS:
            self.assertRegex(runner, workflows.RUNNER)
        self.assertEqual(len(set(REAL_RUNNERS)), len(REAL_RUNNERS))


# trace: TH-49
class TheListsHoldWhatTheWorkflowsUse(unittest.TestCase):
    """An entry that no workflow uses is a way that nobody watches. Each list is cut to the two files."""

    # The one entry that waits for its workflow: the schedule of the weekly runs, which comes with
    # the program of the stress runs.
    WAITS = ("schedule",)

    @classmethod
    def setUpClass(cls):
        folder = pathlib.Path(__file__).resolve().parent.parent.parent / workflows.FOLDER
        cls.files = {path.name: path.read_text(encoding="utf-8") for path in sorted(folder.glob("*.yml"))}
        cls.text = "\n".join(cls.files.values())
        cls.lines = [line.strip() for line in cls.text.splitlines()]

    def used(self, pattern):
        return re.search(pattern, self.text, re.MULTILINE) is not None

    def test_the_workflows_are_the_two_of_the_design(self):
        self.assertEqual(sorted(self.files), ["push.yml", "weekly.yml"])

    def test_every_gate_is_called(self):
        for name in workflows.GATES:
            with self.subTest(name):
                self.assertTrue(self.used(r"tools/gate\.py %s --" % name) or self.used(r"gate: \[[^\]]*\b%s\b" % name))
        for option in workflows.GATE_OPTIONS:
            self.assertTrue(self.used(r"tools/gate\.py [a-z]+ %s\b" % option), option)

    def test_every_toolchain_and_every_tool_is_installed(self):
        for name in workflows.TOOLCHAINS:
            with self.subTest(name):
                self.assertTrue(self.used(r'^ *(run: )?rustup toolchain install "\$\(python3 tools/gate\.py versions %s\)"' % name))
        for option in workflows.TOOLCHAIN_OPTIONS:
            with self.subTest(option):
                self.assertTrue(self.used(r"rustup toolchain install .* %s\b" % option))
        for name in workflows.TOOLS:
            with self.subTest(name):
                self.assertTrue(self.used(r"cargo install --locked %s --version" % name))

    def test_every_folder_of_a_cache_is_kept(self):
        for path in workflows.CACHED:
            with self.subTest(path):
                self.assertIn(path, self.lines)

    def test_every_runner_and_every_commit_is_used(self):
        self.assertTrue(REAL_RUNNERS)
        for runner in REAL_RUNNERS:
            with self.subTest(runner):
                self.assertTrue(self.used(r"[\[ ]%s[,\]\n]" % re.escape(runner)))
        for action, commits in REAL_COMMITS.items():
            self.assertTrue(commits, action)
            for commit, version in commits.items():
                with self.subTest(action):
                    self.assertIn("uses: %s@%s # %s" % (action, commit, version), self.text)

    def test_every_event_starts_a_workflow_but_the_one_that_waits(self):
        for event in workflows.TRIGGERS:
            with self.subTest(event):
                self.assertEqual(self.used(r"^  %s:$" % event), event not in self.WAITS)

    def test_every_key_is_used(self):
        for key in workflows.WORKFLOW_KEYS:
            with self.subTest(key):
                self.assertTrue(self.used(r"^%s:" % key))
        for key in workflows.JOB_KEYS:
            with self.subTest(key):
                self.assertTrue(self.used(r"^    %s:" % key))
        for key in workflows.STRATEGY_KEYS:
            with self.subTest(key):
                self.assertTrue(self.used(r"^      %s:" % key))
        for action, (needed, allowed) in workflows.ACTIONS.items():
            for key in tuple(needed) + tuple(allowed):
                with self.subTest(key):
                    self.assertTrue(self.used(r"^          %s:" % key))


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

    def test_a_file_of_another_kind_is_refused(self):
        problems = self.problems("notes.txt", b"notes\n")
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("notes.txt: a file in the folder of the workflows that is no workflow", problems[0])

    def test_a_repository_without_the_folder_has_no_problem(self):
        with tempfile.TemporaryDirectory() as folder:
            self.assertEqual(workflows.problems(folder), [])


if __name__ == "__main__":
    unittest.main()
