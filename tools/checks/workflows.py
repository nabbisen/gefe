"""The workflows of CI: what ADR-0033 and RFC 001 ask of each file.

1. Every action is one of the host's own, is pinned to a commit, and is one of
   the table below, with the settings that the table names.
2. The token only reads, and no secret is used.
3. A runner is named by its version.
4. No workflow states the version of a toolchain or of a tool.
5. Every step installs a toolchain or a tool at the version that
   `gate.py versions` prints, or calls a gate of `tools/gate.py`. A workflow
   contains no check of its own.
6. A step that fails fails the run: nothing is skipped, and nothing may fail
   but the job of the notice `latest`.

**Everything is refused that is not named here.** The rules are lists of what
a workflow may hold: the keys at each level, the settings of each action, the
gates and their options, the tools that are installed. A key, a setting or a
word that a list does not name is a problem, also where it would be harmless.
A list of what is forbidden would pass whatever its author did not think of,
and the host has many ways to run code or to hide a failure: a shell of
another kind, a container, an expression, a variable that a tool reads, a
step that may fail.

A value of a matrix is pasted into a line by the host before a shell reads
it. The check therefore reads each line once for every value, as the shell
will see it.

The standard library has no reader for YAML. This file reads the small part of
the language that a workflow of gefe needs, and refuses everything else: a
construct that it does not know is a problem, and never a pass. What it
accepts has to be YAML to every other reader too. The service refuses a file
that is none and creates no job, and a workflow that a schedule starts then
never runs and fails nothing. So a value has a form that is named here, with
quotes and without, and so has an item of a list and a block of lines.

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

def strip_comment(line, number):
    """The line without its comment. A `#` starts one at the start of a line or after a blank.

    Where a line holds a quote, two readers can disagree about where a text
    ends, and so about what is a comment and what is the next key. Every form
    in which they could is refused here: a quote that is still open at the end
    of its line, since YAML lets a quoted text run on over lines; a quote
    directly after the end of a quoted text, which is how YAML writes a quote
    inside one; a backslash inside double quotes; and a `#` after a blank
    inside quotes, which is a comment where the text around it is no quoted
    text to YAML.
    """
    quote = None
    closed = False        # the character before this one ended a quoted text
    for i, c in enumerate(line):
        if quote:
            if c == "\\" and quote == '"':
                raise Unreadable(number, "a backslash inside double quotes")
            if c == "#" and line[i - 1] in " \t":
                raise Unreadable(number, "a `#` after a blank inside quotes")
            if c == quote:
                quote = None
                closed = True
            continue
        if c in "'\"":
            if closed:
                raise Unreadable(number, "a quote directly after a quoted text")
            quote = c
        elif c == "#" and (i == 0 or line[i - 1] in " \t"):
            return line[:i].rstrip()
        closed = False
    if quote:
        raise Unreadable(number, "a quote that is still open at the end of its line")
    return line.rstrip()


def is_item(content):
    """Whether a line is an item of a list: a dash, and then a blank or nothing."""
    return content == "-" or content.startswith("- ")


# How a value without quotes begins. Every other first character means
# something to YAML: a list, a key, an anchor, a tag, a block, a comment.
PLAIN_START = re.compile(r"^[A-Za-z0-9$~]")
# An item of a list in brackets, where a comma and a bracket mean something too.
WORD = re.compile(r"^[A-Za-z0-9][A-Za-z0-9_.-]*$")


def scalar(text, number):
    text = text.strip()
    if len(text) >= 2 and text[0] == text[-1] and text[0] in "'\"":
        if text[0] in text[1:-1]:
            raise Unreadable(number, "a quoted text that holds its own quote: %s" % text)
        return text[1:-1]
    if text[:1] in ("|", ">"):
        raise Unreadable(number, "a block of lines in a form that this check does not read: %s. It reads `|` "
                                 "alone, with the lines below it" % text)
    if not PLAIN_START.match(text):
        raise Unreadable(number, "a value without quotes begins with a letter, a digit, `$` or `~`: %s" % text)
    if ": " in text or text.endswith(":"):
        # To YAML this is a key inside a value, which is no value.
        raise Unreadable(number, "a colon before a blank or at the end of a value without quotes: %s" % text)
    return text


def value(text, number):
    """A value on one line: a scalar, or a list in brackets."""
    text = text.strip()
    if text.startswith("["):
        if not text.endswith("]"):
            raise Unreadable(number, "a list in brackets that does not end on its line")
        inner = text[1:-1].strip()
        parts = [part.strip() for part in inner.split(",")] if inner else []
        for part in parts:
            if not WORD.match(part):
                raise Unreadable(number, "an item of a list in brackets that is no plain word: `%s`" % part)
        return parts
    return scalar(text, number)


KEY = re.compile(r"^([A-Za-z_][A-Za-z0-9_-]*):(?:\s+(.*))?$")
# The keys that may hold a block of lines, `key: |`: the commands of a step,
# and the folders of a cache. YAML ends such a block with a line break, which
# this check drops, so that for another key the two would read different texts.
BLOCKS = ("run", "path")


class Reader:
    def __init__(self, text):
        self.lines = []       # (number, indent, content)
        self.raw = text.split("\n")
        for number, line in enumerate(self.raw, 1):
            if "\t" in line:
                raise Unreadable(number, "a tab")
            if any(ord(c) < 32 or ord(c) == 127 for c in line.rstrip("\r")) or "\r" in line.rstrip("\r"):
                raise Unreadable(number, "a control character")
            if not line.isascii():
                # A blank of another kind is a blank to this check and none to a shell.
                raise Unreadable(number, "a character outside ASCII")
            line = line.rstrip("\r")
            if line.endswith(" "):
                # In a block of lines a blank at the end is part of the text, and a line
                # of blanks alone can end the block or break it.
                raise Unreadable(number, "a blank at the end of a line")
            if line.strip() == "---" or line.strip() == "...":
                raise Unreadable(number, "more than one document")
            content = strip_comment(line, number)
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
        return self.sequence(indent) if is_item(first[2]) else self.mapping(indent)

    def child(self, number, indent):
        """What stands below a key that has nothing on its own line."""
        following = self.peek()
        if following is None or following[1] <= indent:
            # A list may stand at the indentation of its key.
            if following is not None and following[1] == indent and is_item(following[2]):
                return self.sequence(indent)
            return None
        return self.block(following[1])

    def literal(self, number, indent):
        """The lines of a literal block, `key: |`, as they stand in the file."""
        lines = []
        position = number          # index into raw of the line after the key
        first = None               # the indentation of the first line of the block
        while position < len(self.raw):
            line = self.raw[position].rstrip("\r")
            width = len(line) - len(line.lstrip(" "))
            if line.strip() and width <= indent:
                break
            if line.strip():
                first = width if first is None else first
                if width < first:
                    raise Unreadable(position + 1, "a line of a block that stands to the left of its first line")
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
            if key not in BLOCKS:
                raise Unreadable(number, "a block of lines, `|`, for `%s`. Only %s may hold one"
                                 % (key, " and ".join("`%s`" % one for one in BLOCKS)))
            into[key] = self.literal(number, indent)
        else:
            into[key] = value(rest, number)

    def mapping(self, indent):
        result = {}
        while self.peek() is not None and self.peek()[1] == indent and not is_item(self.peek()[2]):
            number, _, content = self.peek()
            self.at += 1
            self.entry(number, indent, content, result)
        following = self.peek()
        if following is not None and following[1] > indent:
            raise Unreadable(following[0], "an indentation that does not fit")
        return result

    def sequence(self, indent):
        result = []
        while self.peek() is not None and self.peek()[1] == indent and is_item(self.peek()[2]):
            number, _, content = self.peek()
            self.at += 1
            rest = content[1:].strip()
            if not rest:
                raise Unreadable(number, "a list item without a value on its line")
            if content.startswith("-  "):
                # The keys below stand two columns in from the dash, and YAML asks
                # for them under the first one.
                raise Unreadable(number, "more than one blank after the dash of a list item")
            if KEY.match(rest):
                # A mapping that starts on the line of its dash. Its keys stand two columns in.
                item = {}
                inner = indent + 2
                self.entry(number, inner, rest, item)
                while self.peek() is not None and self.peek()[1] == inner and not is_item(self.peek()[2]):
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
# The rules: what a workflow may hold

READ_ONLY = {"contents": "read"}
BASH = {"run": {"shell": "bash"}}
# How a runner is named: by its version, and never as `latest`.
RUNNER = re.compile(r"^(ubuntu|macos|windows)-\d+(\.\d+)?(-arm)?$")
# The runners that a workflow may use. A name that the service does not know
# starts no job and fails nothing, so the form above is not enough. A name is
# entered here by the change that first uses it, after it was looked up in the
# service's own list of runners, and that change is reviewed.
RUNNERS = (
    # Looked up on 2026-12-16 in the table "Available Images" of the service's
    # repository of runner images: each is the version that the name of its
    # system with `latest` stands for on that day.
    "ubuntu-26.04",
    "macos-26",
    "windows-2025",
)
# A line of a schedule: a minute, an hour, and a day of the week. A day of a
# month can be one that never comes, and a workflow that never starts fails
# nothing.
CRON = re.compile(r"^([0-9]|[1-5][0-9]) ([0-9]|1[0-9]|2[0-3]) \* \* [0-6]$")
PINNED = re.compile(r"^(actions/[A-Za-z0-9_.-]+)@[0-9a-f]{40}$")
MATRIX = re.compile(r"^\$\{\{ matrix\.([A-Za-z_][A-Za-z0-9_-]*) \}\}$")
MATRIX_IN_LINE = re.compile(r"\$\{\{ matrix\.([A-Za-z_][A-Za-z0-9_-]*) \}\}")
EXPRESSION = re.compile(r"\$\{\{(.*?)\}\}")
STATED = re.compile(r"\d+\.\d+|\b(stable|beta|nightly)\b")

# The gates that a workflow may call, and the options of a call. `--ci` is not
# an option here: every call has it. `prepush` is for a developer's machine,
# and `versions` checks nothing.
GATES = ("fmt", "lint", "test", "nostd", "msrv", "rules", "deny", "docs", "stress", "miri", "latest",
         "mutants", "bench")
GATE_OPTIONS = {"--fresh": ("test",)}
# The job of this gate may fail without failing the run (RFC 001, "CI").
NOTICE = "latest"

# What `gate.py versions NAME` may be asked for: a toolchain, or a tool.
TOOLCHAINS = ("rust", "nightly", "msrv", "latest")
TOOLS = ("cargo-deny", "cargo-mutants", "mdbook")

# The keys of each level.
WORKFLOW_KEYS = ("name", "on", "permissions", "defaults", "jobs")
TRIGGERS = ("push", "pull_request", "workflow_dispatch", "schedule")
# No job waits for another: the service skips a job whose need failed, and a
# job that is skipped is not a job that failed.
JOB_KEYS = ("name", "runs-on", "strategy", "timeout-minutes", "continue-on-error", "steps")
STRATEGY_KEYS = ("fail-fast", "matrix")

PLAIN = re.compile(r"^[A-Za-z][A-Za-z0-9_-]*$")
NUMBER = re.compile(r"^[0-9]{1,6}$")
# What a cache is keyed by: the lock file and the file of the versions, so that
# a change to a dependency, a toolchain or a tool starts from nothing.
HASH = "${{ hashFiles('Cargo.lock', 'tools/versions') }}"
# What an expression may read: a value of the matrix, the system of the runner, and that hash.
READABLE = re.compile(r"^ (matrix\.[A-Za-z_][A-Za-z0-9_-]*|runner\.os|"
                      r"hashFiles\('Cargo\.lock', 'tools/versions'\)) $")
# What a cache may hold: what a build writes, and what Cargo fetched or
# installed. Never a folder of the repository's own files: a cache that is
# put back after the copy would replace the commit of the run by older files.
CACHED = ("target", "~/.cargo/bin", "~/.cargo/registry", "~/.cargo/git")
KEY_PART = re.compile(r"^([a-z0-9]+|\$\{\{ runner\.os \}\}|\$\{\{ matrix\.[A-Za-z_][A-Za-z0-9_-]* \}\})$")


def _false(value):
    return None if value == "false" else "has to be `false`"


def _number(value):
    return None if isinstance(value, str) and NUMBER.match(value) else "has to be a number"


def _paths(value):
    lines = value.splitlines() if isinstance(value, str) else []
    if not lines or len(set(lines)) != len(lines) or not all(line in CACHED for line in lines):
        return "has to be one of %s, or several of them, one to a line" % ", ".join(CACHED)
    return None


def _key(value):
    """Parts joined by `-`: words, the system of the runner, values of the matrix. The hash is the last."""
    wrong = ("has to be parts joined by `-`, with `${{ runner.os }}` among them and `%s` as the last. "
             "A part is a word of small letters and digits, or a value of the matrix" % HASH)
    if not isinstance(value, str) or not value.endswith("-" + HASH):
        return wrong
    parts = value[:-len("-" + HASH)].split("-")
    if "${{ runner.os }}" not in parts or not all(KEY_PART.match(part) for part in parts):
        return wrong
    return None


# The actions that a workflow may use, each with its settings: name -> (the
# settings that it has to have, the settings that it may have). A setting is a
# function that says what is wrong with a value, or None.
ACTIONS = {
    # The token of the run is not left behind in the copy, where a later step could read it.
    "actions/checkout": ({"persist-credentials": _false}, {"fetch-depth": _number}),
    "actions/cache": ({"path": _paths, "key": _key}, {}),
}

# The commits at which an action may be used: commit -> the version that it
# is, as the action's own repository names it. Forty digits alone do not show
# that a commit is one of the action: the service also finds a commit that
# exists only in a copy of the action's repository under another account. A
# commit is entered here by the change that first uses it, after it was looked
# up in the action's repository, and that change is reviewed.
COMMITS = {
    # Each looked up on 2026-12-16 in the list of tags of the action's own
    # repository: the commit that the tag of its newest release names.
    "actions/checkout": {"3d3c42e5aac5ba805825da76410c181273ba90b1": "v7.0.1"},
    "actions/cache": {"55cc8345863c7cc4c66a329aec7e433d2d1c52a9": "v6.1.0"},
}


def expressions(text):
    """What is wrong with the expressions of a text, as a list."""
    found = []
    for inner in EXPRESSION.findall(text):
        if not READABLE.match(inner):
            found.append("the expression `${{%s}}` reads something else than a value of the matrix, the "
                         "system of the runner, or the hash of the lock file and of `tools/versions`" % inner)
    if "${{" in EXPRESSION.sub("", text) or "}}" in EXPRESSION.sub("", text):
        found.append("an expression that does not end on its line: `%s`" % text.splitlines()[0])
    return found


# A version that `gate.py versions` prints, as a shell writes it: a word of
# its own, with a blank or an end of the line on each side, because a shell
# glues it to whatever touches it. In a line it is replaced by one word that
# begins with a character which no file may hold.
VERSION_OF = re.compile(r'(?<!\S)"\$\(python3? tools/gate\.py versions ([a-z][a-z0-9-]*)\)"(?!\S)')
MARK = "\x00"


def words_of(line):
    """The words of a line. A version of tools/versions is one word: the mark, and its name."""
    return VERSION_OF.sub(lambda found: " %s%s " % (MARK, found.group(1)), line).split()


def versions_in(words):
    return [word[1:] for word in words if word.startswith(MARK)]


def run_line(line):
    """What is wrong with one line of a `run:` step, as the shell will see it, or None."""
    if "${{" in line:
        return "an expression that is no value of the matrix"
    words = words_of(line)
    # First what the command asks for, so that the report names it. Then every
    # word: a command that is right in its form still holds nothing of the shell.
    wrong = command_line(words)
    if wrong:
        return wrong
    for word in words:
        if MARK in word[1:] or (not word.startswith(MARK) and not re.match(r"^(--)?[A-Za-z][A-Za-z0-9_,./-]*$", word)):
            return "`%s` is no plain word and no option: one command to a line, and nothing of the shell" \
                   % word.replace(MARK, "")
    return None


def command_line(words):
    """What is wrong with the words of a line as a command, or None."""
    if words[:2] in (["python3", "tools/gate.py"], ["python", "tools/gate.py"]):
        rest = words[2:]
        if not rest or rest[0] not in GATES:
            return "it calls no gate that a workflow may call: %s" % ", ".join(GATES)
        if versions_in(rest):
            return "a call of a gate takes no version"
        options = rest[1:]
        if "--ci" not in options:
            return "a gate is called with `--ci` in a workflow"
        for option in options:
            if option == "--ci":
                continue
            if option not in GATE_OPTIONS or rest[0] not in GATE_OPTIONS[option]:
                return "`%s` is no option of the gate `%s` in a workflow" % (option, rest[0])
        if len(set(options)) != len(options):
            return "an option twice"
        return None
    if words[:3] == ["rustup", "toolchain", "install"]:
        rest = words[3:]
        if len(rest) < 1 or not rest[0].startswith(MARK) or rest[0][1:] not in TOOLCHAINS:
            return ('a toolchain is installed at the version of tools/versions: '
                    '`"$(python3 tools/gate.py versions NAME)"`, with one of %s' % ", ".join(TOOLCHAINS))
        return _options(rest[1:], {"--profile": ("minimal",), "--component": None, "--target": None,
                                   "--no-self-update": ()})
    if words[:3] in (["rustup", "target", "add"], ["rustup", "component", "add"]):
        rest = words[3:]
        if "--toolchain" not in rest:
            return 'it names no toolchain of tools/versions: `--toolchain "$(python3 tools/gate.py versions NAME)"`'
        at = rest.index("--toolchain")
        named = rest[at + 1:at + 2]
        if not named or not named[0].startswith(MARK) or named[0][1:] not in TOOLCHAINS:
            return 'it names no toolchain of tools/versions: `--toolchain "$(python3 tools/gate.py versions NAME)"`'
        others = rest[:at] + rest[at + 2:]
        if not others or not all(PLAIN.match(word.replace(".", "x")) for word in others):
            return "it names no target or component, as plain words"
        return None
    if words[:2] == ["cargo", "install"]:
        rest = words[2:]
        # In this order and nothing else: the lock file of the tool, its name, its version.
        if len(rest) != 4 or rest[0] != "--locked" or rest[2] != "--version" or not rest[3].startswith(MARK):
            return ('a tool is installed as `cargo install --locked NAME --version '
                    '"$(python3 tools/gate.py versions NAME)"`, and with nothing else')
        if rest[1] not in TOOLS:
            return "`%s` is no tool of tools/versions: %s" % (rest[1], ", ".join(TOOLS))
        if rest[3][1:] != rest[1]:
            return "the tool `%s` is installed at the version of `%s`" % (rest[1], rest[3][1:])
        return None
    return ("it is neither a call of tools/gate.py nor the installation of a toolchain or a tool. "
            "A workflow contains no check of its own")


def _options(words, allowed):
    """What is wrong with the options of a line. `allowed`: option -> its values, None for any plain
    word, () for none."""
    at = 0
    seen = set()
    while at < len(words):
        option = words[at]
        if option not in allowed:
            return "`%s` is no option that a workflow may give here" % option.replace(MARK, "")
        if option in seen:
            return "the option `%s` twice" % option
        seen.add(option)
        values = allowed[option]
        at += 1
        if values == ():
            continue
        if at >= len(words):
            return "the option `%s` has no value" % option
        value = words[at]
        if values is None:
            if not re.match(r"^[A-Za-z][A-Za-z0-9_,-]*$", value):
                return "`%s` is no plain word" % value.replace(MARK, "")
        elif value not in values:
            return "the option `%s` takes %s" % (option, " or ".join(values))
        at += 1
    return None


def expanded(line, matrix):
    """The line once for every value of the matrix that it names: (line, None), or (None, problem)."""
    keys = []
    for key in MATRIX_IN_LINE.findall(line):
        if key not in keys:
            keys.append(key)
    lines = [line]
    for key in keys:
        values = matrix.get(key)
        if not isinstance(values, list) or not values:
            return [(None, "it names `matrix.%s`, and the matrix has no such list" % key)]
        lines = [one.replace("${{ matrix.%s }}" % key, str(value)) for one in lines for value in values]
    return [(one, None) for one in lines]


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


def unknown(mapping, allowed, where):
    """A problem for each key of a mapping that the list does not name."""
    return ["%s: the key `%s` is not one that a workflow of gefe may hold here. Allowed: %s"
            % (where, key, ", ".join(allowed)) for key in mapping if key not in allowed]


def triggers(value):
    """What is wrong with `on:`."""
    found = []
    if isinstance(value, str):
        value = [value]
    if isinstance(value, list):
        value = {name: None for name in value if isinstance(name, str)} if all(
            isinstance(name, str) for name in value) else None
    if not isinstance(value, dict) or not value:
        return ["`on` names no event that starts the workflow"]
    for name, below in value.items():
        if name not in TRIGGERS:
            found.append("`on`: the event `%s` is not one that a workflow of gefe may start with. Allowed: %s"
                         % (name, ", ".join(TRIGGERS)))
        elif name == "workflow_dispatch":
            if below is not None:
                found.append("`on`: `workflow_dispatch` takes no input")
        elif name == "schedule":
            good = isinstance(below, list) and below and all(
                isinstance(one, dict) and list(one) == ["cron"] and isinstance(one["cron"], str)
                and CRON.match(one["cron"]) for one in below)
            if not good:
                found.append("`on`: `schedule` is a list of `cron:` lines of the form `MINUTE HOUR * * DAY`, "
                             "with a day of the week from 0 to 6")
        elif below is not None:
            # No list of branches: a filter can leave out every branch, and the workflow then never starts.
            found.append("`on`: `%s` holds nothing. The workflow starts for every branch" % name)
    return found


def gates_called(job):
    """The gates that the `run` steps of a job call, as far as a line names one."""
    matrix = (job.get("strategy") or {}).get("matrix") if isinstance(job.get("strategy"), dict) else {}
    called = set()
    for step in job.get("steps") if isinstance(job.get("steps"), list) else []:
        if isinstance(step, dict) and isinstance(step.get("run"), str):
            for line in step["run"].splitlines():
                for one, _ in expanded(line, matrix if isinstance(matrix, dict) else {}):
                    words = words_of(one or "")
                    if words[1:2] == ["tools/gate.py"] and len(words) > 2:
                        called.add(words[2])
    return called


def problems_of(text):
    """What is wrong with the text of one workflow."""
    try:
        tree = read(text)
    except Unreadable as error:
        return ["cannot be read, and what cannot be read is refused: %s" % error]
    found = unknown(tree, WORKFLOW_KEYS, "the workflow")

    # 2. The token only reads, and no secret.
    if tree.get("permissions") != READ_ONLY:
        found.append("the workflow does not begin with `permissions:` holding `contents: read` and nothing else")
    for path, mapping in walk(tree):
        if path and "permissions" in mapping and mapping["permissions"] != READ_ONLY:
            found.append("%s: `permissions` gives the token more than `contents: read`" % "/".join(path))
    for text_value in scalars(tree):
        if re.search(r"\bsecrets\b", text_value, re.I):
            found.append("a secret is used: `%s`" % text_value.splitlines()[0])
        found += expressions(text_value)
    if "name" in tree and not isinstance(tree["name"], str):
        found.append("the workflow: `name` has to be a text")
    found += triggers(tree.get("on"))

    # 6. The shell of every step ends a step at the first command that fails, on
    # every system. Without this, the shell of one system reports only the last.
    if tree.get("defaults") != BASH:
        found.append("the workflow does not hold `defaults:` with `run:` and `shell: bash`, and nothing else")

    jobs = tree.get("jobs")
    if not isinstance(jobs, dict) or not jobs:
        return found + ["the workflow has no job"]
    lists_of_runners = set()      # (job, key of its matrix) whose list names the runners
    # The service reads a name without regard to its case, and this check with it.
    lowered = [name.lower() for name in jobs]
    if len(set(lowered)) != len(lowered):
        found.append("two jobs have names that differ only in their case")
    for name in jobs:
        job = jobs[name]
        if not isinstance(job, dict):
            found.append("job %s: is no mapping" % name)
            continue
        if not PLAIN.match(name):
            found.append("job %s: its name is no plain word" % name)
        if "uses" in job:
            found.append("job %s: calls another workflow, which this check cannot read" % name)
            continue
        found += unknown(job, JOB_KEYS, "job %s" % name)
        if "name" in job and not isinstance(job["name"], str):
            found.append("job %s: `name` has to be a text" % name)
        if "timeout-minutes" in job and _number(job["timeout-minutes"]):
            found.append("job %s: `timeout-minutes` has to be a number" % name)

        # The matrix: lists of plain values, and nothing that adds a combination by itself.
        strategy = job.get("strategy", {})
        matrix = {}
        if not isinstance(strategy, dict):
            found.append("job %s: `strategy` is no mapping" % name)
        else:
            found += unknown(strategy, STRATEGY_KEYS, "job %s, strategy" % name)
            if "fail-fast" in strategy and strategy["fail-fast"] not in ("true", "false"):
                found.append("job %s: `fail-fast` has to be `true` or `false`" % name)
            matrix = strategy.get("matrix", {})
            if not isinstance(matrix, dict):
                found.append("job %s: the matrix is no mapping" % name)
                matrix = {}
            if len({key.lower() for key in matrix}) != len(matrix):
                found.append("job %s: two lists of the matrix have names that differ only in their case" % name)
            for key, values in matrix.items():
                if key in ("include", "exclude"):
                    found.append("job %s: the matrix holds `%s`, which adds or removes a combination outside "
                                 "its lists. A matrix of gefe is lists of values" % (name, key))
                elif not isinstance(values, list) or not values or not all(
                        isinstance(one, str) and re.match(r"^[A-Za-z0-9][A-Za-z0-9_.-]*$", one) for one in values):
                    found.append("job %s: `matrix.%s` is no list of plain values" % (name, key))
            matrix = {key: values for key, values in matrix.items()
                      if key not in ("include", "exclude") and isinstance(values, list)}

        # 3. The runner.
        runner = job.get("runs-on")
        runners = []
        if isinstance(runner, str) and MATRIX.match(runner):
            key = MATRIX.match(runner).group(1)
            lists_of_runners.add((name, key))
            values = matrix.get(key)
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
            elif one not in RUNNERS:
                found.append("job %s: the runner `%s` is not one that the table of this check names. A runner "
                             "is entered there after it was looked up in the service's list of runners"
                             % (name, one))

        # 6. Only the job of the notice may fail without failing the run.
        if "continue-on-error" in job:
            if job["continue-on-error"] != "true":
                found.append("job %s: `continue-on-error` has to be `true`, or absent" % name)
            elif gates_called(job) != {NOTICE}:
                found.append("job %s: may fail without failing the run, and calls %s. Only a job that calls "
                             "the gate `%s`, and no other gate, may" % (
                                 name, ", ".join(sorted(gates_called(job))) or "no gate", NOTICE))

        # 1 and 5. The steps.
        steps = job.get("steps")
        if not isinstance(steps, list) or not steps:
            found.append("job %s: has no step" % name)
            continue
        used = set()
        for index, step in enumerate(steps, 1):
            where = "job %s, step %d" % (name, index)
            if not isinstance(step, dict) or ("uses" in step) == ("run" in step):
                found.append("%s: has to hold either `uses` or `run`" % where)
                continue
            if "name" in step and not isinstance(step["name"], str):
                found.append("%s: `name` has to be a text" % where)
            for text_value in scalars(step):
                used.update(MATRIX_IN_LINE.findall(text_value))
            if "uses" in step:
                found += unknown(step, ("name", "uses", "with"), where)
                pinned = PINNED.match(step["uses"]) if isinstance(step["uses"], str) else None
                if not pinned:
                    found.append("%s: `%s` is not an action of the host that is pinned to a commit: "
                                 "`actions/NAME@` and the 40 digits of the commit" % (where, step["uses"]))
                    continue
                action = pinned.group(1)
                if action in ACTIONS and step["uses"].partition("@")[2] not in COMMITS.get(action, {}):
                    found.append("%s: the commit of `%s` is not one that the table of this check names for "
                                 "`%s`. A commit is entered there after it was looked up in the repository "
                                 "of the action" % (where, step["uses"], action))
                    continue
                if action not in ACTIONS:
                    found.append("%s: `%s` is not an action that a workflow of gefe may use. Allowed: %s"
                                 % (where, action, ", ".join(sorted(ACTIONS))))
                    continue
                needed, optional = ACTIONS[action]
                settings = step.get("with", {})
                if not isinstance(settings, dict):
                    found.append("%s: `with` is no mapping" % where)
                    continue
                for key in needed:
                    if key not in settings:
                        found.append("%s: `%s` needs the setting `%s`" % (where, action, key))
                for key, value in settings.items():
                    rule = needed.get(key) or optional.get(key)
                    if rule is None:
                        found.append("%s: `%s` is no setting of `%s` that a workflow of gefe may give. "
                                     "Allowed: %s" % (where, key, action, ", ".join(list(needed) + list(optional))))
                    elif rule(value):
                        found.append("%s: the setting `%s` %s" % (where, key, rule(value)))
                continue
            found += unknown(step, ("name", "run"), where)
            if not isinstance(step["run"], str) or not step["run"].strip():
                found.append("%s: `run` holds no command" % where)
                continue
            for line in step["run"].splitlines():
                for one, wrong in expanded(line, matrix):
                    wrong = wrong or run_line(one)
                    if wrong:
                        shown = line if one in (None, line) else "%s`, as `%s" % (line, one)
                        found.append("%s: `%s`: %s" % (where, shown, wrong))
        if isinstance(job.get("name"), str):
            used.update(MATRIX_IN_LINE.findall(job["name"]))
        for key in matrix:
            if key not in used and (name, key) not in lists_of_runners:
                found.append("job %s: `matrix.%s` is used by no step" % (name, key))

    # 4. No version of a toolchain or of a tool. The names of runners carry the
    # version of a system, which rule 3 asks for, and are left out here.
    stated = []
    for path, mapping in walk(tree):
        for key, below in mapping.items():
            # The runner of a job, and the action of a step: not a list of a matrix that has such a name.
            if (key == "runs-on" and len(path) == 2) or (key == "uses" and path[-2:-1] == ("steps",)):
                continue
            if path[-2:] == ("strategy", "matrix") and path[:1] == ("jobs",) and (path[1], key) in lists_of_runners:
                continue
            values = [below] if isinstance(below, str) else below if isinstance(below, list) else []
            for one in values:
                for line in (one.splitlines() if isinstance(one, str) else []):
                    hit = STATED.search(EXPRESSION.sub("", VERSION_OF.sub("", line)))
                    if hit:
                        text = "`%s` states a version (`%s`). A version stands in tools/versions only" \
                               % (line, hit.group(0))
                        if text not in stated:
                            stated.append(text)
    # One problem is said once.
    return list(dict.fromkeys(found + stated))


def problems(root):
    folder = pathlib.Path(root) / FOLDER
    if not folder.is_dir():
        return []
    found = []
    for path in sorted(folder.iterdir()):
        if path.suffix not in (".yml", ".yaml"):
            found.append("%s: a file in the folder of the workflows that is no workflow" % path.name)
            continue
        try:
            text = path.read_text(encoding="utf-8")
        except (OSError, UnicodeDecodeError) as error:
            found.append("%s: cannot be read as a file of text, and what cannot be read is refused: %s"
                         % (path.name, error))
            continue
        found.extend("%s: %s" % (path.name, one) for one in problems_of(text))
    return found
