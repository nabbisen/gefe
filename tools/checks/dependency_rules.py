"""The dependency rules of ADR-0002, for every edge of every kind.

A package may depend on what the tables below name, and on nothing else. The
tables hold the crates that exist. A package that none of them names is a
problem: the crate is added here in the change that creates it, with the
record that allows its edges.

Standard library only.
"""
from workspace import load

# The crates of the core layer, each with the gefe crates that it may depend
# on: normal, build and development dependencies alike (ADR-0002, rules 1 to 3).
CORE_LAYER = {
    "gefe-math": set(),
    "gefe-core": {"gefe-math"},
    "gefe-engine": {"gefe-core"},
    "gefe-ga": {"gefe-core"},
}

# The crates of the run layer, which may use the standard library, each with
# the gefe crates that it may depend on (ADR-0002, "Run layer"). No crate of
# the core layer depends on one of them.
RUN_LAYER = {
    "gefe": {"gefe-math", "gefe-core", "gefe-engine", "gefe-ga"},
}

# Packages for work that needs crates which may not depend on each other. Each
# may depend on any crate of gefe. No crate depends on one of them.
HELPERS = {"joint-tests", "benches"}

# Third-party crates that are admitted, and for what (ADR-0018). No crate has
# one outside its tests.
ADMITTED = {
    "proptest": {"dev"},
    "chacha20": {"dev"},
    "libm": {"dev"},
}


def problems(root):
    packages, _ = load(root)
    found = []
    crates = {**CORE_LAYER, **RUN_LAYER}
    # The tables name the packages that exist. A check that runs on each
    # package of a set would pass for a set with one member less.
    for name in sorted(set(crates) | HELPERS):
        if name not in packages:
            found.append("%s: the dependency rules name this package, and the workspace does not have it"
                         % name)
    for name in sorted(packages):
        package = packages[name]
        if name not in crates and name not in HELPERS:
            found.append("%s: the dependency rules do not know this package. Add it to "
                         "tools/checks/dependency_rules.py with the record that allows its edges" % name)
            continue
        for dep in package.dependencies:
            edge = "%s -> %s (%s)" % (name, dep.name, dep.kind)
            if dep.name in HELPERS:
                found.append("%s: nothing depends on a helper package" % edge)
            elif dep.name in crates:
                if name in crates and dep.name not in crates[name]:
                    found.append("%s: ADR-0002 does not allow this edge, for any kind of dependency" % edge)
            elif dep.name in ADMITTED:
                if dep.kind not in ADMITTED[dep.name]:
                    found.append("%s: %s is admitted for %s only (ADR-0018)"
                                 % (edge, dep.name, " and ".join(sorted(ADMITTED[dep.name]))))
            else:
                found.append("%s: %s is not an admitted dependency (ADR-0018, ADR-0030)" % (edge, dep.name))
    return found
