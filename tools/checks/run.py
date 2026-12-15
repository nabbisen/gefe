#!/usr/bin/env python3
"""Run the checks of this folder on the repository, and say what each found.

    python3 tools/checks/run.py [ROOT]

`python3 tools/gate.py rules` calls it, after the self-tests of the checks.
The status is 0 only where no check found a problem and every check could be
made. A check that cannot be made is a failure, never a pass.

Standard library only.
"""
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import built_tree  # noqa: E402
import dependency_rules  # noqa: E402
import lock_file  # noqa: E402
import manifests  # noqa: E402
import pinned_files  # noqa: E402
import property_config  # noqa: E402
import workflows  # noqa: E402
from workspace import CheckError  # noqa: E402

CHECKS = (
    ("the dependency rules", dependency_rules),
    ("the manifests", manifests),
    ("the built tree", built_tree),
    ("the lock file", lock_file),
    ("the workflows", workflows),
    ("the pinned files", pinned_files),
    ("the configuration of the property tests", property_config),
)


def main(arguments):
    root = pathlib.Path(arguments[0] if arguments else pathlib.Path(__file__).resolve().parent.parent.parent)
    failed = 0
    for title, check in CHECKS:
        try:
            found = check.problems(root)
        except CheckError as error:
            found = ["the check could not be made: %s" % error]
        if found:
            failed += 1
            print("check of %s: %d problem%s" % (title, len(found), "" if len(found) == 1 else "s"))
            for one in found:
                print("  - %s" % one)
        else:
            print("check of %s: ok" % title)
    print("%d of %d checks found nothing" % (len(CHECKS) - failed, len(CHECKS)))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
