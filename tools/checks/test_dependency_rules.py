"""Self-tests of the dependency rules."""
import pathlib
import sys
import tempfile
import unittest
from unittest import mock

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import dependency_rules  # noqa: E402
import fixtures  # noqa: E402


def found(packages):
    with tempfile.TemporaryDirectory() as folder:
        return dependency_rules.problems(fixtures.write(folder, packages))


# trace: ARC-04 TH-32
class DependencyRules(unittest.TestCase):
    def one(self, packages, *words):
        problems = found(packages)
        self.assertEqual(len(problems), 1, problems)
        for word in words:
            self.assertIn(word, problems[0])

    def test_the_workspace_as_designed_is_accepted(self):
        self.assertEqual(found(fixtures.base()), [])

    def test_an_edge_between_engine_and_representation_is_refused_as_a_normal_dependency(self):
        packages = fixtures.base()
        packages["gefe-engine"]["dependencies"].append("gefe-ga")
        self.one(packages, "gefe-engine -> gefe-ga (normal)", "ADR-0002")

    def test_the_same_edge_is_refused_as_a_development_dependency(self):
        packages = fixtures.base()
        packages["gefe-ga"]["dev-dependencies"] = ["gefe-engine"]
        self.one(packages, "gefe-ga -> gefe-engine (dev)", "ADR-0002")

    def test_the_same_edge_is_refused_as_a_build_dependency(self):
        packages = fixtures.base()
        packages["gefe-engine"]["build-dependencies"] = ["gefe-ga"]
        self.one(packages, "gefe-engine -> gefe-ga (build)", "ADR-0002")

    def test_the_math_crate_depends_on_nothing(self):
        packages = fixtures.base()
        packages["gefe-math"]["dev-dependencies"] = ["gefe-core"]
        self.one(packages, "gefe-math -> gefe-core (dev)")

    def test_a_representation_does_not_reach_the_math_crate_around_the_vocabulary(self):
        packages = fixtures.base()
        packages["gefe-ga"]["dependencies"].append("gefe-math")
        self.one(packages, "gefe-ga -> gefe-math (normal)")

    def test_nothing_depends_on_a_helper_package(self):
        packages = fixtures.base()
        packages["gefe-core"]["dev-dependencies"] = ["joint-tests"]
        self.one(packages, "gefe-core -> joint-tests (dev)", "helper")

    def test_a_helper_does_not_depend_on_another_helper(self):
        packages = fixtures.base()
        packages["benches"]["dependencies"].append("joint-tests")
        self.one(packages, "benches -> joint-tests (normal)", "helper")

    def test_a_workspace_without_a_crate_that_the_rules_name_is_refused(self):
        for gone in ("gefe-ga", "gefe", "benches"):
            packages = fixtures.base()
            del packages[gone]
            if gone == "gefe-ga":
                packages["joint-tests"]["dependencies"].remove("gefe-ga")
                packages["gefe"]["dependencies"].remove("gefe-ga")
            self.one(packages, gone, "the workspace does not have it")

    def test_a_package_that_the_rules_do_not_know_is_refused(self):
        packages = fixtures.base()
        packages["gefe-extra"] = {"folder": "crates/gefe-extra"}
        self.one(packages, "gefe-extra", "do not know")

    def test_a_crate_that_was_not_admitted_is_refused(self):
        packages = fixtures.base()
        packages["gefe-core"]["dev-dependencies"] = ['serde = { version = "1", default-features = false }']
        self.one(packages, "gefe-core -> serde (dev)", "not an admitted")

    def test_a_crate_that_is_admitted_for_tests_is_refused_at_run_time(self):
        packages = fixtures.base()
        packages["gefe-core"]["dependencies"].append('proptest = { version = "1", default-features = false }')
        self.one(packages, "gefe-core -> proptest (normal)", "dev only")

    def test_a_crate_that_is_admitted_for_tests_is_accepted_there(self):
        packages = fixtures.base()
        packages["gefe-core"]["dev-dependencies"] = ['proptest = { version = "1", default-features = false }']
        self.assertEqual(found(packages), [])

    def test_the_library_depends_on_the_four_crates_of_the_core_layer(self):
        packages = fixtures.base()
        self.assertEqual(packages["gefe"]["dependencies"], ["gefe-math", "gefe-core", "gefe-engine", "gefe-ga"])
        self.assertEqual(found(packages), [])

    def test_an_edge_that_the_table_of_the_run_layer_does_not_name_is_refused(self):
        # Every edge that the library could have to a crate of gefe is allowed today, so the table is
        # made narrower here.
        with mock.patch.dict(dependency_rules.RUN_LAYER, {"gefe": {"gefe-math", "gefe-core", "gefe-engine"}}):
            self.one(fixtures.base(), "gefe -> gefe-ga (normal)", "ADR-0002")

    def test_a_crate_of_the_core_layer_does_not_depend_on_the_library(self):
        for name in ("gefe-math", "gefe-core", "gefe-engine", "gefe-ga"):
            for section, kind in (("dependencies", "normal"), ("dev-dependencies", "dev"),
                                  ("build-dependencies", "build")):
                packages = fixtures.base()
                # Without the edges of the library to it, which would make a cycle.
                packages["gefe"]["dependencies"] = []
                packages[name].setdefault(section, []).append("gefe")
                self.one(packages, "%s -> gefe (%s)" % (name, kind), "ADR-0002")

    def test_a_third_party_crate_is_no_run_time_dependency_of_the_library(self):
        packages = fixtures.base()
        packages["gefe"]["dependencies"].append('proptest = { version = "1", default-features = false }')
        self.one(packages, "gefe -> proptest (normal)", "dev only")
        packages = fixtures.base()
        packages["gefe"]["dependencies"].append('serde = { version = "1", default-features = false }')
        self.one(packages, "gefe -> serde (normal)", "not an admitted")

    def test_the_library_does_not_depend_on_a_helper_package(self):
        packages = fixtures.base()
        packages["gefe"]["dev-dependencies"] = ["joint-tests"]
        self.one(packages, "gefe -> joint-tests (dev)", "helper")

    def test_a_helper_package_may_depend_on_the_library(self):
        for helper in ("joint-tests", "benches"):
            packages = fixtures.base()
            packages[helper]["dependencies"].append("gefe")
            self.assertEqual(found(packages), [], helper)


if __name__ == "__main__":
    unittest.main()
