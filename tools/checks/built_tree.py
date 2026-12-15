"""The built tree: what each crate of the core layer is built with, outside tests.

It is packages of the workspace only (ADR-0002, rule 1; ADR-0030).

Standard library only.
"""
from dependency_rules import CORE_LAYER
from workspace import cargo, load


def problems(root):
    packages, _ = load(root)
    found = []
    for name in sorted(CORE_LAYER):
        if name not in packages:
            # The check of the dependency rules reports a crate that is missing.
            continue
        # Normal and build edges, for every target that gefe could be built for.
        # Whether Cargo may fetch is the caller's to say, as for the lock file.
        out = cargo(root, "tree", "--locked", "-p", name, "-e", "normal,build",
                    "--target", "all", "--prefix", "none", "--format", "{p}")
        for line in sorted(set(out.splitlines())):
            crate = line.split(" ")[0]
            if crate and crate not in packages:
                found.append("%s: is built with %s, which is no package of the workspace" % (name, line.strip()))
    return found
