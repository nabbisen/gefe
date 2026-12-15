"""The configuration of the property tests: one module, the same text in every
package that has it, and no property test that goes around it (RFC 001).

A helper package that the crates share would be a dependency between them, so
each package holds a copy of the module and of its tests. This check holds
that the copies are one text.

The module sets every value of the test library's configuration itself. The
library's own way in does not: its macro `proptest!` replaces values by
variables of the environment, and without a configuration it takes a new seed
at every run and writes a file of failures next to the sources. A runner that
a test builds for itself has the same defaults. This check therefore refuses
the names through which a test could go around the module, everywhere but in
the module: the table `AROUND` below.

Two of the names are words that gefe may use for something of its own: a
runner, and a new tree. Those two are refused only in a file that names the
library.

The module itself takes no value from the library's defaults, which read the
environment. Its tests hold the values, and cannot hold where they come from:
a test may not change the environment. So the check refuses a call of
`default` in the code of the module.

The module keeps no file of failures. The check refuses such a file in a
package, by the names that the library gives one: a test that wrote it went
around the module, and a file that somebody put there would be read by no
test.

It is a guard against a mistake, and no proof. It reads the sources as text,
line by line: a comment that holds one of the names is refused too, and a
name that a macro builds, or that stands on two lines, is not seen. Neither
is a source that is no `.rs` file of the package: one that `include!` takes
in, or a module that an attribute places outside the package. A strategy
that takes the library's default range of sizes without naming it, such as
`any::<Vec<u8>>()`, is not seen either. A review reads the tests.

Standard library only.
"""
import pathlib
import re

from workspace import load

MODULE = pathlib.Path("src") / "property_config.rs"
TESTS = pathlib.Path("src") / "property_config" / "tests.rs"
FILES = (MODULE, TESTS)

# What goes around the module, each with what the report says of it, and
# whether it is refused in every source or only in one that names the library.
EVERYWHERE, WITH_THE_LIBRARY = True, False
AROUND = (
    (re.compile(r"\bproptest\s*!"), "the macro `proptest!`", EVERYWHERE),
    # The macro, or the library, under a name that the line above would not see.
    (re.compile(r"\bproptest\s+as\b"), "the library or its macro under another name, `proptest as`", EVERYWHERE),
    # gefe may have a runner of its own, of something else.
    (re.compile(r"\bTestRunner\b"), "a runner of its own, `TestRunner`", WITH_THE_LIBRARY),
    (re.compile(r"\bProptestConfig\b"), "a configuration of its own, `ProptestConfig`", EVERYWHERE),
    (re.compile(r"\btest_runner\s*::\s*Config\b"), "a configuration of its own, `test_runner::Config`", EVERYWHERE),
    # A runner whose type is never written can only be handed to this method.
    # gefe may have a function of that name, for a tree of its own.
    (re.compile(r"\bnew_tree\b"), "a value drawn without `check`, by `new_tree`", WITH_THE_LIBRARY),
    # It builds a runner of the library's defaults inside.
    (re.compile(r"\bcheck_strategy_sanity\b"), "a runner of the library's defaults, in `check_strategy_sanity`",
     EVERYWHERE),
    # The library reads this range from the environment, whatever a configuration says.
    (re.compile(r"\bSizeRange\s*::\s*default\b"), "the library's default range of sizes, `SizeRange::default`, "
                                                   "which the library reads from the environment", EVERYWHERE),
)
# How a source names the library.
THE_LIBRARY = re.compile(r"\bproptest\b")
# What takes a value from a default, in the code of the module.
A_DEFAULT = re.compile(r"\bdefault\s*\(")
# What a build writes, and what git keeps: at the top of a package only. A
# module of a package may have such a name.
SKIP_DIRS = {"target", ".git"}
# The names that the library gives its files of failures: a folder beside the
# sources, or a file beside a source whose extension is `regressions` or ends
# in `-regressions`. A file `known-regressions.md` is none.
FAILURES_FOLDER = "proptest-regressions"
FAILURES_FILE = re.compile(r".+\.(?:[^.]*-)?regressions")


def _sources(directory):
    """The Rust files of a package, in a fixed order."""
    found = []
    for path in sorted(directory.rglob("*.rs")):
        if path.relative_to(directory).parts[0] not in SKIP_DIRS:
            found.append(path)
    return found


def _files_of_failures(directory):
    """The files and folders of a package that have the name of a file of failures."""
    found = []
    for path in sorted(directory.rglob("*")):
        rel = path.relative_to(directory)
        if rel.parts[0] in SKIP_DIRS:
            continue
        if path.name == FAILURES_FOLDER or (FAILURES_FILE.fullmatch(path.name) and not path.is_dir()):
            found.append(rel)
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
            names_the_library = THE_LIBRARY.search(text) is not None
            for number, line in enumerate(text.splitlines(), 1):
                for pattern, what, everywhere in AROUND:
                    if (everywhere or names_the_library) and pattern.search(line):
                        found.append("%s/%s:%d: %s. A property test calls `check` of %s, which sets every "
                                     "value of the configuration" % (name, rel.as_posix(), number, what,
                                                                     MODULE.as_posix()))

    # 4. The module takes no value from a default. Its comments may speak of one.
    for name in sorted(packages):
        path = packages[name].directory / MODULE
        if path.is_file():
            for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
                if not line.lstrip().startswith("//") and A_DEFAULT.search(line):
                    found.append("%s/%s:%d: a value from a default. The defaults of the test library read the "
                                 "environment: the module writes every value out"
                                 % (name, MODULE.as_posix(), number))

    # 5. No package holds a file of failures.
    for name in sorted(packages):
        for rel in _files_of_failures(packages[name].directory):
            found.append("%s/%s: a file of failures of the test library. The property tests keep none: a "
                         "failure prints its seed. Remove it, and find the test that wrote it"
                         % (name, rel.as_posix()))
    return found
