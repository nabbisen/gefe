"""The built tree: what each crate of the core layer and of the run layer is built with, outside tests.

It is packages of the workspace only (ADR-0002, rule 1; ADR-0018; ADR-0030).
The crates are those of the two tables of the dependency rules.

And what a reference of the tests is built with: no feature. The reference of
the math functions has a feature that lets it use a routine of the processor.
A manifest of gefe does not ask for it, and the check of the manifests holds
that. But Cargo builds a crate once, with the features that all who use it
ask for together: another crate of the tree that asks for the feature would
switch it on for the tests of gefe as well, and they would compare with the
machine and no longer with the origin's code (RFC 001, "gefe-math").

Standard library only.
"""
import json

from dependency_rules import CORE_LAYER, RUN_LAYER
from workspace import cargo, load

# The references that are built without any feature.
WITHOUT_FEATURES = ("libm",)


def features(metadata, name):
    """The features that Cargo resolved for each version of the crate `name`: version -> features."""
    versions = {package["id"]: package["version"] for package in metadata["packages"] if package["name"] == name}
    return {versions[node["id"]]: sorted(node["features"])
            for node in metadata["resolve"]["nodes"] if node["id"] in versions}


def with_features(metadata):
    """What is wrong with the features of the references, in the tree that `metadata` describes."""
    found = []
    for name in WITHOUT_FEATURES:
        for version, switched_on in sorted(features(metadata, name).items()):
            if switched_on:
                found.append("%s %s is built with the feature%s %s. It is a reference of the tests, and is built "
                             "without any: find the crate that asks for it with `cargo tree -e features -i %s`"
                             % (name, version, "" if len(switched_on) == 1 else "s", ", ".join(switched_on), name))
    return found


def problems(root):
    packages, _ = load(root)
    found = []
    for name in sorted({**CORE_LAYER, **RUN_LAYER}):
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
    # The features of the whole workspace together, tests included, for every target.
    found += with_features(json.loads(cargo(root, "metadata", "--format-version", "1", "--locked")))
    return found
