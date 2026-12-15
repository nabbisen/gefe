"""The workflows of CI: what ADR-0033 and RFC 001 ask of each file.

1. Every action is one of the host's own, and is pinned to a commit.
2. The token only reads, and no secret is used.
3. A runner is named by its version.
4. No workflow states the version of a toolchain or of a tool.
5. Every step installs a toolchain or a tool at the version that
   `gate.py versions` prints, or calls `tools/gate.py`. A workflow contains no
   check of its own.

The standard library has no reader for YAML. This file reads the small part of
the language that a workflow of gefe needs, and refuses everything else: a
construct that it does not know is a problem, and never a pass.

Standard library only.
"""
import pathlib
import re

FOLDER = pathlib.Path(".github") / "workflows"


class Unreadable(Exception):
    def __init__(self, line, text):
        super().__init__("line %d: %s" % (line, text))


# ---------------------------------------------------------------------------
# Reading

def strip_comment(line):
    """The line without its comment. A `#` starts one at the start of a line or after a blank."""
    quote = None
    for i, c in enumerate(line):
        if quote:
            if c == quote:
                quote = None
        elif c in "'\"":
            quote = c
        elif c == "#" and (i == 0 or line[i - 1] in " \t"):
            return line[:i].rstrip()
    return line.rstrip()


def scalar(text, number):
    text = text.strip()
    if len(text) >= 2 and text[0] == text[-1] and text[0] in "'\"":
        return text[1:-1]
    if text[:1] in ("&", "*", "!", "{", ">", "|", "@", "`", "%") or text[:1] in ("'", '"'):
        raise Unreadable(number, "a form of YAML that this check does not read: %s" % text)
    return text


def value(text, number):
    """A value on one line: a scalar, or a list in brackets."""
    text = text.strip()
    if text.startswith("["):
        if not text.endswith("]"):
            raise Unreadable(number, "a list in brackets that does not end on its line")
        inner = text[1:-1].strip()
        return [scalar(part, number) for part in inner.split(",")] if inner else []
    return scalar(text, number)


KEY = re.compile(r"^([A-Za-z_][A-Za-z0-9_-]*):(?:\s+(.*))?$")


class Reader:
    def __init__(self, text):
        self.lines = []       # (number, indent, content)
        self.raw = text.split("\n")
        for number, line in enumerate(self.raw, 1):
            if "\t" in line:
                raise Unreadable(number, "a tab")
            if line.strip() == "---" or line.strip() == "...":
                raise Unreadable(number, "more than one document")
            content = strip_comment(line)
            if content.strip():
                self.lines.append((number, len(content) - len(content.lstrip(" ")), content.strip()))
        self.at = 0

    def peek(self):
        return self.lines[self.at] if self.at < len(self.lines) else None

    def block(self, indent):
        """The mapping or the list whose lines start at `indent`."""
        first = self.peek()
        if first is None or first[1] != indent:
            raise Unreadable(first[0] if first else len(self.raw), "an indentation that does not fit")
        return self.sequence(indent) if first[2].startswith("- ") or first[2] == "-" else self.mapping(indent)

    def child(self, number, indent):
        """What stands below a key that has nothing on its own line."""
        following = self.peek()
        if following is None or following[1] <= indent:
            # A list may stand at the indentation of its key.
            if following is not None and following[1] == indent and following[2].startswith("-"):
                return self.sequence(indent)
            return None
        return self.block(following[1])

    def literal(self, number, indent):
        """The lines of a literal block, `key: |`, as they stand in the file."""
        lines = []
        position = number          # index into raw of the line after the key
        while position < len(self.raw):
            line = self.raw[position]
            if line.strip() and len(line) - len(line.lstrip(" ")) <= indent:
                break
            lines.append(line)
            position += 1
        while self.peek() is not None and self.peek()[0] <= position:
            self.at += 1
        return "\n".join(l.strip() for l in lines if l.strip())

    def entry(self, number, indent, content, into):
        found = KEY.match(content)
        if not found:
            raise Unreadable(number, "not a key with a value: %s" % content)
        key, rest = found.group(1), found.group(2)
        if key in into:
            raise Unreadable(number, "the key `%s` twice" % key)
        if rest is None:
            into[key] = self.child(number, indent)
        elif rest.strip() == "|":
            into[key] = self.literal(number, indent)
        else:
            into[key] = value(rest, number)

    def mapping(self, indent):
        result = {}
        while self.peek() is not None and self.peek()[1] == indent and not self.peek()[2].startswith("- "):
            number, _, content = self.peek()
            self.at += 1
            self.entry(number, indent, content, result)
        following = self.peek()
        if following is not None and following[1] > indent:
            raise Unreadable(following[0], "an indentation that does not fit")
        return result

    def sequence(self, indent):
        result = []
        while self.peek() is not None and self.peek()[1] == indent and self.peek()[2].startswith("-"):
            number, _, content = self.peek()
            self.at += 1
            rest = content[1:].strip()
            if not rest:
                raise Unreadable(number, "a list item without a value on its line")
            if KEY.match(rest):
                # A mapping that starts on the line of its dash. Its keys stand two columns in.
                item = {}
                inner = indent + 2
                self.entry(number, inner, rest, item)
                while self.peek() is not None and self.peek()[1] == inner and not self.peek()[2].startswith("- "):
                    n, _, c = self.peek()
                    self.at += 1
                    self.entry(n, inner, c, item)
                result.append(item)
            else:
                result.append(value(rest, number))
        following = self.peek()
        if following is not None and following[1] > indent:
            raise Unreadable(following[0], "an indentation that does not fit")
        return result


