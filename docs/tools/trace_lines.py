"""Read the trace lines of the tests.

A test names what it shows in a comment above it:

    // trace: ENG-09 INV-05 TH-24 LIM-population       in Rust
    # trace: TH-32 TH-49                               in Python

This module finds these lines, decides which tests each one names, and reports
every line that is wrong. generate.py calls it and fills the test column of the
traceability matrix. The rules are those of RFC 001, section "Tests, and how
they are traced".

What a line may stand above, with nothing but attributes, decorators and
comments between:

    #[test] fn name          one test
    mod name { ... }         every test in the block
    mod name;                every test in the file of that module, and below it
    def test_name(...):      one test of a script
    class Name(...):         every test method of the class

A property test is an ordinary test of the first form: it calls the module that
configures the property tests. The test library's own block, `proptest! { ... }`,
is not used in gefe, and a line above one is an error.

A test counts when it runs with every change. One that is ignored, skipped, or
left out by a flag does not, and a line above it is an error. The one exception
is `#[cfg_attr(miri, ignore)]`: such a test runs with every change, and only the
interpreter leaves it out.

The Rust sources are read as text that rustfmt has formatted: a block ends at
the first later line that holds only its closing brace, at the indentation of
the line that opened it. The gate on formatting holds that form.

It uses the standard library only, and writes nothing.
"""
import collections
import pathlib
import re

# Where tests live. A trace line under NOT_TESTS is an error: nothing there runs
# with every change.
RUST_ROOTS = ("crates", "joint-tests")
NOT_TESTS = ("benches",)
PYTHON_ROOTS = ("tools",)
SKIP_DIRS = {"target", ".git", "__pycache__"}

# A comment that was meant as a trace line: "trace" with a colon, or "trace" before a
# name. A sentence that only begins with the word is left alone.
_MEANT = r"[Tt][Rr][Aa][Cc][Ee](?:\s*:|\s+[A-Z]+-[A-Za-z0-9])"

TRACE = re.compile(r"^\s*// trace: (\S+(?: \S+)*)$")
LOOKS_LIKE = re.compile(r"^\s*//[/!]?\s*" + _MEANT)
ATTR = re.compile(r"^\s*#\[.*\]\s*$")
COMMENT = re.compile(r"^\s*//")
FN = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)")
MOD_BLOCK = re.compile(r"^(\s*)(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z_][A-Za-z0-9_]*)\s*\{\s*$")
MOD_FILE = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z_][A-Za-z0-9_]*)\s*;\s*$")
IS_TEST = re.compile(r"^\s*#\[test\]\s*$")
NOT_UNDER_MIRI = re.compile(r"^\s*#\[cfg_attr\(miri, ignore\)\]\s*$")
IGNORED = re.compile(r"^\s*#\[ignore\b")
BY_FLAG = re.compile(r"^\s*#\[cfg(?:_attr)?\(")
CFG_TEST = re.compile(r"^\s*#\[cfg\(test\)\]\s*$")

PY_TRACE = re.compile(r"^\s*# trace: (\S+(?: \S+)*)$")
PY_LOOKS_LIKE = re.compile(r"^\s*#\s*" + _MEANT)
PY_DECORATOR = re.compile(r"^\s*@")
PY_COMMENT = re.compile(r"^\s*#")
PY_DEF = re.compile(r"^(\s*)def\s+([A-Za-z_][A-Za-z0-9_]*)\s*\(")
PY_CLASS = re.compile(r"^(\s*)class\s+([A-Za-z_][A-Za-z0-9_]*)\b.*:\s*$")
PY_SKIPPED = re.compile(r"^\s*@(?:unittest\.)?(?:skip|skipIf|skipUnless|expectedFailure)\b")

Test = collections.namedtuple("Test", "file line name")


class Result:
    """What was found: names by test, and the errors."""

    def __init__(self):
        self.by_test = collections.OrderedDict()   # Test -> list of names, in order
        self.errors = []
        self.lines = 0                             # trace lines read
        self.files = 0                             # source files read

    def add(self, test, names):
        have = self.by_test.setdefault(test, [])
        for n in names:
            if n not in have:
                have.append(n)

    def by_name(self):
        out = collections.defaultdict(list)
        for test in sorted(self.by_test):
            for n in self.by_test[test]:
                out[n].append(test)
        return out


