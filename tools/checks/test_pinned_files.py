"""Self-tests of the check of the pinned files."""
import pathlib
import subprocess
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import fixtures  # noqa: E402
import pinned_files  # noqa: E402


def put(root, name, text):
    path = pathlib.Path(root) / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


def start(folder):
    root = fixtures.repository(pathlib.Path(folder))
    put(root, "CHANGELOG.md", "# Changelog\n\n## Unreleased\n")
    fixtures.commit(root, "the start")
    return root


class PinnedFiles(unittest.TestCase):
    def one(self, problems, *words):
        self.assertEqual(len(problems), 1, problems)
        for word in words:
            self.assertIn(word, problems[0])

    def test_a_repository_without_pinned_files_is_accepted(self):
        with tempfile.TemporaryDirectory() as folder:
            self.assertEqual(pinned_files.problems(start(folder)), [])

    def test_a_repository_without_a_commit_is_accepted(self):
        with tempfile.TemporaryDirectory() as folder:
            self.assertEqual(pinned_files.problems(fixtures.repository(pathlib.Path(folder))), [])

    def test_a_pinned_file_that_comes_with_its_line_in_the_changelog_is_accepted(self):
        with tempfile.TemporaryDirectory() as folder:
            root = start(folder)
            put(root, "joint-tests/pinned/onemax.txt", "3ff0000000000000\n")
            put(root, "CHANGELOG.md", "# Changelog\n\n## Unreleased\n- Pinned: `joint-tests/pinned/onemax.txt`.\n")
            fixtures.commit(root, "a pinned run")
            self.assertEqual(pinned_files.problems(root), [])

    def test_a_new_pinned_file_without_a_line_in_the_changelog_is_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            root = start(folder)
            put(root, "joint-tests/pinned/onemax.txt", "3ff0000000000000\n")
            commit = fixtures.commit(root, "a pinned run")
            self.one(pinned_files.problems(root), commit[:12], "onemax.txt", "adds no line")

    def test_a_changed_pinned_file_without_a_line_in_the_changelog_is_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            root = start(folder)
            put(root, "joint-tests/pinned/onemax.txt", "3ff0000000000000\n")
            put(root, "CHANGELOG.md", "# Changelog\n\n## Unreleased\n- Pinned: `onemax.txt`.\n")
            fixtures.commit(root, "a pinned run")
            put(root, "joint-tests/pinned/onemax.txt", "3ff0000000000001\n")
            commit = fixtures.commit(root, "another result, said nowhere")
            self.one(pinned_files.problems(root), commit[:12], "onemax.txt")

    def test_a_line_in_the_changelog_that_names_another_file_does_not_count(self):
        with tempfile.TemporaryDirectory() as folder:
            root = start(folder)
            put(root, "joint-tests/pinned/onemax.txt", "3ff0000000000000\n")
            put(root, "joint-tests/pinned/sphere.txt", "0000000000000000\n")
            put(root, "CHANGELOG.md", "# Changelog\n\n## Unreleased\n- Pinned: `onemax.txt`.\n")
            fixtures.commit(root, "two pinned runs, one named")
            self.one(pinned_files.problems(root), "sphere.txt")

    def test_a_line_that_names_a_file_whose_name_holds_the_name_does_not_count(self):
        with tempfile.TemporaryDirectory() as folder:
            root = start(folder)
            put(root, "joint-tests/pinned/1.txt", "3ff0000000000000\n")
            put(root, "CHANGELOG.md", "# Changelog\n\n## Unreleased\n- Pinned: `11.txt`, `1.txt.old`, `1.txt-old`.\n")
            commit = fixtures.commit(root, "a pinned run, and a line about files of similar names")
            self.one(pinned_files.problems(root), commit[:12], "`1.txt`")

    def test_a_file_in_a_folder_is_named_with_its_folder(self):
        with tempfile.TemporaryDirectory() as folder:
            root = start(folder)
            put(root, "joint-tests/pinned/real/sphere.txt", "0000000000000000\n")
            put(root, "CHANGELOG.md", "# Changelog\n\n## Unreleased\n- Pinned: `sphere.txt`.\n")
            commit = fixtures.commit(root, "a pinned run in a folder, named without it")
            self.one(pinned_files.problems(root), commit[:12], "`real/sphere.txt`")

    def test_a_line_about_a_file_of_the_same_name_in_a_folder_does_not_name_the_file_at_the_top(self):
        self.assertTrue(pinned_files.names("- Pinned: onemax.txt", "onemax.txt"))
        self.assertTrue(pinned_files.names("- Pinned: joint-tests/pinned/onemax.txt.", "onemax.txt"))
        self.assertTrue(pinned_files.names("- Pinned: `real/onemax.txt`", "real/onemax.txt"))
        self.assertFalse(pinned_files.names("- Pinned: other/onemax.txt", "onemax.txt"))
        self.assertFalse(pinned_files.names("- Pinned: joint-tests/pinned/other/onemax.txt", "onemax.txt"))
        self.assertFalse(pinned_files.names("- Pinned: onemax.txt/more", "onemax.txt"))
        with tempfile.TemporaryDirectory() as folder:
            root = start(folder)
            put(root, "joint-tests/pinned/onemax.txt", "3ff0000000000000\n")
            put(root, "CHANGELOG.md", "# Changelog\n\n## Unreleased\n- Pinned: `other/onemax.txt`.\n")
            commit = fixtures.commit(root, "a pinned run, and a line about a file elsewhere")
            self.one(pinned_files.problems(root), commit[:12], "`onemax.txt`")

    def test_a_file_that_moves_is_one_that_is_removed_and_one_that_is_added(self):
        for pairing in ("true", "false", "copies"):
            with tempfile.TemporaryDirectory() as folder:
                root = start(folder)
                # Whether git pairs a removal with an addition is a setting of the machine.
                fixtures.git(root, "config", "diff.renames", pairing)
                put(root, "joint-tests/pinned/a.txt", "3ff0000000000000\n" * 40)
                put(root, "CHANGELOG.md", "# Changelog\n\n## Unreleased\n- Pinned: `a.txt`.\n")
                fixtures.commit(root, "a pinned run")
                fixtures.git(root, "mv", "joint-tests/pinned/a.txt", "joint-tests/pinned/b.txt")
                put(root, "CHANGELOG.md", "# Changelog\n\n## Unreleased\n- Pinned: `a.txt`.\n- Pinned: `b.txt`.\n")
                commit = fixtures.commit(root, "the run under another name, and only the new name is said")
                self.one(pinned_files.problems(root), commit[:12], "`a.txt`")

    def test_a_file_is_named_by_its_whole_path_or_at_the_end_of_a_sentence(self):
        with tempfile.TemporaryDirectory() as folder:
            root = start(folder)
            put(root, "joint-tests/pinned/real/sphere.txt", "0000000000000000\n")
            put(root, "joint-tests/pinned/onemax.txt", "3ff0000000000000\n")
            put(root, "CHANGELOG.md", "# Changelog\n\n## Unreleased\n"
                "- Pinned: joint-tests/pinned/real/sphere.txt, and the run onemax.txt.\n")
            fixtures.commit(root, "two pinned runs, named in a sentence")
            self.assertEqual(pinned_files.problems(root), [])

    def test_a_line_in_a_later_commit_does_not_count(self):
        with tempfile.TemporaryDirectory() as folder:
            root = start(folder)
            put(root, "joint-tests/pinned/onemax.txt", "3ff0000000000000\n")
            commit = fixtures.commit(root, "a pinned run")
            put(root, "CHANGELOG.md", "# Changelog\n\n## Unreleased\n- Pinned: `onemax.txt`.\n")
            fixtures.commit(root, "the line, too late")
            self.one(pinned_files.problems(root), commit[:12], "onemax.txt")

    def test_a_removed_pinned_file_without_a_line_in_the_changelog_is_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            root = start(folder)
            put(root, "joint-tests/pinned/onemax.txt", "3ff0000000000000\n")
            put(root, "CHANGELOG.md", "# Changelog\n\n## Unreleased\n- Pinned: `onemax.txt`.\n")
            fixtures.commit(root, "a pinned run")
            (root / "joint-tests" / "pinned" / "onemax.txt").unlink()
            commit = fixtures.commit(root, "gone, said nowhere")
            self.one(pinned_files.problems(root), commit[:12], "onemax.txt")

    def test_a_copy_without_its_whole_history_is_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            root = start(pathlib.Path(folder) / "whole")
            fixtures.commit(root, "a second commit")
            shallow = pathlib.Path(folder) / "shallow"
            done = subprocess.run(["git", "clone", "--quiet", "--depth", "1", root.as_uri(), str(shallow)],
                                  capture_output=True, text=True)
            self.assertEqual(done.returncode, 0, done.stderr)
            self.one(pinned_files.problems(shallow), "whole history")


