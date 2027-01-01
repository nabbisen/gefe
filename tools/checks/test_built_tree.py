"""Self-tests of the check of the built tree."""
import pathlib
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import built_tree  # noqa: E402
import fixtures  # noqa: E402


# trace: TH-32 QLT-04
class BuiltTree(unittest.TestCase):
    def test_a_tree_of_packages_of_the_workspace_is_accepted(self):
        with tempfile.TemporaryDirectory() as folder:
            root = fixtures.write(folder, fixtures.base())
            fixtures.lock(root)
            self.assertEqual(built_tree.problems(root), [])

    def test_a_crate_of_the_core_layer_that_is_built_with_a_package_from_outside_is_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            outside = pathlib.Path(folder) / "outside"
            (outside / "src").mkdir(parents=True)
            (outside / "Cargo.toml").write_text(
                '[package]\nname = "outside"\nversion = "1.0.0"\nedition = "2024"\n', encoding="utf-8")
            (outside / "src" / "lib.rs").write_text("", encoding="utf-8")
            packages = fixtures.base()
            packages["gefe-math"]["dependencies"] = ['outside = { path = "../../../outside", version = "=1.0.0" }']
            inside = pathlib.Path(folder) / "inside"
            inside.mkdir()
            root = fixtures.write(inside, packages)
            fixtures.lock(root)
            problems = built_tree.problems(root)
        # Every crate of the core layer is built with the math crate, and so is the library: each is
        # built with what that crate brings.
        self.assertEqual(len(problems), 5, problems)
        for problem in problems:
            self.assertIn("outside v1.0.0", problem)
            self.assertIn("no package of the workspace", problem)

    def test_what_only_tests_use_is_not_in_the_built_tree(self):
        with tempfile.TemporaryDirectory() as folder:
            outside = pathlib.Path(folder) / "outside"
            (outside / "src").mkdir(parents=True)
            (outside / "Cargo.toml").write_text(
                '[package]\nname = "outside"\nversion = "1.0.0"\nedition = "2024"\n', encoding="utf-8")
            (outside / "src" / "lib.rs").write_text("", encoding="utf-8")
            packages = fixtures.base()
            packages["gefe-math"]["dev-dependencies"] = ['outside = { path = "../../../outside", version = "=1.0.0" }']
            inside = pathlib.Path(folder) / "inside"
            inside.mkdir()
            root = fixtures.write(inside, packages)
            fixtures.lock(root)
            self.assertEqual(built_tree.problems(root), [])

    def test_a_reference_that_is_built_with_a_feature_is_refused(self):
        def tree(switched_on):
            return {"packages": [{"id": "registry#libm@0.2.16", "name": "libm", "version": "0.2.16"},
                                 {"id": "registry#other@1.0.0", "name": "other", "version": "1.0.0"}],
                    "resolve": {"nodes": [{"id": "registry#libm@0.2.16", "features": switched_on},
                                          {"id": "registry#other@1.0.0", "features": ["default", "std"]}]}}
        self.assertEqual(built_tree.with_features(tree([])), [])
        problems = built_tree.with_features(tree(["default", "arch"]))
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("libm 0.2.16 is built with the features arch, default", problems[0])
        problems = built_tree.with_features(tree(["arch"]))
        self.assertIn("libm 0.2.16 is built with the feature arch.", problems[0])

    def test_a_feature_that_another_package_asks_for_is_found_in_a_workspace(self):
        # Through the whole check, with Cargo: a crate named as the reference, with a feature.
        with tempfile.TemporaryDirectory() as folder:
            reference = pathlib.Path(folder) / "libm"
            (reference / "src").mkdir(parents=True)
            (reference / "Cargo.toml").write_text(
                '[package]\nname = "libm"\nversion = "0.2.16"\nedition = "2024"\n\n'
                '[features]\ndefault = ["arch"]\narch = []\n', encoding="utf-8")
            (reference / "src" / "lib.rs").write_text("", encoding="utf-8")
            packages = fixtures.base()
            packages["gefe-math"]["dev-dependencies"] = [
                'libm = { path = "../../../libm", version = "=0.2.16", default-features = false }']
            inside = pathlib.Path(folder) / "inside"
            inside.mkdir()
            root = fixtures.write(inside, packages)
            fixtures.lock(root)
            self.assertEqual(built_tree.problems(root), [])
            # The manifest of the math crate is as before. Another package of the tree asks.
            packages["benches"]["dependencies"] = list(packages["benches"].get("dependencies", [])) + [
                'libm = { path = "../../libm", version = "=0.2.16" }']
            root = fixtures.write(inside, packages)
            fixtures.lock(root)
            problems = built_tree.problems(root)
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("libm 0.2.16 is built with the features arch, default", problems[0])

    def test_a_tree_without_the_reference_is_accepted(self):
        self.assertEqual(built_tree.with_features({"packages": [], "resolve": {"nodes": []}}), [])

    def test_two_versions_of_a_reference_are_each_looked_at(self):
        tree = {"packages": [{"id": "a", "name": "libm", "version": "0.2.16"},
                             {"id": "b", "name": "libm", "version": "0.3.0"}],
                "resolve": {"nodes": [{"id": "a", "features": []}, {"id": "b", "features": ["arch"]}]}}
        problems = built_tree.with_features(tree)
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("libm 0.3.0", problems[0])

    def test_a_workspace_without_its_lock_file_cannot_be_checked(self):
        import workspace
        with tempfile.TemporaryDirectory() as folder:
            root = fixtures.write(folder, fixtures.base())
            with self.assertRaises(workspace.CheckError):
                built_tree.problems(root)


# trace: TH-32 QLT-04 ARC-11
class BuiltTreeOfTheLibrary(unittest.TestCase):
    def problems_where(self, section):
        """The problems of a workspace in which the library alone names a package from outside, in `section`."""
        with tempfile.TemporaryDirectory() as folder:
            outside = pathlib.Path(folder) / "outside"
            (outside / "src").mkdir(parents=True)
            (outside / "Cargo.toml").write_text(
                '[package]\nname = "outside"\nversion = "1.0.0"\nedition = "2024"\n', encoding="utf-8")
            (outside / "src" / "lib.rs").write_text("", encoding="utf-8")
            packages = fixtures.base()
            packages["gefe"][section] = packages["gefe"].get(section, []) + [
                'outside = { path = "../../../outside", version = "=1.0.0" }']
            inside = pathlib.Path(folder) / "inside"
            inside.mkdir()
            root = fixtures.write(inside, packages)
            fixtures.lock(root)
            return built_tree.problems(root)

    def test_a_library_that_is_built_with_a_package_from_outside_is_refused(self):
        problems = self.problems_where("dependencies")
        self.assertEqual(len(problems), 1, problems)
        self.assertTrue(problems[0].startswith("gefe: is built with outside v1.0.0"), problems[0])
        self.assertIn("no package of the workspace", problems[0])

    def test_what_only_the_tests_of_the_library_use_is_not_in_its_built_tree(self):
        self.assertEqual(self.problems_where("dev-dependencies"), [])


if __name__ == "__main__":
    unittest.main()