def read(text):
    reader = Reader(text)
    if reader.peek() is None:
        raise Unreadable(1, "an empty file")
    tree = reader.block(0)
    if reader.peek() is not None:
        raise Unreadable(reader.peek()[0], "an indentation that does not fit")
    if not isinstance(tree, dict):
        raise Unreadable(1, "a workflow is a mapping")
    return tree


# ---------------------------------------------------------------------------
# The rules

READ_ONLY = {"contents": "read"}
ACTION = re.compile(r"^actions/[A-Za-z0-9_.-]+(/[A-Za-z0-9_./-]+)?@[0-9a-f]{40}$")
RUNNER = re.compile(r"^(ubuntu|macos|windows)-\d+(\.\d+)?(-arm)?$")
MATRIX = re.compile(r"^\$\{\{ matrix\.([A-Za-z_][A-Za-z0-9_-]*) \}\}$")

# What a line of a `run:` step may be. First the two forms with blanks inside
# are replaced by one word each, then every word is looked at.
VERSION_OF = re.compile(r'"\$\(python3? tools/gate\.py versions [a-z][a-z0-9-]*\)"')
MATRIX_IN_LINE = re.compile(r"\$\{\{ matrix\.[A-Za-z_][A-Za-z0-9_-]* \}\}")
OPTION = re.compile(r"^--[a-z][a-z0-9-]*$")
WORD = re.compile(r"^[A-Za-z][A-Za-z0-9_,-]*$")
STATED = re.compile(r"\d+\.\d+|\b(stable|beta|nightly)\b")

COMMANDS = (
    ("python3", "tools/gate.py"),
    ("python", "tools/gate.py"),
    ("rustup", "toolchain", "install"),
    ("rustup", "target", "add"),
    ("rustup", "component", "add"),
    ("cargo", "install"),
)


def run_line(line):
    """What is wrong with one line of a `run:` step, or None."""
    words = MATRIX_IN_LINE.sub("<matrix>", VERSION_OF.sub("<version>", line)).split()
    command = next((c for c in COMMANDS if tuple(words[:len(c)]) == c), None)
    if command is None:
        return ("it is neither a call of tools/gate.py nor the installation of a toolchain or a tool. "
                "A workflow contains no check of its own")
    rest = words[len(command):]
    wrong = None
    if command[0] in ("python3", "python"):
        if "<version>" in rest:
            wrong = "a call of a gate takes no version"
    elif command == ("cargo", "install"):
        if "--locked" not in rest:
            wrong = "a tool is installed with its lock file: `--locked`"
        elif "--version" not in rest or rest[rest.index("--version") + 1:][:1] != ["<version>"]:
            wrong = ('a tool is installed at the version of tools/versions: '
                     '`--version "$(python3 tools/gate.py versions NAME)"`')
    elif command == ("rustup", "toolchain", "install"):
        if rest[:1] != ["<version>"]:
            wrong = ('a toolchain is installed at the version of tools/versions: '
                     '`"$(python3 tools/gate.py versions NAME)"`')
    # A target or a component: for the toolchain that tools/versions names.
    elif "--toolchain" not in rest or rest[rest.index("--toolchain") + 1:][:1] != ["<version>"]:
        wrong = 'it names no toolchain of tools/versions: `--toolchain "$(python3 tools/gate.py versions NAME)"`'
    if wrong:
        return wrong
    for word in rest:
        if word in ("<version>", "<matrix>"):
            continue
        if not (OPTION.match(word) or WORD.match(word)):
            return "`%s` is no plain word and no option: one command to a line, and nothing of the shell" % word
    return None


def walk(node, path=()):
    """Every mapping of the tree, with the path of keys to it."""
    if isinstance(node, dict):
        yield path, node
        for key, below in node.items():
            yield from walk(below, path + (key,))
    elif isinstance(node, list):
        for index, below in enumerate(node):
            yield from walk(below, path + (str(index),))


def scalars(node):
    if isinstance(node, dict):
        for below in node.values():
            yield from scalars(below)
    elif isinstance(node, list):
        for below in node:
            yield from scalars(below)
    elif isinstance(node, str):
        yield node


