"""Self-tests of the check of the manifests."""
import pathlib
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import fixtures  # noqa: E402
import manifests  # noqa: E402


def found(packages):
    with tempfile.TemporaryDirectory() as folder:
        return manifests.problems(fixtures.write(folder, packages))


# trace: TH-32
class Manifests(unittest.TestCase):
    def one(self, packages, *words):
        problems = found(packages)
        self.assertEqual(len(problems), 1, problems)
        for word in words:
            self.assertIn(word, problems[0])

    def test_the_workspace_as_designed_is_accepted(self):
        self.assertEqual(found(fixtures.base()), [])

    def test_a_package_that_does_not_inherit_the_lints_is_refused(self):
        packages = fixtures.base()
        packages["gefe-ga"]["lints"] = False
        self.one(packages, "gefe-ga", "does not inherit the lints")

    def test_a_package_with_lints_of_its_own_is_refused(self):
        packages = fixtures.base()
        packages["gefe-ga"]["lints"] = False
        packages["gefe-ga"]["extra"] = '[lints.rust]\nunsafe_code = "forbid"\n'
        self.one(packages, "gefe-ga", "does not inherit the lints")

    def test_a_package_that_could_be_published_is_refused(self):
        packages = fixtures.base()
        packages["gefe-core"]["publish"] = False
        self.one(packages, "gefe-core", "publish = false")

    def test_a_build_script_is_refused(self):
        packages = fixtures.base()
        packages["gefe-math"]["build_script"] = True
        self.one(packages, "gefe-math", "build script")

    def test_a_procedural_macro_is_refused(self):
        packages = fixtures.base()
        packages["gefe-core"]["proc_macro"] = True
        self.one(packages, "gefe-core", "procedural macro")

    def test_a_cargo_feature_is_refused(self):
        packages = fixtures.base()
        packages["gefe-engine"]["features"] = "fast = []"
        self.one(packages, "gefe-engine", "features", "fast")

    def test_a_version_of_its_own_is_refused(self):
        packages = fixtures.base()
        packages["benches"]["version"] = 'version = "0.1.0-dev"'
        self.one(packages, "benches", "`version` is not inherited")

    def test_a_minimum_rust_version_of_its_own_is_refused(self):
        packages = fixtures.base()
        packages["benches"]["rust-version"] = 'rust-version = "1.90"'
        self.one(packages, "benches", "`rust-version` is not inherited")

    def test_an_edition_of_its_own_is_refused(self):
        packages = fixtures.base()
        packages["benches"]["edition"] = 'edition = "2021"'
        problems = found(packages)
        self.assertEqual(len(problems), 2, problems)
        self.assertIn("`edition` is not inherited", problems[0])
        self.assertIn("edition 2021", problems[1])

    def test_a_requirement_between_crates_of_gefe_that_is_not_exact_is_refused(self):
        packages = fixtures.base()
        packages["gefe-core"]["dependencies"] = ['gefe-math = { path = "../gefe-math", version = "0.1.0-dev" }']
        self.one(packages, "gefe-core", "gefe-math", "exact version")

    def test_a_dependency_on_a_crate_of_gefe_without_its_path_is_refused(self):
        packages = fixtures.base()
        packages["gefe-core"]["dependencies"] = ['gefe-math = "=0.1.0-dev"']
        self.one(packages, "gefe-core", "gefe-math", "not a dependency by path")

    def test_a_reference_crate_that_is_not_pinned_is_refused(self):
        packages = fixtures.base()
        packages["gefe-math"]["dev-dependencies"] = ['libm = { version = "0.2", default-features = false }']
        self.one(packages, "gefe-math", "libm", "pinned to an exact version")

    def test_a_reference_crate_that_is_pinned_is_accepted(self):
        packages = fixtures.base()
        packages["gefe-math"]["dev-dependencies"] = ['libm = { version = "=0.2.16", default-features = false }']
        self.assertEqual(found(packages), [])

    def test_a_dependency_from_a_repository_is_refused(self):
        packages = fixtures.base()
        packages["gefe-core"]["dev-dependencies"] = [
            'proptest = { git = "https://example.invalid/proptest", default-features = false }']
        problems = found(packages)
        self.assertTrue(any("does not come from the public registry" in p for p in problems), problems)

    def test_a_path_outside_the_workspace_is_refused(self):
        packages = fixtures.base()
        packages["gefe-core"]["dev-dependencies"] = ['outside = { path = "../../../outside", version = "=1.0.0" }']
        with tempfile.TemporaryDirectory() as folder:
            outside = pathlib.Path(folder) / "outside"
            (outside / "src").mkdir(parents=True)
            (outside / "Cargo.toml").write_text(
                '[package]\nname = "outside"\nversion = "1.0.0"\nedition = "2024"\n', encoding="utf-8")
            (outside / "src" / "lib.rs").write_text("", encoding="utf-8")
            inside = pathlib.Path(folder) / "inside"
            inside.mkdir()
            problems = manifests.problems(fixtures.write(inside, packages))
        self.assertTrue(any("a path outside the workspace" in p for p in problems), problems)

    def test_a_requirement_that_accepts_anything_is_refused(self):
        packages = fixtures.base()
        packages["gefe-core"]["dev-dependencies"] = ['proptest = { version = "*", default-features = false }']
        self.one(packages, "gefe-core", "proptest", "accepts anything")


# trace: TH-32 QLT-07
class DefaultFeatures(unittest.TestCase):
    def one(self, packages, *words):
        problems = found(packages)
        self.assertEqual(len(problems), 1, problems)
        for word in words:
            self.assertIn(word, problems[0])

    def test_a_default_feature_is_refused(self):
        packages = fixtures.base()
        packages["gefe-core"]["dev-dependencies"] = ['proptest = "1"']
        self.one(packages, "gefe-core", "proptest", "default features")

    def test_a_named_feature_without_the_defaults_is_accepted(self):
        packages = fixtures.base()
        packages["gefe-core"]["dev-dependencies"] = [
            'proptest = { version = "1", default-features = false, features = ["std"] }']
        self.assertEqual(found(packages), [])


if __name__ == "__main__":
    unittest.main()