def _files(root, top, suffix):
    base = root / top
    if not base.is_dir():
        return []
    found = []
    # Sorted by the path as text, so that the order is the same on every system.
    for path in sorted(base.rglob("*" + suffix), key=lambda q: q.relative_to(root).as_posix()):
        if not SKIP_DIRS.intersection(path.relative_to(root).parts):
            found.append(path)
    return found


def _lines(path):
    return path.read_text(encoding="utf-8").split("\n")


def _names(res, where, text, known):
    """The names of one trace line, with an error for each that is wrong."""
    res.lines += 1
    names = text.split(" ")
    for n in names:
        if n not in known:
            res.errors.append("%s: the name %s does not exist" % (where, n))
    twice = [n for n, c in collections.Counter(names).items() if c > 1]
    if twice:
        res.errors.append("%s: named twice in one line: %s" % (where, ", ".join(twice)))
    return names


def _target(res, where, lines, i, between, looks_like):
    """The index of the line that a trace line at `i` stands above, and the lines
    between that `between` matches. None, with an error, when there is none."""
    j = i + 1
    held = []
    while j < len(lines) and any(p.match(lines[j]) for p in between) and not looks_like.match(lines[j]):
        held.append(lines[j])
        j += 1
    target = lines[j] if j < len(lines) else ""
    if looks_like.match(target):
        res.errors.append("%s: two trace lines above one item: put the names in one line" % where)
        return None, held
    if not target.strip():
        res.errors.append("%s: a trace line stands directly above a test or a group of tests, "
                          "without an empty line between" % where)
        return None, held
    return j, held


# ------------------------------------------------------------------ Rust
def _runs(attrs):
    """Whether a test with these attributes runs with every change."""
    for a in attrs:
        if NOT_UNDER_MIRI.match(a):
            continue
        if IGNORED.match(a) or BY_FLAG.match(a):
            return False
    return True


def _block_end(lines, start, indent):
    """The index of the line that closes the block opened at `start`."""
    closing = indent + "}"
    for i in range(start + 1, len(lines)):
        if lines[i].rstrip() == closing:
            return i
    return None


def _tests_between(lines, first, last):
    """Tests in lines[first:last] that run with every change: (index of the fn line, name)."""
    out = []
    attrs = []
    for i in range(first, last):
        line = lines[i]
        if ATTR.match(line):
            attrs.append(line)
            continue
        if COMMENT.match(line):
            continue
        m = FN.match(line)
        if m and any(IS_TEST.match(a) for a in attrs) and _runs(attrs):
            out.append((i, m.group(1)))
        attrs = []
    return out


def _module_files(path, name):
    """The file of `mod name;` declared in `path`, and the files of its own modules."""
    stem_dir = path.parent if path.name in ("lib.rs", "main.rs") else path.parent / path.stem
    first = stem_dir / (name + ".rs")
    if not first.is_file():
        return None
    files, todo = [], [first]
    while todo:
        f = todo.pop(0)
        files.append(f)
        for line in _lines(f):
            m = MOD_FILE.match(line)
            if m:
                child = f.parent / f.stem / (m.group(1) + ".rs")
                if child.is_file():
                    todo.append(child)
    return files


