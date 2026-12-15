"""The configuration of the property tests: one module, the same text in every
package that has it, and no property test that goes around it (RFC 001).

A helper package that the crates share would be a dependency between them, so
each package holds a copy of the module and of its tests. This check holds
that the copies are one text.

The module sets every value of the test library's configuration itself. The
library's own way in does not: its macro `proptest!` replaces values by
variables of the environment, and without a configuration it takes a new seed
at every run and writes a file of failures next to the sources. A runner that
a test builds for itself has the same defaults. This check therefore holds
that both names stand in the module only. It reads the sources as text: a
comment that holds one of the names is refused too.

Standard library only.
"""
import pathlib
import re

from workspace import load

MODULE = pathlib.Path("src") / "property_config.rs"
TESTS = pathlib.Path("src") / "property_config" / "tests.rs"
FILES = (MODULE, TESTS)

# What goes around the module, each with what the report says of it.
AROUND = (
    (re.compile(r"\bproptest\s*!"), "the macro `proptest!`"),
    (re.compile(r"\bTestRunner\b"), "a runner of its own, `TestRunner`"),
    (re.compile(r"\bProptestConfig\b"), "a configuration of its own, `ProptestConfig`"),
)
SKIP_DIRS = {"target", ".git"}


def _sources(directory):
    """The Rust files of a package, in a fixed order."""
    found = []
    for path in sorted(directory.rglob("*.rs")):
        if not SKIP_DIRS.intersection(path.relative_to(directory).parts):
            found.append(path)
    return found


def problems(root):
    packages, _ = load(root)
    found = []

    # 1. A package holds the module and its tests, or neither.
    for name in sorted(packages):
        held = [f for f in FILES if (packages[name].directory / f).is_file()]
        if len(held) == 1:
            missing = [f for f in FILES if f not in held][0]
            found.append("%s: has %s without %s. The module and its tests are copied together"
                         % (name, held[0].as_posix(), missing.as_posix()))

    # 2. The copies are one text.
    for file in FILES:
        copies = {}
        for name in sorted(packages):
            path = packages[name].directory / file
            if path.is_file():
                copies[name] = path.read_bytes()
        if len(set(copies.values())) > 1:
            first = sorted(copies)[0]
            found += ["%s/%s differs from the copy of %s" % (name, file.as_posix(), first)
                      for name in sorted(copies) if copies[name] != copies[first]]

    # 3. No property test goes around the module.
    for name in sorted(packages):
        directory = packages[name].directory
        for path in _sources(directory):
            rel = path.relative_to(directory)
            if rel == MODULE:
                continue
            text = path.read_text(encoding="utf-8")
            for number, line in enumerate(text.splitlines(), 1):
                for pattern, what in AROUND:
                    if pattern.search(line):
                        found.append("%s/%s:%d: %s. A property test calls `check` of %s, which sets every "
                                     "value of the configuration" % (name, rel.as_posix(), number, what,
                                                                     MODULE.as_posix()))
    return found
