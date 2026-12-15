"""Self-tests of the check of the lock file."""
import pathlib
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import fixtures  # noqa: E402
import lock_file  # noqa: E402


def committed(folder):
    root = fixtures.repository(fixtures.write(folder, fixtures.base()))
    fixtures.lock(root)
    fixtures.commit(root, "the workspace")
    return root


# trace: TH-32
class LockFile(unittest.TestCase):
    def one(self, problems, word):
        self.assertEqual(len(problems), 1, problems)
        self.assertIn(word, problems[0])

    def test_a_committed_lock_file_that_agrees_with_the_manifests_is_accepted(self):
        with tempfile.TemporaryDirectory() as folder:
            self.assertEqual(lock_file.problems(committed(folder)), [])

    def test_a_missing_lock_file_is_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            root = fixtures.repository(fixtures.write(folder, fixtures.base()))
            fixtures.commit(root, "the workspace")
            self.one(lock_file.problems(root), "Cargo.lock is missing")

    def test_a_lock_file_that_is_not_committed_is_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            root = fixtures.repository(fixtures.write(folder, fixtures.base()))
            fixtures.commit(root, "the workspace")
            fixtures.lock(root)
            self.one(lock_file.problems(root), "not committed")

    def test_a_lock_file_that_differs_from_the_commit_is_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            root = committed(folder)
            with open(root / "Cargo.lock", "a", encoding="utf-8") as lock:
                lock.write("\n")
            self.one(lock_file.problems(root), "differs from the commit")

    def test_a_lock_file_that_is_added_and_not_committed_differs_from_the_commit(self):
        with tempfile.TemporaryDirectory() as folder:
            root = committed(folder)
            with open(root / "Cargo.lock", "a", encoding="utf-8") as lock:
                lock.write("\n")
            fixtures.git(root, "add", "Cargo.lock")
            self.one(lock_file.problems(root), "differs from the commit")

    def test_the_lock_file_of_the_commit_is_read_as_it_is_stored(self):
        with tempfile.TemporaryDirectory() as folder:
            root = committed(folder)
            stored = fixtures.git(root, "rev-parse", "HEAD:Cargo.lock").strip()
            (root / "other.txt").write_text("# Another content.\n", encoding="utf-8")
            other = fixtures.git(root, "hash-object", "-w", "other.txt").strip()
            (root / "other.txt").unlink()
            # This machine keeps another object in the place of the lock file of the commit.
            fixtures.git(root, "replace", stored, other)
            self.assertEqual(lock_file.problems(root), [])

    def test_a_lock_file_that_is_a_link_is_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            root = committed(pathlib.Path(folder) / "workspace")
            copy = pathlib.Path(folder) / "copy.lock"
            copy.write_bytes((root / "Cargo.lock").read_bytes())
            (root / "Cargo.lock").unlink()
            try:
                (root / "Cargo.lock").symlink_to(copy)
            except OSError:
                self.skipTest("a system on which this test cannot make a link")
            self.one(lock_file.problems(root), "is a link")

    def test_the_lock_file_is_that_of_the_workspace_where_a_repository_holds_it_in_a_folder(self):
        with tempfile.TemporaryDirectory() as folder:
            outer = fixtures.repository(pathlib.Path(folder))
            root = fixtures.write(outer / "inner", fixtures.base())
            fixtures.lock(root)
            fixtures.commit(outer, "a workspace in a folder")
            self.assertEqual(lock_file.problems(root), [])

    def test_a_change_to_a_lock_file_that_git_was_told_not_to_compare_is_seen(self):
        with tempfile.TemporaryDirectory() as folder:
            root = committed(folder)
            fixtures.git(root, "update-index", "--assume-unchanged", "Cargo.lock")
            with open(root / "Cargo.lock", "a", encoding="utf-8") as lock:
                lock.write("\n")
            self.assertEqual(fixtures.git(root, "status", "--porcelain").strip(), "")
            self.one(lock_file.problems(root), "differs from the commit")

    def test_a_lock_file_that_does_not_agree_with_the_manifests_is_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            root = committed(folder)
            packages = fixtures.base()
            packages["gefe-gp"] = {"folder": "crates/gefe-gp", "dependencies": ["gefe-core"]}
            fixtures.write(root, packages)
            fixtures.commit(root, "a crate, without the lock file")
            self.one(lock_file.problems(root), "does not agree with the manifests")

    def test_reading_the_workspace_leaves_the_lock_file_as_it_is(self):
        with tempfile.TemporaryDirectory() as folder:
            root = committed(folder)
            before = (root / "Cargo.lock").read_bytes()
            lock_file.problems(root)
            self.assertEqual((root / "Cargo.lock").read_bytes(), before)


if __name__ == "__main__":
    unittest.main()
