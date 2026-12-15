"""Self-tests of the check of the workflows."""
import contextlib
import io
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
        problems = found(changed("          key: ${{ runner.os }}-", "          key: ${{ secrets.TOKEN }}-${{ runner.os }}-"))
        self.assertEqual(len(problems), 2, problems)
        self.assertIn("a secret is used", problems[0])
        self.assertIn("the expression `${{ secrets.TOKEN }}` reads something else", problems[1])

    def test_a_secret_is_refused_however_it_is_written(self):
        # The host reads the names of an expression without regard to their case.
        for written in ("SECRETS.TOKEN", "Secrets.Token", "secrets['TOKEN']"):
            problems = found(changed("          key: ${{ runner.os }}-", "          key: ${{ %s }}-" % written))
            self.assertTrue(any("a secret is used" in p for p in problems), (written, problems))

    def test_the_token_of_the_run_is_refused_in_an_expression(self):
        self.one(changed("          key: ${{ runner.os }}-", "          key: ${{ github.token }}-"),
                 "the expression `${{ github.token }}` reads something else")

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


GATE = "      - name: The gate\n        run: python3 tools/gate.py ${{ matrix.gate }} --ci\n"
LAST = "      - run: python3 tools/gate.py test --fresh --ci\n"
CACHE = "          path: target\n"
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
        self.some(changed("gate: [lint, test, msrv, rules]", 'gate: ["lint || true", test]'),
                  "`matrix.gate` is no list of plain values")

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
                 "job once: `defaults` names another shell")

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

    def test_a_cache_outside_the_folder_of_the_run_is_refused(self):
        self.one(changed(CACHE, "          path: ../elsewhere\n"), "the setting `path`")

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

    def test_the_gate_for_a_developers_machine_is_refused(self):
        self.one(changed(LAST, "      - run: python3 tools/gate.py prepush --ci\n"), "it calls no gate that a workflow may call")

    # What starts a workflow.

    def test_an_event_that_is_not_named_is_refused(self):
        for event in ("pull_request_target", "workflow_run", "issue_comment", "release"):
            self.some(changed("  workflow_dispatch:\n", "  workflow_dispatch:\n  %s:\n" % event),
                      "the event `%s` is not one" % event)

    def test_a_start_by_hand_with_an_input_is_refused(self):
        self.one(changed("  workflow_dispatch:\n", "  workflow_dispatch:\n    inputs:\n      gate:\n        type: string\n"),
                 "`workflow_dispatch` takes no input")

    def test_a_schedule_and_branches_are_accepted(self):
        text = changed("  push:\n", "  push:\n    branches: [main]\n  schedule:\n    - cron: '17 3 * * 1'\n")
        self.assertEqual(found(text), [])

    # What the reader could be made to pass over.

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
        self.assertGreaterEqual(len(lines), 9, lines)
        for line in lines:
            with self.subTest(line):
                self.assertIsNone(workflows.run_line(line))

    def test_the_lists_of_this_check_are_those_of_the_gate_script(self):
        sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent))
        import gate
        self.assertEqual(set(workflows.GATES), set(gate.GATES) - {"prepush"})
        self.assertEqual(set(workflows.TOOLCHAINS) | set(workflows.TOOLS), set(gate.VERSION_NAMES) | {"msrv", "latest"})
        for name in workflows.TOOLCHAINS + workflows.TOOLS:
            with contextlib.redirect_stdout(io.StringIO()) as said:
                self.assertEqual(gate.print_versions(gate.ROOT, name), 0, name)
            self.assertTrue(said.getvalue().strip(), name)
        self.assertIn(workflows.NOTICE, gate.GATES)


if __name__ == "__main__":
    unittest.main()
