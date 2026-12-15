"""What every manifest has to hold (ADR-0018, ADR-0029, ADR-0030; RFC 001).

Standard library only.
"""
import re

from workspace import load

# Reference crates of tests are oracles: a silent update would change what
# "correct" means. They are pinned to an exact version (ADR-0030, rule 8).
REFERENCES = {"rand_chacha", "libm"}

EXACT = re.compile(r"^=\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$")


def problems(root):
    packages, workspace = load(root)
    found = []
    shared = workspace.get("workspace", {}).get("package", {})
    for name in sorted(packages):
        package = packages[name]
        where = "%s (%s)" % (name, package.manifest.parent.name + "/Cargo.toml")

        if package.table.get("lints", {}).get("workspace") is not True:
            found.append("%s: does not inherit the lints of the workspace: `[lints] workspace = true`" % where)
        if package.publish != []:
            found.append("%s: `publish = false` is missing. Nothing is published before the owner authorizes it"
                         % where)
        if "custom-build" in package.target_kinds:
            found.append("%s: has a build script (ADR-0029)" % where)
        if "proc-macro" in package.target_kinds:
            found.append("%s: is a procedural macro (ADR-0029)" % where)
        if package.features:
            found.append("%s: has Cargo features %s. Only the facade has one (ADR-0018)"
                         % (where, sorted(package.features)))
        for key in ("version", "edition", "rust-version"):
            if package.table.get("package", {}).get(key) != {"workspace": True}:
                found.append("%s: `%s` is not inherited from the workspace" % (where, key))
        if package.edition != shared.get("edition"):
            found.append("%s: edition %s, and the workspace has %s" % (where, package.edition, shared.get("edition")))

        for dep in package.dependencies:
            edge = "%s -> %s (%s)" % (where, dep.name, dep.kind)
            if dep.name in packages:
                other = packages[dep.name]
                if dep.requirement != "=" + other.version:
                    found.append("%s: requires `%s`. gefe's crates require each other by exact version: `=%s`"
                                 % (edge, dep.requirement, other.version))
                if dep.path is None:
                    found.append("%s: is not a dependency by path" % edge)
                continue
            if dep.path is not None:
                found.append("%s: a path outside the workspace" % edge)
            if dep.source is None or not dep.source.startswith("registry+"):
                found.append("%s: does not come from the public registry" % edge)
            if dep.default_features:
                found.append("%s: takes the default features. Each feature that is used is named (QLT-07)" % edge)
            if dep.name in REFERENCES and not EXACT.match(dep.requirement):
                found.append("%s: requires `%s`. A reference crate is pinned to an exact version"
                             % (edge, dep.requirement))
            if dep.requirement.strip() in ("*", ""):
                found.append("%s: a requirement that accepts anything" % edge)
    return found
