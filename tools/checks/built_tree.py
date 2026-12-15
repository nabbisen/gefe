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
            continue
        # Normal and build edges, for every target that gefe could be built for.
        out = cargo(root, "tree", "--locked", "--offline", "-p", name, "-e", "normal,build",
                    "--target", "all", "--prefix", "none", "--format", "{p}")
        for line in sorted(set(out.splitlines())):
            crate = line.split(" ")[0]
            if crate and crate not in packages:
                found.append("%s: is built with %s, which is no package of the workspace" % (name, line.strip()))
    return found