def _read_rust(root, res, known, rel):
    for top in NOT_TESTS:
        for path in _files(root, top, ".rs"):
            for n, line in enumerate(_lines(path), 1):
                if LOOKS_LIKE.match(line):
                    res.errors.append("%s:%d: a trace line outside the tests: nothing under %s/ runs with every change"
                                      % (rel(path), n, top))

    for top in RUST_ROOTS:
        for path in _files(root, top, ".rs"):
            res.files += 1
            lines = _lines(path)
            for i, line in enumerate(lines):
                if not LOOKS_LIKE.match(line):
                    continue
                where = "%s:%d" % (rel(path), i + 1)
                m = TRACE.match(line)
                if not m:
                    res.errors.append("%s: not of the form '// trace: NAME NAME': %s" % (where, line.strip()))
                    continue
                names = _names(res, where, m.group(1), known)
                j, held = _target(res, where, lines, i, (ATTR, COMMENT), LOOKS_LIKE)
                if j is None:
                    continue
                attrs = [a for a in held if ATTR.match(a)]
                target = lines[j]

                fn = FN.match(target)
                block = MOD_BLOCK.match(target)
                modfile = MOD_FILE.match(target)
                if fn:
                    if not any(IS_TEST.match(a) for a in attrs):
                        res.errors.append("%s: above the function %s, which is no test" % (where, fn.group(1)))
                    elif any(IGNORED.match(a) for a in attrs):
                        res.errors.append("%s: above the test %s, which is ignored" % (where, fn.group(1)))
                    elif not _runs(attrs):
                        res.errors.append("%s: above the test %s, which a flag can leave out" % (where, fn.group(1)))
                    else:
                        res.add(Test(rel(path), j + 1, fn.group(1)), names)
                    continue
                if not block and not modfile:
                    res.errors.append("%s: above neither a test nor a group of tests: %s" % (where, target.strip()))
                    continue
                if not _runs([a for a in attrs if not CFG_TEST.match(a)]):
                    res.errors.append("%s: above a group of tests that is ignored or that a flag can leave out" % where)
                    continue
                found = []
                if block:
                    end = _block_end(lines, j, block.group(1))
                    if end is None:
                        res.errors.append("%s: the end of the block was not found: is the file formatted?" % where)
                        continue
                    found = [Test(rel(path), k + 1, name) for k, name in _tests_between(lines, j + 1, end)]
                else:
                    files = _module_files(path, modfile.group(1))
                    if files is None:
                        res.errors.append("%s: the file of the module %s was not found" % (where, modfile.group(1)))
                        continue
                    for f in files:
                        flines = _lines(f)
                        found += [Test(rel(f), k + 1, name) for k, name in _tests_between(flines, 0, len(flines))]
                if not found:
                    res.errors.append("%s: above a group without a test that runs with every change" % where)
                for t in found:
                    res.add(t, names)


# ------------------------------------------------------------------ Python
def _indent(line):
    return len(line) - len(line.lstrip(" "))


def _methods(lines, start, indent):
    """Test methods of the class opened at `start`: (index of the def line, name)."""
    out = []
    decorators = []
    for i in range(start + 1, len(lines)):
        line = lines[i]
        if not line.strip():
            continue
        if _indent(line) <= indent:
            break
        if PY_DECORATOR.match(line):
            decorators.append(line)
            continue
        if PY_COMMENT.match(line):
            continue
        m = PY_DEF.match(line)
        if m and m.group(2).startswith("test") and not any(PY_SKIPPED.match(d) for d in decorators):
            out.append((i, m.group(2)))
        decorators = []
    return out


def _read_python(root, res, known, rel):
    for top in PYTHON_ROOTS:
        for path in _files(root, top, ".py"):
            res.files += 1
            lines = _lines(path)
            for i, line in enumerate(lines):
                if not PY_LOOKS_LIKE.match(line):
                    continue
                where = "%s:%d" % (rel(path), i + 1)
                m = PY_TRACE.match(line)
                if not m:
                    res.errors.append("%s: not of the form '# trace: NAME NAME': %s" % (where, line.strip()))
                    continue
                names = _names(res, where, m.group(1), known)
                j, held = _target(res, where, lines, i, (PY_DECORATOR, PY_COMMENT), PY_LOOKS_LIKE)
                if j is None:
                    continue
                skipped = any(PY_SKIPPED.match(d) for d in held)
                target = lines[j]
                fn = PY_DEF.match(target)
                cls = PY_CLASS.match(target)
                if fn:
                    if not fn.group(2).startswith("test"):
                        res.errors.append("%s: above the function %s, which is no test" % (where, fn.group(2)))
                    elif skipped:
                        res.errors.append("%s: above the test %s, which is skipped" % (where, fn.group(2)))
                    else:
                        res.add(Test(rel(path), j + 1, fn.group(2)), names)
                    continue
                if not cls:
                    res.errors.append("%s: above neither a test nor a group of tests: %s" % (where, target.strip()))
                    continue
                if skipped:
                    res.errors.append("%s: above a group of tests that is skipped" % where)
                    continue
                found = [Test(rel(path), k + 1, "%s.%s" % (cls.group(2), name))
                         for k, name in _methods(lines, j, _indent(target))]
                if not found:
                    res.errors.append("%s: above a group without a test that runs with every change" % where)
                for t in found:
                    res.add(t, names)


def read(root, known):
    """Read every trace line under `root`.

    `known` is the set of every name a line may use. Returns a Result.
    """
    root = pathlib.Path(root)
    res = Result()

    def rel(path):
        return path.relative_to(root).as_posix()

    _read_rust(root, res, known, rel)
    _read_python(root, res, known, rel)
    return res