def problems_of(text):
    """What is wrong with the text of one workflow."""
    try:
        tree = read(text)
    except Unreadable as error:
        return ["cannot be read, and what cannot be read is refused: %s" % error]
    found = []

    # 2. The token only reads, and no secret.
    if tree.get("permissions") != READ_ONLY:
        found.append("the workflow does not begin with `permissions:` holding `contents: read` and nothing else")
    for path, mapping in walk(tree):
        if path and "permissions" in mapping and mapping["permissions"] != READ_ONLY:
            found.append("%s: `permissions` gives the token more than `contents: read`" % "/".join(path))
    triggers = tree.get("on")
    names = triggers if isinstance(triggers, (dict, list)) else [triggers]
    if "pull_request_target" in names:
        found.append("`pull_request_target` runs code from outside with the rights of the repository")
    for text_value in scalars(tree):
        if re.search(r"\bsecrets\b", text_value):
            found.append("a secret is used: `%s`" % text_value.splitlines()[0])

    jobs = tree.get("jobs")
    if not isinstance(jobs, dict) or not jobs:
        return found + ["the workflow has no job"]
    lists_of_runners = set()      # (job, key of its matrix) whose list names the runners
    for name in jobs:
        job = jobs[name]
        if not isinstance(job, dict):
            found.append("job %s: is no mapping" % name)
            continue
        if "uses" in job:
            found.append("job %s: calls another workflow, which this check cannot read" % name)
            continue

        # 3. The runner.
        runner = job.get("runs-on")
        runners = []
        if isinstance(runner, str) and MATRIX.match(runner):
            key = MATRIX.match(runner).group(1)
            lists_of_runners.add((name, key))
            matrix = (job.get("strategy") or {}).get("matrix") if isinstance(job.get("strategy"), dict) else None
            values = matrix.get(key) if isinstance(matrix, dict) else None
            if not isinstance(values, list) or not values:
                found.append("job %s: the runner is `matrix.%s`, and the matrix has no such list" % (name, key))
            else:
                runners = values
        elif isinstance(runner, str):
            runners = [runner]
        else:
            found.append("job %s: names no runner as one name" % name)
        for one in runners:
            if not isinstance(one, str) or not RUNNER.match(one):
                found.append("job %s: the runner `%s` is not named by its version, as `ubuntu-24.04` is" % (name, one))

        # 1 and 5. The steps.
        steps = job.get("steps")
        if not isinstance(steps, list) or not steps:
            found.append("job %s: has no step" % name)
            continue
        for index, step in enumerate(steps, 1):
            where = "job %s, step %d" % (name, index)
            if not isinstance(step, dict) or ("uses" in step) == ("run" in step):
                found.append("%s: has to hold either `uses` or `run`" % where)
                continue
            if "shell" in step:
                found.append("%s: names a shell of its own" % where)
            if "uses" in step:
                if not isinstance(step["uses"], str) or not ACTION.match(step["uses"]):
                    found.append("%s: `%s` is not an action of the host that is pinned to a commit: "
                                 "`actions/NAME@` and the 40 digits of the commit" % (where, step["uses"]))
                continue
            if not isinstance(step["run"], str) or not step["run"].strip():
                found.append("%s: `run` holds no command" % where)
                continue
            for line in step["run"].splitlines():
                wrong = run_line(line)
                if wrong:
                    found.append("%s: `%s`: %s" % (where, line, wrong))

    # 4. No version of a toolchain or of a tool. The names of runners carry the
    # version of a system, which rule 3 asks for, and are left out here.
    stated = []
    for path, mapping in walk(tree):
        for key, below in mapping.items():
            if key in ("runs-on", "uses"):
                continue
            if path[-2:] == ("strategy", "matrix") and path[:1] == ("jobs",) and (path[1], key) in lists_of_runners:
                continue
            values = [below] if isinstance(below, str) else below if isinstance(below, list) else []
            for one in values:
                for line in (one.splitlines() if isinstance(one, str) else []):
                    hit = STATED.search(MATRIX_IN_LINE.sub("", VERSION_OF.sub("", line)))
                    if hit:
                        text = "`%s` states a version (`%s`). A version stands in tools/versions only" \
                               % (line, hit.group(0))
                        if text not in stated:
                            stated.append(text)
    return found + stated


def problems(root):
    folder = pathlib.Path(root) / FOLDER
    if not folder.is_dir():
        return []
    found = []
    for path in sorted(folder.iterdir()):
        if path.suffix not in (".yml", ".yaml"):
            found.append("%s: a file in the folder of the workflows that is no workflow" % path.name)
            continue
        text = path.read_text(encoding="utf-8")
        found.extend("%s: %s" % (path.name, one) for one in problems_of(text))
    return found