class SettingsOfTheMachine(unittest.TestCase):
    """What git is set to on a machine changes nothing of what the check finds."""

    SETTINGS = (("color.ui", "always"), ("color.diff", "always"), ("diff.renames", "copies"),
                ("log.showSignature", "true"), ("diff.noprefix", "true"), ("diff.mnemonicPrefix", "true"),
                ("core.quotePath", "true"), ("diff.algorithm", "histogram"), ("log.decorate", "full"),
                ("diff.external", "false"))

    def repository(self, folder):
        root = fixtures.repository(fixtures.write(folder, fixtures.base()))
        fixtures.commit(root, "the workspace")
        for name, value in self.SETTINGS:
            fixtures.git(root, "config", name, value)
        return root

    def test_a_right_commit_is_accepted_whatever_git_is_set_to(self):
        with tempfile.TemporaryDirectory() as folder:
            root = self.repository(folder)
            (root / "joint-tests" / "pinned").mkdir(parents=True)
            (root / "joint-tests" / "pinned" / "onemax.txt").write_text("1\n", encoding="utf-8")
            (root / "CHANGELOG.md").write_text("# Changelog\n\n- The pinned file `onemax.txt` is new.\n",
                                               encoding="utf-8")
            fixtures.commit(root, "a pinned file")
            self.assertEqual(pinned_files.problems(root), [])

    def test_a_wrong_commit_is_refused_whatever_git_is_set_to(self):
        with tempfile.TemporaryDirectory() as folder:
            root = self.repository(folder)
            (root / "joint-tests" / "pinned").mkdir(parents=True)
            (root / "joint-tests" / "pinned" / "onemax.txt").write_text("1\n", encoding="utf-8")
            (root / "CHANGELOG.md").write_text("# Changelog\n\n- The pinned file `onemax.txt` is new.\n",
                                               encoding="utf-8")
            fixtures.commit(root, "a pinned file")
            # Moved, and the changelog names neither name.
            fixtures.git(root, "mv", "joint-tests/pinned/onemax.txt", "joint-tests/pinned/moved.txt")
            fixtures.commit(root, "moved")
            problems = pinned_files.problems(root)
        self.assertEqual(len(problems), 2, problems)

    def test_a_line_that_was_there_before_is_no_line_that_was_added(self):
        with tempfile.TemporaryDirectory() as folder:
            root = self.repository(folder)
            (root / "joint-tests" / "pinned").mkdir(parents=True)
            pinned = root / "joint-tests" / "pinned" / "onemax.txt"
            line = "- The pinned file `onemax.txt` changed.\n"
            pinned.write_text("1\n", encoding="utf-8")
            (root / "CHANGELOG.md").write_text("# Changelog\n\n" + line, encoding="utf-8")
            fixtures.commit(root, "a pinned file")
            # Changed again, and the changelog only moves its old line.
            pinned.write_text("2\n", encoding="utf-8")
            (root / "CHANGELOG.md").write_text("# Changelog\n\nSomething else.\n\n" + line, encoding="utf-8")
            fixtures.commit(root, "changed, and the old line moved")
            self.assertEqual(len(pinned_files.problems(root)), 1)
            # The same line a second time is a line that was added.
            pinned.write_text("3\n", encoding="utf-8")
            (root / "CHANGELOG.md").write_text("# Changelog\n\nSomething else.\n\n" + line + line,
                                               encoding="utf-8")
            fixtures.commit(root, "changed, and the line a second time")
            self.assertEqual(len(pinned_files.problems(root)), 1)


if __name__ == "__main__":
    unittest.main()
